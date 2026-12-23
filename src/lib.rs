// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

//! Buffers for protocols that read and write byte streams through Base
//! scheduler capabilities.
//!
//! - [`StreamBuffer`] is the buffer a reader keeps: one contiguous region with
//!   a cursor, which reads fill and parsers read in place, and from whose
//!   front data that must outlive it leaves as [`SharedBuffer`], shared when
//!   large and copied when small. Completion-based reads borrow its spare room
//!   as a [`StreamBufferLoan`].
//! - [`SharedBuffer`] is a window of bytes shared without copying, from a
//!   stream buffer's storage, a pool's frozen views, vectors, `Arc`s or
//!   static slices.
//! - [`BufferList`] is an ordered list of segments a writer fills and a
//!   vectored write sends in one transfer: shared buffers, and the writer's
//!   own data, written into storage of the list's own, anywhere among them.
//!
//! The scheduler's primitives, `read_into`, owned reads and its buffer pool,
//! stay simple and unopinionated; when to share and when to copy is this
//! crate's policy. See `design/buffers.md` for the decisions.

#![warn(missing_docs)]

mod block;
mod buffer_list;
mod shared_buffer;
mod stream_buffer;

pub use buffer_list::{BufferList, BufferListIter};
pub use shared_buffer::SharedBuffer;
pub use stream_buffer::{StreamBuffer, StreamBufferLoan};

/// Compiles and runs the readme examples as doctests.
#[cfg(doctest)]
#[doc = include_str!("../readme.md")]
pub struct ReadmeDoctests;
