// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

use crate::block::{Block, BytePointer};
use crate::storage::Owner;
use crate::vector::Vector;
use crate::{IoBuf, IoBufMut, SharedBuffer};
use alloc::vec::Vec;
use core::{
    fmt,
    mem::ManuallyDrop,
    panic::{RefUnwindSafe, UnwindSafe},
    ptr::NonNull,
};

/// A unique, writable window over stable storage, with room before and after
/// it: a segment a protocol writes its payload into and frames in place.
///
/// The window is the bytes: [`data`](Self::data), and what an owned read
/// fills, as an [`IoBufMut`]. Before it is the headroom, into which a layer
/// writes its header with [`prepend`](Self::prepend), and after it the
/// tailroom, which a producer fills with [`tail_mut`](Self::tail_mut) and
/// [`filled`](Self::filled), or a layer its trailer with
/// [`append`](Self::append). Reading a header off the front with
/// [`advance`](Self::advance), or a trailer off the back with
/// [`truncate`](Self::truncate), gives its bytes back to the room.
///
/// The storage is a heap block, a pool's slot or a vector, and moving the
/// buffer never moves it. No other holder reaches the window or its room, so
/// they are writable, though others may hold other parts of the same storage:
/// [`split_to`](Self::split_to) gives disjoint windows of one storage, and a
/// [`StreamBuffer`](crate::StreamBuffer) lends its spare room as one.
/// [`share`](Self::share), or `SharedBuffer::from`, freezes it into a
/// [`SharedBuffer`] without a copy, and [`SharedBuffer::try_unique`] gives the
/// last holder an `OwnedBuffer` back.
///
/// ```rust
/// use base_buffer::OwnedBuffer;
///
/// let mut buffer = OwnedBuffer::with_room(4, 16);
/// buffer.tail_mut()[..5].copy_from_slice(b"hello");
/// buffer.filled(5);
/// buffer.prepend(2).unwrap().copy_from_slice(&[0x81, 5]);
/// assert_eq!(buffer.data(), b"\x81\x05hello");
/// assert_eq!(buffer.headroom(), 2);
/// let shared = buffer.share();
/// assert_eq!(&shared[2..], b"hello");
/// ```
///
/// A buffer holds no bytes inline, so an inline array is no `OwnedBuffer`:
///
/// ```compile_fail
/// use base_buffer::OwnedBuffer;
/// let buffer: OwnedBuffer = [0u8; 16].into();
/// ```
pub struct OwnedBuffer {
    // Dropped by the buffer's own drop, which returns a pool slot inline.
    pub(crate) owner: ManuallyDrop<Owner>,
    // The window's first byte, derived from the storage so that it may be
    // written, and the room around it, all initialized.
    pub(crate) address: BytePointer,
    pub(crate) length: usize,
    pub(crate) headroom: usize,
    pub(crate) tailroom: usize,
}

impl OwnedBuffer {
    /// An empty buffer without storage or room.
    #[inline]
    pub const fn new() -> Self {
        Self {
            owner: ManuallyDrop::new(Owner::Static),
            address: BytePointer::DANGLING,
            length: 0,
            headroom: 0,
            tailroom: 0,
        }
    }

    /// An empty window with `headroom` bytes of room before it and at least
    /// `tailroom` after it, in a heap block of its own, zeroed.
    ///
    /// # Panics
    ///
    /// When the size cannot be represented; when it cannot be allocated, the
    /// allocation error handler is called, as for a vector.
    pub fn with_room(headroom: usize, tailroom: usize) -> Self {
        let size = headroom
            .checked_add(tailroom)
            .expect("buffer size overflow");
        let block = Block::allocate_zeroed(size);
        let bytes = block.bytes();
        let tailroom = block.capacity() - headroom;
        // SAFETY: `headroom` is within the block.
        let address = BytePointer(unsafe { bytes.add(headroom) });
        Self::from_parts(Owner::Block(block), address, 0, headroom, tailroom)
    }

    /// An empty window with room for at least `capacity` bytes after it, in
    /// a heap block of its own, zeroed.
    #[inline]
    pub fn with_capacity(capacity: usize) -> Self {
        Self::with_room(0, capacity)
    }

    // A buffer of `owner`'s storage: the window of `length` bytes at
    // `address`, writable, with `headroom` and `tailroom` bytes around it,
    // all initialized, which no other holder reaches.
    #[inline]
    pub(crate) fn from_parts(
        owner: Owner,
        address: BytePointer,
        length: usize,
        headroom: usize,
        tailroom: usize,
    ) -> Self {
        Self {
            owner: ManuallyDrop::new(owner),
            address,
            length,
            headroom,
            tailroom,
        }
    }

    /// The bytes of the window.
    #[inline]
    pub fn data(&self) -> &[u8] {
        // SAFETY: the window is initialized storage only this buffer
        // reaches, kept alive by its owner; an empty one may be dangling.
        unsafe { core::slice::from_raw_parts(self.address.0.as_ptr(), self.length) }
    }

    /// The bytes of the window, mutable in place.
    #[inline]
    pub fn data_mut(&mut self) -> &mut [u8] {
        // SAFETY: as for `data`, borrowed exclusively.
        unsafe { core::slice::from_raw_parts_mut(self.address.0.as_ptr(), self.length) }
    }

    /// The length of the window.
    #[inline]
    pub fn len(&self) -> usize {
        self.length
    }

    /// Whether the window is empty.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.length == 0
    }

    /// The room before the window.
    #[inline]
    pub fn headroom(&self) -> usize {
        self.headroom
    }

    /// The room after the window.
    #[inline]
    pub fn tailroom(&self) -> usize {
        self.tailroom
    }

    /// The room after the window, for a read or a producer to fill; mark
    /// what it wrote with [`filled`](Self::filled).
    #[inline]
    pub fn tail_mut(&mut self) -> &mut [u8] {
        // SAFETY: the tailroom follows the window, initialized, and only
        // this buffer reaches it.
        unsafe {
            core::slice::from_raw_parts_mut(self.address.add(self.length).as_ptr(), self.tailroom)
        }
    }

    /// Grow the window over the first `n` bytes of the tailroom, after a
    /// producer wrote them.
    ///
    /// # Panics
    ///
    /// When `n` is longer than the tailroom.
    #[inline]
    pub fn filled(&mut self, n: usize) {
        assert!(n <= self.tailroom, "filled past the tailroom");
        self.length += n;
        self.tailroom -= n;
    }

    /// Grow the window over the last `n` bytes of the headroom, and return
    /// them, for a header written in place; `None`, changing nothing, when
    /// the headroom is shorter, for the caller to send the header in a
    /// segment of its own before the window.
    #[inline]
    pub fn prepend(&mut self, n: usize) -> Option<&mut [u8]> {
        if n > self.headroom {
            return None;
        }
        // SAFETY: the headroom's last `n` bytes precede the window.
        self.address =
            BytePointer(unsafe { NonNull::new_unchecked(self.address.0.as_ptr().sub(n)) });
        self.headroom -= n;
        self.length += n;
        // SAFETY: the window's first `n` bytes, initialized room only this
        // buffer reaches.
        Some(unsafe { core::slice::from_raw_parts_mut(self.address.0.as_ptr(), n) })
    }

    /// Grow the window over the first `n` bytes of the tailroom, and return
    /// them, for a trailer written in place; `None`, changing nothing, when
    /// the tailroom is shorter.
    #[inline]
    pub fn append(&mut self, n: usize) -> Option<&mut [u8]> {
        if n > self.tailroom {
            return None;
        }
        let start = self.length;
        self.filled(n);
        // SAFETY: the window's last `n` bytes, initialized room only this
        // buffer reaches.
        Some(unsafe { core::slice::from_raw_parts_mut(self.address.add(start).as_ptr(), n) })
    }

    /// Drop `n` bytes from the front of the window into the headroom, as a
    /// layer reading its header does.
    ///
    /// # Panics
    ///
    /// When `n` is longer than the window.
    #[inline]
    pub fn advance(&mut self, n: usize) {
        assert!(n <= self.length, "advancing past the window");
        // SAFETY: within the window.
        self.address = BytePointer(unsafe { self.address.add(n) });
        self.length -= n;
        self.headroom += n;
    }

    /// Keep only the first `length` bytes of the window, the rest becoming
    /// tailroom, as a read that filled only `length` bytes leaves it, or a
    /// layer reading its trailer off the back; no effect when `length` is
    /// not shorter than the window.
    #[inline]
    pub fn truncate(&mut self, length: usize) {
        if length < self.length {
            self.tailroom += self.length - length;
            self.length = length;
        }
    }

    /// Split off the first `n` bytes of the window, with the headroom before
    /// them, as a buffer of the same storage, keeping the rest without
    /// headroom: two disjoint windows, each writable.
    ///
    /// # Panics
    ///
    /// When `n` is longer than the window.
    pub fn split_to(&mut self, n: usize) -> Self {
        assert!(n <= self.length, "split past the window");
        let front = Self {
            owner: ManuallyDrop::new(self.owner.share()),
            address: self.address,
            length: n,
            headroom: self.headroom,
            tailroom: 0,
        };
        // SAFETY: within the window.
        self.address = BytePointer(unsafe { self.address.add(n) });
        self.length -= n;
        self.headroom = 0;
        front
    }

    /// Freeze the window into a [`SharedBuffer`], without a copy or an
    /// allocation; the room goes with the buffer.
    #[inline]
    pub fn share(self) -> SharedBuffer {
        let mut this = ManuallyDrop::new(self);
        SharedBuffer {
            // SAFETY: the owner is taken once, and the buffer, never dropped,
            // uses it no more.
            owner: ManuallyDrop::new(unsafe { ManuallyDrop::take(&mut this.owner) }),
            address: this.address,
            length: this.length,
        }
    }
}

impl Drop for OwnedBuffer {
    #[inline(always)]
    fn drop(&mut self) {
        crate::storage::drop_owner::<false>(&mut self.owner);
    }
}

impl OwnedBuffer {
    /// Drop the buffer inline wherever it is called, as its drop glue may
    /// not be.
    #[inline(always)]
    pub(crate) fn release(self) {
        let mut this = ManuallyDrop::new(self);
        crate::storage::drop_owner::<false>(&mut this.owner);
    }
}

impl Default for OwnedBuffer {
    fn default() -> Self {
        Self::new()
    }
}

impl From<Vec<u8>> for OwnedBuffer {
    /// The vector's bytes as the window, without a copy and without room:
    /// its spare capacity is uninitialized.
    fn from(mut bytes: Vec<u8>) -> Self {
        let length = bytes.len();
        // Taken without a reference to the bytes, so that moving the vector
        // into its allocation does not invalidate it.
        let address = BytePointer(NonNull::new(bytes.as_mut_ptr()).expect("a vector's address"));
        Self::from_parts(Owner::Vec(Vector::new(bytes)), address, length, 0, 0)
    }
}

impl AsRef<[u8]> for OwnedBuffer {
    #[inline]
    fn as_ref(&self) -> &[u8] {
        self.data()
    }
}

impl AsMut<[u8]> for OwnedBuffer {
    #[inline]
    fn as_mut(&mut self) -> &mut [u8] {
        self.data_mut()
    }
}

// SAFETY: the window stays where it is while the owner, which moves with the
// buffer, keeps its storage alive, and only the buffer reaches it, including
// after an operation's future is abandoned.
unsafe impl IoBuf for OwnedBuffer {}
// SAFETY: as for `IoBuf`; the buffer is the window's only writer.
unsafe impl IoBufMut for OwnedBuffer {}

// The buffer's bytes are reached only through its window, never through its
// owner, which is only shared and dropped, so a panic leaves nothing
// observable broken; the automatic traits are lost only through owners'
// interior mutability.
impl UnwindSafe for OwnedBuffer {}
impl RefUnwindSafe for OwnedBuffer {}

impl fmt::Debug for OwnedBuffer {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OwnedBuffer")
            .field("data", &self.data())
            .field("headroom", &self.headroom)
            .field("tailroom", &self.tailroom)
            .finish_non_exhaustive()
    }
}
