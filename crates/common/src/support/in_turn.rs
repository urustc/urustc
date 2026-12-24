//! Tasks that build on one another, tried on several threads and settled in
//! their order.
//!
//! A sequential loop over functions often needs, for one of them, only what
//! it made of a few others. Its tasks then run as soon as those are done,
//! while the result stays that of the loop: every task is *settled* in its
//! turn, one after the other, by whichever thread has the main state. A task
//! that cannot tell its result before its turn says so and is made then.

use crate::compat::threads::{Crew, Threads, crew};
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

/// Which tasks need which: a task may need only earlier ones.
#[derive(Default)]
pub struct Needs {
    /// How many tasks each still waits for.
    missing: Vec<u32>,
    /// The tasks that wait for task `t` are
    /// `waiting[first[t]..first[t + 1]]`.
    first: Vec<u32>,
    waiting: Vec<u32>,
}

impl Needs {
    /// `count` tasks that need nothing.
    pub fn none(count: usize) -> Self {
        Self::new(count, &[])
    }

    /// `count` tasks and the pairs of a task and an earlier one it needs. A
    /// pair may occur twice.
    pub fn new(count: usize, pairs: &[(u32, u32)]) -> Self {
        let mut needs = Self {
            missing: vec![0; count],
            first: vec![0; count + 1],
            waiting: vec![0; pairs.len()],
        };
        for &(task, earlier) in pairs {
            debug_assert!(earlier < task);
            needs.missing[task as usize] += 1;
            needs.first[earlier as usize + 1] += 1;
        }
        for at in 0..count {
            needs.first[at + 1] += needs.first[at];
        }
        let mut next = needs.first.clone();
        for &(task, earlier) in pairs {
            let place = &mut next[earlier as usize];
            needs.waiting[*place as usize] = task;
            *place += 1;
        }
        needs
    }
}

/// What a thread is to do next.
pub enum Job<M> {
    /// Try this task, whose needs are met, and say [`Hand::tried`].
    Try(usize),
    /// Settle this task, all earlier ones being settled, and say
    /// [`Hand::settled`]. If `again`, trying it did not do: make it now.
    Settle { task: usize, main: M, again: bool },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Open,
    Tried,
    /// To be made in its turn.
    Waits,
}

struct Flow<M> {
    /// The tasks whose needs are met, the earliest first.
    ready: BinaryHeap<Reverse<u32>>,
    states: Vec<State>,
    needs: Needs,
    /// The first task that is not settled.
    turn: usize,
    /// The main state, unless a thread is settling.
    main: Option<M>,
    /// The threads that wait for a job.
    idle: usize,
    stopped: bool,
}

struct Schedule<M> {
    flow: Mutex<Flow<M>>,
    changed: Condvar,
    /// How far ahead of the turn a task may be tried.
    ahead: usize,
}

impl<M> Schedule<M> {
    fn flow(&self) -> MutexGuard<'_, Flow<M>> {
        self.flow.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The earliest task to try, if it is within reach.
    fn reachable(&self, flow: &Flow<M>) -> Option<usize> {
        let &Reverse(task) = flow.ready.peek()?;
        let task = task as usize;
        (task < flow.turn.saturating_add(self.ahead)).then_some(task)
    }

    /// Wakes one idle thread if there is a job. It wakes the next one in its
    /// turn, so no job is left while a thread idles.
    fn tell(&self, flow: MutexGuard<'_, Flow<M>>) {
        let job = flow.may_settle() || self.reachable(&flow).is_some();
        let wake = flow.idle != 0 && job;
        drop(flow);
        if wake {
            self.changed.notify_one();
        }
    }
}

impl<M> Flow<M> {
    fn may_settle(&self) -> bool {
        let state = self.states.get(self.turn);
        self.main.is_some() && state.is_some_and(|&state| state != State::Open)
    }

    /// The tasks that need `task` have one need less.
    fn release(&mut self, task: usize) {
        for at in self.needs.first[task]..self.needs.first[task + 1] {
            let next = self.needs.waiting[at as usize];
            let missing = &mut self.needs.missing[next as usize];
            *missing -= 1;
            if *missing == 0 {
                self.ready.push(Reverse(next));
            }
        }
    }
}

/// A thread's access to the tasks.
pub struct Hand<'a, M> {
    schedule: &'a Schedule<M>,
    /// On the calling thread, those it can still get help from.
    grow: &'a dyn Fn(),
}

impl<M> Hand<'_, M> {
    /// The next job, waiting for one if need be; None once all tasks are
    /// settled or one could not be.
    pub fn next(&self) -> Option<Job<M>> {
        (self.grow)();
        let mut flow = self.schedule.flow();
        loop {
            if flow.stopped || flow.turn == flow.states.len() {
                return None;
            }
            if flow.may_settle()
                && let Some(main) = flow.main.take()
            {
                let job = Job::Settle {
                    task: flow.turn,
                    main,
                    again: flow.states[flow.turn] == State::Waits,
                };
                self.schedule.tell(flow);
                return Some(job);
            }
            if let Some(task) = self.schedule.reachable(&flow) {
                flow.ready.pop();
                self.schedule.tell(flow);
                return Some(Job::Try(task));
            }
            flow.idle += 1;
            flow = (self.schedule.changed.wait(flow)).unwrap_or_else(PoisonError::into_inner);
            flow.idle -= 1;
        }
    }

    /// The task was tried. Its result counts if it was `made`, and later
    /// tasks may use it; otherwise it is made in its turn.
    pub fn tried(&self, task: usize, made: bool) {
        let mut flow = self.schedule.flow();
        if made {
            flow.states[task] = State::Tried;
            flow.release(task);
        } else {
            flow.states[task] = State::Waits;
        }
        self.schedule.tell(flow);
    }

    /// The task is settled if `done`; else it is the first that is not. No
    /// other job is given out unless the threads shall `go_on`.
    pub fn settled(&self, task: usize, main: M, done: bool, go_on: bool) {
        let mut flow = self.schedule.flow();
        debug_assert!(flow.turn == task);
        flow.main = Some(main);
        if done {
            flow.turn += 1;
            if flow.states[task] == State::Waits {
                flow.release(task);
            }
        }
        flow.stopped |= !done || !go_on;
        if flow.stopped || flow.turn == flow.states.len() {
            drop(flow);
            self.schedule.changed.notify_all();
        } else {
            self.schedule.tell(flow);
        }
    }
}

/// Ends the schedule for the other threads when one of them panics.
struct End<'a, M>(&'a Schedule<M>);

impl<M> Drop for End<'_, M> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            self.0.flow().stopped = true;
            self.0.changed.notify_all();
        }
    }
}

/// Runs `work` on up to `threads` threads, this one included, until the
/// tasks are settled in their order or one of them cannot be. No task more
/// than `ahead` after the turn is tried. Returns the main state and the
/// number of tasks that are settled.
pub fn in_turn<M: Send>(
    threads: Threads,
    needs: Needs,
    ahead: usize,
    main: M,
    work: &(dyn Fn(&Hand<'_, M>) + Sync),
) -> (M, usize) {
    let count = needs.missing.len();
    let ready = (needs.missing.iter().enumerate())
        .filter(|&(_, &missing)| missing == 0)
        .map(|(task, _)| Reverse(task as u32))
        .collect();
    let schedule = Schedule {
        flow: Mutex::new(Flow {
            ready,
            states: vec![State::Open; count],
            needs,
            turn: 0,
            main: Some(main),
            idle: 0,
            stopped: false,
        }),
        changed: Condvar::new(),
        ahead: ahead.max(1),
    };
    let run = |grow: &dyn Fn()| {
        let _end = End(&schedule);
        work(&Hand {
            schedule: &schedule,
            grow,
        });
    };
    crew(
        threads,
        count.saturating_sub(1),
        &|| run(&|| {}),
        |crew: &Crew| run(&|| crew.grow()),
    );
    let flow = schedule.flow.into_inner();
    let flow = flow.unwrap_or_else(PoisonError::into_inner);
    (flow.main.expect("the main state is back"), flow.turn)
}

#[cfg(test)]
mod tests {
    use super::{Job, Needs, in_turn};
    use crate::compat::threads::Threads;
    use std::sync::atomic::{AtomicU64, Ordering};

    /// Each task's number is made of those of the tasks it needs, and every
    /// tenth one's also of the sum over all earlier tasks.
    fn run(threads: u16, stop: usize) -> (Vec<u64>, usize) {
        const COUNT: usize = 600;
        let needed = |task: usize| {
            let of = [task / 2, task / 3 + 1, task.wrapping_sub(5)];
            of.into_iter().filter(move |&other| other < task)
        };
        let mut pairs = Vec::new();
        for task in 0..COUNT {
            pairs.extend(needed(task).map(|other| (task as u32, other as u32)));
        }
        let numbers: Vec<AtomicU64> = (0..COUNT).map(|_| AtomicU64::new(0)).collect();
        let make = |task: usize| {
            let steps = if task.is_multiple_of(50) { 40_000 } else { 100 };
            let start = std::hint::black_box((0..steps).sum::<u64>()) / steps;
            needed(task).fold(start + task as u64, |sum, other| {
                let number = numbers[other].load(Ordering::Relaxed);
                assert!(number != 0, "{task} needs {other}");
                sum.wrapping_mul(31).wrapping_add(number)
            }) | 1
        };
        in_turn(
            Threads::exactly(threads),
            Needs::new(COUNT, &pairs),
            100,
            Vec::new(),
            &|hand| {
                while let Some(job) = hand.next() {
                    match job {
                        Job::Try(task) => {
                            let made = task % 10 != 7;
                            if made {
                                numbers[task].store(make(task), Ordering::Relaxed);
                            }
                            hand.tried(task, made);
                        }
                        Job::Settle {
                            task,
                            mut main,
                            again,
                        } => {
                            assert_eq!((main.len(), again), (task, task % 10 == 7));
                            if again {
                                let sum = main.iter().fold(0u64, |sum, n| sum.wrapping_add(*n));
                                numbers[task].store(make(task) ^ (sum << 1), Ordering::Relaxed);
                            }
                            let done = task != stop;
                            if done {
                                main.push(numbers[task].load(Ordering::Relaxed));
                            }
                            hand.settled(task, main, done, true);
                        }
                    }
                }
            },
        )
    }

    #[test]
    fn tasks_settle_in_order_on_any_number_of_threads() {
        let one = run(1, usize::MAX);
        assert_eq!((one.0.len(), one.1), (600, 600));
        for threads in [2, 8] {
            assert_eq!(run(threads, usize::MAX), one);
            assert_eq!(run(threads, 321), (one.0[..321].to_vec(), 321));
        }
    }
}
