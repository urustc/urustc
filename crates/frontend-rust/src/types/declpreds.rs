//! Declared predicates: the trait predicates an item writes must be
//! well-formed where it declares them.
//!
//! Per item, in definition order:
//! - two predicates of one trait whose arguments agree up to regions
//!   but differ in them are ambiguous assumptions;
//! - a closed predicate (no parameter, no named lifetime) must hold by
//!   impls alone (no trivial bounds);
//! - each predicate's trait arguments must meet the trait's
//!   requirements: its parameters' Copy/Clone and Sized bounds and its
//!   predicates on them, in the item's environment;
//! - a trait impl must meet all of its trait's requirements, its
//!   supertraits (user and built-in) included, in the impl's environment.
//!
//! Proofs use [`super::declproof`]'s prover; their scratch interning
//! rolls back.

use super::adt::{CLONE, COPY};
use super::declregions::{ARGUMENT_LIFETIME, IMPL_LIFETIME, RNode};
use super::elab::{Lower, Mode};
use super::generics::{Builtin, SIZED_BOUND};
use super::semantic::{Bound, Pred};
use super::traits::{TraitPred, TraitRef};
use super::ty::{Region, TyId, TyKind};
use super::{Cx, Predicate, Subject, TResult};
use crate::names::{DefKind, FxMap, Ns, node_key};
use crate::syntax::{ItemKind, Kind, NodeId};

/// Written types with their sites, and the ranges of them under a binder.
type WrittenTypes<'a> = (
    &'a [(NodeId, Site)],
    &'a [(usize, usize, crate::syntax::ListId)],
);

/// An item's normalized assumptions, those as written if they differ, and the
/// ranges of its written types that need the normalized ones.
type ClauseEnv<'a> = (&'a [TraitRef], Option<&'a [TraitRef]>, &'a [(usize, usize)]);

/// A defaulted parameter's index, a trait, its goal and the predicate's index.
type DefaultGoal = (usize, u32, Vec<TyId>, usize);

const AMBIGUOUS: &str = "ambiguous trait assumptions in declaration";
pub(super) const CLOSED: &str = "closed trait bounds require an implementation proof";
pub(super) const ARGUMENT: &str = "trait argument does not satisfy its declaration requirements";
const IMPL_REQUIREMENTS: &str = "trait implementation does not satisfy the trait's requirements";
const ARGUMENT_WF: &str = "trait argument must be well-formed";

/// Where a written projection's failed trait application is reported.
#[derive(Clone, Copy)]
enum Site {
    /// At the where-clause subject that writes it.
    Subject,
    /// At the projection itself.
    Projection,
    /// At a bound or constraint, as a validated bound.
    At(NodeId),
    /// A path whose alias target or omitted arguments' defaults write
    /// projections, at its clause's bound path or subject.
    Applied(NodeId),
}

impl Cx<'_> {
    /// The built-in supertraits of trait `def` (its bound list's and its
    /// `where Self:` clauses'), through its user supertraits, as
    /// [`COPY`], [`CLONE`], [`SIZED_BOUND`] and comparison trait
    /// ([`super::adt::CMP_TRAITS`]) bits.
    pub(super) fn builtin_supers(&self, def: u32) -> u8 {
        if let Some(&flags) = self.proofs.supers.borrow().get(&def) {
            return flags;
        }
        // Post-order over the supertrait graph, each trait once (a cycle,
        // rejected later, contributes nothing).
        let mut open: FxMap<u32, ()> = FxMap::default();
        let mut stack: Vec<(u32, bool)> = vec![(def, false)];
        while let Some((t, done)) = stack.pop() {
            if self.proofs.supers.borrow().contains_key(&t) {
                continue;
            }
            let bounds = self.self_bounds(t);
            if !done {
                if open.insert(t, ()).is_some() {
                    continue;
                }
                stack.push((t, true));
                for &(file, bound) in &bounds {
                    if let Ok(None) = self.builtin_bound(file, bound)
                        && let Some(u) = self.user_trait_of(file, bound)
                        && !open.contains_key(&u)
                    {
                        stack.push((u, false));
                    }
                }
                continue;
            }
            let mut flags = 0;
            for (file, bound) in bounds {
                flags |= match self.builtin_bound(file, bound) {
                    Ok(Some(Builtin::Copy)) => COPY | CLONE,
                    Ok(Some(Builtin::Clone)) => CLONE,
                    Ok(Some(Builtin::Sized)) => SIZED_BOUND,
                    _ => match self.user_trait_of(file, bound) {
                        // A source core's `sized` language item sizes
                        // `Self` (`trait CheckedCastFromInt<T>: Sized`
                        // returns `Option<Self>`).
                        Some(u)
                            if self.k.no_core
                                && matches!(
                                    self.item_lang(u),
                                    Some(super::traits::Lang::Sized)
                                ) =>
                        {
                            SIZED_BOUND
                        }
                        Some(u) => self.proofs.supers.borrow().get(&u).copied().unwrap_or(0),
                        None => self.cmp_bound(file, bound).ok().flatten().unwrap_or(0),
                    },
                };
            }
            self.proofs.supers.borrow_mut().insert(t, flags);
        }
        self.proofs.supers.borrow().get(&def).copied().unwrap_or(0)
    }

    /// The built-in bits a bound of user trait `def` gives its subject:
    /// its built-in supertraits ([`Self::builtin_supers`]) and, in a
    /// source core, the `copy`/`clone` language traits it is or reaches
    /// through its supertraits (`T: Copy`, `trait Tr: Copy`, `type I:
    /// Copy` copy `cp*`, `assoc.py` `e14`-`e22`).
    pub(super) fn builtin_implied(&self, def: u32) -> u8 {
        let supers = self.builtin_supers(def);
        // An imported core's are its roles: a client's parameters ask
        // before its imported declarations are stated.
        let traits = &self.out.traits;
        let role = |name| (self.k.imported).source_role(crate::metadata::LANG_ROLE, name);
        let copy = (traits.lang_trait(super::traits::Lang::Copy)).or_else(|| role("copy"));
        let clone = (traits.lang_trait(super::traits::Lang::Clone)).or_else(|| role("clone"));
        if copy.is_none() && clone.is_none() && self.k.imported.is_empty() {
            return supers;
        }
        if let Some(&bits) = self.proofs.lang_supers.borrow().get(&def) {
            return supers | bits;
        }
        let mut bits = 0;
        let mut seen: FxMap<u32, ()> = FxMap::default();
        let mut stack = vec![def];
        while let Some(t) = stack.pop() {
            if seen.insert(t, ()).is_some() {
                continue;
            }
            if Some(t) == copy {
                bits |= COPY | CLONE;
            } else if Some(t) == clone {
                bits |= CLONE;
            }
            // What an imported trait's built-in supertraits give its
            // `Self` (`trait Default: Sized`).
            if let Some((_, crate::metadata::Decl::Trait { params, .. })) = self.k.imported.decl(t)
                && let Some(own) = params.first()
            {
                bits |= own.bits & (COPY | CLONE | super::adt::CMP_TRAITS);
                bits |= if own.sized { SIZED_BOUND } else { 0 };
            }
            stack.extend(self.self_supertraits(t).iter().copied());
        }
        self.proofs.lang_supers.borrow_mut().insert(def, bits);
        supers | bits
    }

    /// The bounds trait `def` places on its `Self`: its bound list, then
    /// its `where Self:` clauses.
    pub(super) fn self_bounds(&self, def: u32) -> Vec<(u32, NodeId)> {
        // A builtin auto trait has none.
        if self.k.defs[def as usize].file == crate::names::NONE {
            return Vec::new();
        }
        let (file, _, item) = self.item_of(def);
        let ItemKind::Trait { bounds, .. } = item.kind else {
            return Vec::new();
        };
        let ast = &self.k.files[file as usize].ast;
        let mut out: Vec<(u32, NodeId)> = ast
            .list(bounds)
            .iter()
            .map(|&b| (file, NodeId::from_index(b)))
            .collect();
        for &raw in ast.list(item.where_clause) {
            let Kind::Where {
                subject, bounds, ..
            } = ast.node(NodeId::from_index(raw)).kind
            else {
                continue;
            };
            let names_self = self
                .reference(file, subject, Ns::Type)
                .is_some_and(|d| self.k.defs[d as usize].kind == DefKind::SelfType);
            if names_self {
                out.extend(
                    ast.list(bounds)
                        .iter()
                        .map(|&b| (file, NodeId::from_index(b))),
                );
            }
        }
        out
    }

    /// The first and last node of trait `def`'s bound list (`trait F: A +
    /// Sized`), whose bounds its predicates group apart from its clauses'.
    pub(super) fn bound_list_span(&self, def: u32) -> std::ops::Range<u32> {
        let none = 0..0;
        if self.k.defs[def as usize].file == crate::names::NONE {
            return none;
        }
        let (file, _, item) = self.item_of(def);
        let ItemKind::Trait { bounds, .. } = item.kind else {
            return none;
        };
        match *self.k.files[file as usize].ast.list(bounds) {
            [] => none,
            [first, .., last] | [first @ last] => first..last + 1,
        }
    }

    /// Orders trait `def`'s predicates: its bound list's built-in bounds
    /// follow its traits, between its parameters' bounds and its clauses;
    /// the crate view has them before all of these and its traits after.
    pub(super) fn order_trait_preds(&self, def: u32, preds: &mut [Pred]) {
        let list = self.bound_list_span(def);
        let grouped = self.quantifiers;
        preds.sort_by_key(|p| match (list.contains(&p.source.1), p.bound) {
            (true, Bound::Trait(_)) if grouped => 1,
            (true, Bound::Trait(_)) => 4,
            (true, _) if grouped => 2,
            (true, _) => 0,
            (false, _) if !list.is_empty() && p.source.1 >= list.end => 3,
            (false, _) => u8::from(!grouped),
        });
    }

    /// The user traits trait `def`'s `Self` bounds name
    /// ([`Self::self_bounds`]), memoized: a `Self::X` shorthand walks its
    /// trait's supertraits once per use, and rescanning every
    /// where-clause each time was quadratic in a trait's clauses (4000
    /// `for<'a> Self::Item: Bk<'a>` clauses: 68% of the time in
    /// `self_bounds`).
    pub(super) fn self_supertraits(&self, def: u32) -> std::rc::Rc<[u32]> {
        if let Some(found) = self.proofs.self_supers.borrow().get(&def) {
            return found.clone();
        }
        // An imported trait's are its recorded supertrait predicates'
        // (`written-associated-result`: `T::Item` of `T: base::Fused` for
        // `trait Fused: Read`).
        let traits = &self.out.traits;
        let recorded = traits.supers.get(&def).copied();
        let found: std::rc::Rc<[u32]> = match (recorded, self.k.imported.contains(def)) {
            (Some((a, b)), true) => (a..b).map(|p| traits.preds[p as usize].tref.def).collect(),
            // One not stated yet: as its metadata names them.
            (None, true) => match self.k.imported.decl(def) {
                Some((c, crate::metadata::Decl::Trait { supers, .. })) => supers
                    .iter()
                    .map(|p| self.k.imported.def_in(c, p.krate, p.ordinal))
                    .collect(),
                _ => std::rc::Rc::from([]),
            },
            (_, false) => self
                .self_bounds(def)
                .into_iter()
                .filter_map(|(f, b)| self.user_trait_of(f, b))
                .collect(),
        };
        self.proofs
            .self_supers
            .borrow_mut()
            .insert(def, found.clone());
        found
    }

    /// Checks the projections written in `owner`'s where-clause subjects
    /// (`where <U as C>::Out: Copy`): each one's trait application must
    /// hold under the owner's assumptions as they are written, since the
    /// clauses are normalized under those (`U: B<<T as A>::Out>` is no
    /// `U: B<u8>` there, `independent-assumptions/missing`). Those that
    /// only a lifetime bounds are normalized last, under the normalized
    /// assumptions. A failure is reported at the clause's subject
    /// (`header-demand/where-missing-premise`). The check's scratch types
    /// roll back with the owner's.
    pub(super) fn check_where_projections(&mut self, owner: u32) -> TResult<()> {
        let d = self.k.defs[owner as usize];
        // A library declaration's stated bounds are well formed.
        if d.file == crate::names::NONE {
            return Ok(());
        }
        // An associated type declaration's bounds are its trait's
        // clauses (`type Out: B<Out = <T as B>::Out>`).
        let decl_of = self
            .out
            .traits
            .assoc_of
            .get(&owner)
            .map(|&t| self.out.traits.decls[t as usize].def);
        if decl_of.is_none()
            && !matches!(
                d.kind,
                DefKind::Function
                    | DefKind::Struct
                    | DefKind::Enum
                    | DefKind::Trait
                    | DefKind::TraitAlias
                    | DefKind::SelfType
            )
        {
            return Ok(());
        }
        let ast = &self.k.files[d.file as usize].ast;
        let Kind::Item(id) = ast.node(NodeId::from_index(d.node)).kind else {
            return Ok(());
        };
        let (file, item) = (d.file, *ast.item(id));
        let is_trait = self.out.traits.of_def.contains_key(&owner);
        let mut written: Vec<(NodeId, Site)> = Vec::new();
        // Bounds whose omitted arguments may default to projections:
        // `(bound path, subject: a parameter term or a where subject)`.
        let mut defaulted: Vec<(NodeId, NodeId, Option<TyId>)> = Vec::new();
        // The `written` ranges of quantified clauses, with their binders
        // (`for<'q> <T as A<'q>>::O: 'q` needs `for<'q> T: A<'q>`).
        let mut quantified: Vec<(usize, usize, crate::syntax::ListId)> = Vec::new();
        // The `written` ranges of clauses with lifetime bounds only.
        let mut outlives: Vec<(usize, usize)> = Vec::new();
        let mut at_subject: Vec<(NodeId, NodeId)> = Vec::new();
        for &raw in ast.list(item.where_clause) {
            let Kind::Where {
                has_binder,
                binders,
                subject,
                bounds,
            } = ast.node(NodeId::from_index(raw)).kind
            else {
                continue;
            };
            if self.is_lifetime(file, subject) || (has_binder && !self.quantifiers) {
                continue;
            }
            let from = written.len();
            self.applied_roots(file, subject, subject, &mut written);
            let first = ast.list(bounds).first().map(|&b| NodeId::from_index(b));
            let projected = self.mentions_projection(file, subject);
            if projected {
                // A trait's clause is validated at its bound.
                written.push(match (is_trait, first) {
                    (true, Some(b)) => (subject, Site::At(b)),
                    _ => (subject, Site::Subject),
                });
            }
            let start = written.len();
            for &b in ast.list(bounds) {
                self.quantified_roots(file, NodeId::from_index(b), &mut written, &mut quantified);
                if !has_binder {
                    defaulted.push((NodeId::from_index(b), subject, None));
                }
            }
            if has_binder && written.len() > from {
                quantified.push((from, written.len(), binders));
            }
            let mut bounds = ast.list(bounds).iter();
            if bounds.all(|&b| self.lifetime_bound(file, NodeId::from_index(b))) {
                outlives.push((from, written.len()));
            }
            // A projected subject's clause is reported at its subject.
            if projected && !is_trait {
                at_subject.extend(written[start..].iter().map(|&(root, _)| (root, subject)));
            }
        }
        if decl_of.is_none() {
            for (term, b) in self.param_bound_nodes(file, &item) {
                self.quantified_roots(file, b, &mut written, &mut quantified);
                defaulted.push((b, b, Some(term)));
            }
        }
        if let (Some(_), ItemKind::TypeAlias { bounds, .. }) = (decl_of, item.kind) {
            for &b in ast.list(bounds) {
                self.projection_roots(file, NodeId::from_index(b), &mut written);
            }
        }
        defaulted.retain(|&(b, ..)| self.defaults_project(file, b));
        // A constraint's family application is a written projection,
        // checked first.
        if decl_of.is_none() {
            self.family_constraints_hold(owner, file, &item)?;
        }
        if written.is_empty() && defaulted.is_empty() {
            return Ok(());
        }
        // A family's clauses assume its own (`type P<X> where X: Size,
        // X::Pl: Mk`) and name its lifetimes after its trait's.
        let scope = decl_of.unwrap_or(owner);
        let (_, _, scope_item) = self.item_of(scope);
        let frame = match (decl_of, self.out.traits.families.get(&owner)) {
            (Some(_), Some(f)) => Some(f.frame.clone()),
            _ => None,
        };
        let prover = frame.as_ref().map_or(scope, |_| owner);
        let lifetimes =
            frame.unwrap_or_else(|| self.family_scope_lifetimes(scope, file, &scope_item));
        let mut env = self.assumptions(prover);
        let mut unnormalized = self.unnormalized_assumptions(prover);
        // A trait's clauses assume its `Self` implements it.
        if let Some(&t) = self.out.traits.of_def.get(&scope) {
            let lifetimes = self.out.traits.decls[t as usize].lifetimes;
            let regions: Vec<u32> = (0..lifetimes).map(|i| Region::bound(0, i).raw()).collect();
            let terms: Vec<TyId> = self.params_of(scope).iter().map(|p| p.term).collect();
            let own = TraitRef {
                def: scope,
                args: self.out.types.intern_list(&regions),
                targs: self.out.types.intern_list(&terms),
            };
            env.push(own);
            unnormalized.iter_mut().for_each(|env| env.push(own));
        }
        // Lifetime requirements are not this check's, but for the
        // families a bound's arguments, a constraint's value or an
        // associated type's bound applies: their outlives clauses, at the
        // projection (rustc's well-formedness of the clause;
        // `required/forward-declared` with `type X<'a> where Self:
        // 'static`).
        let needs = self.proofs.needs.take();
        let checked = self
            .where_projections_hold(
                (prover, file),
                (&written, &quantified),
                &lifetimes,
                (&env, unnormalized.as_deref(), &outlives),
            )
            .and_then(|()| self.bound_defaults_hold((prover, file), &defaulted, &lifetimes, &env));
        self.proofs.needs = needs;
        // (A quantified clause's are lowered under its binder only.)
        let values: Vec<(NodeId, NodeId)> = written
            .iter()
            .enumerate()
            .filter(|&(i, _)| !quantified.iter().any(|q| (q.0..q.1).contains(&i)))
            .map(|(_, w)| w)
            .filter(|&&(root, at)| match at {
                Site::Projection => true,
                Site::At(n) => self.bound_root_checked(owner, n, root),
                Site::Subject | Site::Applied(_) => false,
            })
            .map(|&(root, _)| {
                (
                    root,
                    at_subject
                        .iter()
                        .find(|&&(r, _)| r == root)
                        .map_or(root, |&(_, s)| s),
                )
            })
            .collect();
        if checked.is_ok() && !values.is_empty() {
            self.value_family_needs(file, &values, &lifetimes);
        }
        checked
    }

    /// Owners with a where-clause subject naming a projection, which no
    /// trait predicate may make [`Cx::check_trait_uses`] owners (`where
    /// <T as A>::O: 'static`, `for<'q> <T as A<'q>>::O: Copy`).
    pub(super) fn projection_clause_owners(&self, out: &mut Vec<u32>) {
        for &def in self.out.generics.keys() {
            let d = self.k.defs[def as usize];
            // Library items are no source file's.
            let Some(source) = self.k.files.get(d.file as usize) else {
                continue;
            };
            let ast = &source.ast;
            let Kind::Item(id) = ast.node(NodeId::from_index(d.node)).kind else {
                continue;
            };
            let named = ast.list(ast.item(id).where_clause).iter().any(|&raw| {
                match ast.node(NodeId::from_index(raw)).kind {
                    Kind::Where { subject, .. } => {
                        !self.is_lifetime(d.file, subject)
                            && self.mentions_projection(d.file, subject)
                    }
                    _ => false,
                }
            });
            if named || !self.clause_subjects(d.file, ast.item(id)).is_empty() {
                out.push(def);
            }
        }
    }

    /// The where-clause subjects of `item` a built-in trait or a lifetime
    /// bounds (`where W<T>: Copy`, `W<T>: 'a`), no trait predicate's,
    /// with the first such bound; a bare parameter or a quantified clause
    /// aside.
    fn clause_subjects(&self, file: u32, item: &crate::syntax::Item) -> Vec<(NodeId, NodeId)> {
        let ast = &self.k.files[file as usize].ast;
        let mut out = Vec::new();
        for &raw in ast.list(item.where_clause) {
            let Kind::Where {
                has_binder: false,
                subject,
                bounds,
                ..
            } = ast.node(NodeId::from_index(raw)).kind
            else {
                continue;
            };
            let bare = self
                .reference(file, subject, Ns::Type)
                .is_some_and(|d| self.k.defs[d as usize].kind == DefKind::Generic);
            if bare || self.is_lifetime(file, subject) {
                continue;
            }
            let bounds = ast.list(bounds).iter().map(|&b| NodeId::from_index(b));
            let mut built_in = bounds.filter(|&b| self.user_trait_of(file, b).is_none());
            out.extend(built_in.next().map(|b| (subject, b)));
        }
        out
    }

    /// Checks the aggregate uses in `owner`'s where-clause subjects no
    /// trait predicate states ([`Self::clause_subjects`]; the others are
    /// [`Self::bound_nominals`]'s).
    pub(super) fn check_clause_subjects(&mut self, owner: u32) -> TResult<()> {
        let d = self.k.defs[owner as usize];
        let Some(source) = self.k.files.get(d.file as usize) else {
            return Ok(());
        };
        let Kind::Item(id) = source.ast.node(NodeId::from_index(d.node)).kind else {
            return Ok(());
        };
        let item = *source.ast.item(id);
        let sites = self.clause_subjects(d.file, &item);
        if sites.is_empty() {
            return Ok(());
        }
        let lifetimes = self.owner_lifetimes(owner, d.file, &item);
        for (subject, bound) in sites {
            let mut nodes = Vec::new();
            let mut lower = Lower::new(d.file, Mode::Signature, None, &mut nodes);
            lower.declare(lifetimes.clone());
            lower.nominal = Some(Vec::new());
            if self.lower(&mut lower, subject).is_err() {
                continue;
            }
            let mut uses = lower.nominal.take().unwrap_or_default();
            uses.retain(|u| u.projection == crate::names::NONE);
            self.owner_uses_hold(owner, d.file, bound, &uses)?;
        }
        Ok(())
    }

    /// [`Cx::param_bound_nodes`] for the family checks.
    pub(super) fn param_bound_nodes_of(
        &self,
        file: u32,
        item: &crate::syntax::Item,
    ) -> Vec<(TyId, NodeId)> {
        self.param_bound_nodes(file, item)
    }

    /// [`Cx::meets_builtin`] of a use in item `owner`, whose own
    /// where-clauses may bound parameters it does not declare: a trait
    /// method's `-> Self::Out<Self> where Self: Sized`.
    pub(super) fn meets_builtin_of(&mut self, owner: u32, ty: TyId, flags: u8) -> bool {
        if self.meets_builtin(ty, flags) {
            return true;
        }
        if !self.out.types.has_params(ty) || !self.is_item_def(owner) {
            return false;
        }
        let outer = self.out.records.enter_within(owner);
        let met = self.meets_builtin_in(owner, ty, flags);
        self.out.records.reenter(outer);
        met
    }

    /// The trait bounds of `item`'s type parameters, with each
    /// parameter's term.
    fn param_bound_nodes(&self, file: u32, item: &crate::syntax::Item) -> Vec<(TyId, NodeId)> {
        let source = &self.k.files[file as usize];
        let ast = &source.ast;
        let mut out = Vec::new();
        for &raw in ast.list(item.generics) {
            let Some(node) =
                crate::names::walk::active(ast, &source.configured, NodeId::from_index(raw))
            else {
                continue;
            };
            let Kind::Generic(id) = ast.node(node).kind else {
                continue;
            };
            let Some(&term) = self
                .def_at
                .get(&node_key(file, node.index()))
                .and_then(|p| self.out.param_terms.get(p))
            else {
                continue;
            };
            for &b in ast.list(ast.generic(id).bounds) {
                out.push((term, NodeId::from_index(b)));
            }
        }
        out
    }

    /// Whether user-trait bound `bound` omits an argument whose default
    /// writes a projection.
    fn defaults_project(&mut self, file: u32, bound: NodeId) -> bool {
        let Some(trait_def) = self.user_trait_of(file, bound) else {
            return false;
        };
        let Kind::Bound { value, .. } = self.k.files[file as usize].ast.node(bound).kind else {
            return false;
        };
        let written = self
            .path_args(file, value)
            .iter()
            .filter(|&&a| !self.is_lifetime(file, a))
            .count();
        let params: Vec<super::generics::ParamDecl> = self.params_of(trait_def).to_vec();
        params.iter().skip(1 + written).any(|p| {
            p.default != crate::names::NONE
                && self
                    .param_default(trait_def, p)
                    .is_ok_and(|t| self.out.types.has_projections(t))
        })
    }

    /// [`Cx::check_where_projections`] of the defaults bounds `defaulted`
    /// apply: each default's projections are validated at the bound's
    /// path (`self-defaults/bound-missing`).
    fn bound_defaults_hold(
        &mut self,
        (owner, file): (u32, u32),
        defaulted: &[(NodeId, NodeId, Option<TyId>)],
        lifetimes: &[(u32, u32)],
        env: &[TraitRef],
    ) -> TResult<()> {
        for &(bound, subject, term) in defaulted {
            let (Some(trait_def), Kind::Bound { value, .. }) = (
                self.user_trait_of(file, bound),
                self.k.files[file as usize].ast.node(bound).kind,
            ) else {
                continue;
            };
            let mut nodes = Vec::new();
            let uses = {
                let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
                lower.declare(lifetimes.to_vec());
                let subject = match term {
                    Some(t) => Ok(super::infer::T::canon(t)),
                    None => self.lower(&mut lower, subject),
                };
                lower.nominal = Some(Vec::new());
                match subject.and_then(|t| self.trait_ref(&mut lower, value, trait_def, t)) {
                    Ok(_) => lower.nominal.take().unwrap_or_default(),
                    Err(_) => continue,
                }
            };
            for u in uses.iter().filter(|u| u.projection == value.index()) {
                if !self.projection_use_holds(owner, env, file, value, u)? {
                    return Err(self.error(file, value, super::declproof::PROJECTION_VALIDATED));
                }
            }
        }
        Ok(())
    }

    /// [`Cx::check_where_projections`] of the `written` types, their
    /// lifetimes `lifetimes`, under the clauses' assumptions as they are
    /// written, given if they are not `normal` ones; those in a range of
    /// `outlives` and declared bounds hold under `normal`. Those in a
    /// `quantified` range are lowered under its clause's binder. The types a projection
    /// applies its trait to are well formed too: `<&'b L as R>::Item`
    /// needs `L: 'b`, but for a lifetime its clause's binder binds
    /// (`projection-formation`).
    fn where_projections_hold(
        &mut self,
        (owner, file): (u32, u32),
        (written, quantified): WrittenTypes<'_>,
        lifetimes: &[(u32, u32)],
        (normal, unnormalized, outlives): ClauseEnv<'_>,
    ) -> TResult<()> {
        // Each written type's innermost binder: a bound's own is listed
        // before its clause's.
        let mut binders = Vec::new();
        if !quantified.is_empty() {
            binders.resize(written.len(), None);
            for &(from, to, own) in quantified.iter().rev() {
                binders[from..to].fill(Some(own));
            }
        }
        let mut assumed = None;
        for (i, &(subject, at)) in written.iter().enumerate() {
            let own = binders.get(i).copied().flatten();
            let binder = own.map(|own| self.binder_lifetimes(file, own));
            let mut nodes = Vec::new();
            let mut uses = {
                let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
                lower.declare(lifetimes.to_vec());
                if let Some(own) = &binder {
                    lower.quantifier = Some((own.clone(), lower.frame_depth()));
                }
                lower.nominal = Some(Vec::new());
                match self.lower(&mut lower, subject) {
                    Ok(_) => lower.nominal.take().unwrap_or_default(),
                    // A built-in clause's subject is lowered first here
                    // (`inherited-ambiguous`).
                    Err(e) if e.message == super::assoc::AMBIGUOUS => return Err(e),
                    Err(_) => continue,
                }
            };
            let settled = matches!(at, Site::Projection)
                || outlives.iter().any(|&(from, to)| (from..to).contains(&i));
            let clauses = unnormalized.filter(|_| !settled);
            let env = clauses.unwrap_or(normal);
            let applied = matches!(at, Site::Applied(_)).then_some(subject.index());
            for u in uses.iter_mut().filter(|u| {
                u.projection != crate::names::NONE && applied.is_none_or(|n| u.projection == n)
            }) {
                let written = clauses.map(|env| {
                    let of = u.targs.iter().map(|&t| self.normalize_keeping(t, env));
                    let normal = of.collect();
                    std::mem::replace(&mut u.targs, normal)
                });
                let holds = self.projection_use_holds(owner, env, file, subject, u)?;
                if let Some(written) = written {
                    u.targs = written;
                }
                if !holds {
                    let (node, message) = match at {
                        Site::Subject => (subject, super::declproof::PROJECTION_IMPL),
                        Site::Projection => (
                            NodeId::from_index(u.projection),
                            super::declproof::PROJECTION_IMPL,
                        ),
                        Site::At(node) => match self.k.files[file as usize].ast.node(node).kind {
                            Kind::Bound { value, .. } if binder.is_some() => {
                                (value, super::declproof::PROJECTION_IMPL)
                            }
                            _ => (node, super::declproof::PROJECTION_VALIDATED),
                        },
                        Site::Applied(node) => (node, super::declproof::PROJECTION_IMPL),
                    };
                    return Err(self.error(file, node, message));
                }
                let mut needs = Vec::new();
                for &t in &u.targs {
                    self.wf_pairs(t, 0, &mut needs);
                }
                // (Its clause's binder asks nothing of its own lifetimes.)
                let local = |n: super::declregions::RNode| matches!(n, super::declregions::RNode::Region(r) if super::quantified::is_local(r));
                needs.retain(|&(long, short)| !local(long) && !local(short));
                if needs.is_empty() {
                    continue;
                }
                if assumed.is_none() {
                    assumed = Some(self.inferring_env(owner));
                }
                let env = assumed.as_mut().expect("made above");
                if !self.pairs_hold_in(env, owner, &needs) {
                    let node = NodeId::from_index(u.projection);
                    return Err(self.error(file, node, super::assoc::LIFETIME));
                }
            }
        }
        Ok(())
    }

    /// [`Self::bound_roots`] of `bound`, a range of `quantified` when it
    /// declares a binder of its own (`F: for<'a> Consume<Mut<'a, T>>`,
    /// `projected-views/extra-bound`).
    fn quantified_roots(
        &self,
        file: u32,
        bound: NodeId,
        written: &mut Vec<(NodeId, Site)>,
        quantified: &mut Vec<(usize, usize, crate::syntax::ListId)>,
    ) {
        let from = written.len();
        self.bound_roots(file, bound, written);
        if let Kind::Bound {
            has_binder: true,
            binders,
            ..
        } = self.k.files[file as usize].ast.node(bound).kind
            && written.len() > from
        {
            quantified.push((from, written.len(), binders));
        }
    }

    /// The outermost projection types written in bound `bound`, each
    /// validated at its nearest enclosing bound or constraint (`B<<T::Out
    /// as C>::N>`, `Out = <T as B>::Out`).
    fn bound_roots(&self, file: u32, bound: NodeId, out: &mut Vec<(NodeId, Site)>) {
        let ast = &self.k.files[file as usize].ast;
        if let Kind::Bound { value, .. } = ast.node(bound).kind {
            for a in self.path_args(file, value) {
                self.applied_roots(file, a, value, out);
            }
        }
        let mut stack = vec![(bound, bound)];
        let mut kids = Vec::new();
        while let Some((n, site)) = stack.pop() {
            let site = match ast.node(n).kind {
                Kind::Bound { .. } | Kind::Constraint { .. } => n,
                _ => site,
            };
            let root = match ast.node(n).kind {
                Kind::Qualified { .. } => true,
                Kind::Path { .. } => {
                    let key = node_key(file, n.index());
                    self.param_paths.contains_key(&key) || self.self_paths.contains_key(&key)
                }
                _ => false,
            };
            if root {
                out.push((n, Site::At(site)));
                continue;
            }
            kids.clear();
            crate::names::walk::children(ast, n, &mut kids);
            stack.extend(kids.iter().rev().map(|&k| (k, site)));
        }
    }

    /// The paths in the type syntax at `node` whose alias target or
    /// omitted arguments' defaults write projections
    /// (`projected-views`: `Consume<Mut<'b, T>>` for `type Mut<'a, T> =
    /// Row<View<&'a mut T>>`), each reported at `site`.
    fn applied_roots(&self, file: u32, node: NodeId, site: NodeId, out: &mut Vec<(NodeId, Site)>) {
        let ast = &self.k.files[file as usize].ast;
        let mut stack = vec![node];
        let mut kids = Vec::new();
        while let Some(n) = stack.pop() {
            if let Kind::Path { .. } = ast.node(n).kind
                && let Some(def) = self.reference(file, n, Ns::Type)
                && self.applies_projection(file, n, def)
            {
                out.push((n, Site::Applied(site)));
            }
            kids.clear();
            crate::names::walk::children(ast, n, &mut kids);
            stack.extend(kids.iter().rev().copied());
        }
    }

    /// Whether path `node`, naming `def`, stands for an alias's target or
    /// an omitted argument's default that writes a projection.
    fn applies_projection(&self, file: u32, node: NodeId, def: u32) -> bool {
        match self.k.defs[def as usize].kind {
            DefKind::Alias => match self.out.def_ty[def as usize] {
                crate::names::NONE | super::ALIAS_OPEN => false,
                t => self.out.types.has_projections(t),
            },
            DefKind::Struct | DefKind::Enum => {
                let params = self.params_of(def);
                if params
                    .last()
                    .is_none_or(|p| p.default == crate::names::NONE)
                {
                    return false;
                }
                let d = &self.k.defs[def as usize];
                if self.k.files.get(d.file as usize).is_none() {
                    return false;
                }
                let args = self.path_args(file, node);
                let written = args.iter().filter(|&&a| !self.is_lifetime(file, a)).count();
                params.iter().skip(written).any(|p| {
                    p.default != crate::names::NONE
                        && self.mentions_projection(d.file, NodeId::from_index(p.default))
                })
            }
            _ => false,
        }
    }

    /// The outermost projection types written in the syntax at `node`
    /// (a bound's arguments), each reported at its projection.
    fn projection_roots(&self, file: u32, node: NodeId, out: &mut Vec<(NodeId, Site)>) {
        let ast = &self.k.files[file as usize].ast;
        let mut stack = vec![node];
        let mut kids = Vec::new();
        while let Some(n) = stack.pop() {
            let root = match ast.node(n).kind {
                Kind::Qualified { .. } => true,
                Kind::Path { .. } => {
                    let key = node_key(file, n.index());
                    self.param_paths.contains_key(&key) || self.self_paths.contains_key(&key)
                }
                _ => false,
            };
            if root {
                out.push((n, Site::Projection));
                continue;
            }
            kids.clear();
            crate::names::walk::children(ast, n, &mut kids);
            stack.extend(kids.iter().rev().copied());
        }
    }

    /// Whether the type syntax at `node` writes a projection (a
    /// qualified path or a parameter's or `Self`'s shorthand).
    pub(super) fn mentions_projection(&self, file: u32, node: NodeId) -> bool {
        let ast = &self.k.files[file as usize].ast;
        let mut stack = vec![node];
        let mut kids = Vec::new();
        while let Some(n) = stack.pop() {
            match ast.node(n).kind {
                Kind::Qualified { .. } => return true,
                Kind::Path { .. } => {
                    let key = node_key(file, n.index());
                    if self.param_paths.contains_key(&key) || self.self_paths.contains_key(&key) {
                        return true;
                    }
                }
                _ => {}
            }
            kids.clear();
            crate::names::walk::children(ast, n, &mut kids);
            stack.extend(kids.iter().copied());
        }
        false
    }

    /// The lifetimes in scope in `owner`'s where clauses: its impl's or
    /// trait's frame, else its own lifetime parameters (a member's
    /// enclosing ones aside: a clause naming them is not checked).
    fn owner_lifetimes(
        &self,
        owner: u32,
        file: u32,
        item: &crate::syntax::Item,
    ) -> Vec<(u32, u32)> {
        let self_def = match self.out.traits.of_def.get(&owner) {
            Some(&t) => self.out.traits.decls[t as usize].self_def,
            None => owner,
        };
        match self.impl_frames.get(&self_def) {
            Some(frame) => frame.lifetimes.clone(),
            None => self
                .lifetime_params(file, item.generics)
                .unwrap_or_default(),
        }
    }

    /// Checks the aggregate uses in the types declared predicate `p` of
    /// `owner` applies its trait to (rustc's well-formedness of the
    /// predicate: `fn f<T: L<W<u8>>>` for `struct W<T: B>` and no `u8:
    /// B`), reported at the bound. One naming a quantified lifetime of
    /// the predicate is not checked.
    fn bound_nominals(&mut self, owner: u32, p: &TraitPred) -> TResult<()> {
        let types = &self.out.types;
        let mut found = super::elab::applications(types, types.list(p.tref.targs), 0);
        found.retain(|u| {
            use super::quantified::{has_local, is_local};
            !(u.targs.iter().any(|&t| has_local(types, t))
                || u.regions.iter().any(|&r| is_local(r)))
        });
        self.owner_uses_hold(owner, p.file, NodeId::from_index(p.node), &found)
    }

    /// Checks aggregate uses `uses` of `owner`'s clauses at `node`, under
    /// the built-in bounds a member's own clauses put on its impl's or
    /// trait's parameters (`impl<T> S<T> { fn f() where W<T>: L, T: Copy
    /// }`).
    pub(super) fn owner_uses_hold(
        &mut self,
        owner: u32,
        file: u32,
        node: NodeId,
        uses: &[super::elab::NominalUse],
    ) -> TResult<()> {
        if uses.is_empty() {
            return Ok(());
        }
        // An associated type's clauses hold under its trait's too (`trait
        // T { type A: B; type C: D<S<Self::A>>; }` for `struct S<T: B>`).
        let traits = &self.out.traits;
        let of_trait = traits.assoc_of.contains_key(&owner)
            && uses.iter().any(|u| !traits.preds_of(u.def).is_empty());
        let outer = of_trait.then(|| {
            let env = self.clause_assumptions(owner);
            self.proofs.env.replace((owner, env))
        });
        let own = self.own_param_bounds(owner);
        let saved = self.assume_param_bounds(&own);
        let mut uses = uses.iter();
        let checked = uses.try_for_each(|u| self.nominal_obligation(owner, file, node, u));
        self.restore_param_bounds(saved);
        if let Some(outer) = outer {
            self.proofs.env = outer;
        }
        // A clause's use is judged as any requirement: only a signature's
        // and a field's name the quantified bound.
        checked.map_err(|e| match e.message {
            super::declproof::NOMINAL_QUANTIFIED => super::TypeError {
                message: super::declproof::NOMINAL_TRAIT,
                ..e
            },
            _ => e,
        })
    }

    /// What `owner`'s clauses are checked under: its assumptions, and a
    /// trait's own application (`trait A: B<Self>` of `trait B<T: A>`),
    /// its associated types' too with the trait's clauses (`type I: Copy;
    /// type P: From<Self::I>` of `trait From<T: Copy>`).
    fn clause_assumptions(&mut self, mut owner: u32) -> Vec<TraitRef> {
        let traits = &self.out.traits;
        let Some(&t) = (traits.of_def.get(&owner)).or_else(|| traits.assoc_of.get(&owner)) else {
            return self.assumptions(owner);
        };
        let member = std::mem::replace(&mut owner, traits.decls[t as usize].def);
        let lifetimes = self.out.traits.decls[t as usize].lifetimes;
        let terms: Vec<u32> = self.params_of(owner).iter().map(|p| p.term).collect();
        let regions: Vec<u32> = (0..lifetimes).map(|i| Region::bound(0, i).raw()).collect();
        let own = TraitRef {
            def: owner,
            args: self.out.types.intern_list(&regions),
            targs: self.out.types.intern_list(&terms),
        };
        let mut out = self.direct_assumptions(owner);
        if member != owner {
            for clause in self.direct_assumptions(member) {
                if !out.contains(&clause) {
                    out.push(clause);
                }
            }
        }
        if !out.contains(&own) {
            out.push(own);
        }
        self.close_results(out)
    }

    /// Checks owner `owner`'s declared predicates and, for a trait impl,
    /// its trait's requirements.
    pub(super) fn check_owner_preds(&mut self, owner: u32) -> TResult<()> {
        // A stated library trait's (`IndexMut: Index`) hold.
        if self.k.defs[owner as usize].file == crate::names::NONE {
            return Ok(());
        }
        let own: Vec<TraitPred> = self.out.traits.preds_of(owner).to_vec();
        let mut seen: FxMap<(u32, TyId), (usize, TraitRef)> = FxMap::default();
        // Free regions are erased; a function pointer's bound regions
        // keep the predicates apart (`trait-binder-different-assumptions`).
        let mut memo = FxMap::default();
        let mut projected_env: Option<std::rc::Rc<Vec<TraitRef>>> = None;
        for (at, p) in own.iter().enumerate() {
            // Equalities apart in their values (lifetimes included) are
            // ambiguous only where a use demands their projection
            // ([`super::assoc::conflicting_equality`]; rustc and the
            // reference accept `T: A<Out = &'a u8>, T: A<Out = &'b u8>`
            // alone). Their trait applications are compared here.
            if self.out.traits.is_equality(p.tref.def) {
                continue;
            }
            let mut items: Vec<TyId> = self.out.types.list(p.tref.targs).to_vec();
            // Assumptions compare in normal form (rustc normalizes the
            // environment: `B<'b, <T as A>::Out>` is `B<'b, u8>` beside
            // `B<'a, u8>`, `independent-assumptions/lifetime-projected`).
            if items.iter().any(|&t| self.out.types.has_projections(t)) {
                let env = match &projected_env {
                    Some(env) => std::rc::Rc::clone(env),
                    None => {
                        let env = std::rc::Rc::new(self.assumptions(owner));
                        projected_env = Some(std::rc::Rc::clone(&env));
                        env
                    }
                };
                for t in &mut items {
                    *t = self.normalize_assuming(*t, &env);
                }
            }
            let normal = TraitRef {
                targs: self.out.types.intern_list(&items),
                ..p.tref
            };
            let normal = self.alpha_normal(normal);
            let erased: Vec<TyId> = items
                .into_iter()
                .map(|t| super::declproof::erase_outer(&mut self.out.types, t, 0, &mut memo))
                .collect();
            let key = (p.tref.def, self.out.types.tuple(&erased));
            // Equal normal forms are one assumption (`explicit`); ones
            // apart only by lifetimes are ambiguous.
            match seen.get(&key) {
                Some(&(first, first_normal)) if first_normal != normal => {
                    let q = own[first];
                    return Err(self.error(q.file, NodeId::from_index(q.node), AMBIGUOUS));
                }
                Some(_) => {}
                None => {
                    seen.insert(key, (at, normal));
                }
            }
        }
        self.check_closed_callables(owner)?;
        self.check_default_callables(owner)?;
        let is_impl = self.out.traits.impl_of.get(&owner).copied();
        if own.is_empty() && is_impl.is_none() {
            return Ok(());
        }
        self.check_default_preds(owner, &own)?;
        // A trait's and an associated type's lack the trait's own.
        let member = self.out.traits.assoc_of.contains_key(&owner);
        let of_trait = member || self.out.traits.of_def.contains_key(&owner);
        let mut env: Option<Vec<TraitRef>> = projected_env
            .filter(|_| !of_trait)
            .map(|e| std::rc::Rc::try_unwrap(e).unwrap_or_else(|e| (*e).clone()));
        for p in &own {
            let node = NodeId::from_index(p.node);
            if self.out.traits.is_equality(p.tref.def) {
                self.bound_nominals(owner, p)?;
                self.equality_needs(owner, p, &mut env);
                continue;
            }
            let goal: Vec<TyId> = self.out.types.list(p.tref.targs).to_vec();
            if goal.iter().skip(1).any(|&t| {
                let types = &self.out.types;
                !types.is_well_formed(t) && !super::quantified::has_local(types, t)
            }) {
                return Err(self.error(p.file, node, ARGUMENT_WF));
            }
            self.bound_nominals(owner, p)?;
            let regions = self.instantiate_regions(p.tref.args, None);
            if self.is_closed(&goal, p.tref.args)
                && !self.proves(&[], p.tref.def, &goal, &regions, 0, p.file, node)?
            {
                // A builtin auto trait's is a built-in bound (`where W:
                // Send`, as `where W: Copy`).
                let message = match self.builtin_auto(p.tref.def) {
                    Some(_) => super::assume::TRIVIAL,
                    None => CLOSED,
                };
                return Err(self.error(p.file, node, message));
            }
            // An associated type's bound of a trait of `Self` alone needs
            // none of its trait's.
            if env.is_none() && (goal.len() > 1 || !member) {
                env = Some(self.clause_assumptions(owner));
            }
            if !self.trait_requirements(
                owner,
                env.as_deref().unwrap_or(&[]),
                p.tref,
                false,
                p.file,
                node,
            )? {
                return Err(self.error(p.file, node, ARGUMENT));
            }
        }
        // (A negative impl claims nothing of its trait: `impl !Sub for X`
        // beside no `X: Sup`.)
        if let Some(imp) = is_impl
            && !self.out.traits.negative.contains_key(&imp)
        {
            let tref = self.out.traits.impls[imp as usize].tref;
            let (file, node, _) = self.item_of(owner);
            let env = match env {
                Some(env) => env,
                None => self.assumptions(owner),
            };
            if !self.trait_requirements(owner, &env, tref, true, file, node)? {
                return Err(self.error(file, node, IMPL_REQUIREMENTS));
            }
        }
        Ok(())
    }

    /// Records what the value of `owner`'s assumed equality `p` needs to be
    /// well formed (rustc's `clause_obligations` of a projection predicate:
    /// `type View: Values<Item = &'static Self::Word>` needs `Self::Word:
    /// 'static`), in its normal form under what `owner`'s clauses assume
    /// (`env`, filled in on demand: `Self::Item` of `trait Source:
    /// View<Item = &'static u8>` is `&'static u8`). What a quantified
    /// bound's own binder binds needs nothing.
    fn equality_needs(&mut self, owner: u32, p: &TraitPred, env: &mut Option<Vec<TraitRef>>) {
        let Some(&value) = self.out.types.list(p.tref.targs).last() else {
            return;
        };
        let mut pairs = Vec::new();
        self.equality_wf_pairs(value, 0, &mut pairs);
        if pairs.is_empty() && !self.out.types.has_projections(value) {
            return;
        }
        if self.out.types.has_projections(value) {
            let env = env.get_or_insert_with(|| self.clause_assumptions(owner));
            let normal = self.normalize_keeping(value, env);
            if normal != value {
                pairs.clear();
                self.equality_wf_pairs(normal, 0, &mut pairs);
            }
        }
        if pairs.is_empty() {
            return;
        }
        let site = (p.file, p.node, ARGUMENT_LIFETIME);
        let saved = std::mem::replace(&mut self.proofs.site, site);
        let local = super::declregions::local_node;
        for (long, short) in pairs {
            if !local(long) && !local(short) {
                self.need(long, short);
            }
        }
        self.proofs.site = saved;
    }

    /// Collects well-formedness outlives pairs of `ty` (at binder depth
    /// `depth`) for an assumed associated-type equality: delegates intact
    /// subterms free of the predicate's bound lifetimes to [`Cx::wf_pairs`]
    /// and skips only individual outlives obligations discharged by the
    /// binder, preserving independent nonlocal components (for example
    /// `U: 'static` in `for<'a> X: T<'a, O = (&'a (), &'static U)>`).
    fn equality_wf_pairs(&mut self, ty: TyId, depth: u32, out: &mut Vec<(RNode, RNode)>) {
        let mut stack = vec![(ty, depth)];
        while let Some((ty, depth)) = stack.pop() {
            if !super::quantified::has_local(&self.out.types, ty) {
                self.wf_pairs(ty, depth, out);
                continue;
            }
            match self.out.types.kind(ty) {
                TyKind::Reference { referent, .. } => {
                    // `ty` names a local bound region, so `referent: region`
                    // involves the binder and is discharged; still check
                    // `referent`'s own independent subterms.
                    stack.push((referent, depth));
                }
                TyKind::Adt { def, args, targs } => {
                    let regions: Vec<Region> = self
                        .out
                        .types
                        .list(args)
                        .iter()
                        .map(|&raw| Region::from_raw(raw))
                        .collect();
                    let types: Vec<TyId> = self.out.types.list(targs).to_vec();
                    let preds: Vec<Predicate> = self.out.generics_of(def).1.to_vec();
                    self.nonlocal_predicate_pairs(&preds, &regions, &types, depth, out);
                    let inferred = self.field_outlives(def);
                    self.nonlocal_predicate_pairs(&inferred, &regions, &types, depth, out);
                    stack.extend(types.iter().map(|&t| (t, depth)));
                }
                TyKind::Tuple(items) => {
                    stack.extend(self.out.types.list(items).iter().map(|&t| (t, depth)));
                }
                TyKind::Array { elem, .. }
                | TyKind::ArrayN { elem, .. }
                | TyKind::Slice(elem)
                | TyKind::Pointer { pointee: elem, .. } => {
                    stack.push((elem, depth));
                }
                TyKind::Function { params, result, .. } => {
                    stack.extend(self.out.types.list(params).iter().map(|&t| (t, depth + 1)));
                    stack.push((result, depth + 1));
                }
                TyKind::Projection {
                    def, args, targs, ..
                } => {
                    if let Some(outlives) = self
                        .out
                        .traits
                        .families
                        .get(&def)
                        .map(|f| f.outlives.clone())
                        && !outlives.is_empty()
                    {
                        let normal = self.normalize_in(ty, None);
                        if normal != ty {
                            stack.push((normal, depth));
                            continue;
                        }
                        let regions: Vec<Region> = self
                            .out
                            .types
                            .list(args)
                            .iter()
                            .map(|&raw| Region::from_raw(raw))
                            .collect();
                        let types: Vec<TyId> = self.out.types.list(targs).to_vec();
                        self.nonlocal_predicate_pairs(&outlives, &regions, &types, depth, out);
                    }
                    stack.extend(self.out.types.list(targs).iter().map(|&t| (t, depth)));
                }
                TyKind::Dynamic { shape, targs, .. } => {
                    let types = &self.out.types;
                    let inner = depth + types.object_level(types.list(shape));
                    stack.extend(types.list(targs).iter().map(|&t| (t, inner)));
                }
                _ => {}
            }
        }
    }

    /// Emits outlives pairs for those predicates in `preds` whose
    /// instantiated subject and bound contain no quantified-predicate local
    /// lifetime.
    fn nonlocal_predicate_pairs(
        &mut self,
        preds: &[Predicate],
        regions: &[Region],
        types: &[TyId],
        depth: u32,
        out: &mut Vec<(RNode, RNode)>,
    ) {
        let subst_region = |r: Region| match r.as_bound() {
            Some((0, k)) => regions.get(k as usize).copied().unwrap_or(Region::STATIC),
            _ => r,
        };
        for &p in preds {
            if super::quantified::is_local(subst_region(p.bound)) {
                continue;
            }
            let local_subject = match p.subject {
                Subject::Region(r) => super::quantified::is_local(subst_region(r)),
                Subject::Type(t) => {
                    let s = super::ty::Subst {
                        regions: Some(regions),
                        types,
                    };
                    let t = self.out.types.subst(t, s);
                    super::quantified::has_local(&self.out.types, t)
                }
            };
            if !local_subject {
                self.predicate_pairs(&[p], regions, types, depth, out);
            }
        }
    }

    /// Rejects a predicate of `owner` naming one parameter, whose
    /// default has no parameters, that fails under that default (rustc's
    /// `check_where_clauses` default obligations; dependent defaults,
    /// several parameters and regions are skipped).
    fn check_default_preds(&mut self, owner: u32, own: &[TraitPred]) -> TResult<()> {
        let params: Vec<super::generics::ParamDecl> = self.params_of(owner).to_vec();
        let file = self.k.defs[owner as usize].file;
        for (at, trait_def, goal, pred) in self.default_obligations(owner, own)? {
            let node = NodeId::from_index(params[at].node);
            // A predicate whose normal form does not depend on the
            // parameter is an assumption of the owner's environment that
            // proves its default instance (rustc's normalized
            // `param_env`: `where <u8 as P<T>>::O: A` assumes `u16: A`,
            // `default-requirements/projection-erased-subject`).
            let original: Vec<TyId> = self.out.types.list(own[pred].tref.targs).to_vec();
            if original.len() == goal.len()
                && original.iter().zip(&goal).all(|(&x, &y)| {
                    x == y || self.normalize_in(x, None) == self.normalize_in(y, None)
                })
            {
                continue;
            }
            if !self.proves(&[], trait_def, &goal, &[], 0, file, node)? {
                return Err(self.error(file, node, super::assume::DEFAULT_BOUND));
            }
        }
        Ok(())
    }

    /// The default obligations of `owner`'s predicates `own`: `(parameter
    /// index, trait, goal, predicate index)` per predicate naming one
    /// parameter, whose default has no parameters, under that default.
    pub(super) fn default_obligations(
        &mut self,
        owner: u32,
        own: &[TraitPred],
    ) -> TResult<Vec<DefaultGoal>> {
        let params: Vec<super::generics::ParamDecl> = self.params_of(owner).to_vec();
        let mut out = Vec::new();
        if params.iter().all(|p| p.default == crate::names::NONE) {
            return Ok(out);
        }
        let mut defaults: Vec<Option<TyId>> = Vec::with_capacity(params.len());
        for p in &params {
            let default = match p.default {
                crate::names::NONE => None,
                _ => Some(self.param_default(owner, p)?).filter(|&d| !self.out.types.has_params(d)),
            };
            defaults.push(default);
        }
        let identity: Vec<TyId> = params.iter().map(|p| p.term).collect();
        for (pred, p) in own.iter().enumerate() {
            let goal: Vec<TyId> = self.out.types.list(p.tref.targs).to_vec();
            if goal.iter().any(|&t| names_region(&self.out.types, t))
                || !self.out.types.list(p.tref.args).is_empty()
            {
                continue;
            }
            // The one parameter the predicate names.
            let mut named = None;
            for (at, &term) in identity.iter().enumerate() {
                let mut only = identity.clone();
                only[at] = self.out.types.tuple(&[]);
                let s = super::ty::Subst {
                    regions: None,
                    types: &only,
                };
                if goal.iter().any(|&t| self.out.types.subst(t, s) != t) {
                    if named.is_some() {
                        named = None;
                        break;
                    }
                    named = Some((at, term));
                }
            }
            let Some((at, _)) = named else {
                continue;
            };
            let Some(default) = defaults[at] else {
                continue;
            };
            let mut args = identity.clone();
            args[at] = default;
            let s = super::ty::Subst {
                regions: None,
                types: &args,
            };
            let substituted: Vec<TyId> = goal.iter().map(|&t| self.out.types.subst(t, s)).collect();
            out.push((at, p.tref.def, substituted, pred));
        }
        Ok(out)
    }

    /// Whether a predicate names no parameter and no region but
    /// `'static` (rustc checks only global predicates without bound
    /// variables: a function pointer's binder defers it).
    pub(super) fn is_closed(&self, goal: &[TyId], regions: super::ty::List) -> bool {
        let types = &self.out.types;
        goal.iter()
            .all(|&t| !types.has_params(t) && !names_free_region(types, t))
            && types
                .list(regions)
                .iter()
                .all(|&raw| Region::from_raw(raw) == Region::STATIC)
    }

    /// Whether `ty` is sized in `owner`: sized, or so once the parameters
    /// `owner` bounds by a sizing bound are (`where Self: Sized` or `where
    /// Self: Copy` on a trait method makes `(Self,)` sized).
    pub(super) fn sized_in(&mut self, owner: u32, ty: TyId) -> bool {
        // A sized bit counts when the completed storage tail agrees
        // (`S<u8>` whose projected tail is `[u8]`).
        if self.out.types.is_sized(ty) {
            return self.tail_sized_here(ty);
        }
        let sized = self.sized_params(owner);
        !sized.is_empty() && self.out.types.sized_given(ty, &sized)
    }

    /// [`Self::sized_params`] of imported `owner`, from its predicates: a
    /// trait's member its objects lack bounds `Self` itself.
    fn imported_sized_params(&self, owner: u32) -> Vec<u32> {
        let types = &self.out.types;
        let subject = |p: &TraitPred| {
            let subject = types.list(p.tref.targs).first().copied();
            match subject.map(|subject| types.kind(subject)) {
                Some(TyKind::Param { def, .. }) if self.sized_self(p.tref.def) => Some(def),
                _ => None,
            }
        };
        let mut out: Vec<u32> = (self.out.traits.preds_of(owner).iter())
            .filter_map(subject)
            .collect();
        if self.out.object_optouts.contains_key(&owner)
            && let Some(&at) = self.out.traits.member_of.get(&owner)
        {
            out.push(self.out.traits.decls[at as usize].self_def);
        }
        out
    }

    /// The parameters `owner`'s where clauses bound by a sizing bound.
    pub(super) fn sized_params(&self, owner: u32) -> Vec<u32> {
        // A const argument's body has the crate root as its owner, which
        // has no item and no where clauses.
        if owner == self.k.root_def {
            return Vec::new();
        }
        if self.k.imported.contains(owner) {
            return self.imported_sized_params(owner);
        }
        let (file, _, item) = self.item_of(owner);
        let ast = &self.k.files[file as usize].ast;
        let mut out = Vec::new();
        for &raw in ast.list(item.where_clause) {
            let Kind::Where {
                subject, bounds, ..
            } = ast.node(NodeId::from_index(raw)).kind
            else {
                continue;
            };
            if ast
                .list(bounds)
                .iter()
                .any(|&b| self.bound_sizes(file, NodeId::from_index(b)))
                && let Some(def) = self.reference(file, subject, Ns::Type)
            {
                out.push(def);
                // An impl's `Self` is its self type: `impl<T: ?Sized> Tr
                // for T { fn n(self) -> W<Self> where Self: Sized }` sizes
                // `T`.
                if self.k.defs[def as usize].kind == DefKind::SelfType
                    && let Some(template) = self
                        .out
                        .traits
                        .selfs
                        .get(&def)
                        .map(|i| i.template)
                        .or_else(|| self.out.inherent.selfs.get(&def).map(|i| i.template))
                    && let TyKind::Param { def: param, .. } = self.out.types.kind(template)
                {
                    out.push(param);
                }
            }
        }
        out
    }

    /// Whether application `tref` meets its trait's requirements under
    /// `env`: its parameters' built-in bounds and Sized, and the trait's
    /// predicates on its parameters; with `supers` (an impl's
    /// obligations), its `Self` predicates and built-in supertraits too.
    #[allow(clippy::too_many_arguments)]
    /// Impl `owner`'s definition of the associated type of trait
    /// `trait_def` whose `Self` projection is `subject`, if `subject` is
    /// one (`where Self::Out: Need`).
    fn self_result_definition(
        &self,
        owner: u32,
        trait_def: u32,
        subject: Option<TyId>,
        self_term: Option<TyId>,
    ) -> Option<u32> {
        let TyKind::Projection {
            def,
            owner: of,
            targs,
            ..
        } = self.out.types.kind(subject?)
        else {
            return None;
        };
        if of != trait_def || self.out.types.list(targs).first().copied() != self_term {
            return None;
        }
        let &at = self.out.traits.impl_of.get(&owner)?;
        self.out.traits.impls[at as usize]
            .assoc
            .iter()
            .find(|m| m.0 == def)
            .map(|m| m.1)
    }

    ///
    /// A requirement naming a quantified lifetime of the application (`T:
    /// for<'a> L<[&'a u8]>` of `L<A>`'s `A: Sized`) is not checked
    /// (rustc's `nominal_obligations` drops those with escaping binders).
    fn trait_requirements(
        &mut self,
        owner: u32,
        env: &[TraitRef],
        tref: TraitRef,
        supers: bool,
        file: u32,
        node: NodeId,
    ) -> TResult<bool> {
        // A builtin auto trait requires nothing of its `Self`.
        if self.builtin_auto(tref.def).is_some() {
            return Ok(true);
        }
        let args: Vec<TyId> = self.out.types.list(tref.targs).to_vec();
        let regions = self.instantiate_regions(tref.args, None);
        let params: Vec<(u32, TyId)> = self
            .params_of(tref.def)
            .iter()
            .map(|p| (p.def, p.term))
            .collect();
        for (at, &(pdef, term)) in params.iter().enumerate().skip(1) {
            let Some(&arg) = args.get(at) else {
                continue;
            };
            if super::quantified::has_local(&self.out.types, arg) {
                continue;
            }
            let need = self
                .out
                .records
                .param_bounds
                .get(&pdef)
                .copied()
                .unwrap_or(0);
            if !self.meets_builtin_under(owner, env, arg, need, file, node)? {
                return Ok(false);
            }
            let sized = matches!(self.out.types.kind(term), TyKind::Param { .. })
                && !self.out.types.is_unsized_param(pdef);
            if sized && !self.sized_under(owner, env, arg) {
                return Ok(false);
            }
        }
        if supers
            && !self.meets_builtin_under(
                owner,
                env,
                args[0],
                self.builtin_supers(tref.def),
                file,
                node,
            )?
        {
            return Ok(false);
        }
        let self_term = self
            .out
            .traits
            .of_def
            .get(&tref.def)
            .map(|&t| self.out.traits.decls[t as usize].self_term);
        // The trait's built-in where clauses on other subjects (`(Self,):
        // Copy`, `Id<Self>: Copy`) are requirements, not supertraits.
        for (subject, flags) in self.composite_wheres(tref.def)? {
            let s = super::ty::Subst {
                regions: Some(&regions),
                types: &args,
            };
            let t = self.out.types.subst(subject, s);
            if !super::quantified::has_local(&self.out.types, t)
                && !self.meets_builtin_under(owner, env, t, flags, file, node)?
            {
                return Ok(false);
            }
        }
        let preds: Vec<TraitRef> = self
            .out
            .traits
            .preds_of(tref.def)
            .iter()
            .map(|p| p.tref)
            .collect();
        let quantified = self.names_local(&args, &regions);
        for p in preds {
            let subject = self.out.types.list(p.targs).first().copied();
            if !supers && subject.is_some() && subject == self_term {
                continue;
            }
            let goal = self.instantiate_pred(p, &args, Some(&regions));
            let pr = self.instantiate_regions(p.args, Some(&regions));
            if quantified && self.names_local(&goal, &pr) {
                continue;
            }
            if !self.proves(env, p.def, &goal, &pr, 0, file, node)? {
                // A where-clause on the trait's own `Self::Out` is a result
                // bound of `Out`: an impl's definition fails it there.
                if supers
                    && let Some(own) =
                        self.self_result_definition(owner, tref.def, subject, self_term)
                {
                    let (dfile, dnode, _) = self.item_of(own);
                    return Err(self.error(dfile, dnode, super::assoc::BOUNDS));
                }
                return Ok(false);
            }
        }
        if !quantified && !self.own_callables_hold(env, owner, tref.def, (&args, &regions)) {
            return Ok(false);
        }
        if self.proofs.needs.is_some() {
            self.direct_needs(tref, (&args, &regions), supers, file, node);
        }
        Ok(true)
    }

    /// Whether an application's arguments name a lifetime its predicate
    /// quantifies.
    fn names_local(&self, types: &[TyId], regions: &[Region]) -> bool {
        use super::quantified::{has_local, local_slot};
        types.iter().any(|&t| has_local(&self.out.types, t))
            || regions.iter().any(|&r| local_slot(r, 0).is_some())
    }

    /// Trait `def`'s built-in where clauses as lowered subjects over its
    /// parameters and their [`COPY`]/[`CLONE`]/[`SIZED_BOUND`] bits; a
    /// subject that does not lower is skipped (the trait reports it), as
    /// is a trait's written `Self` (a supertrait; an alias of `Self` is
    /// not one, rustc's syntactic super predicates).
    pub(super) fn composite_wheres(&mut self, def: u32) -> TResult<Vec<(TyId, u8)>> {
        if self.stated_trait(def) {
            return Ok(Vec::new());
        }
        let (file, _, item) = self.item_of(def);
        let mut wheres = self.builtin_wheres(file, &item)?;
        if self.out.traits.of_def.contains_key(&def) {
            wheres.retain(|&(subject, _, _)| {
                self.reference(file, subject, Ns::Type)
                    .is_none_or(|d| self.k.defs[d as usize].kind != DefKind::SelfType)
            });
        }
        if wheres.is_empty() {
            return Ok(Vec::new());
        }
        let self_def = self
            .out
            .traits
            .of_def
            .get(&def)
            .map(|&t| self.out.traits.decls[t as usize].self_def);
        let lifetimes = self_def
            .and_then(|d| self.impl_frames.get(&d))
            .map(|f| f.lifetimes.clone())
            .unwrap_or_default();
        let mut out = Vec::new();
        for (subject, flags, _) in wheres {
            let mut nodes = Vec::new();
            let mut lower =
                super::elab::Lower::new(file, super::elab::Mode::Signature, None, &mut nodes);
            lower.declare(lifetimes.clone());
            if let Ok(t) = self.lower(&mut lower, subject)
                && let Some(t) = t.as_canon()
            {
                out.push((t, flags));
            }
        }
        Ok(out)
    }

    /// Trait `def`'s outlives where-clauses whose subject names `Self`
    /// through another path (`where Id<Self>: 'static`), lowered over its
    /// lifetimes: requirements of its uses, not supertraits. Computed
    /// once per trait whose frame is declared (before that its
    /// lifetimes are unknown, so nothing is cached).
    pub(super) fn alias_self_outlives(&mut self, def: u32) -> std::rc::Rc<[Predicate]> {
        if let Some(p) = self.proofs.alias_self.get(&def) {
            return p.clone();
        }
        let Some(&at) = self.out.traits.of_def.get(&def) else {
            return std::rc::Rc::from([]);
        };
        if self.stated_trait(def) {
            return std::rc::Rc::from([]);
        }
        let self_def = self.out.traits.decls[at as usize].self_def;
        let out: std::rc::Rc<[Predicate]> = self.alias_self_clauses(def, at).into();
        if self.impl_frames.contains_key(&self_def) {
            self.proofs.alias_self.insert(def, out.clone());
        }
        out
    }

    fn alias_self_clauses(&mut self, def: u32, at: u32) -> Vec<Predicate> {
        let (self_def, term) = (
            self.out.traits.decls[at as usize].self_def,
            self.out.traits.decls[at as usize].self_term,
        );
        let (file, _, item) = self.item_of(def);
        if self.k.files[file as usize]
            .ast
            .list(item.where_clause)
            .is_empty()
        {
            return Vec::new();
        }
        let ast = &self.k.files[file as usize].ast;
        let wheres: Vec<(NodeId, Vec<NodeId>)> = ast
            .list(item.where_clause)
            .iter()
            .filter_map(|&raw| match ast.node(NodeId::from_index(raw)).kind {
                Kind::Where {
                    has_binder: false,
                    subject,
                    bounds,
                    ..
                } => Some((
                    subject,
                    ast.list(bounds)
                        .iter()
                        .map(|&b| NodeId::from_index(b))
                        .collect(),
                )),
                _ => None,
            })
            .collect();
        let mut out = Vec::new();
        for (subject, bounds) in wheres {
            let bounds: Vec<NodeId> = bounds
                .into_iter()
                .filter(|&b| !self.is_trait_bound(file, b))
                .collect();
            if bounds.is_empty()
                || self.is_lifetime(file, subject)
                || self
                    .reference(file, subject, Ns::Type)
                    .is_some_and(|d| self.k.defs[d as usize].kind == DefKind::SelfType)
            {
                continue;
            }
            let lifetimes = self
                .impl_frames
                .get(&self_def)
                .map(|f| f.lifetimes.clone())
                .unwrap_or_default();
            let mut nodes = Vec::new();
            let mut lower =
                super::elab::Lower::new(file, super::elab::Mode::Signature, None, &mut nodes);
            lower.declare(lifetimes);
            if !matches!(self.lower(&mut lower, subject).map(|t| t.as_canon()), Ok(Some(t)) if t == term)
            {
                continue;
            }
            for b in bounds {
                if let Ok(bound) = self.bound_region(&mut lower, b) {
                    out.push(Predicate {
                        subject: Subject::Type(term),
                        bound,
                    });
                }
            }
        }
        out
    }

    /// Records the trait's own outlives predicates under application
    /// `tref` and, for a bound (not an impl), its arguments'
    /// well-formedness, reported at `node`.
    fn direct_needs(
        &mut self,
        tref: TraitRef,
        (args, regions): (&[TyId], &[Region]),
        supers: bool,
        file: u32,
        node: NodeId,
    ) {
        let self_term = self
            .out
            .traits
            .of_def
            .get(&tref.def)
            .map(|&t| self.out.traits.decls[t as usize].self_term);
        let mut outlives = self.owner_outlives(tref.def);
        if !supers {
            // A bound implies its trait's outlives supertraits; a clause
            // naming `Self` through an alias (`where Id<Self>: 'static`)
            // is a requirement (rustc's syntactic super predicates).
            outlives.retain(|p| !matches!(p.subject, Subject::Type(t) if Some(t) == self_term));
            // It implies a quantified clause on its own projection too
            // (`where for<'a> Self::Out: 'a`), which only that clause
            // could prove.
            let types = &self.out.types;
            outlives.retain(|p| {
                !(super::quantified::is_local(p.bound)
                    && matches!(p.subject, Subject::Type(t) if matches!(types.kind(t), TyKind::Projection { targs, .. }
                        if types.list(targs).first().copied() == self_term)))
            });
            if self_term.is_some() {
                outlives.extend(self.alias_self_outlives(tref.def).iter().copied());
            }
        }
        let mut pairs = Vec::new();
        self.predicate_pairs(&outlives, regions, args, 0, &mut pairs);
        if !supers {
            let mut wf = Vec::new();
            for &a in args.iter().skip(1) {
                if !super::quantified::has_local(&self.out.types, a) {
                    self.wf_pairs(a, 0, &mut wf);
                }
            }
            // rustc's well-formedness skips arguments naming a quantified
            // bound's own binder (`for<'a> C: Tr<&'a T>`, `C: Fn(&T)`,
            // `for<'a> F: FnOnce(&'this <Y as Yokeable<'a>>::Output)`).
            let local = super::declregions::local_node;
            pairs.extend(
                wf.into_iter()
                    .filter(|&(long, short)| !local(long) && !local(short)),
            );
        }
        let message = if supers {
            IMPL_LIFETIME
        } else {
            ARGUMENT_LIFETIME
        };
        let saved = std::mem::replace(&mut self.proofs.site, (file, node.index(), message));
        for (long, short) in pairs {
            self.need(long, short);
        }
        self.proofs.site = saved;
    }

    /// [`Cx::meets_builtin`] in `owner`'s environment: its sizing where
    /// clauses size its parameters, and its bounds decide projections
    /// (`T: Tr<Out = u8>` makes `T::Out` sized and `Copy`).
    pub(super) fn meets_builtin_in(&mut self, owner: u32, ty: TyId, flags: u8) -> bool {
        let ty = self.normalize_in(ty, None);
        if self.normal_meets_builtin(owner, ty, flags) {
            return true;
        }
        let normal = self.normal_assuming(owner, ty);
        normal != ty && self.normal_meets_builtin(owner, normal, flags)
    }

    /// [`Cx::meets_builtin_in`] of the normal form `ty`.
    fn normal_meets_builtin(&mut self, owner: u32, ty: TyId, flags: u8) -> bool {
        if flags & SIZED_BOUND != 0 && !self.sized_in(owner, ty) {
            return false;
        }
        self.meets_builtin(ty, flags & !SIZED_BOUND)
    }

    /// Whether `ty` is sized under `owner` and `env`, normalizing any
    /// projection through `env`'s equalities when needed (`r14.rs`'s
    /// `T::Target` equated to `<T as Counted>::Base`).
    fn sized_under(&mut self, owner: u32, env: &[TraitRef], ty: TyId) -> bool {
        if self.sized_in(owner, ty) {
            return true;
        }
        if self.out.types.has_projections(ty) {
            let normal = self.normalize_assuming(ty, env);
            if normal != ty && self.sized_in(owner, normal) {
                return true;
            }
        }
        false
    }

    /// Whether `ty` meets built-in bounds `flags` under `owner` and `env`:
    /// checks `ty` directly first so assumed projections keep their
    /// associated-type bounds, then normalizes under `env` (and without
    /// assumptions for concrete projections). When `Copy`/`Clone` involves
    /// an aggregate whose impl is conditional/composite or is not in the
    /// static parameter bits (for example an impl parameter bounded on a
    /// member via `where T: Scalar`), proves it in `env`, preserving
    /// lifetime needs and propagating proof errors.
    fn meets_builtin_under(
        &mut self,
        owner: u32,
        env: &[TraitRef],
        ty: TyId,
        flags: u8,
        file: u32,
        node: NodeId,
    ) -> TResult<bool> {
        if flags == 0 {
            return Ok(true);
        }
        if flags & (COPY | CLONE) != 0 {
            self.note_copy_impls();
        }
        let check = |this: &mut Self, t: TyId| -> TResult<bool> {
            if flags & SIZED_BOUND != 0 && !this.sized_in(owner, t) {
                return Ok(false);
            }
            let cmp = flags & super::adt::CMP_TRAITS;
            if cmp != 0 && !this.meets_builtin_raw(t, cmp) {
                return Ok(false);
            }
            let traits = flags & (COPY | CLONE);
            if traits == 0 {
                return Ok(true);
            }
            if !this.semantics
                && this.out.traits.all_indexed
                && this
                    .out
                    .records
                    .has_inexact_copy_clone(&this.out.types, t, traits)
            {
                return this.proves_copy_clone_in(env, t, traits, file, node);
            }
            let outer = this.out.records.enter_within(owner);
            let met = this.meets_builtin_raw(t, traits);
            this.out.records.reenter(outer);
            if met {
                return Ok(true);
            }
            this.proves_copy_clone_in(env, t, traits, file, node)
        };
        if check(self, ty)? {
            return Ok(true);
        }
        if self.out.types.has_projections(ty) {
            let normal = self.normalize_assuming(ty, env);
            if normal != ty && check(self, normal)? {
                return Ok(true);
            }
            let fallback = self.normalize_in(ty, None);
            if fallback != ty && fallback != normal && check(self, fallback)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Proves `Copy`/`Clone` requirements `traits` of `ty` under `env` when
    /// source-core impls are indexed (covers composite/conditional impls
    /// and member-level bounds on impl parameters such as `where T: Scalar`
    /// for `Storage<T, R2, C2>`), preserving required region facts on
    /// success and propagating real errors such as overflow.
    fn proves_copy_clone_in(
        &mut self,
        env: &[TraitRef],
        ty: TyId,
        traits: u8,
        file: u32,
        node: NodeId,
    ) -> TResult<bool> {
        if self.semantics || !self.out.traits.all_indexed {
            return Ok(false);
        }
        let recorded = self.proofs.needs.as_ref().map_or(0, Vec::len);
        for (bit, lang) in [
            (COPY, super::traits::Lang::Copy),
            (CLONE, super::traits::Lang::Clone),
        ] {
            if traits & bit == 0 {
                continue;
            }
            let Some(trait_def) = self.out.traits.lang_trait(lang) else {
                if let Some(needs) = self.proofs.needs.as_mut() {
                    needs.truncate(recorded);
                }
                return Ok(false);
            };
            let proved = self.proves(env, trait_def, &[ty], &[], 0, file, node)?;
            if !proved {
                if let Some(needs) = self.proofs.needs.as_mut() {
                    needs.truncate(recorded);
                }
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Whether `ty` has the built-in bounds `flags` ([`COPY`], [`CLONE`],
    /// [`SIZED_BOUND`], the comparison traits), regions aside.
    fn meets_builtin(&mut self, ty: TyId, flags: u8) -> bool {
        // A requirement on a projection is its definition's.
        let ty = self.normalize_in(ty, None);
        self.meets_builtin_raw(ty, flags)
    }

    /// [`Cx::meets_builtin`] without re-normalizing `ty`.
    fn meets_builtin_raw(&mut self, ty: TyId, flags: u8) -> bool {
        if flags & SIZED_BOUND != 0 && !(self.out.types.is_sized(ty) && self.tail_sized_here(ty)) {
            return false;
        }
        if flags & super::adt::CMP_TRAITS != 0
            && !self
                .out
                .records
                .implements_cmp(&self.out.types, ty, flags, &[])
        {
            return false;
        }
        let traits = flags & (COPY | CLONE);
        if traits == 0 {
            return true;
        }
        // The semantic view keeps no erased type (`overrides/trait-
        // lifetime`: no `&'static u8` for `type Out = &'a u8` of `type
        // Out: Copy + 'a`).
        let mark = self.semantics.then(|| self.out.types.mark());
        let erased = self.out.types.erase_regions(ty);
        let met = self
            .out
            .records
            .implements_erased(&self.out.types, erased, traits);
        if let Some(mark) = mark {
            self.out.types.rollback(mark);
        }
        met
    }
}

/// Whether `t` names a region other than `'static` (a function pointer's
/// binder counts): [`Types::has_regions`] counts any lifetime argument of
/// an aggregate or projection (`<Known as Family>::Of<'static>` is closed
/// for rustc and the reference).
fn names_free_region(types: &super::ty::Types, t: TyId) -> bool {
    if !types.has_regions(t) {
        return false;
    }
    let any = |items: super::ty::List| {
        types
            .list(items)
            .iter()
            .any(|&x| names_free_region(types, x))
    };
    let free = |args: super::ty::List| {
        types
            .list(args)
            .iter()
            .any(|&r| Region::from_raw(r) != Region::STATIC)
    };
    match types.kind(t) {
        TyKind::Reference {
            region, referent, ..
        } => region != Region::STATIC || names_free_region(types, referent),
        TyKind::Adt { args, targs, .. }
        | TyKind::Projection { args, targs, .. }
        | TyKind::Opaque { args, targs, .. } => free(args) || any(targs),
        TyKind::Tuple(items) => any(items),
        TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
            names_free_region(types, elem)
        }
        TyKind::Pointer { pointee, .. } => names_free_region(types, pointee),
        _ => true,
    }
}

/// Whether `t` names any region, `'static` and bound ones included
/// (rustc's default obligations skip such predicates).
fn names_region(types: &super::ty::Types, t: TyId) -> bool {
    let any = |items: super::ty::List| types.list(items).iter().any(|&x| names_region(types, x));
    match types.kind(t) {
        TyKind::Reference { .. } | TyKind::FnItem { .. } => true,
        TyKind::Adt { args, targs, .. } | TyKind::Projection { args, targs, .. } => {
            !types.list(args).is_empty() || any(targs)
        }
        TyKind::Tuple(items) => any(items),
        TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
            names_region(types, elem)
        }
        TyKind::Pointer { pointee, .. } => names_region(types, pointee),
        TyKind::Function { params, result, .. } => any(params) || names_region(types, result),
        _ => false,
    }
}
