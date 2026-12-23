//! The required where-clauses of generic associated types (PA21; rustc's
//! `check_gat_where_clauses`).
//!
//! Every other item of a trait that names a family of that trait
//! constrains it: a method through its signature (inputs and output,
//! its inputs assumed well formed), another associated type through its
//! declared bounds (under the clauses already required of it). For each
//! lifetime argument of those uses (not `'static`, not bound inside the
//! use) the outlives relations the item's environment proves, to the
//! use's type arguments and other lifetime arguments, become clauses
//! over the family's argument positions. The family requires the
//! intersection over the items that name it, to a fixed point across the
//! trait's families, and must declare each (state or imply it under its
//! own where-clauses and the trait's).
//!
//! Each item is walked once for the families it names. What an item
//! proves only grows with the clauses required of it, so a family counts
//! the items proving each clause, requires one all of them prove, and
//! only then is itself examined again ([`Gats`]): the work is the items'
//! size and the clauses found, not families times items.

use super::declregions::{RNode, RegionEnv, components};
use super::traits::TraitRef;
use super::ty::{List, Region, TyId, TyKind};
use super::{Cx, Predicate, Subject, TResult};
use crate::names::{DefKind, FxMap, NONE};

pub const MISSING_WHERE: &str = "associated type is missing required where clauses";

/// A required clause over a family's argument positions: type argument
/// `.0` outlives lifetime argument `.1`, or lifetime `.0` outlives
/// lifetime `.1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Clause {
    Type(u32, u32),
    Region(u32, u32),
}

/// The arguments one item gives a family: its lifetimes and types with
/// their positions, each pair once.
#[derive(Default)]
struct Uses {
    regions: Vec<(Region, u32)>,
    types: Vec<(TyId, u32)>,
}

/// One item's uses of the family at `slot`, and the clauses over its
/// arguments the item was found to prove.
struct Named {
    slot: u32,
    uses: Uses,
    found: Vec<Clause>,
}

/// A family of the trait under check.
struct Gat {
    def: u32,
    /// How many items name it, and how many of those prove each clause.
    users: u32,
    proved: Vec<(Clause, u32)>,
    /// The clauses every one of them proves.
    required: Vec<Clause>,
    /// The last item found naming it, and its place among that item's
    /// families.
    last: (u32, u32),
}

impl Gat {
    /// Counts one more item proving `c`: whether it is newly required.
    fn prove(&mut self, c: Clause) -> bool {
        let count = match self.proved.iter_mut().find(|p| p.0 == c) {
            Some(p) => &mut p.1,
            None => {
                self.proved.push((c, 0));
                &mut self.proved.last_mut().expect("pushed above").1
            }
        };
        *count += 1;
        let all = *count == self.users;
        if all {
            self.required.push(c);
        }
        all
    }
}

/// A trait's families in declaration order, and each one's index.
struct Gats {
    all: Vec<Gat>,
    slots: FxMap<u32, u32>,
}

impl Cx<'_> {
    /// Checks every trait's families' required where-clauses.
    pub(super) fn check_gat_requirements(&mut self) -> TResult<()> {
        if self.out.traits.families.is_empty() {
            return Ok(());
        }
        for at in 0..self.out.traits.decls.len() {
            self.check_trait_gats(at)?;
        }
        Ok(())
    }

    fn check_trait_gats(&mut self, at: usize) -> TResult<()> {
        let decl = &self.out.traits.decls[at];
        let trait_def = decl.def;
        // An imported trait's provider checked it (version 27).
        if self.k.imported.contains(trait_def) {
            return Ok(());
        }
        let families = &self.out.traits.families;
        let all: Vec<Gat> = (decl.assoc.iter())
            .filter(|&d| families.get(d).is_some_and(|f| f.regions + f.params > 0))
            .map(|&def| Gat {
                def,
                users: 0,
                proved: Vec::new(),
                required: Vec::new(),
                last: (NONE, 0),
            })
            .collect();
        if all.is_empty() {
            return Ok(());
        }
        let slots = (all.iter().zip(0..))
            .map(|(g, slot)| (g.def, slot))
            .collect();
        let mut gats = Gats { all, slots };
        let mut items: Vec<u32> = decl.members.iter().chain(&decl.assoc).copied().collect();
        items.sort_unstable();
        // The items naming a family, each family's place among them.
        let mut naming: Vec<(u32, Vec<Named>)> = Vec::new();
        let mut place: Vec<Option<u32>> = vec![None; gats.all.len()];
        for item in items {
            let named = self.families_named(item, &mut gats);
            if named.is_empty() {
                continue;
            }
            for n in &named {
                gats.all[n.slot as usize].users += 1;
            }
            if let Some(&slot) = gats.slots.get(&item) {
                place[slot as usize] = Some(naming.len() as u32);
            }
            naming.push((item, named));
        }
        let mut work: Vec<u32> = (0..naming.len() as u32).rev().collect();
        let mut queued = vec![true; naming.len()];
        while let Some(at) = work.pop() {
            queued[at as usize] = false;
            let (item, named) = &mut naming[at as usize];
            let own = gats.slots.get(item).copied();
            let aug = own.map_or(&[][..], |slot| &gats.all[slot as usize].required);
            let mut env = self.item_env(trait_def, *item, aug);
            for n in named {
                for c in self.clauses_of(&mut env, *item, &n.uses) {
                    if n.found.contains(&c) {
                        continue;
                    }
                    n.found.push(c);
                    let gat = &mut gats.all[n.slot as usize];
                    if gat.prove(c)
                        && let Some(at) = place[n.slot as usize]
                        && !std::mem::replace(&mut queued[at as usize], true)
                    {
                        work.push(at);
                    }
                }
            }
        }
        for gat in gats.all.iter().filter(|g| !g.required.is_empty()) {
            let (args, targs) = self.identity_of(gat.def);
            let mut env = self.family_env(trait_def, gat.def, &[]);
            let held = (gat.required.iter())
                .all(|&c| self.clause_holds(&mut env, gat.def, c, (&args, &targs)));
            if !held {
                let (file, node, _) = self.item_of(gat.def);
                return Err(self.error(file, node, MISSING_WHERE));
            }
        }
        Ok(())
    }

    /// The identity arguments of family `gat` (its regions and types).
    fn identity_of(&self, gat: u32) -> (Vec<Region>, Vec<TyId>) {
        let ty = self.out.def_ty[gat as usize];
        let TyKind::Projection { args, targs, .. } = self.out.types.kind(ty) else {
            return (Vec::new(), Vec::new());
        };
        (
            self.out
                .types
                .list(args)
                .iter()
                .map(|&r| Region::from_raw(r))
                .collect(),
            self.out.types.list(targs).to_vec(),
        )
    }

    /// Whether clause `c` holds of arguments `(args, targs)` in item
    /// `item`'s environment `env`.
    fn clause_holds(
        &mut self,
        env: &mut RegionEnv,
        item: u32,
        c: Clause,
        (args, targs): (&[Region], &[TyId]),
    ) -> bool {
        match c {
            Clause::Type(t, r) => {
                let (Some(&t), Some(&r)) = (targs.get(t as usize), args.get(r as usize)) else {
                    return true;
                };
                self.type_outlives_in(env, item, t, r)
            }
            Clause::Region(a, b) => match (args.get(a as usize), args.get(b as usize)) {
                (Some(&a), Some(&b)) => env.holds(RNode::Region(a), RNode::Region(b)),
                _ => true,
            },
        }
    }

    /// Whether `t: r` follows from item `item`'s environment `env`
    /// component by component, a projection by its arguments or declared
    /// bounds too.
    fn type_outlives_in(&mut self, env: &mut RegionEnv, item: u32, t: TyId, r: Region) -> bool {
        let mut pairs = Vec::new();
        components(&self.out.types, t, 0, RNode::Region(r), &mut pairs);
        pairs
            .into_iter()
            .all(|(l, s)| env.holds(l, s) || self.alias_outlives(env, item, l, s, 0))
    }

    /// The families item `item` names, itself aside: in a method's
    /// signature or an associated type's declared bounds.
    fn families_named(&mut self, item: u32, gats: &mut Gats) -> Vec<Named> {
        let mut named = Vec::new();
        match self.k.defs[item as usize].kind {
            DefKind::Function => {
                if let Some((params, result)) = self.method_signature(item) {
                    for at in 0..self.out.types.list(params).len() {
                        let t = self.out.types.list(params)[at];
                        self.collect_uses(t, item, gats, &mut named);
                    }
                    self.collect_uses(result, item, gats, &mut named);
                }
            }
            DefKind::Alias => {
                for at in 0..self.out.traits.preds_of(item).len() {
                    let targs = self.out.traits.preds_of(item)[at].tref.targs;
                    for k in 0..self.out.types.list(targs).len() {
                        let t = self.out.types.list(targs)[k];
                        self.collect_uses(t, item, gats, &mut named);
                    }
                }
            }
            _ => {}
        }
        named
    }

    /// Method `item`'s inputs and output.
    fn method_signature(&self, item: u32) -> Option<(List, TyId)> {
        let types = &self.out.types;
        let TyKind::FnItem { sig, .. } = types.kind(self.out.def_ty[item as usize]) else {
            return None;
        };
        match types.kind(sig) {
            TyKind::Function { params, result, .. } => Some((params, result)),
            _ => None,
        }
    }

    /// The environment item `item` proves clauses in: a method's, its
    /// inputs assumed well formed, or an associated type's under the
    /// clauses `aug` already required of it.
    fn item_env(&mut self, trait_def: u32, item: u32, aug: &[Clause]) -> RegionEnv {
        let mut extra = Vec::new();
        if self.k.defs[item as usize].kind == DefKind::Function {
            if let Some((params, _)) = self.method_signature(item) {
                for t in self.out.types.list(params).to_vec() {
                    self.wf_pairs(t, 0, &mut extra);
                }
            }
            return self.member_env(trait_def, item, &extra);
        }
        let (args, targs) = self.identity_of(item);
        for &c in aug {
            match c {
                Clause::Type(t, r) => {
                    if let (Some(&t), Some(&r)) = (targs.get(t as usize), args.get(r as usize)) {
                        components(&self.out.types, t, 0, RNode::Region(r), &mut extra);
                    }
                }
                Clause::Region(a, b) => {
                    if let (Some(&a), Some(&b)) = (args.get(a as usize), args.get(b as usize)) {
                        extra.push((RNode::Region(a), RNode::Region(b)));
                    }
                }
            }
        }
        self.family_env(trait_def, item, &extra)
    }

    /// rustc's `gather_gat_bounds` over item `item`'s collected `uses`.
    fn clauses_of(&mut self, env: &mut RegionEnv, item: u32, uses: &Uses) -> Vec<Clause> {
        let mut out = Vec::new();
        for &(ra, ia) in &uses.regions {
            if ra == Region::STATIC {
                continue;
            }
            for &(t, it) in &uses.types {
                let c = Clause::Type(it, ia);
                if !out.contains(&c) && self.type_outlives_in(env, item, t, ra) {
                    out.push(c);
                }
            }
            for &(rb, ib) in &uses.regions {
                if rb == Region::STATIC || rb == ra {
                    continue;
                }
                let c = Clause::Region(ia, ib);
                if !out.contains(&c) && env.holds(RNode::Region(ra), RNode::Region(rb)) {
                    out.push(c);
                }
            }
        }
        out
    }

    /// Collects the arguments of the projections of the trait's families
    /// `gats`, `item` aside, within `ty` (rustc's `GATArgsCollector`):
    /// lifetimes bound by a function pointer inside `ty` are skipped.
    fn collect_uses(&mut self, ty: TyId, item: u32, gats: &mut Gats, named: &mut Vec<Named>) {
        if !self.out.types.has_projections(ty) {
            return;
        }
        let mut stack = vec![(ty, 0u32)];
        while let Some((t, depth)) = stack.pop() {
            match self.out.types.kind(t) {
                TyKind::Projection {
                    def, args, targs, ..
                } => {
                    if def != item
                        && let Some(&slot) = gats.slots.get(&def)
                    {
                        let last = &mut gats.all[slot as usize].last;
                        if last.0 != item {
                            *last = (item, named.len() as u32);
                            named.push(Named {
                                slot,
                                uses: Uses::default(),
                                found: Vec::new(),
                            });
                        }
                        let at = last.1 as usize;
                        self.note_uses(args, targs, depth, &mut named[at].uses);
                    }
                    stack.extend(self.out.types.list(targs).iter().map(|&x| (x, depth)));
                }
                TyKind::Function { params, result, .. } => {
                    stack.push((result, depth + 1));
                    stack.extend(self.out.types.list(params).iter().map(|&x| (x, depth + 1)));
                }
                TyKind::Adt { targs: l, .. }
                | TyKind::Tuple(l)
                | TyKind::FnItem { targs: l, .. }
                | TyKind::Opaque { targs: l, .. } => {
                    stack.extend(self.out.types.list(l).iter().map(|&x| (x, depth)));
                }
                TyKind::Reference { referent: e, .. }
                | TyKind::Pointer { pointee: e, .. }
                | TyKind::Slice(e)
                | TyKind::Array { elem: e, .. }
                | TyKind::ArrayN { elem: e, .. } => stack.push((e, depth)),
                _ => {}
            }
        }
    }

    fn note_uses(&mut self, args: List, targs: List, depth: u32, uses: &mut Uses) {
        let regions: Vec<u32> = self.out.types.list(args).to_vec();
        for (at, raw) in regions.into_iter().enumerate() {
            let r = Region::from_raw(raw);
            let r = match r.as_bound() {
                Some((d, _)) if d < depth => continue,
                Some((d, i)) => Region::bound(d - depth, i),
                None => r,
            };
            if !uses.regions.contains(&(r, at as u32)) {
                uses.regions.push((r, at as u32));
            }
        }
        let types: Vec<TyId> = self.out.types.list(targs).to_vec();
        for (at, t) in types.into_iter().enumerate() {
            let t = match depth {
                0 => t,
                d => self.out.types.unshift(t, d),
            };
            if !uses.types.contains(&(t, at as u32)) {
                uses.types.push((t, at as u32));
            }
        }
    }

    /// Trait member `item`'s outlives environment: its own and its
    /// trait's outlives predicates, the outlives its trait assumptions
    /// imply through supertraits, and the pairs `extra`.
    fn member_env(&mut self, trait_def: u32, item: u32, extra: &[(RNode, RNode)]) -> RegionEnv {
        let mut preds = self.owner_outlives(item);
        preds.extend(self.owner_outlives(trait_def));
        let mut pairs = extra.to_vec();
        let assumed = self.direct_assumptions(item);
        self.implied_pairs(&assumed, &mut pairs);
        self.env_of(&preds, pairs)
    }

    /// Family (or associated type) `item`'s outlives environment: its
    /// own contract, its trait's, and the pairs `extra`.
    fn family_env(&mut self, trait_def: u32, item: u32, extra: &[(RNode, RNode)]) -> RegionEnv {
        let mut preds: Vec<Predicate> = self
            .out
            .traits
            .families
            .get(&item)
            .map(|f| f.outlives.clone())
            .unwrap_or_default();
        preds.extend(self.owner_outlives(trait_def));
        let mut pairs = extra.to_vec();
        let mut assumed: Vec<TraitRef> = self
            .out
            .traits
            .families
            .get(&item)
            .map(|f| f.trefs(&self.out.traits.preds))
            .unwrap_or_default();
        assumed.extend(self.direct_assumptions(trait_def));
        self.implied_pairs(&assumed, &mut pairs);
        self.env_of(&preds, pairs)
    }

    /// The outlives pairs trait assumptions `assumed` imply of their
    /// subjects through their traits' outlives bounds.
    fn implied_pairs(&mut self, assumed: &[TraitRef], pairs: &mut Vec<(RNode, RNode)>) {
        for &a in assumed {
            let Some(&subject) = self.out.types.list(a.targs).first() else {
                continue;
            };
            for r in self.supertrait_outlives(a) {
                components(&self.out.types, subject, 0, RNode::Region(r), pairs);
            }
        }
    }

    fn env_of(&self, preds: &[Predicate], mut pairs: Vec<(RNode, RNode)>) -> RegionEnv {
        for p in preds {
            match p.subject {
                Subject::Region(r) => pairs.push((RNode::Region(r), RNode::Region(p.bound))),
                Subject::Type(t) => {
                    components(&self.out.types, t, 0, RNode::Region(p.bound), &mut pairs)
                }
            }
        }
        let mut env = RegionEnv::default();
        for (l, s) in pairs {
            env.add(l, s);
        }
        env
    }
}
