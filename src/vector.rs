// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

//! A vector as storage behind [`SharedBuffer`](crate::SharedBuffer),
//! [`OwnedBuffer`](crate::OwnedBuffer) and
//! [`StreamBuffer`](crate::StreamBuffer): counted by its holders in an
//! allocation of its own, the count first, as a heap block's header has it,
//! so that cloning and dropping count either the same way, inline.

use crate::block::{COUNT_LIMIT, too_many_holders};
use alloc::{boxed::Box, vec::Vec};
use core::{
    ptr::NonNull,
    sync::atomic::{AtomicU32, Ordering},
};

// The count first, where a block's header has its own.
#[repr(C)]
struct Counted {
    count: AtomicU32,
    vector: Vec<u8>,
}

const _: () = assert!(core::mem::offset_of!(Counted, count) == 0);

/// One counted holder of a vector given as data or adopted as a stream
/// buffer's storage. Holders only read the vector, but for the one alone,
/// which may take it back. Transparent, so that the pointer is an owner's
/// first word after its tag, as `Owner::count` reads it.
#[repr(transparent)]
pub(crate) struct Vector {
    inner: NonNull<Counted>,
}

// SAFETY: the count is atomic, and the vector is reached only through
// windows handed out under the buffers' rules, or by its one holder.
unsafe impl Send for Vector {}
// SAFETY: as for `Send`.
unsafe impl Sync for Vector {}

impl Vector {
    /// `vector`, with one holder.
    pub(crate) fn new(vector: Vec<u8>) -> Self {
        let counted = Box::new(Counted {
            count: AtomicU32::new(1),
            vector,
        });
        Self {
            inner: NonNull::from(Box::leak(counted)),
        }
    }

    #[inline]
    fn inner(&self) -> &Counted {
        // SAFETY: the allocation lives as long as any holder.
        unsafe { self.inner.as_ref() }
    }

    /// The count of holders, first in the allocation.
    #[inline(always)]
    pub(crate) fn count(&self) -> &AtomicU32 {
        &self.inner().count
    }

    /// The vector, to read its address, length and capacity.
    #[inline]
    pub(crate) fn vector(&self) -> &Vec<u8> {
        &self.inner().vector
    }

    /// Whether `other` holds the same vector.
    #[inline]
    pub(crate) fn same(&self, other: &Vector) -> bool {
        self.inner == other.inner
    }

    /// Whether this is the only holder: one atomic load, which acquires
    /// every other holder's release of it.
    #[inline]
    pub(crate) fn is_unique(&self) -> bool {
        self.count().load(Ordering::Acquire) == 1
    }

    /// The vector, when this is its only holder.
    #[inline]
    pub(crate) fn get_mut(&mut self) -> Option<&mut Vec<u8>> {
        // SAFETY: the only holder reaches the vector alone.
        self.is_unique()
            .then(|| unsafe { &mut (*self.inner.as_ptr()).vector })
    }

    /// Another holder of the same vector.
    ///
    /// # Panics
    ///
    /// Past the count's limit, having undone the count.
    #[inline]
    pub(crate) fn share(&self) -> Self {
        if self.count().fetch_add(1, Ordering::Relaxed) >= COUNT_LIMIT {
            too_many_holders(self.count());
        }
        Self { inner: self.inner }
    }

    /// The vector, when this is its only holder, or this holder back.
    pub(crate) fn into_inner(self) -> Result<Vec<u8>, Self> {
        if !self.is_unique() {
            return Err(self);
        }
        let this = core::mem::ManuallyDrop::new(self);
        // SAFETY: the only holder frees the allocation, once, keeping the
        // vector it moves out.
        let counted = unsafe { Box::from_raw(this.inner.as_ptr()) };
        Ok(counted.vector)
    }

    /// Free the allocation, as its last holder, out of line, so that dropping
    /// a holder stays small enough to inline; the holder, one pointer, is
    /// passed in a register.
    ///
    /// # Safety
    ///
    /// This must be the last holder, counted out.
    #[inline(never)]
    pub(crate) unsafe fn free(self) {
        let this = core::mem::ManuallyDrop::new(self);
        // SAFETY: as the caller guarantees.
        drop(unsafe { Box::from_raw(this.inner.as_ptr()) });
    }
}

impl Drop for Vector {
    #[inline]
    fn drop(&mut self) {
        // As for a block: a holder the count shows alone is the last without
        // a read-modify-write.
        let count = self.count();
        if count.load(Ordering::Acquire) == 1 || count.fetch_sub(1, Ordering::AcqRel) == 1 {
            // SAFETY: the last holder frees it, once.
            unsafe { core::ptr::read(self).free() };
        }
    }
}

#[cfg(test)]
mod tests;
