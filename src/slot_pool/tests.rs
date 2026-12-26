// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

use super::*;
use crate::block::COUNT_LIMIT;
use futures_lite::future::{block_on, poll_once};
use std::{
    boxed::Box,
    panic::{AssertUnwindSafe, catch_unwind},
    pin::pin,
    sync::{Barrier, Mutex},
    thread,
    vec::Vec,
};

fn flags(pool: &SlotPool) -> Vec<bool> {
    pool.0
        .slab
        .free
        .iter()
        .map(|word| word.load(Ordering::Relaxed) & WAITING != 0)
        .collect()
}

// The last of several holders, which another's drop left alone after it saw
// them, restores the free slot's count; any other only decrements it.
#[test]
fn the_last_of_several_holders_restores_the_free_count() {
    let readers = AtomicU32::new(2);
    assert!(!last_of_several(&readers));
    assert_eq!(readers.load(Ordering::Relaxed), 1);
    assert!(last_of_several(&readers));
    assert_eq!(readers.load(Ordering::Relaxed), 1);
}

#[test]
fn sharing_past_the_reader_limit_panics_and_undoes_its_count() {
    let pool = SlotPool::new(1, 8).unwrap();
    let shared = pool.try_acquire().unwrap().share();
    let readers: Vec<_> = (1..COUNT_LIMIT).map(|_| shared.clone()).collect();
    assert!(catch_unwind(AssertUnwindSafe(|| shared.clone())).is_err());
    assert_eq!(
        pool.0.slab.slots[0].readers.load(Ordering::Relaxed),
        COUNT_LIMIT
    );
    // Every holder counted returns the slot once, the refused one included.
    drop(readers);
    assert!(pool.try_acquire().is_none());
    drop(shared);
    assert!(pool.try_acquire().is_some());
}

#[test]
fn closing_retires_idle_tokens_across_availability_words() {
    for capacity in [1, WIDTH, WIDTH + 1, WIDTH * 2 + 3] {
        let pool = SlotPool::new(capacity, 8).unwrap();
        let slab = Arc::downgrade(&pool.0.slab);
        assert_eq!(slab.strong_count(), capacity + 1);
        drop(pool);
        assert!(slab.upgrade().is_none());
    }
}

#[test]
fn slot_tokens_survive_pool_close_and_all_shared_buffers() {
    let pool = SlotPool::new(3, 8).unwrap();
    let slab = Arc::downgrade(&pool.0.slab);
    let first = pool.try_acquire().unwrap();
    let shared = pool.try_acquire().unwrap().share();
    let view = shared.range(2..6);
    assert_eq!(slab.strong_count(), 4);
    drop(pool);
    assert_eq!(slab.strong_count(), 2);
    assert_eq!(first.as_ref(), [0; 8]);
    assert_eq!(view.as_ref(), [0; 4]);
    drop(first);
    drop(shared);
    assert_eq!(slab.strong_count(), 1);
    thread::spawn(move || drop(view)).join().unwrap();
    assert!(slab.upgrade().is_none());
}

// A split buffer and its pieces hold one slot claim together, through pool
// closure, and the last of them retires it, whichever it is.
#[test]
fn split_buffers_retire_one_claim_after_pool_close() {
    for buffer_last in [false, true] {
        let pool = SlotPool::new(2, 8).unwrap();
        let slab = Arc::downgrade(&pool.0.slab);
        let mut buffer = pool.try_acquire().unwrap();
        let view = buffer.split_to(3);
        assert_eq!(pool.0.slab.slots[0].readers.load(Ordering::Relaxed), 2);
        drop(pool);
        assert_eq!(slab.strong_count(), 1);
        if buffer_last {
            drop(view);
            assert_eq!(slab.strong_count(), 1);
            drop(buffer);
        } else {
            drop(buffer);
            assert_eq!(slab.strong_count(), 1);
            thread::spawn(move || drop(view)).join().unwrap();
        }
        assert!(slab.upgrade().is_none());
    }
}

#[test]
fn concurrent_returns_and_pool_close_reclaim_every_token() {
    for _ in 0..if cfg!(miri) { 4 } else { 300 } {
        let pool = SlotPool::new(8, 8).unwrap();
        let slab = Arc::downgrade(&pool.0.slab);
        let mutable = pool.try_acquire().unwrap();
        let shared = pool.try_acquire().unwrap().share();
        let view = shared.range(..4);
        let barrier = Arc::new(Barrier::new(4));
        thread::scope(|scope| {
            for owner in [
                Box::new(move || drop(mutable)) as Box<dyn FnOnce() + Send>,
                Box::new(move || drop(shared)),
                Box::new(move || drop(view)),
            ] {
                let barrier = &barrier;
                scope.spawn(move || {
                    barrier.wait();
                    owner();
                });
            }
            barrier.wait();
            drop(pool);
        });
        assert!(slab.upgrade().is_none());
    }
}

#[test]
fn abandoned_exhaustion_restores_the_fast_return_path() {
    let pool = SlotPool::new(WIDTH + 1, 8).unwrap();
    let buffers: Vec<_> = (0..pool.buffer_count())
        .map(|_| pool.try_acquire().unwrap())
        .collect();
    {
        let mut first = pin!(pool.acquire());
        assert!(block_on(poll_once(first.as_mut())).is_none());
        let mut second = pin!(pool.acquire());
        assert!(block_on(poll_once(second.as_mut())).is_none());
        assert_eq!(pool.0.waiters.load(Ordering::Relaxed), 2);
        assert_eq!(flags(&pool), [true, true]);
    }
    assert_eq!(pool.0.waiters.load(Ordering::Relaxed), 0);
    assert_eq!(flags(&pool), [false, false]);
    let slab = Arc::downgrade(&pool.0.slab);
    drop(buffers);
    assert_eq!(slab.strong_count(), pool.buffer_count() + 1);
    drop(pool);
    assert!(slab.upgrade().is_none());
}

#[test]
fn a_free_slot_is_acquired_without_waiting() {
    let pool = SlotPool::new(1, 8).unwrap();
    let buffer = block_on(pool.acquire());
    assert_eq!(buffer.as_ref(), [0; 8]);
    assert_eq!(pool.0.waiters.load(Ordering::Relaxed), 0);
    assert_eq!(flags(&pool), [false]);
}

#[test]
fn a_return_wakes_a_waiter_with_its_slot() {
    let pool = SlotPool::new(1, 8).unwrap();
    let buffer = pool.try_acquire().unwrap();
    let mut waiting = pin!(pool.acquire());
    assert!(block_on(poll_once(waiting.as_mut())).is_none());
    drop(buffer);
    let buffer = block_on(waiting);
    assert_eq!(buffer.as_ref(), [0; 8]);
    assert_eq!(flags(&pool), [false]);
}

#[test]
fn notification_can_synchronously_acquire_and_retain_a_returned_slot() {
    use std::task::{Context, Wake, Waker};

    struct AcquiringWaiter {
        pool: SlotPool,
        acquired: Mutex<Option<OwnedBuffer>>,
    }
    impl Wake for AcquiringWaiter {
        fn wake(self: Arc<Self>) {
            self.wake_by_ref();
        }
        fn wake_by_ref(self: &Arc<Self>) {
            *self.acquired.lock().unwrap() = self.pool.try_acquire();
        }
    }

    let pool = SlotPool::new(1, 8).unwrap();
    let buffer = pool.try_acquire().unwrap();
    let callback = Arc::new(AcquiringWaiter {
        pool: pool.clone(),
        acquired: Mutex::new(None),
    });
    let waker = Waker::from(callback.clone());
    let mut waiting = Box::pin(pool.acquire());
    assert!(
        waiting
            .as_mut()
            .poll(&mut Context::from_waker(&waker))
            .is_pending()
    );
    drop(buffer);
    assert!(pool.try_acquire().is_none());
    let returned = callback.acquired.lock().unwrap().take().unwrap();
    assert_eq!(returned.as_ref(), [0; 8]);
    drop(waiting);
    drop(returned);
    assert!(pool.try_acquire().is_some());
}

// Waiters arriving and leaving at once, while slots are returned: the first
// to arrive and the last to leave flag and unflag the words one at a time,
// so no waiter is counted while the words are unflagged, and every waiter
// is woken by a return it did not see. Returns match acquisitions, so a
// lost wakeup would hang the test.
#[test]
fn waiters_arriving_and_leaving_together_keep_the_words_flagged() {
    let (waiters, rounds) = if cfg!(miri) { (2, 3) } else { (3, 300) };
    let pool = SlotPool::new(WIDTH + 1, 8).unwrap();
    let held: Vec<_> = (0..pool.buffer_count())
        .map(|_| pool.try_acquire().unwrap())
        .collect();
    let held = Mutex::new(held);
    thread::scope(|scope| {
        for _ in 0..waiters {
            scope.spawn(|| {
                for _ in 0..rounds {
                    // Arrive and leave without a slot, then wait for one.
                    let mut waiting = pin!(pool.acquire());
                    let _ = block_on(poll_once(waiting.as_mut()));
                    let buffer = block_on(pool.acquire());
                    held.lock().unwrap().push(buffer);
                }
            });
        }
        let mut returned = 0;
        while returned < waiters * rounds {
            let buffer = held.lock().unwrap().pop();
            match buffer {
                Some(buffer) => {
                    drop(buffer);
                    returned += 1;
                }
                None => thread::yield_now(),
            }
        }
    });
    assert_eq!(pool.0.waiters.load(Ordering::Relaxed), 0);
    assert_eq!(flags(&pool), [false, false]);
}

// A waiter arriving while another flags the words waits for it to finish,
// then is counted with the words still flagged.
#[test]
fn a_waiter_arriving_during_a_transition_waits_for_it() {
    let pool = SlotPool::new(1, 8).unwrap();
    pool.0.change_waiters(true);
    pool.0.waiters.store(CHANGING, Ordering::Release);
    thread::scope(|scope| {
        let arriving = scope.spawn(|| pool.0.change_waiters(true));
        // This pool's own count, so no other test's waiters can end the wait.
        while pool.0.spins.load(Ordering::Relaxed) == 0 {
            thread::yield_now();
        }
        pool.0.waiters.store(1, Ordering::Release);
        arriving.join().unwrap();
    });
    assert_eq!(pool.0.waiters.load(Ordering::Relaxed), 2);
    assert_eq!(flags(&pool), [true]);
    pool.0.change_waiters(false);
    pool.0.change_waiters(false);
    assert_eq!(pool.0.waiters.load(Ordering::Relaxed), 0);
    assert_eq!(flags(&pool), [false]);
}

// The count of waiters stays below `CHANGING`; a debug build checks it.
#[test]
#[cfg(debug_assertions)]
fn counting_a_waiter_past_the_count_s_bits_fails_a_debug_assertion() {
    let pool = SlotPool::new(1, 8).unwrap();
    pool.0.waiters.store(CHANGING - 1, Ordering::Relaxed);
    let result = catch_unwind(AssertUnwindSafe(|| pool.0.change_waiters(true)));
    assert!(result.is_err());
    assert_eq!(pool.0.waiters.load(Ordering::Relaxed), CHANGING - 1);
    pool.0.waiters.store(0, Ordering::Relaxed);
}

// A waiter notified of a returned slot and then dropped, as a cancelled
// acquisition is, passes the notification on: the next waiter takes the slot,
// and once both are gone no word is flagged.
#[test]
fn a_notified_waiter_dropped_passes_the_slot_on() {
    let pool = SlotPool::new(1, 8).unwrap();
    let buffer = pool.try_acquire().unwrap();
    let mut first = Box::pin(pool.acquire());
    let mut second = pin!(pool.acquire());
    assert!(block_on(poll_once(first.as_mut())).is_none());
    assert!(block_on(poll_once(second.as_mut())).is_none());
    assert_eq!(flags(&pool), [true]);
    drop(buffer);
    drop(first);
    let buffer = block_on(second);
    assert_eq!(buffer.as_ref(), [0; 8]);
    assert_eq!(pool.0.waiters.load(Ordering::Relaxed), 0);
    assert_eq!(flags(&pool), [false]);
}

// Run `scenario` on its own thread and fail if it has not finished within a
// minute, so that a pool that hangs fails the test rather than the run.
fn finishes<T: Send + 'static>(scenario: impl FnOnce() -> T + Send + 'static) -> T {
    let (sender, receiver) = std::sync::mpsc::channel();
    thread::spawn(move || sender.send(scenario()).unwrap());
    receiver
        .recv_timeout(std::time::Duration::from_secs(60))
        .expect("the scenario hung")
}

// A waker that runs executor code within `wake`, as an executor polling
// inline or dropping a cancelled task does.
struct Runs(Mutex<Option<Box<dyn FnOnce() + Send>>>);

impl std::task::Wake for Runs {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }
    fn wake_by_ref(self: &Arc<Self>) {
        if let Some(code) = self.0.lock().unwrap().take() {
            code();
        }
    }
}

fn running(code: impl FnOnce() + Send + 'static) -> (Arc<Runs>, std::task::Waker) {
    let runs = Arc::new(Runs(Mutex::new(Some(Box::new(code)))));
    (runs.clone(), std::task::Waker::from(runs))
}

type Pending = core::pin::Pin<Box<dyn Future<Output = OwnedBuffer> + Send>>;

// An acquisition of `pool`, owning a handle to it, polled once through
// `waker`.
fn pending(pool: &SlotPool, waker: &std::task::Waker) -> Pending {
    let pool = pool.clone();
    let mut waiting: Pending = Box::pin(async move { pool.acquire().await });
    let mut context = core::task::Context::from_waker(waker);
    assert!(waiting.as_mut().poll(&mut context).is_pending());
    waiting
}

// The pool wakes a waiter after leaving the list of waiters, so the waker
// can return a slot of the same pool within `wake`, which notifies again.
#[test]
fn a_waker_can_return_a_slot_of_the_same_pool() {
    let returned = finishes(|| {
        let pool = &SlotPool::new(2, 8).unwrap();
        let first = pool.try_acquire().unwrap();
        let second = pool.try_acquire().unwrap();
        let (_, waker) = running(move || drop(second));
        let woken = pending(pool, &waker);
        let other = pending(pool, std::task::Waker::noop());
        drop(first);
        // Both slots are free again, and each waiter takes one.
        let buffers = (block_on(woken), block_on(other));
        drop(buffers);
        pool.try_acquire().is_some()
    });
    assert!(returned);
}

// A slot returned by the last holder of views of it or of an owned buffer
// over it wakes a waiter the same way, and the waker can return another slot
// within `wake`.
#[test]
fn a_waker_can_return_a_slot_held_as_shared_or_owned_storage() {
    let returned = finishes(|| {
        let pool = &SlotPool::new(2, 8).unwrap();
        let mut first = pool.try_acquire().unwrap();
        first.as_mut().fill(1);
        let first = first.share();
        let view = first.range(2..4);
        drop(first);
        let second = pool.try_acquire().unwrap();
        let (_, waker) = running(move || drop(second));
        let woken = pending(pool, &waker);
        let other = pending(pool, std::task::Waker::noop());
        // The view is the slot's last holder.
        drop(view);
        let buffers = (block_on(woken), block_on(other));
        drop(buffers);
        pool.try_acquire().is_some()
    });
    assert!(returned);
}

// The waker can poll its own pending acquisition to completion within
// `wake`, as an executor running the task inline does.
#[test]
fn a_waker_can_complete_a_pending_acquire_of_the_same_pool() {
    let acquired = finishes(|| {
        let pool = &SlotPool::new(1, 8).unwrap();
        let held = pool.try_acquire().unwrap();
        let slot: Arc<Mutex<Option<Pending>>> = Arc::default();
        let buffer: Arc<Mutex<Option<OwnedBuffer>>> = Arc::default();
        let (_, waker) = running({
            let (slot, buffer) = (slot.clone(), buffer.clone());
            move || {
                let mut waiting = slot.lock().unwrap().take().unwrap();
                let mut context = core::task::Context::from_waker(std::task::Waker::noop());
                let core::task::Poll::Ready(acquired) = waiting.as_mut().poll(&mut context) else {
                    panic!("the woken acquisition is still pending");
                };
                *buffer.lock().unwrap() = Some(acquired);
            }
        });
        *slot.lock().unwrap() = Some(pending(pool, &waker));
        drop(held);
        let acquired = buffer.lock().unwrap().take();
        acquired.is_some()
    });
    assert!(acquired);
}

// The waker can drop another task's pending acquisition within `wake`, as
// an executor does when the wake releases the last reference to a cancelled
// task.
#[test]
fn a_waker_can_drop_a_pending_acquire_of_the_same_pool() {
    let returned = finishes(|| {
        let pool = &SlotPool::new(1, 8).unwrap();
        let held = pool.try_acquire().unwrap();
        let slot: Arc<Mutex<Option<Pending>>> = Arc::default();
        let (_, waker) = running({
            let slot = slot.clone();
            move || drop(slot.lock().unwrap().take())
        });
        let woken = pending(pool, &waker);
        *slot.lock().unwrap() = Some(pending(pool, std::task::Waker::noop()));
        drop(held);
        let buffer = block_on(woken);
        drop(buffer);
        pool.try_acquire().is_some()
    });
    assert!(returned);
}

// A notified waiter that finds its slot taken by another, which acquired
// without waiting, joins the list again, and the next return wakes it.
#[test]
fn a_notified_waiter_finding_its_slot_taken_waits_again() {
    let pool = SlotPool::new(1, 8).unwrap();
    let buffer = pool.try_acquire().unwrap();
    let woken = Arc::new(AtomicUsize::new(0));
    let (_, waker) = running({
        let woken = woken.clone();
        move || {
            woken.fetch_add(1, Ordering::Relaxed);
        }
    });
    let mut waiting = pending(&pool, &waker);
    drop(buffer);
    let taken = pool.try_acquire().unwrap();
    let (_, again) = running({
        let woken = woken.clone();
        move || {
            woken.fetch_add(1, Ordering::Relaxed);
        }
    });
    let mut context = core::task::Context::from_waker(&again);
    assert!(waiting.as_mut().poll(&mut context).is_pending());
    assert_eq!(flags(&pool), [true]);
    drop(taken);
    assert_eq!(woken.load(Ordering::Relaxed), 2);
    let core::task::Poll::Ready(buffer) = waiting.as_mut().poll(&mut context) else {
        panic!("the woken waiter found no slot");
    };
    assert_eq!(buffer.as_ref(), [0; 8]);
    drop(waiting);
    assert_eq!(flags(&pool), [false]);
}

// The futures `acquire` returns are `Send` and `Sync`, as they were with
// `event-listener`.
#[test]
fn acquiring_is_send_and_sync() {
    fn send_and_sync<T: Send + Sync>(_: &T) {}
    let pool = SlotPool::new(1, 8).unwrap();
    send_and_sync(&pool.acquire());
}

// A waker panicking in its drop, when a waiter re-polled through another
// waker replaces it, leaves the list intact: the unwind drops the waiter,
// which leaves the list once, and the waiter behind it still gets the slot.
// The waker's drop first drops a third waiter, so stale neighbours would
// dangle.
#[test]
fn a_waker_panicking_in_its_drop_leaves_the_list_intact() {
    struct PanicsOnDrop(Mutex<Option<Pending>>);
    // Never woken: what it tests is its drop.
    #[allow(clippy::manual_noop_waker)]
    impl std::task::Wake for PanicsOnDrop {
        fn wake(self: Arc<Self>) {}
    }
    impl Drop for PanicsOnDrop {
        fn drop(&mut self) {
            drop(self.0.lock().unwrap().take());
            panic!("waker dropped");
        }
    }

    let pool = SlotPool::new(1, 8).unwrap();
    let held = pool.try_acquire().unwrap();
    let behind = pending(&pool, std::task::Waker::noop());
    let panicking = Arc::new(PanicsOnDrop(Mutex::new(None)));
    let mut replaced = pending(&pool, &std::task::Waker::from(panicking.clone()));
    *panicking.0.lock().unwrap() = Some(pending(&pool, std::task::Waker::noop()));
    drop(panicking);
    let mut context = core::task::Context::from_waker(std::task::Waker::noop());
    let polled = catch_unwind(AssertUnwindSafe(|| replaced.as_mut().poll(&mut context)));
    assert!(polled.is_err());
    drop(replaced);
    drop(held);
    let buffer = block_on(behind);
    assert_eq!(buffer.as_ref(), [0; 8]);
    assert!(pool.0.slab.waiters.is_empty(), "the list kept a stale node");
}
