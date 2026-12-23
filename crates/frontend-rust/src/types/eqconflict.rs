//! Conflicting inherited associated equalities (PA20 release repair of
//! exports `d904b1fed303`/`cbae870609fd`, `contracts/equations/lowir/
//! unused-*`): an owner's own trait predicate `X: B` demands the
//! equalities `B` states of its `Self` (`trait B: A<Out = u8>` demands
//! `<X as A>::Out == u8`), and another assumed value for that projection
//! makes the demand ambiguous even when no use names the projection
//! (rustc E0284 from the predicate's well-formedness: `wfcheck` proves
//! the nominal obligations `predicates_of(B)`, which hold its supertrait
//! projection bounds, under the owner's elaborated environment).

use super::traits::TraitRef;
use super::ty::{Region, Subst, TyId};
use super::{Cx, TResult};
use crate::names::{DefKind, FxMap, NONE};
use crate::syntax::{ItemKind, Kind, NodeId};

pub(super) const CONFLICT: &str = "conflicting associated type equalities for the same projection";

impl Cx<'_> {
    /// [`Cx::check_equality_conflicts`] of each trait, over its header's
    /// supertraits, in definition order, before any function signature:
    /// the reference rejects `trait D: B + C` first (probes `o_trait_*`).
    /// A supertrait cycle is reported first ([`Cx::check_traits`]).
    pub(super) fn check_header_conflicts(&mut self) -> TResult<()> {
        if !self.super_cycle_free() {
            return Ok(());
        }
        for def in self.k.own_defs() {
            if self.k.defs[def as usize].kind == DefKind::Trait {
                self.check_equality_conflicts(def)?;
            }
        }
        Ok(())
    }

    /// [`Cx::check_equality_conflicts`] of function `def` once its
    /// signature is lowered, under the predicates recorded so far (an
    /// impl's are not yet): the reference rejects each function in
    /// definition order among the signatures' errors (probes `assoc_*`,
    /// `o_tmeth_*`, `o_imeth_*`).
    pub(super) fn check_signature_conflicts(&mut self, def: u32) -> TResult<()> {
        if self.k.defs[def as usize].kind != DefKind::Function || !self.super_cycle_free() {
            return Ok(());
        }
        self.check_equality_conflicts(def)
    }

    /// [`Cx::check_equality_conflicts`] of every owner of recorded
    /// predicates, in definition order, once all are recorded: impls,
    /// aggregates, aliases, trait where-clauses and the members whose
    /// owners' predicates were not recorded at their signatures. The
    /// reference rejects these before the aggregates' field checks and
    /// impl checks; here they follow them (doubly invalid programs only).
    pub(super) fn check_owner_conflicts(&mut self) -> TResult<()> {
        let mut owners: Vec<u32> = self.out.traits.pred_range.keys().copied().collect();
        owners.sort_unstable();
        for def in owners {
            if !self.deferred_conflicts.iter().any(|&(o, _)| o == def) {
                self.check_equality_conflicts(def)?;
            }
        }
        Ok(())
    }

    /// Rejects `owner` (at its item) when one of its own trait predicates
    /// demands an inherited equality whose projection its environment (its
    /// and its owners' predicates, closed under supertraits, without the
    /// associated types' result contracts) assumes another value of.
    ///
    /// As the reference, only values naming no parameter, region or
    /// projection compare (`u8` against `u16` or `[u8; 3]`); `&'static u8`
    /// against `&'static u16`, `V`, `(Self,)` or `<u8 as Id>::Out` pass,
    /// where rustc reports E0284 (probes `student.tests/pa20/
    /// repair-probes/eqconflict.txt`). Equalities written directly on the
    /// owner demand nothing (`T: A<Out = u8> + A<Out = u16>` alone is
    /// accepted, ambiguous only where a use demands the projection).
    /// Projection inputs compare exactly, lifetimes included.
    ///
    /// A function's or aggregate's conflict waits for the projection uses
    /// that precede it ([`Cx::conflict_rank`]) when there are any: the
    /// reference proves a function's written projections (`fn g(x: <u8 as
    /// A>::Out)`, `T::Out` under two assumed values) as it lowers its
    /// signature, before a later function's or any aggregate's conflict,
    /// and a function's own closed ones before its conflict (repair review
    /// probes `repair-probes/eqorder.txt`).
    pub(super) fn check_equality_conflicts(&mut self, owner: u32) -> TResult<()> {
        if self.k.defs[owner as usize].file == NONE {
            return Ok(());
        }
        // A crate whose traits state no equality of their `Self` demands
        // none (the common case: one scan of the trait headers).
        let any = match self.super_equalities {
            Some(any) => any,
            None => {
                let traits: Vec<u32> = self.out.traits.of_def.keys().copied().collect();
                let any = traits.into_iter().any(|t| self.states_super_equality(t));
                self.super_equalities = Some(any);
                any
            }
        };
        if !any {
            return Ok(());
        }
        // A trait's predicates are its header's supertraits until its
        // checks record them.
        let written = match self.out.traits.of_def.contains_key(&owner)
            && !self.out.traits.pred_range.contains_key(&owner)
        {
            true => self.header_supertraits(owner),
            false => self.written_assumptions(owner),
        };
        if !written.iter().any(|r| self.states_super_equality(r.def)) {
            return Ok(());
        }
        self.lower_super_templates(&written);
        // The instantiations are scratch types (the semantic view prints
        // the type table).
        let mark = self.out.types.mark();
        let env = self.closed_assumptions(written.clone());
        let conflict = self.equality_conflict(&written, &env);
        self.out.types.rollback_grown(mark);
        if !conflict {
            return Ok(());
        }
        let (file, node, _) = self.item_of(owner);
        let error = self.error(file, node, CONFLICT);
        if self.conflict_rank(owner).0 > 0 && self.conflict_waits(owner) {
            self.deferred_conflicts.push((owner, error));
            return Ok(());
        }
        Err(error)
    }

    /// The order in which the reference reports an owner's written
    /// projection uses and equality conflict: trait and impl headers (and
    /// other owners) first, then functions and item types, then
    /// aggregates, each group in definition order.
    fn conflict_rank(&self, def: u32) -> (u8, u32) {
        let group = match self.k.defs[def as usize].kind {
            DefKind::Function | DefKind::Const | DefKind::Static => 1,
            DefKind::Struct | DefKind::Enum | DefKind::Constructor | DefKind::Variant => 2,
            _ => 0,
        };
        (group, def)
    }

    /// Whether a source projection use of `owner` or of an owner reported
    /// before it waits for its proof ([`super::declproof::DeclProofs::queue`]).
    fn conflict_waits(&self, owner: u32) -> bool {
        let rank = self.conflict_rank(owner);
        self.proofs.queue.iter().any(|u| {
            u.nominal.projection != NONE
                && self.k.defs[u.owner as usize].file != NONE
                && self.conflict_rank(u.owner) <= rank
        })
    }

    /// Whether an error of `owner`'s projection uses precedes the deferred
    /// conflicts (when `inclusive`, also one of `owner` itself), which it
    /// then replaces; true when none waits.
    pub(super) fn precedes_conflicts(&mut self, owner: u32, inclusive: bool) -> bool {
        let first = self
            .deferred_conflicts
            .iter()
            .map(|&(o, _)| self.conflict_rank(o))
            .min();
        let Some(first) = first else {
            return true;
        };
        let rank = self.conflict_rank(owner);
        let before = rank < first || inclusive && rank == first;
        if before {
            self.deferred_conflicts.clear();
        }
        before
    }

    /// The first deferred conflict, if any, in place of `checked` (any
    /// error after a conflict that waits is reported as the conflict).
    pub(super) fn conflict_first(&mut self, checked: TResult<()>) -> TResult<()> {
        let deferred = std::mem::take(&mut self.deferred_conflicts);
        match deferred
            .into_iter()
            .min_by_key(|&(o, _)| self.conflict_rank(o))
        {
            Some((_, error)) => Err(error),
            None => checked,
        }
    }

    /// Whether trait `def` states an equality of its `Self`: a recorded
    /// supertrait equality, or before its checks a supertrait bound (or a
    /// `where` bound) of its header with an `Out = X` argument. Read from
    /// the syntax, so that a crate without one lowers no header early.
    fn states_super_equality(&self, def: u32) -> bool {
        let traits = &self.out.traits;
        let Some(&at) = traits.of_def.get(&def) else {
            return false;
        };
        if traits.pred_range.contains_key(&def) || !self.source_trait(at) {
            return traits
                .supers_of(def)
                .any(|s| traits.is_equality(s.tref.def));
        }
        let (file, _, item) = self.item_of(def);
        let ast = &self.k.files[file as usize].ast;
        let mut bounds: Vec<u32> = Vec::new();
        if let ItemKind::Trait { bounds: own, .. } = item.kind {
            bounds.extend_from_slice(ast.list(own));
        }
        for &raw in ast.list(item.where_clause) {
            if let Kind::Where { bounds: own, .. } = ast.node(NodeId::from_index(raw)).kind {
                bounds.extend_from_slice(ast.list(own));
            }
        }
        bounds.into_iter().any(|b| {
            let Kind::Bound { value, .. } = ast.node(NodeId::from_index(b)).kind else {
                return false;
            };
            self.path_args(file, value)
                .into_iter()
                .any(|arg| matches!(ast.node(arg).kind, Kind::Constraint { eq: Some(_), .. }))
        })
    }

    /// Lowers the header supertraits of each trait `written` reaches
    /// through supertraits, before scratch instantiations: the header
    /// lowering interns (and keeps) its types.
    fn lower_super_templates(&mut self, written: &[TraitRef]) {
        let mut defs: Vec<u32> = written.iter().map(|r| r.def).collect();
        let mut seen: FxMap<u32, ()> = FxMap::default();
        let mut at = 0;
        while at < defs.len() {
            let def = defs[at];
            at += 1;
            if self.out.traits.is_equality(def) || seen.insert(def, ()).is_some() {
                continue;
            }
            for s in self.header_supertraits(def) {
                defs.push(s.def);
            }
        }
    }

    /// Whether one of the written trait applications `written` demands an
    /// inherited equality another assumption of `env` contradicts (an
    /// elaborated supertrait demands nothing: it holds as assumed).
    fn equality_conflict(&mut self, written: &[TraitRef], env: &[TraitRef]) -> bool {
        for &r in written {
            if self.out.traits.is_equality(r.def) {
                continue;
            }
            for s in self.instantiated_supers(r) {
                if !self.out.traits.is_equality(s.def) {
                    continue;
                }
                let x: Vec<TyId> = self.out.types.list(s.targs).to_vec();
                let Some((&value, inputs)) = x.split_last() else {
                    continue;
                };
                if !self.plain_value(value) {
                    continue;
                }
                let types = &self.out.types;
                let contradicted = env.iter().any(|a| {
                    a.def == s.def && a.args == s.args && {
                        let y = types.list(a.targs);
                        y.len() == x.len()
                            && y[..inputs.len()] == *inputs
                            && y[inputs.len()] != value
                            && self.plain_value(y[inputs.len()])
                    }
                });
                if contradicted {
                    return true;
                }
            }
        }
        false
    }

    /// Whether equality value `t` names no parameter, region or
    /// projection.
    fn plain_value(&self, t: TyId) -> bool {
        let types = &self.out.types;
        !types.has_params(t) && !types.has_projections(t) && !types.mentions_region(t)
    }

    /// `out` closed under supertraits (each application once).
    fn closed_assumptions(&mut self, mut out: Vec<TraitRef>) -> Vec<TraitRef> {
        let mut seen: FxMap<TraitRef, ()> = out.iter().map(|&r| (r, ())).collect();
        let mut at = 0;
        while at < out.len() {
            let r = out[at];
            at += 1;
            if self.out.traits.is_equality(r.def) {
                continue;
            }
            for s in self.instantiated_supers(r) {
                if seen.insert(s, ()).is_none() {
                    out.push(s);
                }
            }
        }
        out
    }

    /// The direct supertrait predicates of application `r` (its trait's
    /// bound list's and `where Self:` ones, equalities included),
    /// instantiated.
    fn instantiated_supers(&mut self, r: TraitRef) -> Vec<TraitRef> {
        let supers = self.header_supertraits(r.def);
        if supers.is_empty() {
            return supers;
        }
        let targs: Vec<TyId> = self.out.types.list(r.targs).to_vec();
        let regions: Vec<Region> = self
            .out
            .types
            .list(r.args)
            .iter()
            .map(|&x| Region::from_raw(x))
            .collect();
        let mut out = Vec::with_capacity(supers.len());
        for s in supers {
            let items: Vec<TyId> = self.out.types.list(s.targs).to_vec();
            let sub = Subst {
                regions: Some(&regions),
                types: &targs,
            };
            let items: Vec<TyId> = items
                .into_iter()
                .map(|t| self.out.types.subst(t, sub))
                .collect();
            let args: Vec<u32> = self
                .instantiate_regions(s.args, Some(&regions))
                .iter()
                .map(|r| r.raw())
                .collect();
            out.push(TraitRef {
                def: s.def,
                args: self.out.types.intern_list(&args),
                targs: self.out.types.intern_list(&items),
            });
        }
        out
    }
}
