// SPDX-License-Identifier: Apache-2.0
//! Clean-room tests for `compat::deque::Deque` (spec2 section 7, addendum
//! section 4): block and map geometry, request order, map growth and
//! re-centring, element addresses, pops and the GCC 15 destruction order.

mod cleanroom_containers_trace;

use cleanroom_containers_trace::{
    Allocator, Event, Fail, Mark, Rel, Req, Rng, mark, trace, trace_failing,
};
use urc_driver::compat::byte_string::StringError;
use urc_driver::compat::deque::Deque;

#[global_allocator]
static ALLOCATOR: Allocator = Allocator::new();

/// A 24-byte element (21 per 504-byte block) owning a request of `id + 1`
/// bytes, so each release names its element.
struct Owner(Vec<u8>);

impl Owner {
    fn new(id: usize) -> Self {
        Owner(Vec::with_capacity(id + 1))
    }
    fn id(&self) -> usize {
        self.0.capacity() - 1
    }
}

const OWNER_BLOCK: usize = 21;

fn owner_release(id: usize) -> Event {
    Rel(id + 1, 1)
}

#[test]
fn new_requests_an_eight_slot_map_then_one_block() {
    let (deque, events) = trace(|| Deque::<u64>::new().unwrap());
    assert_eq!(events, [Req(64, 8), Req(512, 8)]);
    assert!(deque.empty());
    assert_eq!(deque.size(), 0);
    assert_eq!(deque.max_size(), isize::MAX as usize / 8);
    let (_, events) = trace(|| drop(deque));
    assert_eq!(events, [Rel(512, 8), Rel(64, 8)]);

    let (result, events) = trace_failing(1, Deque::<u64>::new);
    assert!(result.is_err());
    assert_eq!(events, [Req(64, 8), Fail(512, 8), Rel(64, 8)]);
    let (result, events) = trace_failing(0, Deque::<u64>::new);
    assert!(result.is_err());
    assert_eq!(events, [Fail(64, 8)]);

    // Elements of 512 bytes or more get one-element blocks.
    let (_, events) = trace(|| drop(Deque::<[u8; 600]>::new().unwrap()));
    assert_eq!(events, [Req(64, 8), Req(600, 1), Rel(600, 1), Rel(64, 8)]);
    let (_, events) = trace(|| drop(Deque::<[u16; 256]>::new().unwrap()));
    assert_eq!(events, [Req(64, 8), Req(512, 2), Rel(512, 2), Rel(64, 8)]);
    let (_, events) = trace(|| drop(Deque::<[u8; 100]>::new().unwrap()));
    assert_eq!(events, [Req(64, 8), Req(500, 1), Rel(500, 1), Rel(64, 8)]);
}

/// The expected requests of pushing `count` u64 elements (64 per block) into
/// a new deque, with a mark before each push.
fn expected_u64_pushes(count: usize) -> Vec<Event> {
    let mut events = Vec::new();
    let (mut slots, mut start, mut finish, mut last) = (8usize, 3usize, 3usize, 0usize);
    for index in 0..count {
        events.push(Mark(index as u64));
        if last != 63 {
            last += 1;
            continue;
        }
        if finish == slots - 1 {
            let active = finish - start + 1;
            let needed = active + 1;
            if slots > 2 * needed {
                start = (slots - needed) / 2;
            } else {
                let new_slots = slots + slots.max(1) + 2;
                events.push(Req(new_slots * 8, 8));
                events.push(Rel(slots * 8, 8));
                slots = new_slots;
                start = (new_slots - needed) / 2;
            }
            finish = start + active - 1;
        }
        events.push(Req(512, 8));
        finish += 1;
        last = 0;
    }
    events
}

#[test]
fn pushes_append_blocks_and_grow_the_map_8_18_38_78_158() {
    let mut deque = Deque::<u64>::new().unwrap();
    let count = 64 * 70;
    let mut addresses = Vec::with_capacity(count);
    let (_, events) = trace(|| {
        for index in 0..count {
            mark(index as u64);
            addresses.push(deque.emplace_back(|| index as u64 * 3).unwrap());
        }
    });
    assert_eq!(events, expected_u64_pushes(count));
    let maps: Vec<usize> = events
        .iter()
        .filter_map(|event| match event {
            Req(size, 8) if *size != 512 => Some(size / 8),
            _ => None,
        })
        .collect();
    assert_eq!(maps, [18, 38, 78, 158]);
    assert_eq!(deque.size(), count);
    for (index, &address) in addresses.iter().enumerate() {
        assert_eq!(deque.element(index), address);
        assert_eq!(*deque.at(index), index as u64 * 3);
    }
    assert_eq!(deque.front(), 0);
}

#[test]
fn the_map_recentres_in_place_when_it_has_room() {
    let mut deque = Deque::<u64>::new().unwrap();
    // Fill slots 3..=7 (finish = 7 after 4 * 64 pushes), then empty the
    // front blocks so that only two blocks stay active.
    for index in 0..4 * 64 + 10 {
        deque.push_back(index).unwrap();
    }
    for _ in 0..3 * 64 {
        deque.pop_front();
    }
    assert_eq!(deque.front(), 3 * 64);
    // finish = 7, start = 6: the next block needs map room; 8 > 2 * 3, so the
    // two active slots move to (8 - 3) / 2 = 2 without any map request.
    let (_, events) = trace(|| {
        for index in 0..64 {
            deque.push_back(1000 + index).unwrap();
        }
    });
    assert_eq!(events, [Req(512, 8)]);
    let expected: Vec<u64> = (3 * 64..4 * 64 + 10).chain(1000..1064).collect();
    let values: Vec<u64> = (0..deque.size()).map(|index| *deque.at(index)).collect();
    assert_eq!(values, expected);
    // After re-centring at slot 2, the active run is 2..=4 and three more
    // blocks fit before the map grows again.
    let (_, events) = trace(|| {
        for index in 0..3 * 64 {
            deque.push_back(index).unwrap();
        }
    });
    assert_eq!(events, [Req(512, 8); 3]);
    let (_, events) = trace(|| {
        for index in 0..64 {
            deque.push_back(index).unwrap();
        }
    });
    // finish = 7 again with start = 2: active 6, needed 7, 8 <= 14: grow to
    // 18 slots.
    assert_eq!(events, [Req(144, 8), Rel(64, 8), Req(512, 8)]);
}

#[test]
fn pop_back_releases_an_empty_block_before_dropping_the_element() {
    let mut deque = Deque::new().unwrap();
    for id in 0..OWNER_BLOCK {
        deque.push_back(Owner::new(id)).unwrap();
    }
    // The 21st element filled block 0, so an empty finish block exists.
    let (_, events) = trace(|| deque.pop_back());
    assert_eq!(events, [Rel(504, 8), owner_release(20)]);
    let (_, events) = trace(|| deque.pop_back());
    assert_eq!(events, [owner_release(19)]);
    assert_eq!(deque.size(), 19);
    assert_eq!(deque.at(18).id(), 18);
}

#[test]
fn pop_front_drops_the_element_before_releasing_its_block() {
    let mut deque = Deque::new().unwrap();
    for id in 0..30 {
        deque.push_back(Owner::new(id)).unwrap();
    }
    let (_, events) = trace(|| {
        for _ in 0..OWNER_BLOCK - 1 {
            deque.pop_front();
        }
    });
    let expected: Vec<Event> = (0..OWNER_BLOCK - 1).map(owner_release).collect();
    assert_eq!(events, expected);
    let (_, events) = trace(|| deque.pop_front());
    assert_eq!(events, [owner_release(20), Rel(504, 8)]);
    assert_eq!(deque.at(0).id(), 21);
    assert_eq!(deque.size(), 9);
}

#[test]
fn drop_follows_the_gcc_15_block_order() {
    // Blocks: 0..=20, 21..=41, 42..=62, 63..=69 (finish, last = 7).
    let mut deque = Deque::new().unwrap();
    for id in 0..70 {
        deque.push_back(Owner::new(id)).unwrap();
    }
    for _ in 0..5 {
        deque.pop_front();
    }
    let (_, events) = trace(|| drop(deque));
    let mut expected: Vec<Event> = (21..63).map(owner_release).collect();
    expected.extend((5..21).map(owner_release));
    expected.extend((63..70).map(owner_release));
    expected.extend([Rel(504, 8); 4]);
    expected.push(Rel(64, 8));
    assert_eq!(events, expected);

    // A single active block drops first..last.
    let mut deque = Deque::new().unwrap();
    for id in 0..10 {
        deque.push_back(Owner::new(id)).unwrap();
    }
    deque.pop_front();
    deque.pop_back();
    let (_, events) = trace(|| drop(deque));
    let mut expected: Vec<Event> = (1..9).map(owner_release).collect();
    expected.extend([Rel(504, 8), Rel(64, 8)]);
    assert_eq!(events, expected);

    // Two blocks, the second empty: only the start block's elements.
    let mut deque = Deque::new().unwrap();
    for id in 0..OWNER_BLOCK {
        deque.push_back(Owner::new(id)).unwrap();
    }
    let (_, events) = trace(|| drop(deque));
    let mut expected: Vec<Event> = (0..OWNER_BLOCK).map(owner_release).collect();
    expected.extend([Rel(504, 8), Rel(504, 8), Rel(64, 8)]);
    assert_eq!(events, expected);
}

#[test]
fn failed_slow_path_requests_leave_the_deque_unchanged() {
    let mut deque = Deque::<u64>::new().unwrap();
    for index in 0..63 {
        deque.push_back(index).unwrap();
    }
    // The 64th element needs a new block: refuse it.
    let mut called = false;
    let (result, events) = trace_failing(0, || {
        deque.emplace_back(|| {
            called = true;
            7
        })
    });
    assert!(matches!(result, Err(StringError::Allocation(_))));
    assert!(!called);
    assert_eq!(events, [Fail(512, 8)]);
    assert_eq!(deque.size(), 63);
    deque.push_back(63).unwrap();
    // Grow to finish = 7, then refuse the map request.
    for index in 64..5 * 64 - 1 {
        deque.push_back(index).unwrap();
    }
    let (result, events) = trace_failing(0, || deque.push_back(999));
    assert!(matches!(result, Err(StringError::Allocation(_))));
    assert_eq!(events, [Fail(144, 8)]);
    // The block request after a successful map growth can fail too; the map
    // growth stays.
    let (result, events) = trace_failing(1, || deque.push_back(999));
    assert!(matches!(result, Err(StringError::Allocation(_))));
    assert_eq!(events, [Req(144, 8), Rel(64, 8), Fail(512, 8)]);
    let (_, events) = trace(|| deque.push_back(5 * 64 - 1).unwrap());
    assert_eq!(events, [Req(512, 8)]);
    let values: Vec<u64> = (0..deque.size()).map(|index| *deque.at(index)).collect();
    assert_eq!(values, (0..5 * 64).collect::<Vec<u64>>());
}

#[test]
fn one_element_blocks_take_the_slow_path_every_time() {
    let mut deque = Deque::<[u8; 600]>::new().unwrap();
    let (_, events) = trace(|| {
        for index in 0..6u8 {
            deque.push_back([index; 600]).unwrap();
        }
    });
    // Slots 3..=7 then growth to 18 at the fifth push.
    assert_eq!(
        events,
        [
            Req(600, 1),
            Req(600, 1),
            Req(600, 1),
            Req(600, 1),
            Req(144, 8),
            Rel(64, 8),
            Req(600, 1),
            Req(600, 1),
        ]
    );
    assert_eq!(deque.front()[0], 0);
    let (_, events) = trace(|| deque.pop_back());
    assert_eq!(events, [Rel(600, 1)]);
    let (_, events) = trace(|| deque.pop_front());
    assert_eq!(events, [Rel(600, 1)]);
    assert_eq!(deque.size(), 4);
    let firsts: Vec<u8> = (0..4).map(|index| deque.at(index)[0]).collect();
    assert_eq!(firsts, [1, 2, 3, 4]);
}

#[test]
fn random_operations_match_a_model() {
    let mut rng = Rng(0x1234_5678_9ABC_DEF1);
    let mut deque = Deque::<u32>::new().unwrap();
    let mut model = std::collections::VecDeque::new();
    let mut next = 0u32;
    for _ in 0..20000 {
        match rng.below(8) {
            0..=3 => {
                deque.push_back(next).unwrap();
                model.push_back(next);
                next += 1;
            }
            4 | 5 if !model.is_empty() => {
                assert_eq!(deque.front(), *model.front().unwrap());
                deque.pop_front();
                model.pop_front();
            }
            6 if !model.is_empty() => {
                deque.pop_back();
                model.pop_back();
            }
            _ => {}
        }
        assert_eq!(deque.size(), model.len());
        assert_eq!(deque.empty(), model.is_empty());
        if !model.is_empty() {
            let index = rng.below(model.len() as u64) as usize;
            assert_eq!(*deque.at(index), model[index]);
        }
    }
}

#[test]
#[should_panic]
fn element_past_the_end_panics() {
    let mut deque = Deque::<u64>::new().unwrap();
    deque.push_back(1).unwrap();
    deque.element(1);
}

#[test]
#[should_panic]
fn pop_front_of_an_empty_deque_panics() {
    Deque::<u64>::new().unwrap().pop_front();
}

#[test]
#[should_panic]
fn pop_back_of_an_empty_deque_panics() {
    Deque::<u64>::new().unwrap().pop_back();
}

#[test]
#[should_panic]
fn front_of_an_empty_deque_panics() {
    Deque::<u64>::new().unwrap().front();
}
