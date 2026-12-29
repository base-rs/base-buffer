// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

use crate::block::{Block, BytePointer, HEADER};
use crate::storage::Owner;
use crate::stream_buffer::SHARE_FLOOR;
use crate::vector::Vector;
use crate::{IoBuf, OwnedBuffer};
use alloc::{boxed::Box, string::String, sync::Arc, vec::Vec};
use core::{
    fmt,
    hash::{Hash, Hasher},
    mem::ManuallyDrop,
    ops::{Bound, Deref, RangeBounds},
    ptr::NonNull,
};

/// A window of bytes shared without copying: a handle, cheap to clone, which
/// many owners can hold at once. The bytes are read-only while they are shared;
/// [`try_unique`](Self::try_unique) makes the only handle writable again.
///
/// A `SharedBuffer` is built without copying its bytes from a static slice, a
/// `Vec<u8>` or `Box<[u8]>`, which it keeps behind an `Arc`, an `Arc<[u8]>`,
/// an `Arc<Vec<u8>>`, any owner of bytes behind an `Arc` with
/// [`from_owner`](Self::from_owner), or an [`OwnedBuffer`], such as a pool's
/// slot, which it keeps without an allocation. A
/// [`StreamBuffer`](crate::StreamBuffer) hands out the data it holds as
/// `SharedBuffer` too, sharing its heap block or pool slot. The address and
/// length are kept beside the owner, so reading the bytes never asks the
/// owner.
///
/// It is an [`IoBuf`], so it can be sent by an owned write, and a
/// [`BufferList`](crate::BufferList) holding it by an owned vectored write.
///
/// ```rust
/// use base_buffer::SharedBuffer;
///
/// let shared = SharedBuffer::from(b"hello".to_vec());
/// let clone = shared.clone();
/// assert_eq!(&clone[..], b"hello");
/// assert_eq!(SharedBuffer::from_static(b"hello"), shared);
/// ```
pub struct SharedBuffer {
    // Dropped by the buffer's own drop, which releases a pool slot inline.
    pub(crate) owner: ManuallyDrop<Owner>,
    pub(crate) address: BytePointer,
    pub(crate) length: usize,
}

impl Clone for SharedBuffer {
    #[inline(always)]
    fn clone(&self) -> Self {
        Self {
            owner: ManuallyDrop::new(self.owner.share()),
            address: self.address,
            length: self.length,
        }
    }
}

impl Drop for SharedBuffer {
    #[inline(always)]
    fn drop(&mut self) {
        crate::storage::drop_owner::<true>(&mut self.owner);
    }
}

/// Drop the buffer a slot holds, if any, leaving it empty, inline wherever
/// it is called, as dropping the slot's value may not be.
#[inline(always)]
pub(crate) fn clear(slot: &mut Option<SharedBuffer>) {
    if let Some(buffer) = slot.take() {
        let mut buffer = ManuallyDrop::new(buffer);
        crate::storage::drop_owner::<true>(&mut buffer.owner);
    }
}

impl SharedBuffer {
    /// Bytes that live for the program, as a static response's.
    pub const fn from_static(bytes: &'static [u8]) -> Self {
        Self {
            owner: ManuallyDrop::new(Owner::Static),
            // SAFETY: a slice's address is never null.
            address: BytePointer(unsafe { NonNull::new_unchecked(bytes.as_ptr().cast_mut()) }),
            length: bytes.len(),
        }
    }

    /// A copy of `bytes`, in a heap block of its own.
    #[inline]
    pub fn copy_from_slice(bytes: &[u8]) -> Self {
        Self::copy(bytes)
    }

    /// Bytes an owner keeps, such as `Bytes`, a `String` or a memory map,
    /// which every clone shares. The owner's bytes at this call are the ones
    /// shared, whatever it returns later.
    pub fn from_owner<T: AsRef<[u8]> + Send + Sync + 'static>(owner: Arc<T>) -> Self {
        let bytes = (*owner).as_ref();
        let (address, length) = (pointer(bytes), bytes.len());
        Self {
            owner: ManuallyDrop::new(Owner::Foreign(owner)),
            address,
            length,
        }
    }

    // A range of a heap block, which no holder writes while it is shared.
    pub(crate) fn from_block(block: Block, address: NonNull<u8>, length: usize) -> Self {
        Self {
            owner: ManuallyDrop::new(Owner::Block(block)),
            address: BytePointer(address),
            length,
        }
    }

    // A copy of `bytes` in a heap block of its own, built where the caller
    // keeps it rather than moved there.
    #[inline]
    pub(crate) fn copy(bytes: &[u8]) -> Self {
        let block = Block::allocate(bytes.len());
        let address = block.bytes().0;
        // SAFETY: the new block holds at least `bytes.len()` bytes, which
        // nothing else reaches.
        unsafe {
            core::ptr::copy_nonoverlapping(bytes.as_ptr(), address.as_ptr(), bytes.len());
        }
        Self::from_block(block, address, bytes.len())
    }

    // Whether these bytes may be kept beyond the call that has them, sharing
    // their storage: abundant storage by its size, when they are at least
    // 512 bytes of storage of at most 64 KiB, or keep at most about twice
    // their length of it alive, bounded storage by its size too, while its
    // provider has storage free, and scarce storage never; a pool's slot by
    // its slab for the first, and by itself for the second (see `KEPT_ANY`).
    // A block's capacity is rounded up to a multiple of its header's 8
    // bytes, so a piece of up to 7 bytes copied into a block of its own is
    // not half of it; a piece that is all of its storage but that rounding counts as
    // all of it, so that it moves on without another copy.
    #[inline]
    pub(crate) fn keeps(&self) -> bool {
        match &*self.owner {
            Owner::Block(block) => kept(self.length, block.capacity()),
            Owner::Pool(slot) => {
                slot.keeps()
                    && ((self.length >= SHARE_FLOOR && slot.allocation() <= KEPT_ANY)
                        || bounded(self.length, slot.capacity()))
            }
            Owner::Slot(slot) => slot.keeps() && kept(self.length, slot.capacity()),
            // A buffer's adopted storage, as a block; a vector given as
            // data is shared in pieces whatever their size.
            Owner::Adopted(vector) => kept(self.length, vector.vector().capacity()),
            _ => true,
        }
    }

    /// The bytes.
    #[inline]
    pub fn as_slice(&self) -> &[u8] {
        // SAFETY: the owner keeps these bytes alive and unchanged while it is
        // held, and moving its handle does not move them: a vector's bytes
        // are on the heap, an `Arc`'s are inside its allocation, a block's or
        // slot's stay where they are while any holder lives, and a static
        // slice's are static. A stream buffer sharing its storage writes it
        // only after the ranges it shared, or once no other holder is left.
        // An owner's `as_ref` may return other bytes later, but the bytes it
        // returned stay valid while it lives, since they were reached through
        // a shared reference to a `Sync` value that nothing can mutate
        // meanwhile.
        unsafe { core::slice::from_raw_parts(self.address.0.as_ptr(), self.length) }
    }

    /// Drop `n` bytes from the front, keeping the owner.
    ///
    /// # Panics
    ///
    /// When `n` is longer than the bytes.
    #[inline]
    pub fn advance(&mut self, n: usize) {
        assert!(
            n <= self.length,
            "advancing past the end of a shared buffer"
        );
        // SAFETY: within the bytes the address refers to, as just checked.
        self.address = BytePointer(unsafe { self.address.add(n) });
        self.length -= n;
    }

    /// Keep only the first `n` bytes, keeping the owner.
    #[inline]
    pub fn truncate(&mut self, n: usize) {
        self.length = self.length.min(n);
    }

    /// Split off the first `n` bytes, which share the owner, keeping the
    /// rest.
    ///
    /// # Panics
    ///
    /// When `n` is longer than the bytes.
    #[inline]
    pub fn split_to(&mut self, n: usize) -> Self {
        assert!(
            n <= self.length,
            "splitting past the end of a shared buffer"
        );
        let mut front = self.clone();
        self.advance(n);
        front.length = n;
        front
    }

    /// A range of the bytes, sharing the owner.
    ///
    /// # Panics
    ///
    /// When the range is outside the bytes.
    pub fn range(&self, range: impl RangeBounds<usize>) -> Self {
        let start = match range.start_bound() {
            Bound::Included(&start) => start,
            Bound::Excluded(&start) => start.checked_add(1).expect("range start overflow"),
            Bound::Unbounded => 0,
        };
        let end = match range.end_bound() {
            Bound::Included(&end) => end.checked_add(1).expect("range end overflow"),
            Bound::Excluded(&end) => end,
            Bound::Unbounded => self.length,
        };
        assert!(
            start <= end && end <= self.length,
            "shared range out of bounds"
        );
        let mut range = self.clone();
        range.advance(start);
        range.length = end - start;
        range
    }

    /// Copy the bytes into an owned buffer, or take the vector when nothing
    /// else shares it and these are all its bytes.
    pub fn into_vec(self) -> Vec<u8> {
        let whole = |vector: &Vec<u8>| {
            self.address.0.as_ptr().cast_const() == vector.as_ptr() && self.length == vector.len()
        };
        match &*self.owner {
            Owner::Vec(vector) | Owner::Adopted(vector) if whole(vector.vector()) => {
                let vector = vector.share();
                drop(self);
                vector
                    .into_inner()
                    .unwrap_or_else(|vector| vector.vector().to_vec())
            }
            Owner::Shared(vector) if whole(vector) => {
                let vector = Arc::clone(vector);
                drop(self);
                Arc::try_unwrap(vector).unwrap_or_else(|vector| vector.as_slice().to_vec())
            }
            _ => self.as_slice().to_vec(),
        }
    }

    /// These bytes, to keep beyond the call that has them: shared without a
    /// copy when that keeps a bounded amount of storage alive, and when
    /// keeping it starves nobody, and copied into a heap block of their own
    /// otherwise. Heap storage, vectors and other owners are shared when the
    /// bytes are at least 512 bytes of storage of at most 64 KiB, or at
    /// least about half of their storage; a pool's slot, while the pool has a
    /// slot free, when they are at least 512 bytes of a slot whose whole slab
    /// is at most 64 KiB, since a piece keeps the slab alive once the pool is
    /// gone, or at least about half of the slot, whatever the slab's size;
    /// storage a ring or device must have back soon is always copied.
    #[inline]
    pub fn keep(self) -> Self {
        if self.keeps() {
            self
        } else {
            Self::copy(self.as_slice())
        }
    }

    /// The bytes as an [`OwnedBuffer`], writable, when this is the only
    /// holder of their storage, a heap block, a vector given as data or a
    /// pool's slot: the last holder of data sent and acknowledged writes it
    /// again. The storage's bytes around the window that are initialized
    /// become its room: none of a heap block's, since a stream buffer leaves
    /// the room after its data uninitialized, so a block framed with room
    /// and shared comes back without its room and is framed apart; a
    /// vector's own bytes before and after the window; all of a pool slot's.
    /// Gives the bytes back unchanged when anything else holds the storage;
    /// for a vector a stream buffer adopted as its storage, whose capacity
    /// past its data is uninitialized; and for static and foreign owners,
    /// whose bytes are never written.
    pub fn try_unique(mut self) -> Result<OwnedBuffer, Self> {
        let start = self.address.0.as_ptr() as usize;
        // The window's address, derived from the storage itself so that it
        // may be written, and the room around it.
        let (address, headroom, tailroom) = match &mut *self.owner {
            Owner::Block(block) if block.is_unique() => (self.address.0, 0, 0),
            Owner::Pool(slot) if slot.is_unique() => {
                let base = slot.base();
                let offset = start - base.as_ptr() as usize;
                // SAFETY: the window is within the slot, at `offset`.
                let address = unsafe { base.add(offset) };
                (address, offset, slot.capacity() - offset - self.length)
            }
            Owner::Slot(slot) if slot.is_unique() => {
                let base = slot.base();
                let offset = start - base.as_ptr() as usize;
                // SAFETY: the window is within the slot, at `offset`.
                let address = unsafe { base.add(offset) };
                (address, offset, slot.capacity() - offset - self.length)
            }
            Owner::Vec(vector) => {
                let Some(vector) = vector.get_mut() else {
                    return Err(self);
                };
                vector_window(vector, start, self.length)
            }
            Owner::Shared(vector) => {
                let Some(vector) = Arc::get_mut(vector) else {
                    return Err(self);
                };
                vector_window(vector, start, self.length)
            }
            _ => return Err(self),
        };
        let owner = core::mem::replace(&mut *self.owner, Owner::Static);
        Ok(OwnedBuffer::from_parts(
            owner,
            BytePointer(address),
            self.length,
            headroom,
            tailroom,
        ))
    }
}

// The window of `length` bytes at `start` in `vector`, which it lies within,
// as an address derived from the vector, writable, and the vector's bytes
// before and after it.
#[inline]
fn vector_window(vector: &mut Vec<u8>, start: usize, length: usize) -> (NonNull<u8>, usize, usize) {
    let offset = start - vector.as_ptr() as usize;
    let tailroom = vector.len() - offset - length;
    // SAFETY: the window is within the vector, at `offset`; the address is
    // taken without a reference to its bytes.
    let address = unsafe { NonNull::new_unchecked(vector.as_mut_ptr().add(offset)) };
    (address, offset, tailroom)
}

// Storage of at most this many bytes is kept by any piece of at least
// `SHARE_FLOOR` bytes, whatever part of it the piece is, so that a kept piece
// keeps alive at most the larger of this and about twice its length. Set by
// measurement; see design/buffers.md. For a pool's slot the bound holds only
// per slab: a piece is kept by this floor only when the slot's whole slab is
// at most this, but a piece of at least about half of its slot is kept
// whatever the slab's size, as 0.5.2 kept it, and keeps the whole slab alive
// once the pool and its other holders are gone; allocating each slot on its
// own would make the bound exact, and was not taken. A provider's other
// slots are judged by their window, whatever allocation they lie in.
const KEPT_ANY: usize = 64 << 10;

// Whether a piece of `n` bytes may keep storage of `capacity` bytes alive.
#[inline]
fn kept(n: usize, capacity: usize) -> bool {
    (n >= SHARE_FLOOR && capacity <= KEPT_ANY) || bounded(n, capacity)
}

// Whether a piece of `n` bytes keeps at most about twice its length of
// storage of `capacity` bytes alive, counting a piece that is all of its
// storage but a block's rounding as all of it.
#[inline]
pub(crate) fn bounded(n: usize, capacity: usize) -> bool {
    n.saturating_mul(2) >= capacity || capacity.saturating_sub(n) < HEADER
}

// The address of a slice's first byte, which is never null.
fn pointer(bytes: &[u8]) -> BytePointer {
    BytePointer(NonNull::from(bytes).cast())
}

// Shared bytes are read only through the address they keep, never through
// their owner, which is only dropped: an owner's interior mutability, such as
// a pool slot's cells or a foreign owner's, is never reached, so a panic
// leaves nothing observable broken. The automatic traits are lost only
// through those owners' types.
impl core::panic::UnwindSafe for SharedBuffer {}
impl core::panic::RefUnwindSafe for SharedBuffer {}

// SAFETY: every owner keeps the bytes at the address alive and unchanged while
// any `SharedBuffer` holds it, and moving a `SharedBuffer` moves only the owner's
// handle, not the bytes, so the exposed range is stable for an operation's
// whole duration.
unsafe impl IoBuf for SharedBuffer {}

impl Deref for SharedBuffer {
    type Target = [u8];
    #[inline]
    fn deref(&self) -> &[u8] {
        self.as_slice()
    }
}

impl AsRef<[u8]> for SharedBuffer {
    #[inline]
    fn as_ref(&self) -> &[u8] {
        self.as_slice()
    }
}

impl From<Vec<u8>> for SharedBuffer {
    /// Keep the vector, counted, without copying its bytes.
    fn from(mut bytes: Vec<u8>) -> Self {
        let length = bytes.len();
        // Taken without a reference to the bytes, so that moving the vector
        // into its allocation does not invalidate it.
        let address = BytePointer(NonNull::new(bytes.as_mut_ptr()).expect("a vector's address"));
        Self {
            owner: ManuallyDrop::new(Owner::Vec(Vector::new(bytes))),
            address,
            length,
        }
    }
}

impl From<Box<[u8]>> for SharedBuffer {
    /// Keep the bytes behind an `Arc`, as a vector, without copying them.
    fn from(bytes: Box<[u8]>) -> Self {
        Self::from(Vec::from(bytes))
    }
}

impl From<&'static [u8]> for SharedBuffer {
    fn from(bytes: &'static [u8]) -> Self {
        Self::from_static(bytes)
    }
}

impl<const N: usize> From<&'static [u8; N]> for SharedBuffer {
    fn from(bytes: &'static [u8; N]) -> Self {
        Self::from_static(bytes)
    }
}

impl From<&'static str> for SharedBuffer {
    fn from(text: &'static str) -> Self {
        Self::from_static(text.as_bytes())
    }
}

impl From<String> for SharedBuffer {
    fn from(text: String) -> Self {
        Self::from(text.into_bytes())
    }
}

impl From<Arc<[u8]>> for SharedBuffer {
    fn from(bytes: Arc<[u8]>) -> Self {
        let (address, length) = (pointer(&bytes), bytes.len());
        Self {
            owner: ManuallyDrop::new(Owner::Slice(bytes)),
            address,
            length,
        }
    }
}

impl From<Arc<Vec<u8>>> for SharedBuffer {
    fn from(bytes: Arc<Vec<u8>>) -> Self {
        let (address, length) = (pointer(&bytes), bytes.len());
        Self {
            owner: ManuallyDrop::new(Owner::Shared(bytes)),
            address,
            length,
        }
    }
}

impl From<OwnedBuffer> for SharedBuffer {
    /// Freeze the owned buffer's window, as [`OwnedBuffer::share`] does,
    /// without a copy or an allocation.
    #[inline]
    fn from(buffer: OwnedBuffer) -> Self {
        buffer.share()
    }
}

impl Default for SharedBuffer {
    fn default() -> Self {
        Self::from_static(&[])
    }
}

impl PartialEq for SharedBuffer {
    fn eq(&self, other: &Self) -> bool {
        self.as_slice() == other.as_slice()
    }
}

impl Eq for SharedBuffer {}

impl Hash for SharedBuffer {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_slice().hash(state);
    }
}

macro_rules! symmetric_eq {
    ($($other:ty),*) => {
        $(
            impl PartialEq<$other> for SharedBuffer {
                fn eq(&self, other: &$other) -> bool {
                    self.as_slice() == &other[..]
                }
            }
            impl PartialEq<SharedBuffer> for $other {
                fn eq(&self, other: &SharedBuffer) -> bool {
                    &self[..] == other.as_slice()
                }
            }
        )*
    };
}

symmetric_eq!([u8], &[u8], Vec<u8>);

impl<const N: usize> PartialEq<[u8; N]> for SharedBuffer {
    fn eq(&self, other: &[u8; N]) -> bool {
        self.as_slice() == &other[..]
    }
}

impl<const N: usize> PartialEq<&[u8; N]> for SharedBuffer {
    fn eq(&self, other: &&[u8; N]) -> bool {
        self.as_slice() == &other[..]
    }
}

impl<const N: usize> PartialEq<SharedBuffer> for [u8; N] {
    fn eq(&self, other: &SharedBuffer) -> bool {
        &self[..] == other.as_slice()
    }
}

impl fmt::Debug for SharedBuffer {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("SharedBuffer")
            .field(&self.as_slice())
            .finish()
    }
}
