//! Associated item constraints on trait bounds (families): `Tr<Out =
//! X>` equalities and `Tr<Out: B>` bounds, the declaration and
//! application each names, and their projections.

use super::elab::{Lower, Mode};
use super::infer::T;
use super::traits::TraitRef;
use super::ty::{Region, TyId, TyKind};
use super::{Cx, TResult};
use crate::syntax::{Kind, NodeId};

/// A quantified bound's equality whose value names a lifetime of the
/// binder that the trait application's inputs do not (rustc's E0582).
const UNNAMED_LIFETIME: &str =
    "bound lifetime in an associated type equality must appear in a trait input";

impl Cx<'_> {
    /// Lowers the values of the `Out = X` constraints bound path `path`
    /// writes, recording nothing (their interning order before a
    /// quantified bound's shifted subject, [`Cx::push_constraints`]
    /// lowering them again; an error reports there).
    pub(super) fn lower_constraint_values(
        &mut self,
        file: u32,
        lifetimes: &[(u32, u32)],
        path: NodeId,
    ) {
        for arg in self.path_args(file, path) {
            let Kind::Constraint { eq: Some(ty), .. } =
                self.k.files[file as usize].ast.node(arg).kind
            else {
                continue;
            };
            let mut nodes = Vec::new();
            let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
            lower.declare(lifetimes.to_vec());
            lower.carry_elision(self.carried_elision);
            self.quantify(&mut lower);
            if self.lower(&mut lower, ty).is_err() {
                return;
            }
        }
    }

    /// Pushes the associated item constraints bound path `path` writes
    /// for application `tref` (after its predicate): `Out = X` as the
    /// equality predicate `<S as Tr>::Out == X` ([`super::traits::Traits::is_equality`]),
    /// `Out: B` as `B` bounds on that projection. A name the trait and
    /// its supertraits do not declare is an error at the constraint.
    pub(super) fn push_constraints(
        &mut self,
        file: u32,
        lifetimes: &[(u32, u32)],
        path: NodeId,
        tref: TraitRef,
    ) -> TResult<()> {
        let args = self.path_args(file, path);
        if !args.iter().any(|&a| self.is_constraint(file, a)) {
            return Ok(());
        }
        // The bound's own predicate (just pushed).
        let at = self.out.traits.preds.len() as u32 - 1;
        let bound = NodeId::from_index(self.out.traits.preds[at as usize].node);
        let mut eqs: Vec<(u32, TraitRef)> = Vec::new();
        // Every value lowers before any projection (`member-formed`).
        let mut written: Vec<(NodeId, u32, TraitRef, Option<TyId>, crate::syntax::ListId)> =
            Vec::new();
        for arg in args {
            let Kind::Constraint { target, eq, bounds } =
                self.k.files[file as usize].ast.node(arg).kind
            else {
                continue;
            };
            let Some((decl, app)) = self.constraint_target(file, target, tref) else {
                return Err(self.error(file, arg, super::assoc::NO_SUCH));
            };
            let app = {
                let mut nodes = Vec::new();
                let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
                lower.declare(lifetimes.to_vec());
                lower.carry_elision(self.carried_elision);
                self.quantify(&mut lower);
                let family = self.constraint_family(&mut lower, target, decl, app)?;
                // A family application is a written projection (the
                // semantic view's `normalized-node` at the constraint).
                // Not a trait header's or an opaque bound's (the
                // reference's supertrait and opaque constraints record none).
                let header = self.out.types.list(app.targs).first().is_some_and(|&s| {
                    match self.out.types.kind(s) {
                        TyKind::Param { def, .. } => self.out.traits.of_self(def),
                        TyKind::Opaque { .. } => true,
                        _ => false,
                    }
                });
                if family != app && !header {
                    let proj = TyKind::Projection {
                        def: decl,
                        owner: family.def,
                        args: family.args,
                        targs: family.targs,
                    };
                    nodes.push((arg.index(), T::canon(self.out.types.intern(proj))));
                }
                self.record_nodes(file, &nodes);
                family
            };
            let value = match eq {
                Some(ty) => {
                    let mut nodes = Vec::new();
                    let value = {
                        let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
                        lower.declare(lifetimes.to_vec());
                        lower.carry_elision(self.carried_elision);
                        self.quantify(&mut lower);
                        self.lower(&mut lower, ty)?
                    };
                    self.record_nodes(file, &nodes);
                    Some(value.as_canon().expect("declaration types are canonical"))
                }
                None => None,
            };
            written.push((arg, decl, app, value, bounds));
        }
        for (arg, decl, app, value, bounds) in written {
            let proj = self.out.types.intern(TyKind::Projection {
                def: decl,
                owner: app.def,
                args: app.args,
                targs: app.targs,
            });
            if let Some(value) = value {
                let mut items: Vec<TyId> = self.out.types.list(app.targs).to_vec();
                items.push(value);
                let targs = self.out.types.intern_list(&items);
                // A canonical quantifier's equality in its environment
                // form.
                if self.canonical_quantifier {
                    let key = crate::names::node_key(file, arg.index());
                    self.out
                        .quantified_canon
                        .insert(key, (proj, super::semantic::Bound::Equal(value)));
                }
                let eq = self.env_ref(TraitRef {
                    def: decl,
                    args: app.args,
                    targs,
                });
                if self.quantifier.is_some() && self.unmapped_value(eq, true) {
                    return Err(self.error(file, bound, UNNAMED_LIFETIME));
                }
                // Its projection's environment form prints as its
                // canonical one ([`Cx::env_ty`]).
                self.env_ty(proj);
                self.out.traits.push_pred(super::traits::TraitPred {
                    tref: eq,
                    file,
                    node: arg.index(),
                });
                self.note_quantified(file, arg.index());
                // A quantified one's binder regions are no item lifetimes:
                // nothing interns before the signature probe
                // (`gat-values/quantified-equality`).
                if self.semantics
                    && self.out.bound_owner != crate::names::NONE
                    && self.quantifier.is_none()
                {
                    self.alias_family_equality(lifetimes, proj, value);
                }
                if self.semantics {
                    eqs.push((arg.index(), eq));
                }
            }
            let nested: Vec<u32> = self.k.files[file as usize].ast.list(bounds).to_vec();
            for b in nested {
                let bound = NodeId::from_index(b);
                // `Out: ?Sized` relaxes no declared parameter (rustc's
                // E0658/`?Trait` only on type parameters).
                if let Kind::Bound { maybe: true, .. } =
                    self.k.files[file as usize].ast.node(bound).kind
                {
                    return Err(self.error(file, bound, super::headers::RELAXED_SUPER));
                }
                if let Kind::Bound {
                    value,
                    maybe: false,
                    has_binder: false,
                    ..
                } = self.k.files[file as usize].ast.node(bound).kind
                    && self.is_lifetime(file, value)
                {
                    let mut scratch = Vec::new();
                    let mut lower = Lower::new(file, Mode::Signature, None, &mut scratch);
                    lower.declare(lifetimes.to_vec());
                    self.quantify(&mut lower);
                    // An unlowerable one is the signature checks' to report.
                    if let Ok(region) = self.region(&mut lower, value, Some(value)) {
                        let (proj, region) = (self.env_ty(proj), self.env_region(region));
                        self.out
                            .traits
                            .constraint_outlives
                            .entry(at)
                            .or_default()
                            .push((proj, region));
                    }
                    continue;
                }
                self.push_trait_bound_on(file, lifetimes, T::canon(proj), bound)?;
            }
        }
        if !eqs.is_empty() {
            let own = self.out.traits.preds[at as usize];
            self.out
                .semantic
                .constraint_eqs
                .insert(crate::names::node_key(own.file, own.node), eqs);
        }
        Ok(())
    }

    /// A function's family equality constraint over its lifetimes under
    /// the aliases its body opens: the reference interns the projection,
    /// then the value, each early lifetime its alias (`'1`.. in early
    /// order, a lifetime a trait bound names) as the constraint lowers;
    /// a trait lifetime's (`G<'a, Out = u8>`) and a bound's (`Out<'a>:
    /// G`) wait for the body. `lifetimes` are the declared `(def,
    /// index)` slots.
    fn alias_family_equality(&mut self, lifetimes: &[(u32, u32)], proj: TyId, value: TyId) {
        let TyKind::Projection {
            def, args, targs, ..
        } = self.out.types.kind(proj)
        else {
            return;
        };
        let (ra, _) = self.out.types.family_split(def, args, targs);
        if !self.out.types.list(args)[ra..]
            .iter()
            .any(|&r| Region::from_raw(r).as_bound().is_some())
        {
            return;
        }
        let (file, _, item) = self.item_of(self.out.bound_owner);
        let named = self.trait_bound_lifetimes(file, &item);
        let mut slots = lifetimes.to_vec();
        slots.sort_by_key(|s| s.1);
        let mut rank = 0;
        let aliases: Vec<Region> = slots
            .iter()
            .map(|s| match named.contains(&s.0) {
                true => {
                    rank += 1;
                    Region::var(rank)
                }
                false => Region::STATIC,
            })
            .collect();
        self.out.types.substitute(proj, &aliases);
        self.out.types.substitute(value, &aliases);
        self.family_aliases.insert(self.out.bound_owner, rank);
    }

    /// Interns the projections and values of the associated equality
    /// constraints bound path `path` writes for `tref` (the semantic
    /// view's header order); errors are the checks' to report.
    /// Returns the `(projection, value)` equalities that lower.
    pub(super) fn intern_constraints(
        &mut self,
        lower: &mut Lower<'_>,
        path: NodeId,
        tref: TraitRef,
    ) -> Vec<(TyId, TyId)> {
        let file = lower.file;
        // Every value lowers before any projection (`header-formed`).
        let mut values = Vec::new();
        for arg in self.path_args(file, path) {
            let Kind::Constraint {
                target,
                eq: Some(ty),
                ..
            } = self.k.files[file as usize].ast.node(arg).kind
            else {
                continue;
            };
            if let Some(value) = self.lower(lower, ty).ok().and_then(|v| v.as_canon()) {
                values.push((target, value));
            }
        }
        let mut out = Vec::new();
        for (target, value) in values {
            let Some((decl, app)) = self.constraint_target(file, target, tref) else {
                continue;
            };
            let Ok(app) = self.constraint_family(lower, target, decl, app) else {
                continue;
            };
            let proj = self.out.types.intern(TyKind::Projection {
                def: decl,
                owner: app.def,
                args: app.args,
                targs: app.targs,
            });
            out.push((proj, value));
        }
        out
    }

    /// The supertrait applications of `tref`, transitively, each once:
    /// its trait's `Self` bounds lowered in the trait's frame (they may
    /// not be recorded yet) under `tref`'s arguments.
    pub(super) fn super_apps(&mut self, tref: TraitRef) -> Vec<TraitRef> {
        self.super_apps_naming(tref, None)
    }

    /// [`Cx::super_apps`], of the supertraits that declare associated type
    /// `name` (written in a unit) or have one that does: no other is
    /// lowered, since its arguments may be what looks `name` up (`trait S:
    /// R + C<Self::O>` for `R`'s `O`; rustc's `SelfTraitThatDefines`).
    fn super_apps_naming(&mut self, tref: TraitRef, name: Option<(u32, NodeId)>) -> Vec<TraitRef> {
        let names = |cx: &Self, t: u32| {
            name.is_none_or(|(file, at)| {
                cx.assoc_named(t, file, at).is_some() || cx.inherited_assoc(t, file, at).is_some()
            })
        };
        let mut out = vec![tref];
        let mut at = 0;
        while at < out.len() && out.len() < 256 {
            let r = out[at];
            at += 1;
            // A stated library trait's supertrait (`IndexMut:
            // Index<Rhs>`) has no syntax.
            if let Some(index) = self.library_super(r) {
                if !out.contains(&index) {
                    out.push(index);
                }
                continue;
            }
            if self.cmp_bit(r.def).is_some() {
                for s in self.cmp_supers(r) {
                    if !out.contains(&s) {
                        out.push(s);
                    }
                }
                continue;
            }
            let Some(&t) = self.out.traits.of_def.get(&r.def) else {
                continue;
            };
            // An imported trait's supertraits are its metadata predicates
            // (a client's `F: Fn(A) -> R` reaches `FnOnce`).
            if self.k.defs[r.def as usize].file == crate::names::NONE
                && self.k.imported.contains(r.def)
            {
                let targs: Vec<TyId> = self.out.types.list(r.targs).to_vec();
                let regions: Vec<Region> = self
                    .out
                    .types
                    .list(r.args)
                    .iter()
                    .map(|&x| Region::from_raw(x))
                    .collect();
                let (a, b) = self
                    .out
                    .traits
                    .supers
                    .get(&r.def)
                    .copied()
                    .unwrap_or((0, 0));
                for p in a..b {
                    let s = self.out.traits.preds[p as usize].tref;
                    let goal = self.instantiate_pred(s, &targs, Some(&regions));
                    let args: Vec<u32> = self
                        .instantiate_regions(s.args, Some(&regions))
                        .iter()
                        .map(|r| r.raw())
                        .collect();
                    let new = TraitRef {
                        def: s.def,
                        args: self.out.types.intern_list(&args),
                        targs: self.out.types.intern_list(&goal),
                    };
                    if !out.contains(&new) {
                        out.push(new);
                    }
                }
                continue;
            }
            let (self_def, term) = (
                self.out.traits.decls[t as usize].self_def,
                self.out.traits.decls[t as usize].self_term,
            );
            // A header written before the trait may name its supertraits.
            self.declare_trait_header(r.def);
            let Some(lifetimes) = self.impl_frames.get(&self_def).map(|f| f.lifetimes.clone())
            else {
                continue;
            };
            let targs: Vec<TyId> = self.out.types.list(r.targs).to_vec();
            let regions: Vec<Region> = self
                .out
                .types
                .list(r.args)
                .iter()
                .map(|&x| Region::from_raw(x))
                .collect();
            for (bfile, bound) in self.self_bounds(r.def) {
                let Some(super_def) =
                    (self.user_trait_of(bfile, bound)).filter(|&t| names(self, t))
                else {
                    continue;
                };
                let Kind::Bound { value, .. } = self.k.files[bfile as usize].ast.node(bound).kind
                else {
                    continue;
                };
                let mut nodes = Vec::new();
                let lowered = {
                    let mut lower = Lower::new(bfile, Mode::Signature, None, &mut nodes);
                    lower.declare(lifetimes.clone());
                    self.trait_ref(&mut lower, value, super_def, T::canon(term))
                };
                let Ok(s) = lowered else {
                    continue;
                };
                let goal = self.instantiate_pred(s, &targs, Some(&regions));
                let args: Vec<u32> = self
                    .instantiate_regions(s.args, Some(&regions))
                    .iter()
                    .map(|r| r.raw())
                    .collect();
                let new = TraitRef {
                    def: s.def,
                    args: self.out.types.intern_list(&args),
                    targs: self.out.types.intern_list(&goal),
                };
                if !out.contains(&new) {
                    out.push(new);
                }
            }
        }
        out
    }

    /// The associated type declaration a constraint names (`target`)
    /// and the application that declares it: `tref`'s trait or the first
    /// of its supertraits that declares the name.
    pub(super) fn constraint_target(
        &mut self,
        file: u32,
        target: NodeId,
        tref: TraitRef,
    ) -> Option<(u32, TraitRef)> {
        let (name, _) = self.constraint_member(file, target)?;
        if let Some(decl) = self.assoc_named(tref.def, file, name) {
            return Some((decl, tref));
        }
        let closed = self.super_apps_naming(tref, Some((file, name)));
        closed
            .into_iter()
            .skip(1)
            .find_map(|app| self.assoc_named(app.def, file, name).map(|d| (d, app)))
    }
}
