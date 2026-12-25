// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

//! The owned-I/O traits: owned ranges of any buffer, and the sequences
//! vectored operations own.

use base_buffer::{IoBuf, IoBufSequence, IoBufSequenceMut};
use std::ops::Bound;

#[test]
fn owned_ranges_preserve_storage_and_validate_boundaries() {
    let buffer = vec![1, 2, 3, 4];
    let allocation = buffer.as_ptr();
    let mut slice = buffer.slice(1..=2);
    assert_eq!(slice.as_ref(), &[2, 3]);
    slice.as_mut()[0] = 7;
    let slice = slice.slice(..1);
    assert_eq!(slice.as_ref(), &[7]);
    let buffer = slice.into_inner().into_inner();
    assert_eq!(buffer.as_ptr(), allocation);
    assert_eq!(buffer, vec![1, 7, 3, 4]);
    assert_eq!(
        buffer
            .slice((Bound::Excluded(0), Bound::Unbounded))
            .as_ref(),
        &[7, 3, 4]
    );
    assert!(Vec::new().slice(..).as_ref().is_empty());
    assert_eq!(
        vec![1].into_boxed_slice().slice(..).into_inner().as_ref(),
        &[1]
    );
    for range in [
        (Bound::Included(2), Bound::Excluded(1)),
        (Bound::Included(0), Bound::Included(4)),
        (Bound::Excluded(usize::MAX), Bound::Unbounded),
        (Bound::Unbounded, Bound::Included(usize::MAX)),
    ] {
        assert!(std::panic::catch_unwind(|| vec![0; 4].slice(range)).is_err());
    }
}

fn read<S: IoBufSequence>(sequence: &S) -> Vec<u8> {
    #[cfg(feature = "std")]
    assert!(sequence.io_slices().is_none());
    (0..sequence.buffer_count())
        .flat_map(|index| sequence.buffer(index).to_vec())
        .collect()
}

fn write<S: IoBufSequenceMut>(mut sequence: S) -> S {
    #[cfg(feature = "std")]
    assert!(sequence.io_slices_mut().is_none());
    for index in 0..sequence.buffer_count() {
        sequence.buffer_mut(index).fill(index as u8 + 1);
    }
    sequence
}

#[test]
fn vectors_arrays_and_boxed_slices_are_owned_sequences() {
    let vectors = write(vec![vec![0; 2], vec![0; 1]]);
    assert_eq!(read(&vectors), [1, 1, 2]);
    let array = write([vec![0; 1], vec![0; 2]]);
    assert_eq!(read(&array), [1, 2, 2]);
    let boxed = write(vec![vec![0; 1].into_boxed_slice()].into_boxed_slice());
    assert_eq!(read(&boxed), [1]);
}
