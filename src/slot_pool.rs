// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

use crate::block::BytePointer;
use crate::storage::Owner;
use crate::{BufferPoolOptions, BufferPoolOptionsError, OwnedBuffer};
use alloc::{boxed::Box, sync::Arc};
use core::{
    cell::UnsafeCell,
    future::poll_fn,
    mem::ManuallyDrop,
    mem::MaybeUninit,
    pin::pin,
    ptr::NonNull,
    sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering},
    task::Poll,
};
use waiters::{Waiter, Waiters};

mod waiters;

/// A bounded, shareable pool of fixed-size, initialized slots, which it hands out as [`OwnedBuffer`]s whose window is the whole slot. Construction reserves all the storage, uninitialized, and each slot is zeroed once, the first time it is handed out, never again when it is reused; acquiring a slot, sharing it, and returning it allocate nothing.
///
/// Clones share the same slots. A pool may be shared across connections and file pipelines; exhaustion waits, with [`acquire`](Self::acquire), instead of growing the pool, and every buffer holding a slot, including a [`SharedBuffer`](crate::SharedBuffer) frozen from one or a piece shared from a stream buffer's slot, counts against it until the last is dropped, when the slot returns to the pool. Slots stay valid after the pool itself is dropped. base-scheduler's `HeapBufferPool` wraps it to wait with cancellation.
///
/// Drop buffers holding slots in task context, never in an interrupt handler, in every build: returning a slot may wake a waiting acquirer, which runs its waker, arbitrary executor code. A handler records what completed, such as the descriptors done, and a polled task drops the buffers, as Linux's NAPI does. A waker may return a slot of the same pool, or poll or drop a pending `acquire` of it, within `wake`. Without `std`, a task acquiring or returning a slot may spin briefly while another, preempted, changes the pool's waiters.
#[derive(Clone)]
pub struct SlotPool(pub(crate) Arc<Pool>);

pub(crate) struct Slot {
    // The buffers holding the slot; 1 while it is free, as for the one
    // holder an acquire makes, so that neither taking it nor returning it
    // from its one holder writes the count.
    pub(crate) readers: AtomicU32,
    // Whether the slot's bytes were zeroed, which they are when it is first
    // handed out. Only the caller handing the slot out reads or writes it,
    // holding the slot alone, ordered after every earlier holder by the
    // reader count and the availability bit's acquire and release, so it
    // needs no ordering of its own.
    zeroed: AtomicBool,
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

// Each physical slot has one persistent strong ownership claim. Its availability bit, or the group of buffers holding the slot, counted in its readers, owns that claim. Pool handles retain a separate owner while acquisition is possible. Closing the pool retires idle claims; outstanding holders retire theirs when the last of them returns the slot.
pub(crate) struct Slab {
    pub(crate) slots: Box<[Slot]>,
    // Uninitialized until each slot is first handed out, which zeroes it.
    bytes: Box<[UnsafeCell<MaybeUninit<u8>>]>,
    offset: usize,
    stride: usize,
    // One bit per stable slot; the final word never advertises unused indices.
    pub(crate) free: Box<[AtomicUsize]>,
    // The acquisitions waiting for a returned slot.
    waiters: Waiters,
    pub(crate) size: usize,
    alignment: usize,
}

// SAFETY: A set availability bit, or the holders counted in readers, exclusively owns each slot. Holders write only within windows no other holder reaches, by the rules of `OwnedBuffer`, `SharedBuffer` and `StreamBuffer`. Clearing an availability bit acquires the final holder's release before accessing that slot. Slots and the byte slab never move or resize.
unsafe impl Sync for Slab {}

impl SlotPool {
    /// Reserve `buffer_count` slots of `buffer_size` bytes each, with an alignment of 1. This is [`with_options`](Self::with_options) applied to [`BufferPoolOptions::new`].
    pub fn new(buffer_count: usize, buffer_size: usize) -> Result<Self, BufferPoolOptionsError> {
        Self::with_options(BufferPoolOptions::new(buffer_count, buffer_size))
    }

    /// Reserve one contiguous allocation, uninitialized until each slot is first handed out, which zeroes it. Slot starts satisfy the requested alignment; padding is outside the usable payload budget.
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
        // Uninitialized, so that building a pool neither writes nor faults in
        // its slab: each slot is zeroed when it is first handed out.
        let bytes = Box::<[u8]>::new_uninit_slice(allocation_size);
        let offset = (bytes.as_ptr() as usize).wrapping_neg() & (alignment - 1);
        // SAFETY: UnsafeCell<MaybeUninit<u8>> has exactly MaybeUninit<u8>'s layout and drop behavior. The allocation remains owned and fixed in size; references are created only for individually owned slots.
        let bytes =
            unsafe { Box::from_raw(Box::into_raw(bytes) as *mut [UnsafeCell<MaybeUninit<u8>>]) };
        let free = (0..buffer_count.div_ceil(WIDTH))
            .map(|word| {
                let bits = (buffer_count - word * WIDTH).min(WIDTH);
                AtomicUsize::new((1 << bits) - 1)
            })
            .collect();
        let slab = Arc::new(Slab {
            slots: (0..buffer_count)
                .map(|_| Slot {
                    readers: AtomicU32::new(1),
                    zeroed: AtomicBool::new(false),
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
        let pool = Arc::new(Pool {
            slab,
            waiters: AtomicUsize::new(0),
            #[cfg(test)]
            spins: AtomicUsize::new(0),
        });
        // Mint one ownership claim per physical slot. Checkout, sharing, and return transfer it without updating the slab reference count. Minted once the pool is allocated, so that a failure to allocate it leaks no slab.
        for _ in 0..buffer_count {
            let _ = Arc::into_raw(Arc::clone(&pool.slab));
        }
        Ok(Self(pool))
    }

    /// The number of slots, including those held.
    #[inline]
    pub fn buffer_count(&self) -> usize {
        self.0.slab.slots.len()
    }

    /// The number of slots available, those no buffer holds: [`buffer_count`](Self::buffer_count) once every buffer holding a slot is dropped. It reads the availability words in turn, one for every 62 slots on a 64-bit target, without writing them, so while other threads acquire slots as well as return them, the count is approximate; to an owner that alone acquires from the pool, whom other threads only return slots to, a count of `buffer_count` says that nothing it handed out is still held. It orders nothing: dropping the pool, or acquiring a slot, acquires the returns itself. The slab is freed once every slot is returned and every handle dropped, including those stream buffers and lists keep as their provider.
    #[inline]
    pub fn available_count(&self) -> usize {
        self.0
            .slab
            .free
            .iter()
            .map(|word| (word.load(Ordering::Relaxed) & AVAILABLE).count_ones() as usize)
            .sum()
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

    /// A free slot, as a unique buffer whose window is the whole slot, its contents unspecified, with no room around it; `None`, without waiting, when every slot is held.
    #[inline]
    pub fn try_acquire(&self) -> Option<OwnedBuffer> {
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
                        return Some(self.0.slab.hold(index));
                    }
                    Err(current) => available = current,
                }
            }
        }
        None
    }

    /// Wait for a free slot, as long as it takes, as [`try_acquire`](Self::try_acquire) gives it. Dropping the future stops waiting and takes nothing; a slot it has acquired is returned however late its caller polls again. base-scheduler's `HeapBufferPool::acquire` waits with cancellation.
    pub async fn acquire(&self) -> OwnedBuffer {
        if let Some(buffer) = self.try_acquire() {
            return buffer;
        }
        let _waiting = Waiting::new(&self.0);
        let mut waiter = pin!(Waiter::new(&self.0.slab.waiters));
        poll_fn(|context| {
            loop {
                // Join the list, or learn of a return, then look for a slot:
                // one returned before this joined is found here, and one
                // returned after notifies.
                let notified = waiter.as_mut().wait(context);
                if let Some(buffer) = self.try_acquire() {
                    return Poll::Ready(buffer);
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
// memory, so `PoolSlot::share` guards it, undoing its increment and panicking.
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

// Zero a slot's `size` bytes from `pointer`, the first time it is handed
// out: initializing them, as every buffer reaching a slot requires. The pool
// never writes them again, so a reused slot keeps its last holder's bytes.
// Cold, so that acquiring a slot zeroed already keeps the zeroing out of its
// way and still inlines: an acquire and drop costs 109 instructions, against
// 103 when the slab was zeroed whole; kept out of line with
// `#[inline(never)]`, `try_acquire` no longer inlined, costing 124.
//
// SAFETY: `pointer..pointer + size` must be within the slab's allocation and
// held by the caller alone, with no reference to it.
#[cold]
unsafe fn zero(pointer: *mut u8, size: usize) {
    // SAFETY: as the caller ensures.
    unsafe { pointer.write_bytes(0, size) };
}

impl Slab {
    // The slot at `index`, whose availability bit this caller cleared, as a
    // buffer: the bit's claim passes to the buffer, its slot's one counted
    // holder.
    #[inline]
    fn hold(self: &Arc<Self>, index: usize) -> OwnedBuffer {
        // The count is 1 already: the caller's acquiring clear of the bit
        // ordered the last holder's release, which left it so.
        let slot = PoolSlot {
            // SAFETY: an `Arc`'s pointer is never null; the slot's claim
            // keeps the slab alive while the buffer holds it.
            slab: unsafe { NonNull::new_unchecked(Arc::as_ptr(self).cast_mut()) },
            readers: NonNull::from(&self.slots[index].readers),
            index,
        };
        let pointer = self.pointer(index);
        let zeroed = &self.slots[index].zeroed;
        if !zeroed.load(Ordering::Relaxed) {
            // SAFETY: the slot's payload, `size` bytes from `pointer`, is
            // within the slab's allocation, and this caller holds the slot
            // alone: no reference to its bytes exists.
            unsafe { zero(pointer, self.size) };
            zeroed.store(true, Ordering::Relaxed);
        }
        // SAFETY: the slot's payload is within the slab's allocation.
        let address = BytePointer(unsafe { NonNull::new_unchecked(pointer) });
        OwnedBuffer::from_parts(Owner::Pool(slot), address, self.size, 0, 0)
    }

    #[inline]
    pub(crate) fn pointer(&self, index: usize) -> *mut u8 {
        assert!(index < self.slots.len());
        // SAFETY: Every slot's complete payload fits in this stable allocation. UnsafeCell permits mutation of an individually held window without forming a mutable reference covering other slots.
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
    /// SAFETY: `slab` must represent the persistent slot claim of the final holder counted in readers.
    #[inline(never)]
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
}

/// One counted holder of a pool's slot, in the slot's readers, matched inline
/// rather than through a provider's table: the slab, the slot's count, which
/// cloning and dropping reach without the slab, and its index. The count
/// comes first, where a heap block's and a vector's handles have theirs, so
/// that a handle counts all three the same way.
#[repr(C)]
pub(crate) struct PoolSlot {
    readers: NonNull<AtomicU32>,
    slab: NonNull<Slab>,
    index: usize,
}

const _: () = assert!(core::mem::offset_of!(PoolSlot, readers) == 0);

// SAFETY: the slab is shared between threads by design, its counts are
// atomic, and its bytes are reached only through the windows of the handles
// holding its slots, under their rules.
unsafe impl Send for PoolSlot {}
// SAFETY: as for `Send`; a shared `PoolSlot` reaches only the slot's count
// and the slab's fixed fields.
unsafe impl Sync for PoolSlot {}

impl PoolSlot {
    // The slab, which this holder's claim keeps alive.
    #[inline]
    fn slab(&self) -> &Slab {
        // SAFETY: the claim of the slot's holders keeps the slab alive.
        unsafe { self.slab.as_ref() }
    }

    /// The slot's count of holders, within the slab.
    #[inline(always)]
    pub(crate) fn readers(&self) -> &AtomicU32 {
        // SAFETY: as for `slab`; the count is the slot's own, in the slab.
        unsafe { self.readers.as_ref() }
    }

    /// Whether `other` holds the same slot.
    #[inline]
    pub(crate) fn same(&self, other: &PoolSlot) -> bool {
        self.readers == other.readers
    }

    /// Whether this is the slot's only holder, acquiring every other
    /// holder's release of it.
    #[inline]
    pub(crate) fn is_unique(&self) -> bool {
        self.readers().load(Ordering::Acquire) == 1
    }

    /// The slot's bytes.
    #[inline]
    pub(crate) fn capacity(&self) -> usize {
        self.slab().size
    }

    /// The bytes of the slab's allocation, which a holder of any of its
    /// slots keeps alive once the pool and its other holders are gone.
    #[inline]
    pub(crate) fn allocation(&self) -> usize {
        self.slab().bytes.len()
    }

    /// The slot's first byte, from which every access to it derives.
    #[inline]
    pub(crate) fn base(&self) -> NonNull<u8> {
        // SAFETY: a slot's payload is within the slab's allocation.
        unsafe { NonNull::new_unchecked(self.slab().pointer(self.index)) }
    }

    /// Whether data kept from the slot may keep it: while the pool has a
    /// slot free, so that keeping data never starves its next acquirer.
    #[inline]
    pub(crate) fn keeps(&self) -> bool {
        self.slab()
            .free
            .iter()
            .any(|word| word.load(Ordering::Relaxed) & AVAILABLE != 0)
    }
}

impl Drop for PoolSlot {
    #[inline]
    fn drop(&mut self) {
        let readers = self.readers();
        // A holder the count shows alone is the last without a
        // read-modify-write, as for a heap block: no other holder is left to
        // share the slot, and the acquire load orders every earlier holder's
        // accesses before the return. Otherwise the decrement both releases
        // this holder's accesses and, when it was the last after all, acquires
        // the others'.
        if readers.load(Ordering::Acquire) == 1 || last_of_several(readers) {
            // SAFETY: the last counted holder returns the slot's claim.
            unsafe { Slab::release(self.slab, self.index) };
        }
    }
}

impl PoolSlot {
    /// Return the slot, as its last holder, from a handle that counted itself
    /// out, alone or as the last of several, which stored the free slot's
    /// count of 1 back.
    ///
    /// # Safety
    ///
    /// This must be the last holder, counted out.
    #[inline(always)]
    pub(crate) unsafe fn free(self) {
        let this = ManuallyDrop::new(self);
        // SAFETY: as the caller guarantees.
        unsafe { Slab::release(this.slab, this.index) };
    }
}

// Whether a holder that saw others is the last after all, as when another
// dropped its share since. The alone holder returns its slot without writing
// the count, so that returning slots does not write the line of the counts
// that neighbouring slots share; the last of several, alone here, stores the
// free slot's count of 1 back, which the release that follows publishes with
// the slot. Apart from the drop, so that its tests reach it without a race.
#[inline(always)]
pub(crate) fn last_of_several(readers: &AtomicU32) -> bool {
    if readers.fetch_sub(1, Ordering::AcqRel) != 1 {
        return false;
    }
    readers.store(1, Ordering::Relaxed);
    true
}

#[cfg(test)]
mod tests;
