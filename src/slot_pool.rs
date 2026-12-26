// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

use crate::storage::{Class, StorageTable};
use crate::{BufferLease, BufferPoolOptions, BufferPoolOptionsError};
use alloc::{boxed::Box, sync::Arc, vec};
use core::{
    cell::UnsafeCell,
    future::poll_fn,
    pin::pin,
    ptr::NonNull,
    sync::atomic::{AtomicUsize, Ordering},
    task::Poll,
};
use waiters::{Waiter, Waiters};

mod waiters;

/// A bounded, shareable collection of stable initialized slots in one contiguous slab. Construction reserves all payload storage; acquiring, splitting, sharing, slicing, and returning leases allocate no payload or reference-count wrappers.
///
/// Clones share the same slots. A pool may be shared across connections and file pipelines; exhaustion waits, with [`acquire`](Self::acquire), instead of growing the pool, and retained views count against capacity. base-scheduler's `HeapBufferPool` wraps it to wait with cancellation.
#[derive(Clone)]
///
/// Leases and shared leases are returned in task context, never in an interrupt handler, in every build: returning a slot may wake a waiter, which runs its waker, arbitrary executor code. A handler records what completed, such as the descriptors done, and a polled task drops the leases, as Linux's NAPI does. Without `std`, the list of waiters is behind a spinlock and the waiters' transitions spin on `CHANGING`, so a holder preempted between tasks can make another spin while it registers, removes or notifies a waiter, over a few instructions; with `std`, the list is behind a `Mutex`. The pool wakes a waiter after releasing the list, and clones and drops wakers outside it, so a waker may return a slot of the same pool, or poll or drop a pending `acquire` of it, within `wake`.
pub struct SlotPool(pub(crate) Arc<Pool>);

pub(crate) struct Slot {
    pub(crate) readers: AtomicUsize,
}

pub(crate) struct Pool {
    pub(crate) slab: Arc<Slab>,
    // The acquisitions waiting for a slot, with `CHANGING` set while the
    // first of them to arrive or the last to leave flags or unflags every
    // availability word.
    waiters: AtomicUsize,
    // How often a waiter has found another flagging or unflagging the words.
    #[cfg(test)]
    spins: AtomicUsize,
}

// Availability and lifetime transitions share one atomic word, so closure cannot miss a concurrent return and exhaustion cannot miss a wakeup.
const CLOSED: usize = 1 << (usize::BITS - 1);
pub(crate) const WAITING: usize = CLOSED >> 1;
const AVAILABLE: usize = WAITING - 1;
pub(crate) const WIDTH: usize = usize::BITS as usize - 2;

// Set in the waiters' count while its first waiter flags the availability
// words, or its last unflags them, so that those transitions happen one at a
// time, as a lock would order them.
const CHANGING: usize = 1 << (usize::BITS - 1);

// Unit tests reach the ownership limit through real clones. Production keeps the same conservative ceiling as Arc's reference count.
#[cfg(not(test))]
pub(crate) const COUNT_LIMIT: usize = isize::MAX as usize;
#[cfg(test)]
pub(crate) const COUNT_LIMIT: usize = 128;

// Each physical slot has one persistent strong ownership claim. Its availability bit, mutable lease, or complete group of shared leases owns that claim; a lease that has split views off its front holds the claim jointly with them, counted together in the slot's readers. Pool handles retain a separate owner while acquisition is possible. Closing the pool retires idle claims; outstanding leases retire theirs when returned.
pub(crate) struct Slab {
    pub(crate) slots: Box<[Slot]>,
    bytes: Box<[UnsafeCell<u8>]>,
    offset: usize,
    stride: usize,
    // One bit per stable slot; the final word never advertises unused indices.
    pub(crate) free: Box<[AtomicUsize]>,
    // The acquisitions waiting for a returned slot.
    waiters: Waiters,
    pub(crate) size: usize,
    alignment: usize,
}

// SAFETY: A set availability bit, one mutable lease, shared leases counted in readers, or a lease and the views split from it, counted together in readers, exclusively owns each slot. Only the mutable lease can mutate bytes, and only in its range, which no view split from it covers. Clearing an availability bit acquires the final owner's release before accessing that slot. Slots and the byte slab never move or resize.
unsafe impl Sync for Slab {}

impl SlotPool {
    /// Reserve `buffer_count` slots of `buffer_size` bytes each, with an alignment of 1. This is [`with_options`](Self::with_options) applied to [`BufferPoolOptions::new`].
    pub fn new(buffer_count: usize, buffer_size: usize) -> Result<Self, BufferPoolOptionsError> {
        Self::with_options(BufferPoolOptions::new(buffer_count, buffer_size))
    }

    /// Reserve one contiguous initialized allocation. Slot starts satisfy the requested alignment; padding is outside the usable payload budget.
    ///
    /// Returns [`BufferPoolOptionsError`] if `buffer_count` or `buffer_size` is zero, the alignment is not a power of two, or the total allocation is not representable.
    pub fn with_options(options: BufferPoolOptions) -> Result<Self, BufferPoolOptionsError> {
        options.validate()?;
        let BufferPoolOptions {
            buffer_count,
            buffer_size,
            alignment,
        } = options;
        let stride = (buffer_size + alignment - 1) & !(alignment - 1);
        let allocation_size = (buffer_count - 1) * stride + buffer_size + alignment - 1;
        let bytes = vec![0u8; allocation_size].into_boxed_slice();
        let offset = (bytes.as_ptr() as usize).wrapping_neg() & (alignment - 1);
        // SAFETY: UnsafeCell<u8> has exactly u8's layout and drop behavior. The allocation remains owned, initialized, and fixed in size; references are created only for individually owned slots.
        let bytes = unsafe { Box::from_raw(Box::into_raw(bytes) as *mut [UnsafeCell<u8>]) };
        let free = (0..buffer_count.div_ceil(WIDTH))
            .map(|word| {
                let bits = (buffer_count - word * WIDTH).min(WIDTH);
                AtomicUsize::new((1 << bits) - 1)
            })
            .collect();
        let slab = Arc::new(Slab {
            slots: (0..buffer_count)
                .map(|_| Slot {
                    readers: AtomicUsize::new(0),
                })
                .collect(),
            bytes,
            offset,
            stride,
            free,
            waiters: Waiters::new(),
            size: buffer_size,
            alignment,
        });
        // Mint one ownership claim per physical slot. Checkout, sharing, and return transfer it without updating the slab reference count.
        for _ in 0..buffer_count {
            let _ = Arc::into_raw(Arc::clone(&slab));
        }
        Ok(Self(Arc::new(Pool {
            slab,
            waiters: AtomicUsize::new(0),
            #[cfg(test)]
            spins: AtomicUsize::new(0),
        })))
    }

    /// The total number of slots, including leased and shared ones.
    #[inline]
    pub fn capacity(&self) -> usize {
        self.0.slab.slots.len()
    }

    /// The usable length, in bytes, of each slot.
    #[inline]
    pub fn buffer_size(&self) -> usize {
        self.0.slab.size
    }

    /// The requested minimum alignment, in bytes, of each slot's first byte.
    #[inline]
    pub fn alignment(&self) -> usize {
        self.0.slab.alignment
    }

    /// Acquire exclusive writable storage immediately, or return `None` without allocating.
    #[inline]
    pub fn try_acquire(&self) -> Option<BufferLease> {
        for (word_index, word) in self.0.slab.free.iter().enumerate() {
            let mut available = word.load(Ordering::Relaxed);
            while available & AVAILABLE != 0 {
                let bit = 1 << (available & AVAILABLE).trailing_zeros();
                match word.compare_exchange_weak(
                    available,
                    available & !bit,
                    Ordering::Acquire,
                    Ordering::Relaxed,
                ) {
                    Ok(_) => {
                        let index = word_index * WIDTH + bit.trailing_zeros() as usize;
                        // SAFETY: Clearing the bit transfers its persistent slot claim to this lease.
                        let slab =
                            unsafe { NonNull::new_unchecked(Arc::as_ptr(&self.0.slab).cast_mut()) };
                        return Some(BufferLease::new(slab, index, self.0.slab.size));
                    }
                    Err(current) => available = current,
                }
            }
        }
        None
    }

    /// Wait for one lease, as long as it takes. Dropping the future stops waiting and takes nothing; a lease it has acquired is returned however late its caller polls again. base-scheduler's `HeapBufferPool::acquire` waits with cancellation.
    pub async fn acquire(&self) -> BufferLease {
        if let Some(lease) = self.try_acquire() {
            return lease;
        }
        let _waiting = Waiting::new(&self.0);
        let mut waiter = pin!(Waiter::new(&self.0.slab.waiters));
        poll_fn(|context| {
            loop {
                // Join the list, or learn of a return, then look for a slot:
                // one returned before this joined is found here, and one
                // returned after notifies.
                let notified = waiter.as_mut().wait(context);
                if let Some(lease) = self.try_acquire() {
                    return Poll::Ready(lease);
                }
                if !notified {
                    return Poll::Pending;
                }
            }
        })
        .await
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        // Closing and publishing a return share the same atomic word. Every captured availability bit transfers its claim to this drain; subsequent returns retire their own claim. The pool retains its separate slab owner throughout the drain.
        for word in &self.slab.free {
            let mut available = word.swap(CLOSED, Ordering::AcqRel) & AVAILABLE;
            while available != 0 {
                available &= available - 1;
                // SAFETY: Each captured bit owns exactly one claim minted at setup.
                unsafe { Arc::decrement_strong_count(Arc::as_ptr(&self.slab)) };
            }
        }
    }
}

// One acquisition counted among the pool's waiters while it waits. While any
// is counted, every availability word is flagged, so that each return
// notifies.
//
// The count needs no limit, only a debug assertion: a waiter is counted from
// inside a pinned future, whose memory Pin keeps from reuse until it is
// dropped, so a waiter counted forever is a future leaked with its memory.
// At 96 bytes for this future, and 232 for base-scheduler's around it, the
// address space holds fewer than 2^58 on any 64-bit target and 2^29 on a
// 32-bit one, far below `CHANGING` at 2^63 or 2^31. The slab's reader count
// is different: `mem::forget(shared.clone())` raises it without keeping any
// memory, so `Slab::retain` guards it, undoing its increment and panicking.
struct Waiting<'a>(&'a Pool);

impl<'a> Waiting<'a> {
    fn new(pool: &'a Pool) -> Self {
        pool.change_waiters(true);
        Self(pool)
    }
}

impl Drop for Waiting<'_> {
    fn drop(&mut self) {
        self.0.change_waiters(false);
    }
}

impl Pool {
    // Count a waiter in, or out. The first in flags every availability word
    // and the last out unflags them, holding `CHANGING` meanwhile, so that
    // the flags stay set while any waiter is counted; others wait only for
    // that one pass over the words.
    //
    // The count's acquire, of the release that ended the last transition,
    // orders the flags before the waiter's own reads of the words: a return
    // the waiter does not see is published after the flags, so it notifies.
    fn change_waiters(&self, arriving: bool) {
        let (edge, after) = if arriving { (0, 1) } else { (1, 0) };
        loop {
            // Renamed `try_update` after the minimum Rust version.
            #[allow(deprecated)]
            let changed = self
                .waiters
                .fetch_update(Ordering::AcqRel, Ordering::Acquire, |count| {
                    (count & CHANGING == 0).then(|| match count {
                        _ if count == edge => CHANGING,
                        _ if arriving => {
                            debug_assert!(count + 1 < CHANGING, "too many waiters counted");
                            count + 1
                        }
                        _ => count - 1,
                    })
                });
            match changed {
                Ok(count) if count == edge => {
                    for word in &self.slab.free {
                        if arriving {
                            word.fetch_or(WAITING, Ordering::Release);
                        } else {
                            word.fetch_and(!WAITING, Ordering::Release);
                        }
                    }
                    self.waiters.store(after, Ordering::Release);
                    return;
                }
                Ok(_) => return,
                // Another waiter is flagging or unflagging the words.
                Err(_) => {
                    #[cfg(test)]
                    self.spins.fetch_add(1, Ordering::Relaxed);
                    core::hint::spin_loop();
                }
            }
        }
    }
}

impl Slab {
    #[inline]
    pub(crate) fn pointer(&self, index: usize) -> *mut u8 {
        assert!(index < self.slots.len());
        // SAFETY: Every slot's complete payload fits in this stable allocation. UnsafeCell permits mutation of the individually leased range without forming a mutable reference covering other slots.
        unsafe {
            self.bytes
                .as_ptr()
                .cast::<u8>()
                .cast_mut()
                .add(self.offset + index * self.stride)
        }
    }

    /// Consume a slot claim. After publication, the pool may close and reclaim it immediately.
    ///
    /// SAFETY: `slab` must represent the persistent slot claim of the unique mutable lease, or of the final holder counted in readers, a shared lease or a lease holding the slot jointly with its views.
    #[inline]
    pub(crate) unsafe fn release(slab: NonNull<Self>, index: usize) {
        // SAFETY: The caller owns this slot's claim until it is published or retired below.
        let word = unsafe { &slab.as_ref().free[index / WIDTH] };
        let bit = 1 << (index % WIDTH);
        let mut state = word.load(Ordering::Relaxed);
        let mut notification = None;
        loop {
            if state & CLOSED != 0 {
                // SAFETY: A return after closure retires its claim instead of publishing it.
                unsafe { Arc::decrement_strong_count(slab.as_ptr()) };
                return;
            }
            if state & WAITING != 0 && notification.is_none() {
                // SAFETY: The slot claim is still ours. A temporary owner protects notification after publication, including concurrent pool closure. This reference-count update is confined to exhausted pools.
                unsafe {
                    Arc::increment_strong_count(slab.as_ptr());
                    notification = Some(Arc::from_raw(slab.as_ptr()));
                }
            }
            match word.compare_exchange_weak(
                state,
                state | bit,
                Ordering::Release,
                Ordering::Relaxed,
            ) {
                Ok(_) => break,
                Err(current) => state = current,
            }
        }
        // Do not access `slab` or `word` after publication without a separate owner.
        if let Some(slab) = notification {
            slab.waiters.notify_one();
        }
    }

    /// Count one more holder in the slot's readers. Shared leases share their slot's one slab claim, so their own count is guarded: past the limit, the increment is undone and this panics, long before the count could wrap.
    #[inline]
    pub(crate) fn retain(&self, index: usize) {
        let readers = &self.slots[index].readers;
        if readers.fetch_add(1, Ordering::Relaxed) >= COUNT_LIMIT {
            too_many_readers(readers);
        }
    }

    /// Drop one holder counted in the slot's readers, a shared lease or a
    /// lease holding the slot jointly with views split from it; the last
    /// returns the slot.
    ///
    /// SAFETY: the caller must be one of the holders counted in readers.
    #[inline]
    pub(crate) unsafe fn release_reader(slab: NonNull<Self>, index: usize) {
        // SAFETY: A counted holder retains its slot claim through the final decrement.
        if unsafe {
            slab.as_ref().slots[index]
                .readers
                .fetch_sub(1, Ordering::AcqRel)
        } == 1
        {
            // SAFETY: The final counted holder, a shared lease or a joint lease, transfers the unique slot claim.
            unsafe { Self::release(slab, index) };
        }
    }
}

// Undo an increment past the readers' limit, then panic. The holders already
// counted keep the count above zero, so the decrement never returns the
// slot; increments racing this one each undo their own.
#[cold]
#[inline(never)]
fn too_many_readers(readers: &AtomicUsize) -> ! {
    readers.fetch_sub(1, Ordering::Relaxed);
    panic!("too many holders of one pool slot");
}

// The table of a pool slot's operations, through which `OwnedBuffer`,
// `SharedBuffer` and `StreamBuffer` hold slots as counted holders, in the
// slot's readers, as a lease holding its slot jointly with views does.
pub(crate) static SLOT_TABLE: StorageTable = StorageTable {
    retain: slot_retain,
    release: slot_release,
    is_unique: slot_is_unique,
    capacity: slot_capacity,
    base: slot_base,
    class: Class::Bounded,
    available: slot_available,
};

// SAFETY, for each: `state` is a slab, and `index` a slot of it that the
// caller holds as one of its counted holders, which keeps the slab alive.
unsafe fn slot_retain(state: NonNull<()>, index: usize) {
    // SAFETY: as above.
    unsafe { state.cast::<Slab>().as_ref() }.retain(index);
}

unsafe fn slot_release(state: NonNull<()>, index: usize) {
    let slab = state.cast::<Slab>();
    // SAFETY: as above.
    let readers = unsafe { &slab.as_ref().slots[index].readers };
    // A holder the count shows alone is the last without a read-modify-write,
    // as for a heap block: no other holder is left to share the slot, and the
    // acquire load orders every earlier holder's accesses before the return.
    if readers.load(Ordering::Acquire) == 1 {
        readers.store(0, Ordering::Relaxed);
        // SAFETY: the last counted holder returns the slot's claim.
        unsafe { Slab::release(slab, index) };
    } else {
        // SAFETY: a counted holder.
        unsafe { Slab::release_reader(slab, index) };
    }
}

unsafe fn slot_is_unique(state: NonNull<()>, index: usize) -> bool {
    // SAFETY: as above.
    unsafe { state.cast::<Slab>().as_ref() }.slots[index]
        .readers
        .load(Ordering::Acquire)
        == 1
}

unsafe fn slot_capacity(state: NonNull<()>, _index: usize) -> usize {
    // SAFETY: as above.
    unsafe { state.cast::<Slab>().as_ref() }.size
}

unsafe fn slot_base(state: NonNull<()>, index: usize) -> NonNull<u8> {
    // SAFETY: as above; a slot's payload is within the slab's allocation.
    unsafe { NonNull::new_unchecked(state.cast::<Slab>().as_ref().pointer(index)) }
}

unsafe fn slot_available(state: NonNull<()>) -> bool {
    // SAFETY: as above.
    unsafe { state.cast::<Slab>().as_ref() }
        .free
        .iter()
        .any(|word| word.load(Ordering::Relaxed) & AVAILABLE != 0)
}

#[cfg(test)]
mod tests;
