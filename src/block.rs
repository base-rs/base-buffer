// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

//! Heap storage behind [`StreamBuffer`](crate::StreamBuffer),
//! [`SharedBuffer`](crate::SharedBuffer) and
//! [`OwnedBuffer`](crate::OwnedBuffer): blocks counted by their
//! holders in the same allocation. No holder reaches a whole block: each
//! reaches only the range it was given, so a stream buffer writing after the
//! ranges it shared never aliases a reader.

use alloc::{
    alloc::{Layout, dealloc, realloc},
    boxed::Box,
};
use core::{
    mem::MaybeUninit,
    ptr::NonNull,
    sync::atomic::{AtomicU32, Ordering},
};

/// The address of bytes that a holder beside it keeps alive.
#[derive(Clone, Copy)]
pub(crate) struct BytePointer(pub(crate) NonNull<u8>);

// SAFETY: a `BytePointer` is only stored beside a holder that keeps its bytes
// alive and is itself `Send` and `Sync`, and it is dereferenced only for the
// range that holder was given: shared ranges are only read, and a stream
// buffer or loan writes only ranges no other holder reaches. Sending or
// sharing the address therefore grants nothing the holder does not.
unsafe impl Send for BytePointer {}
// SAFETY: as for `Send`.
unsafe impl Sync for BytePointer {}

impl BytePointer {
    pub(crate) const DANGLING: Self = Self(NonNull::dangling());

    /// The address `offset` bytes further on.
    ///
    /// # Safety
    ///
    /// `offset` must stay within the allocation the address points into.
    #[inline]
    pub(crate) unsafe fn add(self, offset: usize) -> NonNull<u8> {
        // SAFETY: the caller keeps `offset` within the allocation.
        unsafe { self.0.add(offset) }
    }
}

// The most holders a pool's slot, a block or a vector has at once: sharing
// past it panics, having undone its count, long before the count could wrap.
// Half the count's range, as `Arc` bounds its own, so that the test is the
// sign of the count before the increment. Unit tests reach it through real
// clones.
#[cfg(not(test))]
pub(crate) const COUNT_LIMIT: u32 = 1 << 31;
#[cfg(test)]
pub(crate) const COUNT_LIMIT: u32 = 128;

// Eight bytes, after the bytes, so that a block of a common size, such as a
// copied kilobyte, stays within the allocator's size class for that size
// rather than the next, and the bytes keep the allocation's alignment.
#[repr(C, align(8))]
struct Header {
    count: AtomicU32,
    // The units before the header, so at most 32 GiB of bytes.
    units: u32,
}

const _: () = assert!(core::mem::offset_of!(Header, count) == 0);

pub(crate) const HEADER: usize = size_of::<Header>();

// Blocks are allocated as arrays of header-sized units, with the layout of
// exactly as many as were asked for, so that freeing and reallocating a block
// use the layout it was allocated with: the last unit is the header, and the
// ones before it are the bytes.
const UNIT: usize = HEADER;

// The units holding a header and at least `capacity` bytes, if their bytes'
// units fit in the header and the whole in an allocation.
#[inline]
fn units_for(capacity: usize) -> Option<usize> {
    Some(capacity.div_ceil(UNIT))
        .filter(|&units| units <= u32::MAX as usize)
        .and_then(|units| units.checked_add(1))
        .filter(|&units| units <= isize::MAX as usize / UNIT)
}

// The layout of an allocation of `units` units.
//
// SAFETY: `units` must be at most `isize::MAX / UNIT`, as `units_for` keeps it.
#[inline]
unsafe fn layout(units: usize) -> Layout {
    // SAFETY: the size is at most `isize::MAX`, and the header's alignment a
    // power of two.
    unsafe { Layout::from_size_align_unchecked(units * UNIT, align_of::<Header>()) }
}

/// Resizing a block failed, leaving it as it was: the size asked for cannot
/// be represented, or the allocator refused it.
#[derive(Debug)]
pub(crate) struct ResizeError;

/// One counted handle to a heap block: its bytes, then a count of its
/// holders, in one allocation, so that the bytes start where the allocation
/// does, aligned to the header's eight bytes. The bytes start uninitialized; a stream
/// buffer initializes them before anyone reads them. Transparent, so that the
/// pointer is an owner's first word after its tag, and the count the header's
/// first field, as `Owner::count` reads them.
#[repr(transparent)]
pub(crate) struct Block {
    header: NonNull<Header>,
}

// SAFETY: the count is atomic, the capacity changes only while the handle is
// unique, and the bytes are reached only through ranges handed out under the
// stream buffer's rules, so a handle may move and be shared across threads.
unsafe impl Send for Block {}
// SAFETY: as for `Send`.
unsafe impl Sync for Block {}

impl Block {
    /// Whether `other` holds the same block.
    #[inline]
    pub(crate) fn same(&self, other: &Block) -> bool {
        self.header == other.header
    }

    /// A new block of at least `capacity` bytes, rounded up to whole units,
    /// with one holder.
    ///
    /// # Panics
    ///
    /// When the size cannot be represented; when it cannot be allocated, the
    /// allocation error handler is called, as for a vector.
    #[inline]
    pub(crate) fn allocate(capacity: usize) -> Self {
        let units = units_for(capacity).expect("block size overflow");
        // A boxed slice of `units` units has the layout of exactly that many,
        // which the block frees and reallocates it with.
        let start = NonNull::from(Box::leak(Box::<[MaybeUninit<Header>]>::new_uninit_slice(
            units,
        )))
        .cast::<u8>();
        // SAFETY: the allocation is new, of `units` units.
        Self {
            header: unsafe { Self::header_in(start, units) },
        }
    }

    /// A new block of at least `capacity` bytes, as
    /// [`allocate`](Self::allocate) makes it, with its bytes zeroed.
    ///
    /// # Panics
    ///
    /// As for `allocate`.
    pub(crate) fn allocate_zeroed(capacity: usize) -> Self {
        const _: () =
            assert!(UNIT == size_of::<u64>() && align_of::<Header>() == align_of::<u64>());
        let units = units_for(capacity).expect("block size overflow");
        // Zeroed words of a unit each have the layout of exactly `units`
        // units, as `allocate`'s boxed slice does, and are allocated zeroed
        // rather than written.
        let start =
            NonNull::from(Box::leak(alloc::vec![0u64; units].into_boxed_slice())).cast::<u8>();
        // SAFETY: the allocation is new, of `units` units.
        Self {
            header: unsafe { Self::header_in(start, units) },
        }
    }

    // Write the header of the allocation of `units` units at `start`, in
    // its last unit, with one holder, and return it.
    //
    // SAFETY: the allocation must have the layout of `units` units, as
    // `units_for` bounds them, and not be in use elsewhere; the block
    // whose header this becomes frees it.
    #[inline]
    unsafe fn header_in(start: NonNull<u8>, units: usize) -> NonNull<Header> {
        // SAFETY: the last unit is the header's, aligned as the allocation.
        // Stepped to in units, not bytes, so that the compiler sees the
        // bytes' start, which `bytes` steps back to, as the allocation's:
        // in bytes, a block copied into costs 4 instructions more
        // (base-buffer's repository, design/results/step2-block-20261226).
        let header = unsafe {
            start
                .cast::<MaybeUninit<Header>>()
                .add(units - 1)
                .cast::<Header>()
        };
        // SAFETY: as above; `units_for` keeps the bytes' units within `u32`.
        unsafe {
            header.write(Header {
                count: AtomicU32::new(1),
                units: (units - 1) as u32,
            });
        }
        header
    }

    // The block's units, header included.
    #[inline]
    fn units(&self) -> usize {
        self.header().units as usize + 1
    }

    #[inline]
    fn header(&self) -> &Header {
        // SAFETY: the header lives as long as any handle.
        unsafe { self.header.as_ref() }
    }

    /// The bytes before the header.
    #[inline]
    pub(crate) fn capacity(&self) -> usize {
        self.header().units as usize * HEADER
    }

    /// The block's first byte, derived from the allocation itself so that it
    /// may reach any byte of the block.
    #[inline]
    pub(crate) fn bytes(&self) -> BytePointer {
        // SAFETY: the bytes precede the header in the same allocation.
        BytePointer(unsafe { self.header.cast::<u8>().sub(self.capacity()) })
    }

    /// Whether this is the only handle: one atomic load, which acquires
    /// every other holder's release of its handle.
    #[inline]
    pub(crate) fn is_unique(&self) -> bool {
        self.header().count.load(Ordering::Acquire) == 1
    }

    /// Reallocate the block, unique, to at least `capacity` bytes, rounded up
    /// to whole units, keeping its first bytes; addresses into the old block
    /// become invalid. When the size cannot be represented or allocated, the
    /// block is left as it was.
    pub(crate) fn resize(&mut self, capacity: usize) -> Result<(), ResizeError> {
        debug_assert!(self.is_unique(), "resizing a shared block");
        let wanted = units_for(capacity).ok_or(ResizeError)?;
        // SAFETY: unique, so the allocation is this handle's to move; it has
        // the layout of its units, and the new size, of units `units_for`
        // bounds, is not zero. A failed reallocation leaves it as it was.
        unsafe {
            let start = realloc(self.bytes().0.as_ptr(), layout(self.units()), wanted * UNIT);
            let start = NonNull::new(start).ok_or(ResizeError)?;
            self.header = Self::header_in(start, wanted);
        }
        Ok(())
    }
}

// Undo an increment past the count's limit, then panic. The holders already
// counted keep the count above one, so the decrement never frees the block
// or vector; increments racing this one each undo their own.
#[cold]
#[inline(never)]
pub(crate) fn too_many_holders(count: &AtomicU32) -> ! {
    count.fetch_sub(1, Ordering::Relaxed);
    panic!("too many holders of one block or vector");
}

impl Drop for Block {
    #[inline]
    fn drop(&mut self) {
        // The last handle frees the block. A handle the count shows alone
        // is the last without a read-modify-write: no other handle is left
        // to share it, nor to be dropped meanwhile, and the acquire load
        // orders every earlier holder's accesses, released by its drop,
        // before the deallocation. Otherwise the decrement both releases
        // this handle's accesses and, when it was the last after all,
        // acquires the others'.
        let header = self.header();
        if header.count.load(Ordering::Acquire) == 1
            || header.count.fetch_sub(1, Ordering::AcqRel) == 1
        {
            // SAFETY: the last handle frees it, once, and is not dropped
            // again.
            unsafe { core::ptr::read(self).free() };
        }
    }
}

impl Block {
    /// Free the block, as its last handle, out of line, so that dropping a
    /// handle stays small enough to inline; the handle, one pointer, is
    /// passed in a register.
    ///
    /// # Safety
    ///
    /// This must be the last handle, counted out.
    #[inline(never)]
    pub(crate) unsafe fn free(self) {
        let this = core::mem::ManuallyDrop::new(self);
        // SAFETY: the last handle frees the allocation, once, with the
        // layout of its units.
        unsafe { dealloc(this.bytes().0.as_ptr(), layout(this.units())) };
    }
}

#[cfg(test)]
mod tests;
