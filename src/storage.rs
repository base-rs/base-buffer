// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

//! The kinds of storage behind [`OwnedBuffer`](crate::OwnedBuffer),
//! [`SharedBuffer`](crate::SharedBuffer) and
//! [`StreamBuffer`](crate::StreamBuffer): one enum in the handle, with heap
//! blocks and a pool's slots matched inline and another provider's storage
//! behind a table of its operations. The handle keeps the address and length
//! of its window beside the owner, so reading the bytes never asks which kind
//! holds them; only cloning, dropping and becoming unique again do.

use crate::block::{Block, COUNT_LIMIT, too_many_holders};
use crate::slot_pool::PoolSlot;
use crate::vector::Vector;
use alloc::{sync::Arc, vec::Vec};
use core::{
    mem::{ManuallyDrop, MaybeUninit},
    ptr::NonNull,
    sync::atomic::{AtomicU32, Ordering},
};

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
    /// storage when it is at least 512 bytes of storage of at most 64 KiB, or
    /// at least about half of it.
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
/// The handles count a slot's holders themselves, inline, in a count the
/// provider keeps for each slot and sets to 1 as it hands the slot out, as
/// Linux's `ubuf_info` keeps its count beside its callback; the table is
/// called for the rest. Every function takes the provider's state and the
/// slot's count, which tells the slot, as the slot was made with, and runs in
/// task context, never in an interrupt handler: `release` may return the slot
/// to a pool and wake one of its waiters.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) struct StorageTable {
    /// Take the slot back from its last holder. The count is then 1 or 0:
    /// a holder the count showed alone writes nothing, and the last of
    /// several has counted itself out; the provider sets it to 1 again as
    /// it hands the slot out.
    pub(crate) release: unsafe fn(NonNull<()>, NonNull<AtomicU32>),
    /// The slot's bytes.
    pub(crate) capacity: unsafe fn(NonNull<()>, NonNull<AtomicU32>) -> usize,
    /// The slot's first byte, from which every access to it derives.
    pub(crate) base: unsafe fn(NonNull<()>, NonNull<AtomicU32>) -> NonNull<u8>,
    /// The storage's class.
    pub(crate) class: Class,
    /// For bounded storage, whether the provider has storage free, so that
    /// data kept from a slot may keep it.
    pub(crate) available: unsafe fn(NonNull<()>) -> bool,
}

/// One counted holder of a provider's slot: the slot's count of holders,
/// first, where a pool slot's, a heap block's and a vector's handles have
/// theirs, so that a handle counts all four the same way; the provider's
/// state; and the table of its operations. Dropping the last holder releases
/// the slot.
#[cfg_attr(not(test), allow(dead_code))]
#[repr(C)]
pub(crate) struct Slot {
    pub(crate) count: NonNull<AtomicU32>,
    pub(crate) state: NonNull<()>,
    pub(crate) table: &'static StorageTable,
}

const _: () = assert!(core::mem::offset_of!(Slot, count) == 0);

// SAFETY: a slot's provider state is shared between threads by design, its
// counts are atomic, and its bytes are reached only through the windows of the
// handles holding it, under their rules.
unsafe impl Send for Slot {}
// SAFETY: as for `Send`; a shared `Slot` reaches nothing but its count and
// its table.
unsafe impl Sync for Slot {}

#[cfg_attr(not(test), allow(dead_code))]
impl Slot {
    /// The slot's count of holders, which the provider keeps.
    #[inline(always)]
    pub(crate) fn count(&self) -> &AtomicU32 {
        // SAFETY: this holder keeps the slot, and so its count, alive.
        unsafe { self.count.as_ref() }
    }

    /// Whether this is the slot's only holder, acquiring every other
    /// holder's release of it.
    #[inline]
    pub(crate) fn is_unique(&self) -> bool {
        self.count().load(Ordering::Acquire) == 1
    }

    /// The slot's bytes.
    #[inline]
    pub(crate) fn capacity(&self) -> usize {
        // SAFETY: as for `count`.
        unsafe { (self.table.capacity)(self.state, self.count) }
    }

    /// The slot's first byte, from which every access to it derives.
    #[inline]
    pub(crate) fn base(&self) -> NonNull<u8> {
        // SAFETY: as for `count`.
        unsafe { (self.table.base)(self.state, self.count) }
    }

    /// Whether data kept from the slot may keep it: bounded storage while
    /// its provider has storage free, and never scarce storage.
    #[inline]
    pub(crate) fn keeps(&self) -> bool {
        match self.table.class {
            Class::Abundant => true,
            // SAFETY: as for `count`.
            Class::Bounded => unsafe { (self.table.available)(self.state) },
            Class::Scarce => false,
        }
    }

    /// Give the slot back to its provider, as its last holder.
    ///
    /// # Safety
    ///
    /// This must be the last holder, counted out.
    #[inline]
    pub(crate) unsafe fn free(self) {
        let this = ManuallyDrop::new(self);
        // SAFETY: as the caller guarantees.
        unsafe { (this.table.release)(this.state, this.count) };
    }
}

impl Drop for Slot {
    #[inline]
    fn drop(&mut self) {
        // As for a heap block: a holder the count shows alone is the last
        // without a read-modify-write.
        let count = self.count();
        if count.load(Ordering::Acquire) == 1 || count.fetch_sub(1, Ordering::AcqRel) == 1 {
            // SAFETY: the last holder releases it, once, and is not dropped
            // again.
            unsafe { core::ptr::read(self).free() };
        }
    }
}

/// Whoever owns a handle's bytes. Moving the owner does not move the bytes,
/// and every owner is `Send` and `Sync`.
///
/// The tag is a whole word, so that an owner is whole words, read and passed
/// as words, any after the tag possibly padding, and its values are chosen: static bytes are 0,
/// and every counted kind's, a pool's slot, a heap block, a vector and
/// another provider's slot, is odd, each holding a pointer to its count
/// first, so that one test of the tag finds static bytes and one of its bit
/// any counted kind, whose count one load then reaches. Tests of single bits
/// are not merged into one switch over the tag, whose order the compiler
/// would choose; the kinds behind an `Arc` are even.
#[repr(usize)]
pub(crate) enum Owner {
    /// Nothing to release: static bytes, or no storage at all.
    Static = 0,
    /// A pool's slot.
    Pool(PoolSlot) = 1,
    /// A vector given behind its own `Arc`, all of which is the data.
    Shared(Arc<Vec<u8>>) = 2,
    /// A heap block.
    Block(Block) = 3,
    /// Held only to keep the bytes alive, which are read through the address.
    Slice(#[allow(dead_code)] Arc<[u8]>) = 4,
    /// A vector given as data, all of which is the data, however it is cut
    /// into pieces.
    Vec(Vector) = 5,
    /// Held only to keep the bytes alive, which are read through the address.
    Foreign(#[allow(dead_code)] Arc<dyn AsRef<[u8]> + Send + Sync>) = 6,
    /// A vector a stream buffer adopted as its storage, all of whose capacity
    /// a piece keeps alive, as for a heap block.
    Adopted(Vector) = 7,
    /// Another provider's slot, counted inline, and otherwise behind its
    /// table.
    #[cfg_attr(not(test), allow(dead_code))]
    Slot(Slot) = 9,
}

// The bit of the tag every counted kind's has set.
const COUNTED: usize = 1;

impl Owner {
    /// Whether both hold the same writable storage that a stream buffer may
    /// lend: a block, an adopted vector or a pool's slot; other kinds are
    /// never lent, so never the same.
    #[inline]
    pub(crate) fn same(&self, other: &Owner) -> bool {
        match (self, other) {
            (Owner::Block(this), Owner::Block(other)) => this.same(other),
            (Owner::Adopted(this), Owner::Adopted(other)) => this.same(other),
            (Owner::Pool(this), Owner::Pool(other)) => this.same(other),
            _ => false,
        }
    }

    /// The count of a pool slot's, a heap block's, a vector's or another
    /// provider's slot's holders,
    /// which each reaches through the pointer it holds first, so that they
    /// are counted the same way; `None` for other kinds.
    #[inline(always)]
    pub(crate) fn count(&self) -> Option<&AtomicU32> {
        if self.tag() & COUNTED == 0 {
            return None;
        }
        // SAFETY: a counted kind's first word is the pointer to its count,
        // which this holder keeps alive.
        Some(unsafe {
            &*core::ptr::from_ref(self)
                .cast::<*const AtomicU32>()
                .add(1)
                .read()
        })
    }

    // The tag, the owner's first word, as `repr(usize)` lays it out.
    #[inline(always)]
    fn tag(&self) -> usize {
        // SAFETY: as for `count`.
        unsafe { core::ptr::from_ref(self).cast::<usize>().read() }
    }

    // Whether the owner is static bytes, by its tag, tested apart from the
    // counted kinds' bit so that neither test is merged into the other.
    #[inline(always)]
    fn is_static(&self) -> bool {
        self.tag() == 0
    }

    /// Count another holder of a vector behind its own `Arc`, of a slice or
    /// of a foreign owner, inline, which a bitwise copy of this owner then
    /// is; other kinds are counted apart.
    #[inline(always)]
    pub(crate) fn retain_shared(&self) {
        match self {
            Owner::Shared(vector) => core::mem::forget(Arc::clone(vector)),
            Owner::Slice(slice) => core::mem::forget(Arc::clone(slice)),
            Owner::Foreign(owner) => core::mem::forget(Arc::clone(owner)),
            _ => unreachable!("counted and static owners are counted apart"),
        }
    }

    /// Another holder of the same storage, inline: a pool's slot, a heap
    /// block, a vector and another provider's slot are counted alike, owners
    /// behind an `Arc` by the `Arc`, and static bytes need nothing; the
    /// copy is then the new holder, whatever the kind. Nothing is called but
    /// to panic or abort, so that the paths meet with nothing to merge and
    /// nothing kept across a call.
    #[inline(always)]
    pub(crate) fn share(&self) -> Self {
        if let Some(count) = self.count() {
            if count.fetch_add(1, Ordering::Relaxed) >= COUNT_LIMIT {
                too_many_holders(count);
            }
        } else if !self.is_static() {
            self.retain_shared();
        }
        // SAFETY: the owner's count, if any, now counts the copy, which holds
        // the same storage.
        unsafe { self.copy() }
    }

    /// A bitwise copy, word by word, so that the copy is kept in registers
    /// rather than copied through memory.
    ///
    /// # Safety
    ///
    /// The copy must be counted as a holder of the storage.
    #[inline(always)]
    unsafe fn copy(&self) -> Self {
        // SAFETY: an owner's words are an owner; the caller counts the copy.
        unsafe { core::mem::transmute::<[MaybeUninit<usize>; WORDS], Owner>(words(self)) }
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

/// Drop a handle's owner, once, from the handle's drop: static bytes need
/// nothing, tested first where `STATIC_FIRST`, as by the shared handle, whose
/// static headers lists drop often; a pool's slot is counted out and returned
/// inline, tested next, so that where its kind is known, as where a pool's
/// buffer is acquired and dropped, the tests fold away; the count of a heap
/// block, a vector or another provider's slot is decremented inline; the
/// last holder's free and the owners behind an `Arc` are dropped out of line,
/// as the owner's words in registers, so that dropping a handle stays small
/// enough to inline and its fields stay where they are.
///
/// A holder the count shows alone is the last without a read-modify-write,
/// so that it writes nothing a neighbouring slot's count shares a line with;
/// the acquire load orders every earlier holder's accesses before the free.
/// Otherwise the decrement both releases this holder's accesses and, when it
/// was the last after all, acquires the others'.
#[inline(always)]
pub(crate) fn drop_owner<const STATIC_FIRST: bool>(owner: &mut ManuallyDrop<Owner>) {
    if STATIC_FIRST && owner.is_static() {
    } else if let Owner::Pool(slot) = &**owner {
        // The last of several stores the free slot's count back as it finds
        // itself the last.
        let readers = slot.readers();
        if readers.load(Ordering::Acquire) == 1 || crate::slot_pool::last_of_several(readers) {
            // SAFETY: the owner is dropped once, here, and never used again.
            unsafe { core::ptr::read(slot).free() };
        }
    } else if let Some(count) = owner.count() {
        if count.load(Ordering::Acquire) == 1 || count.fetch_sub(1, Ordering::AcqRel) == 1 {
            // SAFETY: as for the slot.
            unsafe { free(owner) };
        }
    } else if STATIC_FIRST || !owner.is_static() {
        let [tag, first, second, third] = words(owner);
        // SAFETY: as for the slot.
        unsafe { drop_other(tag, first, second, third) };
    }
}

// An owner is four words: its tag and up to three of its kind's.
const WORDS: usize = 4;
const _: () = assert!(size_of::<Owner>() == WORDS * size_of::<usize>());

// An owner's words, each read apart, so that an owner kept in registers stays
// there; any may be padding, which `MaybeUninit` keeps.
#[inline(always)]
fn words(owner: &Owner) -> [MaybeUninit<usize>; WORDS] {
    let words = core::ptr::from_ref(owner).cast::<MaybeUninit<usize>>();
    // SAFETY: an owner is whole words, within it.
    unsafe {
        [
            words.read(),
            words.add(1).read(),
            words.add(2).read(),
            words.add(3).read(),
        ]
    }
}

// Free the storage the last holder of a heap block, a vector or another
// provider's slot, counted out, held. The owner goes out of line as its
// words, in registers, so that nothing is copied to the stack for the call.
//
// # Safety
//
// The owner must be a counted one other than a pool's slot, its last holder,
// and never used again.
#[inline(always)]
unsafe fn free(owner: &ManuallyDrop<Owner>) {
    let [tag, count, first, second] = words(owner);
    // SAFETY: as the caller guarantees.
    unsafe { free_words(first, second, tag, count) };
}

// # Safety
//
// As for `free`, of the owner whose words these are.
#[inline(never)]
unsafe fn free_words(
    first: MaybeUninit<usize>,
    second: MaybeUninit<usize>,
    tag: MaybeUninit<usize>,
    count: MaybeUninit<usize>,
) {
    // SAFETY: the words of an owner, in order; held so that nothing is
    // dropped but by the arm that frees it.
    let mut owner = ManuallyDrop::new(unsafe {
        core::mem::transmute::<[MaybeUninit<usize>; WORDS], Owner>([tag, count, first, second])
    });
    // SAFETY: the last holder frees its storage, once.
    unsafe {
        match &mut *owner {
            Owner::Block(block) => core::ptr::read(block).free(),
            Owner::Vec(vector) | Owner::Adopted(vector) => core::ptr::read(vector).free(),
            Owner::Slot(slot) => core::ptr::read(slot).free(),
            _ => unreachable!("only a block, a vector or a slot is freed so"),
        }
    }
}

// Drop an owner behind an `Arc`, as its words, in registers, so that the
// handle dropping it need not be kept on the stack to pass it.
//
// # Safety
//
// The words of an owner, which is dropped once, here, and never used again.
#[cold]
#[inline(never)]
unsafe fn drop_other(
    tag: MaybeUninit<usize>,
    first: MaybeUninit<usize>,
    second: MaybeUninit<usize>,
    third: MaybeUninit<usize>,
) {
    // SAFETY: as the caller guarantees.
    drop(unsafe {
        core::mem::transmute::<[MaybeUninit<usize>; WORDS], Owner>([tag, first, second, third])
    });
}

#[cfg(test)]
mod tests;
