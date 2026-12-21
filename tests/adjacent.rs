// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

//! A loan of another buffer's storage that lies right after a full vector's,
//! as size-class allocators place allocations of a size back to back, is
//! copied, never taken as the vector's own room.

use std::{
    alloc::{GlobalAlloc, Layout, System},
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
};

use base_buffer::StreamBuffer;

// While `ARENA_ON`, byte vectors are handed out back to back from an arena,
// which is never freed; everything else comes from the system.
struct Arena;

const ARENA: usize = 4096;
static ARENA_ON: AtomicBool = AtomicBool::new(false);
static mut BYTES: [u8; ARENA] = [0; ARENA];
static NEXT: AtomicUsize = AtomicUsize::new(0);

fn arena() -> *mut u8 {
    (&raw mut BYTES).cast::<u8>()
}

// SAFETY: arena allocations are disjoint and never reused; others are the
// system's.
unsafe impl GlobalAlloc for Arena {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if ARENA_ON.load(Ordering::SeqCst) && layout.align() == 1 {
            let at = NEXT.fetch_add(layout.size(), Ordering::SeqCst);
            assert!(at + layout.size() <= ARENA, "arena exhausted");
            // SAFETY: within the arena.
            return unsafe { arena().add(at) };
        }
        // SAFETY: as the caller asks.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        let start = arena() as usize;
        if !(start..start + ARENA).contains(&(pointer as usize)) {
            // SAFETY: allocated by the system.
            unsafe { System.dealloc(pointer, layout) }
        }
    }
}

#[global_allocator]
static ALLOCATOR: Arena = Arena;

#[test]
fn a_loan_right_after_a_full_vector_is_copied() {
    ARENA_ON.store(true, Ordering::SeqCst);
    let mut mine: Vec<u8> = Vec::with_capacity(16);
    let mut theirs: Vec<u8> = Vec::with_capacity(64);
    ARENA_ON.store(false, Ordering::SeqCst);
    assert_eq!(mine.as_ptr().wrapping_add(16), theirs.as_ptr());
    mine.extend_from_slice(&[1; 16]);
    theirs.push(0);
    // Full, its data ends where the other vector starts.
    let mut buffer = StreamBuffer::from(mine);
    let mut other = StreamBuffer::from(theirs);
    other.advance(1);
    let loan = other.lend_up_to(64);
    buffer.restore(loan, 64);
    assert_eq!(buffer.len(), 80);
    assert!(buffer.capacity() >= 80);
    assert_ne!(buffer.data().as_ptr(), arena());
    drop(other);
    assert_eq!(&buffer.data()[..16], &[1; 16]);
    assert_eq!(buffer.spare_up_to(16).len(), 16);
    // So is one lent to a buffer reused for reads.
    ARENA_ON.store(true, Ordering::SeqCst);
    let mut mine: Vec<u8> = Vec::with_capacity(16);
    let mut theirs: Vec<u8> = Vec::with_capacity(64);
    ARENA_ON.store(false, Ordering::SeqCst);
    assert_eq!(mine.as_ptr().wrapping_add(16), theirs.as_ptr());
    mine.extend_from_slice(&[2; 16]);
    theirs.push(0);
    let mut buffer = StreamBuffer::from(mine);
    let mut other = StreamBuffer::from(theirs);
    other.advance(1);
    let mut lent = StreamBuffer::new();
    other.lend_to(&mut lent);
    lent.extend(b"read");
    assert!(buffer.restore_from(&mut lent));
    assert_eq!(buffer.data(), [&[2; 16][..], b"read"].concat());
    assert_ne!(buffer.data().as_ptr(), arena());
    assert!(lent.is_empty() && lent.capacity() == 0);
}
