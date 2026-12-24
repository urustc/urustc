//! Region-preserving projection definitions: a selected impl's
//! definition of an associated type under the goal's own regions.
//!
//! Canonical normalization erases a definition's regions (selection
//! matches up to regions; layouts, instances and the semantic view read
//! erased types). A function body's signature keeps them instead (rustc
//! normalizes the `fn_sig` with its regions): `<u8 as A<'b>>::Out` with
//! `impl<'a> A<'a> for u8 { type Out = &'a u8; }` is `&'b u8`, so the
//! region check sees the signature's lifetimes
//! (`concrete-independent-lifetimes`). The impl's lifetimes bind to the
//! goal's regions where its header names them (its trait's region
//! arguments, then its trait arguments' regions in order, the first
//! binding of a lifetime kept); its type parameters bind to the goal's
//! types with their regions.

use super::Typed;
use super::quantified::is_local;
use super::regionfold::{RegionFold, fold_regions};
use super::ty::{List, Region, Subst, TyId, TyKind, Types};
use crate::names::NONE;
use crate::short::Short;

/// One impl's bindings: its type parameters (definitions and values) and
/// its lifetimes.
struct Bind<'p> {
    params: &'p [u32],
    types: Vec<TyId>,
    regions: Vec<Option<Region>>,
    /// When collected, the equations the binding meets: a lifetime bound
    /// again to another goal region, or a `'static` header region the
    /// goal fills with another ([`Typed::region_eqs`]).
    eqs: Option<Vec<(Region, Region)>>,
    /// The type parameters bound below function pointer binders, with
    /// their depth: their values move out of those binders once bound.
    below: Vec<(usize, u32)>,
    /// The const parameters that are lengths of the goal's arrays, which
    /// become types once bound ([`Bind::lift`]).
    lengths: Vec<(usize, u64)>,
}

impl Bind<'_> {
    /// Binds a header region to the goal's at the same place, `depth`
    /// function pointer binders below the header: one of the impl's
    /// lifetimes binds to the goal's region seen from the header (a
    /// region of the goal's own pointer binds none).
    fn region(&mut self, template: Region, goal: Region, depth: u32) {
        let goal = match goal.as_bound() {
            Some((d, _)) if d < depth => return,
            Some((d, index)) => Region::bound(d - depth, index),
            None => goal,
        };
        if let Some((d, k)) = template.as_bound()
            && d == depth
        {
            let k = k as usize;
            if self.regions.len() <= k {
                self.regions.resize(k + 1, None);
            }
            let first = *self.regions[k].get_or_insert(goal);
            if first != goal
                && let Some(eqs) = &mut self.eqs
            {
                eqs.push((first, goal));
            }
        } else if template == Region::STATIC
            && goal != template
            && let Some(eqs) = &mut self.eqs
        {
            eqs.push((template, goal));
        }
    }

    /// Binds the header parts of `template` to `goal`'s (the two match up
    /// to regions), through function pointers (`impl<'a> A for
    /// W<fn(&'a u8)>`, `impl<T> A for fn(T)`).
    fn parts(&mut self, types: &Types, template: TyId, goal: TyId) {
        let mut pairs = Short::<_, 16>::of(&[(template, goal, 0)], (template, goal, 0));
        while let Some((a, b, depth)) = pairs.pop() {
            let both = |x: List, y: List| {
                let (x, y) = (types.list(x), types.list(y));
                x.iter()
                    .copied()
                    .zip(y.iter().copied())
                    .map(move |(x, y)| (x, y, depth))
            };
            match (types.kind(a), types.kind(b)) {
                (TyKind::Param { def, index } | TyKind::ConstParam { def, index, .. }, _)
                    if self.params.contains(&def) =>
                {
                    if let Some(slot) = self.types.get_mut(index as usize)
                        && *slot == NONE
                    {
                        *slot = b;
                        if depth > 0 {
                            self.below.push((index as usize, depth));
                        }
                    }
                }
                (
                    TyKind::Reference {
                        region: r,
                        referent: x,
                        ..
                    },
                    TyKind::Reference {
                        region: q,
                        referent: y,
                        ..
                    },
                ) => {
                    self.region(r, q, depth);
                    pairs.push((x, y, depth));
                }
                (
                    TyKind::Adt {
                        args: r, targs: x, ..
                    },
                    TyKind::Adt {
                        args: q, targs: y, ..
                    },
                ) => {
                    for (&r, &q) in types.list(r).iter().zip(types.list(q)) {
                        self.region(Region::from_raw(r), Region::from_raw(q), depth);
                    }
                    pairs.extend(both(x, y));
                }
                (TyKind::Tuple(x), TyKind::Tuple(y)) => pairs.extend(both(x, y)),
                // An object's arguments are under its binder (`impl<T>
                // A for &dyn B<T>`).
                (
                    TyKind::Dynamic {
                        shape,
                        args: r,
                        targs: x,
                        region: p,
                    },
                    TyKind::Dynamic {
                        args: s,
                        targs: y,
                        region: q,
                        ..
                    },
                ) => {
                    let level = types.object_level(types.list(shape));
                    for (&r, &s) in types.list(r).iter().zip(types.list(s)) {
                        self.region(Region::from_raw(r), Region::from_raw(s), depth + level);
                    }
                    self.region(p, q, depth);
                    pairs.extend(both(x, y).map(|(x, y, d)| (x, y, d + level)));
                }
                (
                    TyKind::Function {
                        params: x,
                        result: r,
                        ..
                    },
                    TyKind::Function {
                        params: y,
                        result: q,
                        ..
                    },
                ) => {
                    pairs.extend(both(x, y).map(|(x, y, d)| (x, y, d + 1)));
                    pairs.push((r, q, depth + 1));
                }
                (TyKind::Pointer { pointee: x, .. }, TyKind::Pointer { pointee: y, .. })
                | (TyKind::Slice(x), TyKind::Slice(y))
                | (TyKind::Array { elem: x, .. }, TyKind::Array { elem: y, .. }) => {
                    pairs.push((x, y, depth))
                }
                (TyKind::ArrayN { elem: x, len: m }, TyKind::ArrayN { elem: y, len: n }) => {
                    pairs.push((x, y, depth));
                    pairs.push((m, n, depth));
                }
                (
                    TyKind::ArrayN { elem: x, len },
                    TyKind::Array {
                        elem: y,
                        len_lo,
                        len_hi,
                    },
                ) => {
                    pairs.push((x, y, depth));
                    if let TyKind::ConstParam { def, index, .. } = types.kind(len)
                        && self.params.contains(&def)
                    {
                        let value = u64::from(len_lo) | u64::from(len_hi) << 32;
                        self.lengths.push((index as usize, value));
                    }
                }
                _ => {}
            }
        }
    }

    /// Moves the values bound below function pointer binders out of
    /// them; one naming a region of its own pointer (`for<'x> fn(&'x
    /// u8)` against `fn(T)`) binds nothing. The lengths bind their
    /// parameters.
    fn lift(&mut self, types: &mut Types) {
        for (at, value) in std::mem::take(&mut self.lengths) {
            if self.types.get(at) == Some(&NONE) {
                self.types[at] = types.const_value(super::ty::USIZE, u128::from(value));
            }
        }
        for (at, depth) in std::mem::take(&mut self.below) {
            let t = self.types[at];
            self.types[at] = match types.binds_within(t, depth) {
                true => NONE,
                false => types.unshift(t, depth),
            };
        }
    }
}

/// What selection gives of an impl ([`Typed::region_definition`]): its
/// parameters' types, inside the impl itself how many binders the goal is
/// under, and the lifetimes and types that a generic family is given.
type Selected<'a> = (&'a [TyId], Option<u32>, (&'a [u32], &'a [TyId]));

impl Typed {
    /// `ty`, a closure's erased output, as kept regions read it: its
    /// regions are the closure signature's own, no `'static`
    /// ([`Region::AUTOREF`], fresh where the region check reads it):
    /// `x.iter().map(|y| y)` for `impl Iterator<Item = &'a u32>` needs no
    /// `'a: 'static`. Erased regions are `'static` and flag nothing, so
    /// the walk is by shape: a reference's region and an aggregate's
    /// lifetime arguments, through the aggregates holding them.
    pub(super) fn closure_regions(&mut self, ty: TyId) -> TyId {
        let kind = match self.types.kind(ty) {
            TyKind::Reference {
                mutable,
                region,
                referent,
            } => TyKind::Reference {
                mutable,
                region: if region == Region::STATIC {
                    Region::AUTOREF
                } else {
                    region
                },
                referent: self.closure_regions(referent),
            },
            TyKind::Tuple(items) => {
                let items: Vec<TyId> = self.types.list(items).to_vec();
                let items: Vec<TyId> = items.into_iter().map(|t| self.closure_regions(t)).collect();
                return self.types.tuple(&items);
            }
            TyKind::Adt { def, args, targs } => {
                let raws: Vec<u32> = self
                    .types
                    .list(args)
                    .iter()
                    .map(|&raw| {
                        if raw == Region::STATIC.raw() {
                            Region::AUTOREF.raw()
                        } else {
                            raw
                        }
                    })
                    .collect();
                let items: Vec<TyId> = self.types.list(targs).to_vec();
                let items: Vec<TyId> = items.into_iter().map(|t| self.closure_regions(t)).collect();
                TyKind::Adt {
                    def,
                    args: self.types.intern_list(&raws),
                    targs: self.types.intern_list(&items),
                }
            }
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => TyKind::Array {
                elem: self.closure_regions(elem),
                len_lo,
                len_hi,
            },
            TyKind::ArrayN { elem, len } => TyKind::ArrayN {
                elem: self.closure_regions(elem),
                len,
            },
            TyKind::Slice(elem) => TyKind::Slice(self.closure_regions(elem)),
            TyKind::Pointer { mutable, pointee } => TyKind::Pointer {
                mutable,
                pointee: self.closure_regions(pointee),
            },
            _ => return ty,
        };
        self.types.intern(kind)
    }

    /// Impl `imp`'s `count` lifetimes as its header binds them to a goal
    /// `<goal[0] as Trait<args.., goal[1..]>>` it matches up to regions
    /// (the semantic view's selected constant arguments); a lifetime the
    /// header does not name is `'static`.
    pub(super) fn header_regions(
        &self,
        imp: u32,
        count: u32,
        args: &[Region],
        goal: &[TyId],
    ) -> Vec<Region> {
        self.header_regions_as(imp, count, (args, goal), false)
    }

    /// [`Typed::header_regions`], the goal's types bound before its
    /// lifetimes when `types_first` (an evaluated dispatch's selected
    /// arguments: `S::<'static>::C`'s `<S<'static> as A<'1>>` selects
    /// `impl<'a> A<'a> for S<'a>` at `'static`, projection).
    pub(super) fn header_regions_as(
        &self,
        imp: u32,
        count: u32,
        goal: (&[Region], &[TyId]),
        types_first: bool,
    ) -> Vec<Region> {
        self.header_bound_regions(imp, count, goal, types_first)
            .into_iter()
            .map(|r| r.unwrap_or(Region::STATIC))
            .collect()
    }

    /// [`Typed::header_regions_as`], a lifetime the goal does not give
    /// `None` (the goal's aggregate typed without its region arguments,
    /// a struct expression with no expectation).
    pub(super) fn header_bound_regions(
        &self,
        imp: u32,
        count: u32,
        (args, goal): (&[Region], &[TyId]),
        types_first: bool,
    ) -> Vec<Option<Region>> {
        let (self_def, tref) = {
            let i = &self.traits.impls[imp as usize];
            (i.self_def, i.tref)
        };
        let params: Vec<u32> = self.params_of(self_def).iter().map(|p| p.def).collect();
        let mut bind = Bind {
            params: &params,
            types: vec![NONE; params.len()],
            regions: vec![None; count as usize],
            eqs: None,
            below: Vec::new(),
            lengths: Vec::new(),
        };
        for round in [types_first, !types_first] {
            if round {
                for (&t, &g) in self.types.list(tref.targs).iter().zip(goal) {
                    bind.parts(&self.types, t, g);
                }
            } else {
                for (&t, &g) in self.types.list(tref.args).iter().zip(args) {
                    bind.region(Region::from_raw(t), g, 0);
                }
            }
        }
        bind.regions
    }

    /// Impl `imp`'s lifetimes and type parameters as its header binds
    /// them to a goal `<goal[0] as Trait<goal[1..]>>` it matches up to
    /// regions (its erased bindings `matched`), with the goal's regions
    /// (trait results at a use, [`super::Cx::select_trait_results_
    /// keeping`]): a lifetime the header's types do not name is `None`.
    /// `None` when a parameter the walk does not reach would take an
    /// erased binding of a goal naming regions.
    pub(super) fn header_bindings(
        &mut self,
        imp: u32,
        goal: &[TyId],
        matched: &[TyId],
    ) -> Option<(Vec<Option<Region>>, Vec<TyId>)> {
        let (self_def, tref) = {
            let i = &self.traits.impls[imp as usize];
            (i.self_def, i.tref)
        };
        let params: Vec<u32> = self.params_of(self_def).iter().map(|p| p.def).collect();
        let mut bind = Bind {
            params: &params,
            types: vec![NONE; params.len()],
            regions: Vec::new(),
            eqs: None,
            below: Vec::new(),
            lengths: Vec::new(),
        };
        let templates: Vec<TyId> = self.types.list(tref.targs).to_vec();
        for (&t, &g) in templates.iter().zip(goal) {
            bind.parts(&self.types, t, g);
        }
        bind.lift(&mut self.types);
        let erased = !goal.iter().any(|&g| self.types.has_regions(g));
        for (at, slot) in bind.types.iter_mut().enumerate() {
            if *slot == NONE {
                *slot = matched.get(at).copied().filter(|_| erased)?;
            }
        }
        Some((bind.regions, bind.types))
    }

    /// Impl `imp`'s header under the fresh regions after the signature's
    /// used ones, without using them: a declaration probe's goal naming
    /// type parameters opens each candidate of its head this way before
    /// matching, the selected one again after (`captured-outer-input`:
    /// `&'2 u8`, `W<&'2 u8>` for `<W<T> as A<'b>>::Out`; `a6`: two
    /// failing candidates both at `'2`; `f1`: a failing one after the
    /// selected one).
    pub(super) fn open_header(&mut self, imp: u32) {
        if !self.semantic_values || self.fresh_quiet {
            return;
        }
        let base = self.fresh_base.unwrap_or(0);
        // Still interned unless rolled back since (`scale126.py`
        // `rheads`: every alias goal opens every header of its head).
        let generation = self.types.rollbacks();
        if self.opened_headers.insert((imp, base), generation) == Some(generation) {
            return;
        }
        let used = self.header_lifetimes(imp);
        if used == 0 {
            return;
        }
        let header: Vec<TyId> = self
            .types
            .list(self.traits.impls[imp as usize].tref.targs)
            .to_vec();
        let fresh: Vec<Region> = (base + 1..=base + used).map(Region::var).collect();
        let open = Subst {
            regions: Some(&fresh),
            types: &[],
        };
        for t in header {
            if self.types.has_regions(t) {
                self.types.subst(t, open);
            }
        }
    }

    /// A signature probe's normalization through quantified equality `a`
    /// (environment form, its binder `count` regions): the binder is
    /// instantiated twice at the fresh regions after the signature's used
    /// ones (a candidate probe, then the match), and under the second the
    /// equality's projection, then its value, are interned (`<T as
    /// A<'x>>::Out` under `for<'a> T: A<'a, Out = &'a u8>` interns `<T as
    /// A<'3>>::Out` and `&'3 u8` after the node's placeholder `'1`;
    /// `equality-identity`). The binder counts as declared (`for<'a,
    /// 'unused>` takes two), and each later assumption of `env` meeting
    /// the goal `targs` is interned too, its own regions the same fresh
    /// ones by position (`for<'a>`, then `for<'b, 'a>` intern `'3`, then
    /// `'4`).
    pub(super) fn fresh_assumption(
        &mut self,
        a: &super::traits::TraitRef,
        env: &[super::traits::TraitRef],
        targs: super::ty::List,
    ) {
        if !self.semantic_values || self.fresh_quiet {
            return;
        }
        let declared = |s: &Self, a: &super::traits::TraitRef| {
            s.traits
                .quantified_refs
                .get(a)
                .copied()
                .unwrap_or(0)
                .max(super::quantified::local_count(&s.types, a))
        };
        let count = declared(self, a);
        if count == 0 {
            return;
        }
        let n = self.types.list(targs).len();
        let goal: Vec<TyId> = self.types.list(targs).to_vec();
        let at = env.iter().position(|e| e == a).map_or(env.len(), |i| i + 1);
        let mut all = vec![*a];
        for e in env[at..]
            .iter()
            .filter(|e| e.def == a.def && super::quantified::ref_has_local(&self.types, e))
        {
            let x = self.types.list(e.targs);
            if x.len() == n + 1
                && x[..n]
                    .iter()
                    .zip(&goal)
                    .all(|(&p, &q)| super::assoc::same_erased(&self.types, p, q))
                && !all.contains(e)
            {
                all.push(*e);
            }
        }
        let widest = all.iter().map(|e| declared(self, e)).max().unwrap_or(count);
        let base = self.fresh_base.unwrap_or(0);
        if let Some(used) = &mut self.fresh_base {
            *used += count + widest;
        }
        let fresh: Vec<Region> = (base + count + 1..=base + count + widest)
            .map(Region::var)
            .collect();
        for e in all {
            self.fresh_instance(&e, &fresh);
        }
    }

    /// Interns quantified assumption `a`'s projection, then its value,
    /// its own regions `fresh` by position ([`Typed::fresh_assumption`]).
    fn fresh_instance(&mut self, a: &super::traits::TraitRef, fresh: &[Region]) {
        // An item lifetime is its placeholder (`equality-captured-result`:
        // `(&'4 u8, &'2 u8)` for `Out = (&'a u8, &'x u8)`).
        let family = self.fresh_family.clone();
        let open =
            |r: Region, depth: u32| match (super::quantified::local_slot(r, depth), r.as_bound()) {
                (Some(i), _) => fresh.get(i as usize).copied().unwrap_or(r),
                (None, Some((d, j))) if d == depth => family
                    .iter()
                    .find(|p| p.0 == Region::bound(0, j))
                    .map_or(r, |p| p.1),
                _ => r,
            };
        let mut memo = crate::names::FxMap::default();
        let items: Vec<TyId> = self.types.list(a.targs).to_vec();
        let Some((&value, inputs)) = items.split_last() else {
            return;
        };
        let inputs: Vec<TyId> = inputs
            .iter()
            .map(|&t| {
                super::declproof::map_outer::<true, true>(&mut self.types, t, 0, &open, &mut memo)
            })
            .collect();
        let args: Vec<u32> = self
            .types
            .list(a.args)
            .iter()
            .map(|&r| open(Region::from_raw(r), 0).raw())
            .collect();
        let Some(&decl) = self.traits.assoc_of.get(&a.def) else {
            return;
        };
        let owner = self.traits.decls[decl as usize].def;
        let (args, targs) = (
            self.types.intern_list(&args),
            self.types.intern_list(&inputs),
        );
        self.types.intern(TyKind::Projection {
            def: a.def,
            owner,
            args,
            targs,
        });
        super::declproof::map_outer::<true, true>(&mut self.types, value, 0, &open, &mut memo);
    }

    /// [`Typed::fresh_assumption`] for an empty binder (`for<> T: A<'x,
    /// Out = &'x u8>`): the goal's projection `(args, targs)`, then the
    /// value at the goal's lifetime arguments, are interned under the
    /// node's placeholders (`equality-empty-binder`: `<T as
    /// A<'1>>::Out`, `&'1 u8` before the normalized signature).
    pub(super) fn fresh_empty_assumption(
        &mut self,
        a: &super::traits::TraitRef,
        args: super::ty::List,
        targs: super::ty::List,
    ) {
        if !self.semantic_values || self.fresh_quiet {
            return;
        }
        let Some(&decl) = self.traits.assoc_of.get(&a.def) else {
            return;
        };
        let owner = self.traits.decls[decl as usize].def;
        let Some(&value) = self.types.list(a.targs).last() else {
            return;
        };
        let (from, to): (Vec<Region>, Vec<Region>) = self.fresh_family.iter().copied().unzip();
        let goal = self.types.intern(TyKind::Projection {
            def: a.def,
            owner,
            args,
            targs,
        });
        self.types.map_vars(goal, &from, &to);
        let given: Vec<Region> = self
            .types
            .list(a.args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        let placed: Vec<Region> = self
            .types
            .list(args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .map(|r| {
                self.fresh_family
                    .iter()
                    .find(|p| p.0 == r)
                    .map_or(r, |p| p.1)
            })
            .collect();
        self.types.map_vars(value, &given, &placed);
    }

    /// How many of impl `imp`'s lifetimes its header's types name (one
    /// past the highest).
    fn header_lifetimes(&self, imp: u32) -> u32 {
        let mut bound: Vec<Region> = Vec::new();
        for &t in self.types.list(self.traits.impls[imp as usize].tref.targs) {
            super::semantic::regions_of(&self.types, t, &mut bound);
        }
        bound
            .iter()
            .filter_map(|r| r.as_bound())
            .filter(|b| b.0 == 0)
            .map(|b| b.1 + 1)
            .max()
            .unwrap_or(0)
    }

    /// The candidates [`Typed::open_header`] opens for a goal of trait
    /// `owner` whose `Self` has head `key`: those whose header names a
    /// lifetime, in order, listed once per head (a goal per alias over
    /// `n` lifetime-free impls of one head stays linear, `loop126`
    /// `scale126.py heads`).
    pub(super) fn region_headers(&mut self, owner: u32, key: u64) -> Vec<u32> {
        let count = self.traits.impls.len();
        if let Some((at, list)) = self.region_heads.get(&(owner, key))
            && *at == count
        {
            return list.clone();
        }
        let mut list: Vec<u32> = Vec::new();
        self.region_headers_into(owner, key, &mut list, 0);
        self.region_heads
            .insert((owner, key), (count, list.clone()));
        list
    }

    /// Appends [`Typed::region_headers`]'s candidates of `owner` for head
    /// `key`: a blanket impl over a bounded parameter contributes its
    /// bounds' candidates of the head in its place (`blanket.rs`:
    /// `impl<I: It> IntoIt for I` opens `&'3 mut I` of `impl<'a, I: It>
    /// It for &'a mut I` for `<&'1 mut [T] as IntoIt>::IntoIter`, before
    /// `&'3 mut [T]`).
    pub(super) fn region_headers_into(&self, owner: u32, key: u64, out: &mut Vec<u32>, depth: u32) {
        for imp in self.traits.candidates_by(owner, key, None) {
            if self.header_lifetimes(imp) > 0 {
                if !out.contains(&imp) {
                    out.push(imp);
                }
                continue;
            }
            let i = &self.traits.impls[imp as usize];
            let Some(&subject) = self.types.list(i.tref.targs).first() else {
                continue;
            };
            if depth >= 4 || !matches!(self.types.kind(subject), TyKind::Param { .. }) {
                continue;
            }
            let bounds: Vec<u32> = self
                .traits
                .preds_of(i.self_def)
                .iter()
                .filter(|p| {
                    p.tref.def != owner
                        && self.traits.of_def.contains_key(&p.tref.def)
                        && self.types.list(p.tref.targs).first() == Some(&subject)
                })
                .map(|p| p.tref.def)
                .collect();
            for b in bounds {
                self.region_headers_into(b, key, out, depth + 1);
            }
        }
    }

    /// The semantic view's selection of impl `imp` with lifetimes proves
    /// it under fresh regions `'1..` first: its header's types, then its
    /// definition `template`, its type parameters `types`
    /// (`inspection/pending`: `&'1 u8`, then `&'static u8` for `<u8 as
    /// A<'static>>::Out`; `lifetime-erased-subject-proof`: `&'1 u16` for
    /// `impl<'a> A<'a> for &'a u16`). A family definition's own
    /// lifetimes are the goal's `family` arguments, not fresh
    /// (`lending`: `Out<'a> = &'a u8` at `Out<'1>` interns `&'1 u8`).
    pub(super) fn fresh_value(
        &mut self,
        imp: u32,
        template: TyId,
        types: &[TyId],
        family: &[Region],
    ) {
        if !self.semantic_values || self.fresh_quiet {
            return;
        }
        let header: Vec<TyId> = self
            .types
            .list(self.traits.impls[imp as usize].tref.targs)
            .to_vec();
        let mut bound: Vec<Region> = Vec::new();
        for &t in header.iter().chain(std::iter::once(&template)) {
            super::semantic::regions_of(&self.types, t, &mut bound);
        }
        let lifetimes = self.traits.impls[imp as usize].lifetimes;
        let parent = |b: &(u32, u32)| family.is_empty() || b.1 < lifetimes;
        // Every impl lifetime is fresh, named or not (`impl<'a, 'b> A<'a>
        // for u8` takes two regions before a later selection's).
        let used = bound
            .iter()
            .filter_map(|r| r.as_bound())
            .filter(|b| b.0 == 0 && parent(b))
            .map(|b| b.1 + 1)
            .max()
            .unwrap_or(0);
        let count = used.max(lifetimes);
        if count == 0 && family.is_empty() {
            return;
        }
        // A signature's selections continue its fresh regions.
        let base = self.fresh_base.unwrap_or(0);
        if let Some(used) = &mut self.fresh_base {
            *used += count;
        }
        let mut fresh: Vec<Region> = (base + 1..=base + count).map(Region::var).collect();
        if !family.is_empty() {
            fresh.resize(lifetimes as usize, Region::STATIC);
            let opened = |r: Region| {
                self.fresh_family
                    .iter()
                    .find(|p| p.0 == r)
                    .map_or(r, |p| p.1)
            };
            fresh.extend(family.iter().map(|&r| opened(r)));
        }
        // The header opens over the impl's own type parameters (`&'4 T`
        // of `impl<'a, 'b, T> P<'a> for &'b T`,
        // `erased-input-lifetime`); the definition takes the goal's.
        let open = Subst {
            regions: Some(&fresh),
            types: &[],
        };
        for t in header {
            if self.types.has_regions(t) {
                self.types.subst(t, open);
            }
        }
        let s = Subst {
            regions: Some(&fresh),
            types,
        };
        self.types.subst(template, s);
    }

    /// Impl `imp`'s definition of associated type `def` for the goal
    /// `<goal[0] as Trait<args.., goal[1..]>>` (already selected up to
    /// regions, binding the impl's parameters to `matched`), under the
    /// goal's regions; an impl lifetime that neither the header nor an
    /// equality names is `'static` (as erasure makes it). In the impl
    /// itself (`own`, how many binders the goal is under) its parameters and
    /// lifetimes are themselves, one only an equality fixes too: `T` of
    /// `impl<P, T> Deref for Pin<P> where P: Deref<Target = T>`, not
    /// `P::Target`.
    pub(super) fn region_definition(
        &mut self,
        imp: u32,
        def: u32,
        args: List,
        goal: &[TyId],
        (matched, own, family): Selected<'_>,
        normal: &mut dyn FnMut(&mut Self, TyId) -> Option<TyId>,
    ) -> Option<TyId> {
        // A specializing impl's omitted type is its nearest defining
        // ancestor's, as [`Typed::assoc_definition`]'s (core's
        // `Self::Item` in the `OneShot` impl of `Iterator for
        // FlattenCompat`, whose signatures a body normalizes here).
        if self.traits.spec_parent.contains_key(&imp)
            && !self.traits.impls[imp as usize]
                .assoc
                .iter()
                .any(|m| m.0 == def)
        {
            let erased: Vec<TyId> = goal.iter().map(|&t| self.types.erase_regions(t)).collect();
            let (anc, out) =
                self.inherited_impl(imp, def, super::specialize::Item::Assoc, &erased)?;
            return self.region_definition(anc, def, args, goal, (&out, None, family), normal);
        }
        let (self_def, tref) = {
            let i = &self.traits.impls[imp as usize];
            (i.self_def, i.tref)
        };
        let definition = self.traits.impls[imp as usize]
            .assoc
            .iter()
            .find(|m| m.0 == def)?
            .1;
        let template = self.defined_template(imp, definition)?;
        let params: Vec<u32> = self.params_of(self_def).iter().map(|p| p.def).collect();
        let mut bind = Bind {
            params: &params,
            types: vec![NONE; params.len()],
            regions: Vec::new(),
            eqs: self.region_eqs.as_ref().map(|_| Vec::new()),
            below: Vec::new(),
            lengths: Vec::new(),
        };
        for (&t, &g) in self.types.list(tref.args).iter().zip(self.types.list(args)) {
            bind.region(Region::from_raw(t), Region::from_raw(g), 0);
        }
        let templates: Vec<TyId> = self.types.list(tref.targs).to_vec();
        for (&t, &g) in templates.iter().zip(goal) {
            bind.parts(&self.types, t, g);
        }
        bind.lift(&mut self.types);
        // A parameter or lifetime only an associated equality fixes is what
        // its normal form has over the walk's bindings; a parameter the walk
        // did not reach keeps its erased binding.
        let lifetimes = self.traits.impls[imp as usize].lifetimes as usize;
        bind.regions.resize(bind.regions.len().max(lifetimes), None);
        if let Some(binders) = own {
            for (slot, &matched) in bind.types.iter_mut().zip(matched) {
                if *slot == NONE {
                    *slot = matched;
                }
            }
            for (slot, k) in bind.regions.iter_mut().zip(0..) {
                slot.get_or_insert(Region::bound(binders, k));
            }
        }
        if bind.types.contains(&NONE) || bind.regions.contains(&None) {
            self.kept_equalities(self_def, &mut bind, normal);
        }
        if bind.types.contains(&NONE) {
            let into = (&mut bind.types[..], &bind.regions[..]);
            self.kept_callables(self_def, &params, into, normal);
        }
        for (at, slot) in bind.types.iter_mut().enumerate() {
            if *slot == NONE {
                *slot = *matched.get(at)?;
            }
        }
        if let (Some(sink), Some(eqs)) = (&mut self.region_eqs, bind.eqs.take()) {
            sink.extend(eqs);
        }
        if self.region_eqs.is_some() {
            self.region_impls
                .push((imp, bind.regions.clone(), bind.types.clone()));
        }
        let mut regions: Vec<Region> = bind
            .regions
            .iter()
            .map(|r| r.unwrap_or(Region::STATIC))
            .collect();
        // A family definition's own lifetimes and parameters follow the
        // impl's.
        if !family.0.is_empty() || !family.1.is_empty() {
            let impl_regions = self.traits.impls[imp as usize].lifetimes as usize;
            regions.resize(impl_regions, Region::STATIC);
            regions.extend(family.0.iter().map(|&r| Region::from_raw(r)));
            bind.types.extend_from_slice(family.1);
        }
        // A family's own type arguments take the probe's placeholders as
        // its own lifetimes do (`forwarding/method-nested`: `F::Ref< 'a,
        // for<'b> fn(&'b u8, &'a u8)>` opens as `<F as Lending>::Ref< '2,
        // for<'b> fn(&'b u8, &'2 u8)>`).
        let mut opened = bind.types.clone();
        if !family.1.is_empty()
            && !self.fresh_family.is_empty()
            && self.semantic_values
            && !self.fresh_quiet
        {
            let (from, to): (Vec<Region>, Vec<Region>) = self.fresh_family.iter().copied().unzip();
            let at = opened.len() - family.1.len();
            for t in &mut opened[at..] {
                if self.types.has_regions(*t) {
                    *t = self.types.map_free(*t, &from, &to);
                }
            }
        }
        self.fresh_value(
            imp,
            template,
            &opened,
            &regions[regions.len() - family.0.len()..],
        );
        let s = Subst {
            regions: Some(&regions),
            types: &bind.types,
        };
        Some(self.types.subst(template, s))
    }

    /// Binds the parameters and lifetimes of impl `self_def` that its
    /// header leaves open in `bind` ([`Typed::region_definition`]) and an
    /// associated equality's value names, to what its projection's normal
    /// form has there (`normal`, regions kept; `None` on overflow), once
    /// the equality's inputs are bound: `T` of
    /// `impl<T, I: SplitIter<Item = T>> Iterator for GenericSplitN<I>` at
    /// `GenericSplitN<Split<'2, U, P>>` is `&'2 [U]` (core's `SplitN`),
    /// where the erased binding's `&'static [U]` would demand `U:
    /// 'static`.
    fn kept_equalities(
        &mut self,
        self_def: u32,
        bind: &mut Bind<'_>,
        normal: &mut dyn FnMut(&mut Self, TyId) -> Option<TyId>,
    ) {
        let traits = &self.traits;
        let mut pending: Vec<super::traits::TraitRef> = (traits.preds_of(self_def).iter())
            .map(|p| p.tref)
            .filter(|p| traits.is_equality(p.def))
            .collect();
        // The equations of what is bound already are the predicates' own.
        let eqs = bind.eqs.take();
        loop {
            let before = pending.len();
            pending.retain(|p| !self.kept_equality(*p, bind, normal));
            if pending.len() == before || pending.is_empty() {
                break;
            }
        }
        bind.eqs = eqs;
    }

    /// Binds what equality `p` gives, for [`Typed::kept_equalities`];
    /// whether that is all it can.
    fn kept_equality(
        &mut self,
        p: super::traits::TraitRef,
        bind: &mut Bind<'_>,
        normal: &mut dyn FnMut(&mut Self, TyId) -> Option<TyId>,
    ) -> bool {
        let items = Short::<TyId, 8>::of(self.types.list(p.targs), NONE);
        let Some((&value, inputs)) = items.split_last() else {
            return true;
        };
        let unbound = |types: &Types, t: TyId, out: &[TyId]| {
            (0..out.len()).any(|i| out[i] == NONE && super::adt::mentions_param(types, t, i as u32))
        };
        let mut lifetimes = Vec::new();
        if self.types.has_regions(value) {
            super::assoc::constraining_regions(&self.types, value, 0, &mut lifetimes);
        }
        let mut open = lifetimes.iter().map(|&k| bind.regions.get(k as usize));
        if !open.any(|r| r == Some(&None)) && !unbound(&self.types, value, &bind.types) {
            return true;
        }
        if inputs.iter().any(|&t| unbound(&self.types, t, &bind.types)) {
            return false;
        }
        let owner = self.traits.decls[self.traits.assoc_of[&p.def] as usize].def;
        let targs = self.types.intern_list(inputs);
        let projection = self.types.intern(TyKind::Projection {
            def: p.def,
            owner,
            args: p.args,
            targs,
        });
        let Some(projection) = (self.types).bound_lifetimes(projection, 0, &bind.regions) else {
            return false;
        };
        let s = Subst {
            regions: None,
            types: &bind.types,
        };
        let projection = self.types.subst(projection, s);
        let Some(mut found) = normal(self, projection) else {
            return true;
        };
        // A closure's output keeps its projection, which the region check
        // relates through the closure's signature; an opaque's hidden needs
        // take that signature's output, its regions no `'static`
        // ([`Typed::closure_regions`]).
        let called = match self.closure_outputs {
            true => self.closure_output(found, &mut |this: &mut Self, t| {
                normal(this, t).unwrap_or(t)
            }),
            false => None,
        };
        if let Some(output) = called {
            let marked = self.marked_projection(found);
            let Some(output) = normal(self, marked.unwrap_or(output)) else {
                return true;
            };
            found = match marked {
                Some(_) => output,
                None => self.closure_regions(output),
            };
        }
        let open = self.types.has_projections(found) && !self.types.has_params(found);
        if !open && !self.types.names_local(found) {
            bind.parts(&self.types, value, found);
            bind.lift(&mut self.types);
        }
        true
    }
}

impl Typed {
    /// [`Self::kept_equalities`] of impl `self_def`'s callable bounds
    /// where the typer proves them itself: at a use whose regions are
    /// marked, the output a bound names is its subject's result with the
    /// regions of the subject's own signature, the bound ones its given
    /// inputs' (`B` of `impl<B, I: Tr, F: FnMut(I::Item) -> B> Tr for
    /// Map<I, F>` at `|x| x`, at `fn(&'a u8) -> &'a u8`).
    pub(super) fn kept_callables(
        &mut self,
        self_def: u32,
        params: &[u32],
        (types, regions): (&mut [TyId], &[Option<Region>]),
        normal: &mut dyn FnMut(&mut Self, TyId) -> Option<TyId>,
    ) {
        if !self.marks_values {
            return;
        }
        let bounds = self.impl_callables.get(&self_def).cloned();
        for c in bounds.unwrap_or_default() {
            let (
                TyKind::Function {
                    params: given,
                    result: output,
                    ..
                },
                TyKind::Param { index, .. },
            ) = (self.types.kind(c.sig), self.types.kind(c.subject))
            else {
                continue;
            };
            let Some(&subject) = types.get(index as usize).filter(|&&t| t != NONE) else {
                continue;
            };
            let Some(sig) = self.signature_given(c.kind, subject, true) else {
                continue;
            };
            let mut inputs = self.types.list(given).to_vec();
            for input in &mut inputs {
                let open = |i: usize| types[i] == NONE;
                let unbound = (0..types.len())
                    .any(|i| open(i) && super::adt::mentions_param(&self.types, *input, i as u32));
                let bound = self.types.bound_lifetimes(*input, 1, regions);
                let Some(t) = bound.filter(|_| !unbound) else {
                    *input = NONE;
                    continue;
                };
                let s = Subst {
                    regions: None,
                    types,
                };
                let t = self.types.subst_below(t, s, 1);
                let t = self.types.open_binder(t, &[]);
                *input = normal(self, t).unwrap_or(NONE);
            }
            let Some(result) = self.types.opened_result(sig, &inputs) else {
                continue;
            };
            if let Some(result) = normal(self, result) {
                bind_kept(&mut self.types, params, (output, result), types, &mut []);
            }
        }
    }
}

/// The lifetimes of an impl's types under their bindings `regions`
/// ([`Types::bound_lifetimes`]).
struct BoundLifetimes<'a> {
    regions: &'a [Option<Region>],
    missing: bool,
}

impl RegionFold for BoundLifetimes<'_> {
    fn region(&mut self, r: Region, depth: u32) -> Region {
        let free = |&(d, _): &(u32, u32)| d >= depth && !is_local(r);
        let Some((d, index)) = r.as_bound().filter(free) else {
            return r;
        };
        let given = self.regions.get(index as usize).copied().flatten();
        match given.filter(|_| d == depth) {
            Some(given) => match given.as_bound() {
                Some((d, index)) => Region::bound(d + depth, index),
                None => given,
            },
            None => {
                self.missing = true;
                r
            }
        }
    }
}

impl Types {
    /// `ty`, `depth` function binders below an impl's where-clauses, with
    /// the impl's lifetimes their bindings `regions` and a quantified
    /// bound's own its own; `None` when it names one no binding reached.
    pub(super) fn bound_lifetimes(
        &mut self,
        ty: TyId,
        depth: u32,
        regions: &[Option<Region>],
    ) -> Option<TyId> {
        if !self.has_regions(ty) {
            return Some(ty);
        }
        let mut bound = BoundLifetimes {
            regions,
            missing: false,
        };
        let ty = fold_regions(self, ty, depth, &mut bound);
        (!bound.missing).then_some(ty)
    }

    /// Whether `ty` names a quantified bound's own lifetime, which no
    /// parameter outside the bound can.
    pub(super) fn names_local(&self, ty: TyId) -> bool {
        let mut regions = Vec::new();
        super::semantic::regions_of(self, ty, &mut regions);
        regions.into_iter().any(is_local)
    }

    /// The result of signature `sig` called with inputs of types `given`
    /// ([`NONE`] for an unknown one): its late-bound regions are the
    /// inputs' at their places.
    pub(super) fn opened_result(&mut self, sig: TyId, given: &[TyId]) -> Option<TyId> {
        let TyKind::Function { params, result, .. } = self.kind(sig) else {
            return None;
        };
        let mut bind = Bind {
            params: &[],
            types: Vec::new(),
            regions: Vec::new(),
            eqs: None,
            below: Vec::new(),
            lengths: Vec::new(),
        };
        for (&own, &given) in self.list(params).iter().zip(given) {
            if given != NONE {
                bind.parts(self, own, given);
            }
        }
        let regions: Vec<Region> = (bind.regions.iter())
            .map(|r| r.unwrap_or(Region::STATIC))
            .collect();
        Some(self.open_binder(result, &regions))
    }
}

/// Binds the unbound parameters (definitions `params`) of `template` to
/// `actual`'s parts, which it matches up to regions, keeping `actual`'s
/// regions (as a header's [`Bind`]), and the open ones of its lifetimes
/// `regions` to those; whether they match.
pub(super) fn bind_kept(
    types: &mut Types,
    params: &[u32],
    (template, actual): (TyId, TyId),
    out: &mut [TyId],
    regions: &mut [Option<Region>],
) -> bool {
    let mut probe = out.to_vec();
    if !super::traits::match_concrete(types, template, actual, params, &mut probe) {
        return false;
    }
    let mut bind = Bind {
        params,
        types: out.to_vec(),
        regions: regions.to_vec(),
        eqs: None,
        below: Vec::new(),
        lengths: Vec::new(),
    };
    bind.parts(types, template, actual);
    bind.lift(types);
    out.copy_from_slice(&bind.types);
    regions.copy_from_slice(&bind.regions[..regions.len()]);
    true
}

impl super::Cx<'_> {
    /// [`Self::normalize_in`] keeping the goals' regions in the
    /// definitions they select: a non-generic item's use, whose late
    /// regions the region check relates (core's `CharSliceSearcher`
    /// constructor over `<MultiCharEqPattern<&'b [char]> as
    /// Pattern>::Searcher<'a>` takes `MultiCharEqSearcher<'a, &'b
    /// [char]>`, as its field reads do).
    pub(super) fn normalize_in_kept(&mut self, ty: TyId) -> TyId {
        self.ready_projections(ty);
        self.map_selected(ty);
        if !self.out.types.has_projections(ty) {
            return ty;
        }
        self.with_records(|out| out.normalize_kept(ty, None))
    }
}
