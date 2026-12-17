// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

//! Heap storage behind [`StreamBuffer`](crate::StreamBuffer),
//! [`SharedBytes`](crate::SharedBytes) and
//! [`StreamBufferLoan`](crate::StreamBufferLoan): blocks counted by their
//! holders in the same allocation. No holder reaches a whole block: each
//! reaches only the range it was given, so a stream buffer writing after the
//! ranges it shared never aliases a reader.

#[cfg(not(test))]
use std::process::abort;
use std::{
    mem::MaybeUninit,
    ptr::NonNull,
    sync::atomic::{AtomicU32, Ordering},
};
#[cfg(test)]
use tests::abort;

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

// The most holders a block has at once: sharing past it aborts, as `Arc`
// does, long before the count could wrap. Unit tests reach it through real
// clones.
#[cfg(not(test))]
const COUNT_LIMIT: u32 = i32::MAX as u32;
#[cfg(test)]
const COUNT_LIMIT: u32 = 128;

// Eight bytes, after the bytes, so that a block of a common size, such as a
// copied kilobyte, stays within the allocator's size class for that size
// rather than the next, and the bytes keep the allocation's alignment.
#[repr(C, align(8))]
struct Header {
    count: AtomicU32,
    // The units before the header, so at most 32 GiB of bytes.
    units: u32,
}

pub(crate) const HEADER: usize = size_of::<Header>();

// Blocks are allocated as vectors of header-sized units, so that the standard
// allocator's growth, shrinking and failure handling apply: the last unit is
// the header, and the ones before it are the bytes.
type Unit = MaybeUninit<Header>;

// The units holding a header and at least `capacity` bytes.
#[inline]
fn units_for(capacity: usize) -> usize {
    Some(capacity.div_ceil(HEADER))
        .filter(|&units| units <= u32::MAX as usize)
        .and_then(|units| units.checked_add(1))
        .expect("block size overflow")
}

/// One counted handle to a heap block: its bytes, then a count of its
/// holders, in one allocation, so that the bytes start where the allocation
/// does, aligned as a vector's are. The bytes start uninitialized; a stream
/// buffer initializes them before anyone reads them.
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
    /// A new block of at least `capacity` bytes, rounded up to whole units,
    /// with one holder.
    #[inline]
    pub(crate) fn allocate(capacity: usize) -> Self {
        let units = Vec::<Unit>::with_capacity(units_for(capacity));
        // SAFETY: the vector's allocation holds at least the header's unit,
        // and is taken over by the block.
        unsafe { Self::take(units, 1) }
    }

    // Take over `units`' allocation, writing its header with `count`.
    //
    // SAFETY: the allocation must not be in use elsewhere; the vector is
    // forgotten here and freed by the block.
    #[inline]
    unsafe fn take(units: Vec<Unit>, count: u32) -> Self {
        let mut units = std::mem::ManuallyDrop::new(units);
        let bytes = units.capacity() - 1;
        // Unreachable: every block is sized by `units_for`, which keeps its
        // bytes' units within `u32`, and a vector's capacity is what it was
        // asked for.
        //
        // Abort rather than panic: were a capacity ever too large for the
        // header, unwinding would not be safe, since in `resize` the
        // allocation has already moved while the block still points at the
        // old one, which its drop would free again.
        //
        // The abort is written as the argument of `unreachable!`, evaluated
        // before the macro could panic, because the coverage gate excludes
        // only `unreachable!` regions: a function of its own for the abort
        // would be a region no test can reach. The lints allowed are the
        // ones that form raises.
        #[allow(unreachable_code, clippy::diverging_sub_expression)]
        let Ok(after) = u32::try_from(bytes) else {
            unreachable!("aborting: {:?}", std::process::abort())
        };
        // SAFETY: a vector with capacity has a non-null, aligned buffer, whose
        // last unit is the header's.
        let header =
            unsafe { NonNull::new_unchecked(units.as_mut_ptr().add(bytes).cast::<Header>()) };
        // SAFETY: the last unit is the header's.
        unsafe {
            header.write(Header {
                count: AtomicU32::new(count),
                units: after,
            });
        }
        Self { header }
    }

    // The allocation as the vector it was made from, with every unit an
    // element, so that the vector keeps them when it reallocates; elements of
    // `MaybeUninit` need no initialization and are not dropped.
    //
    // SAFETY: the caller must free or take over the allocation exactly once.
    unsafe fn units(&self) -> Vec<Unit> {
        let units = self.capacity() / HEADER + 1;
        // SAFETY: the allocation was a vector of this many units.
        unsafe { Vec::from_raw_parts(self.bytes().0.as_ptr().cast::<Unit>(), units, units) }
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

    /// Whether `other` is a handle to the same block.
    #[inline]
    pub(crate) fn is(&self, other: &Self) -> bool {
        self.header == other.header
    }

    /// Another handle to the same block.
    #[inline]
    pub(crate) fn share(&self) -> Self {
        if self.header().count.fetch_add(1, Ordering::Relaxed) >= COUNT_LIMIT {
            abort();
        }
        Self {
            header: self.header,
        }
    }

    /// Reallocate the block, unique, to at least `capacity` bytes, rounded up
    /// to whole units, keeping its first bytes; addresses into the old block
    /// become invalid.
    ///
    /// # Panics
    ///
    /// When the size cannot be represented or allocated; the block is then
    /// unchanged.
    pub(crate) fn resize(&mut self, capacity: usize) {
        debug_assert!(self.is_unique(), "resizing a shared block");
        // Sized before the allocation is taken, so that a panic leaves the
        // block as it was.
        let wanted = units_for(capacity);
        // SAFETY: unique, so the allocation is this handle's to move. The
        // vector never frees it: it is taken over by the block again, or, when
        // growing fails, left as it was, still the block's.
        unsafe {
            let mut units = std::mem::ManuallyDrop::new(self.units());
            if wanted > units.len() {
                let more = wanted - units.len();
                units
                    .try_reserve_exact(more)
                    .expect("block allocation failed");
                units.set_len(wanted);
            } else {
                units.truncate(wanted);
                units.shrink_to(wanted);
            }
            let block = Self::take(std::mem::ManuallyDrop::into_inner(units), 1);
            self.header = block.header;
            std::mem::forget(block);
        }
    }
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
            // SAFETY: the last handle frees the allocation, once.
            drop(unsafe { self.units() });
        }
    }
}

#[cfg(test)]
mod tests;
