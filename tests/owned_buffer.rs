// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

//! Owned buffers: a unique window with room around it, framed in place,
//! split into disjoint windows, frozen without a copy, and unique again for
//! the last holder.

use std::panic::{AssertUnwindSafe, catch_unwind};

use base_buffer::{
    BufferList, Heap, IoBuf, IoBufMut, Layer, OwnedBuffer, Provider, Reservation, SharedBuffer,
    SlotPool, StreamBuffer,
};

fn filled(headroom: usize, bytes: &[u8]) -> OwnedBuffer {
    let mut buffer = OwnedBuffer::with_room(headroom, bytes.len());
    buffer.tail_mut()[..bytes.len()].copy_from_slice(bytes);
    buffer.filled(bytes.len());
    buffer
}

#[test]
fn a_window_grows_into_its_room_and_gives_it_back() {
    // A block's whole units: 4 and 12 bytes fill two of 8.
    let mut buffer = OwnedBuffer::with_room(4, 12);
    assert!(buffer.is_empty());
    assert_eq!((buffer.headroom(), buffer.tailroom()), (4, 12));
    assert!(buffer.tail_mut().iter().all(|&byte| byte == 0));
    buffer.tail_mut()[..3].copy_from_slice(b"abc");
    buffer.filled(3);
    assert_eq!(buffer.data(), b"abc");
    buffer.prepend(2).unwrap().copy_from_slice(b"<<");
    buffer.append(2).unwrap().copy_from_slice(b">>");
    assert_eq!(buffer.data(), b"<<abc>>");
    assert_eq!(
        (buffer.headroom(), buffer.tailroom(), buffer.len()),
        (2, 7, 7)
    );
    // Without the room, nothing changes, for the caller to frame apart.
    assert!(buffer.prepend(3).is_none());
    assert!(buffer.append(8).is_none());
    assert_eq!(buffer.data(), b"<<abc>>");
    // Reading the framing off gives it back to the room.
    buffer.advance(2);
    buffer.truncate(3);
    assert_eq!(buffer.data(), b"abc");
    assert_eq!((buffer.headroom(), buffer.tailroom()), (4, 9));
    buffer.data_mut()[0] = b'A';
    buffer.truncate(1);
    assert_eq!(buffer.as_ref(), b"A");
    assert_eq!(buffer.as_mut(), b"A");
    // Truncating to no shorter a window changes nothing.
    buffer.truncate(2);
    assert_eq!((buffer.len(), buffer.tailroom()), (1, 11));
    assert!(format!("{buffer:?}").contains("headroom: 4"));
    // Past the window or the room, it panics, changing nothing.
    for change in [
        (|buffer: &mut OwnedBuffer| buffer.filled(12)) as fn(&mut OwnedBuffer),
        |buffer| buffer.advance(2),
        |buffer| drop(buffer.split_to(2)),
    ] {
        assert!(catch_unwind(AssertUnwindSafe(|| change(&mut buffer))).is_err());
        assert_eq!(buffer.data(), b"A");
    }
}

#[test]
fn an_empty_buffer_holds_nothing() {
    let mut buffer = OwnedBuffer::default();
    assert!(buffer.is_empty() && buffer.tail_mut().is_empty());
    assert_eq!((buffer.headroom(), buffer.tailroom()), (0, 0));
    assert!(buffer.prepend(1).is_none() && buffer.append(1).is_none());
    assert!(buffer.split_to(0).is_empty());
    assert!(buffer.share().is_empty());
    assert!(catch_unwind(|| OwnedBuffer::with_room(usize::MAX, 1)).is_err());
}

#[test]
fn split_windows_are_disjoint_and_each_writable() {
    let mut back = filled(2, b"headbody");
    let mut front = back.split_to(4);
    assert_eq!((front.data(), back.data()), (&b"head"[..], &b"body"[..]));
    // The front keeps the headroom; neither has room into the other.
    assert_eq!((front.headroom(), front.tailroom()), (2, 0));
    assert_eq!(back.headroom(), 0);
    front.data_mut().make_ascii_uppercase();
    back.data_mut().fill(b'.');
    front.prepend(2).unwrap().copy_from_slice(b"[[");
    assert_eq!((front.data(), back.data()), (&b"[[HEAD"[..], &b"...."[..]));
    // Shared, they keep one storage alive.
    let shared = front.share();
    drop(back);
    assert_eq!(shared, &b"[[HEAD"[..]);
}

#[test]
fn sharing_freezes_the_window_in_place() {
    let buffer = filled(0, b"frozen");
    let address = buffer.data().as_ptr();
    let shared = buffer.share();
    assert_eq!(shared.as_ptr(), address);
    assert_eq!(shared, &b"frozen"[..]);
    let converted = SharedBuffer::from(filled(0, b"converted"));
    assert_eq!(converted, &b"converted"[..]);
}

#[test]
fn the_last_holder_writes_again() {
    // A heap block, once its other holders are gone, without room, since
    // a stream buffer leaves its room uninitialized.
    let shared = filled(4, b"block").share();
    let other = shared.clone();
    let shared = shared.try_unique().unwrap_err();
    drop(other);
    let mut unique = shared.try_unique().unwrap();
    unique.data_mut()[0] = b'B';
    assert_eq!(unique.data(), b"Block");
    assert_eq!((unique.headroom(), unique.tailroom()), (0, 0));
    // A piece a stream buffer shared, once the buffer is gone.
    let mut buffer = StreamBuffer::with_read_size(4096);
    buffer.extend(&[7; 4096]);
    let piece = buffer.take_front(4096);
    let piece = piece.try_unique().unwrap_err();
    drop(buffer);
    assert!(piece.try_unique().is_ok());
    // A vector given as data, with its own bytes around the window as room.
    let vector = SharedBuffer::from(b"0123456789".to_vec());
    let window = vector.range(2..5);
    let window = window.try_unique().unwrap_err();
    drop(vector);
    let mut unique = window.try_unique().unwrap();
    assert_eq!((unique.headroom(), unique.tailroom()), (2, 5));
    unique.prepend(2).unwrap().copy_from_slice(b"ab");
    assert_eq!(unique.data(), b"ab234");
    // Static and foreign bytes are never written.
    assert!(SharedBuffer::from_static(b"static").try_unique().is_err());
    let foreign = SharedBuffer::from_owner(std::sync::Arc::new(String::from("foreign")));
    assert!(foreign.try_unique().is_err());
    let slice: std::sync::Arc<[u8]> = std::sync::Arc::from(&b"slice"[..]);
    assert!(SharedBuffer::from(slice).try_unique().is_err());
}

#[test]
fn a_pool_slot_is_unique_again_with_all_its_room() {
    let pool = SlotPool::new(2, 64).unwrap();
    let mut buffer = pool.try_acquire().unwrap();
    assert_eq!(
        (buffer.len(), buffer.headroom(), buffer.tailroom()),
        (64, 0, 0)
    );
    buffer.as_mut()[..4].copy_from_slice(b"slot");
    buffer.truncate(4);
    assert_eq!(buffer.data(), b"slot");
    assert_eq!((buffer.headroom(), buffer.tailroom()), (0, 60));
    let mut back = buffer.share();
    let front = back.split_to(1);
    let back = back.try_unique().unwrap_err();
    drop(front);
    let mut unique = back.try_unique().unwrap();
    assert_eq!(unique.data(), b"lot");
    assert_eq!((unique.headroom(), unique.tailroom()), (1, 60));
    unique.prepend(1).unwrap()[0] = b'S';
    assert_eq!(unique.data(), b"Slot");
    // The slot returns to its pool with its last holder.
    let other = pool.try_acquire().unwrap();
    assert!(pool.try_acquire().is_none());
    drop(unique);
    assert!(pool.try_acquire().is_some());
    drop(other);
    // A buffer split at its front gives the front no tailroom and the back
    // no headroom.
    let mut buffer = pool.try_acquire().unwrap();
    let other = pool.try_acquire().unwrap();
    let front = buffer.split_to(8);
    assert_eq!(
        (buffer.headroom(), buffer.len(), buffer.tailroom()),
        (0, 56, 0)
    );
    assert_eq!((front.headroom(), front.len(), front.tailroom()), (0, 8, 0));
    drop(buffer);
    assert!(pool.try_acquire().is_none());
    drop(front);
    assert!(pool.try_acquire().is_some());
    drop(other);
}

#[test]
fn kept_data_shares_its_storage_by_size_and_class() {
    // Abundant storage by size.
    let large = filled(0, &[1; 1024]).share();
    let address = large.as_ptr();
    assert_eq!(large.clone().keep().as_ptr(), address);
    assert_ne!(large.range(..64).keep().as_ptr(), address);
    // Any piece of at least 512 bytes of storage of at most 64 KiB, and of
    // larger storage only at least about half of it.
    let storage = filled(0, &[3; 64 << 10]).share();
    let address = storage.as_ptr();
    assert_eq!(storage.range(..512).keep().as_ptr(), address);
    assert_ne!(storage.range(..511).keep().as_ptr(), address);
    let storage = filled(0, &[4; (64 << 10) + 4096]).share();
    let address = storage.as_ptr();
    assert_ne!(storage.range(..512).keep().as_ptr(), address);
    assert_eq!(storage.range(..34 << 10).keep().as_ptr(), address);
    // A pool's slot, by size while the pool has a slot free, and copied when
    // it has none.
    let pool = SlotPool::new(2, 64).unwrap();
    let mut buffer = pool.try_acquire().unwrap();
    buffer.as_mut().fill(2);
    let slot = SharedBuffer::from(buffer);
    let address = slot.as_ptr();
    assert_eq!(slot.clone().keep().as_ptr(), address);
    assert_ne!(slot.range(..8).keep().as_ptr(), address);
    let held = pool.try_acquire().unwrap();
    let copied = slot.clone().keep();
    assert_ne!(copied.as_ptr(), address);
    assert_eq!(copied, slot);
    // Copied into a block of its own, which is kept as it is.
    assert_eq!(copied.clone().keep().as_ptr(), copied.as_ptr());
    drop(held);
    // Static and given bytes are kept as they are.
    let given = SharedBuffer::from(vec![3; 16]);
    assert_eq!(given.range(..1).keep().as_ptr(), given.as_ptr());
}

#[test]
fn a_vector_is_a_window_without_room() {
    let mut buffer = OwnedBuffer::from(b"vector".to_vec());
    assert_eq!((buffer.headroom(), buffer.tailroom()), (0, 0));
    buffer.data_mut()[0] = b'V';
    assert_eq!(buffer.share(), &b"Vector"[..]);
}

#[test]
fn an_owned_buffer_is_stable_storage_for_owned_io() {
    fn owned<B: IoBufMut>(mut buffer: B) -> Box<B> {
        let address = buffer.as_mut().as_ptr();
        // Moved, as an operation's future moves its buffer.
        let mut moved = Box::new(buffer);
        assert_eq!(AsRef::<[u8]>::as_ref(&*moved).as_ptr(), address);
        AsMut::<[u8]>::as_mut(&mut *moved)[..2].copy_from_slice(b"ok");
        moved
    }
    let mut buffer = OwnedBuffer::with_capacity(8);
    buffer.filled(8);
    let mut buffer = *owned(buffer);
    buffer.truncate(2);
    assert_eq!(buffer.share(), &b"ok"[..]);
    let slice = filled(0, b"slice").slice(1..3);
    assert_eq!(slice.as_ref(), b"li");
}

#[test]
fn reserves_add_each_layers_room_and_take_the_smaller_unit() {
    assert_eq!(Reservation::default(), Reservation::NONE);
    let device = Reservation {
        headroom: 12,
        tailroom: 0,
        payload_size_limit: 1514,
    };
    let tls = device.above(5, 17, 16 * 1024);
    assert_eq!(
        tls,
        Reservation {
            headroom: 17,
            tailroom: 17,
            payload_size_limit: 1492
        }
    );
    // Over no reserve, the layer's own unit; room never overflows.
    assert_eq!(
        Reservation::NONE.above(5, 17, 1024).payload_size_limit,
        1024
    );
    let huge = Reservation::NONE.above(usize::MAX, usize::MAX, 1);
    assert_eq!(
        (huge.headroom, huge.tailroom, huge.payload_size_limit),
        (usize::MAX, usize::MAX, 0)
    );
    assert_eq!(device.above(2000, 0, 100).payload_size_limit, 0);
}

#[test]
fn providers_hand_out_segments_with_their_room() {
    assert_eq!(Heap.reservation(), Reservation::NONE);
    let segment = Heap.allocate(10).unwrap();
    assert!(segment.is_empty() && segment.tailroom() >= 10);
    // A pool's slot, when the payload fits in one and one is free.
    let pool = SlotPool::new(1, 64).unwrap();
    assert_eq!(pool.reservation(), Reservation::NONE);
    assert!(pool.allocate(65).is_none());
    let segment = pool.allocate(64).unwrap();
    assert_eq!((segment.len(), segment.tailroom()), (0, 64));
    assert!(pool.allocate(1).is_none());
    drop(segment);
    // Layers over a pool, through a reference, too.
    let layer = Layer::new(&pool, 2, 4, 32);
    assert_eq!(layer.reservation().headroom, 2);
    assert_eq!(layer.reservation().payload_size_limit, 32);
    let mut segment = layer.allocate(8).unwrap();
    assert_eq!((segment.headroom(), segment.tailroom()), (2, 62));
    segment.append(8).unwrap().fill(1);
    segment.prepend(2).unwrap().fill(0);
    assert_eq!(segment.len(), 10);
    assert!(layer.allocate(usize::MAX).is_none());
    assert!(layer.allocate(60).is_none());
}

// The room each layer declares, framing a payload in place: a transport's
// 12 bytes before and 126 after, then TLS's 5 and 17, then a frame header.
#[test]
fn stacked_layers_frame_one_segment_in_place() {
    struct Transport;
    impl Provider for Transport {
        fn reservation(&self) -> Reservation {
            Reservation {
                headroom: 12,
                tailroom: 126,
                payload_size_limit: 65_535,
            }
        }
        fn allocate(&self, payload: usize) -> Option<OwnedBuffer> {
            Some(OwnedBuffer::with_room(12, payload + 126))
        }
    }
    let tls = Layer::new(Transport, 5, 17, 16 * 1024);
    for (header, payload) in [(2, 125), (4, 1000), (10, 16_000), (9, 1024)] {
        let framing = Layer::new(&tls, header, 0, usize::MAX);
        assert_eq!(framing.reservation().headroom, 12 + 5 + header);
        let mut segment = framing.allocate(payload).unwrap();
        segment.append(payload).unwrap().fill(b'p');
        segment.prepend(header).unwrap().fill(b'h');
        segment.prepend(5).unwrap().fill(b't');
        segment.append(17).unwrap().fill(b'm');
        segment.prepend(12).unwrap().fill(b'd');
        assert!(segment.tailroom() >= 126);
        assert_eq!(segment.headroom(), 0);
        assert_eq!(segment.len(), 12 + 5 + header + payload + 17);
        // One segment, added to a list as one.
        let mut list = BufferList::new();
        list.push(segment);
        assert_eq!(list.segments().len(), 1);
    }
}

#[test]
fn a_stream_buffer_grows_into_any_providers_storage() {
    // A provider that is not a pool: every growth asks it.
    let mut buffer = StreamBuffer::with_read_size(64).with_provider(Heap);
    buffer.extend(&[1; 64]);
    buffer.extend(&[2; 200]);
    assert!(buffer.capacity() >= 264);
    assert_eq!(&buffer.data()[63..65], [1, 2]);
    // A layer over a pool hands out slots with room before them, which the
    // stream buffer does not need; the slot returns with the buffer.
    let pool = SlotPool::new(1, 256).unwrap();
    let mut buffer =
        StreamBuffer::with_read_size(64).with_provider(Layer::new(pool.clone(), 8, 8, 128));
    buffer.extend(&[3; 100]);
    assert!(pool.try_acquire().is_none());
    // The slot past the layer's headroom, which is the layers' below.
    assert_eq!(buffer.capacity(), 256 - 8);
    buffer.extend(&[4; 100]);
    assert_eq!(buffer.data().len(), 200);
    drop(buffer);
    assert!(pool.try_acquire().is_some());
    // A pool behind a reference is still taken as a pool: a static one, so
    // that the reference lives as long as the buffer may.
    static POOL: std::sync::OnceLock<SlotPool> = std::sync::OnceLock::new();
    let shared: &'static SlotPool = POOL.get_or_init(|| SlotPool::new(1, 256).unwrap());
    let mut buffer = StreamBuffer::with_read_size(64).with_provider(shared);
    buffer.extend(&[5; 100]);
    assert!(shared.try_acquire().is_none());
    drop(buffer);
    assert!(shared.try_acquire().is_some());
    assert_eq!(
        <&SlotPool as Provider>::reservation(&&pool),
        Reservation::NONE
    );
    // A layer whose room overflows allocates nothing.
    assert!(Layer::new(Heap, 0, usize::MAX, 1).allocate(1).is_none());
    // Nor one for a payload past its unit, which one unit cannot carry.
    let tls = Layer::new(Heap, 5, 17, 16 * 1024);
    assert!(tls.allocate(16 * 1024).is_some());
    assert!(tls.allocate(16 * 1024 + 1).is_none());
    // Nor one over a provider whose segment lacks the room.
    struct Short;
    impl Provider for Short {
        fn allocate(&self, _: usize) -> Option<OwnedBuffer> {
            Some(OwnedBuffer::with_capacity(1))
        }
    }
    assert!(Layer::new(Short, 4, 4, 64).allocate(32).is_none());
    // Nor one whose room alone overflows, for an empty payload.
    assert!(Layer::new(Heap, 1, usize::MAX, 1).allocate(0).is_none());
    // Nor one over a provider with nothing free.
    let pool = SlotPool::new(1, 64).unwrap();
    let held = pool.try_acquire().unwrap();
    assert!(Layer::new(pool.clone(), 4, 4, 32).allocate(8).is_none());
    drop(held);
}

// A provider is safe code, so a stream buffer trusts nothing of what it
// returns: storage too small is set aside for the heap's, and a window of a
// block, after room before it or beside another holder's window, is never
// resized in place.
#[test]
fn a_stream_buffer_trusts_no_providers_storage() {
    struct Short;
    impl Provider for Short {
        fn allocate(&self, _: usize) -> Option<OwnedBuffer> {
            Some(OwnedBuffer::with_capacity(1))
        }
    }
    let mut buffer = StreamBuffer::with_read_size(64).with_provider(Short);
    let spare = buffer.spare_up_to(64);
    assert_eq!(spare.len(), 64);
    spare.fill(0xaa);
    buffer.filled(64);
    buffer.extend(&[0xbb; 100]);
    assert_eq!(
        buffer.data(),
        [[0xaa; 64].as_slice(), &[0xbb; 100]].concat()
    );
    // Half of a block whose other half the provider keeps and writes.
    #[derive(Clone)]
    struct Halves(std::sync::Arc<std::sync::Mutex<Vec<OwnedBuffer>>>);
    impl Provider for Halves {
        fn allocate(&self, payload: usize) -> Option<OwnedBuffer> {
            let mut whole = OwnedBuffer::with_capacity(payload * 2);
            whole.filled(whole.tailroom());
            let front = whole.split_to(payload);
            self.0.lock().unwrap().push(whole);
            Some(front)
        }
    }
    let halves = Halves(std::sync::Arc::default());
    let mut buffer = StreamBuffer::with_read_size(8).with_provider(halves.clone());
    buffer.extend(b"abcdefgh");
    buffer.extend(&[1; 64]);
    buffer.advance(buffer.len());
    buffer.extend(&[2; 300]);
    for other in halves.0.lock().unwrap().iter_mut() {
        other.data_mut().fill(0x55);
    }
    assert_eq!(buffer.data(), [2; 300]);
    // A layer's window, after its headroom, keeps its data as it grows and
    // shrinks.
    let mut buffer =
        StreamBuffer::with_read_size(8).with_provider(Layer::new(Heap, 16, 0, usize::MAX));
    buffer.extend(b"abcdefgh");
    buffer.extend(b"ijkl");
    assert_eq!(buffer.data(), b"abcdefghijkl");
    buffer.extend(&[b'm'; 1000]);
    assert_eq!(&buffer.data()[..13], b"abcdefghijklm");
    buffer.advance(buffer.len());
    buffer.extend(b"again");
    assert_eq!(buffer.data(), b"again");
}

// What a list or a stream buffer keeps follows the storage's class: a pool's
// slot is shared only while its pool has one free, when it is taken or when
// a fenced piece is shared.
#[test]
fn kept_pieces_follow_the_pools_free_slots() {
    let pool = SlotPool::new(1, 4096).unwrap();
    let mut buffer = pool.try_acquire().unwrap();
    buffer.as_mut().fill(1);
    let piece = buffer.share();
    let address = piece.as_ptr();
    let mut list = BufferList::new();
    list.push(piece);
    let kept = list.take_front(usize::MAX).unwrap();
    assert_ne!(kept.as_ptr(), address);
    assert_eq!(kept, vec![1; 4096]);
    drop(kept);
    let pool = SlotPool::new(2, 1024).unwrap();
    let mut buffer = StreamBuffer::with_read_size(1024).with_provider(pool.clone());
    buffer.extend(&[7; 1024]);
    assert!(buffer.fence(0..1024));
    assert!(buffer.share(buffer.data()).is_some());
    let held = pool.try_acquire().unwrap();
    assert!(buffer.share(buffer.data()).is_none());
    drop(held);
    assert!(buffer.share(buffer.data()).is_some());
}

// A provider bounded below the size a block would grow to still provides
// storage that holds the data and the room.
#[test]
fn a_layered_pool_provides_a_slot_that_fits() {
    let pool = SlotPool::new(2, 4096).unwrap();
    let mut buffer = StreamBuffer::with_read_size(16 * 1024).with_provider(Layer::new(
        pool.clone(),
        0,
        0,
        usize::MAX,
    ));
    buffer.extend(&[1; 4096]);
    let piece = buffer.take_front(2048);
    assert!(buffer.fence(0..2048));
    // Changing fenced data moves it, to the pool's other slot.
    buffer.data_mut()[0] = 9;
    assert!(pool.try_acquire().is_none());
    drop((piece, buffer));
    assert!(pool.try_acquire().is_some());
}
