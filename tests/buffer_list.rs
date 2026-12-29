// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

use base_buffer::{BufferList, SharedBuffer, StreamBuffer};
use base_buffer::{IoBufSequence, SlotPool};
#[cfg(feature = "std")]
use std::io::IoSlice;
use std::panic::{AssertUnwindSafe, catch_unwind};

fn list(pieces: &[&'static [u8]]) -> BufferList {
    pieces
        .iter()
        .map(|piece| SharedBuffer::from_static(piece))
        .collect()
}

#[test]
fn a_list_keeps_its_segments_in_order_and_drops_empty_ones() {
    let mut list = list(&[b"ab", b"", b"cde"]);
    assert_eq!((list.len(), list.segments().len()), (5, 2));
    list.push(SharedBuffer::default());
    Extend::extend(&mut list, [SharedBuffer::from(b"f".to_vec())]);
    let bytes: Vec<u8> = list
        .segments()
        .flat_map(|segment| segment.iter().copied())
        .collect();
    assert_eq!(bytes, b"abcdef");
    assert_eq!(list.front().unwrap(), b"ab");
    assert_eq!((&list).into_iter().count(), 3);
    assert_eq!(
        format!("{list:?}"),
        format!("{:?}", list.segments().collect::<Vec<_>>())
    );
    list.clear();
    assert!(list.is_empty() && list.front().is_none());
    assert!(BufferList::default().is_empty());
}

#[test]
fn advancing_crosses_segments() {
    let mut list = list(&[b"ab", b"cde", b"f"]);
    list.advance(3);
    assert_eq!(list.front().unwrap(), b"de");
    list.advance(2);
    assert_eq!((list.len(), list.segments().len()), (1, 1));
    list.advance(0);
    list.advance(1);
    assert!(list.is_empty());
    assert!(catch_unwind(AssertUnwindSafe(|| list.advance(1))).is_err());
    // Advancing past everything drops every segment at once.
    let mut whole = crate::list(&[b"ab", b"cde", b"f"]);
    whole.advance(6);
    assert!(whole.is_empty() && whole.front().is_none());
    whole.push(SharedBuffer::from_static(b"g"));
    assert_eq!((whole.len(), whole.front().unwrap()), (1, &b"g"[..]));
}

#[test]
fn clearing_a_long_list_keeps_it_usable() {
    // More segments than a cleared list keeps room for.
    let mut list: BufferList = (0..32).map(|_| SharedBuffer::from_static(b"x")).collect();
    assert_eq!(list.segments().len(), 32);
    list.clear();
    assert!(list.is_empty());
    list.push(SharedBuffer::from_static(b"y"));
    assert_eq!((list.len(), list.segments().len()), (1, 1));
}

#[test]
fn slices_and_sequences_describe_the_segments() {
    let list = list(&[b"ab", b"cde"]);
    #[cfg(feature = "std")]
    {
        let mut slices = [IoSlice::new(&[]); 1];
        assert_eq!(list.fill_io_slices(&mut slices), 1);
        assert_eq!(&*slices[0], b"ab");
        let mut slices = [IoSlice::new(&[]); 4];
        assert_eq!(list.fill_io_slices(&mut slices), 2);
        assert_eq!(&*slices[1], b"cde");
    }
    assert_eq!(list.buffer_count(), 2);
    assert_eq!((list.buffer(0), list.buffer(1)), (&b"ab"[..], &b"cde"[..]));
    #[cfg(feature = "std")]
    assert!(IoBufSequence::io_slices(&list).is_none());
}

#[test]
fn taking_shares_or_copies_by_what_the_piece_keeps_alive() {
    // Given data that is not stream buffer storage moves as it is.
    let vector = b"vector".to_vec();
    let address = vector.as_ptr();
    let mut list = BufferList::new();
    list.push(SharedBuffer::from(vector));
    assert!(list.take_front(0).is_none());
    let front = list.take_front(3).unwrap();
    assert_eq!((front.as_ptr(), &front[..]), (address, &b"vec"[..]));
    assert_eq!(list.take_front(10).unwrap(), b"tor");
    assert!(list.take_front(1).is_none());
    // A small part of a large block is copied; half of it or more is shared.
    let mut buffer = StreamBuffer::with_read_size(4096);
    buffer.extend(&[1; 4096]);
    let whole = buffer.take_front(4096);
    list.push(whole.clone());
    let small = list.take_front(10).unwrap();
    assert_ne!(small.as_ptr(), whole.as_ptr());
    let rest = list.take_front(usize::MAX).unwrap();
    assert_eq!(rest.as_ptr(), whole[10..].as_ptr());
    // A small piece copied once moves on without another copy, whatever its
    // length, including those below a block's 8-byte rounding.
    for length in 1..=10 {
        list.push(whole.range(..length));
        let copied = list.take_front(usize::MAX).unwrap();
        let mut next = BufferList::new();
        next.push(copied.clone());
        assert_eq!(
            next.take_front(usize::MAX).unwrap().as_ptr(),
            copied.as_ptr()
        );
    }
}

#[test]
fn small_parts_of_pool_slots_are_copied() {
    // With a slot free, so that the rest is shared rather than copied, by
    // the scarcity rule.
    let pool = SlotPool::new(2, 4096).unwrap();
    let frozen = pool.try_acquire().unwrap().share();
    let mut list = BufferList::new();
    list.push(frozen.clone());
    let small = list.take_front(10).unwrap();
    assert_ne!(small.as_ptr(), frozen.as_ref().as_ptr());
    let rest = list.take_front(usize::MAX).unwrap();
    assert_eq!(rest.as_ptr(), frozen.as_ref()[10..].as_ptr());
    drop((frozen, rest));
    // The copy holds no slot.
    let both = (pool.try_acquire(), pool.try_acquire());
    assert!(both.0.is_some() && both.1.is_some());
    assert_eq!(small, [0; 10]);
}

#[test]
fn the_segments_iterate_from_either_end() {
    fn assert_fused<I: std::iter::FusedIterator>(_: &I) {}
    let list = list(&[b"a", b"bc", b"def"]);
    let mut segments = list.segments();
    assert_fused(&segments);
    assert_eq!(segments.len(), 3);
    assert_eq!(segments.next_back().unwrap(), b"def");
    assert_eq!(segments.next().unwrap(), b"a");
    assert_eq!(segments.len(), 1);
    assert_eq!(segments.next_back().unwrap(), b"bc");
    assert_eq!((segments.next(), segments.next_back()), (None, None));
    assert_eq!(segments.size_hint(), (0, Some(0)));
    let reversed: Vec<&[u8]> = list.segments().rev().collect();
    assert_eq!(reversed, [&b"def"[..], b"bc", b"a"]);
    // One segment, kept inline, from the back.
    let one = crate::list(&[b"only"]);
    assert_eq!(one.segments().next_back().unwrap(), b"only");
}

#[test]
fn a_small_piece_of_an_adopted_vector_is_copied_when_taken() {
    // A buffer that adopted a large vector shares its data from it; a small
    // piece of that data taken from a list must not keep the vector alive.
    let mut data = Vec::with_capacity(1 << 20);
    data.resize(600 << 10, 7u8);
    let mut buffer = base_buffer::StreamBuffer::from(data);
    let all = buffer.take_front(600 << 10);
    let mut list = BufferList::new();
    list.push(all.clone());
    let piece = list.take_front(10).unwrap();
    assert_eq!(&piece[..], &[7; 10]);
    let start = all.as_ptr() as usize;
    let address = piece.as_ptr() as usize;
    assert!(
        address < start || address >= start + all.len(),
        "a view of the vector"
    );
}

#[test]
fn a_piece_of_static_bytes_is_taken_without_a_copy() {
    // Static bytes keep nothing alive, so any piece of them is shared.
    static BYTES: [u8; 1024] = [9; 1024];
    let mut list = BufferList::new();
    list.push(SharedBuffer::from_static(&BYTES));
    let piece = list.take_front(10).unwrap();
    assert_eq!(piece.as_ptr(), BYTES.as_ptr());
}

#[test]
fn a_piece_of_a_given_vector_is_taken_without_a_copy() {
    // A vector given as data is all data, so its pieces are shared, however
    // small, and whatever capacity it has spare.
    let mut data = Vec::with_capacity(1 << 20);
    data.resize(40_000, 5u8);
    let given = SharedBuffer::from(data);
    let mut list = BufferList::new();
    list.push(given.clone());
    let piece = list.take_front(10).unwrap();
    assert_eq!(piece.as_ptr(), given.as_ptr());
}

// What `shared_size` promises: at 0, the own storage holds the whole data,
// and `own_mut` gives it in place; otherwise it counts within the data.
fn check_shared_size(list: &mut BufferList) {
    let shared = list.shared_size();
    assert!(shared <= list.len());
    if shared != 0 {
        assert!(list.segments().len() != 0);
        return;
    }
    assert!(list.segments().len() <= 1);
    // One segment at most, copied whole: Miri runs a copy byte by byte far
    // more slowly.
    let data = list.segments().next().unwrap_or_default().to_vec();
    let at = list.front().map(<[u8]>::as_ptr);
    let own = list.own_mut();
    assert_eq!(own.data(), &data[..]);
    if let Some(at) = at {
        assert_eq!(own.data().as_ptr(), at);
    }
    assert_eq!(list.shared_size(), 0);
}

#[test]
fn a_list_with_no_shared_size_gives_its_own_data_in_place() {
    // Own data before and between shared segments, the segments then
    // consumed every way there is: once none is left, the own storage holds
    // the data where it was written.
    let large = SharedBuffer::from(vec![7; 4096]);
    let ways: [fn(&mut BufferList); 4] = [
        |list| list.advance(list.len() - 4),
        |list| {
            while list.shared_size() != 0 {
                list.take_front(usize::MAX);
            }
        },
        |list| {
            let length = list.len();
            list.truncate(length - 4096 - 3);
        },
        |list| {
            let mut to = BufferList::new();
            while list.shared_size() != 0 {
                to.append_from(list, 1000);
            }
        },
    ];
    for (way, consume) in ways.iter().enumerate() {
        let mut list = BufferList::new();
        list.extend(b"head");
        list.give(large.clone());
        if way == 2 {
            // Truncating takes the back: own data after the last segment.
            list.clear();
            list.extend(b"head");
            list.give(large.clone());
            list.extend(b"mid");
        } else {
            list.extend(b"mid");
            list.give(large.clone());
            list.extend(b"tail");
        }
        assert_eq!(list.shared_size(), 4096 * if way == 2 { 1 } else { 2 });
        consume(&mut list);
        assert_eq!(list.shared_size(), 0, "way {way}");
        check_shared_size(&mut list);
    }
    // Own data alone, never shared, is the same.
    let mut list = BufferList::new();
    list.extend(&[1; 100]);
    check_shared_size(&mut list);
    list.advance(100);
    check_shared_size(&mut list);
}

fn segments(list: &BufferList) -> Vec<Vec<u8>> {
    list.segments().map(<[u8]>::to_vec).collect()
}

static LARGE: [u8; 2048] = [b'g'; 2048];
static MORE: [u8; 2048] = [b'm'; 2048];

#[test]
fn own_data_stays_where_it_is_written_among_shared_segments() {
    let mut list = BufferList::new();
    assert_eq!(list.front().unwrap_or_default(), b"");
    assert_eq!(list.segments().count(), 0);
    list.extend(b"head");
    let address = list.front().unwrap_or_default().as_ptr();
    list.give(SharedBuffer::from_static(&LARGE));
    // In place, a slice of its own, before the shared data.
    assert_eq!(segments(&list), [b"head".to_vec(), LARGE.to_vec()]);
    assert_eq!(
        (
            list.front().unwrap_or_default(),
            list.front().unwrap_or_default().as_ptr()
        ),
        (&b"head"[..], address)
    );
    // Between shared segments and after the last, in place too.
    list.extend(b"between");
    list.give(SharedBuffer::from_static(&MORE));
    list.extend(b"tail");
    let expected = [
        b"head".to_vec(),
        LARGE.to_vec(),
        b"between".to_vec(),
        MORE.to_vec(),
        b"tail".to_vec(),
    ];
    assert_eq!(segments(&list), expected);
    assert_eq!(
        (list.len(), list.segments().len()),
        (4 + 2048 + 7 + 2048 + 4, 5)
    );
    assert_eq!(list.front().unwrap(), b"head");
    let backwards: Vec<Vec<u8>> = list.segments().rev().map(<[u8]>::to_vec).collect();
    assert_eq!(
        backwards,
        expected.iter().rev().cloned().collect::<Vec<_>>()
    );
    assert_eq!(list.buffer(2), b"between");
    #[cfg(feature = "std")]
    {
        let mut slices = [IoSlice::new(&[]); 8];
        assert_eq!(list.fill_io_slices(&mut slices), 5);
        assert_eq!(&*slices[4], b"tail");
    }
    assert_eq!(
        format!("{list:?}"),
        format!("{:?}", list.segments().collect::<Vec<_>>())
    );
    let mut iterator = list.segments();
    iterator.next();
    assert!(format!("{iterator:?}").contains("Own(7)"));
    // Consumed across all of them, in order.
    list.advance(2);
    assert_eq!(list.front().unwrap_or_default(), b"ad");
    assert_eq!(list.take_front(1).unwrap(), b"a"[..]);
    assert_eq!(list.take_front(100).unwrap(), b"d"[..]);
    assert_eq!(list.front().unwrap_or_default(), LARGE);
    list.advance(2048 + 3);
    assert_eq!(list.front().unwrap_or_default(), b"ween");
    list.advance(4);
    assert_eq!(list.front().unwrap_or_default(), MORE);
    assert_eq!(list.take_front(2048).unwrap(), MORE[..]);
    assert_eq!(segments(&list), [b"tail".to_vec()]);
    list.advance(4);
    assert!(list.is_empty());
    // Through a range of own data at once, into the next shared segment.
    let mut list = BufferList::new();
    list.give(SharedBuffer::from_static(&LARGE));
    list.extend(b"own");
    list.push(SharedBuffer::from_static(b"s"));
    list.advance(2048 + 3);
    assert_eq!(segments(&list), [b"s".to_vec()]);
    // Pushed whatever its size, not copied; empty, not kept.
    list.push(SharedBuffer::from_static(b""));
    assert_eq!(list.segments().len(), 1);
}

#[test]
fn the_own_storage_follows_the_shared_data_when_reached() {
    // Reached through the own storage, the own data before or between
    // shared segments moves into the list first, so that the own storage
    // holds only what follows them, and what is added there follows them.
    let mut list = BufferList::new();
    list.extend(b"head");
    list.give(SharedBuffer::from_static(&LARGE));
    list.extend(b"mid");
    list.give(SharedBuffer::from_static(&MORE));
    list.extend(b"tail");
    assert_eq!(list.own_mut().data(), b"tail");
    list.own_mut().extend(b"read");
    assert_eq!(
        segments(&list),
        [
            b"head".to_vec(),
            LARGE.to_vec(),
            b"mid".to_vec(),
            MORE.to_vec(),
            b"tailread".to_vec()
        ]
    );
    // Swapped out and back, as base-http1's writer swaps its head in to read
    // a small body after it.
    let mut list = BufferList::new();
    list.extend(b"head");
    list.give(SharedBuffer::from_static(&LARGE));
    let mut other = StreamBuffer::new();
    other.extend(b"other");
    std::mem::swap(list.own_mut(), &mut other);
    assert_eq!(other.data(), b"");
    list.give(SharedBuffer::from_static(&MORE));
    std::mem::swap(list.own_mut(), &mut other);
    assert_eq!(
        segments(&list),
        [
            b"head".to_vec(),
            LARGE.to_vec(),
            b"other".to_vec(),
            MORE.to_vec()
        ]
    );
    // Of own data alone, or shared data alone, nothing moves.
    let mut list = BufferList::new();
    list.extend(b"own");
    assert_eq!(list.own_mut().data(), b"own");
    let mut list = BufferList::from(SharedBuffer::from_static(&LARGE));
    assert!(list.own_mut().is_empty());
}

#[test]
fn mutable_data_gathers_in_order() {
    for after in [&b""[..], b"tail"] {
        let mut list = BufferList::new();
        list.extend(b"head");
        list.give(SharedBuffer::from_static(&LARGE));
        list.extend(b"mid");
        list.give(SharedBuffer::from_static(&MORE));
        list.extend(after);
        let gathered = [&b"head"[..], &LARGE, b"mid", &MORE, after].concat();
        assert_eq!(list.make_contiguous(), &gathered[..]);
        assert_eq!(segments(&list), [gathered]);
    }
    // Own data before the shared data alone stays in place, with room after
    // it for what is gathered.
    let mut list = BufferList::new();
    assert!(list.spare_up_to(usize::MAX).len() >= 4 + 2 * 2048);
    list.extend(b"head");
    let address = list.front().unwrap_or_default().as_ptr();
    list.give(SharedBuffer::from_static(&LARGE));
    list.give(SharedBuffer::from_static(&MORE));
    assert_eq!(list.make_contiguous().as_ptr(), address);
    assert_eq!(
        list.front().unwrap_or_default(),
        [&b"head"[..], &LARGE, &MORE].concat()
    );
    // Own data alone is changed in place.
    let mut list = BufferList::with_read_size(4);
    list.extend(b"abcd");
    list.make_contiguous().make_ascii_uppercase();
    assert_eq!(list.front().unwrap_or_default(), b"ABCD");
}

#[test]
fn small_given_pieces_are_copied_and_large_ones_kept() {
    let mut list = BufferList::new();
    list.extend(b"own ");
    list.give(SharedBuffer::from_static(b"copied "));
    assert_eq!(segments(&list), [b"own copied ".to_vec()]);
    list.give(SharedBuffer::from_static(&[b'k'; 1024]));
    assert_eq!(list.segments().len(), 1);
    list.give(SharedBuffer::from_static(&LARGE));
    assert_eq!(list.segments().len(), 2);
    // A read size below 1 KiB bounds what is copied.
    let mut list = BufferList::with_read_size(4);
    list.give(SharedBuffer::from_static(b"four"));
    list.give(SharedBuffer::from_static(b"given"));
    assert_eq!(segments(&list), [b"four".to_vec(), b"given".to_vec()]);
    // A part of shared data, copied when small, shared whole or in part.
    let block = SharedBuffer::from(vec![3u8; 4096]);
    let mut list = BufferList::new();
    list.give_part(&block, 0..10);
    list.give_part(&block, 0..4096);
    list.give_part(&block, 100..3000);
    let pieces: Vec<*const u8> = list.segments().map(<[u8]>::as_ptr).collect();
    assert_eq!(pieces[1..], [block.as_ptr(), block[100..].as_ptr()]);
    assert_eq!(list.len(), 10 + 4096 + 2900);
    // From shared data or a vector, one segment whatever its length.
    assert_eq!(BufferList::from(b"ab".to_vec()).segments().len(), 1);
    assert!(BufferList::default().is_empty());
    let pooled = BufferList::new().with_provider(SlotPool::new(1, 64).unwrap());
    assert!(pooled.is_empty());
}

#[test]
fn advancing_past_the_data_panics() {
    let mut list = BufferList::from(b"ab".to_vec());
    assert!(catch_unwind(AssertUnwindSafe(|| list.advance(3))).is_err());
    let mut list = BufferList::new();
    list.extend(b"ab");
    assert!(catch_unwind(AssertUnwindSafe(|| list.advance(3))).is_err());
}

// Own data before, between and after shared segments, with the bytes it
// holds in order.
fn mixed() -> (BufferList, Vec<u8>) {
    let mut list = BufferList::new();
    list.extend(b"ab");
    list.push(SharedBuffer::from_static(b"XYZ"));
    list.extend(b"cd");
    list.push(SharedBuffer::from_static(b"UV"));
    list.extend(b"ef");
    (list, b"abXYZcdUVef".to_vec())
}

#[test]
fn truncating_keeps_the_front_across_segments() {
    let (whole, model) = mixed();
    assert_eq!(whole.segments().len(), 5);
    for length in 0..=model.len() + 1 {
        let (mut list, mut model) = mixed();
        list.truncate(length);
        model.truncate(length);
        assert_eq!(segments(&list).concat(), model, "at {length}");
        assert_eq!(list.len(), model.len());
        assert!(list.segments().all(|segment| !segment.is_empty()));
        // What is added after it follows it, in order.
        list.extend(b"!");
        list.push(SharedBuffer::from_static(b"S"));
        list.extend(b"?");
        model.extend(b"!S?");
        assert_eq!(segments(&list).concat(), model, "at {length}");
        assert_eq!(list.make_contiguous(), &model[..]);
    }
    // Own data alone, and a list over a long queue that empties.
    let mut list = BufferList::new();
    list.extend(b"own");
    list.truncate(1);
    assert_eq!(list.front(), Some(&b"o"[..]));
    let mut list = BufferList::new();
    for _ in 0..64 {
        list.extend(b"h");
        list.push(SharedBuffer::from_static(b"payload"));
    }
    list.truncate(1);
    assert_eq!(segments(&list), [b"h".to_vec()]);
    list.truncate(0);
    assert!(list.is_empty() && list.front().is_none());
}

#[test]
fn every_way_of_adding_and_consuming_keeps_the_order() {
    // Random operations, checked against the bytes they should leave.
    let block = SharedBuffer::from((0..8192).map(|index| index as u8).collect::<Vec<u8>>());
    let mut state = 0x2545_f491_4f6c_dd1du64;
    let mut next = |bound: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % bound as u64) as usize
    };
    for _ in 0..300 {
        let mut list = BufferList::new();
        let mut model: Vec<u8> = Vec::new();
        for _ in 0..50 {
            match next(11) {
                0 | 1 => {
                    let bytes: Vec<u8> = (0..1 + next(12)).map(|_| next(256) as u8).collect();
                    list.extend(&bytes);
                    model.extend(&bytes);
                }
                2 | 3 => {
                    // Small pieces, copied, and large ones, kept.
                    let length = if next(2) == 0 {
                        1 + next(1024)
                    } else {
                        1025 + next(3000)
                    };
                    let start = next(8192 - length);
                    let piece = block.range(start..start + length);
                    model.extend(&piece[..]);
                    match next(3) {
                        0 => list.give(piece),
                        1 => list.push(piece),
                        _ => list.give_part(&block, start..start + length),
                    }
                }
                4 => {
                    let n = next(model.len() + 1);
                    list.advance(n);
                    model.drain(..n);
                }
                5 => {
                    let limit = next(model.len() + 2);
                    match list.take_front(limit) {
                        Some(piece) => {
                            assert!(!piece.is_empty() && piece.len() <= limit);
                            assert_eq!(piece[..], model[..piece.len()]);
                            model.drain(..piece.len());
                        }
                        None => assert!(limit == 0 || model.is_empty()),
                    }
                }
                6 => {
                    let bytes = [next(256) as u8; 3];
                    list.own_mut().extend(&bytes);
                    model.extend(bytes);
                }
                7 => {
                    let room = list.spare_up_to(5);
                    let n = room.len().min(5);
                    room[..n].fill(9);
                    list.filled(n);
                    model.extend(std::iter::repeat_n(9, n));
                }
                8 => {
                    assert_eq!(list.make_contiguous(), &model[..]);
                }
                9 => {
                    let length = next(model.len() + 2);
                    list.truncate(length);
                    model.truncate(length);
                }
                _ => {
                    list.clear();
                    model.clear();
                }
            }
            assert_eq!(list.len(), model.len());
            check_shared_size(&mut list);
            // Every segment is found by its index as the walk finds it.
            let walked: Vec<&[u8]> = list.segments().collect();
            assert_eq!(list.buffer_count(), walked.len());
            for (index, segment) in walked.iter().enumerate() {
                assert_eq!(
                    std::ptr::from_ref(list.buffer(index)),
                    std::ptr::from_ref(*segment)
                );
            }
            assert_eq!(list.is_empty(), model.is_empty());
            assert!(list.segments().all(|segment| !segment.is_empty()));
            assert_eq!(
                list.segments().next().unwrap_or(&[]),
                list.front().unwrap_or_default()
            );
            assert_eq!(list.segments().len(), list.segments().len());
            assert_eq!(segments(&list).concat(), model);
            let mut backwards: Vec<&[u8]> = list.segments().rev().collect();
            backwards.reverse();
            assert_eq!(backwards.concat(), model);
            let at = next(list.segments().len().max(1));
            if at < list.segments().len() {
                assert_eq!(list.buffer(at), list.segments().nth(at).unwrap());
            }
        }
    }
}

fn bytes(list: &BufferList) -> Vec<u8> {
    list.segments().flatten().copied().collect()
}

#[test]
fn appending_from_a_list_moves_its_front_in_order() {
    // Own data before, between and after shared segments, large and small.
    let mut from = BufferList::new();
    from.extend(b"front ");
    from.give(SharedBuffer::from_static(&LARGE));
    from.extend(b" between ");
    from.give(SharedBuffer::from_static(&MORE));
    from.give(SharedBuffer::from_static(b" small "));
    from.extend(b"after");
    let whole = bytes(&from);
    let mut to = BufferList::new();
    to.extend(b"header");
    let mut expected = b"header".to_vec();
    // Every limit splits somewhere else: within the front, a shared
    // segment, own data between, and past the end.
    let mut moved = 0;
    for limit in [0, 3, 1000, 2052, 1, 7, 2000, 60, usize::MAX] {
        let before = from.len();
        let n = to.append_from(&mut from, limit);
        assert_eq!(n, limit.min(before));
        expected.extend(&whole[moved..moved + n]);
        moved += n;
        assert_eq!(bytes(&to), expected);
        assert_eq!(bytes(&from), &whole[moved..]);
        assert_eq!(from.len(), whole.len() - moved);
    }
    assert!(from.is_empty());
    assert_eq!(to.append_from(&mut from, 10), 0);
    // The emptied list is whole for its next use.
    from.extend(b"next");
    from.give(SharedBuffer::from_static(&LARGE));
    assert_eq!(to.append_from(&mut from, usize::MAX), 2052);
    expected.extend(b"next");
    expected.extend(LARGE);
    assert_eq!(bytes(&to), expected);
}

#[test]
fn appending_from_a_list_moves_shared_segments_without_a_copy() {
    let large = SharedBuffer::from(vec![1u8; 8192]);
    let mut from = BufferList::new();
    from.give(large.clone());
    let mut to = BufferList::new();
    to.extend(b"header");
    // Split, the front moved as a handle, the rest left in place.
    assert_eq!(to.append_from(&mut from, 5000), 5000);
    assert_eq!(to.segments().nth(1).unwrap().as_ptr(), large.as_ptr());
    assert_eq!(from.front().unwrap().as_ptr(), large[5000..].as_ptr());
    // Whole.
    assert_eq!(to.append_from(&mut from, usize::MAX), 3192);
    assert_eq!(
        to.segments().nth(2).unwrap().as_ptr(),
        large[5000..].as_ptr()
    );
    // A small one is copied, as `give` copies it.
    let small = SharedBuffer::from(vec![2u8; 100]);
    from.give(small.clone());
    from.push(small.clone());
    assert_eq!(to.append_from(&mut from, usize::MAX), 200);
    assert_eq!(to.segments().len(), 4);
    assert!(
        to.segments()
            .all(|segment| segment.as_ptr() != small.as_ptr())
    );
    // A small piece split from a large segment is copied too, after the
    // header, rather than kept as a segment of its own.
    let mut from = BufferList::new();
    from.give(large.clone());
    let mut to = BufferList::new();
    to.extend(b"header");
    assert_eq!(to.append_from(&mut from, 100), 100);
    assert_eq!(to.segments().len(), 1);
    assert_eq!(to.len(), 106);
}

#[test]
fn appending_exactly_a_shared_segment_leaves_no_empty_one() {
    let mut from = BufferList::new();
    from.give(SharedBuffer::from(vec![1u8; 4096]));
    from.give(SharedBuffer::from(vec![2u8; 4096]));
    let mut to = BufferList::new();
    assert_eq!(to.append_from(&mut from, 4096), 4096);
    assert_eq!(to.segments().len(), 1);
    assert_eq!(from.segments().len(), 1);
    assert_eq!(from.front(), Some(&[2u8; 4096][..]));
}

#[test]
fn appending_from_a_list_shares_or_copies_own_data_as_taking_would() {
    // Most of the own storage: shared.
    let mut from = BufferList::new();
    from.own_mut().reserve(4096);
    from.extend(&[3; 4096]);
    let address = from.front().unwrap().as_ptr();
    let mut to = BufferList::new();
    to.extend(b"header");
    assert_eq!(to.append_from(&mut from, usize::MAX), 4096);
    assert_eq!(to.segments().nth(1).unwrap().as_ptr(), address);
    // A small part of a large storage: shared too, while nothing holds
    // storage the list moved off.
    let mut from = BufferList::new();
    from.extend(&[4; 60_000]);
    let address = from.front().unwrap().as_ptr();
    let mut to = BufferList::new();
    to.extend(b"header");
    assert_eq!(to.append_from(&mut from, 2000), 2000);
    assert_eq!(to.segments().nth(1).unwrap().as_ptr(), address);
    // Below the floor: copied into the own storage, after the header, rather
    // than into a block of its own.
    let mut to = BufferList::new();
    to.extend(b"header");
    assert_eq!(to.append_from(&mut from, 500), 500);
    assert_eq!(to.segments().len(), 1);
    assert_eq!(&to.front().unwrap()[..6], b"header");
    assert_eq!(from.len(), 57_500);
    // Own data small enough to give is copied.
    from.clear();
    from.extend(b"small");
    to.clear();
    assert_eq!(to.append_from(&mut from, usize::MAX), 5);
    assert_eq!(to.front(), Some(&b"small"[..]));
    // Own data that taking would share, being most of its storage, is still
    // copied when it is small enough that `give` copies it.
    let mut probe = BufferList::with_read_size(1024);
    probe.extend(&[5; 800]);
    let address = probe.front().unwrap().as_ptr();
    assert_eq!(probe.take_front(800).unwrap().as_ptr(), address);
    let mut from = BufferList::with_read_size(1024);
    from.extend(&[5; 800]);
    let address = from.front().unwrap().as_ptr();
    let mut to = BufferList::new();
    to.extend(b"header");
    assert_eq!(to.append_from(&mut from, usize::MAX), 800);
    assert_eq!(to.segments().len(), 1);
    assert_ne!(to.front().unwrap()[6..].as_ptr(), address);
}

#[test]
fn appending_from_random_lists_keeps_both_whole() {
    // xorshift, so that the sequence repeats without a dependency.
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = move |bound: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % bound as u64) as usize
    };
    let large = SharedBuffer::from((0..8192).map(|i| i as u8).collect::<Vec<u8>>());
    let rounds = if cfg!(miri) { 60 } else { 2000 };
    let mut lists = [BufferList::new(), BufferList::new()];
    let mut models = [Vec::new(), Vec::new()];
    for _ in 0..rounds {
        let which = next(2);
        match next(5) {
            0 => {
                let start = next(8192);
                let end = start + next(8193 - start);
                lists[which].give(large.range(start..end));
                models[which].extend(&large[start..end]);
            }
            1 => {
                let bytes = vec![next(256) as u8; next(3000)];
                lists[which].extend(&bytes);
                models[which].extend(&bytes);
            }
            2 => {
                let n = next(models[which].len() + 1);
                lists[which].advance(n);
                models[which].drain(..n);
            }
            _ => {
                let [first, second] = &mut lists;
                let (to, from) = if which == 0 {
                    (first, second)
                } else {
                    (second, first)
                };
                let limit = next(10_000);
                let n = to.append_from(from, limit);
                let other = 1 - which;
                assert_eq!(n, limit.min(models[other].len()));
                let moved: Vec<u8> = models[other].drain(..n).collect();
                models[which].extend(moved);
            }
        }
        for (list, model) in lists.iter_mut().zip(&models) {
            check_shared_size(list);
            assert_eq!(list.len(), model.len());
            assert_eq!(&bytes(list), model);
            assert!(list.segments().all(|segment| !segment.is_empty()));
        }
    }
}

// Bytes whose owner panics as it is dropped, as an owner's own code may.
struct Panicking(Vec<u8>);

impl AsRef<[u8]> for Panicking {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

impl Drop for Panicking {
    fn drop(&mut self) {
        panic!("an owner's drop");
    }
}

fn panicking(byte: u8) -> SharedBuffer {
    SharedBuffer::from_owner(std::sync::Arc::new(Panicking(vec![byte; 4096])))
}

fn segment(byte: u8) -> SharedBuffer {
    SharedBuffer::from(vec![byte; 4096])
}

// The list holds `data`, its segments and its buffers agreeing on it.
fn assert_holds(list: &BufferList, data: &[u8]) {
    let segments: Vec<&[u8]> = list.segments().collect();
    assert_eq!(segments.concat(), data);
    assert_eq!(list.len(), data.len());
    assert_eq!(list.buffer_count(), segments.len());
    for (index, segment) in segments.iter().enumerate() {
        assert_eq!(list.buffer(index), *segment);
    }
}

#[test]
fn a_segment_whose_drop_panics_leaves_the_list_whole() {
    let (a, b, c) = (vec![1; 4096], vec![2; 4096], vec![3; 4096]);
    // Advancing past the first segment: the next takes its place first.
    let mut list = BufferList::new();
    list.push(panicking(1));
    list.extend(b"between");
    list.push(segment(2));
    list.extend(b"tail");
    assert!(catch_unwind(AssertUnwindSafe(|| list.advance(4096))).is_err());
    assert_holds(&list, &[&b"between"[..], &b, b"tail"].concat());
    list.push(segment(3));
    assert_holds(&list, &[&b"between"[..], &b, b"tail", &c].concat());
    // Clearing, dropping a later segment: the shared data is gone, and the
    // own data is left as the list's.
    let mut list = BufferList::new();
    list.extend(b"aa");
    list.push(segment(1));
    list.extend(b"bb");
    list.push(panicking(2));
    list.extend(b"cc");
    assert!(catch_unwind(AssertUnwindSafe(|| list.clear())).is_err());
    assert_holds(&list, b"aabbcc");
    list.push(segment(3));
    list.extend(b"xyz");
    assert_holds(&list, &[&b"aabbcc"[..], &c, b"xyz"].concat());
    list.clear();
    assert_holds(&list, b"");
    // Clearing, dropping the first segment: the later ones are forgotten
    // as the panic unwinds.
    let mut list = BufferList::new();
    list.extend(b"aa");
    list.push(panicking(1));
    list.extend(b"bb");
    list.push(segment(2));
    list.extend(b"cc");
    assert!(catch_unwind(AssertUnwindSafe(|| list.clear())).is_err());
    assert_holds(&list, b"aabbcc");
    list.push(segment(3));
    assert_holds(&list, &[&b"aabbcc"[..], &c].concat());
    // Truncating, dropping the last segment, and then the first.
    let mut list = BufferList::new();
    list.extend(b"aa");
    list.push(segment(1));
    list.extend(b"bb");
    list.push(panicking(2));
    list.extend(b"cc");
    assert!(catch_unwind(AssertUnwindSafe(|| list.truncate(2 + 4096 + 1))).is_err());
    assert_holds(&list, &[&b"aa"[..], &a, b"b"].concat());
    let mut list = BufferList::new();
    list.extend(b"aa");
    list.push(panicking(1));
    list.extend(b"bb");
    assert!(catch_unwind(AssertUnwindSafe(|| list.truncate(1))).is_err());
    assert_holds(&list, b"a");
}
