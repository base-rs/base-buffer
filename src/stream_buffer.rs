// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

use crate::{
    SharedBytes,
    block::{Block, BytePointer},
    shared_bytes::bounded,
};
use base_scheduler::{BufferLease, FrozenBuffer, HeapBufferPool, IoBuf, IoBufMut};
use std::{
    fmt,
    panic::{RefUnwindSafe, UnwindSafe},
    ptr::NonNull,
    sync::Arc,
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
const SHRINK_AFTER: u8 = 16;

// Storage larger than this is returned to the size the buffer keeps whenever
// its data empties, however recently it was needed, bounding what an idle
// owner keeps. Unit tests use a smaller limit, so that they reach it quickly,
// under Miri too.
#[cfg(not(test))]
const KEPT_LIMIT: usize = 4 << 20;
#[cfg(test)]
const KEPT_LIMIT: usize = 64 << 10;

/// A reusable buffer for the data of a sequential byte source, which its
/// owner keeps across reads: one contiguous region of storage with a cursor,
/// data from the front of the cursor to its back, and spare room after it.
///
/// A reader fills the spare room, with [`spare_up_to`](Self::spare_up_to) and
/// [`filled`](Self::filled), or [`read_from`](Self::read_from), and a
/// consumer parses the [`data`](Self::data) in place, changes it in place with
/// [`data_mut`](Self::data_mut), and [`advance`](Self::advance)s past what it
/// used. Data that must outlive the buffer's next use leaves it with
/// [`take_front`](Self::take_front), as [`SharedBytes`]: shared without a copy
/// when the piece is large, at least 512 bytes and half of the storage, and
/// copied otherwise, so that a piece kept long does not keep much more storage
/// alive. A completion-based read borrows the spare room as an owned
/// [`StreamBufferLoan`] with [`lend`](Self::lend), and the bytes it read join
/// the data with [`restore`](Self::restore).
///
/// The storage is a heap block, or, with [`with_pool`](Self::with_pool), a
/// pool slot when one is free and large enough. Reading the data, filling the
/// spare room and advancing perform no atomic operation; sharing performs one
/// per piece handed out. Its first storage holds what its first use asks for,
/// such as a read's room up to a limit, so that a buffer created for a small
/// message allocates no more, and grows to the read size, at least, when a
/// later use asks for more. An emptied buffer starts again at the front of
/// its storage once nothing else holds it. Storage grown past twice its read
/// size is kept while it keeps being needed, and returned to that size once
/// the buffer has emptied several times without needing it, or at once when
/// it is larger than 4 MiB. A vector given with [`adopt`](Self::adopt), or
/// converted with `From`, becomes the storage itself when the buffer has no
/// data, without a copy.
///
/// Making room may move the data to the front of its storage or to new
/// storage: what the buffer keeps is the data's contents and order, never its
/// address, so a slice of [`data`](Self::data) is good only until the buffer
/// is next changed, and data that must stay where it is, unchanged, leaves
/// the buffer as [`SharedBytes`].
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
    storage: Storage,
    // The storage's first byte. For a pool slot, it is derived once, from the
    // lease, when the slot is taken, and every access to the slot after that,
    // the buffer's and its loans', derives from it.
    base: BytePointer,
    // The data is `head..tail`; the spare room is `tail..end`.
    head: usize,
    tail: usize,
    // The end of the room the buffer may write: the storage's capacity, or
    // `tail` while a loan holds the room after it.
    end: usize,
    // The end of the room last offered to a read, which `filled` may mark as
    // data; `tail` when none is offered.
    offered: usize,
    // Bytes before this may be held by others, shared pieces or a pool
    // lease's split views, and are never written again until the storage is
    // reclaimed. For a pool lease, it is where the lease's range starts, and
    // the buffer writes the slot only within that range.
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
    // Emptyings in a row that found no data past twice the size the buffer
    // keeps, while its storage is larger than that.
    idle: u8,
    pool: Option<HeapBufferPool>,
}

// The storage a buffer holds. A pool slot's size is recorded when the slot
// is taken, since the buffer's pool may since have changed.
enum Storage {
    None,
    Block(Block),
    Lease(BufferLease, usize),
    // A pool slot whose lease is lent: a view of the slot's front keeps the
    // data alive, and nobody writes it.
    Lent(FrozenBuffer, usize),
    // A vector given to the buffer, written as a heap block is: through the
    // address taken from it when it was given, after the ranges it shared or
    // lent, which hold the `Arc` too. Its length is the data it was given
    // with, and nothing reads the vector's own length after that.
    Vector(Arc<Vec<u8>>),
    // Another buffer's spare room, lent: only the loan reaches it, so the
    // buffer writes all of it, and none of the lender's data before it.
    // Pieces of it are copied rather than shared, and it is never lent on.
    Loan(StreamBufferLoan),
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
            storage: Storage::None,
            base: BytePointer::DANGLING,
            head: 0,
            tail: 0,
            end: 0,
            offered: 0,
            split: 0,
            initialized: 0,
            read_size,
            reserved: 0,
            front: 0,
            idle: 0,
            pool: None,
        }
    }

    /// Take storage from `pool`'s slots when one is free and large enough,
    /// and from the heap otherwise, without waiting. A slot returns to the
    /// pool when the buffer is cleared and nothing it shared or lent holds it.
    /// Storage the buffer holds already, from the heap or another pool, is
    /// kept until the buffer releases it; storage taken later comes from
    /// `pool`.
    pub fn with_pool(mut self, pool: HeapBufferPool) -> Self {
        self.pool = Some(pool);
        self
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
        match &self.storage {
            Storage::None => 0,
            Storage::Block(block) => block.capacity(),
            Storage::Lease(_, size) | Storage::Lent(_, size) => *size,
            Storage::Vector(vector) => vector.capacity(),
            Storage::Loan(loan) => loan.length,
        }
    }

    /// The data, in place.
    #[inline]
    pub fn data(&self) -> &[u8] {
        // SAFETY: `head..tail` is initialized and within the storage, which
        // no other holder writes; an empty range may be at a dangling
        // address.
        unsafe { std::slice::from_raw_parts(self.base.add(self.head).as_ptr(), self.len()) }
    }

    /// The data, mutable in place, as a decoder unmasking a message needs.
    /// Data in a pool slot outside the range the buffer's lease holds, which
    /// a loan of the slot leaves behind, is first moved to other storage.
    #[inline]
    pub fn data_mut(&mut self) -> &mut [u8] {
        self.offered = self.tail;
        if self.head < self.tail
            && (self.head < self.split || matches!(self.storage, Storage::Lent(..)))
        {
            let length = self.len();
            self.relocate(length, 0, self.size_for(length, 0));
        }
        // SAFETY: `head..tail` is initialized, within the storage, and the
        // buffer's alone to write: in a heap block, at or after `split`,
        // before which shared pieces lie, and in a pool slot, within the
        // lease's range, which starts at `split`; lent room lies after it.
        // Nothing else reads or writes it while the borrow lasts.
        unsafe { std::slice::from_raw_parts_mut(self.base.add(self.head).as_ptr(), self.len()) }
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
        unsafe { std::slice::from_raw_parts_mut(self.base.add(self.tail).as_ptr(), size) }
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
            std::ptr::copy_nonoverlapping(
                bytes.as_ptr(),
                self.base.add(self.tail).as_ptr(),
                length,
            );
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
        // Every later access to the vector's bytes derives from this address,
        // taken without a reference to them, so moving the vector into its
        // `Arc` does not invalidate it.
        let base = BytePointer(NonNull::new(data.as_mut_ptr()).expect("a vector's address"));
        self.release();
        self.storage = Storage::Vector(Arc::new(data));
        self.base = base;
        self.tail = length;
        self.end = self.capacity();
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
    /// buffer's next use. The piece is shared without a copy when it is at
    /// least 512 bytes and half of the storage, so that it keeps alive at
    /// most about twice its length, and copied into a heap block of its own
    /// otherwise. Empty when there is no data or `n` is 0.
    #[inline(always)]
    pub fn take_front(&mut self, n: usize) -> SharedBytes {
        self.offered = self.tail;
        let n = n.min(self.len());
        if n == 0 {
            return SharedBytes::default();
        }
        let piece = if n >= SHARE_FLOOR
            && bounded(n, self.capacity())
            && !matches!(self.storage, Storage::Loan(_))
        {
            self.share_front(n)
        } else {
            SharedBytes::copy(&self.data()[..n])
        };
        self.head += n;
        if self.head == self.tail {
            self.emptied();
        }
        piece
    }

    // The first `n` bytes of the data, shared without a copy; the buffer
    // never writes them again until nothing else holds them.
    fn share_front(&mut self, n: usize) -> SharedBytes {
        // SAFETY: `head` is within the storage.
        let address = unsafe { self.base.add(self.head) };
        let capacity = self.capacity();
        match &mut self.storage {
            Storage::Block(block) => {
                // Never below a fence before it.
                self.split = self.split.max(self.head + n);
                SharedBytes::from_block(block.share(), address, n)
            }
            Storage::Lease(lease, _) => {
                // The view covers the lease's range up to the piece's end;
                // a piece before the lease's range, left there by a loan,
                // needs only a holder of the slot.
                let upto = (self.head + n).max(self.split);
                let view = lease.split_to(upto - self.split);
                self.split = upto;
                SharedBytes::from_slot(view, capacity, address, n)
            }
            Storage::Lent(frozen, _) => {
                SharedBytes::from_slot(frozen.clone(), capacity, address, n)
            }
            Storage::Vector(vector) => {
                self.split = self.split.max(self.head + n);
                SharedBytes::from_vector(Arc::clone(vector), address, n)
            }
            Storage::Loan(_) => unreachable!("pieces of a loan are copied"),
            Storage::None => unreachable!("data without storage"),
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
        match self.storage {
            Storage::Lease(..) | Storage::Lent(..) => self.release(),
            Storage::Block(_) | Storage::Vector(_)
                if self.capacity() > self.read_size.saturating_mul(2) =>
            {
                self.idle = 0;
                self.return_storage(self.read_size, true);
            }
            _ => self.emptied(),
        }
    }

    /// Lend the spare room, of the read size or the room reserved, as an
    /// owned buffer, for a completion-based read; give it back with
    /// [`restore`](Self::restore).
    #[inline]
    pub fn lend(&mut self) -> StreamBufferLoan {
        self.lend_up_to(usize::MAX)
    }

    /// Lend at most `limit` bytes of spare room, as [`lend`](Self::lend)
    /// does. The buffer writes after its data again once the loan is
    /// restored; until then, writing moves its data to other storage. An
    /// empty loan holds no storage.
    pub fn lend_up_to(&mut self, limit: usize) -> StreamBufferLoan {
        let size = self.offer(limit);
        if size != 0 && matches!(self.storage, Storage::Loan(_)) {
            // A loan is not lent on: the data moves to storage of its own.
            let length = self.len();
            self.relocate(length, size, self.size_for(length, size));
        }
        if size == 0 {
            return StreamBufferLoan {
                owner: None,
                address: BytePointer::DANGLING,
                length: 0,
            };
        }
        if self.end - self.tail < size {
            self.make_room(size);
        }
        self.initialize(self.tail + size);
        // SAFETY: `tail` is within the storage.
        let address = unsafe { self.base.add(self.tail) };
        let owner = match &self.storage {
            Storage::Block(block) => LoanOwner::Block(block.share()),
            Storage::Vector(vector) => LoanOwner::Vector(Arc::clone(vector)),
            _ => self.lend_lease(),
        };
        self.end = self.tail;
        self.offered = self.tail;
        StreamBufferLoan {
            owner: Some(owner),
            address: BytePointer(address),
            length: size,
        }
    }

    // The owner of a loan from a pool slot: the data stays behind in a view
    // of the slot's front, and the lease, holding the room after it, goes
    // with the loan.
    fn lend_lease(&mut self) -> LoanOwner {
        let Storage::Lease(mut lease, slot) = std::mem::replace(&mut self.storage, Storage::None)
        else {
            unreachable!("room made in writable storage of its own")
        };
        let view = lease.split_to(self.tail - self.split);
        self.split = self.tail;
        self.storage = Storage::Lent(view, slot);
        LoanOwner::Lease(lease)
    }

    /// Add the first `n` bytes of a loan, which a read filled, after the
    /// data: in place when the buffer has not moved on since lending it, and
    /// copied otherwise, as for a loan from another buffer. Bytes are added
    /// even when the buffer was [cleared](Self::clear) since, after whatever
    /// data it holds now.
    ///
    /// # Panics
    ///
    /// When `n` is longer than the loan.
    pub fn restore(&mut self, loan: StreamBufferLoan, n: usize) {
        assert!(n <= loan.length, "restored past the lent room");
        if !self.lent_here(&loan) {
            self.extend(&loan.as_ref()[..n]);
            return;
        }
        if let Some(LoanOwner::Lease(lease)) = loan.owner
            && let Storage::Lent(_, slot) = self.storage
        {
            // The lease takes over from the view that kept the data.
            self.storage = Storage::Lease(lease, slot);
        }
        self.end = self.capacity();
        self.tail += n;
        self.offered = self.tail;
    }

    // Whether `loan` is this buffer's room still: lent from its storage, as
    // the same block, vector or pool slot holds it, and right after the data,
    // which has not moved on since. Lying wholly within the storage, a loan
    // at the right address can be no other storage's, even where the
    // storage's end is another allocation's start, as a full vector's may be.
    #[inline]
    fn lent_here(&self, loan: &StreamBufferLoan) -> bool {
        // SAFETY: `tail` is within the storage, or 0 with none.
        let here = unsafe { self.base.add(self.tail) };
        self.end == self.tail
            && loan.address.0 == here
            && loan.length <= self.capacity() - self.tail
            && match (&loan.owner, &self.storage) {
                (Some(LoanOwner::Block(lent)), Storage::Block(block)) => lent.same(block),
                (Some(LoanOwner::Vector(lent)), Storage::Vector(vector)) => {
                    Arc::ptr_eq(lent, vector)
                }
                (Some(LoanOwner::Lease(_)), Storage::Lent(..)) => true,
                _ => false,
            }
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
                std::ptr::write_bytes(
                    self.base.add(self.initialized).as_ptr(),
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
    fn reclaim(&mut self) -> bool {
        let reclaimed = match &mut self.storage {
            Storage::Block(block) => {
                (self.split == 0 && self.end == block.capacity()) || block.is_unique()
            }
            // `get_mut` acquires every other holder's release of the vector.
            Storage::Vector(vector) => {
                (self.split == 0 && self.end == vector.capacity()) || Arc::get_mut(vector).is_some()
            }
            // A lease may take back its whole slot only with no data, since
            // the bytes its split views covered are unspecified once it does.
            Storage::Lease(lease, _) => self.head == self.tail && lease.reclaim(),
            // Only the loan reaches its room.
            Storage::Loan(_) => true,
            Storage::Lent(..) | Storage::None => false,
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
    // storage, a block or a vector, the buffer alone holds, not lent and not
    // grown past what it keeps, and a pool lease from which nothing was
    // split, so that it still covers its whole slot, not lent. The rest is
    // out of line.
    #[inline]
    fn emptied(&mut self) {
        if self.split == 0 {
            let front = match &self.storage {
                Storage::Block(_) | Storage::Vector(_) | Storage::Loan(_) => {
                    let capacity = self.capacity();
                    self.end == capacity
                        && capacity <= self.read_size.max(self.reserved).saturating_mul(2)
                }
                Storage::Lease(_, slot) => self.end == *slot,
                Storage::Lent(..) | Storage::None => false,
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
                if let Storage::Block(block) = &mut self.storage {
                    block.resize(kept);
                    self.base = block.bytes();
                    self.end = block.capacity();
                    self.initialized = self.initialized.min(self.end);
                } else {
                    self.release();
                }
            }
        } else if shrink {
            // Others hold heap storage too large to keep; they free it. A
            // pool lease never shrinks, and is kept, writing after what it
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
        if !matches!(self.storage, Storage::Block(_) | Storage::Vector(_)) || capacity <= twice {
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

    // Drop the storage, keeping no data.
    fn release(&mut self) {
        self.storage = Storage::None;
        self.base = BytePointer::DANGLING;
        self.front = 0;
        self.head = 0;
        self.tail = 0;
        self.end = 0;
        self.offered = 0;
        self.split = 0;
        self.initialized = 0;
    }

    // Make room for `room` bytes after the data: in place when nothing else
    // holds the storage, moving the data to its front and growing a heap
    // block as needed, or within a pool lease's range, moving the data to its
    // start, and in new storage otherwise, to which the data moves.
    #[cold]
    fn make_room(&mut self, room: usize) {
        // Whether the storage was needed lately, before this need counts.
        let needed = self.idle == 0;
        // Storage that must make room is needed, whether or not it grows.
        self.idle = 0;
        if let Storage::None = self.storage {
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
            let compact = match self.storage {
                Storage::Block(_) => self.head > 0 && length <= self.head,
                Storage::Vector(_) | Storage::Loan(_) if fits => self.head > 0,
                // A pool slot, or a vector, too small for the room: a vector
                // is not grown, since its allocation is not a block's.
                _ => {
                    self.relocate(length, room, size);
                    return;
                }
            };
            if compact {
                // SAFETY: both ranges are within the storage, which nothing
                // else holds; `copy` allows them to overlap.
                unsafe {
                    std::ptr::copy(
                        self.base.add(self.head).as_ptr(),
                        self.base.0.as_ptr(),
                        length,
                    );
                }
                self.head = 0;
                self.tail = length;
                self.offered = length;
                self.front = 0;
            }
            if matches!(self.storage, Storage::Block(_)) && self.capacity() - self.tail < room {
                // Sized for the data where it is, after the room before it.
                let size = self.size_for(self.tail, room);
                let Storage::Block(block) = &mut self.storage else {
                    unreachable!("a block")
                };
                block.resize(size);
                self.base = block.bytes();
                self.end = block.capacity();
            }
            return;
        }
        if let Storage::Lease(_, slot) = self.storage
            && self.head > self.split
            && slot - self.split - length >= room
        {
            // SAFETY: both ranges are within the lease's range, which only
            // the buffer writes; `copy` allows them to overlap.
            unsafe {
                std::ptr::copy(
                    self.base.add(self.head).as_ptr(),
                    self.base.add(self.split).as_ptr(),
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
        let size = match self.storage {
            Storage::Block(_) | Storage::Vector(_) if needed && self.capacity() <= KEPT_LIMIT => {
                size.max(self.capacity())
            }
            _ => size,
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

    // Move the data to new storage with room for `room` bytes after it: a
    // pool slot when one is free and large enough, and a heap block
    // otherwise.
    // A heap block holds `size` bytes.
    fn relocate(&mut self, length: usize, room: usize, size: usize) {
        let lease = self
            .pool
            .as_ref()
            .filter(|pool| length + room <= pool.buffer_size())
            .and_then(HeapBufferPool::try_acquire);
        let (storage, base, initialized) = match lease {
            Some(mut lease) => {
                let slot = lease.as_ref().len();
                // Every later access to the slot derives from this address,
                // and the lease is not borrowed again.
                let base = BytePointer(std::ptr::NonNull::from(lease.as_mut()).cast());
                (Storage::Lease(lease, slot), base, slot)
            }
            None => {
                let block = Block::allocate(size);
                let base = block.bytes();
                (Storage::Block(block), base, 0)
            }
        };
        // SAFETY: the data is initialized and within the old storage, still
        // held; the new storage has room for it, and nothing else reaches
        // either range.
        unsafe {
            std::ptr::copy_nonoverlapping(
                self.base.add(self.head).as_ptr(),
                base.0.as_ptr(),
                length,
            );
        }
        self.storage = storage;
        self.base = base;
        self.head = 0;
        self.front = 0;
        self.tail = length;
        self.split = 0;
        self.initialized = initialized.max(length);
        self.end = self.capacity();
        self.offered = length;
    }
}

impl From<StreamBufferLoan> for StreamBuffer {
    /// A buffer whose storage is another buffer's lent spare room, empty,
    /// offering reads all of it: a reader given it can reach only that room,
    /// never the lender's data, whatever it does with the buffer. Room it
    /// needs beyond the loan moves its own data to storage of its own,
    /// leaving the loan, and a piece taken from it is copied. Its owner gives
    /// it back with [`take_loan`](StreamBuffer::take_loan) and
    /// [`restore`](StreamBuffer::restore), committing what was read in
    /// place; a buffer dropped or leaked instead commits nothing.
    ///
    /// ```rust
    /// use base_buffer::StreamBuffer;
    ///
    /// let mut input = StreamBuffer::new();
    /// input.extend(b"checked");
    /// let mut read = StreamBuffer::from(input.lend_up_to(64));
    /// read.extend(b", more");
    /// // Nothing done with `read` reaches the input's data.
    /// read.data_mut().fill(b'x');
    /// read.clear();
    /// read.extend(b", more");
    /// let (loan, n) = read.take_loan().unwrap();
    /// input.restore(loan, n);
    /// assert_eq!(input.data(), b"checked, more");
    /// ```
    fn from(loan: StreamBufferLoan) -> Self {
        if loan.length == 0 {
            return Self::new();
        }
        Self {
            base: loan.address,
            head: 0,
            tail: 0,
            end: loan.length,
            offered: 0,
            split: 0,
            initialized: loan.length,
            read_size: loan.length,
            reserved: 0,
            front: 0,
            idle: 0,
            pool: None,
            storage: Storage::Loan(loan),
        }
    }
}

impl StreamBuffer {
    /// Take the loan a buffer was built over back, with the length of the
    /// data it holds from the loan's start, for the lender to
    /// [`restore`](Self::restore), leaving the buffer empty; `None`, leaving
    /// the buffer as it is, when it no longer holds its data there, having
    /// moved it to storage of its own or consumed some of its front, or was
    /// built otherwise, for the lender to copy its data instead.
    pub fn take_loan(&mut self) -> Option<(StreamBufferLoan, usize)> {
        if self.head != 0 || !matches!(self.storage, Storage::Loan(_)) {
            return None;
        }
        let length = self.tail;
        let Storage::Loan(loan) = std::mem::replace(&mut self.storage, Storage::None) else {
            unreachable!("a loan")
        };
        self.release();
        Some((loan, length))
    }
}

impl StreamBuffer {
    /// Let [`share`](Self::share) share the data's bytes in `piece` without a
    /// copy, when they are large enough to share as
    /// [`take_front`](Self::take_front) would share them, at least 512 bytes
    /// and half of the storage, in heap storage: the buffer never writes the
    /// data before the piece's end again until nothing shares it, moving its
    /// data to other storage first should it need to. A reader that hands out
    /// what it read by reference fences what may be kept, so that whoever
    /// holds the reference keeps it without a copy.
    ///
    /// `prefix` is written right before the piece and fenced with it, when
    /// there is room for it that is the buffer's alone: the data before the
    /// piece, or bytes before the data that were consumed and are not
    /// shared. A reader that frames what it hands out, as a WebSocket
    /// decoder writing the header a server sends a message with, shares
    /// frame and piece as one with `share`. Returns how many bytes of
    /// `prefix` it wrote, all or none, or `None` when it fenced nothing, in
    /// which case `share` declines the piece unless it lies before the end
    /// of a piece fenced earlier.
    ///
    /// # Panics
    ///
    /// When `piece` is not within the data.
    #[inline]
    pub fn fence(&mut self, piece: std::ops::Range<usize>, prefix: &[u8]) -> Option<usize> {
        assert!(
            piece.start <= piece.end && piece.end <= self.len(),
            "fencing past the data"
        );
        let length = piece.end - piece.start;
        // Decided here for most pieces: one shorter than half the room
        // written is shorter than half the storage, and far from all of it.
        if length < SHARE_FLOOR || length.saturating_mul(2) < self.end {
            return None;
        }
        self.fence_slowly(piece, prefix)
    }

    /// The length below which [`fence`](Self::fence) fences no piece of the
    /// data as the storage is now: a reader keeps shorter pieces it finds by
    /// copying them, without fencing them first. Storage of a kind it does
    /// not fence, a pool slot's or a loan's, it fences no piece of at all,
    /// however long; the floor is the same, so that it is told without
    /// asking what the storage is, which a reader asking for every piece it
    /// finds would pay for each.
    #[inline]
    pub fn fence_floor(&self) -> usize {
        // As `fence` rejects a piece at once: no fenced piece is shorter,
        // since the room written is never more than the storage.
        SHARE_FLOOR.max(self.end.div_ceil(2))
    }

    fn fence_slowly(&mut self, piece: std::ops::Range<usize>, prefix: &[u8]) -> Option<usize> {
        if !bounded(piece.end - piece.start, self.capacity())
            || !matches!(self.storage, Storage::Block(_) | Storage::Vector(_))
        {
            return None;
        }
        // The prefix goes in the bytes right before the piece when none of
        // them is shared: before `split` they may be, and from it on they
        // are the data, or bytes consumed from it, which were initialized as
        // data and which nothing else holds.
        let at = self.head + piece.start;
        let written = match at.checked_sub(prefix.len()) {
            Some(from) if from >= self.split => {
                // SAFETY: `from..at` is within the storage, initialized, and
                // the buffer's alone to write, as above; `prefix` cannot be
                // in it while the buffer is borrowed exclusively.
                unsafe {
                    std::ptr::copy_nonoverlapping(
                        prefix.as_ptr(),
                        self.base.add(from).as_ptr(),
                        prefix.len(),
                    );
                }
                prefix.len()
            }
            _ => 0,
        };
        self.split = self.split.max(self.head + piece.end);
        Some(written)
    }

    /// Share `bytes`, with the `before` bytes right before them, beyond the
    /// buffer's next change without a copy, when they lie before the end of
    /// what the buffer [fenced](Self::fence), in its own heap storage: a
    /// fenced piece, as a prefix it wrote with a piece lies, any part of one,
    /// or data before one, which fencing a piece leaves unwritten too;
    /// `None` otherwise, whatever they are a slice of, for the caller to copy
    /// them. It borrows the buffer only shared, so whoever holds a slice of
    /// its data, and the buffer, keeps it. What it shares keeps the whole
    /// storage alive while it is shared, however short, so a reader shares
    /// the pieces it fenced, which are at least half of the storage, and
    /// copies others.
    pub fn share(&self, bytes: &[u8], before: usize) -> Option<SharedBytes> {
        let length = bytes.len().checked_add(before)?;
        // Where the bytes start in the storage, if they are in it: a slice
        // of the storage's fenced bytes lies wholly before `split`, and a
        // slice of anything else, alive and so elsewhere, does not.
        let start = (bytes.as_ptr() as usize)
            .wrapping_sub(self.base.0.as_ptr() as usize)
            .wrapping_sub(before);
        if bytes.is_empty() || start >= self.split || length > self.split - start {
            return None;
        }
        // SAFETY: `start` is within the storage, before `split`.
        let address = unsafe { self.base.add(start) };
        match &self.storage {
            Storage::Block(block) => Some(SharedBytes::from_block(block.share(), address, length)),
            Storage::Vector(vector) => Some(SharedBytes::from_vector(
                Arc::clone(vector),
                address,
                length,
            )),
            _ => None,
        }
    }

    /// Lend the spare room, as [`lend`](Self::lend) does, as `target`'s
    /// storage, as `*target = StreamBuffer::from(self.lend())` does, but
    /// reusing `target` in place: what it held before is dropped, its data
    /// with it. An owner that lends to the same buffer for each read, and
    /// takes it back with [`restore_from`](Self::restore_from), builds no
    /// buffer per read.
    #[inline]
    pub fn lend_to(&mut self, target: &mut StreamBuffer) {
        // Never empty: the room lent is at least the read size.
        let loan = self.lend();
        let length = loan.length;
        target.base = loan.address;
        target.storage = Storage::Loan(loan);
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
        if target.pool.is_some() {
            target.pool = None;
        }
    }

    /// Take back the loan `target` was built over and add the data it holds
    /// from the loan's start after the data, as
    /// [`take_loan`](Self::take_loan) and then [`restore`](Self::restore)
    /// do, in place when the loan is this buffer's room still, leaving
    /// `target` empty, without storage; `false`, leaving both as they are,
    /// when `target` holds no loan or not its data there, for the owner to
    /// copy its data instead.
    #[inline]
    pub fn restore_from(&mut self, target: &mut StreamBuffer) -> bool {
        let Storage::Loan(loan) = &target.storage else {
            return false;
        };
        if target.head != 0 {
            return false;
        }
        let n = target.tail;
        let in_place = !matches!(loan.owner, Some(LoanOwner::Lease(_))) && self.lent_here(loan);
        // The target is left empty, without storage, before anything that
        // may panic, so that it never reaches the loan once it is gone.
        let Storage::Loan(loan) = std::mem::replace(&mut target.storage, Storage::None) else {
            unreachable!("a loan")
        };
        target.base = BytePointer::DANGLING;
        target.tail = 0;
        target.end = 0;
        target.offered = 0;
        target.initialized = 0;
        if in_place {
            self.end = self.capacity();
            self.tail += n;
            self.offered = self.tail;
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
impl UnwindSafe for StreamBufferLoan {}
impl RefUnwindSafe for StreamBufferLoan {}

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

/// Spare room of a [`StreamBuffer`], lent as an owned buffer for a
/// completion-based read, which keeps its storage alive however long the read
/// takes, even after the buffer is dropped. Give it back with
/// [`StreamBuffer::restore`], with how many bytes were read.
pub struct StreamBufferLoan {
    owner: Option<LoanOwner>,
    address: BytePointer,
    length: usize,
}

// What keeps a loan's room alive.
enum LoanOwner {
    // Held only to keep the block alive; the room is reached through the
    // loan's address.
    Block(#[allow(dead_code)] Block),
    // Held only to keep a given vector alive, as a block is.
    Vector(#[allow(dead_code)] Arc<Vec<u8>>),
    // The slot's lease, whose range starts at the room: the buffer keeps the
    // data before it in a view.
    Lease(#[allow(dead_code)] BufferLease),
}

impl AsRef<[u8]> for StreamBufferLoan {
    fn as_ref(&self) -> &[u8] {
        // SAFETY: the owner keeps the room alive and initialized, and only the
        // loan reaches it until it is restored or dropped; an empty loan has
        // a dangling address and no bytes.
        unsafe { std::slice::from_raw_parts(self.address.0.as_ptr(), self.length) }
    }
}

impl AsMut<[u8]> for StreamBufferLoan {
    fn as_mut(&mut self) -> &mut [u8] {
        // SAFETY: as for `as_ref`, with the loan borrowed exclusively.
        unsafe { std::slice::from_raw_parts_mut(self.address.0.as_ptr(), self.length) }
    }
}

// SAFETY: the room stays where it is while the owner, which moves with the
// loan, keeps it alive, and only the loan reaches it until it is restored or
// dropped, including after a read's future is abandoned.
unsafe impl IoBuf for StreamBufferLoan {}
// SAFETY: as for `IoBuf`; the loan is the room's only writer.
unsafe impl IoBufMut for StreamBufferLoan {}

impl fmt::Debug for StreamBufferLoan {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("StreamBufferLoan")
            .field("length", &self.length)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests;
