// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

/// Room the layers below need around a payload, and the largest payload one
/// segment carries in one descriptor: what a transport, a driver or a
/// protocol layer declares, so that the layers above produce their payload in
/// a segment with room for every header and trailer below, written in place.
///
/// ```rust
/// use base_buffer::Reserve;
///
/// // A device's header before every frame of at most 1514 bytes, and TLS's
/// // record header and tag around at most 16 KiB of plaintext.
/// let device = Reserve { headroom: 12, tailroom: 0, unit: 1514 };
/// let tls = device.above(5, 17, 16 * 1024);
/// assert_eq!(tls, Reserve { headroom: 17, tailroom: 17, unit: 1492 });
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Reserve {
    /// Room before the payload.
    pub headroom: usize,
    /// Room after the payload.
    pub tailroom: usize,
    /// The largest payload one segment carries.
    pub unit: usize,
}

impl Reserve {
    /// What a POSIX socket declares: no room, since the kernel hides its
    /// layout, and no limit on a segment's payload.
    pub const NONE: Reserve = Reserve {
        headroom: 0,
        tailroom: 0,
        unit: usize::MAX,
    };

    /// The reserve seen above a layer that adds `headroom` and `tailroom`
    /// around at most `unit` bytes of payload a unit: the rooms are summed,
    /// and the unit is the smaller of the layer's and what fits in this
    /// reserve's unit with the layer's own room.
    #[inline]
    pub const fn above(self, headroom: usize, tailroom: usize, unit: usize) -> Reserve {
        let room = headroom.saturating_add(tailroom);
        let fits = self.unit.saturating_sub(room);
        Reserve {
            headroom: self.headroom.saturating_add(headroom),
            tailroom: self.tailroom.saturating_add(tailroom),
            unit: if fits < unit { fits } else { unit },
        }
    }
}

impl Default for Reserve {
    fn default() -> Self {
        Self::NONE
    }
}
