// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

//! The slot pool: leases, shared leases and their views, returns across
//! threads, waiting, and the options a pool is built with.

use base_buffer::{BufferPoolOptions, BufferPoolOptionsError, IoBuf, SlotPool};
use futures_lite::future::{block_on, poll_once};
use std::pin::pin;

#[test]
fn pools_validate_capacity_and_recycle_stable_initialized_storage() {
    for (count, size) in [(0, 1), (1, 0), (usize::MAX, 2)] {
        assert!(SlotPool::new(count, size).is_err());
    }
    let pool = SlotPool::new(1, 16).unwrap();
    assert_eq!(pool.capacity(), 1);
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
fn shared_leases_hold_storage_until_the_final_cross_thread_return() {
    let pool = SlotPool::new(1, 16).unwrap();
    let mut buffer = pool.try_acquire().unwrap();
    buffer.as_mut()[..6].copy_from_slice(b"abcdef");
    buffer.truncate(6);
    let pointer = buffer.as_ref().as_ptr() as usize;
    let frozen = buffer.freeze();
    let first = frozen.view(..3);
    let last = frozen.view(3..);
    assert!(format!("{frozen:?}").contains('6'));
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
fn leases_outlive_the_pool_handle_and_can_be_used_as_owned_ranges() {
    let pool = SlotPool::new(1, 16).unwrap();
    let buffer = pool.try_acquire().unwrap();
    drop(pool);
    let range = buffer.slice(4..8);
    assert_eq!(range.as_ref(), [0; 4]);
    let buffer = range.into_inner();
    assert!(format!("{buffer:?}").contains("16"));
    let frozen = buffer.freeze();
    assert_eq!(frozen.as_ref(), [0; 16]);
}

// Forgetting an owner leaks its slot claim and so the slab on purpose, which Miri's leak check reports.
#[test]
#[cfg_attr(miri, ignore)]
fn abandoning_waits_and_forgetting_owners_are_safe() {
    let pool = SlotPool::new(1, 16).unwrap();
    let lease = pool.try_acquire().unwrap();
    {
        let mut wait = pin!(pool.acquire());
        assert!(block_on(poll_once(wait.as_mut())).is_none());
    }
    drop(lease);
    let lease = pool.try_acquire().unwrap();
    std::mem::forget(lease);
    assert!(pool.try_acquire().is_none());
}

#[cfg(not(miri))]
#[test]
#[should_panic(expected = "buffer length out of bounds")]
fn leases_cannot_expose_bytes_outside_the_initialized_prefix() {
    let mut lease = SlotPool::new(1, 16).unwrap().try_acquire().unwrap();
    lease.truncate(17);
}

#[test]
fn many_readers_return_each_slot_once() {
    let pool = SlotPool::new(4, 64).unwrap();
    for _ in 0..20 {
        let buffers: Vec<_> = (0..4)
            .map(|_| pool.try_acquire().unwrap().freeze())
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
    let leases: Vec<_> = (0..4).map(|_| pool.try_acquire().unwrap()).collect();
    assert!(pool.try_acquire().is_none());
    drop(leases);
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
                    let frozen = buffer.freeze();
                    assert_eq!(frozen.view(..8).as_ref(), [value; 8]);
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
        // Keep this lease: a second free slot must wake the second waiter independently.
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
        let retained = first.freeze();
        let borrowed = retained.as_ref();
        let writable = second.as_mut();
        writable.fill(4);
        assert_eq!(borrowed, [1; 257]);
        assert_eq!(third.as_ref(), [3; 257]);
        drop(pool);
        assert_eq!(writable, [4; 257]);
        assert_eq!(retained.view(0..1).as_ref(), [1]);
    }
}

#[test]
fn leases_and_views_keep_their_send_and_sync_contracts() {
    fn send_and_sync<T: Send + Sync>() {}
    fn send<T: Send>(_: T) {}
    send_and_sync::<SlotPool>();
    send_and_sync::<base_buffer::BufferLease>();
    send_and_sync::<base_buffer::SharedLease>();
    let pool = SlotPool::new(1, 8).unwrap();
    send(pool.acquire());
}

// Forgetting an owner leaks its slot claim and so the slab on purpose, which Miri's leak check reports.
#[test]
#[cfg_attr(miri, ignore)]
fn forgetting_a_shared_lease_never_recycles_its_slot() {
    let pool = SlotPool::new(2, 8).unwrap();
    let mut lease = pool.try_acquire().unwrap();
    lease.as_mut().fill(42);
    let frozen = lease.freeze();
    std::mem::forget(frozen.view(..4));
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
