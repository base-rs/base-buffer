// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

// The acquisitions waiting for a returned slot, in the order they joined.
// A return takes the first off the list, with its waker, under the list's
// lock, and wakes it after releasing the lock, as Tokio's `Notify` does; a
// waiter's own clones and drops of wakers happen outside it too. So the lock
// is never held across executor code, and a waker may return a slot, or
// poll or drop an `acquire`, of the same pool within `wake`. Each entry is a
// node in its pinned `acquire` future, so waiting allocates nothing.

use core::{
    cell::UnsafeCell,
    marker::PhantomPinned,
    pin::Pin,
    ptr::NonNull,
    task::{Context, Waker},
};

pub(crate) struct Waiters {
    list: Lock<List>,
}

struct List {
    head: Option<NonNull<Node>>,
    tail: Option<NonNull<Node>>,
}

// SAFETY: The list's pointers are followed only while holding its lock, and
// each reaches a pinned waiter, which unlinks itself under the same lock
// before its memory can be reused.
unsafe impl Send for List {}

// Read and written only while holding the list's lock, once linked, but
// for `linked`, which only the owner reads or writes.
struct Node {
    previous: Option<NonNull<Node>>,
    next: Option<NonNull<Node>>,
    // The waker to wake while the node is on the list, and the no-op waker
    // otherwise, so that the lock never drops a waker of the executor's.
    waker: Waker,
    // Set by the return that took the node off the list.
    notified: bool,
    // Whether the node is on the list, or was taken off by a notification
    // its owner has not yet seen.
    linked: bool,
}

// One acquisition's place among the waiters.
pub(crate) struct Waiter<'a> {
    waiters: &'a Waiters,
    node: UnsafeCell<Node>,
    _pinned: PhantomPinned,
}

// SAFETY: The node is shared with other threads only through the list,
// under its lock, and its `linked` not at all.
unsafe impl Send for Waiter<'_> {}

// SAFETY: A shared reference to a waiter reaches nothing: only its owner,
// through its pin, and the list, under its lock, read or write the node. So
// the `acquire` futures stay `Sync`, as they were with `event-listener`.
unsafe impl Sync for Waiter<'_> {}

impl Waiters {
    pub(crate) fn new() -> Self {
        Self {
            list: Lock::new(List {
                head: None,
                tail: None,
            }),
        }
    }

    // Whether no waiter is listed.
    #[cfg(test)]
    pub(crate) fn is_empty(&self) -> bool {
        self.list.lock().head.is_none()
    }

    // Wake the waiter that has waited longest, if any waits.
    pub(crate) fn notify_one(&self) {
        let mut list = self.list.lock();
        let Some(node) = list.head else {
            return;
        };
        // SAFETY: A listed node is alive, and is read and written only under
        // the lock, which this holds. Once off the list with `notified` set,
        // it is its owner's alone again.
        let waker = unsafe {
            list.unlink(node);
            (*node.as_ptr()).notified = true;
            core::mem::replace(&mut (*node.as_ptr()).waker, idle())
        };
        drop(list);
        waker.wake();
    }
}

impl List {
    // SAFETY: `node` must be alive and off the list, and the lock held.
    unsafe fn push(&mut self, node: NonNull<Node>) {
        unsafe {
            (*node.as_ptr()).previous = self.tail;
            (*node.as_ptr()).next = None;
            match self.tail {
                Some(tail) => (*tail.as_ptr()).next = Some(node),
                None => self.head = Some(node),
            }
        }
        self.tail = Some(node);
    }

    // SAFETY: `node` must be on the list, and the lock held.
    unsafe fn unlink(&mut self, node: NonNull<Node>) {
        unsafe {
            let (previous, next) = ((*node.as_ptr()).previous, (*node.as_ptr()).next);
            match previous {
                Some(previous) => (*previous.as_ptr()).next = next,
                None => self.head = next,
            }
            match next {
                Some(next) => (*next.as_ptr()).previous = previous,
                None => self.tail = previous,
            }
        }
    }
}

impl<'a> Waiter<'a> {
    pub(crate) fn new(waiters: &'a Waiters) -> Self {
        Self {
            waiters,
            node: UnsafeCell::new(Node {
                previous: None,
                next: None,
                waker: idle(),
                notified: false,
                linked: false,
            }),
            _pinned: PhantomPinned,
        }
    }

    // Wait on the list with the context's waker. Returns whether a return
    // notified this waiter since it last waited, in which case it is off
    // the list; otherwise it is on the list, and the caller looks for a
    // slot once more, since one may have been returned before it joined.
    pub(crate) fn wait(self: Pin<&mut Self>, context: &mut Context<'_>) -> bool {
        let this = self.into_ref().get_ref();
        let node = this.node.get();
        // SAFETY: Only the owner reaches `linked`, through the pin.
        if unsafe { (*node).linked } {
            let list = this.waiters.list.lock();
            // SAFETY: The node is on the list or was taken off by a
            // notification, and the lock is held.
            unsafe {
                if (*node).notified {
                    drop(list);
                    (*node).linked = false;
                    return true;
                }
                if (*node).waker.will_wake(context.waker()) {
                    return false;
                }
            }
            drop(list);
            // Polled through another waker: keep the waiter's place and swap
            // in a clone of that waker, made outside the lock and installed
            // under it, dropping the one it replaces outside it again. A
            // panic in either leaves the node as it was, on the list or
            // notified, for `drop` to remove.
            let waker = context.waker().clone();
            let list = this.waiters.list.lock();
            // SAFETY: As above.
            unsafe {
                if (*node).notified {
                    // Notified while the clone was made. Seen only after the
                    // unused clone is dropped, so that if its drop panics the
                    // waiter is still notified, and passes it on when dropped.
                    drop(list);
                    drop(waker);
                    (*node).linked = false;
                    return true;
                }
                let previous = core::mem::replace(&mut (*node).waker, waker);
                drop(list);
                drop(previous);
            }
            return false;
        }
        let waker = context.waker().clone();
        let mut list = this.waiters.list.lock();
        // SAFETY: The node is off the list, the owner's alone, and pinned, so
        // it stays where the list points until it unlinks itself on drop.
        unsafe {
            // Drops the no-op waker, which runs no executor code.
            (*node).waker = waker;
            (*node).notified = false;
            (*node).linked = true;
            list.push(NonNull::new_unchecked(node));
        }
        drop(list);
        false
    }
}

impl Drop for Waiter<'_> {
    fn drop(&mut self) {
        let node = self.node.get();
        // SAFETY: Only the owner reaches `linked`.
        if unsafe { !(*node).linked } {
            return;
        }
        let mut list = self.waiters.list.lock();
        // SAFETY: The node is on the list or was taken off by a notification,
        // and the lock is held.
        unsafe {
            if (*node).notified {
                // Notified but leaving before seeing it, with or without a
                // slot: pass the notification on, so the return it announced
                // is not missed; if it took a slot, the next waiter's wake is
                // only spurious.
                drop(list);
                self.waiters.notify_one();
                return;
            }
            list.unlink(NonNull::new_unchecked(node));
            let waker = core::mem::replace(&mut (*node).waker, idle());
            drop(list);
            drop(waker);
        }
    }
}

// The waker of a node off the list.
fn idle() -> Waker {
    Waker::noop().clone()
}

// With `std`, the list is behind a `Mutex`, which parks a thread that finds
// it held.
#[cfg(feature = "std")]
struct Lock<T>(std::sync::Mutex<T>);

#[cfg(feature = "std")]
impl<T> Lock<T> {
    fn new(value: T) -> Self {
        Self(std::sync::Mutex::new(value))
    }

    // Nothing panics while holding the lock, so it is never poisoned.
    fn lock(&self) -> std::sync::MutexGuard<'_, T> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

// Without `std`, the list is behind a spinlock, held over a few
// instructions and never across executor code, though a thread finding it
// held spins while its holder is preempted.
#[cfg(not(feature = "std"))]
struct Lock<T> {
    locked: core::sync::atomic::AtomicBool,
    value: UnsafeCell<T>,
    // How often a thread has found the lock held.
    #[cfg(test)]
    spins: core::sync::atomic::AtomicUsize,
}

// SAFETY: The value is reached only through a guard, held by one thread at
// a time.
#[cfg(not(feature = "std"))]
unsafe impl<T: Send> Sync for Lock<T> {}

#[cfg(not(feature = "std"))]
struct Guard<'a, T>(&'a Lock<T>);

#[cfg(not(feature = "std"))]
impl<T> Lock<T> {
    fn new(value: T) -> Self {
        Self {
            locked: core::sync::atomic::AtomicBool::new(false),
            value: UnsafeCell::new(value),
            #[cfg(test)]
            spins: core::sync::atomic::AtomicUsize::new(0),
        }
    }

    fn lock(&self) -> Guard<'_, T> {
        use core::sync::atomic::Ordering;
        while self
            .locked
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            #[cfg(test)]
            self.spins.fetch_add(1, Ordering::Relaxed);
            core::hint::spin_loop();
        }
        Guard(self)
    }
}

#[cfg(not(feature = "std"))]
impl<T> core::ops::Deref for Guard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        // SAFETY: The guard holds the lock.
        unsafe { &*self.0.value.get() }
    }
}

#[cfg(not(feature = "std"))]
impl<T> core::ops::DerefMut for Guard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: The guard holds the lock.
        unsafe { &mut *self.0.value.get() }
    }
}

#[cfg(not(feature = "std"))]
impl<T> Drop for Guard<'_, T> {
    fn drop(&mut self) {
        self.0
            .locked
            .store(false, core::sync::atomic::Ordering::Release);
    }
}

#[cfg(test)]
mod tests;
