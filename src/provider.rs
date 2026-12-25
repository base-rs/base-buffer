// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

use crate::SlotPool;

/// A source of storage for [`StreamBuffer`](crate::StreamBuffer) and
/// [`BufferList`](crate::BufferList): a [`SlotPool`] of its own, or a pool
/// built over one, such as base-scheduler's `HeapBufferPool`. A stream buffer
/// given a provider takes its storage from the provider's slots when one is
/// free and large enough, and from the heap otherwise.
pub trait Provider {
    /// The slots storage is taken from.
    fn slot_pool(&self) -> &SlotPool;
}

impl Provider for SlotPool {
    #[inline]
    fn slot_pool(&self) -> &SlotPool {
        self
    }
}
