//! The semantic view's proof of a closed projection a body annotation
//! writes (`let x: <&S as Tr>::Out`) or an alias applied there gives, at
//! its site: which of its lifetimes the listing relates, and its normal
//! form under them. An open one, or one the alias writes out itself, is a
//! site's ([`Body::site_proof`]). The rules come from reduced probes
//! diffed against the reference compiler
//! (`student.tests/pa21/annotation-proofs`).

use super::RegionRecord;
use super::assoc_view::{ResultBound, ResultKind};
use super::body::Body;
use super::infer::{Projection, T};
use super::semantic::{Bound, region_pairs_under, regions_of};
use super::ty::{Region, Subst, TyId};
use crate::names::NONE;
use crate::syntax::NodeId;

/// How the annotation pass meets a projection it proves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnnotationSite {
    /// Written there as a qualified path.
    Path,
    /// The target of an alias that writes it out, or has arguments to
    /// infer.
    Alias,
    /// The target of an alias applied to it: the selection maps the
    /// impl's lifetimes and relates nothing.
    Applied,
}

/// A closed annotation's selection: projection `p` through impl `imp`,
/// its lifetime and type arguments, defined as `value`.
struct Selection<'p> {
    p: &'p Projection,
    imp: u32,
    goal: Vec<TyId>,
    types: Vec<TyId>,
    value: TyId,
}

impl Body<'_, '_> {
    /// The normal form of projection `p` at annotation site `site`
    /// through impl `imp` (arguments `vars`), defined as `value`, with its
    /// rows; `None` where the site is not an annotation's, the selection
    /// is open, or the definition is left to the body to normalize.
    ///
    /// A contract on the associated type relates each of the goal's
    /// lifetimes to itself. The goal's are then related to the impl's, an
    /// `inference` region each, where the impl's say something
    /// ([`Body::header_due`]). An alias applied to its arguments relates
    /// nothing: its selection maps the impl's lifetimes to the goal's.
    pub(super) fn annotation_proof(
        &mut self,
        site: NodeId,
        p: &Projection,
        imp: u32,
        vars: &[T],
        value: TyId,
    ) -> Option<T> {
        self.sem.annotation_site?;
        // One over the body's lifetimes lists its storage as the body ends.
        let from = self.cx.annotation_regions.carried.proved.len();
        let goal = self.known_args(&p.targs)?;
        let mut own = Vec::new();
        for &g in &goal {
            regions_of(&self.cx.out.types, g, &mut own);
        }
        self.cx.annotation_regions.carried.proved.extend(goal);
        let proved = self.annotated_proof(site, p, imp, vars, value);
        let types = &mut self.cx.annotation_regions.carried.proved;
        if proved.is_none() || own.iter().all(|&r| r == Region::STATIC) {
            types.truncate(from);
        }
        proved
    }

    /// [`Body::annotation_proof`] itself.
    fn annotated_proof(
        &mut self,
        site: NodeId,
        p: &Projection,
        imp: u32,
        vars: &[T],
        value: TyId,
    ) -> Option<T> {
        let kind = self.sem.annotation_site?;
        if kind == AnnotationSite::Alias || p.goal_at != NONE || p.binder > 0 {
            return None;
        }
        let s = Selection {
            p,
            imp,
            goal: self.known_args(&p.targs)?,
            types: self.known_args(vars)?,
            value,
        };
        let self_def = self.cx.out.traits.impls[imp as usize].self_def;
        let count = self.cx.impl_lifetime_count(self_def);
        let mut own: Vec<Region> = Vec::new();
        for &g in &s.goal {
            regions_of(&self.cx.out.types, g, &mut own);
        }
        let given = self.cx.out.types.list(p.args).iter();
        own.extend(given.map(|&r| Region::from_raw(r)));
        let contracted = kind == AnnotationSite::Path && self.contracted(p);
        if contracted {
            self.identity_rows(&own);
        }
        if count == 0 {
            // The selection is keyed by the erased goal.
            for &g in &s.goal {
                self.cx.out.types.erase_regions(g);
            }
            return Some(self.annotated_value(&s, &[], false));
        }
        let pairs = self.header_lifetimes(&s);
        let met = |k: u32| pairs.iter().find(|&&(_, i)| i == k);
        let goal: Vec<Region> = (0..count)
            .map(|k| met(k).map_or(Region::STATIC, |&(g, _)| g))
            .collect();
        if kind == AnnotationSite::Applied {
            self.applied_outlives(site, self_def, &goal);
            return Some(self.annotated_value(&s, &goal, true));
        }
        if own.iter().all(|&r| r == Region::STATIC) || !self.header_due(self_def, value) {
            return Some(self.annotated_value(&s, &goal, true));
        }
        let regions: Vec<Region> = (0..count)
            .map(|_| self.fresh_region(site, "inference"))
            .collect();
        self.header_rows(&s, pairs, &regions, contracted);
        self.impl_outlives(site, self_def, &regions, vars);
        self.annotated_value(&s, &regions, !contracted);
        Some(self.annotated_value(&s, &goal, !contracted))
    }

    /// Whether annotation projection `p` proves a contract: its trait has
    /// lifetimes and states a bound of this associated type, on it or in a
    /// where-clause (PA20 `result-contracts/member-same-lifetime`,
    /// `header-same-lifetime`; not another member's, nor a trait's without
    /// lifetimes, PA21 `projected-storage/nested-size`).
    fn contracted(&self, p: &Projection) -> bool {
        let stated = |b: &ResultBound| !matches!(b.bound, ResultKind::Pred(Bound::Sized));
        self.cx.trait_lifetimes(p.owner) > 0
            && (self.cx.out.assoc.results.get(&p.def)).is_some_and(|b| b.iter().any(stated))
    }

    /// Whether the lifetimes of impl `self_def` say something of a goal it
    /// meets: its definition `value` names a lifetime, or the impl states
    /// a predicate on its own.
    fn header_due(&mut self, self_def: u32, value: TyId) -> bool {
        let types = &self.cx.out.types;
        let mut named = Vec::new();
        regions_of(types, value, &mut named);
        !named.is_empty()
            || self.cx.out.traits.preds_of(self_def).iter().any(|p| {
                !types.list(p.tref.args).is_empty()
                    || (types.list(p.tref.targs).iter()).any(|&t| types.has_regions(t))
            })
            || !self.cx.owner_outlives(self_def).is_empty()
    }

    /// Each region of the goal of `s` with the impl lifetime its header
    /// holds there, the types' first. Interns nothing.
    fn header_lifetimes(&self, s: &Selection<'_>) -> Vec<(Region, u32)> {
        let tref = self.cx.out.traits.impls[s.imp as usize].tref;
        let types = &self.cx.out.types;
        let mut pairs: Vec<(Region, Region)> = Vec::new();
        for (&t, &g) in types.list(tref.targs).iter().zip(&s.goal) {
            region_pairs_under(types, g, t, &s.types, &mut pairs);
        }
        let given = types.list(s.p.args).iter().zip(types.list(tref.args));
        pairs.extend(given.map(|(&g, &i)| (Region::from_raw(g), Region::from_raw(i))));
        let own = |(g, i): (Region, Region)| match i.as_bound() {
            Some((0, k)) => Some((g, k)),
            _ => None,
        };
        pairs.into_iter().filter_map(own).collect()
    }

    /// Relates each distinct region of `own` but `'static` to itself.
    fn identity_rows(&mut self, own: &[Region]) {
        for (at, &r) in own.iter().enumerate() {
            if r != Region::STATIC && !own[..at].contains(&r) {
                self.equal_row(r, r);
            }
        }
    }

    /// Relates the goal's regions to the impl's `regions` they meet
    /// (`pairs`): a contract's as the header lists them, its header
    /// interned, else in the order of the impl's lifetimes (`impl<'a, 'b>
    /// S<'a> for &'b u8`: `'a`'s first).
    fn header_rows(
        &mut self,
        s: &Selection<'_>,
        mut pairs: Vec<(Region, u32)>,
        regions: &[Region],
        contracted: bool,
    ) {
        if contracted {
            let tref = self.cx.out.traits.impls[s.imp as usize].tref;
            let header: Vec<TyId> = self.cx.out.types.list(tref.targs).to_vec();
            let under = Subst {
                regions: Some(regions),
                types: &[],
            };
            for t in header {
                self.cx.out.types.subst(t, under);
            }
        } else {
            pairs.sort_by_key(|&(_, k)| k);
        }
        for (g, k) in pairs {
            self.equal_row(g, regions[k as usize]);
        }
    }

    fn equal_row(&mut self, left: Region, right: Region) {
        self.push_region(RegionRecord::Equal {
            body: (self.file, self.root.index()),
            left: left.raw(),
            right: right.raw(),
        });
    }

    /// The definition of `s` under its impl's lifetimes `regions` and its
    /// type arguments, normalized; `stepwise`, the lifetimes' instance is
    /// interned first (`&'2 T`, then `&'2 u8`).
    fn annotated_value(&mut self, s: &Selection<'_>, regions: &[Region], stepwise: bool) -> T {
        let types = &mut self.cx.out.types;
        let mut value = s.value;
        if stepwise {
            let under = Subst {
                regions: Some(regions),
                types: &[],
            };
            value = types.subst(value, under);
        }
        self.cx.place_check(s.imp);
        let value = self.cx.out.types.subst(
            value,
            Subst {
                regions: (!stepwise && !regions.is_empty()).then_some(regions),
                types: &s.types,
            },
        );
        let normal = self.cx.normalize_keeping(value, &[]);
        let proved = &mut self.cx.annotation_regions.carried.proved;
        proved.extend([value, normal]);
        T::canon(normal)
    }

    /// The lifetime outlives predicates of impl `self_def` under the goal's
    /// `regions` for its lifetimes, required at `site` where they say
    /// something (`type G<'a, 'b> = <&'b u8 as U<'a>>::P` over `'b: 'a`).
    fn applied_outlives(&mut self, site: NodeId, self_def: u32, regions: &[Region]) {
        let region = |r: Region| match r.as_bound() {
            Some((0, k)) => regions.get(k as usize).copied().unwrap_or(Region::STATIC),
            _ => r,
        };
        for p in self.cx.owner_outlives(self_def) {
            let super::Subject::Region(r) = p.subject else {
                continue;
            };
            let (longer, shorter) = (region(r), region(p.bound));
            if longer != shorter && longer != Region::STATIC {
                self.push_region(RegionRecord::RegionOutlives {
                    body: (self.file, self.root.index()),
                    source: (self.file, site.index()),
                    longer: longer.raw(),
                    shorter: shorter.raw(),
                });
            }
        }
    }
}
