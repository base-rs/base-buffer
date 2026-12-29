// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

use super::*;
use std::{
    format,
    panic::{AssertUnwindSafe, catch_unwind},
    vec,
    vec::Vec,
};

// A small read size, so tests reach every case quickly; twice the floor, so
// that a piece of half the storage is shared.
const R: usize = SHARE_FLOOR * 2;

// Read `bytes` into the buffer, as a reader filling its spare room does.
fn read(buffer: &mut StreamBuffer, bytes: &[u8]) {
    let mut rest = bytes;
    while !rest.is_empty() {
        let spare = buffer.spare_up_to(rest.len());
        let n = spare.len();
        spare.copy_from_slice(&rest[..n]);
        buffer.filled(n);
        rest = &rest[n..];
    }
}

// Read `bytes` into a loan, as a completion-based read does.
fn owned_read(mut loan: OwnedBuffer, bytes: &[u8]) -> (usize, OwnedBuffer) {
    let n = bytes.len().min(loan.as_ref().len());
    loan.as_mut()[..n].copy_from_slice(&bytes[..n]);
    (n, loan)
}

// Whether `piece` is a range of the buffer's storage, rather than a copy.
fn shares(buffer: &StreamBuffer, piece: &SharedBuffer) -> bool {
    let start = buffer.base().0.as_ptr() as usize;
    let address = piece.as_ptr() as usize;
    address >= start && address < start + buffer.capacity()
}

fn pool(slots: usize) -> SlotPool {
    SlotPool::new(slots, R).unwrap()
}

#[test]
fn reads_fill_the_spare_room_and_an_emptied_buffer_starts_again() {
    let mut buffer = StreamBuffer::with_read_size(R);
    assert_eq!(buffer.capacity(), 0);
    assert!(buffer.data().is_empty());
    read(&mut buffer, b"hello");
    assert_eq!(buffer.data(), b"hello");
    assert_eq!(buffer.len(), 5);
    buffer.data_mut()[0] = b'j';
    assert_eq!(buffer.data(), b"jello");
    buffer.advance(2);
    assert_eq!(buffer.data(), b"llo");
    buffer.advance(3);
    assert!(buffer.is_empty());
    assert_eq!((buffer.head, buffer.tail), (0, 0));
    assert!(catch_unwind(AssertUnwindSafe(|| buffer.advance(1))).is_err());
}

#[test]
fn truncating_returns_the_back_of_the_data_to_the_room() {
    let mut buffer = StreamBuffer::with_read_size(R);
    read(&mut buffer, b"hello world");
    let address = buffer.data().as_ptr();
    buffer.truncate(20);
    assert_eq!(buffer.data(), b"hello world");
    buffer.truncate(5);
    assert_eq!(buffer.data(), b"hello");
    // Written again in place.
    read(&mut buffer, b", there");
    assert_eq!(buffer.data(), b"hello, there");
    assert_eq!(buffer.data().as_ptr(), address);
    buffer.advance(7);
    buffer.truncate(0);
    assert!(buffer.is_empty());
    assert_eq!((buffer.head, buffer.tail), (0, 0));
}

#[test]
fn truncating_never_writes_room_still_shared() {
    let mut buffer = StreamBuffer::with_read_size(R);
    let length = 3 * R / 2;
    read(&mut buffer, &vec![b'a'; length]);
    read(&mut buffer, b"rest");
    assert!(buffer.fence(0..length));
    let piece = buffer.share(&buffer.data()[..length]).expect("shared");
    buffer.truncate(10);
    assert_eq!(buffer.end, buffer.tail);
    read(&mut buffer, &[b'b'; 20]);
    assert_eq!(piece, vec![b'a'; length][..]);
    assert_eq!(&buffer.data()[..10], [b'a'; 10]);
    assert_eq!(&buffer.data()[10..], [b'b'; 20]);
    assert!(!shares(&buffer, &piece));
    // Fenced and shared with nobody, it is written in place.
    drop(piece);
    let mut buffer = StreamBuffer::with_read_size(R);
    read(&mut buffer, &vec![b'a'; length]);
    assert!(buffer.fence(0..length));
    let address = buffer.data().as_ptr();
    buffer.truncate(10);
    read(&mut buffer, b"b");
    assert_eq!(buffer.data().as_ptr(), address);
    assert_eq!(buffer.len(), 11);
}

#[test]
fn truncating_while_the_room_is_lent_commits_the_loan_after_the_data() {
    let mut input = StreamBuffer::with_read_size(R);
    read(&mut input, b"checked");
    let loan = input.lend(8);
    input.truncate(3);
    assert_eq!(input.data(), b"che");
    let (n, loan) = owned_read(loan, b"read");
    input.restore(loan, n);
    assert_eq!(input.data(), b"cheread");
    // Written back to where the loan starts, it is restored in place.
    let loan = input.lend(8);
    input.truncate(3);
    read(&mut input, b"cked");
    let (n, loan) = owned_read(loan, b"more");
    let address = loan.as_ref().as_ptr();
    input.restore(loan, n);
    assert_eq!(input.data(), b"checkedmore");
    assert_eq!(input.data()[7..].as_ptr(), address);
}

#[test]
fn the_room_offered_follows_the_read_size_the_limit_and_the_reservation() {
    let mut buffer = StreamBuffer::with_read_size(R);
    assert_eq!(buffer.spare().len(), R);
    assert_eq!(buffer.spare_up_to(3).len(), 3);
    assert!(buffer.spare_up_to(0).is_empty());
    buffer.reserve(R * 3);
    assert_eq!(buffer.spare().len(), R * 3);
    assert!(buffer.capacity() >= R * 3);
    buffer.set_read_size(7);
    assert_eq!(buffer.read_size(), 7);
    buffer.clear();
    assert_eq!(buffer.spare().len(), 7);
    // Filling past the room offered panics.
    let mut buffer = StreamBuffer::with_read_size(R);
    buffer.spare_up_to(4);
    assert!(catch_unwind(AssertUnwindSafe(|| buffer.filled(R + 1))).is_err());
    assert!(catch_unwind(|| StreamBuffer::with_read_size(0)).is_err());
    assert!(catch_unwind(AssertUnwindSafe(|| buffer.set_read_size(0))).is_err());
    assert_eq!(StreamBuffer::default().read_size(), StreamBuffer::READ_SIZE);
}

#[test]
fn small_pieces_are_copied_and_large_ones_shared() {
    let mut buffer = StreamBuffer::with_read_size(R);
    read(&mut buffer, &vec![1; R]);
    // Below the floor: a copy, and the storage is reused at once.
    let small = buffer.take_front(SHARE_FLOOR - 1);
    assert!(!shares(&buffer, &small));
    assert_eq!(buffer.split, 0);
    // At least the floor and half the storage: shared.
    let large = buffer.take_front(SHARE_FLOOR);
    assert!(shares(&buffer, &large));
    assert_eq!(small, vec![1; SHARE_FLOOR - 1]);
    // Above the floor but a small fraction of the storage: shared too,
    // while no storage the buffer moved off is held.
    let mut buffer = StreamBuffer::with_read_size(R * 4);
    read(&mut buffer, &vec![2; R * 4]);
    let piece = buffer.take_front(SHARE_FLOOR);
    assert!(shares(&buffer, &piece));
    assert!(buffer.take_front(0).is_empty());
    let all = buffer.take_front(usize::MAX);
    assert_eq!(all.len(), R * 4 - SHARE_FLOOR);
    assert!(StreamBuffer::new().take_front(10).is_empty());
}

// A read size four times `R`, so that the floor is a small part of it.
const F: usize = R * 4;

// Read a read size of bytes and keep the floor of it, a small part, shared
// freely, which holds the storage, so that the next read moves the buffer
// off it.
fn keep_free(buffer: &mut StreamBuffer, byte: u8) -> SharedBuffer {
    read(buffer, &vec![byte; buffer.read_size()]);
    let piece = buffer.take_front(SHARE_FLOOR);
    assert!(shares(buffer, &piece));
    assert!(!bounded(SHARE_FLOOR, buffer.capacity()));
    buffer.advance(buffer.len());
    piece
}

fn tracked(buffer: &StreamBuffer) -> usize {
    buffer
        .moved
        .as_deref()
        .map_or(0, |moved| moved.storage.len())
}

#[test]
fn small_fractions_are_copied_once_storage_moved_off_held_is_large() {
    let mut buffer = StreamBuffer::with_read_size(F);
    // Under the limit, a small part of the storage is shared.
    let mut kept = vec![keep_free(&mut buffer, 8)];
    for byte in 1..HELD_READS as u8 {
        assert!(buffer.shares_freely());
        kept.push(keep_free(&mut buffer, byte));
    }
    // The next read moves off the last: four reads held, the limit.
    read(&mut buffer, &vec![9; F]);
    assert_eq!(tracked(&buffer), HELD_READS);
    assert!(!buffer.shares_freely());
    assert_eq!(buffer.fence_floor(), F / 2);
    assert!(!buffer.fence(0..SHARE_FLOOR));
    let piece = buffer.take_front(SHARE_FLOOR);
    assert!(!shares(&buffer, &piece));
    // Half of the storage is still shared, and bounds what it keeps alive
    // itself: the storage is not tracked when it moves.
    let most = buffer.take_front(F / 2);
    assert!(shares(&buffer, &most));
    assert!(!buffer.shared_freely);
    // Once the pieces let go, the next move counts them, frees them, and the
    // buffer shares freely again; the storage half of which is still held is
    // kept to reuse, not counted.
    drop(kept);
    read(&mut buffer, &vec![10; F]);
    assert_eq!(tracked(&buffer), 1);
    assert_eq!(buffer.moved.as_deref().unwrap().held, 0);
    assert!(buffer.shares_freely());
    assert_eq!(buffer.fence_floor(), F / 2);
    assert_eq!(piece, vec![9; SHARE_FLOOR]);
    assert_eq!(most, vec![9; F / 2]);
}

#[test]
fn the_limit_follows_the_read_size_not_a_reservation() {
    let mut buffer = StreamBuffer::with_read_size(F);
    let kept: Vec<_> = (0..HELD_READS as u8)
        .map(|byte| keep_free(&mut buffer, byte))
        .collect();
    read(&mut buffer, &[1]);
    assert!(!buffer.shares_freely());
    buffer.set_read_size(F * 2);
    assert!(buffer.shares_freely());
    buffer.set_read_size(F);
    assert!(!buffer.shares_freely());
    buffer.reserve(F * 4);
    assert!(!buffer.shares_freely());
    // Clearing frees what nothing holds any more at once, so that an owner
    // clearing as it goes idle gives it back, and keeps tracking the rest.
    buffer.clear();
    assert_eq!(tracked(&buffer), HELD_READS);
    drop(kept);
    buffer.clear();
    assert!(buffer.moved.is_none());
    assert!(buffer.shares_freely());
}

#[test]
fn storage_freed_since_it_was_moved_off_is_reused_when_large_enough() {
    let mut buffer = StreamBuffer::with_read_size(F);
    let first = keep_free(&mut buffer, 1);
    read(&mut buffer, &[1]);
    let address = buffer.moved.as_deref().unwrap().storage[0]
        .storage
        .address
        .0;
    buffer.advance(1);
    let second = keep_free(&mut buffer, 2);
    assert_eq!(tracked(&buffer), 1);
    drop(first);
    // The next move takes the freed block, initialized, rather than
    // allocating.
    read(&mut buffer, &[3]);
    assert_eq!(buffer.base().0, address);
    assert_eq!(buffer.initialized, buffer.capacity());
    assert_eq!(tracked(&buffer), 1);
    // A freed block smaller than needed is freed, not reused, and the record
    // is kept for the storage the move gives up; a count with no move frees
    // the record.
    drop(second);
    assert!(buffer.sweep(Some(buffer.capacity() + 1)).is_none());
    assert_eq!(tracked(&buffer), 0);
    assert!(buffer.moved.is_some());
    buffer.sweep(None);
    assert!(buffer.moved.is_none());
}

#[test]
fn a_freed_block_larger_than_needed_is_reused_as_it_is() {
    // Storage grown for a large message, kept whole while the next is read
    // into new storage, is reused for the one after, however much larger
    // than the read size it is.
    let mut buffer = StreamBuffer::with_read_size(R);
    read(&mut buffer, &vec![1; F]);
    let large = buffer.take_front(usize::MAX);
    assert!(shares(&buffer, &large));
    let capacity = buffer.capacity();
    let address = buffer.base().0;
    read(&mut buffer, &[2]);
    assert_eq!(tracked(&buffer), 1);
    let small = buffer.take_front(usize::MAX);
    drop((large, small));
    let reused = buffer.sweep(Some(R));
    let (storage, initialized) = reused.expect("the large block, reused");
    assert_eq!(storage.address.0, address);
    assert_eq!(storage.length, capacity);
    assert_eq!(initialized, capacity);
}

#[test]
fn only_whole_heap_blocks_are_kept_to_reuse() {
    // A pool's slot moved off while a message kept whole holds it is not
    // kept: it goes back to its pool once let go.
    let pool = pool(2);
    let mut buffer = StreamBuffer::with_read_size(R).with_provider(pool.clone());
    let piece = keep_whole(&mut buffer, 1);
    read(&mut buffer, &[1]);
    assert_eq!(tracked(&buffer), 0);
    drop(piece);
    // Nor is a loan's storage, which its lender keeps: a borrowed buffer
    // shares nothing, and moving off the loan tracks nothing.
    let mut lender = StreamBuffer::with_read_size(R * 4);
    let mut target = StreamBuffer::with_read_size(R);
    lender.lend_to(&mut target);
    read(&mut target, &vec![2; R]);
    let piece = target.take_front(usize::MAX);
    assert!(!shares(&target, &piece));
    read(&mut target, &vec![2; R * 8]);
    assert!(target.moved.is_none());
    drop(piece);
    // Nor a window of a block other than all of it, as a provider gives.
    let buffer = {
        let mut buffer = StreamBuffer::with_read_size(R);
        read(&mut buffer, &[3]);
        buffer
    };
    let window = OwnedBuffer::from_parts(
        buffer.storage.owner.share(),
        buffer.storage.address,
        buffer.storage.length - 1,
        0,
        0,
    );
    assert!(reusable(&buffer.storage));
    assert!(!reusable(&window));
    drop(window);
}

#[test]
fn a_loan_holding_what_is_reserved_does_not_grow_the_storage() {
    // The rest of a message whose length is known fits after the data: the
    // loan is the room there is, not a read size more.
    let mut buffer = StreamBuffer::with_read_size(R);
    read(&mut buffer, &vec![1; R]);
    buffer.reserve(F);
    read(&mut buffer, &vec![2; F - R / 2]);
    let capacity = buffer.capacity();
    let left = buffer.end - buffer.tail;
    buffer.reserve(R / 2);
    assert!((R / 2..R).contains(&left));
    let loan = buffer.lend(usize::MAX);
    assert_eq!(loan.length, left);
    assert_eq!(buffer.capacity(), capacity);
    buffer.restore(loan, R / 2);
    // With nothing reserved, a loan is of the read size, as before.
    buffer.reserve(0);
    let loan = buffer.lend(usize::MAX);
    assert_eq!(loan.length, R);
    drop(loan);
}

#[test]
fn storage_shrunk_while_held_is_not_kept_to_reuse() {
    // Grown storage goes unneeded; the emptying that shrinks it comes while
    // a loan holds it, so it is released, and never taken back once the
    // loan lets go.
    let mut buffer = StreamBuffer::with_read_size(R);
    read(&mut buffer, &vec![1; R * 32]);
    buffer.advance(buffer.len());
    let grown = buffer.capacity();
    assert!((R * 32..=KEPT_LIMIT).contains(&grown));
    for _ in 0..SHRINK_AFTER - 1 {
        read(&mut buffer, &[1]);
        buffer.advance(1);
    }
    assert_eq!(buffer.capacity(), grown);
    read(&mut buffer, &[1]);
    let loan = buffer.lend(usize::MAX);
    buffer.advance(1);
    assert_eq!(buffer.capacity(), 0);
    assert_eq!(tracked(&buffer), 0);
    drop(loan);
    read(&mut buffer, &[2]);
    assert!(buffer.capacity() <= R * 2);
    // Nor, though counted, is storage the shrinking emptying releases while
    // a piece shared freely holds it.
    read(&mut buffer, &vec![1; R * 32]);
    buffer.advance(buffer.len());
    let grown = buffer.capacity();
    assert!((R * 32..=KEPT_LIMIT).contains(&grown));
    for _ in 0..SHRINK_AFTER - 1 {
        read(&mut buffer, &[1]);
        buffer.advance(1);
    }
    assert_eq!(buffer.capacity(), grown);
    read(&mut buffer, &[2; 600]);
    let piece = buffer.take_front(600);
    assert_eq!(buffer.capacity(), 0);
    assert_eq!(tracked(&buffer), 1);
    assert!(buffer.moved.as_deref().unwrap().storage[0].counted);
    drop(piece);
    read(&mut buffer, &[3]);
    assert!(buffer.capacity() <= R * 2);
    // Nor is storage `adopt` or `clear` releases while a message kept whole
    // holds it.
    let piece = keep_whole(&mut buffer, 3);
    buffer.adopt(vec![4; R]);
    assert_eq!(tracked(&buffer), 0);
    drop(piece);
    let mut buffer = StreamBuffer::with_read_size(R);
    read(&mut buffer, &vec![5; R * 4]);
    let piece = buffer.take_front(buffer.len() - 1);
    assert!(shares(&buffer, &piece));
    assert!(buffer.capacity() > R * 2);
    buffer.clear();
    assert_eq!(buffer.capacity(), 0);
    assert_eq!(tracked(&buffer), 0);
    drop(piece);
}

#[test]
fn storage_grown_and_moved_off_while_unneeded_is_not_kept_to_reuse() {
    // Grown storage goes unneeded for a few emptyings; then a piece shared
    // freely and a change in place move the data to storage of the read
    // size. The grown block is counted while the piece holds it, but never
    // reused: the next move, for a message kept whole, takes new storage.
    let mut buffer = StreamBuffer::with_read_size(R);
    read(&mut buffer, &vec![1; R * 32]);
    buffer.advance(buffer.len());
    let grown = buffer.capacity();
    assert!((R * 32..=KEPT_LIMIT).contains(&grown));
    for _ in 0..4 {
        read(&mut buffer, &[1]);
        buffer.advance(1);
    }
    read(&mut buffer, &[2; 600 + 10]);
    assert!(buffer.fence(0..600));
    let piece = buffer.share(&buffer.data()[..600]).unwrap();
    buffer.data_mut()[0] = 9;
    assert!(buffer.capacity() <= R * 2);
    assert_eq!(tracked(&buffer), 1);
    let entry = &buffer.moved.as_deref().unwrap().storage[0];
    assert!(entry.counted && !entry.reusable);
    drop(piece);
    buffer.advance(buffer.len());
    let whole = keep_whole(&mut buffer, 5);
    read(&mut buffer, &[6]);
    assert!(buffer.capacity() <= R * 2);
    drop(whole);
    // Storage grown and still needed, as for the next large message, is
    // kept to reuse when a message kept whole holds it.
    let mut buffer = StreamBuffer::with_read_size(R);
    read(&mut buffer, &vec![3; R * 8]);
    let large = buffer.take_front(usize::MAX);
    assert!(shares(&buffer, &large));
    read(&mut buffer, &[4]);
    assert!(buffer.moved.as_deref().unwrap().storage[0].reusable);
    drop(large);
}

#[test]
fn room_made_in_place_does_not_make_unneeded_storage_reusable() {
    // A grown block goes unneeded for small messages a writer holds until
    // the next read; once they let go, room is made in place, which does
    // not make the block needed. A piece shared freely and a change in
    // place then move it off: it is not reused.
    let mut buffer = StreamBuffer::with_read_size(R);
    read(&mut buffer, &vec![1; R * 3]);
    buffer.advance(buffer.len());
    let grown = buffer.capacity();
    assert!(grown > R * 2 && grown <= KEPT_LIMIT);
    while buffer.capacity() - buffer.tail >= 610 {
        read(&mut buffer, &[3; 600]);
        let piece = buffer.take_front(600);
        assert!(shares(&buffer, &piece));
        drop(piece);
    }
    assert!(buffer.idle > 0 && buffer.idle < SHRINK_AFTER);
    assert!(!buffer.needed);
    assert_eq!(buffer.capacity(), grown);
    read(&mut buffer, &[2; 600 + 10]);
    assert_eq!(buffer.capacity(), grown);
    assert!(!buffer.needed);
    assert!(buffer.fence(0..600));
    let piece = buffer.share(&buffer.data()[..600]).unwrap();
    buffer.data_mut()[0] = 9;
    assert!(!buffer.moved.as_deref().unwrap().storage[0].reusable);
    drop(piece);
    buffer.advance(buffer.len());
    let whole = keep_whole(&mut buffer, 5);
    read(&mut buffer, &[6]);
    assert!(buffer.capacity() <= R * 2);
    drop(whole);
}

#[test]
fn a_move_out_of_unneeded_storage_takes_storage_of_the_size_needed() {
    // A grown block goes unneeded; room made in place restarts the count of
    // emptyings, but a move out of the block, with pieces holding it, takes
    // storage of the size the data needs, not the block's: so that a second
    // move before the next emptying keeps no grown block to reuse.
    let mut buffer = StreamBuffer::with_read_size(R);
    read(&mut buffer, &vec![1; R * 3]);
    buffer.advance(buffer.len());
    let grown = buffer.capacity();
    assert!(grown > R * 2 && grown <= KEPT_LIMIT);
    while buffer.capacity() - buffer.tail >= 610 {
        read(&mut buffer, &[3; 600]);
        drop(buffer.take_front(600));
    }
    assert!(!buffer.needed && buffer.idle > 0);
    read(&mut buffer, &[2; 610]);
    assert!(!buffer.needed && buffer.idle == 0);
    assert!(buffer.fence(0..600));
    let first = buffer.share(&buffer.data()[..600]).unwrap();
    buffer.advance(600);
    read(&mut buffer, &vec![4; 3000]);
    buffer.advance(2910);
    let before = buffer.base().0;
    read(&mut buffer, &vec![4; 1024]);
    assert_ne!(buffer.base().0, before);
    assert!(buffer.capacity() <= R * 2);
    let rest = 2048 - buffer.len();
    read(&mut buffer, &vec![4; rest]);
    assert!(buffer.fence(0..2048));
    let second = buffer.share(&buffer.data()[..2048]).unwrap();
    buffer.data_mut()[0] = 9;
    drop((first, second));
    buffer.advance(buffer.len());
    let whole = keep_whole(&mut buffer, 5);
    read(&mut buffer, &vec![6; 2 * R]);
    assert!(buffer.capacity() < grown);
    drop(whole);
}

#[test]
fn storage_of_the_read_size_lends_a_whole_read_under_a_small_reservation() {
    // The room there is holds what is reserved, but the storage is of the
    // read size: the loan is a whole read, the data compacted to the front,
    // since a reader given less may copy what it reads through its own
    // buffer.
    let mut buffer = StreamBuffer::with_read_size(R);
    read(&mut buffer, &vec![1; R - 100]);
    buffer.advance(R - 200);
    buffer.reserve(40);
    assert!(buffer.end - buffer.tail >= 40);
    let loan = buffer.lend(usize::MAX);
    assert_eq!(loan.length, R);
    buffer.restore(loan, 0);
    assert_eq!(buffer.data(), vec![1; 100]);
}

#[test]
fn a_small_piece_fenced_to_keep_is_copied_and_half_a_read_is_shared_freely() {
    // While the buffer shares freely, a piece fenced to keep shorter than
    // half the read size is declined, to be copied, rather than holding its
    // block; one of at least half the read size is shared, however small a
    // part of grown storage it is.
    let mut buffer = StreamBuffer::with_read_size(F);
    read(&mut buffer, &vec![1; F]);
    assert!(buffer.shares_freely());
    assert_eq!(buffer.fence_floor(), F / 2);
    assert!(!buffer.fence(0..SHARE_FLOOR));
    assert!(!buffer.fence(0..F / 2 - 1));
    assert!(buffer.share(&buffer.data()[..SHARE_FLOOR]).is_none());
    buffer.advance(F);
    let mut buffer = StreamBuffer::with_read_size(R);
    read(&mut buffer, &vec![2; F * 2]);
    assert!(buffer.capacity() >= F * 2 && buffer.shares_freely());
    assert_eq!(buffer.fence_floor(), SHARE_FLOOR.max(R / 2));
    assert!(!buffer.fence(0..R / 2 - 1));
    assert!(buffer.fence(0..R / 2));
    let piece = buffer.share(&buffer.data()[..R / 2]).unwrap();
    assert!(shares(&buffer, &piece));
    assert!(!bounded(R / 2, buffer.capacity()));
    assert!(buffer.shared_freely);
    drop(piece);
    // The floor bounds what `fence` fences in every state: small storage,
    // a loan out, and sharing by the half.
    for (read_size, data) in [(R, R / 2 + 10), (F, F), (R, F * 2), (F * 4, F)] {
        let mut buffer = StreamBuffer::with_read_size(read_size);
        read(&mut buffer, &vec![3; data]);
        let loan = buffer.lend(16);
        for length in SHARE_FLOOR - 1..buffer.len() {
            if buffer.fence(0..length) {
                assert!(
                    length >= buffer.fence_floor(),
                    "{read_size} {data} {length}"
                );
            }
        }
        buffer.restore(loan, 0);
    }
}

#[test]
fn a_loan_short_of_what_is_reserved_makes_room_and_lend_to_lends_the_room_there_is() {
    // Room short of the reservation grows the storage as before: the
    // reservation is made, then filled, leaving less than it.
    let mut buffer = StreamBuffer::with_read_size(R);
    buffer.reserve(R * 2);
    read(&mut buffer, &vec![1; R * 2 - 8]);
    assert_eq!(buffer.end - buffer.tail, 8);
    let loan = buffer.lend(usize::MAX);
    assert_eq!(loan.length, R * 2);
    buffer.restore(loan, 0);
    // A loan to another buffer under a reservation the room holds is that
    // room, never empty; a reader needing more moves off it, and the
    // lender copies.
    let mut input = StreamBuffer::with_read_size(R * 4);
    input.reserve(R * 16);
    read(&mut input, &vec![1; R * 16 - 100]);
    assert_eq!(input.capacity(), R * 16);
    input.reserve(40);
    let mut target = StreamBuffer::new();
    input.lend_to(&mut target);
    assert_eq!(target.end, 100);
    read(&mut target, &[2; 200]);
    assert!(!input.restore_from(&mut target));
}

#[test]
fn storage_past_the_ceiling_shares_only_by_the_half() {
    // Storage over 64 KiB, and over four reads, is shared only by the half,
    // however little is held: a piece kept pins at most twice its length.
    let mut buffer = StreamBuffer::with_read_size(R);
    read(&mut buffer, &vec![1; FREE_CEILING + 1]);
    assert!(buffer.capacity() > FREE_CEILING.max(4 * R));
    assert!(!buffer.shares_freely());
    let small = buffer.take_front(SHARE_FLOOR);
    assert!(!shares(&buffer, &small));
    let capacity = buffer.capacity();
    let room = buffer.end - buffer.tail;
    read(&mut buffer, &vec![1; room]);
    assert_eq!(buffer.capacity(), capacity);
    // Taking all of it would empty the buffer, which releases storage past
    // the limit on what is kept.
    let half = buffer.take_front(buffer.len() - 1);
    assert!(shares(&buffer, &half));
    // Four reads past 64 KiB raise it.
    let mut buffer = StreamBuffer::with_read_size(FREE_CEILING / 2);
    read(&mut buffer, &vec![1; FREE_CEILING + 1]);
    assert!(buffer.capacity() <= 4 * (FREE_CEILING / 2));
    assert!(buffer.shares_freely());
}

// Read a read size of bytes and keep all of it, shared by the half, as a
// message kept whole is.
fn keep_whole(buffer: &mut StreamBuffer, byte: u8) -> SharedBuffer {
    read(buffer, &vec![byte; buffer.read_size()]);
    let piece = buffer.take_front(usize::MAX);
    assert!(shares(buffer, &piece));
    piece
}

#[test]
fn storage_a_message_kept_whole_lets_go_of_is_reused() {
    // As a writer holds each message until the next is read: the buffer
    // alternates between two blocks, allocating no third.
    let mut buffer = StreamBuffer::with_read_size(F);
    let mut last = keep_whole(&mut buffer, 0);
    let mut bases = Vec::new();
    for byte in 1..40 {
        let next = keep_whole(&mut buffer, byte);
        drop(core::mem::replace(&mut last, next));
        bases.push(buffer.base().0);
        assert!(tracked(&buffer) <= REUSED);
        assert_eq!(buffer.moved.as_deref().unwrap().held, 0);
        assert!(buffer.shares_freely());
    }
    bases.sort();
    bases.dedup();
    assert_eq!(bases.len(), 2);
    // Storage kept to reuse is never more than `REUSED`, however many
    // messages are held.
    let held: Vec<_> = (0..8).map(|byte| keep_whole(&mut buffer, byte)).collect();
    read(&mut buffer, &[1]);
    assert_eq!(tracked(&buffer), REUSED);
    // Released storage is never kept to reuse: a buffer clearing gives it
    // back.
    drop((held, last));
    buffer.clear();
    assert!(buffer.moved.is_none());
}

#[test]
fn short_lived_pieces_never_fill_the_record() {
    // Adopted chunks, each a piece shared freely and dropped at once, and
    // one piece kept for good every eight: the record is counted before it
    // would overflow, and the buffer keeps sharing freely.
    let mut buffer = StreamBuffer::with_read_size(F * 16);
    let mut kept = Vec::new();
    for byte in 0..64u8 {
        buffer.adopt(vec![byte; F]);
        let piece = buffer.take_front(SHARE_FLOOR);
        assert!(shares(&buffer, &piece));
        if byte % 8 == 0 {
            kept.push(piece);
        }
        buffer.advance(buffer.len());
    }
    buffer.adopt(vec![1; F]);
    assert!(!buffer.moved.as_deref().unwrap().untracked);
    assert!(buffer.shares_freely());
    drop(kept);
}

#[test]
fn heap_storage_a_pool_falls_back_to_and_storage_shrunk_past_the_limit_are_tracked() {
    // The pool's only slot is held: the buffer moves to a heap block, shares
    // from it freely, and tracks it as it moves on.
    let pool = SlotPool::new(1, F).unwrap();
    let slot = pool.try_acquire().unwrap();
    let mut buffer = StreamBuffer::with_read_size(F).with_provider(pool.clone());
    let piece = keep_free(&mut buffer, 1);
    assert!(matches!(*buffer.storage.owner, Owner::Block(_)));
    read(&mut buffer, &[1]);
    assert_eq!(tracked(&buffer), 1);
    assert!(buffer.moved.as_deref().unwrap().storage[0].counted);
    drop((piece, slot));
    // Storage past the limit on what is kept is released as the data
    // empties, and tracked while a piece shared freely holds it.
    // A read size of half the limit, so that four reads, over the limit,
    // are what the buffer shares freely from.
    let mut buffer = StreamBuffer::with_read_size(KEPT_LIMIT / 2);
    read(&mut buffer, &vec![2; KEPT_LIMIT + 1]);
    let piece = buffer.take_front(SHARE_FLOOR);
    assert!(shares(&buffer, &piece));
    buffer.advance(buffer.len());
    assert_eq!(buffer.capacity(), 0);
    assert_eq!(tracked(&buffer), 1);
    assert!(!buffer.shares_freely());
    drop(piece);
}

#[test]
fn storage_let_go_is_freed_by_the_second_count_after_a_move() {
    let mut buffer = StreamBuffer::with_read_size(F);
    let kept: Vec<_> = (0..2).map(|byte| keep_free(&mut buffer, byte)).collect();
    read(&mut buffer, &[1]);
    assert_eq!(tracked(&buffer), 2);
    assert!(buffer.shares_freely());
    drop(kept);
    // The storage is counted again every `SHRINK_AFTER` emptyings, though
    // the buffer moves no more: the first count after a move keeps blocks
    // nothing holds to reuse, uncounted, and the next frees them.
    for _ in 1..SHRINK_AFTER {
        buffer.advance(buffer.len());
        assert_eq!(tracked(&buffer), 2);
        read(&mut buffer, &[1]);
    }
    buffer.advance(1);
    let moved = buffer.moved.as_deref().unwrap();
    assert_eq!(moved.held, 0);
    assert!(
        moved
            .storage
            .iter()
            .all(|kept| kept.reusable && !kept.counted)
    );
    assert!(moved.storage.len() <= REUSED);
    for _ in 0..SHRINK_AFTER {
        read(&mut buffer, &[1]);
        buffer.advance(1);
    }
    assert!(buffer.moved.is_none());
}

#[test]
fn storage_released_while_held_is_tracked_and_past_the_limit_for_good() {
    // Each adopted vector is released, held by a piece shared freely, as
    // the next is adopted.
    let mut buffer = StreamBuffer::with_read_size(F * 16);
    let mut kept = Vec::new();
    for byte in 0..=HELD_TRACKED as u8 {
        buffer.adopt(vec![byte; F]);
        let piece = buffer.take_front(SHARE_FLOOR);
        assert!(shares(&buffer, &piece));
        kept.push(piece);
        buffer.advance(buffer.len());
        assert!(buffer.shares_freely());
    }
    buffer.adopt(vec![1; F]);
    let moved = buffer.moved.as_deref().unwrap();
    assert!(moved.untracked);
    assert_eq!(moved.storage.len(), HELD_TRACKED);
    assert!(!buffer.shares_freely());
    // What went untracked may stay held: the buffer never shares freely
    // again.
    drop(kept);
    buffer.clear();
    assert_eq!(tracked(&buffer), 0);
    assert!(!buffer.shares_freely());
    // Storage cleared or shrunk while held is tracked too.
    let mut buffer = StreamBuffer::with_read_size(F);
    buffer.reserve(F * 4);
    read(&mut buffer, &vec![1; F * 4]);
    let piece = buffer.take_front(SHARE_FLOOR);
    assert!(shares(&buffer, &piece));
    buffer.clear();
    assert_eq!(tracked(&buffer), 1);
    drop(piece);
}

#[test]
fn a_pools_slots_and_loans_are_never_tracked() {
    let pool = SlotPool::new(4, F).unwrap();
    let mut buffer = StreamBuffer::with_read_size(F).with_provider(pool.clone());
    let kept: Vec<_> = (0..2).map(|byte| keep_free(&mut buffer, byte)).collect();
    read(&mut buffer, &[1]);
    assert!(buffer.moved.is_none());
    drop(kept);
    // A target keeps what it tracked when lent to, under the loan's read
    // size, and tracks its own storage that pieces hold as the loan takes
    // its place.
    let mut input = StreamBuffer::with_read_size(F);
    read(&mut input, &[1]);
    let mut target = StreamBuffer::with_read_size(F);
    let held = keep_free(&mut target, 1);
    read(&mut target, &vec![2; F]);
    let own = target.take_front(SHARE_FLOOR);
    assert_eq!(tracked(&target), 1);
    input.lend_to(&mut target);
    assert_eq!(tracked(&target), 2);
    assert!(target.borrowed);
    // Its pieces of the loan are not shared, and the loan is not tracked
    // when the target moves off it.
    read(&mut target, &vec![3; F * 2]);
    assert!(!target.borrowed);
    assert_eq!(tracked(&target), 2);
    drop((held, own));
}

#[test]
fn a_block_kept_to_reuse_outlives_writes_without_a_move_while_its_storage_is_needed() {
    // As HTTP/2's output while backlogs come and go: a backlog moves the
    // buffer off its block, writes its writer keeps up with then reuse the
    // new block in place for counts on end, and the next backlog takes the
    // first block back rather than allocating.
    const W: usize = R * 4 + 100;
    let mut buffer = StreamBuffer::with_read_size(R);
    buffer.extend(&vec![1; W]);
    let first = buffer.take_front(W);
    let old = first.as_ref().as_ptr();
    buffer.extend(&vec![2; W]);
    let second = buffer.take_front(W);
    let new = second.as_ref().as_ptr();
    assert_ne!(old, new);
    drop((first, second));
    for byte in 0..SHRINK_AFTER * 3 {
        buffer.extend(&vec![byte; W]);
        let piece = buffer.take_front(W);
        assert_eq!(piece.as_ref().as_ptr(), new);
        drop(piece);
    }
    assert!(buffer.needed);
    let moved = buffer.moved.as_deref().unwrap();
    assert_eq!(moved.storage.len(), 1);
    assert!(moved.storage[0].reusable && !moved.storage[0].counted);
    buffer.extend(&vec![3; W]);
    let held = buffer.take_front(W);
    buffer.extend(&vec![4; W]);
    assert_eq!(buffer.data().as_ptr(), old);
    drop(held);
    buffer.advance(W);
    // Once its storage is no longer needed, it shrinks, and the block is
    // freed.
    for _ in 0..SHRINK_AFTER * 4 {
        buffer.extend(&[1]);
        buffer.advance(1);
    }
    assert!(buffer.capacity() <= R * 2);
    assert!(buffer.moved.is_none());
}

#[test]
fn a_block_freed_by_the_next_emptying_is_kept_for_the_next_move() {
    // As HTTP/2's output sends each write's block whole: a write fills a
    // block and is shared whole, the next write moves off it while its
    // frames are queued, and they are sent before the buffer has emptied
    // 16 times without moving again. The count then finds the block free;
    // while the storage is needed it keeps it, and the next move takes it
    // back rather than allocating.
    const W: usize = R * 4 + 100;
    let mut buffer = StreamBuffer::with_read_size(R);
    buffer.extend(&vec![1; W]);
    let first = buffer.take_front(W);
    buffer.extend(&vec![2; W]);
    let old = first.as_ref().as_ptr();
    let second = buffer.take_front(W);
    drop(first);
    drop(second);
    for byte in 0..SHRINK_AFTER {
        buffer.extend(&vec![byte; R * 3]);
        buffer.advance(R * 3);
    }
    assert!(buffer.needed);
    let entry = &buffer.moved.as_deref().unwrap().storage[0];
    assert!(entry.reusable && !entry.counted);
    let third = buffer.take_front(0);
    buffer.extend(&vec![3; W]);
    let held = buffer.take_front(W);
    buffer.extend(&vec![4; W]);
    assert_eq!(buffer.data().as_ptr(), old);
    drop((third, held));
    // Once `SHRINK_AFTER` emptyings move nothing, the count frees it.
    let mut buffer = StreamBuffer::with_read_size(R);
    buffer.extend(&vec![1; W]);
    let first = buffer.take_front(W);
    buffer.extend(&vec![2; W]);
    let second = buffer.take_front(W);
    drop((first, second));
    for _ in 0..SHRINK_AFTER {
        buffer.extend(&[1]);
        buffer.advance(1);
    }
    assert!(buffer.moved.is_some());
    for _ in 0..SHRINK_AFTER {
        buffer.extend(&[1]);
        buffer.advance(1);
    }
    assert!(buffer.moved.is_none());
    // `clear`, the owner done, frees it at once.
    let mut buffer = StreamBuffer::with_read_size(R);
    buffer.extend(&vec![1; W]);
    let first = buffer.take_front(W);
    buffer.extend(&vec![2; W]);
    let second = buffer.take_front(W);
    drop((first, second));
    buffer.clear();
    assert!(buffer.moved.is_none());
}

#[test]
fn a_pool_slot_moved_off_returns_to_its_pool_when_its_last_piece_drops() {
    // As HTTP/2 input reads each frame into a pool's slot and hands it on:
    // the buffer moves off slots pieces still hold, again and again. Each
    // goes back to the pool as its last piece drops, not at a later move,
    // so that the pool always has a slot free and every piece is shared.
    let pool = SlotPool::new(4, F).unwrap();
    let mut buffer = StreamBuffer::with_read_size(F).with_provider(pool.clone());
    for byte in 0..200u8 {
        read(&mut buffer, &vec![byte; F]);
        let piece = buffer.take_front(F);
        assert!(shares(&buffer, &piece));
        assert_eq!(piece.as_ref()[0], byte);
        // The next read moves off the slot the piece holds.
        read(&mut buffer, &[byte]);
        buffer.advance(1);
        assert!(buffer.moved.is_none());
        assert_eq!(pool.available_count(), 2);
        drop(piece);
        assert_eq!(pool.available_count(), 3);
    }
}

#[test]
fn a_providers_windows_are_shared_only_by_the_half() {
    let mut buffer = StreamBuffer::with_read_size(F).with_provider(crate::Layer::new(
        crate::Heap,
        16,
        0,
        usize::MAX,
    ));
    read(&mut buffer, &vec![1; F]);
    assert!(!buffer.shares_freely());
    let piece = buffer.take_front(SHARE_FLOOR);
    assert!(!shares(&buffer, &piece));
    assert!(!buffer.fence(0..SHARE_FLOOR));
}

#[test]
fn shared_data_is_never_overwritten_and_the_storage_is_reclaimed() {
    let mut buffer = StreamBuffer::with_read_size(R);
    read(&mut buffer, &vec![1; R]);
    let base = buffer.base().0;
    let taken = buffer.take_front(R);
    assert!(buffer.is_empty());
    // The storage is held by the piece, so the next read moves on.
    read(&mut buffer, &vec![2; R]);
    assert_ne!(buffer.base().0, base);
    assert_eq!(taken, vec![1; R]);
    // Shared within storage that has room: the buffer writes after it.
    let mut buffer = StreamBuffer::with_read_size(R);
    buffer.reserve(R * 2);
    read(&mut buffer, &vec![3; R]);
    let piece = buffer.take_front(R);
    let base = buffer.base().0;
    read(&mut buffer, &vec![4; R]);
    assert_eq!(buffer.base().0, base);
    assert_eq!(piece, vec![3; R]);
    // Emptied while the piece is held, the head slides on; dropped, the next
    // emptying starts again at the front.
    buffer.advance(R);
    assert_eq!(buffer.head, R * 2);
    drop(piece);
    read(&mut buffer, b"x");
    buffer.advance(1);
    assert_eq!((buffer.head, buffer.split), (0, 0));
}

#[test]
fn a_unique_block_compacts_and_grows_in_place() {
    let mut buffer = StreamBuffer::with_read_size(R);
    read(&mut buffer, &vec![5; R]);
    buffer.advance(R - 4);
    // Room the block has once the four bytes move to its front.
    let base = buffer.base().0;
    assert_eq!(buffer.spare_up_to(R - 4).len(), R - 4);
    assert_eq!(buffer.base().0, base);
    assert_eq!(buffer.head, 0);
    assert_eq!(buffer.data(), [5; 4]);
    // Room beyond the block: it grows, keeping the data.
    buffer.reserve(R * 8);
    assert!(buffer.capacity() >= R * 8 + 4);
    assert_eq!(buffer.data(), [5; 4]);
}

#[test]
fn a_block_compacts_only_data_no_longer_than_the_room_before_it() {
    // Data longer than the room before it stays where it is, and the block
    // grows after it.
    let mut buffer = StreamBuffer::with_read_size(R);
    read(
        &mut buffer,
        &(0..R as u32).map(|i| i as u8).collect::<Vec<_>>(),
    );
    buffer.advance(R / 4);
    buffer.reserve(R);
    assert_eq!(buffer.head, R / 4);
    assert!(buffer.capacity() >= R * 2);
    let expected: Vec<u8> = (R as u32 / 4..R as u32).map(|i| i as u8).collect();
    assert_eq!(buffer.data(), expected);
    // Data no longer than the room before it moves to the front, and the
    // block grows only if the room still does not fit.
    buffer.advance(R / 2);
    let capacity = buffer.capacity();
    let length = buffer.len();
    buffer.reserve(capacity - length);
    assert_eq!(buffer.head, 0);
    assert_eq!(buffer.capacity(), capacity);
    assert_eq!(buffer.data(), &expected[R / 2..]);
    buffer.reserve(capacity);
    assert_eq!(buffer.head, 0);
    assert!(buffer.capacity() >= capacity + length);
    assert_eq!(buffer.data(), &expected[R / 2..]);
}

#[test]
fn data_accumulated_in_pieces_moves_a_bounded_number_of_times() {
    // A large message assembled from pieces, with a little consumed before
    // it each time, as a decoder assembling a frame across reads does: it is
    // never moved to the front while it is longer than what was consumed.
    let mut buffer = StreamBuffer::with_read_size(R);
    let mut moves = 0;
    read(&mut buffer, &[1; 64]);
    buffer.advance(16);
    for _ in 0..64 {
        let head = buffer.head;
        buffer.extend(&[2; R / 2]);
        if buffer.head < head {
            moves += 1;
        }
    }
    assert_eq!(moves, 0);
    assert_eq!(buffer.len(), 48 + 64 * (R / 2));
}

// Storage too large for a block fails before the block is touched, so the
// buffer keeps its data and frees its storage once.
#[test]
fn growth_too_large_for_a_block_panics_and_leaves_the_buffer_whole() {
    let mut buffer = StreamBuffer::with_read_size(R);
    buffer.extend(b"x");
    assert!(catch_unwind(AssertUnwindSafe(|| buffer.reserve(1 << 40))).is_err());
    assert_eq!(buffer.data(), b"x");
    buffer.set_read_size(usize::MAX / 2);
    assert!(catch_unwind(AssertUnwindSafe(|| buffer.spare().len())).is_err());
    assert_eq!(buffer.data(), b"x");
    buffer.set_read_size(R);
    read(&mut buffer, b"y");
    assert_eq!(buffer.data(), b"xy");
    assert!(catch_unwind(AssertUnwindSafe(|| buffer.size_for(usize::MAX, 1))).is_err());
}

#[test]
fn an_emptied_buffer_returns_storage_grown_past_twice_its_read_size() {
    let mut buffer = StreamBuffer::with_read_size(R);
    buffer.reserve(R * 8);
    read(&mut buffer, &vec![6; R * 8]);
    buffer.reserve(0);
    // Needed by the data it held, it is kept while large data keeps coming.
    buffer.advance(R * 8);
    let grown = buffer.capacity();
    assert!(grown >= R * 8);
    for _ in 0..SHRINK_AFTER * 2 {
        read(&mut buffer, &vec![6; R * 4]);
        buffer.advance(R * 4);
        assert_eq!(buffer.capacity(), grown);
    }
    // Once small data has emptied it enough times in a row, it returns to
    // the read size.
    for _ in 0..SHRINK_AFTER - 1 {
        read(&mut buffer, &[1; 8]);
        buffer.advance(8);
        assert_eq!(buffer.capacity(), grown);
    }
    // Large data again starts the count afresh.
    read(&mut buffer, &vec![6; R * 4]);
    buffer.advance(R * 4);
    for _ in 0..SHRINK_AFTER - 1 {
        read(&mut buffer, &[1; 8]);
        buffer.advance(8);
    }
    assert_eq!(buffer.capacity(), grown);
    read(&mut buffer, &[1; 8]);
    buffer.advance(8);
    assert!(buffer.capacity() < R * 2);
    // Storage past the limit on what is kept returns at once.
    buffer.reserve(KEPT_LIMIT + R);
    read(&mut buffer, &[2; 8]);
    buffer.reserve(0);
    buffer.advance(8);
    assert!(buffer.capacity() < R * 2);
    // Held by a shared piece, storage past the limit is released instead,
    // and storage within it kept, written after the piece.
    buffer.reserve(KEPT_LIMIT + R);
    read(&mut buffer, &vec![7; KEPT_LIMIT + R]);
    buffer.reserve(0);
    let piece = buffer.take_front(KEPT_LIMIT + R);
    assert_eq!(buffer.capacity(), 0);
    assert_eq!(piece, vec![7; KEPT_LIMIT + R]);
    buffer.reserve(R * 8);
    read(&mut buffer, &vec![7; R * 4]);
    buffer.reserve(0);
    let piece = buffer.take_front(R * 4);
    let kept = buffer.capacity();
    assert!(kept >= R * 8);
    for _ in 0..SHRINK_AFTER - 1 {
        read(&mut buffer, &[3; 8]);
        buffer.advance(8);
    }
    assert_eq!(buffer.capacity(), kept);
    read(&mut buffer, &[3; 8]);
    buffer.advance(8);
    assert_eq!(buffer.capacity(), 0);
    assert_eq!(piece, vec![7; R * 4]);
    // Reserved room is kept.
    let mut buffer = StreamBuffer::with_read_size(R);
    buffer.reserve(R * 8);
    read(&mut buffer, &[8; 4]);
    buffer.advance(4);
    assert!(buffer.capacity() >= R * 8);
}

#[test]
fn heap_loans_restore_in_place_or_by_copy() {
    let mut buffer = StreamBuffer::with_read_size(R);
    read(&mut buffer, b"ab");
    let loan = buffer.lend(usize::MAX);
    assert_eq!(loan.as_ref().len(), R);
    let (n, loan) = owned_read(loan, b"cd");
    buffer.restore(loan, n);
    assert_eq!(buffer.data(), b"abcd");
    assert_eq!(buffer.end, buffer.capacity());
    // Writing while lent moves the data; the loan is then copied in.
    let loan = buffer.lend(8);
    assert_eq!(loan.as_ref().len(), 8);
    read(&mut buffer, b"ef");
    let (n, loan) = owned_read(loan, b"gh");
    buffer.restore(loan, n);
    assert_eq!(buffer.data(), b"abcdefgh");
    // Cleared while lent, the loan is still restored in place.
    let loan = buffer.lend(usize::MAX);
    buffer.clear();
    let (n, loan) = owned_read(loan, b"ij");
    buffer.restore(loan, n);
    assert_eq!(buffer.data(), b"ij");
    // Restoring nothing ends the loan.
    let loan = buffer.lend(usize::MAX);
    buffer.restore(loan, 0);
    assert_eq!(buffer.end, buffer.capacity());
    assert!(
        catch_unwind(AssertUnwindSafe(|| {
            let loan = buffer.lend(1);
            buffer.restore(loan, 2);
        }))
        .is_err()
    );
    // An empty loan holds nothing and restores nothing.
    let mut buffer = StreamBuffer::with_read_size(R);
    let loan = buffer.lend(0);
    assert!(loan.as_ref().is_empty());
    assert!(format!("{loan:?}").contains("data: []"));
    buffer.restore(loan, 0);
    assert!(buffer.is_empty());
}

#[test]
fn a_loan_outlives_its_buffer_and_moves_to_another() {
    let mut buffer = StreamBuffer::with_read_size(R);
    let loan = buffer.lend(usize::MAX);
    drop(buffer);
    let (n, loan) = owned_read(loan, b"late");
    let mut other = StreamBuffer::with_read_size(R);
    read(&mut other, b"x");
    other.restore(loan, n);
    assert_eq!(other.data(), b"xlate");
    // A dropped loan lets the storage be reclaimed.
    let mut buffer = StreamBuffer::with_read_size(R);
    read(&mut buffer, b"y");
    let base = buffer.base().0;
    drop(buffer.lend(4));
    buffer.advance(1);
    assert_eq!(buffer.base().0, base);
    assert_eq!(buffer.end, buffer.capacity());
}

#[test]
fn pooled_storage_shares_into_the_slot_and_reclaims_it() {
    let pool = pool(2);
    let mut buffer = StreamBuffer::with_read_size(R).with_provider(pool.clone());
    read(&mut buffer, &vec![1; R]);
    assert!((matches!(*buffer.storage.owner, Owner::Pool(_)) && buffer.lent == 0));
    assert_eq!(buffer.capacity(), R);
    let base = buffer.base().0;
    // A small piece is copied; a large one is a view of the slot.
    let small = buffer.take_front(4);
    assert!(!shares(&buffer, &small));
    let large = buffer.take_front(SHARE_FLOOR);
    assert!(shares(&buffer, &large));
    assert_eq!(buffer.split, SHARE_FLOOR + 4);
    // Emptied with the piece out, the buffer keeps writing after it.
    buffer.advance(buffer.len());
    assert_eq!(buffer.head, R);
    drop(large);
    // With the view gone, the next emptying takes the whole slot back.
    read(&mut buffer, &[2; 4]);
    assert_eq!(buffer.base().0, base);
    assert_eq!(buffer.data(), [2; 4]);
    buffer.advance(4);
    assert_eq!((buffer.head, buffer.split), (0, 0));
    // Cleared, the slot returns to the pool.
    buffer.clear();
    assert_eq!(buffer.capacity(), 0);
    let both = (pool.try_acquire(), pool.try_acquire());
    assert!(both.0.is_some() && both.1.is_some());
}

#[test]
fn pooled_buffers_fall_back_to_the_heap() {
    let pool = pool(1);
    let held = pool.try_acquire().unwrap();
    let mut buffer = StreamBuffer::with_read_size(R).with_provider(pool.clone());
    read(&mut buffer, b"heap");
    assert!(matches!(*buffer.storage.owner, Owner::Block(_)));
    drop(held);
    // Too large for a slot.
    let mut buffer = StreamBuffer::with_read_size(R).with_provider(pool.clone());
    buffer.reserve(R + 1);
    assert!(matches!(*buffer.storage.owner, Owner::Block(_)));
    // A reclaimed slot too small for the room moves to the heap.
    let mut buffer = StreamBuffer::with_read_size(R).with_provider(pool);
    read(&mut buffer, b"slot");
    buffer.advance(4);
    buffer.reserve(R * 2);
    assert!(matches!(*buffer.storage.owner, Owner::Block(_)));
}

#[test]
fn pooled_loans_take_the_slot_and_give_it_back() {
    let pool = pool(2);
    let mut buffer = StreamBuffer::with_read_size(R).with_provider(pool.clone());
    read(&mut buffer, &vec![1; SHARE_FLOOR + 8]);
    let loan = buffer.lend(16);
    assert!((matches!(*buffer.storage.owner, Owner::Pool(_)) && buffer.lent != 0));
    // The data stays readable while lent, and large pieces are shared.
    let piece = buffer.take_front(SHARE_FLOOR);
    assert!(shares(&buffer, &piece));
    let (n, loan) = owned_read(loan, b"0123");
    buffer.restore(loan, n);
    assert!((matches!(*buffer.storage.owner, Owner::Pool(_)) && buffer.lent == 0));
    assert_eq!(buffer.data(), b"\x01\x01\x01\x01\x01\x01\x01\x010123");
    // The data restored in place is taken as any data is, a small piece
    // copied.
    let shared = buffer.take_front(usize::MAX);
    assert_eq!(shared.len(), 12);
    assert!(!shares(&buffer, &shared));
    drop((piece, shared));
    // A dropped loan leaves the data in the slot, and the room returns.
    read(&mut buffer, b"ab");
    drop(buffer.lend(usize::MAX));
    read(&mut buffer, b"cd");
    assert_eq!(buffer.data(), b"abcd");
    // Lending again while lent moves the data, and the first loan is copied.
    let first = buffer.lend(4);
    let second = buffer.lend(4);
    let (n, first) = owned_read(first, b"ef");
    buffer.restore(first, n);
    let (n, second) = owned_read(second, b"gh");
    buffer.restore(second, n);
    assert_eq!(buffer.data(), b"abcdefgh");
    // A loan outlives the buffer, holding its storage; then every slot
    // returns.
    let loan = buffer.lend(4);
    drop(buffer);
    assert_eq!(loan.as_ref().len(), 4);
    drop(loan);
    let both = (pool.try_acquire(), pool.try_acquire());
    assert!(both.0.is_some() && both.1.is_some());
}

#[test]
fn reads_from_any_reader() {
    let mut buffer = StreamBuffer::with_read_size(R);
    let mut source: &[u8] = b"streamed";
    let n = futures_lite::future::block_on(buffer.read_from(4, async |spare: &mut [u8]| {
        std::io::Read::read(&mut source, spare)
    }))
    .unwrap();
    assert_eq!((n, buffer.data()), (4, &b"stre"[..]));
    let n = buffer
        .try_read_from(usize::MAX, |spare| std::io::Read::read(&mut source, spare))
        .unwrap();
    assert_eq!((n, buffer.data()), (4, &b"streamed"[..]));
    let failed: Result<usize, &str> = buffer.try_read_from(1, |_| Err("closed"));
    assert_eq!(failed, Err("closed"));
    let failed: Result<usize, &str> =
        futures_lite::future::block_on(buffer.read_from(1, async |_: &mut [u8]| Err("closed")));
    assert_eq!(failed, Err("closed"));
    assert!(format!("{buffer:?}").contains("capacity"));
}

// A small xorshift generator, seeded per run.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, bound: usize) -> usize {
        (self.next() % bound.max(1) as u64) as usize
    }
}

// Random operations against a model of the data, checking that the data,
// every kept piece and every loan's room stay intact.
fn model_check(seed: u64, steps: usize, pool: Option<SlotPool>) {
    let mut random = Random(seed);
    let mut buffer = StreamBuffer::with_read_size(R);
    if let Some(pool) = pool {
        buffer = buffer.with_provider(pool);
    }
    let mut model: Vec<u8> = Vec::new();
    let mut held: Vec<(SharedBuffer, Vec<u8>)> = Vec::new();
    let mut loans: Vec<OwnedBuffer> = Vec::new();
    let mut counter = 0u8;
    let mut fresh = |n: usize| -> Vec<u8> {
        (0..n)
            .map(|_| {
                counter = counter.wrapping_add(1);
                counter
            })
            .collect()
    };
    for _ in 0..steps {
        match random.below(13) {
            0 => {
                let data = fresh(random.below(2 * R));
                read(&mut buffer, &data);
                model.extend(&data);
            }
            1 => {
                let piece = buffer.take_front(random.below(2 * R));
                let expected: Vec<u8> = model.drain(..piece.len()).collect();
                assert_eq!(piece, expected);
                held.push((piece, expected));
            }
            2 => {
                let n = random.below(model.len() + 1);
                buffer.advance(n);
                model.drain(..n);
            }
            3 if !held.is_empty() => {
                let index = random.below(held.len());
                held.swap_remove(index);
            }
            4 => {
                let mut loan = buffer.lend(random.below(2 * R));
                let n = random.below(loan.as_ref().len() + 1);
                let data = fresh(n);
                loan.as_mut()[..n].copy_from_slice(&data);
                if random.below(3) == 0 {
                    loans.push(loan);
                } else {
                    buffer.restore(loan, n);
                    model.extend(&data);
                }
            }
            5 => {
                if let Some(loan) = loans.pop() {
                    if random.below(2) == 0 {
                        drop(loan);
                    } else {
                        let n = loan.as_ref().len().min(3);
                        let data = loan.as_ref()[..n].to_vec();
                        buffer.restore(loan, n);
                        model.extend(&data);
                    }
                }
            }
            6 => {
                let data = buffer.data_mut();
                assert_eq!(data, &model[..]);
                if !data.is_empty() {
                    data[0] = 0;
                    model[0] = 0;
                }
            }
            7 if random.below(5) == 0 => {
                buffer.clear();
                model.clear();
            }
            8 => buffer.reserve(random.below(3 * R)),
            11 => {
                // A loan split in two, each part a loan of its own, which
                // restores by copy.
                if let Some(mut loan) = loans.pop() {
                    let at = random.below(loan.len() + 1);
                    let front = loan.split_to(at);
                    loans.push(front);
                    loans.push(loan);
                }
            }
            12 => {
                // A loan frozen in place and kept, as a completed read's data
                // handed on; or unique again once kept no more.
                if let Some(loan) = loans.pop() {
                    let expected = loan.data().to_vec();
                    let shared = loan.share();
                    assert_eq!(shared, expected);
                    // The buffer, or a split part, may hold the storage
                    // too, and then it stays shared.
                    match shared.try_unique() {
                        Ok(unique) if random.below(2) == 0 => {
                            assert_eq!(unique.data(), &expected[..]);
                            loans.push(unique);
                        }
                        Ok(unique) => held.push((unique.share(), expected)),
                        Err(shared) => held.push((shared, expected)),
                    }
                }
            }
            9 => {
                // A vector, with spare capacity or not, taken as storage when
                // the buffer is empty.
                let mut data = fresh(random.below(2 * R));
                data.reserve(random.below(R));
                buffer.adopt(data.clone());
                model.extend(&data);
            }
            _ => {
                let data = fresh(random.below(R / 2));
                buffer.extend(&data);
                model.extend(&data);
            }
        }
        assert_eq!(buffer.data(), &model[..]);
        for (piece, expected) in &held {
            assert_eq!(piece, expected);
        }
        for loan in &mut loans {
            loan.as_mut().fill(0xee);
        }
    }
}

// Miri runs one seed of fewer steps, chosen with MIRI_SEED, so that many
// seeds run as separate processes. Miri isolates the program from the
// environment, so the variable reaches it only with
// `MIRIFLAGS=-Zmiri-env-forward=MIRI_SEED`; without it, every run is seed 1.
#[cfg(miri)]
fn runs() -> (usize, std::ops::RangeInclusive<u64>) {
    let seed = std::env::var("MIRI_SEED").map_or(1, |seed| seed.parse().unwrap());
    (120, seed..=seed)
}

#[cfg(not(miri))]
fn runs() -> (usize, std::ops::RangeInclusive<u64>) {
    (400, 1..=64)
}

#[test]
fn random_operations_keep_data_pieces_and_loans_intact() {
    let (steps, seeds) = runs();
    for seed in seeds {
        model_check(0x9e37_79b9_7f4a_7c15 ^ seed, steps, None);
        model_check(0x2545_f491_4f6c_dd1d ^ seed, steps, Some(pool(2)));
    }
}

#[test]
fn a_slot_keeps_its_size_when_the_pool_changes() {
    // A slot from a small pool stays that size however large the buffer's
    // next pool's slots are.
    let small = SlotPool::new(1, 64).unwrap();
    let large = SlotPool::new(1, 4096).unwrap();
    let mut buffer = StreamBuffer::with_read_size(64).with_provider(small.clone());
    buffer.extend(b"x");
    assert!((matches!(*buffer.storage.owner, Owner::Pool(_)) && buffer.lent == 0));
    let mut buffer = buffer.with_provider(large.clone());
    assert_eq!(buffer.capacity(), 64);
    buffer.advance(1);
    buffer.set_read_size(4000);
    let spare = buffer.spare_up_to(4000);
    assert_eq!(spare.len(), 4000);
    spare.fill(7);
    buffer.filled(4000);
    assert_eq!(buffer.data(), &[7; 4000][..]);
    // The small slot went back to its pool, and the large one is in use.
    assert!(small.try_acquire().is_some());
    assert!(large.try_acquire().is_none());
    // A lent slot keeps its size too.
    let mut buffer = StreamBuffer::with_read_size(32).with_provider(small.clone());
    buffer.extend(b"y");
    let loan = buffer.lend(8);
    let buffer = buffer.with_provider(large.clone());
    assert_eq!(buffer.capacity(), 64);
    drop((loan, buffer));
}

#[test]
fn filled_never_marks_more_than_the_room_offered() {
    // A slot holding an earlier tenant's bytes.
    let pool = pool(1);
    let mut earlier = StreamBuffer::with_read_size(R).with_provider(pool.clone());
    earlier.spare().fill(b'S');
    earlier.filled(R);
    earlier.clear();
    let mut buffer = StreamBuffer::with_read_size(R).with_provider(pool);
    let reported = catch_unwind(AssertUnwindSafe(|| {
        buffer.try_read_from(5, |_| Ok::<_, ()>(20))
    }));
    assert!(reported.is_err());
    assert!(buffer.is_empty());
    // Room is offered only by `spare_up_to`, and withdrawn by other changes.
    let mut buffer = StreamBuffer::with_read_size(R);
    let spare = buffer.spare_up_to(8);
    spare[..4].copy_from_slice(b"abcd");
    buffer.filled(4);
    buffer.filled(4);
    assert_eq!(buffer.len(), 8);
    for withdraw in [
        |buffer: &mut StreamBuffer| buffer.extend(b"e"),
        |buffer: &mut StreamBuffer| buffer.reserve(4),
        |buffer: &mut StreamBuffer| drop(buffer.lend(4)),
    ] {
        let mut buffer = StreamBuffer::with_read_size(R);
        buffer.spare_up_to(8);
        withdraw(&mut buffer);
        let length = buffer.len();
        assert!(catch_unwind(AssertUnwindSafe(|| buffer.filled(1))).is_err());
        assert_eq!(buffer.len(), length);
    }
}

#[test]
fn accumulated_data_moves_a_logarithmic_number_of_times() {
    let mut buffer = StreamBuffer::with_read_size(R);
    let mut moves = 0;
    let mut capacity = 0;
    for _ in 0..256 {
        read(&mut buffer, &[1; R]);
        if buffer.capacity() != capacity {
            capacity = buffer.capacity();
            moves += 1;
        }
    }
    assert_eq!(buffer.len(), 256 * R);
    // 1 KiB, then doubling to 256 KiB.
    assert_eq!(moves, 9);
    // Emptied, the storage returns to the read size.
    buffer.advance(buffer.len());
    assert_eq!(buffer.capacity(), R);
}

#[test]
fn a_pooled_buffer_changes_its_data_in_place_around_a_loan() {
    let pool = pool(2);
    let mut buffer = StreamBuffer::with_read_size(R).with_provider(pool.clone());
    read(&mut buffer, b"head");
    let loan = buffer.lend(8);
    // While lent, the data before the loan is the buffer's to change, in
    // place: only the loan reaches the room after it.
    let base = buffer.base().0;
    buffer.data_mut()[0] = b'H';
    assert_eq!(buffer.base().0, base);
    assert_eq!(buffer.data(), b"Head");
    let (n, loan) = owned_read(loan, b"tail");
    buffer.restore(loan, n);
    assert_eq!(buffer.data(), b"Headtail");
    assert_eq!(buffer.base().0, base);
    // Restored in place, the data is changed in place too, without a copy:
    // nothing was shared from it.
    assert!(matches!(*buffer.storage.owner, Owner::Pool(_)) && buffer.lent == 0);
    assert_eq!(buffer.split, 0);
    buffer.data_mut().make_ascii_uppercase();
    assert_eq!(buffer.base().0, base);
    assert_eq!(buffer.data(), b"HEADTAIL");
}

#[test]
fn a_slot_compacts_its_data_after_what_it_shared() {
    let pool = pool(2);
    let mut buffer = StreamBuffer::with_read_size(R).with_provider(pool);
    read(&mut buffer, &vec![1; R]);
    // A shared piece keeps the slot's front; the rest is advanced over.
    let piece = buffer.take_front(SHARE_FLOOR);
    assert!(shares(&buffer, &piece));
    buffer.advance(SHARE_FLOOR - 8);
    let base = buffer.base().0;
    read(&mut buffer, &[2; 64]);
    // The data moved to the end of what was shared, in the same slot.
    assert_eq!(buffer.base().0, base);
    assert_eq!(buffer.head, buffer.split);
    assert_eq!(buffer.data(), [&[1; 8][..], &[2; 64]].concat());
    assert_eq!(piece, &[1; SHARE_FLOOR][..]);
}

#[test]
fn clearing_a_lent_buffer_releases_its_slot() {
    let pool = pool(1);
    let mut buffer = StreamBuffer::with_read_size(R).with_provider(pool.clone());
    read(&mut buffer, b"data");
    let loan = buffer.lend(8);
    buffer.clear();
    assert_eq!(buffer.capacity(), 0);
    drop(loan);
    assert!(pool.try_acquire().is_some());
    // A loan restored after clearing is copied into new storage.
    let mut buffer = StreamBuffer::with_read_size(R).with_provider(pool);
    let loan = buffer.lend(8);
    buffer.clear();
    let (n, loan) = owned_read(loan, b"late");
    buffer.restore(loan, n);
    assert_eq!(buffer.data(), b"late");
}

#[test]
fn every_change_withdraws_the_room_offered() {
    // A shared piece keeps the storage from being reclaimed, so the room
    // offered would still be there to mark.
    for change in [
        |buffer: &mut StreamBuffer| buffer.clear(),
        |buffer: &mut StreamBuffer| buffer.advance(1),
        |buffer: &mut StreamBuffer| drop(buffer.take_front(1)),
        |buffer: &mut StreamBuffer| {
            buffer.data_mut();
        },
    ] {
        let mut buffer = StreamBuffer::with_read_size(2048);
        buffer.extend(&[1; 1100]);
        let piece = buffer.take_front(1080);
        assert!(shares(&buffer, &piece));
        buffer.spare_up_to(8);
        change(&mut buffer);
        let length = buffer.len();
        assert!(catch_unwind(AssertUnwindSafe(|| buffer.filled(8))).is_err());
        assert_eq!(buffer.len(), length);
    }
}

#[test]
fn changing_no_data_while_lent_keeps_the_loan_in_place() {
    let pool = pool(1);
    let mut buffer = StreamBuffer::with_read_size(R).with_provider(pool);
    read(&mut buffer, b"x");
    buffer.advance(1);
    let loan = buffer.lend(4);
    assert!(buffer.data_mut().is_empty());
    assert!((matches!(*buffer.storage.owner, Owner::Pool(_)) && buffer.lent != 0));
    let (n, loan) = owned_read(loan, b"abcd");
    let address = loan.as_ref().as_ptr();
    buffer.restore(loan, n);
    assert_eq!(buffer.data().as_ptr(), address);
    assert_eq!(buffer.data(), b"abcd");
}

#[test]
fn an_adopted_vector_is_the_storage_without_a_copy() {
    let data = vec![5u8; R * 2];
    let address = data.as_ptr();
    let mut buffer = StreamBuffer::from(data);
    assert_eq!(buffer.data().as_ptr(), address);
    assert_eq!(buffer.len(), R * 2);
    // Changed in place, and its spare capacity, when it has some, is room.
    buffer.data_mut()[0] = 6;
    buffer.advance(1);
    assert_eq!(buffer.data()[..2], [5, 5]);
    // With data left, a vector is copied after it.
    let mut buffer = StreamBuffer::with_read_size(R);
    read(&mut buffer, b"ab");
    let mut more = Vec::with_capacity(64);
    more.extend_from_slice(b"cd");
    let address = more.as_ptr();
    buffer.adopt(more);
    assert_eq!(buffer.data(), b"abcd");
    assert_ne!(buffer.data().as_ptr().wrapping_add(2), address);
    // Emptied, it takes the next one, releasing its block, and uses its spare
    // capacity before moving to a block.
    buffer.advance(4);
    let mut next = Vec::with_capacity(16);
    next.extend_from_slice(b"ef");
    let address = next.as_ptr();
    buffer.adopt(next);
    assert_eq!(buffer.data().as_ptr(), address);
    assert_eq!(buffer.capacity(), 16);
    read(&mut buffer, b"gh");
    assert_eq!(buffer.data(), b"efgh");
    assert_eq!(buffer.data().as_ptr(), address);
    // Compacted within it when the data leaves room at its front.
    buffer.advance(3);
    buffer.extend(&[9; 14]);
    assert_eq!(buffer.data().as_ptr(), address);
    assert_eq!(buffer.data()[0], b'h');
    // Moved to a block when it is too small.
    buffer.extend(&[9; 8]);
    assert_eq!(buffer.len(), 23);
    assert!(buffer.capacity() >= R);
    // An empty vector adds nothing.
    buffer.adopt(Vec::new());
    assert_eq!(buffer.len(), 23);
}

#[test]
fn an_adopted_vector_shares_lends_and_is_reclaimed() {
    let data: Vec<u8> = (0..R as u32 * 2).map(|i| i as u8).collect();
    let mut buffer = StreamBuffer::with_read_size(R);
    buffer.adopt(data.clone());
    // A large piece is shared from the vector, which the buffer then writes
    // only after it.
    let piece = buffer.take_front(R * 2 - 4);
    assert!(shares(&buffer, &piece));
    assert_eq!(piece, data[..R * 2 - 4]);
    buffer.data_mut()[0] = 0xff;
    read(&mut buffer, &[1; 8]);
    assert_eq!(piece, data[..R * 2 - 4]);
    assert_eq!(buffer.len(), 12);
    // Lent and restored in place, while the piece holds the vector.
    let mut buffer = StreamBuffer::with_read_size(R);
    let mut data = Vec::with_capacity(R * 4);
    data.extend_from_slice(&[4; R * 2]);
    buffer.adopt(data);
    let piece = buffer.take_front(R * 2);
    let loan = buffer.lend(8);
    let (n, loan) = owned_read(loan, b"loaned");
    buffer.restore(loan, n);
    assert_eq!(buffer.data(), b"loaned");
    let capacity = buffer.capacity();
    // Once the piece is dropped, the emptied vector is reclaimed and written
    // from its front.
    buffer.advance(6);
    drop(piece);
    read(&mut buffer, &[2; R * 4]);
    assert_eq!(buffer.capacity(), capacity);
    assert!(buffer.data().iter().all(|&byte| byte == 2));
    // A large vector, once it is not needed, is released.
    for _ in 0..SHRINK_AFTER {
        let length = buffer.len();
        buffer.advance(length);
        read(&mut buffer, &[3; 4]);
    }
    buffer.advance(4);
    assert_eq!(buffer.capacity(), 0);
    // Shared, it is released at once when past the limit on what is kept.
    let mut buffer = StreamBuffer::with_read_size(R);
    buffer.adopt(vec![8; KEPT_LIMIT + R]);
    let piece = buffer.take_front(KEPT_LIMIT + R);
    assert_eq!(buffer.capacity(), 0);
    assert_eq!(piece.len(), KEPT_LIMIT + R);
}

#[test]
fn adopting_releases_a_pool_slot_and_a_lent_one() {
    let pool = pool(1);
    let mut buffer = StreamBuffer::with_read_size(R).with_provider(pool.clone());
    read(&mut buffer, b"x");
    buffer.advance(1);
    buffer.adopt(b"vector".to_vec());
    assert_eq!(buffer.data(), b"vector");
    // The slot is free again for another buffer.
    let mut other = StreamBuffer::with_read_size(R).with_provider(pool.clone());
    read(&mut other, b"y");
    assert!((matches!(*other.storage.owner, Owner::Pool(_)) && other.lent == 0));
    drop(other);
    // A lent slot's loan, restored after the buffer took a vector, is copied.
    buffer.clear();
    let mut buffer = StreamBuffer::with_read_size(R).with_provider(pool);
    let loan = buffer.lend(4);
    buffer.adopt(b"v".to_vec());
    let (n, loan) = owned_read(loan, b"lent");
    buffer.restore(loan, n);
    assert_eq!(buffer.data(), b"vlent");
}

#[test]
fn storage_others_hold_moves_to_storage_as_large_while_it_is_needed() {
    let mut buffer = StreamBuffer::with_read_size(R);
    buffer.reserve(R * 8);
    read(&mut buffer, &vec![1; R * 8]);
    buffer.reserve(0);
    let grown = buffer.capacity();
    // A piece takes all of it; the next data moves to storage as large.
    let piece = buffer.take_front(R * 8);
    read(&mut buffer, &[2; 8]);
    assert_eq!(buffer.capacity(), grown);
    assert!(!shares(&buffer, &piece));
    // Not needed lately, storage others hold moves to storage of the size
    // the data asks for.
    let mut buffer = StreamBuffer::with_read_size(R);
    buffer.reserve(R * 8);
    read(&mut buffer, &vec![1; R * 4]);
    buffer.reserve(0);
    let grown = buffer.capacity();
    let piece = buffer.take_front(R * 4);
    read(&mut buffer, &[3; 8]);
    buffer.advance(8);
    read(&mut buffer, &vec![4; R * 4]);
    assert!(buffer.capacity() < grown);
    assert_eq!(buffer.data(), vec![4; R * 4]);
    assert_eq!(piece, vec![1; R * 4]);
}

#[test]
fn clearing_returns_grown_storage_at_once() {
    let mut buffer = StreamBuffer::with_read_size(R);
    buffer.reserve(R * 8);
    read(&mut buffer, &vec![1; R * 8]);
    buffer.clear();
    assert!(buffer.capacity() <= R * 2);
    // Shared, it is released, and the piece keeps it.
    buffer.reserve(R * 8);
    read(&mut buffer, &vec![2; R * 8]);
    let piece = buffer.take_front(R * 4);
    buffer.clear();
    assert_eq!(buffer.capacity(), 0);
    assert_eq!(piece, vec![2; R * 4]);
    // An adopted vector past twice the read size is released too.
    buffer.adopt(vec![3; R * 4]);
    buffer.clear();
    assert_eq!(buffer.capacity(), 0);
    // Storage within twice the read size is kept.
    read(&mut buffer, &[4; 8]);
    let capacity = buffer.capacity();
    buffer.clear();
    assert_eq!(buffer.capacity(), capacity);
}

#[test]
fn a_buffer_over_a_loan_commits_in_place() {
    for pooled in [false, true] {
        let mut input = StreamBuffer::with_read_size(R);
        if pooled {
            input = input.with_provider(pool(1));
        }
        read(&mut input, b"checked");
        // Lending makes room first, which may move the data.
        let mut lent = StreamBuffer::new();
        input.lend_to(&mut lent);
        let address = input.data().as_ptr();
        assert_eq!(lent.capacity(), R);
        assert_eq!(lent.read_size(), R);
        read(&mut lent, b", more");
        assert!(input.restore_from(&mut lent));
        assert!(lent.is_empty() && lent.capacity() == 0);
        assert_eq!(input.data(), b"checked, more");
        assert_eq!(input.data().as_ptr(), address);
        // The input writes after it again.
        read(&mut input, b"!");
        assert_eq!(input.data(), b"checked, more!");
    }
}

#[test]
fn nothing_done_with_a_buffer_over_a_loan_reaches_the_lender() {
    let mut input = StreamBuffer::with_read_size(R);
    read(&mut input, b"checked");
    let mut lent = StreamBuffer::new();
    input.lend_to(&mut lent);
    read(&mut lent, b"abcdef");
    lent.data_mut().fill(b'x');
    lent.advance(2);
    // Compacted within the loan, to the room's front.
    read(&mut lent, &[b'y'; R - 4]);
    assert_eq!(lent.len(), R);
    assert!(lent.borrowed && lent.head == 0);
    // Cleared, it keeps the loan and commits nothing.
    lent.clear();
    assert!(input.restore_from(&mut lent));
    assert_eq!(input.data(), b"checked");
    // Consumed at its front, it holds its data elsewhere than the loan's
    // start, and is refused.
    input.lend_to(&mut lent);
    read(&mut lent, b"abc");
    lent.advance(1);
    assert!(!input.restore_from(&mut lent));
    assert_eq!(lent.data(), b"bc");
    // Growing past the loan moves only its own data.
    input.lend_to(&mut lent);
    read(&mut lent, &[b'z'; R * 3]);
    assert!(lent.capacity() >= R * 3);
    assert!(!input.restore_from(&mut lent));
    assert_eq!(lent.data(), [b'z'; R * 3]);
    // Adopting, or dropped, it commits nothing.
    input.lend_to(&mut lent);
    lent.adopt(b"adopted".to_vec());
    assert!(!input.restore_from(&mut lent));
    input.lend_to(&mut lent);
    read(&mut lent, b"dropped");
    drop(lent);
    assert_eq!(input.data(), b"checked");
    read(&mut input, b"!");
    assert_eq!(input.data(), b"checked!");
}

#[test]
fn pieces_of_a_loan_are_copied_and_it_is_not_lent_on() {
    let mut input = StreamBuffer::with_read_size(R);
    let mut lent = StreamBuffer::new();
    input.lend_to(&mut lent);
    read(&mut lent, &[7; R]);
    let piece = lent.take_front(R);
    assert!(!shares(&lent, &piece));
    assert_eq!(piece, [7; R]);
    // Lending on moves the data to storage of its own.
    read(&mut lent, b"kept");
    let inner = lent.lend(8);
    let (n, inner) = owned_read(inner, b"read");
    lent.restore(inner, n);
    assert_eq!(lent.data(), b"keptread");
    assert!(!lent.borrowed);
    // An empty loan holds no storage, and restores nothing.
    let empty = input.lend(0);
    assert!(empty.is_empty() && matches!(*empty.owner, Owner::Static));
    input.restore(empty, 0);
    assert!(input.is_empty());
}

#[test]
#[cfg_attr(miri, ignore = "leaks the loan's storage, as a leaked read does")]
fn a_leaked_buffer_over_a_loan_commits_nothing() {
    let mut input = StreamBuffer::with_read_size(R);
    read(&mut input, b"checked");
    let mut lent = StreamBuffer::new();
    input.lend_to(&mut lent);
    read(&mut lent, b"never");
    std::mem::forget(lent);
    assert_eq!(input.data(), b"checked");
    // The input moves to new storage to write again, leaving the room.
    read(&mut input, &[b'!'; R]);
    assert_eq!(&input.data()[..7], b"checked");
    assert_eq!(input.len(), 7 + R);
}

#[test]
fn a_buffer_lent_to_again_and_again_commits_in_place() {
    for storage in ["heap", "pool", "vector"] {
        let mut input = StreamBuffer::with_read_size(R);
        match storage {
            "pool" => input = input.with_provider(SlotPool::new(1, 4 * R).unwrap()),
            "vector" => {
                // An empty vector is dropped, so one byte is adopted with
                // it, then consumed.
                let mut vector = Vec::with_capacity(4 * R);
                vector.push(0);
                input.adopt(vector);
                input.advance(1);
                assert!(matches!(*input.storage.owner, Owner::Adopted(_)));
            }
            _ => {}
        }
        // What the target held before is dropped, pool and data with it.
        let mut lent = StreamBuffer::with_read_size(1).with_provider(pool(1));
        read(&mut lent, b"stale");
        let mut expected = Vec::new();
        for round in 0..4u8 {
            read(&mut input, &[round]);
            expected.push(round);
            input.lend_to(&mut lent);
            let address = input.data().as_ptr();
            assert_eq!(lent.capacity(), R);
            assert_eq!(lent.read_size(), R);
            assert!(lent.is_empty() && lent.provider.is_none());
            read(&mut lent, b"read");
            // Taken back in place, as the input's own room, not copied into
            // it, which would leave the data where it is too.
            assert!(lent.borrowed, "a loan");
            let loan = &lent.storage;
            assert!(input.lent_here(loan), "{storage}");
            assert!(input.restore_from(&mut lent));
            expected.extend(b"read");
            assert_eq!(input.data(), expected);
            assert_eq!(input.data().as_ptr(), address, "{storage}");
            assert!(lent.is_empty() && lent.capacity() == 0);
            // Nothing left to take back.
            assert!(!input.restore_from(&mut lent));
            if round == 1 {
                // Emptied, the input starts again at its front.
                let length = input.len();
                input.advance(length);
                expected.clear();
            }
        }
    }
}

#[test]
fn restoring_from_a_buffer_not_holding_its_data_at_the_loan_refuses_it() {
    let mut input = StreamBuffer::with_read_size(R);
    read(&mut input, b"checked");
    // A buffer over no loan.
    let mut other = StreamBuffer::from(b"other".to_vec());
    assert!(!input.restore_from(&mut other));
    assert_eq!(
        (input.data(), other.data()),
        (&b"checked"[..], &b"other"[..])
    );
    // Consumed at its front.
    let mut lent = StreamBuffer::new();
    input.lend_to(&mut lent);
    read(&mut lent, b"abc");
    lent.advance(1);
    assert!(!input.restore_from(&mut lent));
    assert_eq!(lent.data(), b"bc");
    // Moved to storage of its own, past the loan.
    input.lend_to(&mut lent);
    read(&mut lent, &[b'x'; R + 1]);
    assert!(!input.restore_from(&mut lent));
    assert_eq!(lent.len(), R + 1);
    assert_eq!(input.data(), b"checked");
    // A loan the input has moved on from, once it wrote again, is copied.
    input.lend_to(&mut lent);
    read(&mut lent, b"late");
    input.extend(b"!");
    assert!(input.restore_from(&mut lent));
    assert_eq!(input.data(), b"checked!late");
    assert!(lent.is_empty() && lent.capacity() == 0);
}

#[test]
fn a_pooled_loan_restored_from_a_buffer_gives_the_slot_back() {
    // A slot with room for the data and the loan.
    let pool = SlotPool::new(1, 4 * R).unwrap();
    let mut input = StreamBuffer::with_read_size(R).with_provider(pool.clone());
    read(&mut input, b"checked");
    let mut lent = StreamBuffer::new();
    input.lend_to(&mut lent);
    assert!((matches!(*input.storage.owner, Owner::Pool(_)) && input.lent != 0));
    read(&mut lent, b", more");
    assert!(input.restore_from(&mut lent));
    assert!((matches!(*input.storage.owner, Owner::Pool(_)) && input.lent == 0));
    assert_eq!(input.data(), b"checked, more");
    input.clear();
    assert!(pool.try_acquire().is_some());
}

#[test]
fn fenced_data_is_shared_from_a_shared_borrow_and_never_written_again() {
    for vector in [false, true] {
        let mut buffer = StreamBuffer::with_read_size(R);
        if vector {
            buffer.adopt(vec![b'v'; 2 * R]);
            buffer.advance(2 * R);
        }
        let length = 3 * R / 2;
        read(&mut buffer, &vec![b'a'; length]);
        read(&mut buffer, b"rest");
        let capacity = buffer.capacity();
        let floor = buffer.fence_floor();
        assert!(
            floor >= SHARE_FLOOR && floor <= capacity.div_ceil(2),
            "{floor} {capacity}"
        );
        // Too short, or not half of the storage, a piece is not fenced.
        assert!(!buffer.fence(0..SHARE_FLOOR - 1));
        assert!(!buffer.fence(4..floor - 1 + 4));
        assert!(buffer.share(&buffer.data()[..length]).is_none());
        // Fenced, it is shared where it lies, and so is any part of it.
        assert!(buffer.fence(0..length));
        let piece = buffer.share(&buffer.data()[..length]).expect("shared");
        assert_eq!(piece.as_ptr(), buffer.data().as_ptr());
        assert_eq!(buffer.share(&buffer.data()[1..10]).unwrap(), [b'a'; 9]);
        // Not past the fence, not empty, and nothing else.
        assert!(
            buffer
                .share(&buffer.data()[length - 1..length + 1])
                .is_none()
        );
        assert!(buffer.share(&[]).is_none());
        assert!(buffer.share(&[b'a'; 8]).is_none());
        // Sharing a shorter front never lowers the fence after it.
        let taken = capacity.div_ceil(2);
        assert!(taken < length);
        let front = buffer.take_front(taken);
        assert!(shares(&buffer, &front));
        let rest = length - taken;
        assert_eq!(
            buffer.share(&buffer.data()[..rest]).unwrap(),
            vec![b'a'; rest]
        );
        // Written again only where nothing is shared, so the pieces stay.
        buffer.data_mut().fill(b'x');
        read(&mut buffer, &[b'y'; 4 * R]);
        buffer.clear();
        read(&mut buffer, &[b'z'; R]);
        assert_eq!(piece, vec![b'a'; length]);
        assert_eq!(front, vec![b'a'; taken]);
        // Once nothing shares it, the storage is written from its front.
        drop((piece, front));
        buffer.clear();
        read(&mut buffer, b"again");
        assert_eq!(buffer.data(), b"again");
    }
    // A pool's slot is fenced and shared while its pool has a slot free,
    // and neither when it has none, whatever the floor says.
    let pool = pool(2);
    let mut pooled = StreamBuffer::with_read_size(R).with_provider(pool.clone());
    read(&mut pooled, &[b'p'; R]);
    assert_eq!(pooled.fence_floor(), SHARE_FLOOR);
    let held = pool.try_acquire().unwrap();
    assert!(!pooled.fence(0..R));
    let piece = pooled.take_front(SHARE_FLOOR);
    assert!(!shares(&pooled, &piece));
    drop(held);
    assert!(pooled.fence(0..R - SHARE_FLOOR));
    let piece = pooled.share(pooled.data()).unwrap();
    assert!(shares(&pooled, &piece));
    assert_eq!(piece, vec![b'p'; R - SHARE_FLOOR]);
    // Loans are never fenced.
    let mut input = StreamBuffer::with_read_size(R);
    let mut lent = StreamBuffer::new();
    input.lend_to(&mut lent);
    read(&mut lent, &[b'l'; R]);
    assert_eq!(lent.fence_floor(), SHARE_FLOOR);
    assert!(!lent.fence(0..R));
    assert!(catch_unwind(AssertUnwindSafe(|| lent.fence(0..R + 1))).is_err());
    assert_eq!(SharedBuffer::copy_from_slice(b"copy"), b"copy");
}

// Run `change` with the `at`th allocation `move_off` makes failing, as a
// panic, as a failed allocation is without `std`; whether it panicked.
fn failing_at(at: u32, change: impl FnOnce()) -> bool {
    FAIL_AT.set(at);
    let failed = catch_unwind(AssertUnwindSafe(change)).is_err();
    FAIL_AT.set(0);
    failed
}

// The buffer's positions within its storage, as its unsafe code relies on.
fn assert_whole(buffer: &StreamBuffer) {
    let capacity = buffer.capacity();
    assert!(buffer.head <= buffer.tail && buffer.tail <= buffer.end);
    assert!(buffer.end + buffer.lent <= capacity && buffer.offered <= capacity);
    assert!(buffer.tail <= buffer.initialized && buffer.initialized <= capacity);
    assert!(buffer.split <= capacity && buffer.front <= buffer.tail);
}

// The size of the storage pieces are shared freely from, within the
// ceiling and more than twice `R`, so that clearing gives it up.
const K: usize = 8 << 10;

// A buffer of `K` bytes of data, a piece of whose storage is shared freely,
// holding it; with `recorded`, after the buffer moved off storage another
// piece held, so that it has a record of what it tracks.
fn sharing_freely(recorded: bool) -> (StreamBuffer, Vec<SharedBuffer>) {
    let mut buffer = StreamBuffer::with_read_size(R);
    let mut pieces = Vec::new();
    if recorded {
        // Half of small storage, which moving off keeps to reuse.
        buffer.extend(&[b'a'; 2 * SHARE_FLOOR]);
        pieces.push(buffer.take_front(SHARE_FLOOR));
    }
    buffer.extend(&[b'a'; K]);
    assert_eq!(buffer.moved.is_some(), recorded);
    pieces.push(buffer.take_front(SHARE_FLOOR));
    assert!(buffer.shared_freely);
    (buffer, pieces)
}

// Each change that gives up storage pieces shared freely hold, failing at
// each allocation tracking it makes, with and without a record already:
// the buffer is left whole over the storage it took, its data and the
// pieces as they were, and works on. Allocating the record panics, and the
// storage goes uncounted, once; an entry refused room panics nothing, and
// the buffer counts none of the storage and stops sharing freely.
fn assert_whole_after_failing(change: impl Fn(&mut StreamBuffer)) {
    for (recorded, at) in [(false, 1), (false, 2), (true, 1)] {
        let (mut buffer, pieces) = sharing_freely(recorded);
        let data = buffer.data().to_vec();
        let held = buffer.moved.as_deref().map_or(0, |moved| moved.held);
        let panics = !recorded && at == 1;
        assert_eq!(failing_at(at, || change(&mut buffer)), panics);
        assert_whole(&buffer);
        // Cleared, lent to, or with the data, and what a change that did
        // not panic added after it.
        let kept = data.len().min(buffer.len());
        assert!(kept == data.len() || buffer.is_empty());
        assert_eq!(&buffer.data()[..kept], &data[..kept]);
        for piece in &pieces {
            assert_eq!(piece, &[b'a'; SHARE_FLOOR][..]);
        }
        assert!(!buffer.shared_freely);
        match buffer.moved.as_deref() {
            None => assert!(panics),
            Some(moved) => {
                assert!(!panics && moved.untracked && !moved.freely);
                assert_eq!(moved.held, held);
            }
        }
        buffer.extend(&[b'b'; K]);
        assert_eq!(&buffer.data()[buffer.len() - K..], &[b'b'; K][..]);
        assert_whole(&buffer);
    }
}

#[test]
fn a_failed_allocation_tracking_storage_given_up_leaves_the_buffer_whole() {
    // Released, as clearing returns storage grown past twice the read size.
    assert_whole_after_failing(|buffer| buffer.clear());
    // Moved off, as the data needs more room than nothing else holds.
    assert_whole_after_failing(|buffer| buffer.extend(&[b'c'; K]));
    // Replaced by a loan, as a target lent to.
    assert_whole_after_failing(|buffer| {
        let mut input = StreamBuffer::with_read_size(R);
        input.extend(b"input");
        input.lend_to(buffer);
        assert!(buffer.borrowed);
    });
    // A failure armed but not reached fails nothing.
    let (mut buffer, _pieces) = sharing_freely(false);
    assert!(!failing_at(3, || buffer.clear()));
}

// A waker whose waking panics, as an executor's code may.
struct PanickingWaker;

impl std::task::Wake for PanickingWaker {
    fn wake(self: std::sync::Arc<Self>) {
        panic!("a waker's wake");
    }
}

#[test]
fn a_waker_that_panics_as_a_slot_returns_leaves_a_buffer_lent_to_whole() {
    let pool = pool(1);
    let mut target = StreamBuffer::with_read_size(R).with_provider(pool.clone());
    read(&mut target, &[b't'; R]);
    // Untracked, so that the slot is dropped by the assignment itself, whose
    // unwind must leave the loan in place: Miri runs this too.
    assert!(matches!(*target.storage.owner, Owner::Pool(_)) && !target.shared_freely);
    // An acquirer waiting for the pool's one slot, whose waker panics.
    let waker = std::task::Waker::from(std::sync::Arc::new(PanickingWaker));
    let mut acquiring = core::pin::pin!(pool.acquire());
    let mut context = core::task::Context::from_waker(&waker);
    assert!(acquiring.as_mut().poll(&mut context).is_pending());
    // Lent to, the target returns its slot, which wakes the acquirer.
    let mut input = StreamBuffer::with_read_size(R);
    input.extend(b"input");
    assert!(catch_unwind(AssertUnwindSafe(|| input.lend_to(&mut target))).is_err());
    assert_whole(&target);
    assert!(target.borrowed && target.is_empty() && target.capacity() >= R);
    assert!(!matches!(*target.storage.owner, Owner::Pool(_)));
    read(&mut target, b", read");
    assert!(input.restore_from(&mut target));
    assert_eq!(input.data(), b"input, read");
    // The slot was returned before the waker ran.
    let mut context = core::task::Context::from_waker(std::task::Waker::noop());
    assert!(acquiring.as_mut().poll(&mut context).is_ready());
}

// A buffer's first block, which a copy writes first, is not zeroed, and
// nothing the buffer offers, lends or shares reaches bytes neither written
// nor zeroed: every byte handed out is read here, which Miri checks.
#[test]
fn a_first_block_copied_into_is_never_read_unwritten() {
    let mut buffer = StreamBuffer::with_read_size(R);
    buffer.extend(&[1; 1001]);
    assert!(matches!(*buffer.storage.owner, Owner::Block(_)));
    assert_eq!((buffer.initialized, buffer.capacity()), (1001, 1008));
    // Room offered to a read past the copy is zeroed as it is offered, and
    // so is room lent.
    assert_eq!(buffer.spare_up_to(4), &[0; 4][..]);
    assert_eq!(buffer.initialized, 1005);
    let mut loan = buffer.lend(3);
    assert_eq!(loan.data(), &[0; 3][..]);
    assert_eq!((loan.headroom(), loan.tailroom()), (0, 0));
    loan.data_mut().copy_from_slice(b"abc");
    buffer.restore(loan, 3);
    assert_eq!(buffer.initialized, 1005);
    assert_eq!(buffer.spare_up_to(4), &[0; 4][..]);
    assert_eq!(buffer.initialized, 1008);
    assert_eq!(&buffer.data()[1001..], b"abc");
    // A piece shared from it comes back writable without the room after it.
    let piece = buffer.take_front(600);
    assert_eq!(piece.as_slice(), &[1; 600][..]);
    drop(buffer);
    let piece = piece.try_unique().expect("the piece's storage alone");
    assert_eq!((piece.headroom(), piece.tailroom()), (0, 0));
    assert_eq!(piece.data(), &[1; 600][..]);
    // Emptied and offered whole, what was copied and what was zeroed.
    let mut buffer = StreamBuffer::with_read_size(R);
    buffer.extend(&[2; 1001]);
    buffer.advance(1001);
    let spare = buffer.spare_up_to(1008);
    assert_eq!(spare.len(), 1008);
    assert!(
        spare[..1001].iter().all(|&byte| byte == 2) && spare[1001..].iter().all(|&byte| byte == 0)
    );
    // Lent to another, as the room a read is offered.
    let mut target = StreamBuffer::with_read_size(R);
    target.extend(b"target");
    let mut input = StreamBuffer::with_read_size(R);
    input.extend(&[3; 1001]);
    input.advance(1001);
    input.lend_to(&mut target);
    assert!(target.spare().iter().all(|&byte| byte == 3 || byte == 0));
    assert!(input.restore_from(&mut target));
}

// Only a buffer's first storage, with no provider and nothing moved off,
// is allocated without zeroing for a copy; with a provider, or grown, the
// storage a copy needs is made as for any other use. Nothing moved off is
// `a_copy_after_release_counts_storage_moved_off_again`'s.
#[test]
fn a_copy_needing_other_storage_takes_it_as_any_use_does() {
    let pool = pool(1);
    let mut buffer = StreamBuffer::with_read_size(R).with_provider(pool.clone());
    buffer.extend(b"copied");
    assert!(matches!(*buffer.storage.owner, Owner::Pool(_)));
    let mut buffer = StreamBuffer::with_read_size(R);
    buffer.extend(&[1; 100]);
    buffer.extend(&[2; 2000]);
    // Grown in place, as a block is, past what the copy wrote.
    assert!(matches!(*buffer.storage.owner, Owner::Block(_)));
    assert_eq!(buffer.initialized, buffer.len());
    assert!(buffer.capacity() > buffer.len());
    assert_eq!(&buffer.data()[..100], &[1; 100][..]);
}

// A buffer whose first storage is made by a copy, used every way that hands
// out its bytes, which are all read, as Miri checks: what is moved off and
// reused, lent, shared, adopted or offered to a read, with or without a
// provider. Written for review of the unzeroed first block.
#[test]
fn bytes_handed_out_of_copied_first_blocks_are_always_initialized() {
    fn touch(bytes: &[u8]) -> u8 {
        bytes.iter().fold(0, |sum, &byte| sum ^ byte)
    }
    fn check(buffer: &StreamBuffer) {
        assert!(buffer.initialized <= buffer.capacity());
        assert!(buffer.tail <= buffer.initialized || buffer.tail == 0);
        assert!(buffer.offered <= buffer.initialized.max(buffer.tail));
    }
    let (steps, seeds) = runs();
    let mut sink = 0;
    for seed in seeds {
        let mut random = Random(0x9e37_79b9 ^ seed);
        let pool = pool(2);
        let mut buffer = StreamBuffer::with_read_size(R);
        let mut target = StreamBuffer::with_read_size(R);
        let mut held: Vec<SharedBuffer> = Vec::new();
        let mut loans: Vec<OwnedBuffer> = Vec::new();
        let mut model: Vec<u8> = Vec::new();
        let mut counter = 0u8;
        let mut lent_to = false;
        for _ in 0..steps {
            match random.below(18) {
                0..=2 => {
                    let data: Vec<u8> = (0..random.below(3 * R) + 1)
                        .map(|_| {
                            counter = counter.wrapping_add(1);
                            counter
                        })
                        .collect();
                    buffer.extend(&data);
                    model.extend(&data);
                }
                3 => {
                    let spare = buffer.spare_up_to(random.below(3 * R) + 1);
                    sink ^= touch(spare);
                    let n = random.below(spare.len() + 1);
                    for byte in &mut spare[..n] {
                        counter = counter.wrapping_add(1);
                        *byte = counter;
                    }
                    model.extend(&spare[..n]);
                    buffer.filled(n);
                }
                4 | 5 => {
                    let piece = buffer.take_front(SHARE_FLOOR + random.below(2 * R));
                    let expected: Vec<u8> = model.drain(..piece.len()).collect();
                    assert_eq!(&piece[..], &expected[..]);
                    held.push(piece);
                }
                6 if !held.is_empty() => {
                    let piece = held.swap_remove(random.below(held.len()));
                    if random.below(2) == 0
                        && let Ok(mut owned) = piece.try_unique()
                    {
                        sink ^= touch(owned.data());
                        sink ^= touch(owned.tail_mut());
                    }
                }
                7 => {
                    let n = random.below(buffer.len() + 1);
                    buffer.advance(n);
                    model.drain(..n);
                }
                8 if random.below(3) == 0 => {
                    buffer.clear();
                    model.clear();
                }
                9 => {
                    let mut loan = buffer.lend(random.below(3 * R) + 1);
                    sink ^= touch(loan.data());
                    sink ^= touch(loan.tail_mut());
                    if random.below(2) == 0 {
                        let n = random.below(loan.len() + 1);
                        model.extend(&loan.data()[..n]);
                        buffer.restore(loan, n);
                    } else {
                        loans.push(loan);
                    }
                }
                10 => {
                    if let Some(loan) = loans.pop() {
                        let n = loan.len().min(5);
                        model.extend(&loan.data()[..n]);
                        buffer.restore(loan, n);
                    }
                }
                11 if !lent_to => {
                    target = StreamBuffer::with_read_size(R);
                    if random.below(2) == 0 {
                        target.extend(b"own");
                    }
                    buffer.lend_to(&mut target);
                    sink ^= touch(target.spare());
                    lent_to = true;
                }
                11 => {
                    target.extend(b"xy");
                    if !buffer.restore_from(&mut target) {
                        let data = target.data().to_vec();
                        buffer.extend(&data);
                    }
                    model.extend(b"xy");
                    lent_to = false;
                    // The target, now without storage, copies into a first
                    // block.
                    target.extend(&[7; 33]);
                    sink ^= touch(target.spare());
                    check(&target);
                }
                12 => sink ^= touch(buffer.data_mut()),
                13 => buffer.set_read_size([R, 2 * R, SHARE_FLOOR, 100][random.below(4)]),
                14 => {
                    let length = buffer.len();
                    if length >= SHARE_FLOOR {
                        let n = SHARE_FLOOR + random.below(length - SHARE_FLOOR + 1);
                        if buffer.fence(0..n) {
                            let bytes = &buffer.data()[..n];
                            if let Some(piece) = buffer.share(bytes) {
                                held.push(piece);
                            }
                        }
                    }
                }
                15 if random.below(4) == 0 && !lent_to => {
                    // Start again from nothing, sometimes with a provider.
                    buffer = StreamBuffer::with_read_size(R);
                    if random.below(3) == 0 {
                        buffer = buffer.with_provider(pool.clone());
                    }
                    model.clear();
                    loans.clear();
                }
                16 => buffer.reserve(random.below(6 * R)),
                _ => {
                    let mut vector = vec![9; random.below(2 * R) + 1];
                    vector.reserve(random.below(2 * R));
                    model.extend(&vector);
                    buffer.adopt(vector);
                }
            }
            check(&buffer);
            assert_eq!(buffer.data(), &model[..]);
            sink ^= touch(buffer.spare_up_to(1));
            for loan in &mut loans {
                loan.as_mut().fill(0xee);
            }
        }
    }
    std::hint::black_box(sink);
}

// A buffer without storage but with a record of storage moved off makes room
// for a copy as any other use does, counting the record again.
#[test]
fn a_copy_after_release_counts_storage_moved_off_again() {
    let (mut buffer, pieces) = sharing_freely(false);
    buffer.clear();
    assert!(matches!(*buffer.storage.owner, Owner::Static));
    assert!(buffer.moved.as_deref().is_some_and(|moved| moved.held > 0));
    drop(pieces);
    buffer.extend(b"copied");
    assert_eq!(buffer.moved.as_deref().map_or(0, |moved| moved.held), 0);
    assert_eq!(buffer.initialized, buffer.capacity());
}
