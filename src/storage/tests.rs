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
        let index = self.ready.lock().unwrap().pop()?;
        self.holders[index].store(1, Ordering::Relaxed);
        let slot = Slot {
            table: &RING,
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

static RING: StorageTable = StorageTable {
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
        NonNull::new(ring.bytes[index * SIZE].get()).unwrap()
    },
    class: Class::Scarce,
    available: |_| false,
};

#[test]
fn scarce_storage_is_copied_whenever_kept_and_its_ring_refills() {
    let ring = Ring::new(2);
    let frame = ring.receive(&[5; SIZE]).unwrap();
    assert_eq!(frame.class(), Class::Scarce);
    assert_eq!(ring.ready(), 1);
    // Shared within the call, it holds the slot; kept beyond it, even whole,
    // it is copied, and the slot goes back to the ring.
    let shared = frame.share();
    assert_eq!(shared.class(), Class::Scarce);
    let address = shared.as_ptr();
    let kept = shared.clone().keep();
    assert_ne!(kept.as_ptr(), address);
    assert_eq!(kept, vec![5; SIZE]);
    assert_eq!(kept.class(), Class::Abundant);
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
        assert_eq!(clone.class(), Class::Abundant);
    }
}
