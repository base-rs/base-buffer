// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

//! A list reused across messages keeps their order without allocating: own
//! data before, between and after shared segments stays where it is written.

use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
};

use base_buffer::{BufferList, SharedBuffer};

thread_local! {
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
    static LIVE: Cell<isize> = const { Cell::new(0) };
}

// Counts this thread's allocations, so that tests running beside it do not
// disturb the count.
struct Counting;

// SAFETY: forwards to the system allocator, counting.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.with(|count| count.set(count.get() + 1));
        LIVE.with(|live| live.set(live.get() + layout.size() as isize));
        // SAFETY: the caller's layout, as `GlobalAlloc::alloc` requires.
        unsafe { System.alloc(layout) }
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        ALLOCATIONS.with(|count| count.set(count.get() + 1));
        LIVE.with(|live| live.set(live.get() + size as isize - layout.size() as isize));
        // SAFETY: the caller's block, as `GlobalAlloc::realloc` requires.
        unsafe { System.realloc(pointer, layout, size) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        LIVE.with(|live| live.set(live.get() - layout.size() as isize));
        // SAFETY: the caller's block, as `GlobalAlloc::dealloc` requires.
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn allocations() -> usize {
    ALLOCATIONS.with(Cell::get)
}

// What `round` allocates on a reused list, after two rounds to warm it up.
fn steady(list: &mut BufferList, mut round: impl FnMut(&mut BufferList)) -> usize {
    for _ in 0..2 {
        round(list);
        list.clear();
    }
    let before = allocations();
    round(list);
    list.clear();
    allocations() - before
}

#[test]
fn a_list_is_no_larger_than_a_stream_buffer_and_a_list_of_shared_segments() {
    // The body buffer it replaces was 256 bytes: a stream buffer and a list
    // of shared segments.
    assert!(std::mem::size_of::<BufferList>() <= 256);
}

#[test]
fn headers_before_shared_payloads_allocate_nothing() {
    let payload = SharedBuffer::from(vec![7u8; 4096]);
    let more = SharedBuffer::from(vec![8u8; 70_000]);
    let mut list = BufferList::new();
    // One message, as fan-out writes each connection's.
    assert_eq!(
        steady(&mut list, |list| {
            list.extend(&[0x82, 0x7e, 0x10, 0x00]);
            list.give(payload.clone());
            assert_eq!(list.count(), 2);
        }),
        0
    );
    // Several, batched into one list before a write.
    assert_eq!(
        steady(&mut list, |list| {
            for message in [&payload, &more, &payload, &more] {
                list.extend(&[0x82, 0x7e, 0x10, 0x00]);
                list.give(message.clone());
            }
            assert_eq!(list.count(), 8);
        }),
        0
    );
}

#[test]
fn framing_after_and_between_shared_pieces_allocates_nothing() {
    // Chunked framing: a size line before each chunk, its closing line after
    // it, then a trailer section after the last.
    let chunk = SharedBuffer::from(vec![1u8; 8192]);
    let mut list = BufferList::new();
    assert_eq!(
        steady(&mut list, |list| {
            for _ in 0..3 {
                list.extend(b"2000\r\n");
                list.give(chunk.clone());
                list.extend(b"\r\n");
            }
            list.extend(b"0\r\ntrailer: yes\r\n\r\n");
            assert_eq!(list.count(), 7);
            assert_eq!(list.len(), 3 * (6 + 8192 + 2) + 19);
        }),
        0
    );
    // And consumed a piece at a time, as a writer that takes part of a
    // write advances.
    assert_eq!(
        steady(&mut list, |list| {
            list.extend(b"2000\r\n");
            list.give(chunk.clone());
            list.extend(b"\r\n");
            list.give(chunk.clone());
            while !list.is_empty() {
                let n = list.data().len().min(1000);
                list.advance(n);
            }
        }),
        0
    );
}

#[test]
fn a_list_drained_or_gathered_keeps_room_for_a_few_segments() {
    // However many segments it once held, a list emptied by taking its front,
    // gathering it or clearing it keeps its own storage and, after a smaller
    // round, room for a few segments, and no more.
    let chunk = SharedBuffer::from(vec![2u8; 4096]);
    let live = || LIVE.with(Cell::get);
    for drain in 0..3 {
        let before = live();
        let mut list = BufferList::with_read_size(1024);
        for _ in 0..1000 {
            list.extend(b"hd");
            list.give(chunk.clone());
        }
        match drain {
            0 => while list.take_front(usize::MAX).is_some() {},
            1 => assert_eq!(list.data_mut().len(), 1000 * (2 + 4096)),
            _ => {}
        }
        list.clear();
        // Kept for a round like it, and returned after a smaller one.
        assert!(live() - before > 100_000 || drain == 0);
        list.extend(b"hd");
        list.give(chunk.clone());
        list.extend(b"hd");
        list.give(chunk.clone());
        list.clear();
        // The own storage, back to twice its read size at most, the queue's
        // box and room for a few entries.
        let kept = live() - before;
        assert!(kept <= 4096, "{drain}: {kept} bytes kept");
        drop(list);
    }
}

#[test]
fn batches_larger_than_the_room_kept_allocate_nothing_once_warm() {
    // A reused list batching large messages, a header and a shared payload
    // each, two segments, allocates nothing in a round after the first,
    // however many it batches, consumed by a write or cleared.
    let payload = SharedBuffer::from(vec![7u8; 4096]);
    for messages in [4, 16, 64] {
        for advance in [true, false] {
            let mut list = BufferList::new();
            for round in 0..6 {
                let before = allocations();
                for _ in 0..messages {
                    list.extend(&[0x82, 0x7e, 0x10, 0x00]);
                    list.give(payload.clone());
                }
                assert_eq!(list.count(), 2 * messages);
                if advance {
                    let n = list.len();
                    list.advance(n);
                }
                list.clear();
                if round > 0 {
                    assert_eq!(
                        allocations() - before,
                        0,
                        "{messages} messages, round {round}"
                    );
                }
            }
        }
    }
    // Draining with take_front, its queue too: only the small headers taken
    // out to keep are copied, one block each.
    let mut list = BufferList::new();
    for round in 0..4 {
        let before = allocations();
        for _ in 0..16 {
            list.extend(&[0x82, 0x7e, 0x10, 0x00]);
            list.give(payload.clone());
        }
        while list.take_front(usize::MAX).is_some() {}
        list.clear();
        if round > 0 {
            assert_eq!(allocations() - before, 16);
        }
    }
}

#[test]
fn a_spike_of_segments_is_returned_after_a_smaller_round() {
    // A round of many segments keeps its queue for a round like it; after a
    // smaller round, the list keeps room for that one, not the spike.
    let chunk = SharedBuffer::from(vec![2u8; 4096]);
    let live = || LIVE.with(Cell::get);
    let mut list = BufferList::with_read_size(1024);
    let round = |list: &mut BufferList, messages: usize| {
        for _ in 0..messages {
            list.extend(b"hd");
            list.give(chunk.clone());
        }
        list.clear();
    };
    round(&mut list, 16);
    let small = live();
    round(&mut list, 1000);
    assert!(live() - small > 100_000);
    round(&mut list, 16);
    assert!(live() - small <= 2048, "{} bytes kept", live() - small);
}
