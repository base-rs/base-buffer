// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

use crate::{OwnedBuffer, Reservation, SlotPool};

/// A source of segments: the heap, a [`SlotPool`] or a pool built over one,
/// such as base-scheduler's `HeapBufferPool`, and in time io_uring's
/// registered buffers and a driver's. It declares the room the layers below
/// it need, and hands out segments with that room reserved.
///
/// A [`StreamBuffer`](crate::StreamBuffer) or
/// [`BufferList`](crate::BufferList) given a provider takes its storage from
/// it when it has a segment free and large enough, and from the heap
/// otherwise.
pub trait Provider {
    /// A description of the room the layers below need around a payload,
    /// none by default; it holds no storage.
    #[inline]
    fn reservation(&self) -> Reservation {
        Reservation::NONE
    }

    /// A segment for `payload` bytes: an empty window after
    /// `reservation().headroom` bytes of headroom, with room for the payload
    /// and `reservation().tailroom` after it, or `None` when the provider has none
    /// free or none so large.
    ///
    /// A piece of a segment kept beyond its reader's use, as
    /// [`SharedBuffer::keep`](crate::SharedBuffer::keep) and
    /// [`StreamBuffer::take_front`](crate::StreamBuffer::take_front) keep one,
    /// is judged by the segment's window: a provider that hands out windows
    /// of a larger allocation should know that a kept piece may keep all of
    /// that allocation alive, not only its window.
    fn allocate(&self, payload: usize) -> Option<OwnedBuffer>;

    /// The pool whose slots the provider hands out, if it is one, so that a
    /// stream buffer takes them without a call through the provider.
    #[doc(hidden)]
    #[inline]
    fn slot_pool(&self) -> Option<&SlotPool> {
        None
    }
}

impl<P: Provider + ?Sized> Provider for &P {
    #[inline]
    fn reservation(&self) -> Reservation {
        (**self).reservation()
    }

    #[inline]
    fn allocate(&self, payload: usize) -> Option<OwnedBuffer> {
        (**self).allocate(payload)
    }

    #[inline]
    fn slot_pool(&self) -> Option<&SlotPool> {
        (**self).slot_pool()
    }
}

impl Provider for SlotPool {
    /// A free slot, when the payload fits in one, its window empty at the
    /// slot's start; `None` without waiting otherwise.
    #[inline]
    fn allocate(&self, payload: usize) -> Option<OwnedBuffer> {
        if payload > self.buffer_size() {
            return None;
        }
        let mut buffer = self.try_acquire()?;
        buffer.truncate(0);
        Some(buffer)
    }

    #[inline]
    fn slot_pool(&self) -> Option<&SlotPool> {
        Some(self)
    }
}

/// The heap as a provider: every segment a heap block of its own, zeroed,
/// with no room declared.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Heap;

impl Provider for Heap {
    #[inline]
    fn allocate(&self, payload: usize) -> Option<OwnedBuffer> {
        Some(OwnedBuffer::with_capacity(payload))
    }
}

/// A provider for the layer above another, adding the layer's own room to
/// the room the provider below declares: a protocol layer composes it once a
/// connection, and allocates every outgoing payload from it, so that each
/// layer below frames it in place.
///
/// ```rust
/// use base_buffer::{Heap, Layer, Provider};
///
/// // TLS over the heap, then a WebSocket frame header of up to 10 bytes.
/// let tls = Layer::new(Heap, 5, 17, 16 * 1024);
/// let websocket = Layer::new(&tls, 10, 0, usize::MAX);
/// let mut frame = websocket.allocate(5).unwrap();
/// assert_eq!(frame.headroom(), 15);
/// frame.tail_mut()[..5].copy_from_slice(b"hello");
/// frame.filled(5);
/// frame.prepend(2).unwrap().copy_from_slice(&[0x81, 5]);
/// frame.prepend(5).unwrap().copy_from_slice(&[23, 3, 3, 0, 23]);
/// assert!(frame.append(17).is_some());
/// assert_eq!(frame.len(), 5 + 2 + 5 + 17);
/// ```
#[derive(Clone, Debug)]
pub struct Layer<P> {
    below: P,
    headroom: usize,
    tailroom: usize,
    payload_size_limit: usize,
}

impl<P: Provider> Layer<P> {
    /// The layer adding `headroom` and `tailroom` around at most
    /// `payload_size_limit` bytes of payload a segment, over `below`.
    pub fn new(below: P, headroom: usize, tailroom: usize, payload_size_limit: usize) -> Self {
        Self {
            below,
            headroom,
            tailroom,
            payload_size_limit,
        }
    }
}

impl<P: Provider> Provider for Layer<P> {
    #[inline]
    fn reservation(&self) -> Reservation {
        self.below
            .reservation()
            .above(self.headroom, self.tailroom, self.payload_size_limit)
    }

    /// A segment from the provider below for the payload and this layer's
    /// room, whose window is moved on past this layer's headroom; `None` for
    /// a payload past the
    /// [`payload_size_limit`](Reservation::payload_size_limit) the layer
    /// declares, which one of its segments cannot carry, or when the
    /// provider below has no segment with the room.
    #[inline]
    fn allocate(&self, payload: usize) -> Option<OwnedBuffer> {
        if payload > self.reservation().payload_size_limit {
            return None;
        }
        // The limit is at most what is left after the room, so a payload
        // within it fits beside the room, when the room itself fits.
        let size = self.headroom.checked_add(self.tailroom)? + payload;
        let mut buffer = self.below.allocate(size)?;
        if buffer.tailroom < size {
            return None;
        }
        buffer.filled(self.headroom);
        buffer.advance(self.headroom);
        Some(buffer)
    }
}
