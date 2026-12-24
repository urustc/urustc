// SPDX-License-Identifier: Apache-2.0
//! Clean-room tests for the `vector` growth operations (spec3 section 2) and
//! `sequence` (spec2 section 5): growth rules, the exact request and release
//! sequences (including the measured C++ examples), failure injection and
//! destruction order.
use std::cell::RefCell;
use urc_memory::BadAlloc;
use urc_memory::byte_string::{ByteString, StringError};
use urc_memory::owned::probe_allocator::ProbeAllocator;
use urc_memory::{sequence, vector};

pub mod cleanroom_algo_common;
use cleanroom_algo_common::{Event, NONE, Recorder, watch};

#[global_allocator]
static ALLOCATOR: ProbeAllocator<Recorder> = ProbeAllocator::new();

use Event::{Got, Refused, Released};

/// A u32 vector with exactly this length and capacity.
fn shaped(len: usize, capacity: usize) -> Vec<u32> {
    let mut values = Vec::with_capacity(capacity);
    values.extend((0..len as u32).map(|i| i + 100));
    assert_eq!(values.capacity(), capacity);
    values
}

#[test]
fn pushes_from_empty_fill_a_first_block_and_then_double() {
    let mut values: Vec<u32> = Vec::new();
    let ((), events) = watch(NONE, || {
        for i in 0..17 {
            vector::push(&mut values, i).unwrap();
        }
    });
    assert!(values.iter().copied().eq(0..17));
    assert_eq!(values.capacity(), 32);
    assert_eq!(events, [Got(64, 4), Got(128, 4), Released(64, 4)]);
}

#[test]
fn pushes_of_elements_above_the_first_block_grow_one_two_four() {
    let mut values: Vec<[u64; 9]> = Vec::new();
    let ((), events) = watch(NONE, || {
        for i in 0..3 {
            vector::push(&mut values, [i; 9]).unwrap();
        }
    });
    assert_eq!(values, [[0; 9], [1; 9], [2; 9]]);
    assert_eq!(values.capacity(), 4);
    assert_eq!(
        events,
        [
            Got(72, 8),
            Got(144, 8),
            Released(72, 8),
            Got(288, 8),
            Released(144, 8),
        ]
    );
}

#[test]
fn failed_growth_leaves_the_vector_unchanged() {
    let mut values = shaped(4, 4);
    let pointer = values.as_ptr();
    let (result, events) = watch(0..1, || vector::push(&mut values, 9));
    assert_eq!(result, Err(BadAlloc));
    assert_eq!(events, [Refused(64, 4)]);
    assert_eq!(
        (values.as_ptr(), values.len(), values.capacity()),
        (pointer, 4, 4)
    );
    let (result, events) = watch(0..1, || vector::reserve_one(&mut values));
    assert_eq!(result, Err(BadAlloc));
    assert_eq!(events, [Refused(64, 4)]);
    let (result, _) = watch(0..1, || vector::resize(&mut values, 9, 1));
    assert_eq!(result, Err(BadAlloc));
    let (result, _) = watch(0..1, || vector::insert_copy(&mut values, &[1, 2]));
    assert_eq!(result, Err(BadAlloc));
    let (result, _) = watch(0..1, || vector::insert_fill(&mut values, 1, 2, 7));
    assert_eq!(result, Err(BadAlloc));
    let (result, _) = watch(0..1, || vector::assign(&mut values, 9, 1));
    assert_eq!(result, Err(BadAlloc));
    let (result, _) = watch(0..1, || vector::assign_copy(&mut values, &[1; 9]));
    assert_eq!(result, Err(BadAlloc));
    let (result, _) = watch(0..1, || vector::reserve(&mut values, 9));
    assert_eq!(result, Err(BadAlloc));
    let (result, _) = watch(0..1, || vector::resize_default(&mut values, 9));
    assert_eq!(result, Err(BadAlloc));
    let (result, _) = watch(0..1, || sequence::insert(&mut values, &[1, 2]));
    assert_eq!(result, Err(BadAlloc));
    let (result, _) = watch(0..1, || sequence::assign(&mut values, &[1; 5]));
    assert_eq!(result, Err(BadAlloc));
    assert_eq!(values, [100, 101, 102, 103]);
    assert_eq!((values.as_ptr(), values.capacity()), (pointer, 4));
    // A capacity whose size overflows fails without a request.
    let (result, events) = watch(NONE, || vector::reserve(&mut values, usize::MAX / 2));
    assert_eq!(result, Err(BadAlloc));
    assert!(events.is_empty());
}

#[test]
fn measured_cpp_capacity_examples() {
    // resize(5) with capacity 3 gives 6.
    let mut values = shaped(3, 3);
    let ((), events) = watch(NONE, || vector::resize(&mut values, 5, 7).unwrap());
    assert_eq!(values, [100, 101, 102, 7, 7]);
    assert_eq!(events, [Got(24, 4), Released(12, 4)]);
    // resize(20) from 5 elements with capacity 6 gives 20.
    let ((), events) = watch(NONE, || vector::resize(&mut values, 20, 8).unwrap());
    assert_eq!(values.capacity(), 20);
    assert_eq!(&values[5..], [8; 15]);
    assert_eq!(events, [Got(80, 4), Released(24, 4)]);
    // Shrinking keeps the storage.
    let ((), events) = watch(NONE, || vector::resize(&mut values, 2, 0).unwrap());
    assert!(events.is_empty());
    assert_eq!((values.len(), values.capacity()), (2, 20));

    // insert(pos, 3, x) into 4 elements with capacity 4 gives 8.
    let mut values = shaped(4, 4);
    let ((), events) = watch(NONE, || vector::insert_fill(&mut values, 1, 3, 9).unwrap());
    assert_eq!(values, [100, 9, 9, 9, 101, 102, 103]);
    assert_eq!(values.capacity(), 8);
    assert_eq!(events, [Got(32, 4), Released(16, 4)]);
    // In place when it fits; count 0 does nothing.
    let ((), events) = watch(NONE, || {
        vector::insert_fill(&mut values, 7, 1, 5).unwrap();
        vector::insert_fill(&mut values, 3, 0, 5).unwrap();
    });
    assert!(events.is_empty());
    assert_eq!(values, [100, 9, 9, 9, 101, 102, 103, 5]);

    // assign(10, x) with capacity 3 gives exactly 10; assign(4, x) with
    // capacity 10 makes no request.
    let mut values = shaped(2, 3);
    let ((), events) = watch(NONE, || vector::assign(&mut values, 10, 4).unwrap());
    assert_eq!(values, [4; 10]);
    assert_eq!(events, [Got(40, 4), Released(12, 4)]);
    let ((), events) = watch(NONE, || vector::assign(&mut values, 4, 5).unwrap());
    assert!(events.is_empty());
    assert_eq!((values.len(), values.capacity()), (4, 10));
    assert_eq!(values, [5; 4]);

    // reserve(10) gives exactly 10, and reserve(5) makes no request.
    let mut values = shaped(3, 4);
    let ((), events) = watch(NONE, || vector::reserve(&mut values, 10).unwrap());
    assert_eq!(events, [Got(40, 4), Released(16, 4)]);
    assert_eq!(values, [100, 101, 102]);
    let ((), events) = watch(NONE, || vector::reserve_move(&mut values, 5).unwrap());
    assert!(events.is_empty());
    assert_eq!(values.capacity(), 10);

    // shrink_to_fit on 10 elements with capacity 16 gives exactly 10; an
    // empty vector with capacity 4 only releases.
    let mut values = shaped(10, 16);
    let ((), events) = watch(NONE, || vector::shrink_to_fit(&mut values));
    assert_eq!(events, [Got(40, 4), Released(64, 4)]);
    assert_eq!(values.capacity(), 10);
    let ((), events) = watch(NONE, || vector::shrink_to_fit(&mut values));
    assert!(events.is_empty());
    let mut empty = shaped(0, 4);
    let ((), events) = watch(NONE, || vector::shrink_to_fit(&mut empty));
    assert_eq!(events, [Released(16, 4)]);
    assert_eq!(empty.capacity(), 0);
    // A failed shrink keeps the vector and reports nothing.
    let mut values = shaped(3, 8);
    let ((), events) = watch(0..1, || vector::shrink_to_fit(&mut values));
    assert_eq!(events, [Refused(12, 4)]);
    assert_eq!((values.len(), values.capacity()), (3, 8));

    // Copy assignment of 9 elements into capacity 3 gives exactly 9.
    let mut values = shaped(1, 3);
    let source: Vec<u32> = (0..9).collect();
    let ((), events) = watch(NONE, || vector::assign_copy(&mut values, &source).unwrap());
    assert_eq!(values, source);
    assert_eq!(events, [Got(36, 4), Released(12, 4)]);
    let ((), events) = watch(NONE, || vector::assign_copy(&mut values, &[1, 2]).unwrap());
    assert!(events.is_empty());
    assert_eq!((values.len(), values.capacity()), (2, 9));
}

#[test]
fn range_growth_rule() {
    for len in 0..12 {
        for added in 0..12 {
            for spare in 0..3 {
                let mut values = shaped(len, len + spare);
                let pointer = values.as_ptr();
                let extra: Vec<u32> = (0..added as u32).collect();
                let ((), events) =
                    watch(NONE, || vector::insert_copy(&mut values, &extra).unwrap());
                let mut expected = shaped(len, len);
                expected.extend_from_slice(&extra);
                assert_eq!(values, expected);
                if added <= spare {
                    assert!(events.is_empty());
                    assert_eq!(values.as_ptr(), pointer);
                    assert_eq!(values.capacity(), len + spare);
                } else {
                    let capacity = len + len.max(added);
                    assert_eq!(values.capacity(), capacity);
                    let mut expected_events = vec![Got(capacity * 4, 4)];
                    if len + spare > 0 {
                        expected_events.push(Released((len + spare) * 4, 4));
                    }
                    assert_eq!(events, expected_events);
                }
                // sequence::insert is the same operation.
                let mut again = shaped(len, len + spare);
                let ((), events2) = watch(NONE, || sequence::insert(&mut again, &extra).unwrap());
                assert_eq!(again, values);
                assert_eq!(again.capacity(), values.capacity());
                assert_eq!(events2, events);
            }
        }
    }
}

#[test]
fn sequence_copy_and_assign_are_exact() {
    let source: Vec<u64> = (0..7).collect();
    let (copy, events) = watch(NONE, || sequence::copy(&source).unwrap());
    assert_eq!(copy, source);
    assert_eq!(copy.capacity(), 7);
    assert_eq!(events, [Got(56, 8)]);
    let (empty, events) = watch(NONE, || sequence::copy::<u64>(&[]).unwrap());
    assert!(empty.is_empty() && events.is_empty());
    let (result, events) = watch(0..1, || sequence::copy(&source));
    assert_eq!(result, Err(BadAlloc));
    assert_eq!(events, [Refused(56, 8)]);

    let mut values: Vec<u64> = Vec::with_capacity(3);
    values.push(1);
    let ((), events) = watch(NONE, || sequence::assign(&mut values, &source).unwrap());
    assert_eq!(values, source);
    assert_eq!(values.capacity(), 7);
    assert_eq!(events, [Got(56, 8), Released(24, 8)]);
    let ((), events) = watch(NONE, || sequence::assign(&mut values, &[5, 6]).unwrap());
    assert!(events.is_empty());
    assert_eq!((values.len(), values.capacity()), (2, 7));
}

thread_local! {
    static TRACE: RefCell<Vec<(char, u32)>> = const { RefCell::new(Vec::new()) };
    static NEXT_ID: RefCell<u32> = const { RefCell::new(0) };
}

fn trace() -> Vec<(char, u32)> {
    TRACE.with(|trace| std::mem::take(&mut *trace.borrow_mut()))
}

/// Records each default construction ('d') and drop ('x') by id.
struct Tracked(u32);

impl Default for Tracked {
    fn default() -> Self {
        let id = NEXT_ID.with(|next| {
            let mut next = next.borrow_mut();
            *next += 1;
            *next
        });
        TRACE.with(|trace| trace.borrow_mut().push(('d', id)));
        Tracked(id)
    }
}

impl Drop for Tracked {
    fn drop(&mut self) {
        TRACE.with(|trace| trace.borrow_mut().push(('x', self.0)));
    }
}

#[test]
fn resize_default_constructs_and_drops_in_index_order() {
    let _ = trace();
    let mut values: Vec<Tracked> = Vec::with_capacity(6);
    vector::resize_default(&mut values, 4).unwrap();
    let ids: Vec<u32> = values.iter().map(|t| t.0).collect();
    assert_eq!(trace(), ids.iter().map(|&id| ('d', id)).collect::<Vec<_>>());
    assert_eq!(values.capacity(), 6);
    // Truncation drops the removed elements in index order.
    vector::resize_default(&mut values, 1).unwrap();
    assert_eq!(trace(), vec![('x', ids[1]), ('x', ids[2]), ('x', ids[3])]);
    // Growth by the range rule: 1 + max(1, 9) = 10; no element is dropped
    // or rebuilt, and the defaults are built in index order.
    vector::resize_default(&mut values, 10).unwrap();
    assert_eq!(values.capacity(), 10);
    let events = trace();
    assert_eq!(events.len(), 9);
    assert!(events.iter().all(|&(kind, _)| kind == 'd'));
    let new_ids: Vec<u32> = values[1..].iter().map(|t| t.0).collect();
    assert_eq!(events.iter().map(|e| e.1).collect::<Vec<_>>(), new_ids);
    assert_eq!(values[0].0, ids[0]);
    drop(values);
    let drops = trace();
    assert_eq!(drops.len(), 10);
    assert!(drops.iter().all(|&(kind, _)| kind == 'x'));
}

#[test]
fn moving_growth_keeps_owners_alive_exactly_once() {
    let _ = trace();
    let mut values: Vec<Tracked> = Vec::new();
    for _ in 0..9 {
        let item = Tracked::default();
        vector::push(&mut values, item).unwrap();
    }
    vector::reserve_move(&mut values, 40).unwrap();
    vector::shrink_to_fit(&mut values);
    assert_eq!(values.capacity(), 9);
    let events = trace();
    assert!(
        events.iter().all(|&(kind, _)| kind == 'd'),
        "no owner dropped by moves"
    );
    drop(values);
    assert_eq!(trace().len(), 9);
}

#[test]
fn push_with_requests_storage_before_the_copy() {
    // Growth: the new storage, then the copy's own request, then the old
    // storage's release.
    let mut values: Vec<Vec<u8>> = Vec::with_capacity(1);
    values.push(vec![1]);
    let (result, events) = watch(NONE, || {
        vector::push_with(&mut values, || -> Result<Vec<u8>, BadAlloc> {
            let mut copy = Vec::new();
            copy.try_reserve_exact(5).map_err(|_| BadAlloc)?;
            copy.extend_from_slice(&[2, 3, 4, 5, 6]);
            Ok(copy)
        })
    });
    assert_eq!(result, Ok(()));
    assert_eq!(events, [Got(48, 8), Got(5, 1), Released(24, 8)]);
    assert_eq!(values, [vec![1], vec![2, 3, 4, 5, 6]]);
    // A failing copy: the new storage is released and the vector is
    // unchanged.
    let pointer = values.as_ptr();
    let (result, events) = watch(NONE, || {
        vector::push_with(&mut values, || -> Result<Vec<u8>, BadAlloc> {
            Err(BadAlloc)
        })
    });
    assert_eq!(result, Err(BadAlloc));
    assert_eq!(events, [Got(96, 8), Released(96, 8)]);
    assert_eq!(
        (values.as_ptr(), values.len(), values.capacity()),
        (pointer, 2, 2)
    );
    // A failing storage request: the copy is never made.
    let (result, events) = watch(0..1, || {
        vector::push_with(&mut values, || -> Result<Vec<u8>, BadAlloc> {
            panic!("copy must not run")
        })
    });
    assert_eq!(result, Err(BadAlloc));
    assert_eq!(events, [Refused(96, 8)]);
    // With room, the copy runs and is appended with no other request.
    let mut roomy: Vec<u8> = Vec::with_capacity(4);
    let (result, events) = watch(NONE, || {
        vector::push_with(&mut roomy, || Ok::<u8, BadAlloc>(7))
    });
    assert_eq!(result, Ok(()));
    assert!(events.is_empty());
    assert_eq!(roomy, [7]);
}

/// Sizes of the events, ignoring alignment (string blocks are byte blocks,
/// vector blocks are 32-byte elements).
fn sizes(events: &[Event]) -> Vec<(char, usize)> {
    events
        .iter()
        .map(|e| match *e {
            Got(size, _) => ('+', size),
            Refused(size, _) => ('!', size),
            Released(size, _) => ('-', size),
        })
        .collect()
}

fn text(len: usize, fill: u8) -> ByteString {
    ByteString::from_bytes(&vec![fill; len]).unwrap()
}

#[test]
fn push_string_copy_requests_storage_then_string_then_releases() {
    assert_eq!(size_of::<ByteString>(), 32);
    let mut values = Vec::with_capacity(1);
    vector::push_string_copy(&mut values, &text(3, b'a')).unwrap();
    assert_eq!(values.capacity(), 1);
    let long = text(20, b'b');
    let (result, events) = watch(NONE, || vector::push_string_copy(&mut values, &long));
    assert!(result.is_ok());
    assert_eq!(sizes(&events), [('+', 64), ('+', 21), ('-', 32)]);
    assert_eq!(values[1].as_bytes(), long.as_bytes());
    // A failing copy releases the new storage and leaves the vector as it
    // was.
    let (result, events) = watch(1..2, || {
        vector::emplace_string_bytes(&mut values, &[b'c'; 30])
    });
    assert!(matches!(result, Err(StringError::Allocation(BadAlloc))));
    assert_eq!(sizes(&events), [('+', 128), ('!', 31), ('-', 128)]);
    assert_eq!((values.len(), values.capacity()), (2, 2));
    // Inline strings make only the vector's own request.
    let (result, events) = watch(NONE, || vector::emplace_string_bytes(&mut values, b"short"));
    assert!(result.is_ok());
    assert_eq!(sizes(&events), [('+', 128), ('-', 64)]);
    assert_eq!(values[2].as_bytes(), b"short");
}

#[test]
fn copy_strings_requests_exactly_then_copies_in_order() {
    let source = vec![
        text(16, b'a'),
        text(2, b'b'),
        text(17, b'c'),
        text(18, b'd'),
    ];
    let (copies, events) = watch(NONE, || vector::copy_strings(&source).unwrap());
    assert_eq!(copies.capacity(), 4);
    assert_eq!(
        sizes(&events),
        [('+', 128), ('+', 17), ('+', 18), ('+', 19)]
    );
    for (copy, original) in copies.iter().zip(&source) {
        assert_eq!(copy.as_bytes(), original.as_bytes());
    }
    // The third request (the copy of the 17-byte string) fails: the copies
    // so far are dropped in index order, then the storage is released.
    let (result, events) = watch(2..3, || vector::copy_strings(&source));
    assert!(result.is_err());
    assert_eq!(
        sizes(&events),
        [('+', 128), ('+', 17), ('!', 18), ('-', 17), ('-', 128)]
    );
    let (empty, events) = watch(NONE, || vector::copy_strings(&[]).unwrap());
    assert!(empty.is_empty() && events.is_empty());
}

#[test]
fn insert_strings_measured_failure_order() {
    // Two old strings of 18 and 19 bytes, three added of 22, 23 and 24
    // bytes, the third copy failing: new storage 160, copies 22 and 23,
    // the failure, then releases 22, 23, 18, 19 and 160. The vector keeps
    // size 2 and capacity 2 with both strings empty.
    let mut values = Vec::new();
    vector::reserve_move(&mut values, 2).unwrap();
    vector::push_string_copy(&mut values, &text(18, b'a')).unwrap();
    vector::push_string_copy(&mut values, &text(19, b'b')).unwrap();
    let pointer = values.as_ptr();
    let added = vec![text(22, b'c'), text(23, b'd'), text(24, b'e')];
    let (result, events) = watch(3..4, || vector::insert_strings(&mut values, &added));
    assert!(matches!(result, Err(StringError::Allocation(BadAlloc))));
    assert_eq!(
        sizes(&events),
        [
            ('+', 160),
            ('+', 23),
            ('+', 24),
            ('!', 25),
            ('-', 23),
            ('-', 24),
            ('-', 19),
            ('-', 20),
            ('-', 160),
        ]
    );
    assert_eq!(
        (values.as_ptr(), values.len(), values.capacity()),
        (pointer, 2, 2)
    );
    assert!(values.iter().all(|s| s.is_empty()));

    // The same insertion succeeding: the old strings move (no request for
    // them), the copies follow, then the old storage is released.
    let mut values = Vec::new();
    vector::reserve_move(&mut values, 2).unwrap();
    vector::push_string_copy(&mut values, &text(18, b'a')).unwrap();
    vector::push_string_copy(&mut values, &text(19, b'b')).unwrap();
    let moved: Vec<*const u8> = values.iter().map(|s| s.storage_pointer()).collect();
    let (result, events) = watch(NONE, || vector::insert_strings(&mut values, &added));
    assert!(result.is_ok());
    assert_eq!(
        sizes(&events),
        [('+', 160), ('+', 23), ('+', 24), ('+', 25), ('-', 64)]
    );
    assert_eq!(values.capacity(), 5);
    assert_eq!(values[0].storage_pointer(), moved[0]);
    assert_eq!(values[1].storage_pointer(), moved[1]);
    for (copy, original) in values[2..].iter().zip(&added) {
        assert_eq!(copy.as_bytes(), original.as_bytes());
    }
    // Fits in the spare capacity: copies in order; a failure drops this
    // call's copies in order and keeps the originals.
    vector::reserve_move(&mut values, 9).unwrap();
    let (result, events) = watch(2..3, || vector::insert_strings(&mut values, &added));
    assert!(result.is_err());
    assert_eq!(
        sizes(&events),
        [('+', 23), ('+', 24), ('!', 25), ('-', 23), ('-', 24)]
    );
    assert_eq!(values.len(), 5);
    assert_eq!(values[0].as_bytes(), [b'a'; 18]);
    let (result, events) = watch(NONE, || vector::insert_strings(&mut values, &[]));
    assert!(result.is_ok() && events.is_empty());
}

#[test]
fn projected_range_preserves_copy_growth_and_failure_order() {
    for capacity in 0..=8 {
        for len in 0..=capacity {
            for count in 0..=16 {
                let records: Vec<(u32, u32)> = (0..count as u32)
                    .map(|i| (i.wrapping_mul(3), i ^ 7))
                    .collect();
                let copied: Vec<u32> = records.iter().map(|row| row.1).collect();
                for refuse in [0..1, NONE] {
                    let mut plain = shaped(len, capacity);
                    let mut projected = shaped(len, capacity);
                    let retained = projected.as_ptr();
                    let (expected, baseline) =
                        watch(refuse.clone(), || vector::insert_copy(&mut plain, &copied));
                    let mut visited = 0;
                    let (result, events) = watch(refuse, || {
                        vector::insert_projected_copy(&mut projected, &records, |row| {
                            assert_eq!(row.0, visited * 3);
                            visited += 1;
                            row.1
                        })
                    });
                    assert_eq!(result, expected);
                    assert_eq!(events, baseline);
                    assert_eq!(projected, plain);
                    assert_eq!(projected.capacity(), plain.capacity());
                    if result.is_err() {
                        assert_eq!(projected.as_ptr(), retained);
                        assert_eq!(visited, 0);
                    } else {
                        assert_eq!(visited, count as u32);
                    }
                }
            }
        }
    }
}
