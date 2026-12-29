// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

//! The slot pool: the buffers it hands out, shared and in pieces, returns
//! across threads, waiting, and the options a pool is built with.

use base_buffer::{BufferPoolOptions, BufferPoolOptionsError, IoBuf, SlotPool};
use futures_lite::future::{block_on, poll_once};
use std::pin::pin;

#[test]
fn pools_validate_capacity_and_recycle_stable_initialized_storage() {
    for (count, size) in [(0, 1), (1, 0), (usize::MAX, 2)] {
        assert!(SlotPool::new(count, size).is_err());
    }
    let pool = SlotPool::new(1, 16).unwrap();
    assert_eq!(pool.buffer_count(), 1);
    assert_eq!(pool.buffer_size(), 16);
    let mut buffer = pool.try_acquire().unwrap();
    let pointer = buffer.as_ref().as_ptr();
    buffer.as_mut().fill(42);
    assert!(pool.try_acquire().is_none());
    drop(buffer);
    let buffer = pool.try_acquire().unwrap();
    assert_eq!(pointer, buffer.as_ref().as_ptr());
    assert_eq!(buffer.as_ref(), [42; 16]);
}

#[test]
fn a_slot_reads_as_zeros_when_first_handed_out_and_as_its_holder_left_it_after() {
    // Heap memory the slab may reuse, written first, so that a slot handed
    // out without zeroing would show it. Seventy slots span more than one
    // availability word.
    let (count, size) = (70, 64);
    drop(vec![0xa5u8; count * size]);
    let pool = SlotPool::new(count, size).unwrap();
    let mut slots: Vec<_> = (0..count).map(|_| pool.try_acquire().unwrap()).collect();
    for (index, slot) in slots.iter_mut().enumerate() {
        assert_eq!(slot.as_ref(), [0; 64], "slot {index} fresh");
        slot.as_mut().fill(index as u8 + 1);
    }
    let pointers: Vec<_> = slots.iter().map(|slot| slot.as_ref().as_ptr()).collect();
    // Returned and handed out again, each slot keeps the bytes it was left
    // with: it is not zeroed again.
    drop(slots);
    let again: Vec<_> = (0..count).map(|_| pool.try_acquire().unwrap()).collect();
    for (index, pointer) in pointers.iter().enumerate() {
        let slot = again
            .iter()
            .find(|slot| slot.as_ref().as_ptr() == *pointer)
            .unwrap();
        assert_eq!(slot.as_ref(), [index as u8 + 1; 64], "slot {index} reused");
    }
}

#[test]
fn shared_slots_hold_storage_until_the_final_cross_thread_return() {
    let pool = SlotPool::new(1, 16).unwrap();
    let mut buffer = pool.try_acquire().unwrap();
    buffer.as_mut()[..6].copy_from_slice(b"abcdef");
    buffer.truncate(6);
    let pointer = buffer.as_ref().as_ptr() as usize;
    let frozen = buffer.share();
    let first = frozen.range(..3);
    let last = frozen.range(3..);
    assert!(format!("{frozen:?}").contains("102"));
    drop(frozen);
    drop(first);
    assert!(pool.try_acquire().is_none());
    std::thread::spawn(move || {
        assert_eq!(last.as_ref(), b"def");
        drop(last);
    })
    .join()
    .unwrap();
    assert_eq!(
        pool.try_acquire().unwrap().as_ref().as_ptr() as usize,
        pointer
    );
}

#[test]
fn buffers_outlive_the_pool_handle_and_can_be_used_as_owned_ranges() {
    let pool = SlotPool::new(1, 16).unwrap();
    let buffer = pool.try_acquire().unwrap();
    drop(pool);
    let range = buffer.slice(4..8);
    assert_eq!(range.as_ref(), [0; 4]);
    let buffer = range.into_inner();
    assert!(format!("{buffer:?}").starts_with("OwnedBuffer"));
    assert_eq!(buffer.len(), 16);
    let frozen = buffer.share();
    assert_eq!(frozen.as_ref(), [0; 16]);
}

// Forgetting an owner leaks its slot claim and so the slab on purpose, which Miri's leak check reports.
#[test]
#[cfg_attr(miri, ignore)]
fn abandoning_waits_and_forgetting_owners_are_safe() {
    let pool = SlotPool::new(1, 16).unwrap();
    let buffer = pool.try_acquire().unwrap();
    {
        let mut wait = pin!(pool.acquire());
        assert!(block_on(poll_once(wait.as_mut())).is_none());
    }
    drop(buffer);
    let buffer = pool.try_acquire().unwrap();
    std::mem::forget(buffer);
    assert!(pool.try_acquire().is_none());
}

#[test]
fn buffers_never_expose_bytes_outside_their_slot() {
    let mut buffer = SlotPool::new(1, 16).unwrap().try_acquire().unwrap();
    buffer.truncate(17);
    assert_eq!(buffer.len(), 16);
    buffer.truncate(4);
    assert_eq!((buffer.len(), buffer.tailroom()), (4, 12));
}

#[test]
fn many_readers_return_each_slot_once() {
    let pool = SlotPool::new(4, 64).unwrap();
    for _ in 0..20 {
        let buffers: Vec<_> = (0..4)
            .map(|_| pool.try_acquire().unwrap().share())
            .collect();
        std::thread::scope(|scope| {
            for buffer in &buffers {
                for _ in 0..4 {
                    let view = buffer.clone();
                    scope.spawn(move || assert_eq!(view.as_ref(), [0; 64]));
                }
            }
        });
        assert!(pool.try_acquire().is_none());
        drop(buffers);
    }
    let held: Vec<_> = (0..4).map(|_| pool.try_acquire().unwrap()).collect();
    assert!(pool.try_acquire().is_none());
    drop(held);
}

#[test]
fn availability_words_preserve_exact_capacity_and_stable_storage() {
    for count in [usize::BITS as usize, usize::BITS as usize + 3] {
        let pool = SlotPool::new(count, 8).unwrap();
        let buffers: Vec<_> = (0..count).map(|_| pool.try_acquire().unwrap()).collect();
        let pointers: std::collections::HashSet<_> = buffers
            .iter()
            .map(|buffer| buffer.as_ref().as_ptr() as usize)
            .collect();
        assert_eq!(pointers.len(), count);
        assert!(pool.try_acquire().is_none());
        std::thread::spawn(move || drop(buffers)).join().unwrap();
        let buffers: Vec<_> = (0..count).map(|_| pool.try_acquire().unwrap()).collect();
        assert!(
            buffers
                .iter()
                .all(|buffer| pointers.contains(&(buffer.as_ref().as_ptr() as usize)))
        );
        assert!(pool.try_acquire().is_none());
    }
}

// The available count follows every holder: owned, split and shared buffers,
// a stream buffer, the piece it hands out, cleared or not, and its loan,
// across availability words and threads, and a waiter's flags on the words
// do not count as slots.
#[test]
fn the_available_count_is_the_slots_no_buffer_holds() {
    let count = usize::BITS as usize + 3;
    // Miri takes minutes over 4 KiB slots, so under it the slots are 1 KiB,
    // still long enough for the buffer to share its pieces.
    let (size, front, read, piece, loan) = if cfg!(miri) {
        (1024, 256, 1000, 750, 500)
    } else {
        (4096, 1024, 4000, 3000, 2000)
    };
    let pool = SlotPool::new(count, size).unwrap();
    assert_eq!(pool.available_count(), count);
    let mut owned = pool.try_acquire().unwrap();
    let front = owned.split_to(front);
    let shared = owned.share();
    let copy = shared.clone();
    assert_eq!(pool.available_count(), count - 1);
    let mut input = base_buffer::StreamBuffer::with_read_size(size).with_provider(pool.clone());
    input.spare_up_to(read).fill(7);
    input.filled(read);
    let piece = input.take_front(piece);
    assert_eq!(pool.available_count(), count - 2);
    // Cleared, the buffer lets its slot go, which the piece still holds.
    input.clear();
    assert_eq!(pool.available_count(), count - 2);
    drop(piece);
    assert_eq!(pool.available_count(), count - 1);
    // A loan of the buffer's room holds its slot after the buffer is gone.
    input.spare_up_to(read);
    assert_eq!(pool.available_count(), count - 2);
    let loan = input.lend(loan);
    drop(input);
    assert_eq!(pool.available_count(), count - 2);
    drop(loan);
    assert_eq!(pool.available_count(), count - 1);
    drop((front, shared));
    assert_eq!(pool.available_count(), count - 1);
    std::thread::spawn(move || drop(copy)).join().unwrap();
    assert_eq!(pool.available_count(), count);
    // Every slot held, in both words, and a waiter flagging them.
    let held: Vec<_> = (0..count).map(|_| pool.try_acquire().unwrap()).collect();
    assert_eq!(pool.available_count(), 0);
    let mut waiting = pin!(pool.acquire());
    assert!(block_on(poll_once(waiting.as_mut())).is_none());
    assert_eq!(pool.available_count(), 0);
    drop(held);
    // The waiter takes one slot as it is polled again.
    let taken = block_on(waiting);
    assert_eq!(pool.available_count(), count - 1);
    drop(taken);
    assert_eq!(pool.available_count(), count);
}

#[test]
fn concurrent_checkouts_exclusively_own_their_slots() {
    let pool = SlotPool::new(8, 64).unwrap();
    let barrier = std::sync::Barrier::new(8);
    std::thread::scope(|scope| {
        for value in 0..8 {
            let pool = &pool;
            let barrier = &barrier;
            scope.spawn(move || {
                barrier.wait();
                for _ in 0..if cfg!(miri) { 10 } else { 1000 } {
                    let mut buffer = pool.try_acquire().unwrap();
                    buffer.as_mut().fill(value);
                    std::thread::yield_now();
                    assert_eq!(buffer.as_ref(), [value; 64]);
                    let frozen = buffer.share();
                    assert_eq!(frozen.range(..8).as_ref(), [value; 8]);
                }
            });
        }
    });
    let buffers: Vec<_> = (0..8).map(|_| pool.try_acquire().unwrap()).collect();
    assert!(pool.try_acquire().is_none());
    drop(buffers);
}

#[test]
fn each_return_wakes_a_distinct_waiter_before_either_is_polled() {
    block_on(async {
        let pool = SlotPool::new(2, 16).unwrap();
        let first = pool.try_acquire().unwrap();
        let second = pool.try_acquire().unwrap();
        let mut first_waiter = pin!(pool.acquire());
        let mut second_waiter = pin!(pool.acquire());
        assert!(poll_once(first_waiter.as_mut()).await.is_none());
        assert!(poll_once(second_waiter.as_mut()).await.is_none());
        drop((first, second));
        let first = poll_once(first_waiter.as_mut()).await.unwrap();
        // Keep this buffer: a second free slot must wake the second waiter independently.
        let second = poll_once(second_waiter.as_mut()).await.unwrap();
        assert!(pool.try_acquire().is_none());
        drop((first, second));
    });
}

#[test]
fn invalid_alignment_and_unrepresentable_padded_capacity_are_rejected() {
    for (buffer_count, buffer_size, alignment) in [
        (1, 8, 0),
        (1, 8, 3),
        (0, 8, 4096),
        (1, 0, 4096),
        (1, usize::MAX, 4096),
        (usize::MAX, 1, 1),
        (2, isize::MAX as usize, 1),
        (usize::MAX, 8, 4096),
    ] {
        let options = BufferPoolOptions {
            buffer_count,
            buffer_size,
            alignment,
        };
        assert_eq!(options.validate(), Err(BufferPoolOptionsError));
        assert!(matches!(
            SlotPool::with_options(options),
            Err(BufferPoolOptionsError)
        ));
        assert!(
            BufferPoolOptionsError
                .to_string()
                .contains("power-of-two alignment")
        );
        #[cfg(feature = "std")]
        assert_eq!(
            std::io::Error::from(BufferPoolOptionsError).kind(),
            std::io::ErrorKind::InvalidInput
        );
    }
}

#[cfg(not(miri))]
#[test]
fn aligned_slots_share_one_slab_without_aliasing_other_live_slots() {
    for alignment in [1, 8, 4096] {
        let pool = SlotPool::with_options(BufferPoolOptions {
            alignment,
            ..BufferPoolOptions::new(3, 257)
        })
        .unwrap();
        assert_eq!(pool.alignment(), alignment);
        let mut first = pool.try_acquire().unwrap();
        let mut second = pool.try_acquire().unwrap();
        let mut third = pool.try_acquire().unwrap();
        let stride = (257 + alignment - 1) & !(alignment - 1);
        assert_eq!(
            second.as_ref().as_ptr() as usize - first.as_ref().as_ptr() as usize,
            stride
        );
        assert_eq!(
            third.as_ref().as_ptr() as usize - second.as_ref().as_ptr() as usize,
            stride
        );
        first.as_mut().fill(1);
        second.as_mut().fill(2);
        third.as_mut().fill(3);
        let retained = first.share();
        let borrowed = retained.as_ref();
        let writable = second.as_mut();
        writable.fill(4);
        assert_eq!(borrowed, [1; 257]);
        assert_eq!(third.as_ref(), [3; 257]);
        drop(pool);
        assert_eq!(writable, [4; 257]);
        assert_eq!(retained.range(0..1).as_ref(), [1]);
    }
}

#[test]
fn pools_and_their_buffers_are_send_and_sync() {
    fn send_and_sync<T: Send + Sync>() {}
    fn send<T: Send>(_: T) {}
    send_and_sync::<SlotPool>();
    send_and_sync::<base_buffer::OwnedBuffer>();
    send_and_sync::<base_buffer::SharedBuffer>();
    let pool = SlotPool::new(1, 8).unwrap();
    send(pool.acquire());
}

// Forgetting an owner leaks its slot claim and so the slab on purpose, which Miri's leak check reports.
#[test]
#[cfg_attr(miri, ignore)]
fn forgetting_a_shared_slot_never_recycles_its_slot() {
    let pool = SlotPool::new(2, 8).unwrap();
    let mut buffer = pool.try_acquire().unwrap();
    buffer.as_mut().fill(42);
    let frozen = buffer.share();
    std::mem::forget(frozen.range(..4));
    let borrowed = frozen.as_ref();
    for value in 0..8 {
        let mut other = pool.try_acquire().unwrap();
        assert!(pool.try_acquire().is_none());
        other.as_mut().fill(value);
        assert_eq!(borrowed, [42; 8]);
    }
    drop(pool);
    assert_eq!(borrowed, [42; 8]);
}

struct Random(u64);

impl Random {
    fn below(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % bound.max(1) as u64) as usize
    }
}

// Random splits, writes, trims, clones and drops of a slot's buffer and the
// pieces shared from it, against a model of the slot, checking every piece's
// bytes, that a piece is unique only once nothing else holds the slot, and
// that the slot returns at the end. Miri runs one seed, chosen with
// MIRI_SEED, which reaches the program only with
// `MIRIFLAGS=-Zmiri-env-forward=MIRI_SEED`.
#[test]
fn random_splits_keep_every_piece_intact() {
    let (steps, seeds) = if cfg!(miri) {
        let seed = std::env::var("MIRI_SEED").map_or(1, |seed| seed.parse().unwrap());
        (60, seed..=seed)
    } else {
        (400, 1..=64)
    };
    const SIZE: usize = 64;
    for seed in seeds {
        let mut random = Random(0x9e37_79b9_7f4a_7c15 ^ seed);
        let pool = SlotPool::new(1, SIZE).unwrap();
        let mut buffer = pool.try_acquire().unwrap();
        // The slot's bytes, and where the buffer's window is in it.
        let mut slot = [0u8; SIZE];
        let (mut start, mut end) = (0, SIZE);
        let mut pieces: Vec<(base_buffer::SharedBuffer, Vec<u8>)> = Vec::new();
        let mut counter = 0u8;
        for _ in 0..steps {
            match random.below(7) {
                0 => {
                    let n = random.below(buffer.len() + 1);
                    let piece = buffer.split_to(n).share();
                    pieces.push((piece, slot[start..start + n].to_vec()));
                    start += n;
                }
                1 => {
                    for (offset, byte) in buffer.as_mut().iter_mut().enumerate() {
                        counter = counter.wrapping_add(1);
                        *byte = counter;
                        slot[start + offset] = counter;
                    }
                }
                2 if !pieces.is_empty() => {
                    let index = random.below(pieces.len());
                    pieces.swap_remove(index);
                }
                3 if !pieces.is_empty() => {
                    let (piece, expected) = &pieces[random.below(pieces.len())];
                    pieces.push((piece.clone(), expected.clone()));
                }
                4 => {
                    let n = random.below(buffer.len() + 1);
                    buffer.advance(n);
                    start += n;
                }
                5 => {
                    let length = random.below(buffer.len() + 2);
                    buffer.truncate(length);
                    end = end.min(start + length);
                }
                _ if !pieces.is_empty() => {
                    // The buffer holds the slot too, so no piece is unique.
                    let index = random.below(pieces.len());
                    let (piece, expected) = pieces.swap_remove(index);
                    let piece = piece.try_unique().unwrap_err();
                    pieces.push((piece, expected));
                }
                _ => {}
            }
            assert_eq!(buffer.as_ref(), &slot[start..end]);
            for (piece, expected) in &pieces {
                assert_eq!(piece.as_ref(), &expected[..]);
            }
        }
        drop(buffer);
        // Alone, the last piece is unique, its own bytes and room intact.
        if pieces.len() == 1 {
            let (piece, expected) = pieces.pop().unwrap();
            let copy = piece.clone();
            let piece = piece.try_unique().unwrap_err();
            drop(copy);
            let mut unique = piece.try_unique().unwrap();
            assert_eq!(unique.data(), &expected[..]);
            assert!(unique.headroom() + unique.len() + unique.tailroom() == SIZE);
            unique.data_mut().fill(1);
        }
        drop(pieces);
        assert!(pool.try_acquire().is_some());
    }
}

#[test]
fn a_small_piece_of_a_slot_is_judged_by_the_slab_it_keeps_alive() {
    // Slots of 4 KiB, under the 64 KiB that any piece of at least 512 bytes
    // may keep, but twenty of them, a slab over it: a piece kept holds the
    // slab once the pool is gone, so a 1 KiB piece of a slot is copied,
    // kept from a shared slot or taken from a stream buffer's. In a slab of
    // at most 64 KiB, it is shared, as any piece of storage that small is.
    for (count, shared) in [(20, false), (8, true)] {
        let pool = SlotPool::new(count, 4096).unwrap();
        let slot = pool.try_acquire().unwrap().share();
        let piece = slot.range(0..1024).keep();
        assert_eq!(
            piece.as_ptr() == slot.as_ptr(),
            shared,
            "{count} slots, kept"
        );
        let mut input = base_buffer::StreamBuffer::with_read_size(4096).with_provider(pool.clone());
        input.spare_up_to(4096).fill(7);
        input.filled(4096);
        let data = input.data().as_ptr();
        let piece = input.take_front(1024);
        assert_eq!(piece.as_ptr() == data, shared, "{count} slots, taken");
        assert_eq!(&piece[..], &[7; 1024][..]);
        drop((piece, input));
        // Fenced to keep, at least half the read size, so that only the slab
        // decides; half of the slot is fenced whatever the slab's size, as
        // 0.5.2 shared it.
        let mut input = base_buffer::StreamBuffer::with_read_size(1024).with_provider(pool.clone());
        input.reserve(4096);
        input.spare_up_to(4096).fill(8);
        input.filled(4096);
        assert_eq!(input.capacity(), 4096);
        assert_eq!(input.fence(0..1024), shared, "{count} slots, fenced");
        assert!(input.fence(0..2048));
    }
    // The limit a stream buffer judges a slab by is four times its read size
    // when that is more than 64 KiB: a slab of 80 KiB is within it for a
    // read size of 32 KiB, so a 1 KiB piece is taken shared, but a piece kept
    // again, with no read size to count, is copied.
    let pool = SlotPool::new(20, 4096).unwrap();
    let mut input = base_buffer::StreamBuffer::with_read_size(32 << 10).with_provider(pool.clone());
    input.spare_up_to(4096).fill(9);
    input.filled(4096);
    assert_eq!(input.capacity(), 4096);
    let data = input.data().as_ptr();
    let piece = input.take_front(1024);
    assert_eq!(piece.as_ptr(), data);
    assert_eq!(&piece[..], &[9; 1024][..]);
    assert_ne!(piece.keep().as_ptr(), data);
}
