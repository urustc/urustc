//! The projections an inference table holds pending: recording one on its
//! variable's class, finding a class's, and the binders one is placed under
//! ([`Projection::placed`]).

use super::{Infer, Known, NO_PROJECTION, Projection, Shape, T};
use crate::short::Short;
use crate::types::ty::{List, Region, Types};

impl Infer {
    /// Pushes pending projection `p`, linking it onto its variable class's
    /// intrusive projection list in O(1) with rollback support.
    pub fn push_projection(&mut self, p: Projection) {
        if let Some(Shape::Var(var)) = self.local_shape(p.var) {
            self.vars[var as usize].own_projection = true;
        }
        let at = self.projections.len() as u32;
        self.proj_next.push(NO_PROJECTION);
        if let Some(root) = self.var_root(p.var) {
            self.save(root);
            let head = self.vars[root as usize].projection;
            if head == NO_PROJECTION {
                self.vars[root as usize].projection = at;
                self.vars[root as usize].projection_tail = at;
            } else {
                let tail = self.vars[root as usize].projection_tail;
                self.save_proj_next(tail);
                self.proj_next[tail as usize] = at;
                self.vars[root as usize].projection_tail = at;
            }
        }
        self.projections.push(p);
    }

    /// Collects all still-pending projections in `t`'s variable equivalence
    /// class in O(class size) without scanning unrelated projections.
    pub fn pending_projections_of(&mut self, t: T, out: &mut Short<usize, 4>) {
        out.retain(|_| false);
        let Some(root) = self.var_root(t) else {
            return;
        };
        let mut cur = self.vars[root as usize].projection;
        while cur != NO_PROJECTION {
            if let Some(p) = self.projections.get(cur as usize)
                && !p.done
            {
                out.push(cur as usize);
            }
            cur = self
                .proj_next
                .get(cur as usize)
                .copied()
                .unwrap_or(NO_PROJECTION);
        }
    }

    /// Whether `t`'s variable class (bound or not) holds any projection
    /// still pending, checked in O(class size).
    pub fn pending_projection_var(&mut self, t: T) -> bool {
        let Some(root) = self.var_root(t) else {
            return false;
        };
        let mut cur = self.vars[root as usize].projection;
        while cur != NO_PROJECTION {
            if self.projections.get(cur as usize).is_some_and(|p| !p.done) {
                return true;
            }
            cur = self
                .proj_next
                .get(cur as usize)
                .copied()
                .unwrap_or(NO_PROJECTION);
        }
        false
    }

    /// The pending projection `t`'s variable class records alone.
    pub fn pending_projection_at(&mut self, t: T) -> Option<usize> {
        let root = self.var_root(t)?;
        let at = self.single_projection(root)?;
        self.projections
            .get(at as usize)
            .is_some_and(|p| !p.done)
            .then_some(at as usize)
    }

    /// [`Self::pending_projection_at`] of unbound variable `var`.
    pub fn pending_projection_of(&mut self, var: u32) -> Option<usize> {
        let root = self.root(var);
        let at = self.single_projection(root)?;
        self.projections
            .get(at as usize)
            .is_some_and(|p| !p.done)
            .then_some(at as usize)
    }

    /// Whether a pending projection of `t`'s variable class names no
    /// bound region in its arguments, nor through a pending projection
    /// among its inputs (`<<W<u8> as A<'a>>::Out as B>::Out`).
    pub(super) fn unbound_projection_free(&mut self, t: T, types: &Types) -> bool {
        let mut ats: Short<usize, 4> = Short::new(0);
        self.pending_projections_of(t, &mut ats);
        ats.iter().any(|&at| !self.projection_binds(at, types))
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
                        if let Some(root) = self.var_root(t)
                            && let Some(inner) = self.single_projection(root)
                            && !seen.contains(&(inner as usize))
                        {
                            seen.push(inner as usize);
                            work.push(inner as usize);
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
            let own = (var.projection != NO_PROJECTION && var.projection == var.projection_tail)
                .then(|| self.projections.get(var.projection as usize))
                .flatten();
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
