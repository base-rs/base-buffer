// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

use crate::{OwnedBuffer, Provider, SlotPool};
use crate::{
    SharedBuffer,
    block::{Block, BytePointer},
    shared_buffer::bounded,
    storage::Owner,
    vector::Vector,
};
use alloc::{sync::Arc, vec::Vec};
use core::{
    fmt,
    panic::{RefUnwindSafe, UnwindSafe},
    ptr::NonNull,
};

// Own data taken with `take_front` is shared only when the piece is at least
// this long, and at least half of its storage, so that a shared piece keeps
// alive at most about twice its own length; shorter pieces are copied, which
// costs little. Set by measurement; see design/buffers.md.
const SHARE_FLOOR: usize = 512;

// Storage grown past twice what the buffer keeps, its read size or the room
// reserved, is kept when the data empties while it keeps being needed, and
// returned to that size once this many emptyings in a row found no data past
// twice that size, and storage grew no more meanwhile: an owner reading one
// large message after another reuses its storage rather than growing it again
// for each, and one that has returned to small messages gives it back soon.
pub(crate) const SHRINK_AFTER: u8 = 16;

// Storage larger than this is returned to the size the buffer keeps whenever
// its data empties, however recently it was needed, bounding what an idle
// owner keeps. Unit tests use a smaller limit, so that they reach it quickly,
// under Miri too.
#[cfg(not(test))]
pub(crate) const KEPT_LIMIT: usize = 4 << 20;
#[cfg(test)]
pub(crate) const KEPT_LIMIT: usize = 64 << 10;

/// A reusable buffer for the data of a sequential byte source, which its
/// owner keeps across reads: one contiguous region of storage with a cursor,
/// data from the front of the cursor to its back, and spare room after it.
///
/// A reader fills the spare room, with [`spare_up_to`](Self::spare_up_to) and
/// [`filled`](Self::filled), or [`read_from`](Self::read_from), and a
/// consumer parses the [`data`](Self::data) in place, changes it in place with
/// [`data_mut`](Self::data_mut), and [`advance`](Self::advance)s past what it
/// used. Data that must outlive the buffer's next use leaves it with
/// [`take_front`](Self::take_front), as [`SharedBuffer`]: shared without a copy
/// when the piece is large, and at least about half of the storage, and
/// copied otherwise, so that a piece kept long keeps at most about twice its
/// length of storage alive. A completion-based read borrows the spare room as
/// an [`OwnedBuffer`] with [`lend`](Self::lend), and the bytes it read join
/// the data with [`restore`](Self::restore).
///
/// The storage is an [`OwnedBuffer`] whose window is all of it: a heap block,
/// or, with [`with_provider`](Self::with_provider), the provider's storage
/// when it has some free and large enough. Reading the data, filling the
/// spare room and advancing perform no atomic operation; sharing performs one
/// per piece handed out. Its first storage holds what its first use asks for,
/// such as a read's room up to a limit, so that a buffer created for a small
/// message allocates no more, and grows to the read size, at least, when a
/// later use asks for more. An emptied buffer starts again at the front of
/// its storage once nothing else holds it. Storage grown past twice its read
/// size is kept while it keeps being needed, and returned to that size once
/// it has gone unneeded for a while, or at once when it is very large. A
/// vector given with [`adopt`](Self::adopt), or converted with `From`,
/// becomes the storage itself when the buffer has no data, without a copy.
///
/// Making room may move the data to the front of its storage or to new
/// storage: what the buffer keeps is the data's contents and order, never its
/// address, so a slice of [`data`](Self::data) is good only until the buffer
/// is next changed, and data that must stay where it is, unchanged, leaves
/// the buffer as [`SharedBuffer`].
///
/// ```rust
/// use base_buffer::StreamBuffer;
///
/// let mut buffer = StreamBuffer::new();
/// let spare = buffer.spare_up_to(5);
/// spare.copy_from_slice(b"hello");
/// buffer.filled(5);
/// assert_eq!(buffer.data(), b"hello");
/// let kept = buffer.take_front(2);
/// assert_eq!(kept, b"he");
/// assert_eq!(buffer.data(), b"llo");
/// ```
pub struct StreamBuffer {
    // The storage, as one window: its address is the storage's first byte,
    // from which every access to it derives, and its length the storage's
    // capacity. The buffer's own storage may be uninitialized past
    // `initialized`, and is never handed out as it is. It is a heap block, a
    // vector it adopted, a vector a provider gave, a pool's slot, or none:
    // never another provider's slot, which its matches leave out, since nothing
    // outside the crate builds one.
    storage: OwnedBuffer,
    // The data is `head..tail`; the spare room is `tail..end`.
    head: usize,
    tail: usize,
    // The end of the room the buffer may write: the storage's capacity, or
    // `tail` while a loan holds the room after it, or after a truncate left
    // the data before what others hold.
    end: usize,
    // The end of the room last offered to a read, which `filled` may mark as
    // data; `tail` when none is offered.
    offered: usize,
    // Bytes before this may be held by others, shared pieces, and are never
    // written again until the storage is reclaimed.
    split: usize,
    // Bytes before this have been initialized.
    initialized: usize,
    // How much room a read is offered, unless more is reserved.
    read_size: usize,
    // Room the owner reserved after the data, for a message it knows is
    // coming; it is offered to reads and kept when the buffer shrinks.
    reserved: usize,
    // Where the data started after the storage last emptied or moved it, so
    // that `tail` less this is how far data reached since.
    front: usize,
    // The room lent after `tail`, while a loan is out, so that only the
    // whole loan, not a part split from it, is restored in place.
    lent: usize,
    // Emptyings in a row that found no data past twice the size the buffer
    // keeps, while its storage is larger than that.
    idle: u8,
    // Whether the storage is another buffer's lent room: only its window is
    // the buffer's to write, pieces of it are copied rather than shared, and
    // it is never lent on or resized.
    borrowed: bool,
    provider: Option<Source>,
}

// Where a buffer given a provider takes its storage from.
#[derive(Clone)]
enum Source {
    // A pool's slots, taken without a call through the provider.
    Pool(SlotPool),
    Other(Arc<dyn Provider + Send + Sync>),
}

impl Default for StreamBuffer {
    fn default() -> Self {
        Self::new()
    }
}

impl StreamBuffer {
    /// The default read size.
    pub const READ_SIZE: usize = 16 * 1024;

    /// A buffer reading 16 KiB at a time. It allocates at its first use.
    #[inline]
    pub const fn new() -> Self {
        Self::with_read_size(Self::READ_SIZE)
    }

    /// A buffer reading `read_size` bytes at a time.
    ///
    /// # Panics
    ///
    /// When `read_size` is 0.
    #[inline]
    pub const fn with_read_size(read_size: usize) -> Self {
        assert!(read_size > 0, "a read size of 0");
        Self {
            storage: OwnedBuffer::new(),
            head: 0,
            tail: 0,
            end: 0,
            offered: 0,
            split: 0,
            initialized: 0,
            read_size,
            reserved: 0,
            front: 0,
            lent: 0,
            idle: 0,
            borrowed: false,
            provider: None,
        }
    }

    /// Take storage from `provider` when it has a segment free and large
    /// enough, and from the heap otherwise, without waiting. A pool's slot
    /// returns to its pool when the buffer is cleared and nothing it shared or
    /// lent holds it. Storage the buffer holds already, from the heap or
    /// another provider, is kept until the buffer releases it; storage taken
    /// later comes from `provider`. A pool, such as a [`SlotPool`] or
    /// base-scheduler's `HeapBufferPool`, is held as its pool; another
    /// provider is kept behind an `Arc`, allocated here.
    pub fn with_provider<P: Provider + Send + Sync + 'static>(mut self, provider: P) -> Self {
        self.provider = Some(match provider.slot_pool() {
            Some(pool) => Source::Pool(pool.clone()),
            None => Source::Other(Arc::new(provider)),
        });
        self
    }

    // The storage's first byte.
    #[inline(always)]
    fn base(&self) -> BytePointer {
        self.storage.address
    }

    /// How much room a read is offered, unless more is reserved.
    #[inline]
    pub fn read_size(&self) -> usize {
        self.read_size
    }

    /// Set how much room a read is offered.
    ///
    /// # Panics
    ///
    /// When `read_size` is 0.
    pub fn set_read_size(&mut self, read_size: usize) {
        assert!(read_size > 0, "a read size of 0");
        self.read_size = read_size;
    }

    /// The length of the data.
    #[inline]
    pub fn len(&self) -> usize {
        self.tail - self.head
    }

    /// Whether there is no data.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.tail == self.head
    }

    /// The size of the storage, data and room together, 0 before the first
    /// use.
    #[inline]
    pub fn capacity(&self) -> usize {
        self.storage.length
    }

    /// The data, in place.
    #[inline]
    pub fn data(&self) -> &[u8] {
        // SAFETY: `head..tail` is initialized and within the storage, which
        // no other holder writes; an empty range may be at a dangling
        // address.
        unsafe { core::slice::from_raw_parts(self.base().add(self.head).as_ptr(), self.len()) }
    }

    /// The data, mutable in place, as a decoder unmasking a message needs.
    /// Data before the end of a piece shared or fenced is first moved to
    /// other storage, since others may hold it.
    #[inline]
    pub fn data_mut(&mut self) -> &mut [u8] {
        self.offered = self.tail;
        if self.head < self.tail && self.head < self.split {
            let length = self.len();
            self.relocate(length, 0, self.size_for(length, 0));
        }
        // SAFETY: `head..tail` is initialized, within the storage, and the
        // buffer's alone to write: at or after `split`, before which shared
        // pieces lie; lent room lies after it.
        // Nothing else reads or writes it while the borrow lasts.
        unsafe { core::slice::from_raw_parts_mut(self.base().add(self.head).as_ptr(), self.len()) }
    }

    /// Drop `n` bytes from the front of the data, as a consumer that used
    /// them.
    ///
    /// # Panics
    ///
    /// When `n` is longer than the data.
    #[inline]
    pub fn advance(&mut self, n: usize) {
        assert!(n <= self.len(), "advancing past the data");
        self.offered = self.tail;
        self.head += n;
        if self.head == self.tail {
            self.emptied();
        }
    }

    /// Keep only the first `length` bytes of the data, the rest becoming
    /// spare room again; no effect when `length` is not shorter than the
    /// data. Room that others may still hold, as a piece shared or fenced, is
    /// never written: the next write moves the data first.
    #[inline]
    pub fn truncate(&mut self, length: usize) {
        if length >= self.len() {
            return;
        }
        self.tail = self.head + length;
        self.offered = self.tail;
        if self.tail < self.split {
            // The room after the data is not the buffer's to write.
            self.end = self.tail;
        }
        if length == 0 {
            self.emptied();
        }
    }

    /// The spare room after the data, of the read size or the room reserved,
    /// whichever is larger, for a read to fill; mark what it read with
    /// [`filled`](Self::filled).
    #[inline]
    pub fn spare(&mut self) -> &mut [u8] {
        self.spare_up_to(usize::MAX)
    }

    /// The spare room after the data, as [`spare`](Self::spare) offers it,
    /// but at most `limit` bytes: a reader that must not read past a frame
    /// or a body's length gives it as the limit. Empty when `limit` is 0.
    #[inline]
    pub fn spare_up_to(&mut self, limit: usize) -> &mut [u8] {
        let size = self.offer(limit);
        if self.end - self.tail < size {
            self.make_room(size);
        }
        self.initialize(self.tail + size);
        self.offered = self.tail + size;
        // SAFETY: `tail..tail + size` is initialized room within the storage,
        // after the data, which nothing shares or borrows.
        unsafe { core::slice::from_raw_parts_mut(self.base().add(self.tail).as_ptr(), size) }
    }

    /// Mark the first `n` bytes of the spare room last offered as data, after
    /// a read filled them. What is offered is the room
    /// [`spare_up_to`](Self::spare_up_to) last returned, less what was
    /// marked since; any other change to the buffer withdraws it.
    ///
    /// # Panics
    ///
    /// When `n` is longer than the room offered, so a reader that reports
    /// more than it read never turns bytes it did not write into data.
    #[inline]
    pub fn filled(&mut self, n: usize) {
        assert!(
            n <= self.offered.saturating_sub(self.tail),
            "filled past the spare room"
        );
        self.tail += n;
    }

    /// Fill up to `limit` bytes of spare room with one read, `read`, given
    /// the spare room as [`spare_up_to(limit)`](Self::spare_up_to) returns
    /// it, which returns how many bytes it read, 0 at the end of the source.
    /// A reader of any kind fits: an endpoint's stream, as
    /// `buffer.read_from(limit, async |spare| stream.read_into(spare,
    /// &cancellation).await)`, a file or a test's bytes. The closure is an
    /// async closure, since the read's future borrows `spare`.
    ///
    /// A read's result is the buffer's once it returns: a read that
    /// completes with data after its cancellation was requested keeps the
    /// data, as progress wins over cancellation, and a dropped future marks
    /// nothing filled, leaving the data as it was, though the room may have
    /// moved. The read must transfer bytes only within the poll that returns
    /// them, as readiness-based readers do; a completion-based reader, whose
    /// operation may outlive a dropped future, reads into a loan from
    /// [`lend`](Self::lend) instead.
    ///
    /// # Panics
    ///
    /// When `read` returns more than the room it was given.
    pub async fn read_from<E>(
        &mut self,
        limit: usize,
        read: impl AsyncFnOnce(&mut [u8]) -> Result<usize, E>,
    ) -> Result<usize, E> {
        let n = read(self.spare_up_to(limit)).await?;
        self.filled(n);
        Ok(n)
    }

    /// Fill up to `limit` bytes of spare room with one read that does not
    /// wait, given the spare room, as [`read_from`](Self::read_from) does:
    /// `buffer.try_read_from(limit, |spare| stream.try_read_into(spare))`.
    ///
    /// # Panics
    ///
    /// When `read` returns more than the room it was given.
    pub fn try_read_from<E>(
        &mut self,
        limit: usize,
        read: impl FnOnce(&mut [u8]) -> Result<usize, E>,
    ) -> Result<usize, E> {
        let n = read(self.spare_up_to(limit))?;
        self.filled(n);
        Ok(n)
    }

    /// Copy `bytes` after the data.
    #[inline]
    pub fn extend(&mut self, bytes: &[u8]) {
        self.offered = self.tail;
        let length = bytes.len();
        if self.end - self.tail < length {
            self.make_room(length);
        }
        // SAFETY: there is room for the bytes after the data, which nothing
        // shares or borrows, and `bytes` cannot be in that room while the
        // buffer is borrowed exclusively.
        unsafe {
            core::ptr::copy_nonoverlapping(
                bytes.as_ptr(),
                self.base().add(self.tail).as_ptr(),
                length,
            );
        }
        self.tail += length;
        self.initialized = self.initialized.max(self.tail);
    }

    // Add `length` zeroed bytes after the data.
    #[inline]
    pub(crate) fn extend_zeroed(&mut self, length: usize) {
        self.offered = self.tail;
        if self.end - self.tail < length {
            self.make_room(length);
        }
        // SAFETY: there is room for the bytes after the data, which nothing
        // shares or borrows.
        unsafe {
            core::ptr::write_bytes(self.base().add(self.tail).as_ptr(), 0, length);
        }
        self.tail += length;
        self.initialized = self.initialized.max(self.tail);
    }

    /// Add the bytes of `data` after the data, taking the vector itself as the
    /// buffer's storage, without a copy, when the buffer has no data: a
    /// decoder given each received chunk owned reads it in place. Otherwise
    /// the bytes are copied after the data, as [`extend`](Self::extend) copies
    /// them. Storage the buffer held before it takes the vector is released:
    /// a heap block freed once nothing it shared holds it, a pool slot
    /// returned to its pool. The vector's spare capacity is room for reads,
    /// and data the buffer shares from it keeps the vector alive. Once taken,
    /// the vector's own length means nothing: the buffer tracks its data
    /// itself. An empty vector adds nothing and is dropped, whatever its
    /// capacity.
    pub fn adopt(&mut self, data: Vec<u8>) {
        if !self.is_empty() || data.is_empty() {
            self.extend(&data);
            return;
        }
        let mut data = data;
        let length = data.len();
        let capacity = data.capacity();
        // Every later access to the vector's bytes derives from this address,
        // taken without a reference to them, so moving the vector into its
        // `Arc` does not invalidate it.
        let base = BytePointer(NonNull::new(data.as_mut_ptr()).expect("a vector's address"));
        self.release();
        self.storage =
            OwnedBuffer::from_parts(Owner::Adopted(Vector::new(data)), base, capacity, 0, 0);
        self.tail = length;
        self.end = capacity;
        self.offered = length;
        self.initialized = length;
        self.idle = 0;
    }

    /// Reserve contiguous room for `room` bytes after the data, for a message
    /// whose length the owner knows: reads are offered at least this much
    /// until the buffer is cleared, and it is kept when the buffer shrinks.
    /// A reservation replaces the previous one rather than adding to it, and
    /// lasts until the next reservation or [`clear`](Self::clear); reserving
    /// 0 ends it.
    #[inline]
    pub fn reserve(&mut self, room: usize) {
        self.offered = self.tail;
        self.reserved = room;
        if self.end - self.tail < room {
            self.make_room(room);
        }
    }

    /// Take up to `n` bytes from the front of the data, to keep beyond the
    /// buffer's next use. The piece is shared without a copy when it is large
    /// and at least about half of the storage, so that it keeps alive at
    /// most about twice its length, and, from a pool's slot, while the pool
    /// has a slot free, so that keeping it starves no acquirer; it is copied
    /// into a heap block of its own otherwise. Empty when there is no data or
    /// `n` is 0.
    #[inline(always)]
    pub fn take_front(&mut self, n: usize) -> SharedBuffer {
        self.offered = self.tail;
        let n = n.min(self.len());
        if n == 0 {
            return SharedBuffer::default();
        }
        let piece = if n >= SHARE_FLOOR && bounded(n, self.capacity()) && self.shares() {
            self.share_front(n)
        } else {
            SharedBuffer::copy(&self.data()[..n])
        };
        self.head += n;
        if self.head == self.tail {
            self.emptied();
        }
        piece
    }

    // Whether pieces of the storage may be shared, kept beyond the buffer's
    // next use: never a loan's, and a pool's slot only while the pool has a
    // slot free.
    #[inline]
    fn shares(&self) -> bool {
        if self.borrowed {
            return false;
        }
        match &*self.storage.owner {
            Owner::Pool(slot) => slot.keeps(),
            _ => true,
        }
    }

    // The first `n` bytes of the data, shared without a copy; the buffer
    // never writes them again until nothing else holds them.
    #[inline]
    fn share_front(&mut self, n: usize) -> SharedBuffer {
        // SAFETY: `head` is within the storage.
        let address = unsafe { self.base().add(self.head) };
        // Never below a fence before it.
        self.split = self.split.max(self.head + n);
        SharedBuffer {
            owner: core::mem::ManuallyDrop::new(self.storage.owner.share()),
            address: BytePointer(address),
            length: n,
        }
    }

    /// Drop the data and the room reserved, keeping the read size: the owner
    /// is done with the data. Heap storage of up to twice the read size is
    /// kept for the next use, and storage grown past it is returned to the
    /// read size at once, rather than kept while it keeps being needed as when
    /// the data empties, so an owner that clears its buffer when it goes idle
    /// gives the memory back; a pool slot returns to the pool once nothing
    /// shared or lent holds it. A loan still out is not cancelled: restoring
    /// it adds what was read as the buffer's data, in place or by copy.
    #[inline]
    pub fn clear(&mut self) {
        self.offered = self.tail;
        self.head = self.tail;
        self.reserved = 0;
        match *self.storage.owner {
            Owner::Pool(_) if !self.borrowed => self.release(),
            Owner::Block(_) | Owner::Adopted(_)
                if !self.borrowed && self.capacity() > self.read_size.saturating_mul(2) =>
            {
                self.idle = 0;
                self.return_storage(self.read_size, true);
            }
            _ => self.emptied(),
        }
    }

    /// Lend at most `limit` bytes of spare room, of the read size or the room
    /// reserved, as [`spare_up_to`](Self::spare_up_to) offers it, as an
    /// [`OwnedBuffer`] whose window is the room, for a completion-based read
    /// to fill; give it back with [`restore`](Self::restore). The buffer
    /// writes after its data again once the loan is restored; until then,
    /// writing moves its data to other storage. An empty loan holds no
    /// storage.
    pub fn lend(&mut self, limit: usize) -> OwnedBuffer {
        let size = self.offer(limit);
        if size != 0 && self.borrowed {
            // A loan is not lent on: the data moves to storage of its own.
            let length = self.len();
            self.relocate(length, size, self.size_for(length, size));
        }
        if size == 0 {
            return OwnedBuffer::new();
        }
        if self.end - self.tail < size {
            self.make_room(size);
        }
        self.initialize(self.tail + size);
        // SAFETY: `tail` is within the storage.
        let address = unsafe { self.base().add(self.tail) };
        let owner = self.storage.owner.share();
        self.end = self.tail;
        self.offered = self.tail;
        self.lent = size;
        OwnedBuffer::from_parts(owner, BytePointer(address), size, 0, 0)
    }

    /// Add the first `n` bytes of a loan's window, which a read filled,
    /// after the data: in place when the loan comes back whole and the buffer
    /// has not moved on since lending it, and copied otherwise, as for a loan
    /// from another buffer, one cut with [`split_to`](OwnedBuffer::split_to),
    /// or any other owned buffer. Bytes are added even when the
    /// buffer was [cleared](Self::clear) since, after whatever data it holds
    /// now.
    ///
    /// # Panics
    ///
    /// When `n` is longer than the loan's window.
    pub fn restore(&mut self, loan: OwnedBuffer, n: usize) {
        assert!(n <= loan.length, "restored past the lent room");
        if !self.lent_here(&loan) {
            self.extend(&loan.data()[..n]);
        } else {
            self.end = self.capacity();
            self.tail += n;
            self.offered = self.tail;
            self.lent = 0;
        }
        loan.release();
    }

    // Whether `loan` is this buffer's room still, whole: lent from its
    // storage, as the same block, vector or slot holds it, right after the
    // data, which has not moved on since, and spanning all the room lent, so
    // that no part split from it is held elsewhere. Lying wholly within the
    // storage, a loan at the right address can be no other storage's, even
    // where the storage's end is another allocation's start, as a full
    // vector's may be.
    #[inline]
    fn lent_here(&self, loan: &OwnedBuffer) -> bool {
        // SAFETY: `tail` is within the storage, or 0 with none.
        let here = unsafe { self.base().add(self.tail) };
        self.end == self.tail
            && self.lent != 0
            && loan.address.0 == here
            && loan.headroom == 0
            && loan.length.checked_add(loan.tailroom) == Some(self.lent)
            && loan.owner.same(&self.storage.owner)
    }

    // The room a read is offered, at most `limit`.
    #[inline]
    fn offer(&self, limit: usize) -> usize {
        self.read_size.max(self.reserved).min(limit)
    }

    // Initialize the room before `until`, which is within the storage.
    #[inline]
    fn initialize(&mut self, until: usize) {
        if until > self.initialized {
            // SAFETY: `initialized..until` is within the storage, after the
            // data, and nothing else reaches it.
            unsafe {
                core::ptr::write_bytes(
                    self.base().add(self.initialized).as_ptr(),
                    0,
                    until - self.initialized,
                );
            }
            self.initialized = until;
        }
    }

    // Whether nothing else holds the storage, so the buffer may write any of
    // it, starting again at its front without data: one atomic load when it
    // has shared or lent some of it.
    #[inline]
    fn reclaim(&mut self) -> bool {
        let whole = self.split == 0 && self.end == self.storage.length;
        // Only the loan reaches a borrowed buffer's storage.
        let reclaimed = self.borrowed
            || match &mut *self.storage.owner {
                Owner::Block(block) => whole || block.is_unique(),
                Owner::Pool(slot) => whole || slot.is_unique(),
                // `is_unique` acquires every other holder's release of the vector.
                Owner::Adopted(vector) => whole || vector.is_unique(),
                _ => false,
            };
        if reclaimed {
            self.split = 0;
            self.end = self.capacity();
            if self.head == self.tail {
                self.head = 0;
                self.tail = 0;
                self.front = 0;
            }
            self.offered = self.tail;
        }
        reclaimed
    }

    // After the data empties: start again at the storage's front once nothing
    // else holds it, and return storage grown past twice the read size, and
    // past the room reserved, to that size once it is no longer needed. The
    // common cases are decided here without an atomic operation: heap
    // storage, a block or a vector, or a loan, the buffer alone holds, not
    // lent and not grown past what it keeps, and a pool's slot from which
    // nothing was shared, not lent. The rest is out of line.
    #[inline]
    fn emptied(&mut self) {
        if self.split == 0 {
            let capacity = self.capacity();
            let front = self.end == capacity
                && match &*self.storage.owner {
                    Owner::Pool(_) if !self.borrowed => true,
                    Owner::Static => false,
                    _ => capacity <= self.read_size.max(self.reserved).saturating_mul(2),
                };
            if front {
                self.head = 0;
                self.tail = 0;
                self.offered = 0;
                self.front = 0;
                return;
            }
        }
        self.emptied_slowly();
    }

    #[cold]
    fn emptied_slowly(&mut self) {
        let kept = self.read_size.max(self.reserved);
        let shrink = self.shrinks(kept);
        self.return_storage(kept, shrink);
    }

    // Start again at the storage's front once nothing else holds it, and
    // return heap storage to `kept` when `shrink`.
    fn return_storage(&mut self, kept: usize, shrink: bool) {
        if self.reclaim() {
            // Only heap storage shrinks: a block is resized, and a vector,
            // which is not, is released, so that the next use takes a block
            // of the size the buffer keeps.
            if shrink {
                if self.resizable()
                    && let Owner::Block(block) = &mut *self.storage.owner
                {
                    // A block that cannot shrink is kept as it is.
                    let _ = block.resize(kept);
                    self.storage.address = block.bytes();
                    self.storage.length = block.capacity();
                    self.end = self.storage.length;
                    self.initialized = self.initialized.min(self.end);
                } else {
                    self.release();
                }
            }
        } else if shrink {
            // Others hold heap storage too large to keep; they free it. A
            // pool's slot never shrinks, and is kept, writing after what it
            // shared.
            self.release();
        }
        self.front = self.head;
    }

    // Whether heap storage grown past twice `kept` returns to it as the data
    // empties: when it is larger than the limit on what is kept, or once it
    // has gone unneeded for `SHRINK_AFTER` emptyings in a row. Data that
    // reached past twice `kept` since the last emptying, from `front` to
    // `tail`, shows the storage needed.
    fn shrinks(&mut self, kept: usize) -> bool {
        let capacity = self.capacity();
        let twice = kept.saturating_mul(2);
        if !self.is_heap() || capacity <= twice {
            self.idle = 0;
            return false;
        }
        if capacity > KEPT_LIMIT.max(twice) {
            self.idle = 0;
            return true;
        }
        if self.tail - self.front > twice {
            self.idle = 0;
            return false;
        }
        self.idle += 1;
        if self.idle < SHRINK_AFTER {
            return false;
        }
        self.idle = 0;
        true
    }

    // Drop the storage, keeping no data. Left to the compiler to inline:
    // forced inline, it added 1 to 4 instructions to each WebSocket fan-out
    // send (base-buffer's repository, design/results/step2-inlines-20261225).
    fn release(&mut self) {
        self.storage = OwnedBuffer::new();
        self.borrowed = false;
        self.lent = 0;
        self.front = 0;
        self.head = 0;
        self.tail = 0;
        self.end = 0;
        self.offered = 0;
        self.split = 0;
        self.initialized = 0;
    }

    // Whether the storage is a heap block the buffer may resize: all of the
    // block, which nothing else holds. A provider's block may be a window of
    // one, after room for layers below or beside another holder's window.
    #[inline]
    fn resizable(&self) -> bool {
        match &*self.storage.owner {
            Owner::Block(block) => {
                !self.borrowed
                    && self.storage.address.0 == block.bytes().0
                    && self.storage.length == block.capacity()
                    && block.is_unique()
            }
            _ => false,
        }
    }

    // Whether the storage is the buffer's own heap storage, a block or an
    // adopted vector, which shrinks once no longer needed.
    #[inline]
    fn is_heap(&self) -> bool {
        !self.borrowed && matches!(*self.storage.owner, Owner::Block(_) | Owner::Adopted(_))
    }

    // Make room for `room` bytes after the data: in place when nothing else
    // holds the storage, moving the data to its front and growing a heap
    // block as needed, or within a pool's slot after what it shared, moving
    // the data there, and in new storage otherwise, to which the data moves.
    #[cold]
    fn make_room(&mut self, room: usize) {
        // Whether the storage was needed lately, before this need counts.
        let needed = self.idle == 0;
        // Storage that must make room is needed, whether or not it grows.
        self.idle = 0;
        if matches!(*self.storage.owner, Owner::Static) && !self.borrowed {
            // The first storage, with nothing to keep, move or take back,
            // holds what the first use asks for, as a vector would, so that
            // a buffer created for a small message allocates no more; it
            // grows to the read size, at least, when a later use asks for
            // more.
            self.relocate(0, room, room);
            return;
        }
        let length = self.len();
        let size = self.size_for(length, room);
        self.offered = self.tail;
        if self.reclaim() {
            if self.end - self.tail >= room {
                return;
            }
            let fits = self.capacity() - length >= room;
            // A block's data moves to the front only when it is no longer
            // than the room before it, so that moving it costs no more than
            // the room it frees, and data accumulated in pieces moves a
            // bounded number of times overall; otherwise the block grows
            // with the data where it is. A vector, which cannot grow, moves
            // its data to its front whenever the room then fits, which costs
            // what moving it to a block would, without the allocation.
            let block = self.resizable();
            let compact = match () {
                _ if block => self.head > 0 && length <= self.head,
                _ if fits => self.head > 0,
                // A pool slot, a vector, a provider's window or a loan too small
                // for the room: none is grown, since none is a whole block
                // the buffer alone holds.
                _ => {
                    self.relocate(length, room, size);
                    return;
                }
            };
            if compact {
                // SAFETY: both ranges are within the storage, which nothing
                // else holds; `copy` allows them to overlap.
                unsafe {
                    core::ptr::copy(
                        self.base().add(self.head).as_ptr(),
                        self.base().0.as_ptr(),
                        length,
                    );
                }
                self.head = 0;
                self.tail = length;
                self.offered = length;
                self.front = 0;
            }
            if block && self.capacity() - self.tail < room {
                // Sized for the data where it is, after the room before it.
                let size = self.size_for(self.tail, room);
                let Owner::Block(block) = &mut *self.storage.owner else {
                    unreachable!("a block")
                };
                block.resize(size).expect("block allocation failed");
                self.storage.address = block.bytes();
                self.storage.length = block.capacity();
                self.end = self.storage.length;
            }
            return;
        }
        if matches!(*self.storage.owner, Owner::Pool(_))
            && !self.borrowed
            && self.end == self.capacity()
            && self.head > self.split
            && self.capacity() - self.split - length >= room
        {
            // A pool's slot others hold too, which does not grow, with no
            // room lent: the data moves back to the end of what was shared.
            // SAFETY: both ranges are within the slot after what it shared,
            // which only the buffer writes; `copy` allows them to overlap.
            unsafe {
                core::ptr::copy(
                    self.base().add(self.head).as_ptr(),
                    self.base().add(self.split).as_ptr(),
                    length,
                );
            }
            self.head = self.split;
            self.tail = self.split + length;
            self.offered = self.tail;
            self.front = self.split;
            return;
        }
        // Heap storage others hold, as when a message kept took it whole,
        // moves to storage as large as it was while it was needed, within the
        // limit on what is kept, so that the next such message does not grow
        // it again from the read size.
        let size = if self.is_heap() && needed && self.capacity() <= KEPT_LIMIT {
            size.max(self.capacity())
        } else {
            size
        };
        self.relocate(length, room, size);
    }

    // The size of storage for `length` bytes of data and `room` after it:
    // at least the read size or the room reserved, and, when the storage must
    // grow, at least twice its capacity, so that data accumulated without a
    // reservation moves a logarithmic number of times.
    fn size_for(&self, length: usize, room: usize) -> usize {
        let needed = length.checked_add(room).expect("buffer size overflow");
        let size = needed.max(self.read_size.max(self.reserved));
        let capacity = self.capacity();
        if needed > capacity {
            size.max(capacity.saturating_mul(2))
        } else {
            size
        }
    }

    // Move the data to new storage with room for `room` bytes after it: the
    // provider's when it has some free and large enough, and a heap block
    // otherwise.
    // A heap block holds `size` bytes.
    fn relocate(&mut self, length: usize, room: usize, size: usize) {
        let provided = match &self.provider {
            None => None,
            Some(Source::Pool(pool)) => (length + room <= pool.buffer_size())
                .then(|| pool.try_acquire())
                .flatten(),
            // Sized as a block would be, or, from a provider bounded below
            // that, just the data and the room; taken only when it holds
            // them, since the provider's word is not trusted.
            Some(Source::Other(provider)) => provider
                .allocate(size.max(length + room))
                .or_else(|| {
                    (size > length + room)
                        .then(|| provider.allocate(length + room))
                        .flatten()
                })
                .filter(|buffer| buffer.length + buffer.tailroom >= length + room)
                .map(|mut buffer| {
                    debug_assert!(
                        !matches!(*buffer.owner, Owner::Slot(_)),
                        "a provider's slot as a stream buffer's storage"
                    );
                    // The window and the room after it, all initialized, as
                    // the storage; the room before it is for layers below,
                    // which reads and the buffer's own data never need.
                    buffer.filled(buffer.tailroom);
                    buffer.headroom = 0;
                    buffer
                }),
        };
        let (storage, initialized) = match provided {
            Some(buffer) => {
                let capacity = buffer.length;
                (buffer, capacity)
            }
            None => {
                let block = Block::allocate(size);
                let (address, capacity) = (block.bytes(), block.capacity());
                (
                    OwnedBuffer::from_parts(Owner::Block(block), address, capacity, 0, 0),
                    0,
                )
            }
        };
        // SAFETY: the data is initialized and within the old storage, still
        // held; the new storage has room for it, and nothing else reaches
        // either range.
        unsafe {
            core::ptr::copy_nonoverlapping(
                self.base().add(self.head).as_ptr(),
                storage.address.0.as_ptr(),
                length,
            );
        }
        self.storage = storage;
        self.borrowed = false;
        self.lent = 0;
        self.head = 0;
        self.front = 0;
        self.tail = length;
        self.split = 0;
        self.initialized = initialized.max(length);
        self.end = self.capacity();
        self.offered = length;
    }
}

impl StreamBuffer {
    /// Let [`share`](Self::share) share the data's bytes in `piece` without a
    /// copy, when they are large enough to share as
    /// [`take_front`](Self::take_front) would share them, in storage that may
    /// be kept: the buffer never writes the
    /// data before the piece's end again until nothing shares it, moving its
    /// data to other storage first should it need to. A reader that hands out
    /// what it read by reference fences what may be kept, so that whoever
    /// holds the reference keeps it without a copy.
    ///
    /// Returns whether it fenced the piece; when it did not, `share`
    /// declines the piece unless it lies before the end of a piece fenced
    /// earlier, so a reader may copy it at once.
    ///
    /// # Panics
    ///
    /// When `piece` is not within the data.
    #[inline]
    pub fn fence(&mut self, piece: core::ops::Range<usize>) -> bool {
        assert!(
            piece.start <= piece.end && piece.end <= self.len(),
            "fencing past the data"
        );
        let length = piece.end - piece.start;
        // Decided here for most pieces: one shorter than half the room
        // written is shorter than half the storage, and far from all of it.
        if length < SHARE_FLOOR || length.saturating_mul(2) < self.end {
            return false;
        }
        self.fence_slowly(piece)
    }

    /// The length below which [`fence`](Self::fence) fences no piece of the
    /// data as the storage is now: a reader keeps shorter pieces it finds by
    /// copying them, without fencing them first. Storage it does not fence,
    /// a loan's, or a pool's slot while its pool has none free, it fences no
    /// piece of at all, however long; the floor is the same, so that it is told without
    /// asking what the storage is, which a reader asking for every piece it
    /// finds would pay for each.
    #[inline]
    pub fn fence_floor(&self) -> usize {
        // As `fence` rejects a piece at once: no fenced piece is shorter,
        // since the room written is never more than the storage.
        SHARE_FLOOR.max(self.end.div_ceil(2))
    }

    #[inline]
    fn fence_slowly(&mut self, piece: core::ops::Range<usize>) -> bool {
        if !bounded(piece.end - piece.start, self.capacity()) || !self.shares() {
            return false;
        }
        self.split = self.split.max(self.head + piece.end);
        true
    }

    /// Share `bytes` beyond the buffer's next change without a copy, when they
    /// lie before the end of what the buffer [fenced](Self::fence), and its
    /// storage may be kept, a pool's slot only while its pool has one free: a
    /// fenced piece, any part of one, or data before one, which fencing a
    /// piece leaves unwritten too;
    /// `None` otherwise, whatever they are a slice of, for the caller to copy
    /// them. It borrows the buffer only shared, so whoever holds a slice of
    /// its data, and the buffer, keeps it. What it shares keeps the whole
    /// storage alive while it is shared, however short, so a reader shares
    /// the pieces it fenced, which are at least half of the storage, and
    /// copies others.
    #[inline]
    pub fn share(&self, bytes: &[u8]) -> Option<SharedBuffer> {
        let length = bytes.len();
        // Where the bytes start in the storage, if they are in it: a slice
        // of the storage's fenced bytes lies wholly before `split`, and a
        // slice of anything else, alive and so elsewhere, does not.
        let start = (bytes.as_ptr() as usize).wrapping_sub(self.base().0.as_ptr() as usize);
        if bytes.is_empty() || start >= self.split || length > self.split - start {
            return None;
        }
        // A pool's slot, fenced while its pool had a slot free, is shared
        // only while it still has one, by the rule `keep` follows.
        if let Owner::Pool(slot) = &*self.storage.owner
            && !slot.keeps()
        {
            return None;
        }
        // SAFETY: `start` is within the storage, before `split`.
        let address = unsafe { self.base().add(start) };
        Some(SharedBuffer {
            owner: core::mem::ManuallyDrop::new(self.storage.owner.share()),
            address: BytePointer(address),
            length,
        })
    }

    /// Lend the spare room, as [`lend`](Self::lend) does without a limit, as
    /// `target`'s storage, reusing `target` in place: what it held before is
    /// dropped, its data with it. `target` is empty, offering reads all of
    /// the loan: a reader given it can reach only the loan's window, never
    /// the lender's data, whatever it does with it. The loan's bytes are its
    /// room, to be overwritten. Room it needs beyond the window moves its own
    /// data to storage of its own, leaving the window, and a piece taken from
    /// it is copied. An owner that lends to the same buffer for each read,
    /// and takes it back with [`restore_from`](Self::restore_from), builds no
    /// buffer per read.
    ///
    /// ```rust
    /// use base_buffer::StreamBuffer;
    ///
    /// let mut input = StreamBuffer::new();
    /// input.extend(b"checked");
    /// let mut read = StreamBuffer::new();
    /// input.lend_to(&mut read);
    /// read.extend(b", more");
    /// // Nothing done with `read` reaches the input's data.
    /// read.data_mut().fill(b'x');
    /// read.clear();
    /// read.extend(b", more");
    /// assert!(input.restore_from(&mut read));
    /// assert_eq!(input.data(), b"checked, more");
    /// ```
    #[inline]
    pub fn lend_to(&mut self, target: &mut StreamBuffer) {
        // Never empty: the room lent is at least the read size.
        let loan = self.lend(usize::MAX);
        let length = loan.length;
        target.storage = loan;
        target.borrowed = true;
        target.lent = 0;
        target.head = 0;
        target.tail = 0;
        target.end = length;
        target.offered = 0;
        target.split = 0;
        target.initialized = length;
        target.read_size = length;
        target.reserved = 0;
        target.front = 0;
        target.idle = 0;
        if target.provider.is_some() {
            target.provider = None;
        }
    }

    /// Take back the loan [`lend_to`](Self::lend_to) gave `target` and add
    /// the data it holds from the loan's start after the data, as
    /// [`restore`](Self::restore) does, in place when the loan is this
    /// buffer's room still, leaving `target` empty, without storage; `false`,
    /// leaving both as they are, when `target` holds no loan or not its data
    /// there, having moved it to storage of its own or consumed some of its
    /// front, for the owner to copy its data instead. A `target` cleared
    /// keeps its loan, so a read whose data the owner discards gives the
    /// room back with `clear` and then `restore_from`, committing nothing.
    #[inline]
    pub fn restore_from(&mut self, target: &mut StreamBuffer) -> bool {
        if !target.borrowed || target.head != 0 {
            return false;
        }
        let n = target.tail;
        let in_place = self.lent_here(&target.storage);
        // The target is left empty, without storage, before anything that
        // may panic, so that it never reaches the loan once it is gone.
        let loan = core::mem::take(&mut target.storage);
        target.borrowed = false;
        target.tail = 0;
        target.end = 0;
        target.offered = 0;
        target.initialized = 0;
        if in_place {
            self.end = self.capacity();
            self.tail += n;
            self.offered = self.tail;
            self.lent = 0;
        } else {
            self.restore(loan, n);
        }
        true
    }
}

impl From<Vec<u8>> for StreamBuffer {
    /// A buffer whose storage is the vector and whose data its bytes, reading
    /// 16 KiB at a time once it needs more room, as
    /// [`adopt`](StreamBuffer::adopt) takes it; an empty vector is dropped,
    /// leaving a new buffer.
    fn from(data: Vec<u8>) -> Self {
        let mut buffer = Self::new();
        buffer.adopt(data);
        buffer
    }
}

// A buffer keeps its invariants across a panic: its methods check what they
// are given before changing anything, a block that cannot grow is left whole,
// and a reader's closure that panics leaves nothing marked filled. A pool
// slot's bytes are cells only so that slots can be written separately, and
// the pool changes a slot's ownership in single atomic operations, so nothing
// a panic interrupts is observable afterwards. The automatic traits are lost
// only through those cells.
impl UnwindSafe for StreamBuffer {}
impl RefUnwindSafe for StreamBuffer {}

impl fmt::Debug for StreamBuffer {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("StreamBuffer")
            .field("data", &self.data())
            .field("room", &(self.end - self.tail))
            .field("capacity", &self.capacity())
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests;
