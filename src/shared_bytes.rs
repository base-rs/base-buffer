// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

use crate::block::{Block, BytePointer, HEADER};
use base_scheduler::{BufferSlice, FrozenBuffer, IoBuf};
use std::{
    fmt,
    hash::{Hash, Hasher},
    ops::{Bound, Deref, RangeBounds},
    ptr::NonNull,
    sync::Arc,
};

/// Bytes shared without copying: a handle, cheap to clone, which many owners
/// can hold at once. The bytes are read-only while they are shared;
/// [`as_mut_slice`](Self::as_mut_slice) changes them only through a handle
/// that is the only one.
///
/// A `SharedBytes` is built without copying its bytes from a static slice, a
/// `Vec<u8>` or `Box<[u8]>`, which it keeps behind an `Arc`, an `Arc<[u8]>`,
/// an `Arc<Vec<u8>>`, any owner of bytes behind an `Arc` with
/// [`from_owner`](Self::from_owner), or a pool's [`FrozenBuffer`] or a
/// [`BufferSlice`] of one, which it keeps without an allocation. A
/// [`StreamBuffer`](crate::StreamBuffer) hands out the data it holds as
/// `SharedBytes` too, sharing its heap block or pool slot. The address and
/// length are kept beside the owner, so reading the bytes never asks the
/// owner.
///
/// It is an [`IoBuf`], so it can be sent by an owned write, and a
/// [`SharedBytesList`](crate::SharedBytesList) of them by an owned vectored
/// write.
///
/// ```rust
/// use base_buffer::SharedBytes;
///
/// let shared = SharedBytes::from(b"hello".to_vec());
/// let clone = shared.clone();
/// assert_eq!(&clone[..], b"hello");
/// assert_eq!(SharedBytes::from_static(b"hello"), shared);
/// ```
pub struct SharedBytes {
    owner: Owner,
    address: BytePointer,
    length: usize,
}

/// Whoever owns a `SharedBytes`'s bytes. Moving the owner's handle does not
/// move the bytes, and every owner is `Send` and `Sync`.
enum Owner {
    Static,
    Block(Block),
    // A pool slot, held by a frozen view of it, and the capacity of the
    // storage it keeps alive, which the view's own range does not tell.
    Frozen {
        // Held only to keep the slot alive; the bytes are read through the
        // address.
        #[allow(dead_code)]
        frozen: FrozenBuffer,
        capacity: usize,
    },
    // A vector given as data, all of which is the data, however it is cut
    // into pieces.
    Vec(Arc<Vec<u8>>),
    // A vector a stream buffer adopted as its storage, all of whose capacity
    // a piece keeps alive, as for a heap block.
    Adopted(Arc<Vec<u8>>),
    // Held only to keep the bytes alive, which are read through the address.
    Slice(#[allow(dead_code)] Arc<[u8]>),
    Foreign(#[allow(dead_code)] Arc<dyn AsRef<[u8]> + Send + Sync>),
}

impl Clone for SharedBytes {
    #[inline]
    fn clone(&self) -> Self {
        let owner = match &self.owner {
            Owner::Static => Owner::Static,
            Owner::Block(block) => Owner::Block(block.share()),
            Owner::Frozen { frozen, capacity } => Owner::Frozen {
                frozen: frozen.clone(),
                capacity: *capacity,
            },
            Owner::Vec(vector) => Owner::Vec(Arc::clone(vector)),
            Owner::Adopted(vector) => Owner::Adopted(Arc::clone(vector)),
            Owner::Slice(slice) => Owner::Slice(Arc::clone(slice)),
            Owner::Foreign(owner) => Owner::Foreign(Arc::clone(owner)),
        };
        Self {
            owner,
            address: self.address,
            length: self.length,
        }
    }
}

impl SharedBytes {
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

    /// A copy of `slices`, one after another, in one heap block of its own,
    /// as [`copy_from_slice`](Self::copy_from_slice) copies one, so that
    /// bytes kept together, such as a frame's header and its payload, take
    /// one allocation rather than a vector to join them and another to share
    /// it.
    ///
    /// ```
    /// use base_buffer::SharedBytes;
    ///
    /// let frame = SharedBytes::copy_from_slices(&[&[0x82, 3], b"abc"]);
    /// assert_eq!(frame, [0x82, 3, b'a', b'b', b'c'][..]);
    /// ```
    ///
    /// # Panics
    ///
    /// If the slices' total length overflows `usize`, or is more than a
    /// block holds, as `copy_from_slice` panics for one slice too long.
    pub fn copy_from_slices(slices: &[&[u8]]) -> Self {
        let length = total_length(slices.iter().map(|slice| slice.len()));
        let block = Block::allocate(length);
        let address = block.bytes().0;
        let mut at = 0;
        for slice in slices {
            // SAFETY: the new block holds at least `length` bytes, the sum
            // of the slices' lengths, which nothing else reaches, and the
            // slices before this one took `at` of them, so this one fits
            // after them; a slice cannot overlap a block made here.
            unsafe {
                std::ptr::copy_nonoverlapping(
                    slice.as_ptr(),
                    address.as_ptr().add(at),
                    slice.len(),
                );
            }
            at += slice.len();
        }
        Self::from_block(block, address, length)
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

    // A range of a pool slot that `frozen` keeps alive, of `capacity` bytes,
    // which no holder writes while it is shared.
    pub(crate) fn from_slot(
        frozen: FrozenBuffer,
        capacity: usize,
        address: NonNull<u8>,
        length: usize,
    ) -> Self {
        Self {
            owner: Owner::Frozen { frozen, capacity },
            address: BytePointer(address),
            length,
        }
    }

    // A range of a vector a stream buffer was given, which no holder writes
    // while it is shared.
    pub(crate) fn from_vector(vector: Arc<Vec<u8>>, address: NonNull<u8>, length: usize) -> Self {
        Self {
            owner: Owner::Adopted(vector),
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
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), address.as_ptr(), bytes.len());
        }
        Self::from_block(block, address, bytes.len())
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
            Owner::Frozen { capacity, .. } => *capacity,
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
        unsafe { std::slice::from_raw_parts(self.address.0.as_ptr(), self.length) }
    }

    /// Drop `n` bytes from the front, keeping the owner.
    ///
    /// # Panics
    ///
    /// When `n` is longer than the bytes.
    #[inline]
    pub fn advance(&mut self, n: usize) {
        assert!(n <= self.length, "advancing past the end of shared bytes");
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
        assert!(n <= self.length, "splitting past the end of shared bytes");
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
        Some(unsafe { std::slice::from_raw_parts_mut(address.as_ptr(), self.length) })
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
impl std::panic::UnwindSafe for SharedBytes {}
impl std::panic::RefUnwindSafe for SharedBytes {}

// SAFETY: every owner keeps the bytes at the address alive and unchanged while
// any `SharedBytes` holds it, and moving a `SharedBytes` moves only the owner's
// handle, not the bytes, so the exposed range is stable for an operation's
// whole duration.
unsafe impl IoBuf for SharedBytes {}

impl Deref for SharedBytes {
    type Target = [u8];
    #[inline]
    fn deref(&self) -> &[u8] {
        self.as_slice()
    }
}

impl AsRef<[u8]> for SharedBytes {
    #[inline]
    fn as_ref(&self) -> &[u8] {
        self.as_slice()
    }
}

// The sum of `lengths`, panicking if it overflows, before anything is
// allocated or copied.
fn total_length(lengths: impl IntoIterator<Item = usize>) -> usize {
    lengths
        .into_iter()
        .try_fold(0usize, usize::checked_add)
        .expect("total length overflow")
}

impl From<Vec<u8>> for SharedBytes {
    /// Keep the vector behind an `Arc`, without copying its bytes.
    fn from(bytes: Vec<u8>) -> Self {
        Self::from(Arc::new(bytes))
    }
}

impl From<Box<[u8]>> for SharedBytes {
    /// Keep the bytes behind an `Arc`, as a vector, without copying them.
    fn from(bytes: Box<[u8]>) -> Self {
        Self::from(Vec::from(bytes))
    }
}

impl From<&'static [u8]> for SharedBytes {
    fn from(bytes: &'static [u8]) -> Self {
        Self::from_static(bytes)
    }
}

impl<const N: usize> From<&'static [u8; N]> for SharedBytes {
    fn from(bytes: &'static [u8; N]) -> Self {
        Self::from_static(bytes)
    }
}

impl From<&'static str> for SharedBytes {
    fn from(text: &'static str) -> Self {
        Self::from_static(text.as_bytes())
    }
}

impl From<String> for SharedBytes {
    fn from(text: String) -> Self {
        Self::from(text.into_bytes())
    }
}

impl From<Arc<[u8]>> for SharedBytes {
    fn from(bytes: Arc<[u8]>) -> Self {
        let (address, length) = (pointer(&bytes), bytes.len());
        Self {
            owner: Owner::Slice(bytes),
            address,
            length,
        }
    }
}

impl From<Arc<Vec<u8>>> for SharedBytes {
    fn from(bytes: Arc<Vec<u8>>) -> Self {
        let (address, length) = (pointer(&bytes), bytes.len());
        Self {
            owner: Owner::Vec(bytes),
            address,
            length,
        }
    }
}

impl From<FrozenBuffer> for SharedBytes {
    /// Keep the frozen view, without an allocation. Its own range is taken as
    /// the storage it keeps alive, since a frozen buffer does not tell the
    /// size of the slot behind it: a view of a small part of a large slot
    /// keeps the whole slot alive, and retention is bounded only relative to
    /// the view, so [`SharedBytesList::take_front`](crate::SharedBytesList::take_front)
    /// shares any piece of at least half of it.
    fn from(frozen: FrozenBuffer) -> Self {
        let (address, length) = (pointer(frozen.as_ref()), frozen.as_ref().len());
        Self {
            owner: Owner::Frozen {
                frozen,
                capacity: length,
            },
            address,
            length,
        }
    }
}

impl From<BufferSlice<FrozenBuffer>> for SharedBytes {
    /// Keep the view's frozen buffer and its range, without an allocation.
    /// The frozen buffer's whole range is taken as the storage it keeps
    /// alive, though the slot behind it may be larger, as for a
    /// [`FrozenBuffer`].
    fn from(slice: BufferSlice<FrozenBuffer>) -> Self {
        let (address, length) = (pointer(slice.as_ref()), slice.as_ref().len());
        let frozen = slice.into_inner();
        let capacity = frozen.as_ref().len();
        Self {
            owner: Owner::Frozen { frozen, capacity },
            address,
            length,
        }
    }
}

impl Default for SharedBytes {
    fn default() -> Self {
        Self::from_static(&[])
    }
}

impl PartialEq for SharedBytes {
    fn eq(&self, other: &Self) -> bool {
        self.as_slice() == other.as_slice()
    }
}

impl Eq for SharedBytes {}

impl Hash for SharedBytes {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_slice().hash(state);
    }
}

macro_rules! symmetric_eq {
    ($($other:ty),*) => {
        $(
            impl PartialEq<$other> for SharedBytes {
                fn eq(&self, other: &$other) -> bool {
                    self.as_slice() == &other[..]
                }
            }
            impl PartialEq<SharedBytes> for $other {
                fn eq(&self, other: &SharedBytes) -> bool {
                    &self[..] == other.as_slice()
                }
            }
        )*
    };
}

symmetric_eq!([u8], &[u8], Vec<u8>);

impl<const N: usize> PartialEq<[u8; N]> for SharedBytes {
    fn eq(&self, other: &[u8; N]) -> bool {
        self.as_slice() == &other[..]
    }
}

impl<const N: usize> PartialEq<&[u8; N]> for SharedBytes {
    fn eq(&self, other: &&[u8; N]) -> bool {
        self.as_slice() == &other[..]
    }
}

impl<const N: usize> PartialEq<SharedBytes> for [u8; N] {
    fn eq(&self, other: &SharedBytes) -> bool {
        &self[..] == other.as_slice()
    }
}

impl fmt::Debug for SharedBytes {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("SharedBytes")
            .field(&self.as_slice())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::total_length;

    #[test]
    fn total_lengths_add_up() {
        assert_eq!(total_length([]), 0);
        assert_eq!(total_length([3, 0, 4]), 7);
        assert_eq!(total_length([usize::MAX - 1, 1]), usize::MAX);
    }

    #[test]
    #[should_panic(expected = "total length overflow")]
    fn a_total_length_that_overflows_panics() {
        total_length([usize::MAX, 1]);
    }
}
