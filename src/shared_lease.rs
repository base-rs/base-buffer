// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

use crate::{BufferSlice, IoBuf, slot_pool::Slab};
use core::{
    ops::{Range, RangeBounds},
    ptr::NonNull,
};

/// A shared claim on a pool slot: an immutable pool-backed chunk. Cloning or retaining a range shares its existing allocation; the slot returns to the pool when the last of its holders is dropped, the final view or the lease the views were split from. Views keep the backing slab alive even after the pool is dropped, so parsers may choose to copy unusually long-lived fragments.
///
/// Drop a shared lease in task context, never in an interrupt handler, in every build: dropping the last holder of a slot may wake a waiter, which runs its waker, arbitrary executor code. A handler records what completed, and a polled task drops the leases. See [`SlotPool`](crate::SlotPool).
pub struct SharedLease {
    slab: NonNull<Slab>,
    index: usize,
    range: Range<usize>,
}
impl SharedLease {
    #[inline]
    pub(crate) fn new(slab: NonNull<Slab>, index: usize, range: Range<usize>) -> Self {
        Self { slab, index, range }
    }

    /// The shared lease's hold on its slot, as a counted holder of it.
    #[inline]
    pub(crate) fn into_slot(self) -> crate::storage::Slot {
        let this = core::mem::ManuallyDrop::new(self);
        crate::storage::Slot {
            table: &crate::slot_pool::SLOT_TABLE,
            state: this.slab.cast(),
            index: this.index,
        }
    }

    /// Retain an independently owned range without copying payload bytes or allocating a reference-count wrapper.
    pub fn view(&self, range: impl RangeBounds<usize>) -> BufferSlice<Self> {
        self.clone().slice(range)
    }
}
impl Clone for SharedLease {
    #[inline]
    fn clone(&self) -> Self {
        // SAFETY: All views retain the slot's one persistent slab claim together.
        unsafe { self.slab.as_ref() }.retain(self.index);
        Self::new(self.slab, self.index, self.range.clone())
    }
}
impl AsRef<[u8]> for SharedLease {
    #[inline]
    fn as_ref(&self) -> &[u8] {
        // SAFETY: Every view retains the slot's reader count and persistent slab claim. The only mutable lease that can coexist with a view is the one it was split from, which writes only after its views' ranges until it reclaims the slot, and it can reclaim only once the final view has released it.
        unsafe {
            core::slice::from_raw_parts(
                self.slab.as_ref().pointer(self.index).add(self.range.start),
                self.range.len(),
            )
        }
    }
}
impl Drop for SharedLease {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Drop consumes this reader; the final reader returns the slot claim.
        unsafe { Slab::release_reader(self.slab, self.index) };
    }
}
// SAFETY: Shared views expose only immutable initialized bytes at a stable allocation and range, retained through the last view's release.
unsafe impl IoBuf for SharedLease {}

// SAFETY: Shared views keep the slab alive and expose only immutable initialized bytes.
unsafe impl Send for SharedLease {}
unsafe impl Sync for SharedLease {}

impl core::fmt::Debug for SharedLease {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_struct("SharedLease")
            .field("length", &self.range.len())
            .finish_non_exhaustive()
    }
}
