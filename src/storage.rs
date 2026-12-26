// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

//! The kinds of storage behind [`OwnedBuffer`](crate::OwnedBuffer),
//! [`SharedBuffer`](crate::SharedBuffer) and
//! [`StreamBuffer`](crate::StreamBuffer): one enum in the handle, with heap
//! blocks and a pool's slots matched inline and another provider's storage
//! behind a table of its operations. The handle keeps the address and length
//! of its window beside the owner, so reading the bytes never asks which kind
//! holds them; only cloning, dropping and becoming unique again do.

use crate::block::Block;
use crate::slot_pool::PoolSlot;
use alloc::{sync::Arc, vec::Vec};
use core::{mem::ManuallyDrop, ptr::NonNull};

/// How costly it is to keep storage alive, which decides whether data kept
/// beyond a call shares its storage or is copied out of it.
///
/// No storage is made with a table today: the heap's, abundant, and the
/// pool's slots, bounded, are matched inline, and the table's classes come
/// with the providers that declare them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) enum Class {
    /// The heap, vectors and other owners of their own: kept data shares its
    /// storage when it is at least about half of it.
    Abundant,
    /// A bounded pool's slots: kept data shares its slot while the pool has a
    /// slot free, and is copied when it has none, so that keeping data never
    /// starves the pool's next acquirer.
    Bounded,
    /// Storage a ring or device must have back soon, such as received
    /// buffers: kept data is always copied out of it.
    Scarce,
}

/// The operations of a provider's storage, one table for each kind, which a
/// handle of that kind reaches through its [`Slot`].
///
/// Every function takes the provider's state and the slot's index, as the
/// slot was made with, and runs in task context, never in an interrupt
/// handler: `release` may return the slot to a pool and wake one of its
/// waiters.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) struct StorageTable {
    /// Count one more holder of the slot.
    pub(crate) retain: unsafe fn(NonNull<()>, usize),
    /// Drop one holder of the slot; the last returns it to its provider.
    pub(crate) release: unsafe fn(NonNull<()>, usize),
    /// Whether the holder calling is the slot's only one, acquiring every
    /// other holder's release of it.
    pub(crate) is_unique: unsafe fn(NonNull<()>, usize) -> bool,
    /// The slot's bytes.
    pub(crate) capacity: unsafe fn(NonNull<()>, usize) -> usize,
    /// The slot's first byte, from which every access to it derives.
    pub(crate) base: unsafe fn(NonNull<()>, usize) -> NonNull<u8>,
    /// The storage's class.
    pub(crate) class: Class,
    /// For bounded storage, whether the provider has storage free, so that
    /// data kept from a slot may keep it.
    pub(crate) available: unsafe fn(NonNull<()>) -> bool,
}

/// One counted holder of a provider's slot: its state, its index and the
/// table of its operations. Dropping it releases the slot.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) struct Slot {
    pub(crate) table: &'static StorageTable,
    pub(crate) state: NonNull<()>,
    pub(crate) index: usize,
}

// SAFETY: a slot's provider state is shared between threads by design, its
// counts are atomic, and its bytes are reached only through the windows of the
// handles holding it, under their rules.
unsafe impl Send for Slot {}
// SAFETY: as for `Send`; a shared `Slot` reaches nothing but its table.
unsafe impl Sync for Slot {}

#[cfg_attr(not(test), allow(dead_code))]
impl Slot {
    /// Another holder of the same slot.
    #[inline]
    pub(crate) fn share(&self) -> Self {
        // SAFETY: this holder keeps the slot, and so its state, alive.
        unsafe { (self.table.retain)(self.state, self.index) };
        Self {
            table: self.table,
            state: self.state,
            index: self.index,
        }
    }

    /// Whether this is the slot's only holder.
    #[inline]
    pub(crate) fn is_unique(&self) -> bool {
        // SAFETY: as for `share`.
        unsafe { (self.table.is_unique)(self.state, self.index) }
    }

    /// The slot's bytes.
    #[inline]
    pub(crate) fn capacity(&self) -> usize {
        // SAFETY: as for `share`.
        unsafe { (self.table.capacity)(self.state, self.index) }
    }

    /// The slot's first byte, from which every access to it derives.
    #[inline]
    pub(crate) fn base(&self) -> NonNull<u8> {
        // SAFETY: as for `share`.
        unsafe { (self.table.base)(self.state, self.index) }
    }

    /// Whether data kept from the slot may keep it: bounded storage while
    /// its provider has storage free, and never scarce storage.
    #[inline]
    pub(crate) fn keeps(&self) -> bool {
        match self.table.class {
            Class::Abundant => true,
            // SAFETY: as for `share`.
            Class::Bounded => unsafe { (self.table.available)(self.state) },
            Class::Scarce => false,
        }
    }
}

impl Drop for Slot {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: this is one of the slot's holders, which it gives up.
        unsafe { (self.table.release)(self.state, self.index) };
    }
}

/// Whoever owns a handle's bytes. Moving the owner does not move the bytes,
/// and every owner is `Send` and `Sync`.
pub(crate) enum Owner {
    /// Nothing to release: static bytes, or no storage at all.
    Static,
    /// A pool's slot, matched inline, and first, so that cloning tests for
    /// it first, and beside another provider's slot, so that both are tested
    /// as one range.
    Pool(PoolSlot),
    /// Another provider's slot, behind its table.
    #[cfg_attr(not(test), allow(dead_code))]
    Slot(Slot),
    /// A heap block, matched inline.
    Block(Block),
    /// A vector given as data, all of which is the data, however it is cut
    /// into pieces.
    Vec(Arc<Vec<u8>>),
    /// A vector a stream buffer adopted as its storage, all of whose capacity
    /// a piece keeps alive, as for a heap block.
    Adopted(Arc<Vec<u8>>),
    /// Held only to keep the bytes alive, which are read through the address.
    Slice(#[allow(dead_code)] Arc<[u8]>),
    /// Held only to keep the bytes alive, which are read through the address.
    Foreign(#[allow(dead_code)] Arc<dyn AsRef<[u8]> + Send + Sync>),
}

impl Owner {
    /// Whether both hold the same writable storage that a stream buffer may
    /// lend: a block, an adopted vector or a pool's slot; other kinds are
    /// never lent, so never the same.
    #[inline]
    pub(crate) fn same(&self, other: &Owner) -> bool {
        match (self, other) {
            (Owner::Block(this), Owner::Block(other)) => this.same(other),
            (Owner::Adopted(this), Owner::Adopted(other)) => Arc::ptr_eq(this, other),
            (Owner::Pool(this), Owner::Pool(other)) => this.same(other),
            _ => false,
        }
    }

    /// Another holder of the same storage.
    #[inline]
    pub(crate) fn share(&self) -> Self {
        match self {
            Owner::Static => Owner::Static,
            Owner::Block(block) => Owner::Block(block.share()),
            Owner::Pool(slot) => Owner::Pool(slot.share()),
            Owner::Slot(slot) => Owner::Slot(slot.share()),
            Owner::Vec(vector) => Owner::Vec(Arc::clone(vector)),
            Owner::Adopted(vector) => Owner::Adopted(Arc::clone(vector)),
            Owner::Slice(slice) => Owner::Slice(Arc::clone(slice)),
            Owner::Foreign(owner) => Owner::Foreign(Arc::clone(owner)),
        }
    }

    /// The storage's class.
    #[cfg(test)]
    pub(crate) fn class(&self) -> Class {
        match self {
            Owner::Pool(_) => Class::Bounded,
            Owner::Slot(slot) => slot.table.class,
            _ => Class::Abundant,
        }
    }
}

/// Drop a handle's owner, once, from the handle's drop: a pool's slot is
/// returned inline, static bytes need nothing, and other owners are dropped
/// out of line, by value, so that dropping a handle stays small enough to
/// inline and its fields are read where they are.
#[inline(always)]
pub(crate) fn drop_owner(owner: &mut ManuallyDrop<Owner>) {
    if let Owner::Pool(slot) = &mut **owner {
        // SAFETY: the slot is dropped once, here, and the owner never.
        unsafe { core::ptr::drop_in_place(slot) };
    } else if !matches!(**owner, Owner::Static) {
        // SAFETY: the owner is taken once, here, and never used again.
        drop_other(unsafe { ManuallyDrop::take(owner) });
    }
}

#[inline(never)]
fn drop_other(owner: Owner) {
    if let Owner::Block(block) = owner {
        drop(block);
    } else {
        drop(owner);
    }
}

#[cfg(test)]
mod tests;
