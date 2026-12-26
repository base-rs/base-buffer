// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

use super::*;
use crate::{OwnedBuffer, SharedBuffer, block::BytePointer};
use alloc::{boxed::Box, vec};
use core::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

// A ring of slots a device must have back soon, as io_uring's provided
// buffers or a driver's receive ring: scarce storage, counted.
struct Ring {
    bytes: Box<[core::cell::UnsafeCell<u8>]>,
    holders: Box<[AtomicUsize]>,
    // The slots back in the ring, ready to receive into.
    ready: Mutex<alloc::vec::Vec<usize>>,
    refills: AtomicUsize,
}

// SAFETY: the bytes are reached only through windows of slots their holders
// own, under the handles' rules, and the counts are atomic.
unsafe impl Sync for Ring {}

const SIZE: usize = 64;

impl Ring {
    fn new(slots: usize) -> Self {
        Self {
            bytes: (0..slots * SIZE)
                .map(|_| core::cell::UnsafeCell::new(0))
                .collect(),
            holders: (0..slots).map(|_| AtomicUsize::new(0)).collect(),
            ready: Mutex::new((0..slots).collect()),
            refills: AtomicUsize::new(0),
        }
    }

    // A received frame of `bytes` in a slot taken from the ring.
    fn receive(&self, bytes: &[u8]) -> Option<OwnedBuffer> {
        self.receive_as(&RING, bytes)
    }

    fn receive_as(&self, table: &'static StorageTable, bytes: &[u8]) -> Option<OwnedBuffer> {
        let index = self.ready.lock().unwrap().pop()?;
        self.holders[index].store(1, Ordering::Relaxed);
        let slot = Slot {
            table,
            state: NonNull::from(self).cast(),
            index,
        };
        let base = slot.base();
        // SAFETY: the slot is this holder's alone, within the ring.
        unsafe { core::ptr::copy_nonoverlapping(bytes.as_ptr(), base.as_ptr(), bytes.len()) };
        Some(OwnedBuffer::from_parts(
            Owner::Slot(slot),
            BytePointer(base),
            bytes.len(),
            0,
            SIZE - bytes.len(),
        ))
    }

    fn ready(&self) -> usize {
        self.ready.lock().unwrap().len()
    }
}

const RING_TABLE: StorageTable = StorageTable {
    retain: |state, index| {
        // SAFETY: a holder keeps the ring alive.
        let ring = unsafe { state.cast::<Ring>().as_ref() };
        ring.holders[index].fetch_add(1, Ordering::Relaxed);
    },
    release: |state, index| {
        // SAFETY: as above.
        let ring = unsafe { state.cast::<Ring>().as_ref() };
        if ring.holders[index].fetch_sub(1, Ordering::AcqRel) == 1 {
            // Refilled: the slot goes back to the ring to receive into.
            ring.ready.lock().unwrap().push(index);
            ring.refills.fetch_add(1, Ordering::Relaxed);
        }
    },
    is_unique: |state, index| {
        // SAFETY: as above.
        let ring = unsafe { state.cast::<Ring>().as_ref() };
        ring.holders[index].load(Ordering::Acquire) == 1
    },
    capacity: |_, _| SIZE,
    base: |state, index| {
        // SAFETY: as above; the slot is within the ring's bytes.
        let ring = unsafe { state.cast::<Ring>().as_ref() };
        // From the whole ring's bytes, so that the pointer reaches the slot's
        // every byte, not only its first.
        let start = core::cell::UnsafeCell::raw_get(ring.bytes.as_ptr().wrapping_add(index * SIZE));
        NonNull::new(start).unwrap()
    },
    class: Class::Scarce,
    available: |_| false,
};

static RING: StorageTable = RING_TABLE;

// The same ring, as storage a kept piece may keep, as a heap block's.
static ABUNDANT: StorageTable = StorageTable {
    class: Class::Abundant,
    ..RING_TABLE
};

// The same ring, as bounded storage, as a pool's: a kept piece keeps its slot
// while the ring has another ready.
static BOUNDED: StorageTable = StorageTable {
    class: Class::Bounded,
    available: |state| {
        // SAFETY: a holder keeps the ring alive.
        unsafe { state.cast::<Ring>().as_ref() }.ready() != 0
    },
    ..RING_TABLE
};

#[test]
fn scarce_storage_is_copied_whenever_kept_and_its_ring_refills() {
    let ring = Ring::new(2);
    let frame = ring.receive(&[5; SIZE]).unwrap();
    assert_eq!(frame.owner.class(), Class::Scarce);
    assert_eq!(ring.ready(), 1);
    // Shared within the call, it holds the slot; kept beyond it, even whole,
    // it is copied, and the slot goes back to the ring.
    let shared = frame.share();
    assert_eq!(shared.owner.class(), Class::Scarce);
    let address = shared.as_ptr();
    let kept = shared.clone().keep();
    assert_ne!(kept.as_ptr(), address);
    assert_eq!(kept, vec![5; SIZE]);
    assert_eq!(kept.owner.class(), Class::Abundant);
    drop(shared);
    assert_eq!(ring.ready(), 2);
    assert_eq!(ring.refills.load(Ordering::Relaxed), 1);
    // A stream buffer reading from it copies any piece it keeps.
    let mut frame = ring.receive(&[6; SIZE]).unwrap();
    let front = frame.split_to(8);
    assert_eq!(ring.ready(), 1);
    let unique = front.share().try_unique().unwrap_err();
    drop(frame);
    let mut unique = unique.try_unique().unwrap();
    assert_eq!((unique.headroom(), unique.tailroom()), (0, SIZE - 8));
    unique.append(1).unwrap()[0] = 7;
    drop(unique);
    assert_eq!(ring.ready(), 2);
    let both = (ring.receive(b"a").unwrap(), ring.receive(b"b").unwrap());
    assert!(ring.receive(b"c").is_none());
    drop(both);
    assert_eq!(ring.refills.load(Ordering::Relaxed), 4);
}

#[test]
fn every_owner_is_shared_and_classed() {
    let owners = [
        SharedBuffer::from_static(b"static"),
        SharedBuffer::copy_from_slice(b"block"),
        SharedBuffer::from(b"vector".to_vec()),
        SharedBuffer::from(alloc::sync::Arc::<[u8]>::from(&b"slice"[..])),
        SharedBuffer::from_owner(alloc::sync::Arc::new(alloc::string::String::from(
            "foreign",
        ))),
    ];
    for owner in owners {
        let clone = owner.clone();
        assert_eq!(clone, owner);
        assert_eq!(clone.owner.class(), Class::Abundant);
    }
}

#[test]
fn only_the_same_writable_storage_is_the_same() {
    let block = SharedBuffer::copy_from_slice(b"block");
    let other = SharedBuffer::copy_from_slice(b"block");
    let vector = alloc::sync::Arc::new(b"vector".to_vec());
    let pool = crate::SlotPool::new(2, 8).unwrap();
    let slot = pool.try_acquire().unwrap();
    let owners = [
        &block.owner,
        &other.owner,
        &Owner::Adopted(vector.clone()),
        &slot.owner,
        &Owner::Vec(vector.clone()),
        &Owner::Static,
    ];
    for (i, this) in owners.iter().enumerate() {
        for (j, that) in owners.iter().enumerate() {
            assert_eq!(this.same(that), i == j && i < 4, "{i} {j}");
        }
    }
    assert!(Owner::Adopted(vector.clone()).same(&Owner::Adopted(vector)));
    assert_eq!(slot.owner.class(), Class::Bounded);
}

#[test]
fn bounded_slots_are_kept_while_their_provider_has_another() {
    let ring = Ring::new(2);
    let frame = ring.receive_as(&BOUNDED, &[9; SIZE]).unwrap().share();
    assert_eq!(frame.owner.class(), Class::Bounded);
    let address = frame.as_ptr();
    assert_eq!(frame.clone().keep().as_ptr(), address);
    // With none ready, a kept piece is copied, so that the ring is not
    // starved.
    let other = ring.receive(b"x").unwrap();
    assert_ne!(frame.clone().keep().as_ptr(), address);
    drop((frame, other));
    assert_eq!(ring.ready(), 2);
}

#[test]
fn abundant_slots_are_kept_by_size_alone() {
    let ring = Ring::new(1);
    let frame = ring.receive_as(&ABUNDANT, &[8; SIZE]).unwrap().share();
    assert_eq!(frame.owner.class(), Class::Abundant);
    let address = frame.as_ptr();
    assert_eq!(frame.clone().keep().as_ptr(), address);
    assert_ne!(frame.range(..4).keep().as_ptr(), address);
    drop(frame);
    assert_eq!(ring.ready(), 1);
}
