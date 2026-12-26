// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

//! Buffers for protocols that read and write byte streams through Base
//! scheduler capabilities.
//!
//! - [`StreamBuffer`] is the buffer a reader keeps: one contiguous region with
//!   a cursor, which reads fill and parsers read in place, and from whose
//!   front data that must outlive it leaves as [`SharedBuffer`], shared when
//!   large and copied when small. Completion-based reads borrow its spare room
//!   as an [`OwnedBuffer`].
//! - [`OwnedBuffer`] is a unique, writable window over stable storage, with
//!   room before and after it, which a protocol writes its payload into and
//!   frames in place, as the [`Reserve`] its [`Provider`] declares allows.
//! - [`SharedBuffer`] is a window of bytes shared without copying, from a
//!   stream buffer's storage, an owned buffer frozen, a pool's shared leases,
//!   vectors, `Arc`s or static slices.
//! - [`BufferList`] is an ordered list of segments a writer fills and a
//!   vectored write sends in one transfer: shared buffers, and the writer's
//!   own data, written into storage of the list's own, anywhere among them.
//!
//!
//! Beneath them, the crate holds what owned I/O and pooled storage need,
//! which base-scheduler re-exports:
//!
//! - [`IoBuf`], [`IoBufMut`], [`IoBufSequence`] and [`IoBufSequenceMut`] are
//!   the contract for storage an operation owns until it retires, with
//!   [`BufferSlice`], an owned range of any of it, and [`ReceiveBuffer`], a
//!   received buffer that can be shared.
//! - [`SlotPool`] is a bounded pool of fixed-size slots in one slab, which
//!   lends them as [`BufferLease`]s, unique and writable, shared as
//!   [`SharedLease`]s. A [`Provider`] gives stream buffers and lists a pool's
//!   slots, or other segments, to take their storage from; each kind of
//!   storage has its [`Class`], how costly it is to keep alive, which decides
//!   whether kept data shares it or is copied.
//!
//! The scheduler's primitives, `read_into`, owned reads and its buffer pool,
//! stay simple and unopinionated; when to share and when to copy is this
//! crate's policy. See `design/buffers.md` for the decisions.
//!
//! The crate is `no_std` with `alloc`. Its `std` feature, on by default, adds
//! what only `std` has: the prepared I/O vectors of
//! `IoBufSequence::io_slices`, `IoBufSequenceMut::io_slices_mut` and
//! `BufferList::fill_io_slices`, the conversion of [`BufferPoolOptionsError`]
//! into `std::io::Error`, and a `std::sync::Mutex` guarding the pool's list of
//! waiting acquirers, in place of the spinlock that guards it without `std`.
//!
//! In every build, pool leases are dropped in task context, never in an
//! interrupt handler, since returning a slot may wake a waiter and run its
//! waker: a handler records what completed and a polled task drops the
//! leases. Without `std`, the spinlock and the waiters' transitions can make
//! one task spin while another holding them is preempted. The pool wakes
//! waiters after releasing their list, so a waker may return a slot of the
//! same pool, or poll or drop a pending `acquire` of it, within `wake`.

#![no_std]
#![warn(missing_docs)]

extern crate alloc;
#[cfg(any(feature = "std", test))]
extern crate std;

mod block;
mod buffer_lease;
mod buffer_list;
mod buffer_pool_options;
mod buffer_slice;
mod io_buf;
mod io_buf_mut;
mod io_buf_sequence;
mod io_buf_sequence_mut;
mod owned_buffer;
mod provider;
mod receive_buffer;
mod reserve;
mod shared_buffer;
mod shared_lease;
mod slot_pool;
mod storage;
mod stream_buffer;

pub use buffer_lease::BufferLease;
pub use buffer_list::{BufferList, BufferListIter};
pub use buffer_pool_options::{BufferPoolOptions, BufferPoolOptionsError};
pub use buffer_slice::BufferSlice;
pub use io_buf::IoBuf;
pub use io_buf_mut::IoBufMut;
pub use io_buf_sequence::IoBufSequence;
pub use io_buf_sequence_mut::IoBufSequenceMut;
pub use owned_buffer::OwnedBuffer;
pub use provider::{Heap, Layer, Provider};
pub use receive_buffer::ReceiveBuffer;
pub use reserve::Reserve;
pub use shared_buffer::SharedBuffer;
pub use shared_lease::SharedLease;
pub use slot_pool::SlotPool;
pub use storage::Class;
pub use stream_buffer::StreamBuffer;

/// Compiles and runs the readme examples as doctests.
#[cfg(doctest)]
#[doc = include_str!("../readme.md")]
pub struct ReadmeDoctests;
