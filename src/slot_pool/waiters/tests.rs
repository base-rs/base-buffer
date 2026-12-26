// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

use super::*;
use std::{
    boxed::Box,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    task::Wake,
    vec::Vec,
};

// Counts its wakes.
#[derive(Default)]
struct Counting(AtomicUsize);

impl Wake for Counting {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }
}

fn counting() -> (Arc<Counting>, Waker) {
    let counting = Arc::new(Counting::default());
    (counting.clone(), Waker::from(counting))
}

fn wait(waiter: Pin<&mut Waiter<'_>>, waker: &Waker) -> bool {
    waiter.wait(&mut Context::from_waker(waker))
}

// The listed nodes, front to back, by the order their waiters were made.
fn order(waiters: &Waiters, nodes: &[*mut Node]) -> Vec<usize> {
    let list = waiters.list.lock();
    let mut order = Vec::new();
    let mut previous = None;
    let mut next = list.head;
    while let Some(node) = next {
        // SAFETY: The lock is held and listed nodes are alive.
        unsafe {
            assert_eq!((*node.as_ptr()).previous, previous);
            order.push(nodes.iter().position(|&n| n == node.as_ptr()).unwrap());
            previous = Some(node);
            next = (*node.as_ptr()).next;
        }
    }
    assert_eq!(list.tail, previous);
    order
}

#[test]
fn waiters_are_notified_in_the_order_they_joined() {
    let waiters = Waiters::new();
    let wakes: Vec<_> = (0..3).map(|_| counting()).collect();
    let mut joined: Vec<_> = (0..3).map(|_| Box::pin(Waiter::new(&waiters))).collect();
    let nodes: Vec<_> = joined.iter().map(|waiter| waiter.node.get()).collect();
    for (waiter, (_, waker)) in joined.iter_mut().zip(&wakes) {
        assert!(!wait(waiter.as_mut(), waker));
    }
    assert_eq!(order(&waiters, &nodes), [0, 1, 2]);
    waiters.notify_one();
    assert_eq!(order(&waiters, &nodes), [1, 2]);
    let counts = || {
        wakes
            .iter()
            .map(|(count, _)| count.0.load(Ordering::Relaxed))
    };
    assert!(counts().eq([1, 0, 0]));
    // The notified waiter learns of it once, and is then off the list.
    assert!(wait(joined[0].as_mut(), &wakes[0].1));
    // SAFETY: Nothing else reaches the node's `linked`.
    assert!(unsafe { !(*nodes[0]).linked });
    waiters.notify_one();
    waiters.notify_one();
    assert!(counts().eq([1, 1, 1]));
    assert_eq!(order(&waiters, &nodes), []);
}

#[test]
fn a_waiter_leaves_the_list_from_any_place() {
    let waiters = Waiters::new();
    let mut joined: Vec<_> = (0..4).map(|_| Box::pin(Waiter::new(&waiters))).collect();
    let nodes: Vec<_> = joined.iter().map(|waiter| waiter.node.get()).collect();
    for waiter in &mut joined {
        assert!(!wait(waiter.as_mut(), Waker::noop()));
    }
    let mut joined: Vec<_> = joined.into_iter().map(Some).collect();
    // The middle, the back, the front, then the only one.
    for (leaving, left) in [(1, [0, 2, 3].as_slice()), (3, &[0, 2]), (0, &[2]), (2, &[])] {
        drop(joined[leaving].take());
        assert_eq!(order(&waiters, &nodes), left);
    }
}

#[test]
fn a_notification_with_no_waiter_listed_is_dropped() {
    let waiters = Waiters::new();
    waiters.notify_one();
    let (count, waker) = counting();
    let mut waiter = core::pin::pin!(Waiter::new(&waiters));
    assert!(!wait(waiter.as_mut(), &waker));
    assert_eq!(count.0.load(Ordering::Relaxed), 0);
}

// Polled again, through the same waker or another, a waiter keeps its
// place, and the next notification wakes the waker it was last polled with.
#[test]
fn a_waiter_polled_through_another_waker_keeps_its_place() {
    let waiters = Waiters::new();
    let (first, first_waker) = counting();
    let (second, second_waker) = counting();
    let mut waiter = core::pin::pin!(Waiter::new(&waiters));
    let mut behind = Box::pin(Waiter::new(&waiters));
    let nodes = [waiter.node.get(), behind.node.get()];
    assert!(!wait(waiter.as_mut(), &first_waker));
    assert!(!wait(behind.as_mut(), Waker::noop()));
    assert!(!wait(waiter.as_mut(), &first_waker.clone()));
    assert!(!wait(waiter.as_mut(), &second_waker));
    assert_eq!(order(&waiters, &nodes), [0, 1]);
    waiters.notify_one();
    assert_eq!(first.0.load(Ordering::Relaxed), 0);
    assert_eq!(second.0.load(Ordering::Relaxed), 1);
    assert!(wait(waiter.as_mut(), &second_waker));
}

// A waker whose clone notifies `waiters`, as a return on another thread
// might while the waiter clones it outside the lock.
fn notifying(waiters: &Waiters) -> Waker {
    use core::task::{RawWaker, RawWakerVTable};
    // The clone is a waker with no list, which notifies nothing.
    unsafe fn clone(data: *const ()) -> RawWaker {
        // SAFETY: The data is null or the waiters, which outlive the waker.
        if let Some(waiters) = unsafe { data.cast::<Waiters>().as_ref() } {
            waiters.notify_one();
        }
        RawWaker::new(core::ptr::null(), &VTABLE)
    }
    unsafe fn ignore(_: *const ()) {}
    static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, ignore, ignore, ignore);
    let data = (waiters as *const Waiters).cast();
    // SAFETY: The vtable's functions honour the waker contract trivially.
    unsafe { Waker::from_raw(RawWaker::new(data, &VTABLE)) }
}

// Notified while it clones another waker, outside the lock, a waiter sees
// the notification rather than installing the clone.
#[test]
fn a_waiter_notified_while_cloning_another_waker_sees_it() {
    let waiters = Waiters::new();
    let mut waiter = core::pin::pin!(Waiter::new(&waiters));
    assert!(!wait(waiter.as_mut(), Waker::noop()));
    let notifying = notifying(&waiters);
    assert!(wait(waiter.as_mut(), &notifying));
    assert!(!wait(waiter.as_mut(), Waker::noop()));
    assert_eq!(order(&waiters, &[waiter.node.get()]), [0]);
}

// A notified waiter dropped before seeing its notification passes it on.
#[test]
fn a_notified_waiter_dropped_notifies_the_next() {
    let waiters = Waiters::new();
    let (count, waker) = counting();
    let mut notified = Box::pin(Waiter::new(&waiters));
    let mut next = core::pin::pin!(Waiter::new(&waiters));
    assert!(!wait(notified.as_mut(), Waker::noop()));
    assert!(!wait(next.as_mut(), &waker));
    waiters.notify_one();
    drop(notified);
    assert_eq!(count.0.load(Ordering::Relaxed), 1);
    assert!(wait(next.as_mut(), &waker));
}

// Without `std`, a thread that finds the list held spins until it is
// released.
#[test]
#[cfg(not(feature = "std"))]
fn the_spinlock_waits_for_its_holder() {
    let waiters = Waiters::new();
    let held = waiters.list.lock();
    std::thread::scope(|scope| {
        let notifying = scope.spawn(|| waiters.notify_one());
        while waiters.list.spins.load(Ordering::Relaxed) == 0 {
            std::thread::yield_now();
        }
        drop(held);
        notifying.join().unwrap();
    });
}
