//! Call signatures normalized at the use: a callee whose signature
//! names projections is called through the signature type checking
//! normalized under the call's arguments with their regions kept
//! ([`crate::types::UseSig`]), so `<u8 as A<'a>>::Out` reaches the
//! region check as `&'a u8` (rustc normalizes the instantiated
//! `fn_sig`; `selection/overrides/lowir/lifetime-escape`).

use super::Walk;
use crate::names::node_key;
use crate::regions::graph::{self, Rg, STATIC};
use crate::regions::rty::{self, RTy};
use crate::syntax::NodeId;
use crate::types::ty::{self, Region};

impl Walk<'_, '_> {
    /// The normalized signature of the call use at `node` whose item
    /// regions are `full` and whose type arguments (the region check's,
    /// fresh regions in fold order) are `targs`, opened: its slots the
    /// use's regions, the caller's lifetimes themselves. `None` without
    /// one, or when the arguments' regions do not match its slots.
    pub(super) fn use_sig(&mut self, node: NodeId, full: &[Rg], targs: ty::List) -> Option<RTy> {
        let typed = self.rx.typed;
        let u = *typed
            .use_sigs
            .get(&(node_key(self.file, node.index()) | self.use_step))?;
        let mut named: Vec<ty::TyId> = typed.types.list(u.params).to_vec();
        named.push(u.result);
        let types = self.use_types(node, full, (targs, u.slots), &named)?;
        let (&result, params) = types.split_last()?;
        Some(self.rx.rt.t.function(0, params, result, u.is_unsafe))
    }

    /// The callable bounds' signatures the use at `node` normalizes, each
    /// with the bound's position ([`crate::types::UseCallables`]).
    pub(super) fn use_callable_sigs(
        &mut self,
        node: NodeId,
        full: &[Rg],
        targs: ty::List,
    ) -> Vec<(u32, RTy)> {
        let key = node_key(self.file, node.index()) | self.use_step;
        let Some(u) = self.rx.typed.use_callable_sigs.get(&key) else {
            return Vec::new();
        };
        let named: Vec<ty::TyId> = u.sigs.iter().map(|s| s.1).collect();
        let sigs = self.use_types(node, full, (targs, u.slots), &named);
        let at = u.sigs.iter().map(|s| s.0);
        at.zip(sigs.into_iter().flatten()).collect()
    }

    /// Types `named` type checking normalized at the use at `node`, opened
    /// as [`Walk::use_sig`]'s are; `count` is how many slots it gave the
    /// type arguments `targs`.
    fn use_types(
        &mut self,
        node: NodeId,
        full: &[Rg],
        (targs, count): (ty::List, u32),
        named: &[ty::TyId],
    ) -> Option<Vec<RTy>> {
        let typed = self.rx.typed;
        let mut slots: Vec<Rg> = Vec::new();
        self.targ_slots(targs, &mut slots);
        if slots.len() != count as usize {
            return None;
        }
        let universals = self.rx.g.universals;
        let own = |j: u32| (j < universals).then(|| graph::universal(j));
        let item = |r: Region| match (r.as_var(), r.as_bound()) {
            (Some(n), _) if n >= 1 => match (n as usize - 1).checked_sub(full.len()) {
                None => full.get(n as usize - 1).copied(),
                Some(k) => slots.get(k).copied(),
            },
            (_, Some((0, j))) => own(j),
            _ => None,
        };
        let values = (self.rx).value_regions(named, node.index(), &mut |r, _| item(r));
        // A closure has its value's environment regions (names it without
        // them; `Filter<I, {closure}>`'s `next` is `Option<u32>`, not a
        // projection holding the closure's loans), else fresh ones.
        let futures = self.enter_futures(node, targs, named);
        let rx = &mut *self.rx;
        let g = &mut rx.g;
        let mut map = |r: Region, depth: u32| match (r.as_var(), r.as_bound()) {
            _ if r == Region::AUTOREF => rty::region(g.var()),
            (Some(_), _) if let Some(&(_, rg)) = values.iter().find(|v| v.0 == r) => {
                rty::region(rg)
            }
            (Some(n), _) if n >= 1 => {
                let n = n as usize - 1;
                let rg = match n.checked_sub(full.len()) {
                    None => full[n],
                    Some(k) => slots.get(k).copied().unwrap_or(STATIC),
                };
                rty::region(rg)
            }
            (_, Some((d, j))) if d == depth && j < universals => rty::region(graph::universal(j)),
            _ => r,
        };
        let filled = std::mem::replace(&mut rx.rt.fill, true);
        let fill_adts = std::mem::replace(&mut rx.rt.fill_adts, true);
        let types = (named.iter())
            .map(|&t| rx.rt.import(&typed.types, t, &mut map))
            .collect();
        rx.rt.fill = filled;
        rx.rt.fill_adts = fill_adts;
        for future in futures {
            rx.rt.closure_args.remove(&future);
        }
        Some(types)
    }
}
