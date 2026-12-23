//! The trait goal that decided a variable's class ([`super::Var::decided`]):
//! recorded as goals select, read when a mismatch is reported
//! (`types::decided`).

use super::{CALLABLE, GIVEN, Infer, NORMALIZED, T};
use crate::names::NONE;

impl Infer {
    /// The node of the goal that decided the class of variable `t`, a
    /// projection's too.
    pub fn class_decided(&mut self, t: T) -> u32 {
        match self.var_root(t) {
            Some(root) => self.vars[root as usize].decided,
            None => NONE,
        }
    }

    /// The node of the goal that decided bound variable `t`'s value.
    pub fn decided_by(&mut self, mut t: T) -> u32 {
        let mut decided = NONE;
        while let Some((next, node)) = self.decided_step(t) {
            (t, decided) = (next, node);
        }
        match decided {
            NONE | NORMALIZED => NONE,
            _ => decided & !(GIVEN | CALLABLE),
        }
    }

    /// Records that the goal at `node` decided variable `t`.
    pub fn decide(&mut self, t: T, node: u32) {
        if let Some(root) = self.var_root(t) {
            self.decide_var(root, node);
        }
    }

    /// [`Infer::decide`] of variable `var`.
    pub fn decide_var(&mut self, var: u32, node: u32) {
        let root = self.root(var) as usize;
        if self.vars[root].decided == NONE && self.vars[root].value.is_some() {
            self.vars[root].decided = node;
        }
    }

    /// Has variable `var` keep no goal that decided it: what differs from
    /// its type is itself in error.
    pub fn own_type(&mut self, var: u32) {
        let root = self.root(var) as usize;
        self.vars[root].decided = NONE;
    }
}
