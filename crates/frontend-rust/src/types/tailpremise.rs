//! The region premises of a sized-disjointness proof (PA22
//! `tail-overlap`).
//!
//! Two impls whose headers unify are disjoint when one's sized parameter
//! takes a type whose completed storage tail is unsized
//! ([`Cx::sized_disjoint`]). Proving that tail normalizes the projections
//! along it, each through the impl that defines it; that impl's outlives
//! predicates (`impl<T: 'static> A for T`, `impl<'a: 'b, 'b> A<'b> for &'a
//! u8`) are premises of the proof, instantiated at the regions the header
//! type writes. The reference reports a premise the header's impl does
//! not establish as an unsatisfied lifetime requirement at the impl being
//! checked, before the header's own well-formedness (`missing-static-
//! premise`, `unordered-lifetimes`; probes `/tmp/l136/F5/p/d6.rs` against
//! `d2.rs`, `/tmp/l136/F5/n/n1.rs` with the impls reversed).

use super::Cx;
use super::declregions::RNode;
use super::ty::{Region, Subst, TyId, TyKind, Types};
use crate::names::NONE;

/// How many tail layers the premise walk follows (as the tail query).
const PREMISE_DEPTH: u32 = 64;

impl Cx<'_> {
    /// The outlives pairs the impls normalizing `ty`'s storage tail
    /// require of the regions `ty` writes. Scratch types are the
    /// caller's to roll back.
    pub(super) fn tail_premises(&mut self, ty: TyId) -> Vec<(RNode, RNode)> {
        let mut needs = Vec::new();
        let mut t = ty;
        for _ in 0..PREMISE_DEPTH {
            t = match self.out.types.kind(t) {
                TyKind::Tuple(list) => match self.out.types.list(list).last() {
                    Some(&last) => last,
                    None => break,
                },
                TyKind::Adt { def, args, targs } => {
                    let Some(&adt) = self.out.records.of_def.get(&def) else {
                        break;
                    };
                    let a = self.out.records.adts[adt as usize];
                    if a.is_enum || a.count == 0 {
                        break;
                    }
                    let Some(last) = self
                        .out
                        .records
                        .variant_fields(a.first)
                        .last()
                        .map(|f| f.ty)
                    else {
                        break;
                    };
                    let types = &mut self.out.types;
                    let regions: Vec<Region> = types
                        .list(args)
                        .iter()
                        .map(|&r| Region::from_raw(r))
                        .collect();
                    let items: Vec<TyId> = types.list(targs).to_vec();
                    types.subst(
                        last,
                        Subst {
                            regions: Some(&regions),
                            types: &items,
                        },
                    )
                }
                TyKind::Projection {
                    owner, args, targs, ..
                } if !self.out.types.has_params(t) => {
                    self.projection_premises(owner, args, targs, &mut needs);
                    let signature = std::mem::replace(&mut self.ready.signature, true);
                    let normal = self.normalize_in(t, None);
                    self.ready.signature = signature;
                    if normal == t {
                        break;
                    }
                    normal
                }
                _ => break,
            };
        }
        needs
    }

    /// Pushes the outlives predicates of the impl that defines trait
    /// `owner`'s projection at `(args, targs)`, its lifetimes and type
    /// parameters bound to the regions and types the projection writes.
    fn projection_premises(
        &mut self,
        owner: u32,
        args: super::ty::List,
        targs: super::ty::List,
        out: &mut Vec<(RNode, RNode)>,
    ) {
        let Some(&t) = self.out.traits.of_def.get(&owner) else {
            return;
        };
        let goal: Vec<TyId> = self.out.types.list(targs).to_vec();
        let erased: Vec<TyId> = goal
            .iter()
            .map(|&x| self.out.types.erase_regions(x))
            .collect();
        let erased = self.out.types.intern_list(&erased);
        let Some((imp, _)) = self.with_records(|out| out.const_impl(t, erased)) else {
            return;
        };
        let (self_def, tref) = {
            let i = &self.out.traits.impls[imp as usize];
            (i.self_def, i.tref)
        };
        let params: Vec<u32> = self.params_of(self_def).iter().map(|p| p.def).collect();
        let count = self.impl_lifetime_count(self_def) as usize;
        let mut bound = Binding {
            params: &params,
            types: vec![NONE; params.len()],
            regions: vec![None; count],
        };
        let types = &self.out.types;
        bound.regions_of(types, tref.args, args);
        for (&tpl, &x) in types.list(tref.targs).iter().zip(&goal) {
            bound.bind(types, tpl, x, 0);
        }
        // A lifetime or parameter the projection does not write decides
        // nothing (an undetermined region holds).
        let regions: Vec<Region> = bound
            .regions
            .iter()
            .map(|r| r.unwrap_or(Region::AUTOREF))
            .collect();
        let tys: Vec<TyId> = bound
            .types
            .iter()
            .zip(&params)
            .map(|(&x, &d)| {
                if x == NONE {
                    self.out.param_terms.get(&d).copied().unwrap_or(x)
                } else {
                    x
                }
            })
            .collect();
        if tys.contains(&NONE) {
            return;
        }
        let preds = self.owner_outlives(self_def);
        self.predicate_pairs(&preds, &regions, &tys, 0, out);
    }
}

/// An impl's lifetimes and type parameters bound from a goal its header
/// matches (up to regions, which the binding reads).
struct Binding<'p> {
    params: &'p [u32],
    types: Vec<TyId>,
    regions: Vec<Option<Region>>,
}

impl Binding<'_> {
    /// Binds the impl lifetimes `template`'s region words name to `goal`'s.
    fn regions_of(&mut self, types: &Types, template: super::ty::List, goal: super::ty::List) {
        for (&a, &b) in types.list(template).iter().zip(types.list(goal)) {
            self.region(Region::from_raw(a), Region::from_raw(b));
        }
    }

    fn region(&mut self, template: Region, goal: Region) {
        if let Some((0, k)) = template.as_bound()
            && let Some(slot) = self.regions.get_mut(k as usize)
            && slot.is_none()
        {
            *slot = Some(goal);
        }
    }

    /// Binds `template`'s parameters and lifetimes to `goal`'s parts.
    fn bind(&mut self, types: &Types, template: TyId, goal: TyId, depth: u32) {
        if depth > PREMISE_DEPTH {
            return;
        }
        let next = depth + 1;
        match (types.kind(template), types.kind(goal)) {
            (TyKind::Param { def, index }, _) if self.params.contains(&def) => {
                if let Some(slot) = self.types.get_mut(index as usize)
                    && *slot == NONE
                {
                    *slot = goal;
                }
            }
            (
                TyKind::Reference {
                    region: r,
                    referent: x,
                    ..
                },
                TyKind::Reference {
                    region: s,
                    referent: y,
                    ..
                },
            ) => {
                self.region(r, s);
                self.bind(types, x, y, next);
            }
            (
                TyKind::Adt {
                    args: ra, targs: x, ..
                }
                | TyKind::Projection {
                    args: ra, targs: x, ..
                },
                TyKind::Adt {
                    args: rb, targs: y, ..
                }
                | TyKind::Projection {
                    args: rb, targs: y, ..
                },
            ) => {
                self.regions_of(types, ra, rb);
                for (&a, &b) in types.list(x).iter().zip(types.list(y)) {
                    self.bind(types, a, b, next);
                }
            }
            (TyKind::Tuple(x), TyKind::Tuple(y)) => {
                for (&a, &b) in types.list(x).iter().zip(types.list(y)) {
                    self.bind(types, a, b, next);
                }
            }
            (TyKind::Pointer { pointee: x, .. }, TyKind::Pointer { pointee: y, .. })
            | (TyKind::Slice(x), TyKind::Slice(y))
            | (
                TyKind::Array { elem: x, .. } | TyKind::ArrayN { elem: x, .. },
                TyKind::Array { elem: y, .. } | TyKind::ArrayN { elem: y, .. },
            ) => {
                self.bind(types, x, y, next);
            }
            _ => {}
        }
    }
}
