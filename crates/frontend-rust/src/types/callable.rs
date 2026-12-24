//! Callable bounds (closure typing's `Fn` family, as far as trait
//! selection's generic bodies need it): `F: Fn(A) -> R`, `FnMut(..)`
//! and `FnOnce(..)` on a function's own type parameters.
//!
//! A bound's parenthesized arguments lower to a function pointer
//! signature whose binder holds the inputs' elided lifetimes (rustc's
//! higher-ranked sugar `for<'x> FnMut(&'x T) -> K`). A call of a value
//! whose type is such a parameter takes the strongest bound the subject
//! has (rustc tries `Fn`, then `FnMut`, then `FnOnce`): the callee is
//! borrowed shared or mutably, or moved, and the arguments meet the
//! signature as a function pointer call's do ([`super::Fact::Callable`]).
//! The borrow is not two-phase (rustc's overloaded call autoref).
//!
//! Proving a callable bound is closure typing's: closures, function
//! items and pointers as callable arguments and the call-trait adapters
//! they need. An aggregate's and a trait parameter's are
//! [`super::aggcallable`]'s.

use super::body::Body;
use super::elab::{Lower, Mode};
use super::infer::{T, View};
use super::solve::Outcome;
use super::traits::{Lang, TraitRef};
use super::ty::{List, Region, Subst, TyId, TyKind, Types};
use super::{Cx, TResult, UNSUPPORTED};
use crate::names::{DefKind, FxMap, NONE, Ns, node_key};
use crate::syntax::{ItemKind, Kind, NodeId};

/// A callable bound written with angle-bracket arguments.
const ANGLE_ARGS: &str = "callable trait arguments must be parenthesized";

/// One callable bound of a function: its subject (a type parameter's
/// term), kind (`Fn` 0, `FnMut` 1, `FnOnce` 2) and signature.
#[derive(Clone, Copy, Debug)]
pub struct Callable {
    pub subject: TyId,
    pub kind: u8,
    pub sig: TyId,
    /// Its bound's `node_key` (the generic view's rows, [`super::callview`]).
    pub bound: u64,
}

/// The lesser of two callable kinds that may be missing.
pub(super) fn least(a: Option<u8>, b: Option<u8>) -> Option<u8> {
    a.into_iter().chain(b).min()
}

/// The crate's callable bounds by function.
pub type Callables = FxMap<u32, Vec<Callable>>;

/// The traits bounded by a callable trait (`trait F: Fn(i32) -> i32`),
/// and by function the callable bounds its assumptions of them give.
#[derive(Default)]
pub struct CallableSupers {
    pub(super) traits: Vec<u32>,
    /// The associated types with callable bounds (`type F: Fn(u8) ->
    /// u8`) by trait.
    results: FxMap<u32, Vec<u32>>,
    /// What each body's owner assumes through both, at the type table's
    /// rollback count it was interned under.
    given: FxMap<u32, (u32, std::rc::Rc<[Callable]>)>,
    /// The least callable kinds among each trait's supertraits, ordinary
    /// and async ([`Cx::callable_super_kind`]).
    kinds: FxMap<u32, [Option<u8>; 2]>,
    /// What each body assumes whose signatures name projections
    /// ([`Cx::decided_callables`]), alike.
    decided: FxMap<u32, (u32, std::rc::Rc<[Callable]>)>,
}

impl Cx<'_> {
    /// Lowers every function's, impl's, aggregate's and trait's callable
    /// bounds (a type alias's bind nothing: rustc's `type_alias_bounds`);
    /// one of any other owner is an error at the bound. Nothing runs
    /// unless a path demanded the callable traits.
    pub fn collect_callable_bounds(&mut self) -> TResult<()> {
        if self.k.library.fn_traits == NONE {
            return Ok(());
        }
        let k = self.k;
        for def in 0..k.defs.len() as u32 {
            let d = &k.defs[def as usize];
            if d.kind == DefKind::Trait && self.bounded_by_callable(def) {
                self.callable_supers.traits.push(def);
            }
            if d.file == NONE {
                continue;
            }
            let ast = &k.files[d.file as usize].ast;
            let Kind::Item(id) = ast.node(NodeId::from_index(d.node)).kind else {
                continue;
            };
            // A trait's `Self` shares its item: only an impl's counts. An
            // impl's callable bounds are its selection's conditions and its
            // members' assumptions.
            let is_impl = matches!(ast.item(id).kind, ItemKind::Impl { .. });
            let provable = match d.kind {
                DefKind::Function => self.out.def_ty[def as usize] != NONE,
                DefKind::SelfType if is_impl => true,
                DefKind::Struct | DefKind::Enum | DefKind::Trait => true,
                DefKind::Alias if self.out.traits.assoc_of.contains_key(&def) => {
                    let generics = ast.item(id).generics;
                    ast.list(generics).is_empty()
                }
                DefKind::TraitAlias => false,
                _ => continue,
            };
            let bounds = self.callable_bound_nodes(def);
            if bounds.is_empty() {
                continue;
            }
            if !provable {
                return Err(self.error(d.file, bounds[0].1, UNSUPPORTED));
            }
            let mut out = Vec::with_capacity(bounds.len());
            for (subject, bound, kind) in bounds {
                let mark = self.out.types.len() as TyId;
                let term = self.callable_subject(def, subject)?;
                let c = self.lower_callable(def, term, bound, kind)?;
                self.sized_inputs(def, d.file, (c.sig, bound))?;
                // The generic view lists a bound's signature only where
                // something else interns it ([`super::callview`]).
                if c.sig >= mark && self.out.semantic.fn_records.is_some() {
                    self.out.types.hide(c.sig);
                }
                out.push(c);
            }
            match d.kind {
                DefKind::SelfType => {
                    for &m in self.out.inherent.of_impl.get(&def).into_iter().flatten() {
                        self.out.callable_members.insert(m, def);
                    }
                    self.out.impl_callables.insert(def, out.clone())
                }
                DefKind::Alias => {
                    let t = self.out.traits.assoc_of[&def] as usize;
                    let owner = self.out.traits.decls[t].def;
                    let results = &mut self.callable_supers.results;
                    results.entry(owner).or_default().push(def);
                    None
                }
                _ => self.out.fn_callables.insert(def, out.clone()),
            };
            self.callables.insert(def, out);
        }
        self.constructor_callables();
        Ok(())
    }

    /// The callable bounds `def`'s generics and where clauses write, and
    /// an associated type's own, in source order: each subject node (a
    /// parameter's generic node, a where clause's subject type or the
    /// item), bound node and kind.
    pub(super) fn callable_bound_nodes(&self, def: u32) -> Vec<(NodeId, NodeId, u8)> {
        let (file, _, item) = self.item_of(def);
        let source = &self.k.files[file as usize];
        let ast = &source.ast;
        let mut found: Vec<(NodeId, NodeId)> = Vec::new();
        if let ItemKind::TypeAlias { bounds, .. } = item.kind {
            let own = NodeId::from_index(self.k.defs[def as usize].node);
            let bounds = ast.list(bounds).iter();
            found.extend(bounds.map(|&b| (own, NodeId::from_index(b))));
        }
        for &raw in ast.list(item.generics) {
            let Some(node) =
                crate::names::walk::active(ast, &source.configured, NodeId::from_index(raw))
            else {
                continue;
            };
            if let Kind::Generic(id) = ast.node(node).kind {
                found.extend(
                    ast.list(ast.generic(id).bounds)
                        .iter()
                        .map(|&b| (node, NodeId::from_index(b))),
                );
            }
        }
        for &raw in ast.list(item.where_clause) {
            if let Kind::Where {
                subject, bounds, ..
            } = ast.node(NodeId::from_index(raw)).kind
            {
                found.extend(
                    ast.list(bounds)
                        .iter()
                        .map(|&b| (subject, NodeId::from_index(b))),
                );
            }
        }
        found
            .into_iter()
            .filter_map(|(subject, bound)| {
                Some((subject, bound, self.callable_trait_of(file, bound)?))
            })
            .collect()
    }

    /// The callable kind of bound node `bound`'s trait, when it is the
    /// prelude's `Fn`, `FnMut` or `FnOnce`.
    pub(super) fn callable_trait_of(&self, file: u32, bound: NodeId) -> Option<u8> {
        if self.k.library.fn_traits == NONE {
            return None;
        }
        let ast = &self.k.files[file as usize].ast;
        let Kind::Bound {
            value,
            maybe: false,
            ..
        } = ast.node(bound).kind
        else {
            return None;
        };
        self.k.callable_kind(self.reference(file, value, Ns::Type)?)
    }

    /// The type a callable bound of `def` is on: a type parameter, the
    /// associated type `def` itself, or the type a where-clause names
    /// (`where T::F: Fn(u8) -> u8`).
    fn callable_subject(&mut self, def: u32, subject: NodeId) -> TResult<TyId> {
        let file = self.k.defs[def as usize].file;
        let param = match self.k.files[file as usize].ast.node(subject).kind {
            Kind::Item(_) => return Ok(self.out.def_ty[def as usize]),
            Kind::Generic(_) => self.def_at.get(&node_key(file, subject.index())).copied(),
            _ => self.reference(file, subject, Ns::Type),
        };
        let term = param
            .filter(|&p| self.k.defs[p as usize].kind == DefKind::Generic)
            .and_then(|p| self.out.param_terms.get(&p).copied());
        if term.is_some() || self.semantics {
            return term.ok_or_else(|| self.error(file, subject, UNSUPPORTED));
        }
        let lifetimes = self.callable_lifetimes(def);
        let mut nodes = Vec::new();
        let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
        lower.declare(lifetimes);
        let lowered = self.lower(&mut lower, subject)?.as_canon();
        self.record_nodes(file, &nodes);
        lowered.ok_or_else(|| self.error(file, subject, UNSUPPORTED))
    }

    /// The lifetimes `def`'s callable bounds may name, with their places:
    /// an impl's bounds lower in its header's frame (recorded before the
    /// bounds are collected), a function's in its signature's.
    fn callable_lifetimes(&self, def: u32) -> Vec<(u32, u32)> {
        let traits = &self.out.traits;
        let owner = traits
            .of_def
            .get(&def)
            .or_else(|| traits.assoc_of.get(&def));
        let frame = match owner {
            Some(&t) => traits.decls[t as usize].self_def,
            None => def,
        };
        match self.impl_frames.get(&frame) {
            Some(frame) => frame.lifetimes.clone(),
            None => (self.out.generics_of(def).0.iter().enumerate())
                .filter(|(_, p)| p.def != NONE)
                .map(|(index, p)| (p.def, index as u32))
                .collect(),
        }
    }

    /// Lowers one callable bound of `def` on `term`: its last segment must
    /// be parenthesized arguments.
    fn lower_callable(
        &mut self,
        def: u32,
        term: TyId,
        bound: NodeId,
        kind: u8,
    ) -> TResult<Callable> {
        let (file, _, _) = self.item_of(def);
        let clause = self.clause_lifetimes(def, bound);
        let lifetimes = self.callable_lifetimes(def);
        let mut nodes = Vec::new();
        let sig = {
            let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
            lower.declare(lifetimes);
            self.written_callable(&mut lower, bound, clause)?
        };
        self.record_nodes(file, &nodes);
        let Some(sig) = sig.as_canon() else {
            return Err(self.error(file, bound, UNSUPPORTED));
        };
        Ok(Callable {
            subject: term,
            kind,
            sig,
            bound: node_key(file, bound.index()),
        })
    }

    /// The signature callable bound `bound` writes, where `lower` stands
    /// outside its binder; `clause` holds its where-clause's `for<..>`
    /// lifetimes.
    pub(super) fn written_callable(
        &mut self,
        lower: &mut Lower<'_>,
        bound: NodeId,
        clause: Vec<u32>,
    ) -> TResult<T> {
        let file = lower.file;
        let ast = &self.k.files[file as usize].ast;
        let Kind::Bound {
            value,
            has_binder,
            binders,
            ..
        } = ast.node(bound).kind
        else {
            unreachable!("a bound node");
        };
        // A `for<..>` binder's lifetimes are the signature's own late
        // ones, as an elided one is (`for<'a> FnMut(&'a u8)` is
        // `FnMut(&u8)`).
        if has_binder && !self.quantifiers {
            return Err(self.error(file, bound, super::traits::HIGHER_RANKED));
        }
        let mut late: Vec<u32> = match has_binder {
            true => self.binder_lifetimes(file, binders),
            false => Vec::new(),
        };
        // Its where-clause's too (`where for<'a> F: Fn(&'a u8)`).
        if has_binder && !clause.is_empty() {
            return Err(self.error(file, bound, super::quantified::NESTED));
        }
        late.extend(clause);
        let ast = &self.k.files[file as usize].ast;
        let last = match ast.node(value).kind {
            Kind::Path { segments, .. } => {
                ast.list(segments).last().map(|&s| NodeId::from_index(s))
            }
            _ => Some(value),
        };
        let Some(Kind::Applied {
            args,
            output,
            paren,
            ..
        }) = last.map(|s| ast.node(s).kind)
        else {
            return Err(self.error(file, value, UNSUPPORTED));
        };
        // `Fn<(A,)>` is unstable (rustc E0658).
        if !paren {
            return Err(self.error(file, value, ANGLE_ARGS));
        }
        let inputs: Vec<NodeId> = ast
            .list(args)
            .iter()
            .map(|&a| NodeId::from_index(a))
            .collect();
        self.lower_callable_sig(lower, value, (&inputs, output), late)
    }

    /// Callable bound `bound`'s inputs are sized, as the tuple they make
    /// must be (`F: Fn([u8])`, rustc's E0277).
    fn sized_inputs(&mut self, def: u32, file: u32, (sig, bound): (TyId, NodeId)) -> TResult<()> {
        let TyKind::Function { params, .. } = self.out.types.kind(sig) else {
            return Ok(());
        };
        let inputs: Vec<TyId> = self.out.types.list(params).to_vec();
        match inputs.into_iter().all(|t| self.sized_in(def, t)) {
            true => Ok(()),
            false => Err(self.error(file, bound, super::declpreds::ARGUMENT)),
        }
    }

    /// The `for<..>` lifetimes of `def`'s where-clause with bound `bound`.
    fn clause_lifetimes(&self, def: u32, bound: NodeId) -> Vec<u32> {
        let (file, _, item) = self.item_of(def);
        let ast = &self.k.files[file as usize].ast;
        let mut clauses = ast.list(item.where_clause).iter();
        let found = clauses.find_map(|&raw| match ast.node(NodeId::from_index(raw)).kind {
            Kind::Where {
                binders, bounds, ..
            } => (ast.list(bounds).contains(&bound.index())).then_some(binders),
            _ => None,
        });
        found.map_or(Vec::new(), |binders| self.binder_lifetimes(file, binders))
    }

    /// The callable bound a call of a `subject` value in function `def`
    /// takes: the strongest kind its bounds give it, when one signature
    /// of that kind does.
    pub(super) fn callable_bound(
        &mut self,
        def: u32,
        subject: TyId,
        arity: usize,
    ) -> Option<Callable> {
        match self.callable_bounds(def, subject, arity)[..] {
            [one] => Some(one),
            _ => None,
        }
    }

    /// The callable bounds a call of a `subject` value with `arity`
    /// arguments in function `def` may take, each signature once: those
    /// of the strongest kind among its bounds of that arity (rustc tries
    /// `Fn`, then `FnMut`, then `FnOnce`, each when a bound may hold for
    /// the call's arguments: `F: Fn(u8) + FnMut(u16, u16)` calls `f(1, 2)`
    /// through `FnMut`), or of any arity when none has it (the count
    /// mismatch is the call's).
    pub(super) fn callable_bounds(
        &mut self,
        def: u32,
        subject: TyId,
        arity: usize,
    ) -> Vec<Callable> {
        let bounds = self.callable_env(def);
        let types = &self.out.types;
        let fits = |c: &Callable| matches!(types.kind(c.sig), TyKind::Function { params, .. } if types.list(params).len() == arity);
        let own = |c: &&Callable| c.subject == subject;
        let kind = match bounds
            .iter()
            .filter(own)
            .filter(|c| fits(c))
            .map(|c| c.kind)
            .min()
        {
            Some(kind) => Some((kind, true)),
            None => bounds
                .iter()
                .filter(own)
                .map(|c| c.kind)
                .min()
                .map(|k| (k, false)),
        };
        let mut out: Vec<Callable> = Vec::new();
        let Some((kind, by_arity)) = kind else {
            return out;
        };
        for c in bounds
            .iter()
            .filter(own)
            .filter(|c| c.kind == kind && (!by_arity || fits(c)))
        {
            if !out.iter().any(|o| o.sig == c.sig) {
                out.push(*c);
            }
        }
        out
    }

    /// The callable bounds a body of `def` assumes: its own, then its
    /// impl's (a member's parameters continue its impl's), then those
    /// the traits it assumes have as supertraits.
    pub(super) fn callable_env(&mut self, def: u32) -> Vec<Callable> {
        let mut out: Vec<Callable> = self.callables.get(&def).cloned().unwrap_or_default();
        let owner = self.callable_owner(def);
        if owner != NONE {
            out.extend(self.callables.get(&owner).into_iter().flatten().copied());
        }
        let given = &self.callable_supers;
        if !given.traits.is_empty() || !given.results.is_empty() {
            out.extend(self.supertrait_callables(def).iter());
        }
        match out.iter().any(|c| self.out.types.has_projections(c.sig)) {
            true => self.decided_callables(def, out),
            false => out,
        }
    }

    /// The callable bounds `own` a body of `def` assumes, the projections
    /// its equalities decide normalized (`F: Fn(T::I) -> u8` is `F: Fn(u8)
    /// -> u8` under `T: S<I = u8>`), as rustc normalizes the environment.
    /// Computed once per body, as its supertraits' are; `own` itself while
    /// its environment normalizes.
    fn decided_callables(&mut self, def: u32, mut own: Vec<Callable>) -> Vec<Callable> {
        let generation = self.out.types.rollbacks();
        if let Some((at, found)) = self.callable_supers.decided.get(&def)
            && *at == generation
        {
            return found.to_vec();
        }
        let memo = (generation, own.clone().into());
        self.callable_supers.decided.insert(def, memo);
        // (The bounds of associated types are among these.)
        let env = self.assumptions(def);
        for c in &mut own {
            if self.sig_decided(c.sig, &env) {
                c.sig = self.normalize_keeping(c.sig, &env);
            }
        }
        let memo = (self.out.types.rollbacks(), own.clone().into());
        self.callable_supers.decided.insert(def, memo);
        own
    }

    /// Whether trait `def` has a callable supertrait of its own.
    fn bounded_by_callable(&self, def: u32) -> bool {
        if self.k.imported.contains(def) {
            let traits = &self.out.traits;
            let (a, b) = traits.supers.get(&def).copied().unwrap_or((0, 0));
            let mut own = traits.preds[a as usize..b as usize].iter();
            return own.any(|p| self.k.callable_kind(p.tref.def).is_some());
        }
        (self.self_bounds(def).iter()).any(|&(file, b)| self.callable_trait_of(file, b).is_some())
    }

    /// The least callable kind among trait `def` and its supertraits, an
    /// ordinary one, or for an async closure an async one if there is any:
    /// what a bound by it asks of a closure. Computed once per trait.
    pub(super) fn callable_super_kind(&mut self, def: u32, is_async: bool) -> Option<u8> {
        let kinds = match self.callable_supers.kinds.get(&def) {
            Some(&found) => found,
            None => {
                let mut kinds = [None::<u8>; 2];
                let mut seen: FxMap<u32, ()> = FxMap::default();
                let mut stack = vec![def];
                while let Some(t) = stack.pop() {
                    if seen.insert(t, ()).is_some() {
                        continue;
                    }
                    let lang = self.out.traits.lang_of(t);
                    let library = match self.callable_supers.traits.contains(&t) {
                        true => self.library_super_kind(t),
                        false => None,
                    };
                    let library = self.k.callable_kind(t).or(library);
                    let found = [
                        lang.and_then(Lang::callable_kind).or(library),
                        lang.and_then(Lang::async_callable_kind),
                    ];
                    for (kind, found) in kinds.iter_mut().zip(found) {
                        *kind = least(*kind, found);
                    }
                    stack.extend(self.self_supertraits(t).iter().copied());
                }
                self.callable_supers.kinds.insert(def, kinds);
                kinds
            }
        };
        kinds[1].filter(|_| is_async).or(kinds[0])
    }

    /// The least kind of the library's callable traits that bound trait
    /// `def` itself.
    fn library_super_kind(&self, def: u32) -> Option<u8> {
        if self.k.imported.contains(def) {
            let own = self.out.traits.supers_of(def);
            return own.filter_map(|p| self.k.callable_kind(p.tref.def)).min();
        }
        let bounds = self.self_bounds(def);
        let kinds = bounds
            .iter()
            .filter_map(|&(file, b)| self.callable_trait_of(file, b));
        kinds.min()
    }

    /// The callable bounds the traits function `def` assumes have as
    /// supertraits (`T: F`, or `Self` in a default body of `trait F:
    /// Fn(i32) -> i32`) and give their associated types, computed once
    /// while the type table they are interned in is not rolled back.
    fn supertrait_callables(&mut self, def: u32) -> std::rc::Rc<[Callable]> {
        let generation = self.out.types.rollbacks();
        if let Some((at, found)) = self.callable_supers.given.get(&def)
            && *at == generation
        {
            return found.clone();
        }
        let assumed = self.direct_assumptions(def);
        let mut out = self.supers_callables(&assumed);
        for a in assumed {
            out.extend(self.result_callables(a));
        }
        let out: std::rc::Rc<[Callable]> = out.into();
        let generation = self.out.types.rollbacks();
        (self.callable_supers.given).insert(def, (generation, out.clone()));
        out
    }

    /// The callable bounds application `a` gives its associated types.
    fn result_callables(&mut self, a: TraitRef) -> Vec<Callable> {
        let Some(results) = self.callable_supers.results.get(&a.def).cloned() else {
            return Vec::new();
        };
        let args = self.out.types.list(a.args);
        let regions: Vec<Region> = args.iter().map(|&r| Region::from_raw(r)).collect();
        let targs = self.out.types.list(a.targs).to_vec();
        let s = Subst {
            regions: Some(&regions),
            types: &targs,
        };
        let types = &mut self.out.types;
        let own = results.iter().flat_map(|d| self.callables[d].iter());
        own.map(|c| Callable {
            subject: types.subst(c.subject, s),
            sig: types.subst(c.sig, s),
            ..*c
        })
        .collect()
    }

    /// Checks that impl `at` defines every associated type its trait
    /// gives a callable bound as the bound needs, lifetimes included.
    pub(super) fn check_result_callables(&mut self, at: u32) -> TResult<()> {
        let imp = &self.out.traits.impls[at as usize];
        let (self_def, tref) = (imp.self_def, imp.tref);
        let Some(results) = self.callable_supers.results.get(&tref.def).cloned() else {
            return Ok(());
        };
        let own = imp.assoc.clone();
        let args = self.out.types.list(tref.args);
        let regions: Vec<Region> = args.iter().map(|&r| Region::from_raw(r)).collect();
        let targs = self.out.types.list(tref.targs).to_vec();
        let env = self.assumptions(self_def);
        for decl in results {
            let def = own.iter().find(|m| m.0 == decl).map_or(self_def, |m| m.1);
            let (file, node, _) = self.item_of(def);
            let mark = self.out.types.mark();
            let outer = self.proofs.needs.replace(Vec::new());
            let site = (file, node.index(), super::declregions::ARGUMENT_LIFETIME);
            let site = std::mem::replace(&mut self.proofs.site, site);
            let held = self.own_callables_hold(&env, self_def, decl, (&targs, &regions));
            self.proofs.site = site;
            let needs = std::mem::replace(&mut self.proofs.needs, outer).unwrap_or_default();
            let checked = match held {
                true => self.check_needs(self_def, &needs),
                false => Err(self.error(file, node, super::assoc::BOUNDS)),
            };
            self.out.types.rollback(mark);
            checked?;
        }
        Ok(())
    }

    /// The callable bounds the traits of applications `refs` have as
    /// supertraits, each on its application's subject.
    pub(super) fn supers_callables(&mut self, refs: &[TraitRef]) -> Vec<Callable> {
        let mut out = Vec::new();
        for a in refs {
            if !self.callable_supers.traits.contains(&a.def) {
                continue;
            }
            let args = self.out.types.list(a.args);
            let regions: Vec<Region> = args.iter().map(|&r| Region::from_raw(r)).collect();
            let targs = self.out.types.list(a.targs).to_vec();
            for app in self.closure_apps(a.def, &regions, &targs) {
                let Some(kind) = self.k.callable_kind(app.def) else {
                    continue;
                };
                if let &[subject, sig] = self.out.types.list(app.targs) {
                    out.push(Callable {
                        subject,
                        kind,
                        sig,
                        bound: 0,
                    });
                }
            }
        }
        out
    }

    /// The callable bounds applications `refs` of opaque type `app`'s
    /// declaration give it: each kind and signature.
    pub(super) fn opaque_callables(
        &mut self,
        app: TyId,
        mut refs: Vec<TraitRef>,
    ) -> Vec<(u8, TyId)> {
        if !self.callable_supers.traits.is_empty() {
            refs = self.close_supers(refs);
        }
        let direct = refs.iter().filter_map(|r| {
            let kind = self.k.callable_kind(r.def)?;
            match *self.out.types.list(r.targs) {
                [subject, sig] if subject == app => Some((kind, sig)),
                _ => None,
            }
        });
        let mut out: Vec<(u8, TyId)> = direct.collect();
        let given = self.supers_callables(&refs).into_iter();
        out.extend(given.filter(|c| c.subject == app).map(|c| (c.kind, c.sig)));
        out
    }

    /// The impl or trait whose parameters member `def`'s continue, or
    /// [`NONE`].
    fn callable_owner(&self, def: u32) -> u32 {
        let traits = &self.out.traits;
        if let Some(&i) = traits.impl_member.get(&def) {
            return traits.impls[i as usize].self_def;
        }
        if let Some(&t) = traits.member_of.get(&def) {
            return traits.decls[t as usize].def;
        }
        let members = self.out.inherent.members.get(&def);
        let owner = members.or_else(|| self.drops.members.get(&def));
        owner.copied().unwrap_or(NONE)
    }

    /// The callable trait definition of kind `kind` (`Fn` 0, `FnMut` 1,
    /// `FnOnce` 2).
    pub(super) fn callable_trait(&self, kind: u8) -> u32 {
        self.k.library.fn_traits + 3 * u32::from(kind)
    }

    /// The goals of `bounds`: each `subject: Kind(sig)` as an application
    /// of its callable trait over `[subject, sig]` ([`Body::select_callable`]).
    pub(super) fn callable_goals(&mut self, bounds: &[Callable]) -> Vec<TraitRef> {
        bounds
            .iter()
            .map(|c| TraitRef {
                def: self.callable_trait(c.kind),
                args: List::EMPTY,
                targs: self.out.types.intern_list(&[c.subject, c.sig]),
            })
            .collect()
    }

    /// The callable goals a use of item `def` proves: its own bounds, an
    /// inherent member's impl's and a trait member's trait's (a trait
    /// impl's are its selection's).
    pub(super) fn use_callables(&mut self, def: u32) -> Vec<TraitRef> {
        if self.callables.is_empty() {
            return Vec::new();
        }
        let mut bounds: Vec<Callable> = self.callables.get(&def).cloned().unwrap_or_default();
        let traits = &self.out.traits;
        let of_trait = traits
            .member_of
            .get(&def)
            .map(|&t| &traits.decls[t as usize].def);
        if let Some(s) = self.out.inherent.members.get(&def).or(of_trait) {
            bounds.extend(self.callables.get(s).into_iter().flatten().copied());
        }
        self.callable_goals(&bounds)
    }

    /// The callable goals selecting the impl whose `Self` is `self_def`
    /// adds as its conditions.
    pub(super) fn impl_callables(&mut self, self_def: u32) -> Vec<TraitRef> {
        let Some(bounds) = self.callables.get(&self_def).cloned() else {
            return Vec::new();
        };
        self.callable_goals(&bounds)
    }

    /// Impl method `own`'s callable bounds paired with the trait method
    /// `declared` bound that implies each under the impl's application
    /// `s` (rustc's `compare_impl_method`: a bound on the same subject of
    /// the same or a stronger kind, `Fn` before `FnMut` before `FnOnce`,
    /// whose signature equals up to regions): each pair whose signatures
    /// differ in regions, to be related invariantly. `None` when a bound
    /// follows from none (a stronger requirement). Bounds that differ as
    /// written are compared again with the projections they name as the
    /// impl defines them (`FnMut(u8)` for the trait's `FnMut(Self::V)`).
    pub(super) fn implied_callables(
        &mut self,
        declared: u32,
        own: u32,
        s: Subst<'_>,
    ) -> Option<Vec<(TyId, TyId)>> {
        let Some(mut required) = self.callables.get(&own).cloned() else {
            return Some(Vec::new());
        };
        let mut promised: Vec<Callable> =
            self.callables.get(&declared).cloned().unwrap_or_default();
        let written = self.callables_follow(&required, &promised, Some(s));
        let types = &mut self.out.types;
        let named = |c: &Callable| types.has_projections(c.sig) || types.has_projections(c.subject);
        if written.is_some() || !required.iter().chain(&promised).any(named) {
            return written;
        }
        for c in &mut promised {
            c.subject = types.subst(c.subject, s);
            c.sig = types.subst(c.sig, s);
        }
        let bounds = required.iter_mut().chain(&mut promised);
        self.as_impl_defines(own, bounds.flat_map(|c| [&mut c.subject, &mut c.sig]));
        self.callables_follow(&required, &promised, None)
    }

    /// The pairs of [`Cx::implied_callables`] of bounds `required` and
    /// `promised`, the latter under `s`. The matching types are scratch;
    /// only a kept pair's signature stays interned.
    fn callables_follow(
        &mut self,
        required: &[Callable],
        promised: &[Callable],
        s: Option<Subst<'_>>,
    ) -> Option<Vec<(TyId, TyId)>> {
        let applied = |types: &mut Types, t: TyId| s.map_or(t, |s| types.subst(t, s));
        let types = &mut self.out.types;
        let mark = types.mark();
        let erased: Vec<(TyId, u8, TyId)> = promised
            .iter()
            .map(|c| {
                let sig = applied(types, c.sig);
                (applied(types, c.subject), c.kind, types.erase_regions(sig))
            })
            .collect();
        let picks: Option<Vec<usize>> = required
            .iter()
            .map(|c| {
                let mine = types.erase_regions(c.sig);
                erased.iter().position(|&(subject, kind, sig)| {
                    subject == c.subject && kind <= c.kind && sig == mine
                })
            })
            .collect();
        types.rollback(mark);
        let mut equal = Vec::new();
        for (c, at) in required.iter().zip(picks?) {
            let theirs = applied(types, promised[at].sig);
            if theirs != c.sig {
                equal.push((c.sig, theirs));
            }
        }
        Some(equal)
    }
}

impl Body<'_, '_> {
    /// Selects the callable goal `subject: Kind(sig)` (`kind` 0 `Fn`, 1
    /// `FnMut`, 2 `FnOnce`). An assumption of the body (its function's or
    /// its impl's bound on the same subject, of a kind at least as strong:
    /// rustc's `Fn: FnMut: FnOnce`) meets it by its signature. Otherwise a
    /// safe function item or pointer implements every kind with its own
    /// signature, and `&F` (`&mut F`) the kinds `F: Fn` (`F: FnMut`) gives
    /// (the library's reference impls). Signatures meet as type checking
    /// unifies function pointers: their regions and binders are the region
    /// check's. A met goal binds the bound's output (`F: FnMut(A) -> B`
    /// with an unbound `B`), as rustc's projection of `FnOnce::Output`.
    pub(super) fn select_callable(&mut self, kind: u8, subject: T, sig: T) -> Outcome {
        self.select_callable_at(kind, subject, sig, None)
    }

    /// [`Body::select_callable`] for a goal at `node`, whose closure
    /// subject's kind is checked there.
    pub(super) fn select_callable_at(
        &mut self,
        kind: u8,
        subject: T,
        sig: T,
        node: Option<NodeId>,
    ) -> Outcome {
        // A goal through a reference (`&F: FnOnce` of `F: Fn`) marks the
        // closure kind it needs ([`super::closure::VIA_REFERENCE`]).
        let via = kind & super::closure::VIA_REFERENCE;
        let kind = kind & !super::closure::VIA_REFERENCE;
        let env = self.cx.callable_env(self.def);
        let mut found: Option<Callable> = None;
        let mut many = false;
        for &c in env.iter().filter(|c| c.kind <= kind) {
            self.inf.probe();
            let ok = self
                .inf
                .unify(T::canon(c.subject), subject, &self.cx.out.types)
                .is_ok();
            self.inf.rollback();
            match found {
                _ if !ok => {}
                None => found = Some(c),
                Some(f) if f.subject == c.subject && f.sig == c.sig => {}
                Some(_) => many = true,
            }
        }
        // Bounds of other signatures are candidates whose inputs the
        // goal's may meet; its output is the selection's projection
        // (`call-argument-context/multiple-call-inputs`: `f(7u8)` for `F:
        // Fn(u8) -> u8 + Fn(u16) -> u16`; an unsuffixed literal selects
        // neither, `let x: u8 = f(7)` neither).
        if many {
            if matches!(self.view(subject), View::Var(_)) {
                return Outcome::Ambiguous;
            }
            found = None;
            for &c in env.iter().filter(|c| c.kind <= kind) {
                if found.is_some_and(|f| f.subject == c.subject && f.sig == c.sig)
                    || !self.inputs_may_meet(c, subject, sig)
                {
                    continue;
                }
                if found.is_some() {
                    return Outcome::Ambiguous;
                }
                found = Some(c);
            }
            if found.is_none() {
                return Outcome::Failed;
            }
        }
        if let Some(c) = found {
            let _ = self
                .inf
                .unify(T::canon(c.subject), subject, &self.cx.out.types);
            return self.callable_signature(T::canon(c.sig), sig);
        }
        if let Some(outcome) = self.select_callable_object(kind, subject, sig) {
            return outcome;
        }
        match self.view(subject) {
            View::Var(_) => Outcome::Ambiguous,
            View::FnItem(_, item_sig, _) => self.callable_signature(item_sig, sig),
            View::Function { .. } => self.callable_signature(subject, sig),
            View::Closure(id) => self.select_closure((id, subject), kind | via, sig, node),
            View::Rigid => self.select_opaque_callable(kind, subject, sig),
            View::Reference(false, _, inner) => {
                self.select_callable_at(super::closure::VIA_REFERENCE, inner, sig, node)
            }
            View::Reference(true, _, inner) if kind > 0 => {
                self.select_callable_at(1 | super::closure::VIA_REFERENCE, inner, sig, node)
            }
            _ => Outcome::Failed,
        }
    }

    /// Whether bound `c` is a candidate for callable goal `subject:
    /// K(sig)`: its subject and inputs may meet the goal's (regions are
    /// the region checker's).
    fn inputs_may_meet(&mut self, c: Callable, subject: T, sig: T) -> bool {
        let TyKind::Function { params: own, .. } = self.cx.out.types.kind(c.sig) else {
            return false;
        };
        let View::Function { params, .. } = self.view(sig) else {
            return false;
        };
        let own: Vec<TyId> = self.cx.out.types.list(own).to_vec();
        if self.inf.child_count(params, &self.cx.out.types) != own.len() {
            return false;
        }
        self.inf.probe();
        let mut ok = self
            .inf
            .unify(T::canon(c.subject), subject, &self.cx.out.types)
            .is_ok();
        for (at, &p) in own.iter().enumerate() {
            let input = self.inf.child(params, &self.cx.out.types, at);
            ok = ok
                && self
                    .inf
                    .unify(T::canon(p), input, &self.cx.out.types)
                    .is_ok();
        }
        self.inf.rollback();
        ok
    }

    /// The message of failed callable goal `Self: K<fn(A) -> R>` in the
    /// reference's order, where the kind is not the cause: a subject with
    /// no validated `FnOnce<A>` implementation fails the bound's output
    /// projection (`&C` of a closure that is not `Fn`, a parameter with no
    /// such bound, an unsafe function, other inputs:
    /// `receiver-adapters/reference-shared-mut-reject`,
    /// `callable-results/missing-callable`); one whose output is not `R`
    /// is a type mismatch (`erased-callables/wrong-output`).
    pub(super) fn callable_failure(&mut self, def: u32, targs: &[T]) -> Option<&'static str> {
        self.cx.k.callable_kind(def)?;
        let (&subject, &sig) = (targs.first()?, targs.get(1)?);
        let View::Function { params, .. } = self.view(sig) else {
            return None;
        };
        let count = self.inf.child_count(params, &self.cx.out.types);
        let inputs: Vec<T> = (0..count)
            .map(|at| self.inf.child(params, &self.cx.out.types, at))
            .collect();
        self.inf.probe();
        let output = self.inf.new_var(super::infer::VarKind::General);
        let open = self.inf.function(0, &inputs, output, false);
        let once = self.select_callable_at(2, subject, open, None);
        let exact = once == Outcome::Proved
            && self.select_callable_at(2, subject, sig, None) == Outcome::Proved;
        self.inf.rollback();
        // A quantified signature (`for<'a> FnMut(&'a T)`) fails as the
        // trait obligation (`abstract-callable-inputs/mismatch`: `get` for
        // `&I::Item`; `by(x, get)` for `x: u8`; a `&dyn FnMut(&u16)`); so
        // does an input naming a projection the body cannot normalize
        // against an opaque type's other input, which it leaves undecided
        // (`flatten-helper-outputs/wrong-input`: `I::Item` for `u16`). One
        // against another projection (`by-ref-fold/opponents-wrong-input`:
        // an opaque `FnMut(B, J::Item)` for `FnMut(B, I::Item)`), or with
        // no candidate (`opponents-missing-bound-explicit`: a parameter
        // without the bound), fails the output projection.
        if once == Outcome::Failed {
            if self.inf.binders(sig, &self.cx.out.types) > 0 {
                return None;
            }
            if self.undecided_inputs(subject, &inputs) {
                return None;
            }
            // (So does one of a type nothing decides.)
            if inputs.iter().any(|&t| self.general_open(t)) {
                return None;
            }
        }
        match once {
            Outcome::Failed => Some(super::declproof::PROJECTION_VALIDATED),
            // (So does a quantified signature's other output.)
            Outcome::Proved if !exact && self.inf.binders(sig, &self.cx.out.types) == 0 => {
                Some(super::INCOMPATIBLE)
            }
            _ => None,
        }
    }

    /// Whether a callable bound of opaque `subject` has an input naming no
    /// projection where `inputs` names one ([`Body::callable_failure`]).
    fn undecided_inputs(&mut self, subject: T, inputs: &[T]) -> bool {
        let sigs = self.opaque_callable_sigs(subject).unwrap_or_default();
        sigs.into_iter().any(|(_, own)| {
            let View::Function { params, .. } = self.view(own) else {
                return false;
            };
            let count = self.inf.child_count(params, &self.cx.out.types);
            inputs.iter().take(count).enumerate().any(|(at, &t)| {
                let own = self.inf.child(params, &self.cx.out.types, at);
                self.names_projection(t) && !self.names_projection(own)
            })
        })
    }

    fn names_projection(&mut self, t: T) -> bool {
        self.resolve(t)
            .is_some_and(|ty| self.cx.out.types.has_projections(ty))
    }

    /// Whether function signature `actual` meets callable signature
    /// `sig` (binding `sig`'s variables when it does); an unsafe one
    /// implements no callable trait.
    fn callable_signature(&mut self, actual: T, sig: T) -> Outcome {
        if matches!(
            self.view(actual),
            View::Function {
                is_unsafe: true,
                ..
            }
        ) {
            return Outcome::Failed;
        }
        self.inf.probe();
        let ok = self.inf.unify(actual, sig, &self.cx.out.types).is_ok();
        self.inf.rollback();
        if !ok {
            return Outcome::Failed;
        }
        let _ = self.inf.unify(actual, sig, &self.cx.out.types);
        Outcome::Proved
    }

    /// Whether a subject no callable condition of impl `self_def` accepts
    /// stands in its place under the impl's variables `vars` (`K(3u8)` of
    /// `impl<F: Fn(u8) -> u8> K<F>`, or a closure of other inputs): an
    /// open one decides nothing. Run in a probe.
    pub(super) fn callables_refuted(&mut self, self_def: u32, vars: &[T]) -> bool {
        for p in self.cx.impl_callables(self_def) {
            let Some(kind) = self.cx.k.callable_kind(p.def) else {
                continue;
            };
            let items: Vec<TyId> = self.cx.out.types.list(p.targs).to_vec();
            let mark = self.inf.projections.len();
            let goal: Vec<T> = items
                .into_iter()
                .map(|t| self.inf.instantiate(&mut self.cx.out.types, t, vars))
                .collect();
            if matches!(self.view(goal[0]), View::Var(_)) {
                continue;
            }
            if self.inf.projections.len() > mark {
                self.normalize_in_probe(mark);
            }
            if self.select_callable(kind, goal[0], goal[1]) == Outcome::Failed {
                return true;
            }
        }
        false
    }

    /// Whether a callable condition of impl `self_def` under its
    /// variables `vars` fails with its signature's own regions
    /// placeholders ([`callable_leaks`], rustc's leak check while
    /// probing): `impl<F: FnMut(&u8) -> &'static u8> S<F>` does not apply
    /// to `S<fn(&u8) -> &u8>` (`scoped-lookup/static-result-
    /// unsatisfied`). An unresolved subject or signature decides nothing;
    /// the check's types are scratch.
    pub(super) fn callables_fail(&mut self, self_def: u32, vars: &[T]) -> bool {
        let Some(bounds) = self.cx.callables.get(&self_def).cloned() else {
            return false;
        };
        let mark = self.cx.out.types.mark();
        let mut fails = false;
        for c in bounds {
            let subject = self
                .inf
                .instantiate(&mut self.cx.out.types, c.subject, vars);
            let actual = match self.view(subject) {
                View::FnItem(_, sig, _) => sig,
                View::Function { .. } => subject,
                View::Closure(id) if self.outlived_input(c.sig, (id, subject)) => {
                    fails = true;
                    break;
                }
                View::Closure(id) => self.closure_sig_of(id, subject),
                _ => continue,
            };
            let sig = self.inf.instantiate(&mut self.cx.out.types, c.sig, vars);
            if let (Some(actual), Some(sig)) = (self.complete(actual), self.complete(sig))
                && callable_leaks(&self.cx.out.types, sig, actual)
            {
                fails = true;
                break;
            }
        }
        self.cx.out.types.rollback(mark);
        if self.sem.method_probe && self.cx.semantics {
            self.callable_probe_types(self_def, vars, fails);
        }
        fails
    }

    /// Whether an input of closure `id` (of type `subject`) is not known
    /// yet where callable signature `sig` has a lifetime of its own, which
    /// one type cannot name for every call (`K(|x| 3u8).r()` of `impl<F:
    /// Fn(&u8) -> u8> K<F>`).
    fn outlived_input(&mut self, sig: TyId, (id, subject): (u32, T)) -> bool {
        let TyKind::Function { params, .. } = self.cx.out.types.kind(sig) else {
            return false;
        };
        let own = self.closure_sig_of(id, subject);
        let View::Function { params: inputs, .. } = self.view(own) else {
            return false;
        };
        let count = self.inf.child_count(inputs, &self.cx.out.types);
        (0..count.min(self.cx.out.types.list(params).len())).any(|at| {
            let input = self.inf.child(inputs, &self.cx.out.types, at);
            let types = &self.cx.out.types;
            let late = super::quantified::names_own(types, types.list(params)[at]);
            late && matches!(self.view(input), View::Var(_))
        })
    }

    /// Binds what the callable conditions of impl `self_def` under its
    /// variables `vars` decide (an output parameter no header names,
    /// `impl<B, F: FnMut(u8) -> B> Tr for W<F>`), as the impl's
    /// associated equalities bind theirs ([`Body::bind_impl_equalities`]),
    /// `depth` substitutions down.
    pub(super) fn bind_impl_callables(&mut self, self_def: u32, vars: &[T], depth: u32) {
        for p in self.cx.impl_callables(self_def) {
            let Some(kind) = self.cx.k.callable_kind(p.def) else {
                continue;
            };
            let items: Vec<TyId> = self.cx.out.types.list(p.targs).to_vec();
            let mark = self.inf.projections.len();
            let goal: Vec<T> = items
                .into_iter()
                .map(|t| self.inf.instantiate(&mut self.cx.out.types, t, vars))
                .collect();
            if !matches!(self.view(goal[0]), View::Var(_)) {
                self.normalize_condition(mark, depth);
                let _ = self.select_callable(kind, goal[0], goal[1]);
            }
        }
    }

    /// Normalizes the projections a condition's instantiation brought
    /// (from `mark` on, one substitution below `depth`) before the
    /// condition is selected, as rustc normalizes an impl's nested
    /// obligations: `F: FnMut(I::Item) -> Option<B>` for `I = Counter` is
    /// `FnMut(u8) -> Option<B>` when a closure meets it, so `|a| a` fails
    /// it rather than binding `Option<B>` to the pending `I::Item`
    /// (`premise-results/output-not-option`). One without a normal form
    /// yet stays pending.
    fn normalize_condition(&mut self, mark: usize, depth: u32) {
        for at in mark..self.inf.projections.len() {
            self.inf.projections[at].depth = depth + 1;
            self.normalize_closed(at);
        }
    }

    /// Unifies pending projection `at`'s variable with its normal form
    /// when its inputs are known and it has one; it stays pending, to
    /// settle as before ([`Body::settle_projection`]).
    fn normalize_closed(&mut self, at: usize) {
        let q = self.inf.projections[at].clone();
        if q.done || q.targs.iter().any(|&t| self.has_vars(t)) {
            return;
        }
        let outer = self.projection_pick.take();
        let normal = self.normalize_one(&q);
        self.projection_pick = outer;
        if let Some(t) = normal {
            let _ = self.inf.unify(q.var, t, &self.cx.out.types);
        }
    }

    /// Normalizes the pending projections over known inputs that
    /// callable signature `sig` names before a closure meets it: a
    /// selected impl's condition `F: FnMut(I::Item) -> Option<B>` names
    /// `<Counter as Source>::Item` ([`Body::normalize_condition`]).
    pub(super) fn normalize_named(&mut self, sig: T) {
        let mut vars = Vec::new();
        self.unbound_vars(sig, &mut vars);
        for var in vars {
            if let Some(at) = self.inf.pending_projection_of(var) {
                self.normalize_closed(at);
            }
        }
    }
}

/// The first existential slot of a signature's own regions in
/// [`callable_leaks`], above every body inference region.
const OWN_SLOTS: u32 = 1 << 27;

/// Whether function signature `actual` fails callable signature `sig`
/// (structurally equal up to regions) when `sig`'s own regions are
/// placeholders and `actual`'s own regions free
/// ([`super::quantified::placeholders_hold`]): `fn(&u8) -> &u8` meets no
/// `for<'a> FnMut(&'a u8) -> &'static u8`, whose output would need `'a`
/// to be `'static`. Regions of other binders are rigid.
pub fn callable_leaks(types: &Types, sig: TyId, actual: TyId) -> bool {
    let (
        TyKind::Function {
            params: p,
            result: r,
            ..
        },
        TyKind::Function {
            params: q,
            result: s,
            ..
        },
    ) = (types.kind(sig), types.kind(actual))
    else {
        return false;
    };
    let mut stack: Vec<(TyId, TyId, u32)> = vec![(r, s, 0)];
    stack.extend(
        types
            .list(p)
            .iter()
            .zip(types.list(q))
            .map(|(&x, &y)| (x, y, 0)),
    );
    // `depth` function binders below the signature's own. The actual's
    // own regions are existentials apart from the body's inference
    // regions, which stay free (`static-result-receiver`: `for<'a>
    // fn(&'a u8) -> &'1 u8` meets `FnMut(&u8) -> &'static u8`).
    let open = |r: Region, depth: u32, placeholder: bool| match r.as_bound() {
        Some((d, i)) if d == depth && placeholder => Region::bound(super::quantified::QDEPTH, i),
        Some((d, i)) if d == depth => Region::var(OWN_SLOTS + i),
        _ => r,
    };
    let mut needs: Vec<(Region, Region)> = Vec::new();
    let mut pair = |a: Region, b: Region, depth: u32| {
        let (a, b) = (open(a, depth, true), open(b, depth, false));
        needs.push((a, b));
        needs.push((b, a));
    };
    region_pairs(types, stack, &mut pair);
    !super::quantified::placeholders_hold(&needs, &[])
}

impl Cx<'_> {
    /// Records, while a use's trait goal selects an impl under its types
    /// `types` and lifetimes `regions` (slots of the use,
    /// [`super::useneeds`]), what its callable conditions `bounds` require
    /// (a used function's, where they name projections): each
    /// subject's signature (a function item's or a pointer's, through
    /// shared references) equals the condition's, the condition's own
    /// regions placeholders of the use, the subject's own existentials
    /// ([`crate::regions::Rx::callable_eq`] for a path's bounds; rustc:
    /// `S<fn(&'static u8) -> bool>: Tr` under `impl<F: for<'a> Fn(&'a u8)
    /// -> bool> Tr for S<F>` is not general enough). A parameter's
    /// signature is the replayed body's callable bound on it of a kind at
    /// least as strong (its lifetimes the body's, `bound(0, j)`). Nested
    /// binders match as the typer unified them.
    pub(super) fn callable_condition_needs(
        &mut self,
        env: &[TraitRef],
        bounds: &[Callable],
        (types, regions): (&[TyId], &[Region]),
        closed: bool,
    ) {
        let given = (!regions.is_empty()).then_some(regions);
        for &c in bounds {
            let s = Subst {
                regions: given,
                types,
            };
            let (mut subject, mut kind) = (self.out.types.subst(c.subject, s), c.kind);
            // A where-clause's projection (`T::F: Fn(&u8)`).
            subject = self.normalize_keeping(subject, env);
            while let TyKind::Reference {
                mutable: false,
                referent,
                ..
            } = self.out.types.kind(subject)
            {
                (subject, kind) = (referent, 0);
            }
            let actual = match self.out.types.kind(subject) {
                TyKind::FnItem { sig, .. } => sig,
                TyKind::Function { .. } => subject,
                TyKind::Closure { .. } => match self.out.marked_signature(subject) {
                    Some(sig) => sig,
                    None => continue,
                },
                TyKind::Opaque { .. } => match self.out.opaque_signature(kind, subject) {
                    Some(sig) => sig,
                    None => continue,
                },
                TyKind::Param { .. } | TyKind::Projection { .. } => {
                    match (self.out.use_callables.iter())
                        .find(|e| e.kind <= kind && e.subject == subject)
                    {
                        Some(e) => e.sig,
                        None => continue,
                    }
                }
                _ => continue,
            };
            let sig = self.out.types.subst(c.sig, s);
            let fresh = |cx: &mut Self| {
                cx.proofs.existentials =
                    (cx.proofs.existentials + 1) % super::quantified::EXISTENTIAL;
                Region::var(super::quantified::EXISTENTIAL + cx.proofs.existentials)
            };
            let own: Vec<Region> = match self.out.types.kind(actual) {
                TyKind::Function { binders, .. } => (0..binders).map(|_| fresh(self)).collect(),
                _ => continue,
            };
            // The condition's own regions are placeholders. Its inputs and
            // output normalize once opened: an assumption's value names
            // the body's lifetimes (`T: Sequence<Item = &'a u8>`).
            let theirs: Vec<Region> = match self.out.types.kind(sig) {
                TyKind::Function { binders, .. } => (0..u32::from(binders))
                    .map(|i| Region::bound(super::quantified::QDEPTH, i))
                    .collect(),
                _ => continue,
            };
            let mut pairs = Vec::new();
            let (wanted, found) = (self.condition_parts(sig), self.condition_parts(actual));
            for (x, y) in wanted.into_iter().zip(found) {
                let x = self.out.types.open_binder(x, &theirs);
                let x = self.normalize_keeping(x, env);
                let y = self.out.types.open_binder(y, &own);
                let y = self.normalize_keeping(y, env);
                callable_pairs(&self.out.types, (x, y), &mut pairs);
            }
            // A closed goal's condition is the reference's closed dispatch,
            // blamed at the body (one naming a region or parameter at the
            // use).
            let site = self.proofs.site;
            if closed {
                self.proofs.site.2 = super::declregions::CLOSED_DISPATCH;
            }
            for (a, b) in pairs {
                self.need(
                    super::declregions::RNode::Region(a),
                    super::declregions::RNode::Region(b),
                );
            }
            self.proofs.site = site;
        }
    }

    /// Signature `sig`'s result and inputs.
    fn condition_parts(&self, sig: TyId) -> Vec<TyId> {
        match self.out.types.kind(sig) {
            TyKind::Function { params, result, .. } => {
                let params = self.out.types.list(params).iter().copied();
                std::iter::once(result).chain(params).collect()
            }
            _ => Vec::new(),
        }
    }
}

/// Whether `ty`, `depth` function binders deep, names no type parameter
/// and no region its own function binders do not bind (`'static`
/// included; a function item by its arguments, not its signature): a
/// use goal of such types is the reference's closed dispatch (`S<fn
/// item>` and `S<fn(&u8) -> &u8>` are; `S<fn(&'static u8)>`, `S<F>` and
/// `S<&'r fn item>` are not).
pub(super) fn closed_type(types: &Types, ty: TyId, depth: u32) -> bool {
    if types.has_params(ty) {
        return false;
    }
    let bound = |r: Region| r.as_bound().is_some_and(|(d, _)| d < depth);
    let raws = |l: List| {
        types
            .list(l)
            .iter()
            .all(|&raw| bound(Region::from_raw(raw)))
    };
    let all = |l: List, depth: u32| types.list(l).iter().all(|&t| closed_type(types, t, depth));
    match types.kind(ty) {
        TyKind::Reference {
            region, referent, ..
        } => bound(region) && closed_type(types, referent, depth),
        TyKind::Function { params, result, .. } => {
            all(params, depth + 1) && closed_type(types, result, depth + 1)
        }
        TyKind::FnItem { args, targs, .. } => {
            (args == types.item_marker || raws(args)) && all(targs, depth)
        }
        TyKind::Adt { args, targs, .. }
        | TyKind::Projection { args, targs, .. }
        | TyKind::Opaque { args, targs, .. } => raws(args) && all(targs, depth),
        TyKind::Tuple(items) => all(items, depth),
        TyKind::Array { elem, .. }
        | TyKind::ArrayN { elem, .. }
        | TyKind::Slice(elem)
        | TyKind::Pointer { pointee: elem, .. } => closed_type(types, elem, depth),
        _ => true,
    }
}

/// The region equalities (both directions) by which a part `x` of a
/// callable condition's signature equals `y` of its subject's
/// (structurally equal up to regions); regions of nested binders match
/// as unified.
fn callable_pairs(types: &Types, (x, y): (TyId, TyId), out: &mut Vec<(Region, Region)>) {
    let open = |r: Region, depth: u32| match r.as_bound() {
        Some((d, _)) if d < depth => None,
        Some((d, i)) => Some(Region::bound(d - depth, i)),
        None => Some(r),
    };
    let mut pair = |a: Region, b: Region, depth: u32| {
        if let (Some(a), Some(b)) = (open(a, depth), open(b, depth))
            && a != b
        {
            out.push((a, b));
            out.push((b, a));
        }
    };
    region_pairs(types, vec![(x, y, 0)], &mut pair);
}

/// Calls `pair` on the regions at the same places of the types of
/// `stack`, equal up to regions, and how many binders below them they are.
fn region_pairs(
    types: &Types,
    mut stack: Vec<(TyId, TyId, u32)>,
    pair: &mut dyn FnMut(Region, Region, u32),
) {
    while let Some((x, y, depth)) = stack.pop() {
        if !types.has_regions(x) && !types.has_regions(y) {
            continue;
        }
        match (types.kind(x), types.kind(y)) {
            (
                TyKind::Reference {
                    region: a,
                    referent: x,
                    ..
                },
                TyKind::Reference {
                    region: b,
                    referent: y,
                    ..
                },
            ) => {
                pair(a, b, depth);
                stack.push((x, y, depth));
            }
            (
                TyKind::Adt {
                    args: a, targs: x, ..
                },
                TyKind::Adt {
                    args: b, targs: y, ..
                },
            )
            | (
                TyKind::Projection {
                    args: a, targs: x, ..
                },
                TyKind::Projection {
                    args: b, targs: y, ..
                },
            )
            | (
                TyKind::Opaque {
                    args: a, targs: x, ..
                },
                TyKind::Opaque {
                    args: b, targs: y, ..
                },
            )
            | (
                TyKind::Closure {
                    args: a, targs: x, ..
                },
                TyKind::Closure {
                    args: b, targs: y, ..
                },
            ) => {
                for (&r, &s) in types.list(a).iter().zip(types.list(b)) {
                    pair(Region::from_raw(r), Region::from_raw(s), depth);
                }
                stack.extend(
                    types
                        .list(x)
                        .iter()
                        .zip(types.list(y))
                        .map(|(&x, &y)| (x, y, depth)),
                );
            }
            (
                TyKind::Dynamic {
                    shape,
                    args: a,
                    targs: x,
                    region: p,
                },
                TyKind::Dynamic {
                    args: b,
                    targs: y,
                    region: q,
                    ..
                },
            ) => {
                pair(p, q, depth);
                let inner = depth + types.object_level(types.list(shape));
                for (&r, &s) in types.list(a).iter().zip(types.list(b)) {
                    pair(Region::from_raw(r), Region::from_raw(s), inner);
                }
                let items = types.list(x).iter().zip(types.list(y));
                stack.extend(items.map(|(&x, &y)| (x, y, inner)));
            }
            (TyKind::Tuple(x), TyKind::Tuple(y)) => {
                stack.extend(
                    types
                        .list(x)
                        .iter()
                        .zip(types.list(y))
                        .map(|(&x, &y)| (x, y, depth)),
                );
            }
            (
                TyKind::Function {
                    params: x,
                    result: r,
                    ..
                },
                TyKind::Function {
                    params: y,
                    result: s,
                    ..
                },
            ) => {
                stack.extend(
                    types
                        .list(x)
                        .iter()
                        .zip(types.list(y))
                        .map(|(&x, &y)| (x, y, depth + 1)),
                );
                stack.push((r, s, depth + 1));
            }
            (TyKind::Array { elem: x, .. }, TyKind::Array { elem: y, .. })
            | (TyKind::ArrayN { elem: x, .. }, TyKind::ArrayN { elem: y, .. })
            | (TyKind::Slice(x), TyKind::Slice(y))
            | (TyKind::Pointer { pointee: x, .. }, TyKind::Pointer { pointee: y, .. }) => {
                stack.push((x, y, depth))
            }
            _ => {}
        }
    }
}
