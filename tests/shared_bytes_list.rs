// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

use base_buffer::{SharedBytes, SharedBytesList, StreamBuffer};
use base_scheduler::{HeapBufferPool, IoBufSequence};
use std::{
    io::IoSlice,
    panic::{AssertUnwindSafe, catch_unwind},
};

fn list(pieces: &[&'static [u8]]) -> SharedBytesList {
    pieces
        .iter()
        .map(|piece| SharedBytes::from_static(piece))
        .collect()
}

#[test]
fn a_list_keeps_its_segments_in_order_and_drops_empty_ones() {
    let mut list = list(&[b"ab", b"", b"cde"]);
    assert_eq!((list.len(), list.count()), (5, 2));
    list.push(SharedBytes::default());
    list.extend([SharedBytes::from(b"f".to_vec())]);
    let bytes: Vec<u8> = list
        .iter()
        .flat_map(|segment| segment.iter().copied())
        .collect();
    assert_eq!(bytes, b"abcdef");
    assert_eq!(list.front().unwrap(), b"ab");
    assert_eq!((&list).into_iter().count(), 3);
    assert_eq!(
        format!("{list:?}"),
        format!("{:?}", list.iter().collect::<Vec<_>>())
    );
    let copy = list.clone();
    list.clear();
    assert!(list.is_empty() && list.front().is_none());
    assert_eq!(copy.len(), 6);
    assert!(SharedBytesList::default().is_empty());
}

#[test]
fn advancing_crosses_segments() {
    let mut list = list(&[b"ab", b"cde", b"f"]);
    list.advance(3);
    assert_eq!(list.front().unwrap(), b"de");
    list.advance(2);
    assert_eq!((list.len(), list.count()), (1, 1));
    list.advance(0);
    list.advance(1);
    assert!(list.is_empty());
    assert!(catch_unwind(AssertUnwindSafe(|| list.advance(1))).is_err());
    // Advancing past everything drops every segment at once.
    let mut whole = crate::list(&[b"ab", b"cde", b"f"]);
    whole.advance(6);
    assert!(whole.is_empty() && whole.front().is_none());
    whole.push(SharedBytes::from_static(b"g"));
    assert_eq!((whole.len(), &whole.front().unwrap()[..]), (1, &b"g"[..]));
}

#[test]
fn clearing_a_long_list_keeps_it_usable() {
    // More segments than a cleared list keeps room for.
    let mut list: SharedBytesList = (0..32).map(|_| SharedBytes::from_static(b"x")).collect();
    assert_eq!(list.count(), 32);
    list.clear();
    assert!(list.is_empty());
    list.push(SharedBytes::from_static(b"y"));
    assert_eq!((list.len(), list.count()), (1, 1));
}

#[test]
fn slices_and_sequences_describe_the_segments() {
    let list = list(&[b"ab", b"cde"]);
    let mut slices = [IoSlice::new(&[]); 1];
    assert_eq!(list.fill_io_slices(&mut slices), 1);
    assert_eq!(&*slices[0], b"ab");
    let mut slices = [IoSlice::new(&[]); 4];
    assert_eq!(list.fill_io_slices(&mut slices), 2);
    assert_eq!(&*slices[1], b"cde");
    assert_eq!(list.buffer_count(), 2);
    assert_eq!((list.buffer(0), list.buffer(1)), (&b"ab"[..], &b"cde"[..]));
    assert!(IoBufSequence::io_slices(&list).is_none());
}

#[test]
fn taking_shares_or_copies_by_what_the_piece_keeps_alive() {
    // Given data that is not stream buffer storage moves as it is.
    let vector = b"vector".to_vec();
    let address = vector.as_ptr();
    let mut list = SharedBytesList::new();
    list.push(SharedBytes::from(vector));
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
        let mut next = SharedBytesList::new();
        next.push(copied.clone());
        assert_eq!(
            next.take_front(usize::MAX).unwrap().as_ptr(),
            copied.as_ptr()
        );
    }
}

#[test]
fn small_parts_of_pool_slots_are_copied() {
    let pool = HeapBufferPool::new(1, 4096).unwrap();
    let frozen = pool.try_acquire().unwrap().freeze();
    let mut list = SharedBytesList::new();
    list.push(SharedBytes::from(frozen.clone()));
    let small = list.take_front(10).unwrap();
    assert_ne!(small.as_ptr(), frozen.as_ref().as_ptr());
    let rest = list.take_front(usize::MAX).unwrap();
    assert_eq!(rest.as_ptr(), frozen.as_ref()[10..].as_ptr());
    drop((frozen, rest));
    // The copy holds no slot.
    assert!(pool.try_acquire().is_some());
    assert_eq!(small, [0; 10]);
}

#[test]
fn the_segments_iterate_from_either_end() {
    fn assert_fused<I: std::iter::FusedIterator>(_: &I) {}
    let list = list(&[b"a", b"bc", b"def"]);
    let mut segments = list.iter();
    assert_fused(&segments);
    assert_eq!(segments.len(), 3);
    assert_eq!(segments.next_back().unwrap(), b"def");
    assert_eq!(segments.next().unwrap(), b"a");
    assert_eq!(segments.len(), 1);
    assert_eq!(segments.next_back().unwrap(), b"bc");
    assert_eq!((segments.next(), segments.next_back()), (None, None));
    assert_eq!(segments.size_hint(), (0, Some(0)));
    let reversed: Vec<&[u8]> = list.iter().rev().map(|segment| &segment[..]).collect();
    assert_eq!(reversed, [&b"def"[..], b"bc", b"a"]);
    // One segment, kept inline, from the back.
    let one = crate::list(&[b"only"]);
    assert_eq!(one.iter().next_back().unwrap(), b"only");
}

#[test]
fn a_small_piece_of_an_adopted_vector_is_copied_when_taken() {
    // A buffer that adopted a large vector shares its data from it; a small
    // piece of that data taken from a list must not keep the vector alive.
    let mut data = Vec::with_capacity(1 << 20);
    data.resize(600 << 10, 7u8);
    let mut buffer = base_buffer::StreamBuffer::from(data);
    let all = buffer.take_front(600 << 10);
    let mut list = SharedBytesList::new();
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
    let mut list = SharedBytesList::new();
    list.push(SharedBytes::from_static(&BYTES));
    let piece = list.take_front(10).unwrap();
    assert_eq!(piece.as_ptr(), BYTES.as_ptr());
}

#[test]
fn a_piece_of_a_given_vector_is_taken_without_a_copy() {
    // A vector given as data is all data, so its pieces are shared, however
    // small, and whatever capacity it has spare.
    let mut data = Vec::with_capacity(1 << 20);
    data.resize(40_000, 5u8);
    let given = SharedBytes::from(data);
    let mut list = SharedBytesList::new();
    list.push(given.clone());
    let piece = list.take_front(10).unwrap();
    assert_eq!(piece.as_ptr(), given.as_ptr());
}
