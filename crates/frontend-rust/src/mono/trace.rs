//! The collection trace (PA25): the order the walk demanded instances
//! in, by frame, and where each body's constants were evaluated.
//!
//! The reference evaluates a body's constants after its values are
//! walked, the last demanded first, and demands only the procedures the
//! evaluated values point to: a `const fn` an initializer only calls
//! takes no number, and a function pointer in the value is numbered and
//! walked where the constant is (probes `l211/fnptr`). The walk cannot
//! evaluate, so it walks each initializer as a body and records a trace;
//! once the lowering has evaluated the constants,
//! [`Mono::renumber`] replays the trace with each constant's value in
//! place of its initializer's walk. A constant without a value replays
//! its walk, so a trace without values numbers each instance by its
//! position.
//!
//! An object table a value names is an object use of the body that
//! evaluates the constant, selected with the object uses the constant
//! defers to it: after the body's own, in evaluation order (probes
//! `l214/vt*`: a `const fn` building the object, `t10` mixing both
//! kinds). Each table's selection is a segment of its own, so the replay
//! can select it there.

use super::Mono;
use crate::names::NONE;

/// A step of a frame's walk.
#[derive(Clone, Copy, Debug)]
pub enum Event {
    /// The instance was reserved.
    Reserve(u32),
    /// The frame of this segment was walked.
    Walk(u32),
    /// Constant `key`'s initializer was walked as this segment: the
    /// replay demands its value's procedures instead.
    Const(u32, u32),
    /// The existing instance was demanded again: a replay that has not
    /// numbered it (only an initializer demanded it so far) numbers and
    /// walks it here.
    Use(u32),
    /// An ordinary body walked before was demanded again: a replay that
    /// has not walked its segment walks it here.
    Revisit(u32),
    /// In a value's demands only: the object table the value names.
    Table(u32),
    /// Constant `key`'s object uses, deferred to the body that evaluated
    /// it: a replay with its value selects the value's tables here.
    Deferred(u32),
}

/// The walk's trace: segment 0 is the walk's roots.
#[derive(Default)]
pub struct Trace {
    pub segments: Vec<Vec<Event>>,
    /// Per instance with a walked frame, its segment.
    pub inst_seg: crate::names::FxMap<u32, u32>,
    /// Per ordinary, closure or initializer body walked, its segment.
    pub body_seg: crate::names::FxMap<u32, u32>,
    /// Per constant key whose initializer was walked as a body's
    /// constant, its segment.
    pub const_seg: crate::names::FxMap<u32, u32>,
    /// Per object table selected, its selection's segment.
    pub table_seg: crate::names::FxMap<u32, u32>,
}

impl Mono {
    /// Each instance's number: the trace replayed with `value`, which
    /// gives the demands of an evaluated constant's value in order
    /// ([`Event::Use`] of an instance, [`Event::Revisit`] of a body,
    /// [`Event::Const`] of a static, [`Event::Table`] of an object
    /// table), or `None` to replay its walk. An instance the replay never
    /// demands takes a number after every demanded one.
    pub fn renumber(&self, mut value: impl FnMut(u32) -> Option<Vec<Event>>) -> Vec<u32> {
        let trace = &self.trace;
        let mut number = vec![NONE; self.instances.len()];
        let mut next = self.ordinary;
        let mut done = vec![false; trace.segments.len()];
        let mut lists: Vec<Vec<Event>> = Vec::new();
        // Per constant replayed with its value, the tables it names.
        let mut tables: crate::names::FxMap<u32, Vec<u32>> = Default::default();
        // (segment, or a value's list past the segments; position)
        let mut stack: Vec<(usize, usize)> = Vec::new();
        if !trace.segments.is_empty() {
            done[0] = true;
            stack.push((0, 0));
        }
        let segments = trace.segments.len();
        while let Some(top) = stack.last_mut() {
            let list = match top.0 < segments {
                true => &trace.segments[top.0],
                false => &lists[top.0 - segments],
            };
            let Some(&event) = list.get(top.1) else {
                stack.pop();
                continue;
            };
            top.1 += 1;
            let walk = |s: u32, done: &mut [bool], stack: &mut Vec<(usize, usize)>| {
                if !std::mem::replace(&mut done[s as usize], true) {
                    stack.push((s as usize, 0));
                }
            };
            match event {
                Event::Reserve(i) => {
                    if number[i as usize] == NONE {
                        number[i as usize] = next;
                        next += 1;
                    }
                }
                Event::Use(i) => {
                    if number[i as usize] == NONE {
                        number[i as usize] = next;
                        next += 1;
                        if let Some(&s) = trace.inst_seg.get(&i) {
                            walk(s, &mut done, &mut stack);
                        }
                    }
                }
                Event::Walk(s) | Event::Revisit(s) => walk(s, &mut done, &mut stack),
                Event::Const(key, s) => {
                    if done[s as usize] {
                        continue;
                    }
                    match value(key) {
                        Some(mut list) => {
                            done[s as usize] = true;
                            let named = list
                                .iter()
                                .filter_map(|e| match *e {
                                    Event::Table(t) => Some(t),
                                    _ => None,
                                })
                                .collect();
                            tables.insert(key, named);
                            list.retain(|e| !matches!(e, Event::Table(_)));
                            lists.push(list);
                            stack.push((segments + lists.len() - 1, 0));
                        }
                        None => walk(s, &mut done, &mut stack),
                    }
                }
                Event::Deferred(key) => {
                    // (Pushed the last first: each is selected in order.)
                    for t in tables.remove(&key).unwrap_or_default().into_iter().rev() {
                        if let Some(&s) = trace.table_seg.get(&t) {
                            walk(s, &mut done, &mut stack);
                        }
                    }
                }
                Event::Table(_) => {}
            }
        }
        for n in &mut number {
            if *n == NONE {
                *n = next;
                next += 1;
            }
        }
        number
    }
}
