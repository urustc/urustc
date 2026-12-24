//! An inline wave on several threads.
//!
//! The wave visits the callers bottom up, and what it does to one depends
//! on what it did to the functions it calls. So a component of the call
//! graph is one task, tried as soon as those it calls are done, and settled
//! in the wave's order ([`crate::in_turn`]). The result is that of one
//! thread.
//!
//! Three things a visit reads are shared by the whole wave: how many calls
//! of a function are left, what is left of the unit's budgets, and the
//! folded copies. A thread ahead of the turn counts with the first two as
//! far as it knows them and notes each answer it relied on. The turn checks
//! the notes. Tasks that ask for the last call of a function wait for its
//! other callers, so an answer is hardly ever wrong; if one is, the threads
//! stop there and start again with what is settled. A visit that needs a
//! folded copy is made in its turn.

use super::*;
use crate::compat::threads::Threads;
use crate::in_turn::{Hand, Job, Needs, in_turn};
use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

/// The instructions that keep one thread busy much longer than it takes to
/// give it its copy of the program.
const THREAD_LOAD: usize = 4096;

/// The tasks tried ahead of the turn, for each thread. Until its turn a
/// function is kept as it was and as it is, so without a bound a long task
/// at the turn could double the program behind it.
const AHEAD: usize = 32;

/// How often the threads may start in one wave. Each start costs a copy of
/// the program's tables and what was tried ahead.
const STARTS: usize = 8;

/// The threads of a wave.
pub struct Team<'a> {
    pub threads: Threads,
    /// Makes the callback of one more thread.
    pub simplify: &'a (dyn Fn() -> Box<Simplify<'a>> + Sync),
}

/// What a task took from a budget, and for which contents of it all the
/// answers are the same: from `least` on and `below`.
#[derive(Clone, Copy)]
struct Spent {
    spent: u64,
    least: u64,
    below: u64,
}

impl Spent {
    const NOTHING: Self = Self {
        spent: 0,
        least: 0,
        below: u64::MAX,
    };
}

/// An answer about the calls left of `callee`, given when the task itself
/// had removed `removed` of them.
#[derive(Clone, Copy)]
struct Answer {
    callee: u32,
    question: Left,
    removed: u32,
    holds: bool,
}

/// What a tried task leaves for its turn, beside the bodies and shapes.
struct Tried {
    answers: Vec<Answer>,
    spent: [Spent; 4],
    removed: Vec<u32>,
    refreshed: Vec<u32>,
}

/// What the threads of a wave share.
struct Wave {
    phase: Arc<Phase>,
    /// By function: its place in the wave's order.
    places: Vec<u32>,
    /// By task: its places.
    tasks: Vec<Range<u32>>,
    /// By function: the shape before the wave, and once it is visited.
    before: Vec<Shape>,
    after: Vec<OnceLock<Shape>>,
    /// The calls left by all tasks that are done.
    calls: Vec<AtomicU32>,
    tried: Vec<Mutex<Option<Tried>>>,
    /// The budgets that the last settled task left.
    budgets: Mutex<[u64; 4]>,
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A thread's notes about the task it runs ahead of the turn.
pub(super) struct Ahead {
    wave: Arc<Wave>,
    own: Range<u32>,
    shapes: Vec<Shape>,
    answers: RefCell<Vec<Answer>>,
    /// By function: the calls of it that the task has removed.
    pub(super) removed: Vec<u32>,
    budgets: [u64; 4],
    spent: [Cell<Spent>; 4],
    refreshed: Vec<u32>,
}

impl Ahead {
    fn new(wave: Arc<Wave>) -> Self {
        Self {
            removed: vec![0; wave.places.len()],
            wave,
            own: 0..0,
            shapes: Vec::new(),
            answers: RefCell::default(),
            budgets: [0; 4],
            spent: [const { Cell::new(Spent::NOTHING) }; 4],
            refreshed: Vec::new(),
        }
    }

    /// Begins with a task after one that removed the calls in `removed`.
    fn begin(&mut self, order: &[u32], own: Range<u32>, removed: &[u32]) {
        for &f in removed {
            self.removed[f as usize] = 0;
        }
        self.shapes.clear();
        let functions = &order[own.start as usize..own.end as usize];
        (self.shapes).extend(functions.iter().map(|&f| self.wave.before[f as usize]));
        self.own = own;
        self.answers.get_mut().clear();
        self.budgets = *locked(&self.wave.budgets);
        self.spent = [const { Cell::new(Spent::NOTHING) }; 4];
        self.refreshed.clear();
    }

    /// Whether the shape of `f` is known: a caller that comes later has the
    /// one from before the wave.
    pub(super) fn knows(&self, f: u32) -> bool {
        self.wave.places[f as usize] >= self.own.start
            || self.wave.after[f as usize].get().is_some()
    }

    pub(super) fn shape(&self, f: u32) -> &Shape {
        let place = self.wave.places[f as usize];
        if self.own.contains(&place) {
            &self.shapes[(place - self.own.start) as usize]
        } else {
            let before = &self.wave.before[f as usize];
            if place < self.own.start {
                self.wave.after[f as usize].get().unwrap_or(before)
            } else {
                before
            }
        }
    }

    pub(super) fn set_shape(&mut self, f: u32, shape: Shape) {
        let place = self.wave.places[f as usize] - self.own.start;
        self.shapes[place as usize] = shape;
    }

    pub(super) fn refresh(&mut self, f: u32) {
        self.refreshed.push(f);
    }

    pub(super) fn calls_left(&self, callee: u32, question: Left) -> bool {
        let removed = self.removed[callee as usize];
        let calls = self.wave.calls[callee as usize].load(Ordering::Relaxed);
        let holds = question.holds(calls.wrapping_sub(removed));
        self.answers.borrow_mut().push(Answer {
            callee,
            question,
            removed,
            holds,
        });
        holds
    }

    pub(super) fn covers(&self, unit: Unit, size: u64) -> bool {
        let cell = &self.spent[unit as usize];
        let mut spent = cell.get();
        let needed = spent.spent.saturating_add(size);
        let covers = needed <= self.budgets[unit as usize];
        if covers {
            spent.least = spent.least.max(needed);
        } else {
            spent.below = spent.below.min(needed);
        }
        cell.set(spent);
        covers
    }

    pub(super) fn spend(&mut self, unit: Unit, size: u64) {
        self.spent[unit as usize].get_mut().spent += size;
    }
}

impl InlineWaveRunner<'_> {
    fn facts(&self, symbol: SymbolId) -> Facts {
        let symbol = symbol as usize;
        let flag = |of: &[u8]| of.get(symbol).is_some_and(|&known| known != 0);
        Facts {
            read_only: flag(&self.program_.read_only_functions),
            nounwind: flag(self.nounwind_),
            unrolled: self.unrolled_size_.get(symbol).copied().unwrap_or(0),
        }
    }

    fn set_facts(&mut self, symbol: SymbolId, facts: Facts) -> Result<(), BadAlloc> {
        // A vector that is too short says no.
        fn set<T: Copy + Default + PartialEq>(
            of: &mut Vec<T>,
            symbol: usize,
            value: T,
        ) -> Result<(), BadAlloc> {
            if let Some(known) = of.get_mut(symbol) {
                *known = value;
            } else if value != T::default() {
                vector::resize(of, symbol + 1, T::default())?;
                of[symbol] = value;
            }
            Ok(())
        }
        let symbol = symbol as usize;
        let read_only = u8::from(facts.read_only);
        set(&mut self.program_.read_only_functions, symbol, read_only)?;
        set(self.nounwind_, symbol, u8::from(facts.nounwind))?;
        set(self.unrolled_size_, symbol, facts.unrolled)
    }
}

/// The wave's tasks from place `from` on, and which need which.
struct Tasks {
    tasks: Vec<Range<u32>>,
    needs: Needs,
    /// The instructions of the callers to visit.
    load: usize,
}

impl InlineWaveRunner<'_> {
    fn tasks(&self, from: usize) -> Tasks {
        let graph = &*self.graph_;
        let order = &graph.bottom_up;
        let mut task_of = vec![kNoId; graph.functions.len()];
        let mut tasks = Vec::new();
        let mut load = 0;
        let mut at = from;
        while at < order.len() {
            let start = at;
            let component = graph.component[order[at] as usize];
            let mut visited = false;
            while at < order.len() && graph.component[order[at] as usize] == component {
                let f = order[at];
                if self.is_visited(f as usize) {
                    visited = true;
                    load += self.shapes_[f as usize].size as usize;
                }
                at += 1;
            }
            if visited {
                for &f in &order[start..at] {
                    task_of[f as usize] = tasks.len() as u32;
                }
                tasks.push(start as u32..at as u32);
            }
        }
        // The callers of a function whose calls are counted, in their order.
        let mut pairs = Vec::new();
        let mut counted = Vec::new();
        for (task, places) in tasks.iter().enumerate() {
            let task = task as u32;
            for &f in &order[places.start as usize..places.end as usize] {
                let callees = graph.callee_first[f as usize]..graph.callee_first[f as usize + 1];
                for &g in &graph.callees[callees.start as usize..callees.end as usize] {
                    let needed = task_of[g as usize];
                    if needed != kNoId && needed != task {
                        pairs.push((task, needed));
                    }
                    if self.counts_calls(g) {
                        counted.push((g, task));
                    }
                }
            }
        }
        // Whoever may find itself the last caller waits for the others; the
        // late wave also asks whether two calls are left.
        let mut last = vec![[kNoId; 2]; graph.functions.len()];
        for &(g, task) in &counted {
            let last = &mut last[g as usize];
            if last[0] != task {
                *last = [task, last[0]];
            }
        }
        let late = self.wave_ == InlineWave::Late;
        for &(g, task) in &counted {
            let [last, second] = last[g as usize];
            if task != last {
                pairs.push((last, task));
                if late && task != second {
                    pairs.push((second, task));
                }
            }
        }
        pairs.sort_unstable();
        pairs.dedup();
        Tasks {
            needs: Needs::new(tasks.len(), &pairs),
            tasks,
            load,
        }
    }

    /// Whether the number of calls left of `g` can decide anything.
    fn counts_calls(&self, g: u32) -> bool {
        let symbol = self.graph_.functions[g as usize];
        if self.wave_ == InlineWave::Late {
            let flags = self.program_.symbols[symbol as usize].metadata.facts.flags;
            flags & (SF_NO_INLINE.0 | SF_REPLACEABLE.0) == 0
        } else {
            self.graph_.observed[g as usize] == 0 && discardable(self.program_, symbol)
        }
    }

    /// Runs the wave on the team's threads as far as they get, and returns
    /// the place of the first caller that is left to visit.
    pub(super) fn run_side_by_side(&mut self, team: &Team<'_>) -> Result<usize, BadAlloc> {
        let order: Vec<SymbolId> = (self.graph_.bottom_up.iter())
            .map(|&f| self.graph_.functions[f as usize])
            .collect();
        let mut from = 0;
        for _ in 0..STARTS {
            if team.threads == Threads::ONE {
                break;
            }
            let Tasks { tasks, needs, load } = self.tasks(from);
            let threads = team.threads.for_load(load, THREAD_LOAD);
            if threads == Threads::ONE || tasks.is_empty() {
                break;
            }
            let Some(phase) = self.program_.divide(&order, true)? else {
                break;
            };
            let wave = Arc::new(self.share(phase, tasks, from));
            self.notes_removed_ = true;
            let copy = self.program_.copy_for_thread()?;
            let (settled, failed) = self.run_tasks(team, threads, needs, &wave, &copy);
            self.notes_removed_ = false;
            drop(copy);
            let wave = Arc::try_unwrap(wave);
            let wave = wave.unwrap_or_else(|_| panic!("a thread still has the wave"));
            from = (wave.tasks.get(settled)).map_or(order.len(), |task| task.start as usize);
            self.program_.reunite(wave.phase, from)?;
            if failed {
                return Err(BadAlloc);
            }
        }
        Ok(from)
    }

    /// What the threads share, with every function that is no task's done.
    fn share(&self, phase: Arc<Phase>, tasks: Vec<Range<u32>>, from: usize) -> Wave {
        let graph = &*self.graph_;
        let mut places = vec![0; graph.functions.len()];
        for (place, &f) in graph.bottom_up.iter().enumerate() {
            places[f as usize] = place as u32;
        }
        let after: Vec<OnceLock<Shape>> = self.shapes_.iter().map(|_| OnceLock::new()).collect();
        let done = |places: Range<usize>| {
            for place in places {
                let f = graph.bottom_up[place] as usize;
                phase.pass_over(place, self.facts(graph.functions[f]));
                let _ = after[f].set(self.shapes_[f]);
            }
        };
        done(0..from);
        let mut at = from;
        for task in &tasks {
            done(at..task.start as usize);
            at = task.end as usize;
        }
        done(at..graph.bottom_up.len());
        Wave {
            phase,
            places,
            before: self.shapes_.clone(),
            after,
            calls: (self.calls_in_.iter().copied().map(AtomicU32::new)).collect(),
            tried: tasks.iter().map(|_| Mutex::new(None)).collect(),
            tasks,
            budgets: Mutex::new(self.budgets()),
        }
    }

    /// Tries and settles the tasks. Returns how many are settled and whether
    /// one failed in its turn.
    fn run_tasks(
        &mut self,
        team: &Team<'_>,
        threads: Threads,
        needs: Needs,
        wave: &Arc<Wave>,
        copy: &Program,
    ) -> (usize, bool) {
        let options = self.options_;
        let original_size = self.original_size_;
        let kind = self.wave_;
        let absorb_single = self.budgets_.absorb_single;
        let graph = Arc::clone(&self.graph_);
        let nounwind = self.nounwind_.clone();
        let unrolled = self.unrolled_size_.clone();
        let failed = AtomicBool::new(false);
        let work = |hand: &Hand<'_, &mut Self>| {
            let settle = |task: usize, main: &mut Self, again: bool| {
                let done = main.settle_task(wave, task, again);
                let go_on = !main.program_.differs_from_copies();
                if again && !done {
                    failed.store(true, Ordering::Relaxed);
                }
                (done, go_on)
            };
            // A thread gets its copies with its first task. It keeps them,
            // and the passes' reused tables, for whichever tasks follow:
            // what one leaves there must not show in the result of another.
            let task = loop {
                match hand.next() {
                    None => return,
                    Some(Job::Try(task)) => break task,
                    Some(Job::Settle { task, main, again }) => {
                        let (done, go_on) = settle(task, main, again);
                        hand.settled(task, main, done, go_on);
                    }
                }
            };
            let Ok(mut program) = copy.copy_for_thread() else {
                hand.tried(task, false);
                return;
            };
            let mut stats = OptimizerStats::default();
            let mut budgets = InlineBudgets {
                absorb_single,
                ..InlineBudgets::default()
            };
            let mut nounwind = nounwind.clone();
            let mut unrolled = unrolled.clone();
            let mut simplify = (team.simplify)();
            let mut own = InlineWaveRunner::new(
                &mut program,
                options,
                &mut stats,
                kind,
                &mut budgets,
                (original_size, &mut unrolled),
                (&mut nounwind, &mut *simplify, false),
            );
            own.graph_ = Arc::clone(&graph);
            own.notes_removed_ = true;
            own.ahead_ = Some(Ahead::new(Arc::clone(wave)));
            hand.tried(task, own.try_task(wave, task));
            while let Some(job) = hand.next() {
                match job {
                    Job::Try(task) => hand.tried(task, own.try_task(wave, task)),
                    Job::Settle { task, main, again } => {
                        let (done, go_on) = settle(task, main, again);
                        hand.settled(task, main, done, go_on);
                    }
                }
            }
        };
        let ahead = AHEAD * threads.most();
        let (_, settled) = in_turn(threads, needs, ahead, self, &work);
        (settled, failed.into_inner())
    }

    fn visit_all(&mut self, places: Range<u32>) -> Result<(), BadAlloc> {
        self.program_.begin_visit(places.clone())?;
        for place in places {
            let f = self.graph_.bottom_up[place as usize] as usize;
            if self.is_visited(f) {
                self.visit(f)?;
            }
        }
        Ok(())
    }

    /// Runs a task ahead of its turn. Whether later tasks can use it.
    fn try_task(&mut self, wave: &Wave, task: usize) -> bool {
        let places = wave.tasks[task].clone();
        let graph = Arc::clone(&self.graph_);
        let functions = &graph.bottom_up[places.start as usize..places.end as usize];
        let symbol = |f: u32| graph.functions[f as usize];
        if let Some(ahead) = &mut self.ahead_ {
            ahead.begin(&graph.bottom_up, places.clone(), &self.removed_);
        }
        self.removed_.clear();
        let before: Vec<Facts> = functions.iter().map(|&f| self.facts(symbol(f))).collect();
        let made = self.visit_all(places.clone()).is_ok();
        let found: Vec<Facts> = functions.iter().map(|&f| self.facts(symbol(f))).collect();
        let made = self.program_.end_visit(made, &found);
        // Callers that come earlier find the functions as they were.
        let mut kept = true;
        for (&f, facts) in functions.iter().zip(before) {
            kept &= self.set_facts(symbol(f), facts).is_ok();
        }
        let ahead = self.ahead_.as_mut().expect("a thread ahead of the turn");
        if !made || !kept {
            return false;
        }
        for (&f, shape) in functions.iter().zip(&ahead.shapes) {
            let _ = wave.after[f as usize].set(*shape);
        }
        for &f in &self.removed_ {
            wave.calls[f as usize].fetch_sub(1, Ordering::Relaxed);
        }
        *locked(&wave.tried[task]) = Some(Tried {
            answers: ahead.answers.take(),
            spent: ahead.spent.each_ref().map(Cell::get),
            removed: self.removed_.clone(),
            refreshed: std::mem::take(&mut ahead.refreshed),
        });
        true
    }

    /// Settles a task in its turn; if it is to be made `again`, by making
    /// it now. False if an answer was wrong or the visit failed.
    fn settle_task(&mut self, wave: &Wave, task: usize, again: bool) -> bool {
        let places = wave.tasks[task].clone();
        let done = if again {
            self.make_in_turn(wave, places.clone())
        } else {
            let tried = locked(&wave.tried[task]).take();
            tried.is_some_and(|tried| self.take_over(wave, places.clone(), &tried))
        };
        if done {
            *locked(&wave.budgets) = self.budgets();
            for place in places {
                wave.phase.settle(place as usize);
            }
        }
        done
    }

    fn make_in_turn(&mut self, wave: &Wave, places: Range<u32>) -> bool {
        self.removed_.clear();
        let made = self.visit_all(places.clone()).is_ok();
        let graph = Arc::clone(&self.graph_);
        let functions = &graph.bottom_up[places.start as usize..places.end as usize];
        let found: Vec<Facts> = (functions.iter())
            .map(|&f| self.facts(graph.functions[f as usize]))
            .collect();
        let made = self.program_.end_visit(made, &found);
        if made {
            for &f in functions {
                let _ = wave.after[f as usize].set(self.shapes_[f as usize]);
            }
            for &f in &self.removed_ {
                wave.calls[f as usize].fetch_sub(1, Ordering::Relaxed);
            }
        }
        made
    }

    /// Makes a tried task's effects those of the wave if its answers hold.
    fn take_over(&mut self, wave: &Wave, places: Range<u32>, tried: &Tried) -> bool {
        let right = |answer: &Answer| {
            let calls = self.calls_in_[answer.callee as usize];
            answer.question.holds(calls.wrapping_sub(answer.removed)) == answer.holds
        };
        let budgets = self.budgets();
        let mut spent = tried.spent.iter().zip(budgets);
        if !tried.answers.iter().all(right)
            || !spent.all(|(spent, budget)| spent.least <= budget && budget < spent.below)
        {
            return false;
        }
        for (unit, spent) in [Unit::Force, Unit::Growth, Unit::Nest, Unit::Once]
            .into_iter()
            .zip(&tried.spent)
        {
            self.spend(unit, spent.spent);
        }
        for &f in &tried.removed {
            let calls = &mut self.calls_in_[f as usize];
            *calls = calls.wrapping_sub(1);
        }
        for &f in &tried.refreshed {
            self.folded_first_[f as usize] = kNoId;
        }
        let graph = Arc::clone(&self.graph_);
        for place in places {
            let f = graph.bottom_up[place as usize] as usize;
            if let Some(shape) = wave.after[f].get() {
                self.shapes_[f] = *shape;
            }
            let facts = wave.phase.facts(place as usize);
            let facts = facts.expect("facts of a task that is done");
            if self.set_facts(graph.functions[f], facts).is_err() {
                return false;
            }
        }
        true
    }
}
