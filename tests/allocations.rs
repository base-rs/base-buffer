// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

//! A list reused across messages keeps their order without allocating: own
//! data before, between and after shared segments stays where it is written.

use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
};

use base_buffer::{BufferList, SharedBuffer, SlotPool};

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
fn a_shared_buffer_is_six_words() {
    // An owner of two words, the address and the length: smaller than the
    // eight words it was before storage was held as kinds behind one owner.
    assert_eq!(std::mem::size_of::<SharedBuffer>(), 6 * size_of::<usize>());
    assert_eq!(
        std::mem::size_of::<Option<SharedBuffer>>(),
        std::mem::size_of::<SharedBuffer>()
    );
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
            assert_eq!(list.segments().len(), 2);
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
            assert_eq!(list.segments().len(), 8);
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
            assert_eq!(list.segments().len(), 7);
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
                let n = list.front().unwrap_or_default().len().min(1000);
                list.advance(n);
            }
        }),
        0
    );
}

// A header of a large WebSocket message and its shared payload, `messages`
// times: two segments each.
fn batch(list: &mut BufferList, payload: &SharedBuffer, messages: usize) {
    for _ in 0..messages {
        list.extend(&[0x82, 0x7e, 0x10, 0x00]);
        list.give(payload.clone());
    }
}

// Rounds of each pattern: enough to pass warm-up and cycle every size, and
// fewer under Miri, which runs every pattern too.
const ROUNDS: usize = if cfg!(miri) { 20 } else { 40 };

// The bytes the own pieces of `messages` batched messages cost when `how`
// takes them out to keep: a block each, copied as small.
fn copies(how: &str, messages: usize) -> usize {
    match how {
        "take fronts, then clear" | "take fronts to the end" | "settle, then clear" => messages,
        _ => 0,
    }
}

// The ways a writer empties a batched list, each of which empties its queue.
const EMPTYINGS: [&str; 9] = [
    "clear",
    "advance all",
    "advance in two",
    "advance a segment at a time",
    "advance most, then gather",
    "take fronts, then clear",
    "take fronts to the end",
    "advance most, add three, advance all",
    "settle, then clear",
];

fn empty(list: &mut BufferList, payload: &SharedBuffer, how: &str) {
    match how {
        "clear" => {}
        "advance all" => list.advance(list.len()),
        "advance in two" => {
            list.advance(list.len() - 2048);
            list.advance(list.len());
        }
        "advance a segment at a time" => {
            while !list.is_empty() {
                list.advance(list.front().unwrap_or_default().len());
            }
        }
        "advance most, then gather" => {
            list.advance(list.len() - 100);
            assert_eq!(list.make_contiguous().len(), 100);
        }
        "take fronts, then clear" => {
            while list.segments().len() > 1 {
                list.take_front(usize::MAX);
            }
        }
        "take fronts to the end" => while list.take_front(usize::MAX).is_some() {},
        "advance most, add three, advance all" => {
            list.advance(list.len() - 100);
            batch(list, payload, 3);
            list.advance(list.len());
        }
        "settle, then clear" => {
            list.own_mut();
        }
        _ => unreachable!(),
    }
    list.clear();
}

#[test]
fn batches_allocate_nothing_once_warm_however_they_are_written_out() {
    // A reused list batching large messages allocates nothing in a round
    // after the first two, for batches larger than the room it keeps at least,
    // of the same size or varying, however the round empties it, but for the
    // small headers taken out to keep, copied into a block each.
    let payload = SharedBuffer::from(vec![7u8; 4096]);
    for sizes in [
        &[4][..],
        &[16],
        &[64],
        &[16, 4],
        &[64, 16],
        &[4, 64],
        &[9, 16],
    ] {
        for how in EMPTYINGS {
            let mut list = BufferList::new();
            for round in 0..ROUNDS {
                let messages = sizes[round % sizes.len()];
                let before = allocations();
                batch(&mut list, &payload, messages);
                assert_eq!(list.segments().len(), 2 * messages);
                empty(&mut list, &payload, how);
                if round >= 2 {
                    assert_eq!(
                        allocations() - before,
                        copies(how, messages),
                        "{sizes:?} messages, {how}, round {round}"
                    );
                }
            }
        }
    }
}

// The bytes this thread holds.
fn live() -> isize {
    LIVE.with(Cell::get)
}

const ENTRY: isize = size_of::<SharedBuffer>() as isize;

#[test]
fn a_spike_of_segments_is_kept_while_needed_and_returned_after_sixteen_smaller_emptyings() {
    // A round of many segments keeps the queue's memory through fifteen
    // smaller emptyings, however the list is emptied, and the sixteenth
    // returns it, to room for the most any of them held. Adding to a list
    // after its queue emptied empties it twice in a round.
    let payload = SharedBuffer::from(vec![2u8; 4096]);
    for how in EMPTYINGS {
        let mut list = BufferList::with_read_size(1024);
        batch(&mut list, &payload, 16);
        empty(&mut list, &payload, how);
        let small = live();
        batch(&mut list, &payload, 1000);
        empty(&mut list, &payload, how);
        assert!(live() - small > 1000 * ENTRY, "{how}");
        let rounds = if how == "advance most, add three, advance all" {
            8
        } else {
            16
        };
        for round in 1..=rounds {
            batch(&mut list, &payload, 16);
            empty(&mut list, &payload, how);
            if round < rounds {
                assert!(live() - small > 1000 * ENTRY, "{how}, round {round}");
            }
        }
        assert!(live() <= small, "{how}: {} bytes kept", live() - small);
    }
}

#[test]
fn a_queue_past_the_limit_is_returned_at_once() {
    // A queue holding more than 4 MiB returns to room for a few segments as
    // soon as it empties.
    let payload = SharedBuffer::from(vec![2u8; 4096]);
    let mut list = BufferList::with_read_size(1024);
    batch(&mut list, &payload, 2);
    list.clear();
    let small = live();
    // 79,999 entries, a queue of 131,072, 8 MiB.
    batch(&mut list, &payload, 40_000);
    assert!(live() - small > (4 << 20) as isize);
    // Advancing empties the queue; clearing then returns the grown own
    // storage too.
    list.advance(list.len());
    list.clear();
    // At most the own storage at twice its read size, and eight entries, each
    // the size of a shared buffer, whose niche holds the tag.
    let kept = live() - small;
    assert!(kept <= 2048 + 8 * ENTRY, "{kept} bytes kept");
}

#[test]
fn a_queue_returned_after_a_spike_keeps_room_for_the_rounds_since() {
    // Returned after a spike, the queue keeps room for the most entries the
    // smaller emptyings held, settling's front piece included, so rounds like
    // them allocate nothing more.
    let payload = SharedBuffer::from(vec![2u8; 4096]);
    for how in EMPTYINGS {
        // Cleared, so that the sixteenth smaller emptying is a round's last,
        // which in a round adding after its queue emptied is its smallest.
        let mut list = BufferList::with_read_size(1024);
        batch(&mut list, &payload, 1000);
        list.clear();
        let rounds = if how == "advance most, add three, advance all" {
            8
        } else {
            16
        };
        let mut before = 0;
        for round in 0..rounds + 4 {
            if round == rounds {
                before = live();
            }
            let allocated = allocations();
            batch(&mut list, &payload, 20);
            empty(&mut list, &payload, how);
            if round >= rounds {
                assert_eq!(
                    allocations() - allocated,
                    copies(how, 20),
                    "{how}, round {round}"
                );
            }
        }
        // Returned by the last smaller emptying, and grown no more since.
        assert!(live() <= before, "{how}");
    }
}

#[test]
fn a_queue_of_a_few_more_than_kept_is_never_returned() {
    // A queue grown to room for sixteen entries keeps it through any number
    // of smaller emptyings, so a round of eight messages after them needs no
    // growth.
    let payload = SharedBuffer::from(vec![2u8; 4096]);
    let mut list = BufferList::new();
    batch(&mut list, &payload, 8);
    list.clear();
    for _ in 0..20 {
        batch(&mut list, &payload, 2);
        list.clear();
    }
    let before = allocations();
    batch(&mut list, &payload, 8);
    list.clear();
    assert_eq!(allocations() - before, 0);
}

#[test]
fn an_emptying_holding_half_the_room_does_not_need_it() {
    // Room for 32 entries, then emptyings holding 16: half is not more than
    // half, so the sixteenth returns the room to 16.
    let payload = SharedBuffer::from(vec![2u8; 4096]);
    let mut list = BufferList::new();
    batch(&mut list, &payload, 16);
    list.clear();
    let before = live();
    for _ in 0..16 {
        for _ in 0..17 {
            list.push(payload.clone());
        }
        list.clear();
    }
    assert_eq!(live() - before, -16 * ENTRY);
}

// Taking a slot, writing it, sharing it, viewing and returning it allocate
// nothing once the pool is built.
#[test]
fn steady_state_acquire_share_views_and_return_allocate_nothing() {
    let pool = SlotPool::new(2, 64).unwrap();
    let before = allocations();
    for _ in 0..128 {
        let mut buffer = pool.try_acquire().unwrap();
        buffer.as_mut().fill(42);
        buffer.truncate(32);
        let front = buffer.split_to(8);
        let shared = buffer.share();
        let first = shared.range(..16);
        let second = shared.range(16..);
        std::hint::black_box((front.as_ref(), first.as_ref(), second.as_ref()));
    }
    assert_eq!(allocations(), before);
}

#[test]
fn frames_moved_from_a_staged_list_allocate_nothing() {
    let payload = SharedBuffer::from(vec![7u8; 16_384]);
    let mut staged = BufferList::new();
    let mut list = BufferList::new();
    // A header written first, then up to a frame's payload moved after it:
    // shared payloads split, and small ones and own data copied.
    assert_eq!(
        steady(&mut list, |list| {
            staged.give(payload.clone());
            staged.extend(b"own tail");
            staged.give(SharedBuffer::from_static(b"small"));
            while !staged.is_empty() {
                list.extend(&[0; 9]);
                list.append_from(&mut staged, 5000);
            }
            assert_eq!(list.len(), 4 * 9 + 16_384 + 8 + 5);
        }),
        0
    );
}
