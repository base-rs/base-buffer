// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

//! Buffers for protocols that read and write byte streams through Base
//! scheduler capabilities.
//!
//! - [`StreamBuffer`] is the buffer a reader keeps: one contiguous region with
//!   a cursor, which reads fill and parsers read in place, and from whose
//!   front data that must outlive it leaves as [`SharedBytes`], shared when
//!   large and copied when small. Completion-based reads borrow its spare room
//!   as a [`StreamBufferLoan`].
//! - [`SharedBytes`] are bytes shared without copying, from a stream buffer's
//!   storage, a pool's frozen views, vectors, `Arc`s or static slices.
//! - [`SharedBytesList`] is an ordered list of them, which vectored writes
//!   send in one transfer.
//!
//! The scheduler's primitives, `read_into`, owned reads and its buffer pool,
//! stay simple and unopinionated; when to share and when to copy is this
//! crate's policy. See `design/buffers.md` for the decisions.

#![warn(missing_docs)]

mod block;
mod shared_bytes;
mod shared_bytes_list;
mod stream_buffer;

pub use shared_bytes::SharedBytes;
pub use shared_bytes_list::{SharedBytesList, SharedBytesListIter};
pub use stream_buffer::{StreamBuffer, StreamBufferAppender, StreamBufferLoan};

/// Compiles and runs the readme examples as doctests.
#[cfg(doctest)]
#[doc = include_str!("../readme.md")]
pub struct ReadmeDoctests;
