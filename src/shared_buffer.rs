// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

use crate::block::{Block, BytePointer, HEADER};
use crate::storage::{Class, Owner};
use crate::{BufferSlice, IoBuf, OwnedBuffer, SharedLease};
use alloc::{boxed::Box, string::String, sync::Arc, vec::Vec};
use core::{
    fmt,
    hash::{Hash, Hasher},
    ops::{Bound, Deref, RangeBounds},
    ptr::NonNull,
};

/// A window of bytes shared without copying: a handle, cheap to clone, which
/// many owners can hold at once. The bytes are read-only while they are shared;
/// [`as_mut_slice`](Self::as_mut_slice) changes them only through a handle
/// that is the only one.
///
/// A `SharedBuffer` is built without copying its bytes from a static slice, a
/// `Vec<u8>` or `Box<[u8]>`, which it keeps behind an `Arc`, an `Arc<[u8]>`,
/// an `Arc<Vec<u8>>`, any owner of bytes behind an `Arc` with
/// [`from_owner`](Self::from_owner), or a pool's [`SharedLease`] or a
/// [`BufferSlice`] of one, which it keeps without an allocation. A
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
    pub(crate) owner: Owner,
    pub(crate) address: BytePointer,
    pub(crate) length: usize,
}

impl Clone for SharedBuffer {
    #[inline]
    fn clone(&self) -> Self {
        if let Owner::Slot(_) = self.owner {
            return self.clone_slot();
        }
        Self {
            owner: self.owner.share(),
            address: self.address,
            length: self.length,
        }
    }
}

impl SharedBuffer {
    // A clone of a piece of a provider's slot, out of line, so that cloning
    // other kinds of storage does not save the registers the slot's table
    // call needs.
    #[inline(never)]
    fn clone_slot(&self) -> Self {
        Self {
            owner: self.owner.share(),
            address: self.address,
            length: self.length,
        }
    }
}

impl SharedBuffer {
    /// Bytes that live for the program, as a static response's.
    pub const fn from_static(bytes: &'static [u8]) -> Self {
        Self {
            owner: Owner::Static,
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
            owner: Owner::Foreign(owner),
            address,
            length,
        }
    }

    // A range of a heap block, which no holder writes while it is shared.
    pub(crate) fn from_block(block: Block, address: NonNull<u8>, length: usize) -> Self {
        Self {
            owner: Owner::Block(block),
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
    // their storage: abundant storage by its size, when they keep at most
    // about twice their length of it alive, bounded storage by its size too,
    // while its provider has storage free, and scarce storage never.
    #[inline]
    pub(crate) fn keeps(&self) -> bool {
        match &self.owner {
            Owner::Slot(slot) => slot.keeps() && bounded(self.length, slot.capacity()),
            _ => self.is_bounded(),
        }
    }

    // Whether these bytes keep at most about twice their length of storage
    // alive: always, unless they are part of a heap block or pool slot of
    // more than twice their length. A block's capacity is rounded up to a
    // multiple of its header's 8 bytes, so a piece of up to 7 bytes copied
    // into a block of its own is not half of it; a piece that is all of its
    // storage but that rounding counts as all of it, so that it moves on
    // without another copy.
    pub(crate) fn is_bounded(&self) -> bool {
        let capacity = match &self.owner {
            Owner::Block(block) => block.capacity(),
            Owner::Slot(slot) => slot.capacity(),
            // A buffer's adopted storage, as a block; a vector given as
            // data is shared in pieces whatever their size.
            Owner::Adopted(vector) => vector.capacity(),
            _ => return true,
        };
        bounded(self.length, capacity)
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

    /// The bytes, mutable, when this handle is the only holder of a vector
    /// or heap block: a buffer given a `Vec<u8>` changes it in place. `None`
    /// when anything else holds the owner, including a stream buffer that
    /// shared these bytes, and for static, foreign and pool-slot owners,
    /// whose views are immutable.
    pub fn as_mut_slice(&mut self) -> Option<&mut [u8]> {
        let address = match &mut self.owner {
            Owner::Vec(vector) | Owner::Adopted(vector) => {
                let vector = Arc::get_mut(vector)?;
                let offset = self.address.0.as_ptr() as usize - vector.as_ptr() as usize;
                // SAFETY: the range is within the vector, and the pointer
                // derives from the vector's own, without a reference to its
                // bytes, so reads through the address stay valid after
                // writes through the returned borrow.
                let address = unsafe { NonNull::new_unchecked(vector.as_mut_ptr().add(offset)) };
                self.address = BytePointer(address);
                address
            }
            Owner::Block(block) if block.is_unique() => self.address.0,
            _ => return None,
        };
        // SAFETY: nothing else holds the owner, so nothing else reads or
        // writes this range until the borrow ends.
        Some(unsafe { core::slice::from_raw_parts_mut(address.as_ptr(), self.length) })
    }

    /// Copy the bytes into an owned buffer, or take the vector when nothing
    /// else shares it and these are all its bytes.
    pub fn into_vec(self) -> Vec<u8> {
        if let Owner::Vec(vector) | Owner::Adopted(vector) = &self.owner
            && self.address.0.as_ptr().cast_const() == vector.as_ptr()
            && self.length == vector.len()
        {
            let vector = Arc::clone(vector);
            drop(self);
            return Arc::try_unwrap(vector).unwrap_or_else(|vector| vector.as_slice().to_vec());
        }
        self.as_slice().to_vec()
    }

    /// These bytes, to keep beyond the call that has them: shared without a
    /// copy when that keeps little more storage alive than they are, and when
    /// keeping it starves nobody, and copied into a heap block of their own
    /// otherwise. Heap storage, vectors and other owners are shared when the
    /// bytes are at least about half of their storage; a pool's slot when
    /// they are, while the pool has a slot free; storage a ring or device
    /// must have back soon is always copied.
    #[inline]
    pub fn keep(self) -> Self {
        if self.keeps() {
            self
        } else {
            Self::copy(self.as_slice())
        }
    }

    /// How costly the storage these bytes share is to keep alive.
    #[inline]
    pub fn class(&self) -> Class {
        self.owner.class()
    }

    /// The bytes as an [`OwnedBuffer`], writable, when this is the only
    /// holder of their storage, a heap block, a vector or a pool's slot: the
    /// last holder of data sent and acknowledged writes it again. The
    /// storage's bytes around the window that are initialized become its
    /// room: none of a heap block's, since a stream buffer leaves the room
    /// after its data uninitialized; a vector's own bytes before and after
    /// the window, when it was given as data; all of a pool slot's. Gives the
    /// bytes back unchanged when anything else holds the storage, and for
    /// static and foreign owners, whose bytes are never written.
    pub fn try_unique(mut self) -> Result<OwnedBuffer, Self> {
        let start = self.address.0.as_ptr() as usize;
        // The window's address, derived from the storage itself so that it
        // may be written, and the room around it.
        let (address, headroom, tailroom) = match &mut self.owner {
            Owner::Block(block) if block.is_unique() => (self.address.0, 0, 0),
            Owner::Slot(slot) if slot.is_unique() => {
                let base = slot.base();
                let offset = start - base.as_ptr() as usize;
                // SAFETY: the window is within the slot, at `offset`.
                let address = unsafe { base.add(offset) };
                (address, offset, slot.capacity() - offset - self.length)
            }
            Owner::Vec(vector) => {
                let Some(vector) = Arc::get_mut(vector) else {
                    return Err(self);
                };
                let offset = start - vector.as_ptr() as usize;
                let tailroom = vector.len() - offset - self.length;
                // SAFETY: the window is within the vector, at `offset`; the
                // address is taken without a reference to its bytes.
                let address = unsafe { NonNull::new_unchecked(vector.as_mut_ptr().add(offset)) };
                (address, offset, tailroom)
            }
            _ => return Err(self),
        };
        let owner = core::mem::replace(&mut self.owner, Owner::Static);
        Ok(OwnedBuffer::from_parts(
            owner,
            BytePointer(address),
            self.length,
            headroom,
            tailroom,
        ))
    }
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
    /// Keep the vector behind an `Arc`, without copying its bytes.
    fn from(bytes: Vec<u8>) -> Self {
        Self::from(Arc::new(bytes))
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
            owner: Owner::Slice(bytes),
            address,
            length,
        }
    }
}

impl From<Arc<Vec<u8>>> for SharedBuffer {
    fn from(bytes: Arc<Vec<u8>>) -> Self {
        let (address, length) = (pointer(&bytes), bytes.len());
        Self {
            owner: Owner::Vec(bytes),
            address,
            length,
        }
    }
}

impl From<SharedLease> for SharedBuffer {
    /// Keep the shared lease's hold on its slot, without an allocation. Data
    /// kept from it is shared by the pool's rule: when it is at least about
    /// half of the slot, while the pool has a slot free.
    #[inline]
    fn from(frozen: SharedLease) -> Self {
        let (address, length) = (pointer(frozen.as_ref()), frozen.as_ref().len());
        Self {
            owner: Owner::Slot(frozen.into_slot()),
            address,
            length,
        }
    }
}

impl From<BufferSlice<SharedLease>> for SharedBuffer {
    /// Keep the view's shared lease and its range, without an allocation,
    /// as for a [`SharedLease`].
    fn from(slice: BufferSlice<SharedLease>) -> Self {
        let (address, length) = (pointer(slice.as_ref()), slice.as_ref().len());
        Self {
            owner: Owner::Slot(slice.into_inner().into_slot()),
            address,
            length,
        }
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
