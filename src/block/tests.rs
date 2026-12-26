// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

use super::{Block, COUNT_LIMIT};
use crate::{SharedBuffer, storage::Owner};
use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    sync::atomic::Ordering,
    vec::Vec,
};

#[test]
fn sharing_past_the_count_limit_panics_and_undoes_its_count() {
    let shared = SharedBuffer::copy_from_slice(&[1]);
    let Owner::Block(block) = &*shared.owner else {
        panic!("a copied buffer is a heap block's");
    };
    let handles: Vec<_> = (1..COUNT_LIMIT).map(|_| shared.clone()).collect();
    let result = catch_unwind(AssertUnwindSafe(|| shared.clone()));
    assert!(result.is_err());
    // The refused share took its count back, so the block is freed once
    // every handle is dropped, as Miri checks.
    assert_eq!(block.header().count.load(Ordering::Relaxed), COUNT_LIMIT);
    drop(handles);
    assert!(block.is_unique());
}

#[test]
fn a_size_that_cannot_be_represented_leaves_the_block_as_it_was() {
    let mut block = Block::allocate(16);
    let (bytes, capacity) = (block.bytes().0, block.capacity());
    assert!(block.resize(usize::MAX).is_err());
    assert!(block.resize(isize::MAX as usize).is_err());
    assert_eq!((block.bytes().0, block.capacity()), (bytes, capacity));
    assert!(block.resize(64).is_ok());
    assert!(block.capacity() >= 64);
}

#[test]
#[should_panic(expected = "block size overflow")]
fn allocating_a_size_that_cannot_be_represented_panics() {
    let _ = Block::allocate(usize::MAX);
}
