// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

use super::Vector;
use crate::{SharedBuffer, block::COUNT_LIMIT, storage::Owner};
use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    sync::atomic::Ordering,
    vec,
    vec::Vec,
};

#[test]
fn sharing_past_the_count_limit_panics_and_undoes_its_count() {
    let shared = SharedBuffer::from(vec![1u8; 4]);
    let Owner::Vec(vector) = &*shared.owner else {
        panic!("a vector given is a vector's");
    };
    let handles: Vec<_> = (1..COUNT_LIMIT).map(|_| shared.clone()).collect();
    assert!(catch_unwind(AssertUnwindSafe(|| shared.clone())).is_err());
    // The refused share took its count back, so the vector is freed once
    // every handle is dropped, as Miri checks.
    assert_eq!(vector.count().load(Ordering::Relaxed), COUNT_LIMIT);
    drop(handles);
    assert!(vector.is_unique());
}

#[test]
fn only_the_one_holder_takes_the_vector() {
    let mut vector = Vector::new(vec![2; 3]);
    let other = vector.share();
    assert!(vector.same(&other));
    assert!(!vector.same(&Vector::new(Vec::new())));
    assert!(vector.get_mut().is_none());
    let Err(vector) = vector.into_inner() else {
        panic!("another holds the vector");
    };
    drop(other);
    let mut vector = vector;
    vector.get_mut().unwrap().push(4);
    assert_eq!(vector.vector(), &[2, 2, 2, 4]);
    assert_eq!(vector.into_inner().ok(), Some(vec![2, 2, 2, 4]));
}

#[test]
fn the_last_of_several_holders_frees_the_vector() {
    let vector = Vector::new(vec![5; 8]);
    let others: Vec<_> = (0..3).map(|_| vector.share()).collect();
    drop(vector);
    drop(others);
}

#[test]
fn a_vector_shared_past_the_count_limit_panics_and_undoes_its_count() {
    let vector = Vector::new(vec![6; 2]);
    let holders: Vec<_> = (1..COUNT_LIMIT).map(|_| vector.share()).collect();
    assert!(catch_unwind(AssertUnwindSafe(|| vector.share())).is_err());
    assert_eq!(vector.count().load(Ordering::Relaxed), COUNT_LIMIT);
    drop(holders);
    assert!(vector.is_unique());
}
