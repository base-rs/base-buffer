// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

use crate::SharedBytes;
use base_scheduler::IoBufSequence;
use std::{collections::VecDeque, io::IoSlice};

/// An ordered list of [`SharedBytes`], owned and growable, as an I/O vector
/// is: data from several places queued to be sent in order, a forwarded body's
/// segments, or a message's pieces, without copying them together.
///
/// It sends itself with an owned vectored write, as an [`IoBufSequence`], or
/// fills [`IoSlice`]s for a borrowed one with
/// [`fill_io_slices`](Self::fill_io_slices); [`advance`](Self::advance) then drops what
/// a write accepted, across segments. [`take_front`](Self::take_front) takes
/// data out from the front, sharing it, or copying a small part of a large
/// heap block or pool slot, so that a piece kept alive keeps at most about
/// twice its length of storage.
///
/// ```rust
/// use base_buffer::{SharedBytes, SharedBytesList};
///
/// let mut list = SharedBytesList::new();
/// list.push(SharedBytes::from_static(b"hello, "));
/// list.push(SharedBytes::from(b"world".to_vec()));
/// assert_eq!(list.len(), 12);
/// list.advance(7);
/// assert_eq!(list.take_front(usize::MAX).unwrap(), b"world");
/// assert!(list.is_empty());
/// ```
///
/// The first segment is kept inline and only later ones in a queue, so a
/// list holding one segment, as a body's single chunk does, never touches
/// the queue.
#[derive(Clone, Default)]
pub struct SharedBytesList {
    // The first segment, `None` only when the list is empty; then the rest,
    // in order. None is empty.
    first: Option<SharedBytes>,
    rest: VecDeque<SharedBytes>,
    // The length of all of them.
    length: usize,
}

impl SharedBytesList {
    /// An empty list, which allocates when a second segment is added.
    pub const fn new() -> Self {
        Self {
            first: None,
            rest: VecDeque::new(),
            length: 0,
        }
    }

    /// Add `bytes` at the end; empty bytes are not kept.
    #[inline]
    pub fn push(&mut self, bytes: SharedBytes) {
        if !bytes.is_empty() {
            self.length += bytes.len();
            if self.first.is_none() {
                self.first = Some(bytes);
            } else {
                self.rest.push_back(bytes);
            }
        }
    }

    /// The length of all the segments.
    #[inline]
    pub fn len(&self) -> usize {
        self.length
    }

    /// Whether the list holds no bytes.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.length == 0
    }

    /// The number of segments, none of them empty.
    #[inline]
    pub fn count(&self) -> usize {
        usize::from(self.first.is_some()) + self.rest.len()
    }

    /// The first segment.
    #[inline]
    pub fn front(&self) -> Option<&SharedBytes> {
        self.first.as_ref()
    }

    /// The segments, in order.
    #[inline]
    pub fn iter(&self) -> SharedBytesListIter<'_> {
        SharedBytesListIter {
            first: self.first.as_ref(),
            rest: self.rest.iter(),
        }
    }

    // Drop the first segment, the next taking its place.
    #[inline]
    fn pop_front(&mut self) -> Option<SharedBytes> {
        let front = self.first.take();
        if !self.rest.is_empty() {
            self.first = self.rest.pop_front();
        }
        front
    }

    /// Fill `slices` with the segments, in order, for a borrowed vectored
    /// write, returning how many it filled: all of them, or as many as fit.
    pub fn fill_io_slices<'a>(&'a self, slices: &mut [IoSlice<'a>]) -> usize {
        let mut filled = 0;
        for (slice, segment) in slices.iter_mut().zip(self.iter()) {
            *slice = IoSlice::new(segment);
            filled += 1;
        }
        filled
    }

    /// Drop `n` bytes from the front, across segments, as a write that
    /// accepted them.
    ///
    /// # Panics
    ///
    /// When `n` is longer than the list.
    #[inline]
    pub fn advance(&mut self, mut n: usize) {
        assert!(n <= self.length, "advancing past the end of the list");
        if n == self.length {
            // All of it, as a write that took everything does, which is
            // usually a segment or two: popping each costs less than the
            // general truncation clearing would.
            self.first = None;
            while self.rest.pop_front().is_some() {}
            self.length = 0;
            return;
        }
        self.length -= n;
        while n > 0 {
            let front = self.first.as_mut().expect("a segment");
            if n < front.len() {
                front.advance(n);
                return;
            }
            n -= front.len();
            self.pop_front();
        }
    }

    /// Take up to `limit` bytes from the front: the first segment, or its
    /// front when it is longer. It is shared without a copy unless it is
    /// part of a heap block or pool slot more than twice its length, when it
    /// is copied into a block of its own, so that a piece kept alive keeps
    /// at most about twice its length of storage. `None` when the list is
    /// empty or `limit` is 0.
    #[inline]
    pub fn take_front(&mut self, limit: usize) -> Option<SharedBytes> {
        if limit == 0 {
            return None;
        }
        let front = self.first.as_mut()?;
        let piece = if front.len() <= limit {
            self.pop_front().expect("a front segment")
        } else {
            front.split_to(limit)
        };
        self.length -= piece.len();
        if piece.is_bounded() {
            Some(piece)
        } else {
            Some(SharedBytes::copy(&piece))
        }
    }

    /// Drop every segment, keeping the list's memory for a few of them.
    #[inline]
    pub fn clear(&mut self) {
        self.first = None;
        self.rest.clear();
        if self.rest.capacity() > KEPT {
            self.rest.shrink_to(KEPT);
        }
        self.length = 0;
    }
}

// The segments a cleared list keeps room for.
const KEPT: usize = 8;

impl Extend<SharedBytes> for SharedBytesList {
    fn extend<T: IntoIterator<Item = SharedBytes>>(&mut self, iterator: T) {
        for bytes in iterator {
            self.push(bytes);
        }
    }
}

impl FromIterator<SharedBytes> for SharedBytesList {
    fn from_iter<T: IntoIterator<Item = SharedBytes>>(iterator: T) -> Self {
        let mut list = Self::new();
        list.extend(iterator);
        list
    }
}

impl<'a> IntoIterator for &'a SharedBytesList {
    type Item = &'a SharedBytes;
    type IntoIter = SharedBytesListIter<'a>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

// SAFETY: each segment is a `SharedBytes`, whose bytes stay where they are
// while it is held, whatever moves; the list changes its segments only
// through `&mut self`, which an operation owning it excludes.
unsafe impl IoBufSequence for SharedBytesList {
    fn buffer_count(&self) -> usize {
        self.count()
    }

    fn buffer(&self, index: usize) -> &[u8] {
        match index {
            0 => self.first.as_ref().expect("a segment"),
            _ => &self.rest[index - 1],
        }
    }
}

impl std::fmt::Debug for SharedBytesList {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_list().entries(self.iter()).finish()
    }
}

/// The segments of a [`SharedBytesList`], in order, from
/// [`iter`](SharedBytesList::iter).
#[derive(Clone, Debug)]
pub struct SharedBytesListIter<'a> {
    first: Option<&'a SharedBytes>,
    rest: std::collections::vec_deque::Iter<'a, SharedBytes>,
}

impl<'a> Iterator for SharedBytesListIter<'a> {
    type Item = &'a SharedBytes;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        self.first.take().or_else(|| self.rest.next())
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let length = usize::from(self.first.is_some()) + self.rest.len();
        (length, Some(length))
    }
}

impl DoubleEndedIterator for SharedBytesListIter<'_> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        self.rest.next_back().or_else(|| self.first.take())
    }
}

impl ExactSizeIterator for SharedBytesListIter<'_> {}

impl std::iter::FusedIterator for SharedBytesListIter<'_> {}
