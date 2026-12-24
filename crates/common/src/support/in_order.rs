//! Items made on several threads and taken in their order.
//!
//! What a phase makes for each function often depends on that function alone,
//! while the output must not depend on which function was done first. Here
//! the crew makes the items and the calling thread takes them one after the
//! other, so everything `take` does happens as on one thread.

use crate::compat::threads::{Threads, crew};
use std::collections::VecDeque;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

/// Items made or being made ahead of the one to take next, for each thread.
/// Enough that a long item does not hold up the others.
const AHEAD: usize = 32;

struct Flow<T> {
    /// The first item no thread has begun, and the next to take.
    begun: usize,
    taken: usize,
    /// The items from `taken` on, as far as they are made.
    made: VecDeque<Option<T>>,
    /// Taken items, whose storage the next ones use.
    spare: Vec<T>,
    /// The taking thread has stopped, or a maker panicked.
    ended: bool,
}

struct Shared<T> {
    flow: Mutex<Flow<T>>,
    /// The next item to take is made.
    made: Condvar,
    /// Another item may be begun.
    room: Condvar,
    count: usize,
    ahead: usize,
}

impl<T: Default> Shared<T> {
    fn flow(&self) -> MutexGuard<'_, Flow<T>> {
        self.flow.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn may_begin(&self, flow: &Flow<T>) -> bool {
        flow.begun < self.count && flow.begun < flow.taken + self.ahead
    }

    /// Makes the next item no thread has begun.
    fn make(&self, mut flow: MutexGuard<'_, Flow<T>>, make: impl FnOnce(usize, &mut T)) {
        let index = flow.begun;
        flow.begun += 1;
        let mut item = flow.spare.pop().unwrap_or_default();
        drop(flow);
        make(index, &mut item);
        let mut flow = self.flow();
        let at = index - flow.taken;
        if flow.made.len() <= at {
            flow.made.resize_with(at + 1, || None);
        }
        flow.made[at] = Some(item);
        if at == 0 {
            self.made.notify_one();
        }
    }
}

/// Ends the flow for the other threads when its owner leaves, by a panic too.
struct End<'a, T: Default>(&'a Shared<T>, bool);

impl<T: Default> Drop for End<'_, T> {
    fn drop(&mut self) {
        if self.1 || std::thread::panicking() {
            self.0.flow().ended = true;
            self.0.made.notify_all();
            self.0.room.notify_all();
        }
    }
}

/// Makes the items `0..count` with `make` on up to `threads` threads and
/// passes each to `take` on this one, in order. A thread calls `state` first
/// and keeps what it returns for all it makes; `make` finds in an item what
/// an earlier one left there. Neither may show in what it makes, for which
/// items came before differs from run to run. The first failure is returned, and nothing
/// after it is taken. What `make` cannot do it leaves to `take`.
pub fn in_order<S, T: Default + Send, E>(
    threads: Threads,
    count: usize,
    state: impl Fn() -> S + Sync,
    make: impl Fn(&mut S, usize, &mut T) + Sync,
    mut take: impl FnMut(usize, &mut T) -> Result<(), E>,
) -> Result<(), E> {
    let shared = Shared {
        flow: Mutex::new(Flow {
            begun: 0,
            taken: 0,
            made: VecDeque::new(),
            spare: Vec::new(),
            ended: false,
        }),
        made: Condvar::new(),
        room: Condvar::new(),
        count,
        ahead: AHEAD * threads.most(),
    };
    let work = || {
        let _end = End(&shared, false);
        let mut state = state();
        let mut flow = shared.flow();
        while !flow.ended && flow.begun < count {
            if shared.may_begin(&flow) {
                shared.make(flow, |index, item| make(&mut state, index, item));
                flow = shared.flow();
            } else {
                flow = shared
                    .room
                    .wait(flow)
                    .unwrap_or_else(PoisonError::into_inner);
            }
        }
    };
    crew(threads, count.saturating_sub(1), &work, |crew| {
        let _end = End(&shared, true);
        crew.grow();
        let mut own = None;
        for index in 0..count {
            let mut flow = shared.flow();
            // The next item is ready, or this thread makes one meanwhile, or
            // it waits for the thread that is at it.
            let mut item = loop {
                if let Some(item) = flow.made.front_mut().and_then(Option::take) {
                    break item;
                }
                assert!(!flow.ended, "a thread making the items panicked");
                if shared.may_begin(&flow) {
                    let own = own.get_or_insert_with(&state);
                    shared.make(flow, |index, item| make(own, index, item));
                    crew.grow();
                    flow = shared.flow();
                } else {
                    flow = shared
                        .made
                        .wait(flow)
                        .unwrap_or_else(PoisonError::into_inner);
                }
            };
            flow.made.pop_front();
            flow.taken = index + 1;
            drop(flow);
            shared.room.notify_one();
            take(index, &mut item)?;
            shared.flow().spare.push(item);
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::in_order;
    use crate::compat::threads::Threads;

    #[test]
    fn items_and_the_first_failure_come_in_order() {
        for threads in [1, 2, 8] {
            let run = |fails: usize| {
                let mut taken = Vec::new();
                let result = in_order(
                    Threads::exactly(threads),
                    1000,
                    || 0u64,
                    |made, index, item: &mut Vec<usize>| {
                        *made += 1;
                        // Uneven work, so that later items finish first.
                        let steps = if index % 97 == 0 { 20_000 } else { 10 };
                        std::hint::black_box((0..steps).sum::<u64>());
                        item.clear();
                        item.extend(0..index % 7);
                    },
                    |index, item| {
                        assert_eq!(item.len(), index % 7);
                        if index >= fails && index % 3 == 0 {
                            return Err(index);
                        }
                        taken.push(index);
                        Ok(())
                    },
                );
                (result, taken)
            };
            assert_eq!(run(1000), (Ok(()), (0..1000).collect()));
            assert_eq!(run(500), (Err(501), (0..501).collect()));
        }
    }
}
