// SPDX-License-Identifier: Apache-2.0
//! Clean-room tests for `compat::bit_vector::BitVector` (spec2 section 6,
//! addendum section 5): word requests and growth, bit values, shrinking,
//! failures and panics.

mod cleanroom_containers_trace;

use cleanroom_containers_trace::{
    Allocator, Event, Fail, Mark, Rel, Req, Rng, mark, trace, trace_failing,
};
use urc_driver::compat::bit_vector::BitVector;
use urc_driver::compat::byte_string::StringError;

#[global_allocator]
static ALLOCATOR: Allocator = Allocator::new();

const PMAX: usize = isize::MAX as usize;

fn bits(vector: &BitVector) -> Vec<bool> {
    (0..vector.len()).map(|index| vector.get(index)).collect()
}

#[test]
fn new_and_filled_request_exact_words() {
    let (vector, events) = trace(BitVector::new);
    assert_eq!(events, []);
    assert_eq!((vector.len(), vector.capacity()), (0, 0));

    let (empty, events) = trace(|| BitVector::filled(0, true).unwrap());
    assert_eq!(events, []);
    assert_eq!((empty.len(), empty.capacity()), (0, 0));

    for (length, words) in [
        (1, 1),
        (63, 1),
        (64, 1),
        (65, 2),
        (100, 2),
        (128, 2),
        (129, 3),
    ] {
        for value in [false, true] {
            let (vector, events) = trace(|| BitVector::filled(length, value).unwrap());
            assert_eq!(events, [Req(words * 8, 8)], "filled({length})");
            assert_eq!(vector.len(), length);
            assert_eq!(vector.capacity(), words * 64);
            assert!(bits(&vector).iter().all(|&bit| bit == value));
            let (_, events) = trace(|| drop(vector));
            assert_eq!(events, [Rel(words * 8, 8)]);
        }
    }
}

#[test]
fn pushes_double_the_word_count_and_release_after_the_new_request() {
    let mut vector = BitVector::new();
    let mut expected = Vec::new();
    let mut model = Vec::with_capacity(600);
    let (_, events) = trace(|| {
        for index in 0..600usize {
            mark(index as u64);
            let value = index % 3 == 0 || index % 7 == 1;
            vector.push(value).unwrap();
            model.push(value);
        }
    });
    let mut words = 0;
    for index in 0..600usize {
        expected.push(Mark(index as u64));
        if index == words * 64 {
            let grown = if words == 0 { 1 } else { words * 2 };
            expected.push(Req(grown * 8, 8));
            if words != 0 {
                expected.push(Rel(words * 8, 8));
            }
            words = grown;
        }
    }
    assert_eq!(events, expected);
    assert_eq!(vector.capacity(), 1024);
    assert_eq!(bits(&vector), model);
    assert!(vector.back() == model[599]);
}

#[test]
fn resize_grows_by_the_larger_of_length_and_addition() {
    let mut vector = BitVector::new();
    // From empty: capacity max(0, 10) = 10 bits, one word.
    let (_, events) = trace(|| vector.resize(10, true).unwrap());
    assert_eq!(events, [Req(8, 8)]);
    assert_eq!(bits(&vector), [true; 10]);
    // Shrinking lowers the length only.
    let (_, events) = trace(|| vector.resize(5, false).unwrap());
    assert_eq!(events, []);
    assert_eq!((vector.len(), vector.capacity()), (5, 64));
    // 5 + max(5, 65) = 70 bits: two words; old words released after.
    let (_, events) = trace(|| vector.resize(70, false).unwrap());
    assert_eq!(events, [Req(16, 8), Rel(8, 8)]);
    let mut model = vec![true; 5];
    model.resize(70, false);
    assert_eq!(bits(&vector), model);
    // Within the capacity: no request.
    let (_, events) = trace(|| vector.resize(128, true).unwrap());
    assert_eq!(events, []);
    model.resize(128, true);
    assert_eq!(bits(&vector), model);
    // 128 + max(128, 1) = 256 bits.
    let (_, events) = trace(|| vector.resize(129, false).unwrap());
    assert_eq!(events, [Req(32, 8), Rel(16, 8)]);
    model.push(false);
    assert_eq!(bits(&vector), model);
    assert_eq!(vector.capacity(), 256);
    // A large addition: 129 + max(129, 1000) = 1129 bits = 18 words.
    let (_, events) = trace(|| vector.resize(1129, true).unwrap());
    assert_eq!(events, [Req(18 * 8, 8), Rel(32, 8)]);
    model.resize(1129, true);
    assert_eq!(bits(&vector), model);
}

#[test]
fn bits_reentered_after_shrinking_take_the_new_values() {
    let mut vector = BitVector::filled(200, true).unwrap();
    vector.resize(3, true).unwrap();
    vector.resize(130, false).unwrap();
    assert_eq!(bits(&vector)[..3], [true; 3]);
    assert!(bits(&vector)[3..].iter().all(|&bit| !bit));
    for _ in 0..127 {
        vector.pop();
    }
    assert_eq!(vector.len(), 3);
    vector.push(false).unwrap();
    for _ in 0..70 {
        vector.push(false).unwrap();
    }
    assert_eq!(bits(&vector)[..3], [true; 3]);
    assert!(bits(&vector)[3..].iter().all(|&bit| !bit));
    let capacity = vector.capacity();
    vector.clear();
    assert_eq!((vector.len(), vector.capacity()), (0, capacity));
    for _ in 0..65 {
        vector.push(false).unwrap();
    }
    assert!(bits(&vector).iter().all(|&bit| !bit));
    vector.set_back(true);
    assert!(vector.back());
    assert!(!vector.get(63));
}

#[test]
fn random_operations_match_a_model_and_the_capacity_rule() {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let mut vector = BitVector::new();
    let mut model: Vec<bool> = Vec::new();
    let mut capacity = 0usize;
    for _ in 0..6000 {
        match rng.below(10) {
            0..=3 => {
                let value = rng.below(2) == 1;
                if model.len() == capacity {
                    let new = model.len() + model.len().max(1);
                    capacity = new.div_ceil(64) * 64;
                }
                vector.push(value).unwrap();
                model.push(value);
            }
            4 if !model.is_empty() => {
                vector.pop();
                model.pop();
            }
            5 if !model.is_empty() => {
                let index = rng.below(model.len() as u64) as usize;
                let value = rng.below(2) == 1;
                vector.set(index, value);
                model[index] = value;
            }
            6 => {
                let size = rng.below(700) as usize;
                let value = rng.below(2) == 1;
                if size > capacity {
                    let added = size - model.len();
                    let new = model.len() + model.len().max(added);
                    capacity = new.div_ceil(64) * 64;
                }
                vector.resize(size, value).unwrap();
                model.resize(size, value);
            }
            7 if !model.is_empty() => {
                let value = rng.below(2) == 1;
                vector.set_back(value);
                *model.last_mut().unwrap() = value;
            }
            8 if rng.below(20) == 0 => {
                vector.clear();
                model.clear();
            }
            _ => {}
        }
        assert_eq!(vector.len(), model.len());
        assert_eq!(vector.capacity(), capacity);
        if let Some(&last) = model.last() {
            assert_eq!(vector.back(), last);
        }
    }
    assert_eq!(bits(&vector), model);
}

#[test]
fn failed_growth_changes_nothing() {
    let mut vector = BitVector::new();
    for index in 0..64 {
        vector.push(index % 2 == 0).unwrap();
    }
    let before = bits(&vector);
    let (result, events) = trace_failing(0, || vector.push(true));
    assert!(matches!(result, Err(StringError::Allocation(_))));
    assert_eq!(events, [Fail(16, 8)]);
    assert_eq!((vector.len(), vector.capacity()), (64, 64));
    assert_eq!(bits(&vector), before);

    let (result, events) = trace_failing(0, || vector.resize(1000, true));
    assert!(matches!(result, Err(StringError::Allocation(_))));
    assert_eq!(events, [Fail(16 * 8, 8)]);
    assert_eq!(bits(&vector), before);

    let (result, events) = trace_failing(0, || BitVector::filled(10, true));
    assert!(result.is_err());
    assert_eq!(events, [Fail(8, 8)]);

    // A retry after the failure grows normally.
    let (_, events) = trace(|| vector.push(true).unwrap());
    assert_eq!(events, [Req(16, 8), Rel(8, 8)]);
    let events: Vec<Event> = events;
    assert_eq!(events.len(), 2);
}

#[test]
#[ignore = "needs RuntimeError from the merged build"]
fn oversized_resize_reports_the_fill_insert_length_error() {
    let mut vector = BitVector::filled(10, false).unwrap();
    match vector.resize(PMAX, true) {
        Err(StringError::Length(error)) => {
            assert_eq!(error.what().to_bytes(), b"vector<bool>::_M_fill_insert")
        }
        _ => panic!("expected a length error"),
    }
    assert_eq!(vector.len(), 10);
    // PMAX - 63 is the largest length: one more than that from 10 fails.
    assert!(matches!(
        vector.resize(PMAX - 62, true),
        Err(StringError::Length(_))
    ));
}

#[test]
#[should_panic]
fn get_past_the_length_panics() {
    let mut vector = BitVector::new();
    vector.push(true).unwrap();
    vector.get(1);
}

#[test]
#[should_panic]
fn set_past_the_length_panics() {
    let mut vector = BitVector::filled(64, true).unwrap();
    vector.pop();
    vector.set(63, true);
}

#[test]
#[should_panic]
fn back_of_an_empty_vector_panics() {
    let mut vector = BitVector::filled(3, true).unwrap();
    vector.clear();
    vector.back();
}

#[test]
#[should_panic]
fn pop_of_an_empty_vector_panics() {
    BitVector::new().pop();
}
