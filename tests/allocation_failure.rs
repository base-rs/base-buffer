// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

//! A failed allocation that panics, as one does by default without `std`,
//! while a stream buffer tracks storage it gives up, through the real
//! allocator's failure path: the buffer is left whole. It needs the unstable
//! allocation error hook, so it runs under Miri, on its pinned nightly; unit
//! tests check every such allocation on stable.

#![cfg(miri)]
#![feature(alloc_error_hook)]

use base_buffer::{SharedBuffer, StreamBuffer};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
    panic::{AssertUnwindSafe, catch_unwind},
};

struct Failing;

std::thread_local! {
    // Whether the next small allocation of this thread fails.
    static ARMED: Cell<bool> = const { Cell::new(false) };
}

// SAFETY: every allocation is the system allocator's, or a failure.
unsafe impl GlobalAlloc for Failing {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // The record of storage moved off, or an entry in it, rather than a
        // block.
        if layout.size() < 256
            && ARMED
                .try_with(|armed| armed.replace(false))
                .unwrap_or(false)
        {
            return std::ptr::null_mut();
        }
        // SAFETY: as the caller guarantees.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, address: *mut u8, layout: Layout) {
        // SAFETY: as the caller guarantees.
        unsafe { System.dealloc(address, layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: as the caller guarantees.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, address: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        // SAFETY: as the caller guarantees.
        unsafe { System.realloc(address, layout, size) }
    }
}

#[global_allocator]
static GLOBAL: Failing = Failing;

// A buffer of 64 KiB reads, a 600-byte piece of whose 200,000-byte storage
// is shared freely, holding it.
fn sharing_freely() -> (StreamBuffer, SharedBuffer) {
    let mut buffer = StreamBuffer::with_read_size(64 << 10);
    buffer.reserve(200_000);
    buffer.extend(&[1; 1000]);
    let piece = buffer.take_front(600);
    (buffer, piece)
}

// Run `change` with the next small allocation failing; whether it panicked.
fn failing(change: impl FnOnce()) -> bool {
    std::alloc::set_alloc_error_hook(|layout| panic!("allocation of {layout:?} failed"));
    ARMED.with(|armed| armed.set(true));
    let failed = catch_unwind(AssertUnwindSafe(change)).is_err();
    ARMED.with(|armed| armed.set(false));
    failed
}

#[test]
fn a_failed_allocation_tracking_storage_released_leaves_the_buffer_empty() {
    let (mut buffer, piece) = sharing_freely();
    // Clearing releases storage past twice the read size.
    assert!(failing(|| buffer.clear()));
    assert_eq!((buffer.len(), buffer.capacity()), (0, 0));
    buffer.extend(&[3; 4096]);
    assert_eq!(buffer.data(), &[3; 4096][..]);
    assert_eq!(piece, &[1; 600][..]);
}

#[test]
fn a_failed_allocation_tracking_storage_moved_off_leaves_the_data_moved() {
    let (mut buffer, piece) = sharing_freely();
    buffer.reserve(0);
    let room = buffer.capacity() - 1000;
    // More data than the storage has room for moves it to a new block.
    assert!(failing(|| buffer.extend(&vec![2; room + 1])));
    assert_eq!(buffer.data(), &[1; 400][..]);
    assert!(buffer.capacity() > room);
    buffer.extend(&[3; 4096]);
    assert_eq!(&buffer.data()[400..], &[3; 4096][..]);
    assert_eq!(piece, &[1; 600][..]);
}
