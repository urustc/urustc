//! Open goals that repeat while their own candidates are evaluated.
//!
//! An implementation whose condition is its trait again over a type its
//! header leaves open (`impl<'a, A> Neg for &'a Buffer<A> where &'a A:
//! Neg` for `&_: Neg`) asks the same question at every level, once per
//! such implementation: the search doubles with each level up to the
//! depth limit. Like rustc's, which compares the goals of its stack with
//! their variables renumbered, evaluation leaves a nested open goal that
//! repeats an active one undecided. (A closed goal's repetition is an
//! inductive cycle, [`Body::active`].)
//!
//! The active open goals' shapes lie in one arena, pushed and popped with
//! the evaluation: a goal's cost is its own size and a comparison with
//! the active goals of its trait.

use super::body::Body;
use super::infer::{T, VarKind, View};
use crate::names::FxMap;

/// The active nested open goals, outermost first.
#[derive(Default)]
pub(super) struct OpenGoals {
    /// Each goal's trait and where its shape starts in `shapes`.
    goals: Vec<(u32, u32)>,
    /// Shapes, a head before its children: its count of children where
    /// that varies, its tag and what tells it from another of the tag; a
    /// variable's kind and its number by first occurrence.
    shapes: Vec<u32>,
    /// The numbers of the shape being written.
    numbers: FxMap<u32, u32>,
}

impl OpenGoals {
    /// Drops the innermost goal.
    pub(super) fn pop(&mut self) {
        if let Some((_, start)) = self.goals.pop() {
            self.shapes.truncate(start as usize);
        }
    }
}

impl Body<'_, '_> {
    /// Makes the open goal of trait `def` over `targs` active, to be
    /// dropped with [`OpenGoals::pop`]; `false` (and nothing to drop) if
    /// it repeats an active one.
    pub(super) fn enter_open_goal(&mut self, def: u32, targs: &[T]) -> bool {
        let start = self.open_goals.shapes.len();
        self.open_goals.numbers.clear();
        for &t in targs {
            self.push_shape(t);
        }
        let goals = &self.open_goals;
        let shape = &goals.shapes[start..];
        let ends = goals.goals.iter().skip(1).map(|g| g.1 as usize);
        let mut active = goals.goals.iter().zip(ends.chain([start]));
        let repeats =
            active.any(|(&(d, from), to)| d == def && goals.shapes[from as usize..to] == *shape);
        match repeats {
            true => self.open_goals.shapes.truncate(start),
            false => self.open_goals.goals.push((def, start as u32)),
        }
        !repeats
    }

    /// Appends the shape of `t`.
    fn push_shape(&mut self, t: T) {
        let types = &self.cx.out.types;
        let out = &mut self.open_goals;
        let mut stack = vec![t];
        while let Some(t) = stack.pop() {
            let t = self.inf.shallow(t);
            if let Some(c) = t.as_canon() {
                out.shapes.extend([0, c]);
                continue;
            }
            let view = self.inf.view(t, types);
            if let View::Tuple(c)
            | View::Adt(_, c)
            | View::FnItem(_, _, c)
            | View::Function { params: c, .. } = view
            {
                let count = self.inf.child_count(c, types);
                out.shapes.push(count as u32);
                stack.extend((0..count).map(|at| self.inf.child(c, types, at)));
            }
            match view {
                View::Var(var) => {
                    let kind = match self.inf.var_kind(var) {
                        VarKind::General => 1,
                        VarKind::Int => 2,
                        VarKind::Float => 3,
                    };
                    let next = out.numbers.len() as u32;
                    let number = *out.numbers.entry(var).or_insert(next);
                    out.shapes.extend([kind, number]);
                }
                View::Tuple(_) => out.shapes.push(4),
                View::Adt(def, _) => out.shapes.extend([5, def]),
                View::FnItem(def, ..) => out.shapes.extend([6, def]),
                View::Function {
                    is_unsafe,
                    c_abi,
                    result,
                    ..
                } => {
                    out.shapes.extend([7, u32::from(is_unsafe), c_abi as u32]);
                    stack.push(result);
                }
                View::Array(e, len) => {
                    out.shapes.extend([8, len as u32, (len >> 32) as u32]);
                    stack.push(e);
                }
                View::ArrayN(e, n) => {
                    out.shapes.push(9);
                    stack.extend([n, e]);
                }
                View::Slice(e) => {
                    out.shapes.push(10);
                    stack.push(e);
                }
                View::Pointer(mutable, e) => {
                    out.shapes.extend([11, u32::from(mutable)]);
                    stack.push(e);
                }
                View::Reference(mutable, _, e) => {
                    out.shapes.extend([12, u32::from(mutable)]);
                    stack.push(e);
                }
                View::Pattern(e, pattern) => {
                    out.shapes.extend([13, pattern]);
                    stack.push(e);
                }
                View::Len(n) => out.shapes.extend([14, n as u32, (n >> 32) as u32]),
                // A local object or opaque application is only itself.
                View::Rigid | View::Never | View::Prim | View::Closure(_) => {
                    out.shapes.extend([15, t.0]);
                }
            }
        }
    }
}
