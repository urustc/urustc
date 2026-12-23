//! The semantic view's order for a dot call only literals leave open
//! (PA20 `selection/tuple-receiver/inferred-key`): `(3, a).agrees(&(3,
//! b))` picks its method before the literals have a type, and the goal,
//! the callee and the receiver are listed once the body's end gives them
//! one, ahead of the node types.

use super::TResult;
use super::body::Body;
use super::infer::{T, VarKind, View};
use super::ty::{List, Region, Subst, TyId};

impl Body<'_, '_> {
    /// Whether only literals' types are open in `t`, a type around them.
    pub(super) fn open_numbers(&mut self, t: T) -> bool {
        if matches!(self.view(t), View::Var(_)) {
            return false;
        }
        let mut vars = Vec::new();
        self.unbound_vars(t, &mut vars);
        !vars.is_empty()
            && vars
                .iter()
                .all(|&v| self.inf.var_kind(v) != VarKind::General)
    }

    /// Whether a type variable stands for a part of the type `t` is,
    /// bound by now or not: it was made before that part was known.
    pub(super) fn met_open(&mut self, t: T) -> bool {
        let mut parts = vec![self.inf.shallow(t)];
        while let Some(t) = parts.pop() {
            if t.as_canon().is_some() {
                continue;
            }
            if self.inf.is_var(t) {
                return true;
            }
            match self.view(t) {
                View::Reference(_, _, referent) => parts.push(referent),
                View::Tuple(items) | View::Adt(_, items) => {
                    let types = &self.cx.out.types;
                    let count = self.inf.child_count(items, types);
                    parts.extend((0..count).map(|at| self.inf.child(items, types, at)));
                }
                _ => {}
            }
        }
        false
    }

    /// The trait arguments `header` of an implementation over `count`
    /// lifetimes, instantiated at a goal `targs` still in inference's
    /// form: the goal's own types are listed after it, as the two are
    /// related. `None` for a goal already listed.
    pub(super) fn open_header(
        &mut self,
        node: crate::syntax::NodeId,
        (header, count): (List, u32),
        targs: &[T],
    ) -> Option<Vec<Region>> {
        if count == 0 || self.sem.proofs.goal.is_some() {
            return None;
        }
        if targs.iter().all(|t| t.as_canon().is_some()) {
            return None;
        }
        let regions: Vec<Region> = (0..count)
            .map(|_| self.fresh_region(node, "inference"))
            .collect();
        let items: Vec<TyId> = self.cx.out.types.list(header).to_vec();
        for t in items {
            let s = Subst {
                regions: Some(&regions),
                types: &[],
            };
            self.cx.out.types.subst_in_order(t, s);
        }
        Some(regions)
    }

    /// Interns the picks `nodes` that literals left open, in three rounds
    /// over them: the callees, then each receiver with the borrow that
    /// meets it, then the signatures.
    pub(super) fn intern_open_picks(&mut self, nodes: Vec<u32>) -> TResult<()> {
        let mut picks = Vec::with_capacity(nodes.len());
        for node in nodes {
            let instances = self.type_instances(node)?;
            if let Some(late) = self.intern_deferred_pick(node) {
                let _ = self.resolve(late.callee);
                picks.push((late, instances));
            }
        }
        for (late, _) in &picks {
            self.intern_late_receiver(late);
        }
        for (late, instances) in picks {
            let _ = self.resolve(late.signature);
            self.second_type_instances(instances);
        }
        Ok(())
    }
}
