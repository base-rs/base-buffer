// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

//! A buffer whose storage fails to grow, as an allocator refusing to
//! reallocate makes it, panics, leaving what it was given in order.

use std::{
    alloc::{GlobalAlloc, Layout, System},
    panic::{AssertUnwindSafe, catch_unwind},
    sync::atomic::{AtomicBool, Ordering},
};

use base_buffer::StreamBuffer;

// The system's, refusing to reallocate to more than `LARGE` bytes while
// `REFUSING`, which a panic's own small allocations never ask for.
struct Refusing;

static REFUSING: AtomicBool = AtomicBool::new(false);
const LARGE: usize = 1 << 20;

// SAFETY: the system's, but for refusals, which are allowed.
unsafe impl GlobalAlloc for Refusing {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: as the caller asks.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // SAFETY: as the caller asks.
        unsafe { System.dealloc(pointer, layout) }
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        if REFUSING.load(Ordering::SeqCst) && size > LARGE {
            return std::ptr::null_mut();
        }
        // SAFETY: as the caller asks.
        unsafe { System.realloc(pointer, layout, size) }
    }
}

#[global_allocator]
static ALLOCATOR: Refusing = Refusing;

#[test]
fn a_loan_copied_when_growth_fails_leaves_its_buffer_empty() {
    let mut buffer = StreamBuffer::with_read_size(LARGE);
    buffer.extend(&vec![1; LARGE]);
    let capacity = buffer.capacity();
    assert!(capacity >= LARGE);
    buffer.extend(&vec![2; capacity - LARGE]);
    // A loan of another buffer's room, copied after a full buffer.
    let mut other = StreamBuffer::with_read_size(64);
    let mut lent = StreamBuffer::new();
    other.lend_to(&mut lent);
    lent.extend(b"read");
    REFUSING.store(true, Ordering::SeqCst);
    let restored = catch_unwind(AssertUnwindSafe(|| buffer.restore_from(&mut lent)));
    REFUSING.store(false, Ordering::SeqCst);
    assert!(restored.is_err());
    // The loan went with the panic; nothing reaches it.
    assert!(lent.is_empty() && lent.capacity() == 0 && lent.data().is_empty());
    assert_eq!(lent.spare_up_to(8).len(), 8);
    // The buffer that could not grow is whole.
    assert_eq!(buffer.len(), capacity);
    assert!(buffer.data()[..LARGE].iter().all(|&byte| byte == 1));
    drop(other);
}
