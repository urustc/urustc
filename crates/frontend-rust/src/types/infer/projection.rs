//! The projections an inference table holds pending: recording one on its
//! variable's class, finding a class's, and the binders one is placed under
//! ([`Projection::placed`]).

use super::{Infer, Known, MANY_PROJECTIONS, NO_PROJECTION, Projection, Shape, T};
use crate::types::ty::{List, Region, Types};

impl Infer {
    /// Pushes pending projection `p`, recording it on its variable's
    /// class.
    pub fn push_projection(&mut self, p: Projection) {
        if let Some(Shape::Var(var)) = self.local_shape(p.var) {
            self.vars[var as usize].own_projection = true;
        }
        if let Some(root) = self.var_root(p.var) {
            self.save(root);
            let at = self.projections.len() as u32;
            let var = &mut self.vars[root as usize];
            var.projection = match var.projection {
                NO_PROJECTION => at,
                _ => MANY_PROJECTIONS,
            };
        }
        self.projections.push(p);
    }

    /// Whether `t`'s variable class (bound or not) holds the variable of
    /// a projection still pending: one recorded projection is checked
    /// directly, a merged class of several by a scan.
    pub fn pending_projection_var(&mut self, t: T) -> bool {
        let Some(root) = self.var_root(t) else {
            return false;
        };
        match self.vars[root as usize].projection {
            NO_PROJECTION => false,
            MANY_PROJECTIONS => (0..self.projections.len()).any(|at| {
                let p = self.projections[at].var;
                !self.projections[at].done && self.var_root(p) == Some(root)
            }),
            at => self.projections.get(at as usize).is_some_and(|p| !p.done),
        }
    }

    /// The pending projection `t`'s variable class records alone.
    pub fn pending_projection_at(&mut self, t: T) -> Option<usize> {
        let root = self.var_root(t)?;
        let at = self.vars[root as usize].projection;
        (at < MANY_PROJECTIONS && self.projections.get(at as usize).is_some_and(|p| !p.done))
            .then_some(at as usize)
    }

    /// [`Self::pending_projection_at`] of unbound variable `var`.
    pub fn pending_projection_of(&mut self, var: u32) -> Option<usize> {
        let root = self.root(var);
        let at = self.vars[root as usize].projection;
        (at < MANY_PROJECTIONS && self.projections.get(at as usize).is_some_and(|p| !p.done))
            .then_some(at as usize)
    }

    /// Whether a pending projection of `t`'s variable class names no
    /// bound region in its arguments, nor through a pending projection
    /// among its inputs (`<<W<u8> as A<'a>>::Out as B>::Out`).
    pub(super) fn unbound_projection_free(&mut self, t: T, types: &Types) -> bool {
        let Some(root) = self.var_root(t) else {
            return false;
        };
        let ats: Vec<usize> = match self.vars[root as usize].projection {
            NO_PROJECTION => return false,
            MANY_PROJECTIONS => (0..self.projections.len())
                .filter(|&at| {
                    let v = self.projections[at].var;
                    !self.projections[at].done && self.var_root(v) == Some(root)
                })
                .collect(),
            at => vec![at as usize],
        };
        ats.into_iter().any(|at| !self.projection_binds(at, types))
    }

    /// Whether pending projection `at` names a bound region in its
    /// arguments or in a pending projection among its inputs, without
    /// interning.
    fn projection_binds(&mut self, at: usize, types: &Types) -> bool {
        let mut work = vec![at];
        let mut seen = vec![at];
        while let Some(at) = work.pop() {
            let Some(p) = self.projections.get(at) else {
                continue;
            };
            if p.done {
                continue;
            }
            // A function's own lifetime is no pointer's (`fn f<'a>(m: &'a
            // mut u8) { let p: <u8 as A<'a>>::Out = m; }` normalizes at
            // the coercion).
            let pointers = p.pointers;
            if types.list(p.args).iter().any(|&r| {
                Region::from_raw(r)
                    .as_bound()
                    .is_some_and(|(d, _)| d < pointers)
            }) {
                return true;
            }
            let mut stack = p.targs.clone();
            while let Some(t) = stack.pop() {
                match self.known(t) {
                    Known::Ty(_) => {}
                    Known::Unbound => {
                        if let Some(root) = self.var_root(t) {
                            let inner = self.vars[root as usize].projection;
                            if inner != NO_PROJECTION
                                && inner != MANY_PROJECTIONS
                                && !seen.contains(&(inner as usize))
                            {
                                seen.push(inner as usize);
                                work.push(inner as usize);
                            }
                        }
                    }
                    Known::Pending(shape) => {
                        let mut next = 0;
                        while let Some(child) = self.shape_child(shape, next) {
                            stack.push(child);
                            next += 1;
                        }
                    }
                }
            }
        }
        false
    }

    /// How many binders a canonical argument moves under where
    /// [`Self::instantiate`] inserts it.
    pub(super) fn argument_shift(&self) -> u32 {
        match (self.shift_args, self.placing) {
            (true, _) => self.binder,
            (false, true) => self.place,
            _ => 0,
        }
    }

    /// The binders around a projection written with lifetime arguments
    /// `args` and type arguments `targs` under `binders` of them, if it is
    /// placed there ([`Projection::placed`]): it names a bound lifetime.
    pub fn placement(&mut self, args: List, targs: &[T], binders: u32, types: &Types) -> u32 {
        if binders == 0 {
            return 0;
        }
        let mut regions = types
            .list(args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        for &t in targs {
            self.regions_in(t, types, &mut regions);
        }
        match regions.iter().any(|r| r.as_bound().is_some()) || self.names_placed(targs) {
            true => binders,
            false => 0,
        }
    }

    /// Whether one of `targs` is itself the variable of a placed projection.
    fn names_placed(&self, targs: &[T]) -> bool {
        targs.iter().any(|&t| {
            let Some(Shape::Var(var)) = self.local_shape(t) else {
                return false;
            };
            let var = &self.vars[var as usize];
            let own = self.projections.get(var.projection as usize);
            var.own_projection && own.is_some_and(|p| p.placed > 0)
        })
    }

    /// Notes that the value of placed projection's variable `t` stands under
    /// `binders` binders.
    pub fn place(&mut self, t: T, binders: u32) {
        if let Some(Shape::Var(var)) = self.local_shape(t) {
            self.vars[var as usize].placed = binders.min(255) as u8;
        }
    }

    /// The binders variable `t`'s value stands under ([`Self::place`]).
    pub fn placed(&self, t: T) -> u32 {
        match self.local_shape(t) {
            Some(Shape::Var(var)) => u32::from(self.vars[var as usize].placed),
            _ => 0,
        }
    }
}
