//! The regions generated bodies give their resumers.
//!
//! `next` of a `gen` block yielding `&'x u8` gives a `&'x u8`: the item
//! type a use's signature and requirements normalize to holds the body's
//! own regions, which the walk of the body makes. Type checking marks
//! each ([`crate::types::generated::ValueRegion`]); here a mark is the
//! region the walk gave its position, or a variable equal to it where the
//! use comes first (`stat(gen { yield &v })` is checked before its
//! argument). A body of another crate is never walked: its environment's
//! lifetimes outlive whatever it gives.

use super::Rx;
use super::graph::Rg;
use super::rty::{self, RTy};
use crate::names::FxMap;
use crate::types::generated::{Exchange, ValueRegion};
use crate::types::ty::Region;

/// The current body's generated bodies' value regions.
#[derive(Default)]
pub struct Values {
    /// The regions of what each walked body exchanges, in visit order.
    walked: FxMap<(u32, Exchange), Vec<Region>>,
    /// The variables standing for a body's regions before its walk.
    waiting: FxMap<(u32, Exchange, u32), Rg>,
}

impl Rx<'_> {
    /// Forgets the last body's.
    pub(super) fn reset_values(&mut self) {
        self.values.walked.clear();
        self.values.waiting.clear();
    }

    /// Records that generated body `id`, walked from `node`, exchanges
    /// values of type `value` as `given`.
    pub(super) fn state_value(&mut self, id: u32, given: Exchange, values: &[RTy], node: u32) {
        let mut regions = Vec::new();
        for &value in values {
            self.rt.visit_named(value, 0, &mut |r, _| regions.push(r));
        }
        let mut waiting: Vec<(u32, Rg)> = (self.values.waiting.iter())
            .filter(|((body, kind, _), _)| (*body, *kind) == (id, given))
            .map(|((_, _, at), &rg)| (*at, rg))
            .collect();
        waiting.sort_unstable();
        for (at, rg) in waiting {
            if let Some(own) = regions.get(at as usize).and_then(|&r| rty::rg(r)) {
                self.g.require(own, rg, node);
                self.g.require(rg, own, node);
            }
        }
        self.values.walked.insert((id, given), regions);
    }

    /// The region mark `r` names, if it is one; `slot` maps the other
    /// regions of the same signature or requirement, made at `node`.
    pub(super) fn value_region(
        &mut self,
        r: Region,
        node: u32,
        slot: &mut dyn FnMut(Region, &mut Rx<'_>) -> Option<Rg>,
    ) -> Option<Rg> {
        match self.typed.value_regions.of(r)?.clone() {
            ValueRegion::Own { id, given, at } => {
                if let Some(regions) = self.values.walked.get(&(id, given)) {
                    let stated = regions.get(at as usize).and_then(|&r| rty::rg(r));
                    return stated.or_else(|| Some(self.g.var()));
                }
                if let Some(&rg) = self.values.waiting.get(&(id, given, at)) {
                    return Some(rg);
                }
                let rg = self.g.var();
                self.values.waiting.insert((id, given, at), rg);
                Some(rg)
            }
            ValueRegion::Held { environment } => {
                let rg = self.g.var();
                for held in environment {
                    if let Some(long) = slot(held, self) {
                        self.g.require(long, rg, node);
                    }
                }
                Some(rg)
            }
        }
    }

    /// The marks `types` name and the region of each.
    pub(super) fn value_regions(
        &mut self,
        types: &[crate::types::ty::TyId],
        node: u32,
        slot: &mut dyn FnMut(Region, &mut Rx<'_>) -> Option<Rg>,
    ) -> Vec<(Region, Rg)> {
        let typed = self.typed;
        if typed.value_regions.is_empty() {
            return Vec::new();
        }
        let mut marks = Vec::new();
        for &ty in types {
            let mut budget = 1u32 << 16;
            rty::visit_free(&typed.types, ty, 0, &mut budget, &mut |r| marks.push(r));
        }
        marks.retain(|&r| typed.value_regions.of(r).is_some());
        marks.sort_unstable_by_key(|r| r.raw());
        marks.dedup();
        (marks.into_iter())
            .filter_map(|r| Some((r, self.value_region(r, node, slot)?)))
            .collect()
    }
}
