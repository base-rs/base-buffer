// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

use crate::{IoBufSequence, Provider};
use crate::{SharedBuffer, StreamBuffer};
use alloc::{boxed::Box, collections::VecDeque, vec::Vec};
use core::ops::Range;
#[cfg(feature = "std")]
use std::io::IoSlice;

// Given data of at most this many bytes is copied into the own storage: a
// segment of its own, with its handle in the list, dropped after the write
// and written as a slice of its own, costs more than copying it.
const COPIED_GIVEN: usize = 1024;

// The entries after the first shared segment an emptied list keeps room for
// at least.
const KEPT: usize = 8;

// A queue's memory past twice `KEPT` is returned, as a stream buffer's grown
// storage is, once `SHRINK_AFTER` emptyings in a row needed no more than half
// of it, and whenever the queue empties when it is larger than `KEPT_LIMIT`.
// Unit tests in this crate see the stream buffer's smaller test limit, 64
// KiB, a queue of 1,024 entries; the integration tests see 4 MiB.
use crate::stream_buffer::{KEPT_LIMIT, SHRINK_AFTER};

/// An ordered list of segments a writer fills and a consumer sends: shared
/// segments, given without a copy as [`SharedBuffer`]s, and the writer's own
/// data, copied or read into storage of the list's own, a [`StreamBuffer`],
/// anywhere in the order. A frame's header written before a shared payload,
/// a chunk's size line and its closing line around one, or a trailer after
/// one stays where it is written, as a range of the own storage, so keeping
/// the order costs no allocation, no count and no copy.
///
/// Small given data is copied after the data instead, with
/// [`give`](Self::give), since a segment of its own costs more to keep and to
/// write than the copy, and small pieces given one after another then gather
/// in one region; [`push`](Self::push) gives a segment without a copy
/// whatever its size. A writer that learns a header's content only after
/// writing what follows it, as a frame's length, holds room for it with
/// [`hold`](Self::hold) and writes it in place later with
/// [`held_mut`](Self::held_mut).
///
/// A consumer takes the data a segment at a time, with
/// [`front`](Self::front) and [`advance`](Self::advance), sends every segment
/// at once from [`segments`](Self::segments) or `fill_io_slices`, or keeps
/// data beyond the list's next use with [`take_front`](Self::take_front). The
/// owner keeps the list across reads and messages, and clears it before
/// reusing it.
///
/// ```rust
/// use base_buffer::{BufferList, SharedBuffer};
///
/// let mut list = BufferList::new();
/// list.extend(b"head");
/// list.give(SharedBuffer::from_static(&[1; 4096]));
/// list.extend(b"tail");
/// assert_eq!(list.segments().map(<[u8]>::len).collect::<Vec<_>>(), [4, 4096, 4]);
/// assert_eq!(list.front(), Some(&b"head"[..]));
/// list.advance(4 + 4096);
/// assert_eq!(list.front(), Some(&b"tail"[..]));
/// // A small piece is copied after the own data.
/// list.give(SharedBuffer::from_static(b" more"));
/// assert_eq!(list.front(), Some(&b"tail more"[..]));
/// ```
#[derive(Default)]
pub struct BufferList {
    own: StreamBuffer,
    // The first shared segment, `None` only when no shared data is held;
    // the own data's first `front` bytes come before it.
    first: Option<SharedBuffer>,
    front: usize,
    // The length of all the shared segments.
    shared: usize,
    // What comes after the first shared segment, but for the own data after
    // the last shared segment; empty when nothing does.
    rest: Option<Box<Rest>>,
    // The own data removed from its front since the list was made, wrapping,
    // so that a `Held` position less this is where its bytes lie in the own
    // data.
    consumed: usize,
}

/// Bytes of a [`BufferList`]'s own data that [`hold`](BufferList::hold)
/// reserved, to be written in place with
/// [`held_mut`](BufferList::held_mut) once their content is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Held {
    // Where the bytes start, counted from the list's first own byte.
    position: usize,
    size: usize,
}

impl Held {
    /// The number of bytes held.
    #[inline]
    pub fn size(&self) -> usize {
        self.size
    }
}

// The segments after the first shared one, in order: shared segments, and
// ranges of the own data, by length, since the own data is written in order
// and consumed from its front, so its ranges follow each other in it. The own
// data after the last of them comes after the last shared segment. No entry
// is empty, and a range of own data is always followed by a shared segment.
#[derive(Default)]
struct Rest {
    entries: VecDeque<Entry>,
    // The length of the own data in `entries`.
    own: usize,
    // The own data between removed from its front since its ranges were
    // last all removed, so that a range starting at `start` lies at `start -
    // consumed` in the own data between, and any segment is found without
    // walking the queue.
    consumed: usize,
    // The most entries held since the queue last emptied.
    used: usize,
    // The emptyings in a row that needed no more than half the queue's room,
    // and the most entries any of them held.
    idle: u8,
    peak: usize,
}

#[cold]
#[inline(never)]
fn drop_empty(data: SharedBuffer) {
    drop(data);
}

impl Rest {
    // Drop every entry, out of line, so that dropping a list's first segment
    // stays small enough to inline where the list is cleared.
    #[inline(never)]
    fn empty(&mut self) {
        self.entries.clear();
        self.own = 0;
        self.consumed = 0;
        self.keep_room();
    }

    // As the queue empties, keep its memory while it keeps being needed. Past
    // `KEPT_LIMIT` it returns to `KEPT` at once, however much that emptying
    // held. Otherwise an emptying that held more than half of it, or a queue
    // of no more than twice `KEPT`, keeps it all, and after `SHRINK_AFTER`
    // emptyings in a row that held no more than half of it, it returns to the
    // most entries any of them held, and at least `KEPT`. A list batching the
    // same number of messages each round, written out at once or in parts, so
    // allocates nothing once warm, nor one whose batches vary while one
    // needing more than half the room comes at least every `SHRINK_AFTER`
    // emptyings; one that held many once gives them back after that many
    // smaller emptyings. Counted by emptying, not by round: a round that adds
    // to the list after its queue emptied empties it twice. Called only as the
    // queue goes from holding entries to holding none.
    #[cold]
    fn keep_room(&mut self) {
        let used = core::mem::take(&mut self.used);
        let capacity = self.entries.capacity();
        if capacity.saturating_mul(size_of::<Entry>()) > KEPT_LIMIT {
            self.entries.shrink_to(KEPT);
            self.idle = 0;
            self.peak = 0;
            return;
        }
        if capacity <= 2 * KEPT || 2 * used > capacity {
            self.idle = 0;
            self.peak = 0;
            return;
        }
        self.idle += 1;
        self.peak = self.peak.max(used);
        if self.idle >= SHRINK_AFTER {
            self.entries.shrink_to(self.peak.max(KEPT));
            self.idle = 0;
            self.peak = 0;
        }
    }
}

enum Entry {
    Shared(SharedBuffer),
    // A range of the own data between: where it starts, counted as the
    // queue's `consumed` is, and its length.
    Own { start: usize, length: usize },
}

impl BufferList {
    /// An empty list, reading 16 KiB at a time into its own storage, which
    /// it allocates at its first use.
    #[inline]
    pub const fn new() -> Self {
        Self::with_own(StreamBuffer::new())
    }

    /// An empty list whose own storage reads `read_size` bytes at a time.
    ///
    /// # Panics
    ///
    /// When `read_size` is 0.
    #[inline]
    pub const fn with_read_size(read_size: usize) -> Self {
        Self::with_own(StreamBuffer::with_read_size(read_size))
    }

    const fn with_own(own: StreamBuffer) -> Self {
        Self {
            own,
            first: None,
            front: 0,
            shared: 0,
            rest: None,
            consumed: 0,
        }
    }

    /// Take the own storage from `provider` when it has a segment free and
    /// large enough, and from the heap otherwise, as
    /// [`StreamBuffer::with_provider`] does.
    pub fn with_provider<P: Provider + Send + Sync + 'static>(mut self, provider: P) -> Self {
        self.own = core::mem::take(&mut self.own).with_provider(provider);
        self
    }

    /// Add data the producer holds after the data, without a copy, as a
    /// segment of its own. Small data, or data no longer than the read size
    /// when that is small, is copied after the own data instead, which costs
    /// less than a segment of its own.
    // Inlined whole: a small piece is copied with no call, and a
    // `SharedBuffer` given is moved no more than once.
    #[inline(always)]
    pub fn give(&mut self, data: impl Into<SharedBuffer>) {
        let data = data.into();
        if self.copies(data.len()) {
            self.own.extend(&data);
        } else {
            self.push_shared(data);
        }
    }

    /// Give the bytes of `data` in `range`, as [`give`](Self::give) does,
    /// copying a small part from where it is, so that a holder of chunks
    /// gives them without a handle of their own unless one is kept.
    ///
    /// # Panics
    ///
    /// When `range` is not within `data`.
    #[inline]
    pub fn give_part(&mut self, data: &SharedBuffer, range: Range<usize>) {
        if self.copies(range.len()) {
            self.own.extend(&data[range]);
        } else if range == (0..data.len()) {
            self.push_shared(data.clone());
        } else {
            self.push_shared(data.range(range));
        }
    }

    /// Add `data` after the data as a segment of its own, without a copy,
    /// whatever its length, such as an [`OwnedBuffer`](crate::OwnedBuffer)
    /// framed in place; empty data is not kept.
    #[inline]
    pub fn push(&mut self, data: impl Into<SharedBuffer>) {
        self.push_buffer(data.into());
    }

    // Converted apart, so that pushing a `SharedBuffer` moves it no more
    // than once; empty data is dropped out of line, so that pushing stays
    // small enough to inline.
    #[inline]
    fn push_buffer(&mut self, data: SharedBuffer) {
        if data.is_empty() {
            drop_empty(data);
        } else {
            self.push_shared(data);
        }
    }

    // Whether given data of `length` bytes is copied into the own storage.
    #[inline]
    fn copies(&self, length: usize) -> bool {
        // Two tests, so that a large piece is shared after one.
        length <= COPIED_GIVEN && length <= self.own.read_size()
    }

    // Add `data`, not empty, after the data: the own data before it stays
    // where it is, before it.
    #[inline]
    fn push_shared(&mut self, data: SharedBuffer) {
        self.shared += data.len();
        if self.first.is_none() {
            self.front = self.own.len();
            self.first = Some(data);
        } else {
            self.push_rest(data);
        }
    }

    // Add `data` after the first shared segment, and after the own data
    // written since the last shared segment, which becomes a range of its
    // own before it.
    #[inline(never)]
    fn push_rest(&mut self, data: SharedBuffer) {
        let rest = self.rest.get_or_insert_with(Box::default);
        let after = self.own.len() - self.front - rest.own;
        if after != 0 {
            rest.entries.push_back(Entry::Own {
                start: rest.consumed + rest.own,
                length: after,
            });
            rest.own += after;
        }
        rest.entries.push_back(Entry::Shared(data));
        rest.used = rest.used.max(rest.entries.len());
    }

    /// Copy `bytes` after the data, into the own storage.
    #[inline]
    pub fn extend(&mut self, bytes: &[u8]) {
        self.own.extend(bytes);
    }

    /// Add `size` zeroed bytes of own data after the data, and return where
    /// they are, for a header whose content is known only once what follows
    /// it is written, such as a frame's length: write it in place with
    /// [`held_mut`](Self::held_mut). Data given or read after it follows it,
    /// in order. A held header nothing followed is removed with
    /// [`truncate`](Self::truncate).
    ///
    /// ```rust
    /// use base_buffer::{BufferList, SharedBuffer};
    ///
    /// let mut list = BufferList::new();
    /// let header = list.hold(2);
    /// let before = list.len();
    /// list.give(SharedBuffer::from_static(&[7; 4096]));
    /// let length = (list.len() - before) as u16;
    /// list.held_mut(header).copy_from_slice(&length.to_be_bytes());
    /// assert_eq!(list.front(), Some(&[0x10, 0x00][..]));
    /// ```
    #[inline]
    pub fn hold(&mut self, size: usize) -> Held {
        let position = self.consumed.wrapping_add(self.own.len());
        self.own.extend_zeroed(size);
        Held { position, size }
    }

    /// The bytes `held` reserved, writable in place, wherever they now lie in
    /// the order, before, between or after shared segments.
    ///
    /// Bytes [`truncate`](Self::truncate) dropped are found again once own
    /// data is written in their place, as that data.
    ///
    /// # Panics
    ///
    /// When they are no longer own data of this list: consumed, dropped, or
    /// moved out by [`own_mut`](Self::own_mut) or
    /// [`make_contiguous`](Self::make_contiguous). A [`Held`] does not know
    /// its list: used with another, it reaches that list's own data at the
    /// same place.
    #[inline]
    pub fn held_mut(&mut self, held: Held) -> &mut [u8] {
        let start = held.position.wrapping_sub(self.consumed);
        assert!(
            start <= self.own.len() && held.size <= self.own.len() - start,
            "held bytes no longer in the list's own data"
        );
        &mut self.own.data_mut()[start..start + held.size]
    }

    /// The own storage's room after the data, at most `limit` bytes, for a
    /// read from a source or a producer to fill; mark what it wrote with
    /// [`filled`](Self::filled).
    #[inline]
    pub fn spare_up_to(&mut self, limit: usize) -> &mut [u8] {
        self.own.spare_up_to(limit)
    }

    /// Mark the first `n` bytes of the room as data.
    ///
    /// # Panics
    ///
    /// When `n` is longer than the room offered.
    #[inline]
    pub fn filled(&mut self, n: usize) {
        self.own.filled(n);
    }

    /// The own storage, for reads that lend its room or read through a
    /// closure; its data comes after every shared segment, any own data
    /// before or between them moving into the list as segments of their own
    /// first, shared or copied as [`StreamBuffer::take_front`] decides, and
    /// bytes held among them no longer found. Only
    /// add data through it: its `advance`, `take_front`, `truncate`,
    /// `data_mut` or `clear` would consume or change data from the middle of
    /// the list while shared data precedes it, and held bytes would no longer
    /// be found, so consume through the list's own methods.
    #[inline]
    pub fn own_mut(&mut self) -> &mut StreamBuffer {
        if self.front != 0 || self.rest.as_ref().is_some_and(|rest| rest.own != 0) {
            self.settle();
        }
        &mut self.own
    }

    // Move the own data before or between shared segments into the list,
    // in order, so that all the own data comes after them, in place in the
    // queue, which keeps its room.
    #[cold]
    fn settle(&mut self) {
        let front = (self.front != 0).then(|| self.own.take_front(self.front));
        self.consumed = self.consumed.wrapping_add(self.front);
        let rest = self.rest.get_or_insert_with(Box::default);
        for entry in &mut rest.entries {
            if let Entry::Own { length, .. } = *entry {
                let piece = self.own.take_front(length);
                self.consumed = self.consumed.wrapping_add(length);
                self.shared += piece.len();
                *entry = Entry::Shared(piece);
            }
        }
        rest.own = 0;
        rest.consumed = 0;
        if let Some(front) = front {
            self.shared += front.len();
            let first = self
                .first
                .replace(front)
                .expect("shared data after own data");
            rest.entries.push_front(Entry::Shared(first));
            rest.used = rest.used.max(rest.entries.len());
        }
        self.front = 0;
    }

    /// The length of the data.
    #[inline]
    pub fn len(&self) -> usize {
        self.shared + self.own.len()
    }

    /// Whether there is no data.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.shared == 0 && self.own.is_empty()
    }

    /// The front segment of the data, as [`segments`](Self::segments) gives
    /// it first: the own data before the first shared segment, the first
    /// shared segment, or the own data; `None` when there is no data.
    #[inline]
    pub fn front(&self) -> Option<&[u8]> {
        match &self.first {
            None => {
                let own = self.own.data();
                (!own.is_empty()).then_some(own)
            }
            Some(first) if self.front == 0 => Some(first),
            Some(_) => Some(&self.own.data()[..self.front]),
        }
    }

    /// All the data as one contiguous slice, mutable: the own data in place,
    /// after copying the shared segments into the own storage among it, as
    /// `VecDeque::make_contiguous` makes its elements one slice. The own
    /// storage keeps its provider and grows as reads would, and returns grown
    /// storage to the read size once it is no longer needed. Held bytes are
    /// found afterwards only when all the own data came before the shared
    /// segments.
    pub fn make_contiguous(&mut self) -> &mut [u8] {
        if self.first.is_some() {
            self.gather();
        }
        self.own.data_mut()
    }

    // Copy the shared segments into the own storage, in order among the own
    // data, which stays in place when all of it comes before them.
    #[cold]
    fn gather(&mut self) {
        let first = self.first.take().expect("shared data to gather");
        let entries = self
            .rest
            .as_mut()
            .map(|rest| {
                rest.own = 0;
                rest.consumed = 0;
                core::mem::take(&mut rest.entries)
            })
            .unwrap_or_default();
        let front = core::mem::take(&mut self.front);
        self.shared = 0;
        // The own data after the front, copied aside, unless there is none.
        let (own, mut at) = if front == self.own.len() {
            (Vec::new(), 0)
        } else {
            let own = self.own.data().to_vec();
            self.own.advance(own.len());
            self.consumed = self.consumed.wrapping_add(own.len());
            self.own.extend(&own[..front]);
            (own, front)
        };
        self.own.extend(&first);
        for entry in &entries {
            match entry {
                Entry::Shared(segment) => self.own.extend(segment),
                Entry::Own { length, .. } => {
                    self.own.extend(&own[at..at + length]);
                    at += length;
                }
            }
        }
        self.own.extend(&own[at..]);
        if let Some(rest) = &mut self.rest {
            let emptied = !entries.is_empty();
            rest.entries = entries;
            rest.entries.clear();
            if emptied {
                rest.keep_room();
            }
        }
    }

    /// The segments, in order: the own data before the first shared segment,
    /// the shared segments with the ranges of own data between them, then the
    /// own data after the last; none is empty. A writer sends them in one
    /// vectored write, then advances past what was accepted. The iterator
    /// knows its length: `segments().len()` counts them.
    #[inline]
    pub fn segments(&self) -> BufferListIter<'_> {
        let own = self.own.data();
        let Some(first) = &self.first else {
            return BufferListIter {
                front: None,
                first: None,
                entries: None,
                between: &[],
                after: (!own.is_empty()).then_some(own),
            };
        };
        let (front, own) = own.split_at(self.front);
        let rest = self.rest.as_deref().filter(|rest| !rest.entries.is_empty());
        let (between, after) = own.split_at(rest.map_or(0, |rest| rest.own));
        BufferListIter {
            front: (!front.is_empty()).then_some(front),
            first: Some(first),
            entries: rest.map(|rest| rest.entries.iter()),
            between,
            after: (!after.is_empty()).then_some(after),
        }
    }

    // The segment at `index`, as `segments` gives them, without walking the
    // segments before it; `None` past the last.
    fn segment(&self, mut index: usize) -> Option<&[u8]> {
        let own = self.own.data();
        let Some(first) = &self.first else {
            return (index == 0 && !own.is_empty()).then_some(own);
        };
        if self.front != 0 {
            if index == 0 {
                return Some(&own[..self.front]);
            }
            index -= 1;
        }
        if index == 0 {
            return Some(first);
        }
        index -= 1;
        let mut between = 0;
        if let Some(rest) = self.rest.as_deref() {
            if let Some(entry) = rest.entries.get(index) {
                return Some(match entry {
                    Entry::Shared(segment) => segment,
                    Entry::Own { start, length } => {
                        let at = self.front + start - rest.consumed;
                        &own[at..at + length]
                    }
                });
            }
            index -= rest.entries.len();
            between = rest.own;
        }
        let after = &own[self.front + between..];
        (index == 0 && !after.is_empty()).then_some(after)
    }

    /// Fill `slices` with the segments, in order, for a borrowed vectored
    /// write, returning how many it filled: all of them, or as many as fit.
    /// Only with the `std` feature, which has `IoSlice`.
    #[cfg(feature = "std")]
    pub fn fill_io_slices<'a>(&'a self, slices: &mut [IoSlice<'a>]) -> usize {
        let mut filled = 0;
        for (slice, segment) in slices.iter_mut().zip(self.segments()) {
            *slice = IoSlice::new(segment);
            filled += 1;
        }
        filled
    }

    /// Drop `n` bytes from the front of the data, across segments, as a
    /// write that accepted them.
    ///
    /// # Panics
    ///
    /// When `n` is longer than the data.
    #[inline]
    pub fn advance(&mut self, n: usize) {
        if self.first.is_none() {
            self.advance_own(n);
        } else {
            self.advance_shared(n);
        }
    }

    // Drop `n` bytes from the own data's front.
    #[inline]
    fn advance_own(&mut self, n: usize) {
        self.own.advance(n);
        self.consumed = self.consumed.wrapping_add(n);
    }

    // Advance across shared segments.
    fn advance_shared(&mut self, mut n: usize) {
        assert!(n <= self.len(), "advancing past the data");
        if n == self.len() {
            // All of it, as a write that took everything does.
            self.advance_own(self.own.len());
            self.drop_shared();
            return;
        }
        while n > 0 {
            if self.front != 0 {
                let from_front = n.min(self.front);
                self.advance_own(from_front);
                self.front -= from_front;
                n -= from_front;
                continue;
            }
            let Some(first) = &mut self.first else {
                self.advance_own(n);
                return;
            };
            if n < first.len() {
                first.advance(n);
                self.shared -= n;
                return;
            }
            n -= first.len();
            self.shared -= first.len();
            self.next_shared();
        }
    }

    // The next shared segment takes the first's place, with the own data
    // before it, or none does.
    #[inline]
    fn next_shared(&mut self) {
        crate::shared_buffer::clear(&mut self.first);
        let Some(rest) = &mut self.rest else {
            return;
        };
        if rest.entries.is_empty() {
            return;
        }
        match rest.entries.pop_front() {
            Some(Entry::Own { length, .. }) => {
                self.front = length;
                rest.own -= length;
                rest.consumed += length;
                match rest.entries.pop_front() {
                    Some(Entry::Shared(next)) => self.first = Some(next),
                    _ => unreachable!("own data followed by a shared segment"),
                }
            }
            Some(Entry::Shared(next)) => self.first = Some(next),
            None => unreachable!("a queue found not empty"),
        }
        // The queue emptied as the list was consumed.
        if rest.entries.is_empty() {
            rest.keep_room();
        }
    }

    // Drop every shared segment, keeping the queue's memory as `keep_room`
    // decides. Inlined whole, as small as dropping the first segment is, so
    // that clearing a list calls nothing for one segment.
    #[inline(always)]
    fn drop_shared(&mut self) {
        crate::shared_buffer::clear(&mut self.first);
        self.front = 0;
        self.shared = 0;
        if let Some(rest) = &mut self.rest
            && !rest.entries.is_empty()
        {
            rest.empty();
        }
    }

    /// Take up to `limit` bytes from the front of the data, to keep beyond
    /// the list's next use: a shared segment, split when longer, shared
    /// unless it is a small part of a large storage, when it is copied into a
    /// block of its own, so that a piece kept alive keeps at most about twice
    /// its length of storage; or the own data's front, shared or copied as
    /// [`StreamBuffer::take_front`] decides. `None` when the list is empty or
    /// `limit` is 0.
    #[inline]
    pub fn take_front(&mut self, limit: usize) -> Option<SharedBuffer> {
        if limit == 0 {
            return None;
        }
        if self.first.is_none() || self.front != 0 {
            let piece = self.own.take_front(limit.min(match self.first {
                None => usize::MAX,
                Some(_) => self.front,
            }));
            self.consumed = self.consumed.wrapping_add(piece.len());
            if self.first.is_some() {
                self.front -= piece.len();
            }
            return (!piece.is_empty()).then_some(piece);
        }
        let first = self.first.as_mut().expect("a shared segment");
        let piece = if first.len() <= limit {
            let piece = self.first.take().expect("a shared segment");
            self.next_shared();
            piece
        } else {
            first.split_to(limit)
        };
        self.shared -= piece.len();
        // Kept by the storage's class, as `keep` keeps it.
        Some(piece.keep())
    }

    /// Drop all the data, keeping the own storage and the queue's memory for
    /// the next use while it keeps being needed, as a stream buffer keeps
    /// grown storage.
    #[inline]
    pub fn clear(&mut self) {
        if self.first.is_some() {
            self.drop_shared();
        }
        self.consumed = self.consumed.wrapping_add(self.own.len());
        self.own.clear();
    }

    /// Keep only the first `length` bytes of the data, across segments,
    /// dropping the rest from the back; no effect when `length` is not
    /// shorter than the data. A writer that held a header and added nothing
    /// after it removes it so.
    #[inline]
    pub fn truncate(&mut self, length: usize) {
        if length >= self.len() {
            return;
        }
        if self.first.is_none() {
            self.own.truncate(length);
        } else {
            self.truncate_shared(self.len() - length);
        }
    }

    // Drop `n` bytes from the back, across shared segments: all of them, or
    // fewer.
    fn truncate_shared(&mut self, mut n: usize) {
        // The own data after the last shared segment.
        let between = self.rest.as_ref().map_or(0, |rest| rest.own);
        let dropped = n.min(self.own.len() - self.front - between);
        self.own.truncate(self.own.len() - dropped);
        n -= dropped;
        if let Some(rest) = &mut self.rest {
            while n > 0
                && let Some(Entry::Shared(last)) = rest.entries.back_mut()
            {
                if n < last.len() {
                    last.truncate(last.len() - n);
                    self.shared -= n;
                    return;
                }
                n -= last.len();
                self.shared -= last.len();
                rest.entries.pop_back();
                // The own data before it now comes after the last shared
                // segment.
                if let Some(&Entry::Own { length, .. }) = rest.entries.back() {
                    rest.entries.pop_back();
                    rest.own -= length;
                    let dropped = n.min(length);
                    self.own.truncate(self.own.len() - dropped);
                    n -= dropped;
                }
                if rest.entries.is_empty() {
                    rest.keep_room();
                }
            }
        }
        if n == 0 {
            return;
        }
        let first = self.first.as_mut().expect("a shared segment");
        if n < first.len() {
            first.truncate(first.len() - n);
            self.shared -= n;
            return;
        }
        n -= first.len();
        crate::shared_buffer::clear(&mut self.first);
        self.shared = 0;
        self.front = 0;
        self.own.truncate(self.own.len() - n);
    }
}

impl From<SharedBuffer> for BufferList {
    /// A list holding `data` without a copy, as its one shared segment,
    /// whatever its length: with nothing to gather it with, copying a small
    /// piece would gain nothing.
    fn from(data: SharedBuffer) -> Self {
        let mut list = Self::new();
        list.push(data);
        list
    }
}

impl From<Vec<u8>> for BufferList {
    /// A list holding `data` without a copy, as its one shared segment.
    fn from(data: Vec<u8>) -> Self {
        Self::from(SharedBuffer::from(data))
    }
}

impl Extend<SharedBuffer> for BufferList {
    /// Add each segment after the data, as [`push`](BufferList::push) does.
    /// The inherent [`extend`](BufferList::extend) copies bytes, so call this
    /// one as `Extend::extend(&mut list, segments)`, or collect segments into
    /// a list with `FromIterator`.
    fn extend<T: IntoIterator<Item = SharedBuffer>>(&mut self, iterator: T) {
        for data in iterator {
            self.push(data);
        }
    }
}

impl FromIterator<SharedBuffer> for BufferList {
    fn from_iter<T: IntoIterator<Item = SharedBuffer>>(iterator: T) -> Self {
        let mut list = Self::new();
        Extend::extend(&mut list, iterator);
        list
    }
}

impl<'a> IntoIterator for &'a BufferList {
    type Item = &'a [u8];
    type IntoIter = BufferListIter<'a>;
    fn into_iter(self) -> Self::IntoIter {
        self.segments()
    }
}

// A list handed to an owned operation is itself the owner of its own data's
// ranges, with no count a range, as the buffer model's step 3 decided;
// `buffer(index)` finds any segment without walking the list, so preparing
// every segment's vector walks it once.
// SAFETY: each segment is a `SharedBuffer`, whose bytes stay where they are
// while it is held, whatever moves, or a range of the own storage, a heap
// block, pool slot, vector or loan whose bytes stay where they are when the
// list moves; the list changes its segments only through `&mut self`, which
// an operation owning it excludes.
unsafe impl IoBufSequence for BufferList {
    fn buffer_count(&self) -> usize {
        self.segments().len()
    }

    fn buffer(&self, index: usize) -> &[u8] {
        self.segment(index).expect("a segment")
    }
}

impl core::fmt::Debug for BufferList {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.debug_list().entries(self.segments()).finish()
    }
}

/// The segments of a [`BufferList`], in order, from
/// [`segments`](BufferList::segments).
#[derive(Clone, Debug)]
pub struct BufferListIter<'a> {
    // Each part `None` once taken, so that a list of own data alone, as
    // small messages leave it, never walks a queue.
    front: Option<&'a [u8]>,
    first: Option<&'a SharedBuffer>,
    entries: Option<alloc::collections::vec_deque::Iter<'a, Entry>>,
    // The own data the entries' ranges are, in order, from both ends.
    between: &'a [u8],
    after: Option<&'a [u8]>,
}

impl core::fmt::Debug for Entry {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Shared(segment) => segment.fmt(formatter),
            Self::Own { length, .. } => write!(formatter, "Own({length})"),
        }
    }
}

impl<'a> BufferListIter<'a> {
    // A segment from an entry, taking an own range from the front of the
    // own data between, or from its back.
    #[inline]
    fn segment(&mut self, entry: &'a Entry, back: bool) -> &'a [u8] {
        match entry {
            Entry::Shared(segment) => segment,
            Entry::Own { length, .. } if back => {
                let (rest, range) = self.between.split_at(self.between.len() - length);
                self.between = rest;
                range
            }
            Entry::Own { length, .. } => {
                let (range, rest) = self.between.split_at(*length);
                self.between = rest;
                range
            }
        }
    }
}

impl<'a> Iterator for BufferListIter<'a> {
    type Item = &'a [u8];

    #[inline]
    fn next(&mut self) -> Option<&'a [u8]> {
        if let Some(front) = self.front.take() {
            return Some(front);
        }
        if let Some(first) = self.first.take() {
            return Some(first);
        }
        if let Some(entries) = &mut self.entries {
            if let Some(entry) = entries.next() {
                return Some(self.segment(entry, false));
            }
            self.entries = None;
        }
        self.after.take()
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let length = usize::from(self.front.is_some())
            + usize::from(self.first.is_some())
            + self.entries.as_ref().map_or(0, ExactSizeIterator::len)
            + usize::from(self.after.is_some());
        (length, Some(length))
    }
}

impl DoubleEndedIterator for BufferListIter<'_> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        if let Some(after) = self.after.take() {
            return Some(after);
        }
        if let Some(entries) = &mut self.entries {
            if let Some(entry) = entries.next_back() {
                return Some(self.segment(entry, true));
            }
            self.entries = None;
        }
        if let Some(first) = self.first.take() {
            return Some(first);
        }
        self.front.take()
    }
}

impl ExactSizeIterator for BufferListIter<'_> {}

impl core::iter::FusedIterator for BufferListIter<'_> {}
