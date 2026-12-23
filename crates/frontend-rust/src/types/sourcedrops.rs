//! The validity of a source library's `Drop` impls (PA45).
//!
//! A source core's `Drop` is a trait like any other
//! ([`Cx::register_source_drops`]), so the rules of a destructor's impl
//! are checked here as the course library's are in [`super::drops`] and
//! [`super::drop_params`]: the target is a local aggregate (rustc's
//! E0120) over distinct parameters of the impl (E0366), it is not `Copy`
//! (E0184), and the impl requires no more than the aggregate does
//! (E0367), whose clauses, supertraits' and fields' outlives included,
//! prove the impl's.

use super::declregions::{RNode, RegionEnv};
use super::drops::{COPY_DROP, LOCAL_TARGET, SPECIALIZED};
use super::traits::Lang;
use super::ty::{Region, TyId, TyKind};
use super::{Cx, TResult};
use crate::names::NONE;

const ADDS_TYPES: &str = "Drop impl adds type requirements to its nominal type";
const ADDS_LIFETIMES: &str = "Drop impl adds lifetime requirements to its nominal type";

impl Cx<'_> {
    /// Checks this crate's impls of a source core's `Drop`, and its
    /// `Copy` ones' targets, in impl order.
    pub(super) fn check_source_drops(&mut self) -> TResult<()> {
        let source = self.drops.source_trait;
        if source == NONE {
            return Ok(());
        }
        let copy = self.out.traits.lang_trait(Lang::Copy).unwrap_or(NONE);
        for at in 0..self.out.traits.impls.len() {
            let imp = &self.out.traits.impls[at];
            let (self_def, of) = (imp.self_def, imp.tref.def);
            if of != source && of != copy
                || self.k.imported.contains(self_def)
                || self.out.traits.negative.contains_key(&(at as u32))
            {
                continue;
            }
            let Some(template) = self.out.traits.selfs.get(&self_def).map(|s| s.template) else {
                continue;
            };
            if of == copy {
                self.check_copy_target(self_def, template)?;
                continue;
            }
            let mark = self.out.types.mark();
            let checked = self.check_source_drop(self_def, template);
            self.out.types.rollback(mark);
            checked?;
        }
        Ok(())
    }

    /// A `Copy` impl's target has no destructor.
    fn check_copy_target(&self, self_def: u32, template: TyId) -> TResult<()> {
        let TyKind::Adt { def, .. } = self.out.types.kind(template) else {
            return Ok(());
        };
        let drop = (self.out.records.of_def.get(&def))
            .map(|&adt| self.out.records.adts[adt as usize].drop);
        if drop.is_none_or(|method| method == NONE) {
            return Ok(());
        }
        let (file, node, _) = self.item_of(self_def);
        Err(self.error(file, node, COPY_DROP))
    }

    fn check_source_drop(&mut self, self_def: u32, template: TyId) -> TResult<()> {
        let (file, node, _) = self.item_of(self_def);
        let (def, args, targs) = match self.out.types.kind(template) {
            TyKind::Adt { def, args, targs } if !self.k.imported.contains(def) => {
                (def, args, targs)
            }
            TyKind::Projection { .. } => return Ok(()),
            _ => return Err(self.error(file, node, LOCAL_TARGET)),
        };
        let regions: Vec<Region> = (self.out.types.list(args).iter())
            .map(|&raw| Region::from_raw(raw))
            .collect();
        let mut seen: Vec<Region> = Vec::with_capacity(regions.len());
        for &r in &regions {
            if !matches!(r.as_bound(), Some((0, _))) || seen.contains(&r) {
                return Err(self.error(file, node, SPECIALIZED));
            }
            seen.push(r);
        }
        self.check_target_params(file, node, self_def, template)?;
        let inverse = self.drops.inverse.remove(&self_def).unwrap_or_default();
        self.check_drop_sizes(self_def, def, &inverse)?;
        self.check_drop_traits(self_def, template)?;
        let targs: Vec<TyId> = self.out.types.list(targs).to_vec();
        self.check_drop_outlives(self_def, def, (&targs, &regions))
    }

    /// Each parameter of the impl the aggregate leaves `?Sized` is, too.
    fn check_drop_sizes(&mut self, self_def: u32, adt: u32, inverse: &[u32]) -> TResult<()> {
        let own: Vec<u32> = self.params_of(self_def).iter().map(|p| p.def).collect();
        let theirs: Vec<(u32, TyId)> =
            (self.params_of(adt).iter().map(|p| (p.def, p.term))).collect();
        let unsized_at = |cx: &Self, def: u32| cx.out.types.is_unsized_param(def);
        let added: Vec<TyId> = (own.iter().zip(inverse))
            .filter(|&(&own, &at)| {
                !unsized_at(self, own) && unsized_at(self, theirs[at as usize].0)
            })
            .map(|(_, &at)| theirs[at as usize].1)
            .collect();
        if added.is_empty() {
            return Ok(());
        }
        let env = self.assumptions(adt);
        let sized: Vec<u32> = [Lang::Sized, Lang::Copy, Lang::Clone]
            .iter()
            .filter_map(|&lang| self.out.traits.lang_trait(lang))
            .collect();
        let stated = |subject: TyId| {
            env.iter().any(|a| {
                sized.contains(&a.def) && self.out.types.list(a.targs).first() == Some(&subject)
            })
        };
        if added.iter().all(|&t| stated(t)) {
            return Ok(());
        }
        let (file, node, _) = self.item_of(self_def);
        Err(self.error(file, node, ADDS_TYPES))
    }

    /// The impl's outlives clauses follow from aggregate `adt`'s, its
    /// bounds' supertraits' and its fields', under its arguments.
    fn check_drop_outlives(
        &mut self,
        self_def: u32,
        adt: u32,
        (targs, regions): (&[TyId], &[Region]),
    ) -> TResult<()> {
        let own = self.owner_outlives(self_def);
        if own.is_empty() {
            return Ok(());
        }
        let mut given = self.owner_outlives(adt);
        given.extend(self.implied_outlives(adt));
        given.extend(self.field_outlives(adt).iter().cloned());
        let mut pairs: Vec<(RNode, RNode)> = Vec::new();
        self.predicate_pairs(&given, regions, targs, 0, &mut pairs);
        let mut env = RegionEnv::default();
        for (long, short) in pairs {
            env.add(long, short);
        }
        let lifetimes: u32 = self.out.traits.selfs.get(&self_def).map_or(0, |s| s.count);
        let identity: Vec<Region> = (0..lifetimes).map(|i| Region::bound(0, i)).collect();
        let terms: Vec<TyId> = self.params_of(self_def).iter().map(|p| p.term).collect();
        let mut needs: Vec<(RNode, RNode)> = Vec::new();
        self.predicate_pairs(&own, &identity, &terms, 0, &mut needs);
        if needs.iter().all(|&(long, short)| env.holds(long, short)) {
            return Ok(());
        }
        let (file, node, _) = self.item_of(self_def);
        Err(self.error(file, node, ADDS_LIFETIMES))
    }
}
