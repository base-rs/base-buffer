// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

/// A description of the room the layers below need around a payload, and of
/// the largest payload one segment carries in one descriptor; it holds no
/// storage. A transport, a driver or a protocol layer declares it, so that
/// the layers above produce their payload in a segment with room for every
/// header and trailer below, written in place.
///
/// ```rust
/// use base_buffer::Reservation;
///
/// // A device's header before every frame of at most 1514 bytes, and TLS's
/// // record header and tag around at most 16 KiB of plaintext.
/// let device = Reservation { headroom: 12, tailroom: 0, payload_size_limit: 1514 };
/// let tls = device.above(5, 17, 16 * 1024);
/// assert_eq!(tls, Reservation { headroom: 17, tailroom: 17, payload_size_limit: 1492 });
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Reservation {
    /// Room before the payload, in bytes.
    pub headroom: usize,
    /// Room after the payload, in bytes.
    pub tailroom: usize,
    /// The largest payload one segment carries, in bytes.
    pub payload_size_limit: usize,
}

impl Reservation {
    /// What a POSIX socket declares: no room, since the kernel hides its
    /// layout, and no limit on a segment's payload.
    pub const NONE: Reservation = Reservation {
        headroom: 0,
        tailroom: 0,
        payload_size_limit: usize::MAX,
    };

    /// The reservation seen above a layer that adds `headroom` and
    /// `tailroom` around at most `payload_size_limit` bytes of payload a
    /// segment: the rooms are summed, and the limit is the smaller of the
    /// layer's and what fits in this reservation's limit with the layer's own
    /// room.
    #[inline]
    pub const fn above(
        self,
        headroom: usize,
        tailroom: usize,
        payload_size_limit: usize,
    ) -> Reservation {
        let room = headroom.saturating_add(tailroom);
        let fits = self.payload_size_limit.saturating_sub(room);
        Reservation {
            headroom: self.headroom.saturating_add(headroom),
            tailroom: self.tailroom.saturating_add(tailroom),
            payload_size_limit: if fits < payload_size_limit {
                fits
            } else {
                payload_size_limit
            },
        }
    }
}

impl Default for Reservation {
    fn default() -> Self {
        Self::NONE
    }
}
