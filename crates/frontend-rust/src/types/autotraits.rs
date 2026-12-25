//! Builtin auto traits: `Send`, `Sync` and `Unpin` of `marker`,
//! `UnwindSafe` and `RefUnwindSafe` of `panic`.
//!
//! Each published one is a trait declaration without source
//! ([`super::traits::TraitDecl::auto`]): bounds, impls and goals name it
//! as they name a source auto trait, and a type without an
//! implementation of its own meets it through its components
//! ([`super::autoproof`]'s and [`super::declproof`]'s structural proofs).
//! The library's own implementations are the component rules of
//! [`library_rule`]: raw pointers are neither `Send` nor `Sync`, a shared
//! reference is `Send` when its referent is `Sync`, references and raw
//! pointers are `Unpin`, a mutable reference is not `UnwindSafe` and a
//! shared reference or raw pointer is when its pointee is
//! `RefUnwindSafe`. An explicit implementation (only of a local nominal
//! type, without arguments or members, with the trait's safety) replaces
//! the nominal family's structural proof.

use super::generics::ParamDecl;
use super::traits::TraitRef;
use super::ty::{List, Region, Subst, TyId, TyKind, Types};
use super::{Cx, TResult, TypeError};
use crate::names::library::{
    AUTO_REF_UNWIND_SAFE, AUTO_SEND, AUTO_SYNC, AUTO_UNPIN, AUTO_UNWIND_SAFE,
};
use crate::names::{FxMap, NONE, walk};
use crate::syntax::{Item, ItemKind, NodeId};

/// A goal's group, trait and complete arguments, and whether it was fresh.
pub type Commit = (u32, u32, Box<[TyId]>, bool);

/// An impl and the declared and own definitions of one of its members.
type MemberResult = (u32, u32, u32);

pub const NEGATIVE: &str = "negative trait implementations require trait coherence";
pub const UNCONSTRAINED_TARGET: &str = "impl type and const parameters must constrain its target";
pub const MEMBERS: &str = "auto or negative trait implementations cannot declare members";
const LOCAL: &str = "auto trait implementations require a local nominal type";
const LEAK_CYCLE: &str = "cycle in opaque hidden-type proof dependencies";
const STATIC_SYNC: &str = "shared static type must implement Sync";

/// Whether builtin auto trait `index` is an `unsafe` trait.
pub fn is_unsafe_auto(index: usize) -> bool {
    matches!(index, AUTO_SEND | AUTO_SYNC)
}

/// What the library's implementations say of a builtin auto trait goal
/// on a pointer or reference: it fails, it holds, or it is a goal of
/// another builtin auto trait on the pointee.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    Fails,
    Holds,
    /// The pointee meets builtin auto trait index `.0`.
    Pointee(usize),
}

/// The library implementation of builtin auto trait `index` for pointer
/// or reference kind `kind`, if one replaces the structural proof.
pub fn library_rule(index: usize, kind: TyKind) -> Option<Rule> {
    match (index, kind) {
        (AUTO_SEND | AUTO_SYNC, TyKind::Pointer { .. }) => Some(Rule::Fails),
        (AUTO_SEND, TyKind::Reference { mutable: false, .. }) => Some(Rule::Pointee(AUTO_SYNC)),
        (AUTO_UNPIN, TyKind::Pointer { .. } | TyKind::Reference { .. }) => Some(Rule::Holds),
        (AUTO_UNWIND_SAFE, TyKind::Reference { mutable: true, .. }) => Some(Rule::Fails),
        (AUTO_UNWIND_SAFE, TyKind::Reference { .. } | TyKind::Pointer { .. }) => {
            Some(Rule::Pointee(AUTO_REF_UNWIND_SAFE))
        }
        _ => None,
    }
}

/// The pointee of a pointer or reference kind.
pub fn pointee(kind: TyKind) -> TyId {
    match kind {
        TyKind::Pointer { pointee, .. } => pointee,
        TyKind::Reference { referent, .. } => referent,
        _ => NONE,
    }
}

/// The state of a body's committed auto trait conditions.
#[derive(Default)]
pub struct AutoCommits {
    /// Per commit group of an auto trait impl's conditions, the
    /// committing goal's own group, trait and complete arguments, and
    /// whether that goal was fresh: a condition equal to one of its
    /// committed ancestors closes a coinductive cycle
    /// ([`super::body::Body::auto_ancestor`]).
    pub commits: FxMap<u32, Commit>,
    /// The group of the goal being selected ([`super::body::Goal::group`]).
    pub group: u32,
    /// Per commit group of an impl's conditions, where it lies below a
    /// use's own goal.
    pub nesting: FxMap<u32, Nesting>,
    /// The nesting of the conditions the impl being committed pushes.
    pub level: u32,
    /// The serials of committed auto trait conditions naming their impl's
    /// lifetimes ([`names_impl_lifetime`]): each is a goal no other
    /// equals.
    pub fresh_goals: FxMap<u32, ()>,
    /// Whether the goal being selected is such a condition (committed,
    /// or a probe's: [`super::body::Body::impl_conditions`]).
    pub fresh: bool,
    /// The search's proofs that lean on an active goal.
    pub(super) provisional: super::provisional::Provisional,
}

/// The place of an impl's conditions below a use's own goal.
#[derive(Clone, Copy)]
pub struct Nesting {
    /// How many commits lie between them
    /// ([`super::body::Body::condition_nesting`]).
    pub level: u32,
    /// That goal, if its trait takes no arguments.
    pub root: Option<(u32, super::infer::T)>,
}

/// What an opaque application says of an auto trait ([`Cx::leaked_hidden`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leaked {
    Holds,
    Fails,
    Hidden(TyId),
}

/// An auto trait goal a body proved while a structural proof reached an
/// opaque application whose hidden type was not settled (its defining
/// body unchecked, or awaiting its own such proofs): proved again once
/// the defining bodies are ([`Cx::check_leaking`]).
pub struct Leak {
    /// The body's function.
    pub body: u32,
    /// The defining functions the proof waited on, in the order it met
    /// them.
    pub owners: Vec<u32>,
    pub def: u32,
    pub targs: Vec<TyId>,
    pub file: u32,
    pub node: NodeId,
    /// The body's failure of the goal.
    pub error: TypeError,
}

/// Auto trait leakage through opaque types (rustc's: an opaque type
/// meets an auto trait its hidden type meets). A goal reaching an opaque
/// application of a defining body not yet settled holds for now and is
/// recorded; once its body is checked the driver checks each such
/// defining body (ahead of definition order, as rustc's queries do) and
/// proves the goals again. A defining body still awaiting its proofs (or
/// the body itself) is a cycle.
#[derive(Default)]
pub struct Leaks {
    /// The bodies checked or awaiting their recorded proofs.
    pub active: FxMap<u32, ()>,
    /// The bodies checked ahead of definition order.
    pub early: FxMap<u32, ()>,
    /// The definition-order body being checked: those before it are.
    pub next: u32,
    /// The recorded goals of the bodies checked since the driver took
    /// them.
    pub records: Vec<Leak>,
    /// The defining functions of unsettled opaque applications the
    /// structural proofs met since cleared.
    pub found: Vec<u32>,
    /// The recorded goals, per body.
    pub keys: FxMap<(u32, u32, Box<[TyId]>), ()>,
    /// The impl members `(impl, trait member, own)` whose trait results'
    /// bounds held only while an implementation's hidden type waited on
    /// its unchecked body: checked again after the bodies
    /// ([`Cx::check_waiting_results`]).
    pub results: Vec<(u32, u32, u32)>,
}

/// A checked body awaiting its recorded goals ([`Cx::check_leaking`]).
pub struct LeakFrame {
    def: u32,
    records: Vec<Leak>,
    /// The defining bodies still to settle, each with the goal that
    /// waits on it.
    queue: std::collections::VecDeque<(u32, usize)>,
    /// The goals proved again so far.
    proved: usize,
}

/// Whether trait application `tref`, an impl condition over the impl's
/// `count` lifetime parameters (`bound(0, i)`), names one of them: each
/// selection of the impl instantiates them afresh, so such an auto trait
/// condition never repeats a goal and closes no coinductive cycle
/// (rustc's fulfillment: `impl<'a> Unpin for W<'a> where W<'a>: Unpin`
/// overflows, E0275).
pub fn names_impl_lifetime(types: &Types, tref: TraitRef, count: u32) -> bool {
    use super::ty::{List, Region};
    if count == 0 {
        return false;
    }
    let own = |r: Region, depth: u32| r.as_bound().is_some_and(|(d, i)| d == depth && i < count);
    let raws = |l: List, depth: u32| {
        types
            .list(l)
            .iter()
            .any(|&raw| own(Region::from_raw(raw), depth))
    };
    if raws(tref.args, 0) {
        return true;
    }
    let mut stack: Vec<(TyId, u32)> = types.list(tref.targs).iter().map(|&t| (t, 0)).collect();
    while let Some((t, depth)) = stack.pop() {
        if !types.has_regions(t) {
            continue;
        }
        match types.kind(t) {
            TyKind::Reference {
                region, referent, ..
            } => {
                if own(region, depth) {
                    return true;
                }
                stack.push((referent, depth));
            }
            TyKind::Adt { args, targs, .. }
            | TyKind::Projection { args, targs, .. }
            | TyKind::Opaque { args, targs, .. } => {
                if raws(args, depth) {
                    return true;
                }
                stack.extend(types.list(targs).iter().map(|&x| (x, depth)));
            }
            TyKind::FnItem { targs, .. } => {
                stack.extend(types.list(targs).iter().map(|&x| (x, depth)))
            }
            TyKind::Function { params, result, .. } => {
                stack.extend(types.list(params).iter().map(|&x| (x, depth + 1)));
                stack.push((result, depth + 1));
            }
            TyKind::Tuple(items) => stack.extend(types.list(items).iter().map(|&x| (x, depth))),
            TyKind::Array { elem, .. }
            | TyKind::ArrayN { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pointer { pointee: elem, .. } => {
                stack.push((elem, depth));
            }
            _ => {}
        }
    }
    false
}

impl Cx<'_> {
    /// Declares builtin auto trait `def`'s generics: its `Self` alone.
    pub(super) fn declare_builtin_self(&mut self, def: u32, own: ParamDecl) {
        let first = self.out.params.len() as u32;
        self.out.param_terms.insert(def, own.term);
        self.out.params.push(own);
        self.out.param_defaults.push(NONE);
        self.out.generics.entry(def).or_default().params = (first, first + 1);
    }

    /// The published builtin auto trait of index `index`, if any.
    pub fn auto_def(&self, index: usize) -> u32 {
        self.k.library.autos[index]
    }

    /// What opaque application `id<targs>` says of auto trait
    /// `trait_def`: it holds without a hidden type (a declared bound, or
    /// waiting on an unsettled defining body, recorded in
    /// [`Leaks::found`]), it fails (a trait result over a rigid `Self`:
    /// no impl's implementation is known, rustc E0277), or the hidden
    /// type it meets the trait through. A trait result over a concrete
    /// `Self` is its impl's implementation, else (the impl keeps the
    /// default body) that body's hidden type.
    pub(super) fn leaked_hidden(
        &mut self,
        trait_def: u32,
        id: u32,
        (args, targs): (super::ty::List, super::ty::List),
    ) -> Leaked {
        let decl = &self.out.opaques.decls[id as usize];
        if decl.refs.iter().any(|r| r.def == trait_def) {
            return Leaked::Holds;
        }
        if decl.trait_result {
            let owner = decl.owner;
            let types = &self.out.types;
            let self_ty = types.list(targs).first().copied().unwrap_or(NONE);
            if self_ty == NONE
                || matches!(
                    types.kind(self_ty),
                    TyKind::Param { .. } | TyKind::Opaque { .. } | TyKind::Projection { .. }
                )
            {
                // Rigid: an assumption selects it, no hidden type known
                // (rustc E0277); absent one, a blanket impl may (kept).
                let blanket = self.out.traits.member_of.get(&owner).is_some_and(|&d| {
                    self.out
                        .traits
                        .has_blanket(self.out.traits.decls[d as usize].def)
                });
                return if blanket {
                    Leaked::Holds
                } else {
                    Leaked::Fails
                };
            }
            let app = self.out.types.intern(TyKind::Opaque { id, args, targs });
            match self.out.select_trait_result(app) {
                Some(Some(found)) => return Leaked::Hidden(found),
                // The impl keeps the default body: its hidden type below.
                Some(None) if self.has_body(owner) => {}
                _ => return Leaked::Holds,
            }
        }
        let decl = &self.out.opaques.decls[id as usize];
        let (owner, hidden, view) = (decl.owner, decl.hidden, decl.view_hidden);
        if hidden == NONE || self.leaks.active.contains_key(&owner) {
            if !self.leaks.found.contains(&owner) {
                self.leaks.found.push(owner);
            }
            return Leaked::Holds;
        }
        let items: Vec<TyId> = self.out.types.list(targs).to_vec();
        // The view's hidden type names the application's captured
        // lifetime: each of its regions is the use's argument there, as
        // rustc's least member choice is (`local-marker-unpaid`: `W<'a>`
        // meets `unsafe impl<'a: 'static> Send` only for a `'static`
        // use; `disjoint-marker-unpaid`: two results capturing `use<'a>`
        // and `use<'b>` each name their own; too). With several captures
        // the view does not tell which (`cp1`-`cp3`): the erased type.
        if view != NONE && self.out.types.list(args).len() == 1 {
            let regions: Vec<Region> = self
                .out
                .types
                .list(args)
                .iter()
                .map(|&r| Region::from_raw(r))
                .collect();
            return Leaked::Hidden(self.out.types.subst(
                view,
                super::ty::Subst {
                    regions: Some(&regions),
                    types: &items,
                },
            ));
        }
        Leaked::Hidden(self.out.types.subst(
            hidden,
            super::ty::Subst {
                regions: None,
                types: &items,
            },
        ))
    }

    /// Checks function body `def`, then the defining bodies its recorded
    /// goals waited on, then those goals again. Iterative: a chain of
    /// bodies each waiting on the next nests one frame per body.
    pub(super) fn check_leaking(
        &mut self,
        scratch: &mut super::body::Scratch,
        def: u32,
    ) -> TResult<()> {
        let mut frames = vec![self.begin_leaking(scratch, def)?];
        while let Some(top) = frames.last_mut() {
            // The defining bodies a goal waits on first: their errors
            // precede the goals'.
            if let Some((owner, at)) = top.queue.pop_front() {
                if self.leaks.active.contains_key(&owner) {
                    let leak = &top.records[at];
                    return Err(self.error(leak.file, leak.node, LEAK_CYCLE));
                }
                if owner < self.leaks.next || self.leaks.early.contains_key(&owner) {
                    continue;
                }
                self.leaks.early.insert(owner, ());
                let frame = self.begin_leaking(scratch, owner)?;
                frames.push(frame);
                continue;
            }
            let Some(leak) = top.records.get(top.proved) else {
                self.leaks.active.remove(&top.def);
                frames.pop();
                continue;
            };
            self.leaks.found.clear();
            let env = self.assumptions(leak.body);
            let waits = self.closure_owed.waits;
            let held = self.holds_settled(leak, &env)?;
            if !self.leaks.found.is_empty() {
                // Its hidden types name further unsettled ones.
                let at = top.proved;
                top.queue
                    .extend(self.leaks.found.drain(..).map(|owner| (owner, at)));
                continue;
            }
            if !held {
                let top = frames.pop().expect("the checked body");
                return Err(self.owed_failure(&top.records[top.proved]));
            }
            // A hidden closure's environment is not stated yet.
            if self.closure_owed.waits != waits {
                let (targs, error) = (leak.targs.clone(), leak.error.clone());
                (self.closure_owed)
                    .defer_goal(leak.body, leak.def, targs, leak.file, leak.node, error);
            }
            top.proved += 1;
        }
        Ok(())
    }

    /// Whether goal `leak`, which its body's solver let hold for now,
    /// holds under the body's assumptions `env`. The signatures of the
    /// closures it names are settled, so `<C as FnOnce<A>>::Output` is
    /// closure `C`'s result, as a concrete selection has it (`Fut: Send`
    /// of `impl<F: Fn() -> Fut, Fut: Send> Svc for G<F>` at `G(|| async
    /// {})`: `Fut` is the body, whose components prove it).
    pub(super) fn holds_settled(&mut self, leak: &Leak, env: &[TraitRef]) -> TResult<bool> {
        self.out.records.enter_body(leak.body);
        let outer = std::mem::replace(&mut self.out.concrete_outputs, true);
        let outer_use_site = std::mem::replace(&mut self.proofs.use_site, true);
        let held = self.proves(env, leak.def, &leak.targs, &[], 0, leak.file, leak.node);
        self.proofs.use_site = outer_use_site;
        self.out.concrete_outputs = outer;
        self.out.records.enter_body(NONE);
        held
    }

    /// The function item type method call `node` picked. (Only a failing
    /// crate asks, before the facts are sorted.)
    fn picked_callee(&self, file: u32, node: u32) -> Option<TyId> {
        let key = crate::names::node_key(file, node);
        self.out.facts.iter().find_map(|&(k, fact)| match fact {
            super::Fact::Method { callee, .. } if k == key => Some(callee),
            _ => None,
        })
    }

    /// The method that method call `node` picked.
    pub(super) fn picked_method(&self, file: u32, node: u32) -> Option<u32> {
        match self.out.types.kind(self.picked_callee(file, node)?) {
            TyKind::FnItem { def, .. } => Some(def),
            _ => None,
        }
    }

    /// The failure of goal `leak`, proved again after its body. One the
    /// picked method's own trait or impl states refutes a dot call's
    /// pick, as it does where the goal fails at the pick (`W(c).x()` of
    /// `impl<F: Send> J for W<F>`); the method's where-clauses do not.
    pub(super) fn owed_failure(&mut self, leak: &Leak) -> TypeError {
        use super::method::{NO_INHERENT_METHOD, NO_METHOD};
        let mut error = leak.error.clone();
        let callee = self.picked_callee(leak.file, leak.node.index());
        let Some(TyKind::FnItem { def, targs, .. }) = callee.map(|c| self.out.types.kind(c)) else {
            return error;
        };
        let targs = self.out.types.list(targs).to_vec();
        if let Some(t) = self.out.traits.trait_of_member(def) {
            if t.def == leak.def && targs.starts_with(&leak.targs) {
                error.message = NO_METHOD;
            }
        } else if let Some(&owner) = self.out.inherent.members.get(&def) {
            let own = super::ty::Subst {
                regions: None,
                types: &targs,
            };
            for at in 0..self.out.traits.preds_of(owner).len() {
                let p = self.out.traits.preds_of(owner)[at].tref;
                let items = self.out.types.list(p.targs).to_vec();
                if p.def == leak.def
                    && items.len() == leak.targs.len()
                    && (items.iter().zip(&leak.targs))
                        .all(|(&t, &g)| self.out.types.subst(t, own) == g)
                {
                    error.message = NO_INHERENT_METHOD;
                }
            }
        }
        error
    }

    /// Checks again, once every body is, the impl members whose trait
    /// results' bounds waited on an unchecked implementation (rustc's
    /// `compare_impl_method` reveals it: `fn m(&self) -> impl Sized { 0 as
    /// *const u8 }` for a trait's `-> impl Send`, E0277).
    pub(super) fn check_waiting_results(&mut self) -> TResult<()> {
        let waiting = std::mem::take(&mut self.leaks.results);
        let (failed, unstated) = self.keep_results(waiting)?;
        self.closure_owed.results = unstated;
        failed.map_or(Ok(()), Err)
    }

    /// Checks the impl members `results` ([`Leaks::results`]): the first
    /// failure, and those that held only while a closure waited for its
    /// environment, or a generated body for what its suspensions hold
    /// ([`super::capture::Owed::results`]).
    pub(super) fn keep_results(
        &mut self,
        results: Vec<MemberResult>,
    ) -> TResult<(Option<super::TypeError>, Vec<MemberResult>)> {
        let mut unstated = Vec::new();
        for (at, declared, own) in results {
            let (self_def, tref) = {
                let imp = &self.out.traits.impls[at as usize];
                (imp.self_def, imp.tref)
            };
            let waits = self.closure_owed.waits;
            let mark = self.out.types.mark();
            let kept = self.keeps_promise(self_def, declared, own, tref);
            self.out.types.rollback(mark);
            self.leaks.found.clear();
            if let Some(broken) = kept? {
                let (file, node, _) = self.item_of(own);
                let failed = self.error(file, node, broken);
                return Ok((Some(failed), unstated));
            }
            if self.closure_owed.waits != waits {
                unstated.push((at, declared, own));
            }
        }
        Ok((None, unstated))
    }

    /// Checks function body `def` (awaiting its recorded goals).
    fn begin_leaking(
        &mut self,
        scratch: &mut super::body::Scratch,
        def: u32,
    ) -> TResult<LeakFrame> {
        self.leaks.active.insert(def, ());
        self.out.library_types.body = self.out.types.len() as u32;
        // A member's bounds on its owner's parameters hold in its body
        // only.
        self.assume_environment(def);
        self.out.records.enter_body(def);
        let checked = super::body::check_function(self, scratch, def);
        self.out.records.enter_body(NONE);
        checked?;
        let records = std::mem::take(&mut self.leaks.records);
        let queue = records
            .iter()
            .enumerate()
            .flat_map(|(at, leak)| leak.owners.iter().map(move |&owner| (owner, at)))
            .collect();
        Ok(LeakFrame {
            def,
            records,
            queue,
            proved: 0,
        })
    }

    /// Requires the type of each static that threads share (not `mut`, not
    /// foreign, not `#[thread_local]`) to be `Sync`, in definition order, at
    /// the item (rustc's wfcheck; the reference checks it after the trait
    /// declarations and before dyn compatibility and the impls). Without a
    /// published `Sync` no impl, bound or object names it: the structural walk
    /// alone decides. A source client's `Sync` is its source core's, whose
    /// impls the impl checks index: its statics are checked after them
    /// (`late`, `static COUNTER: AtomicUsize` through `unsafe impl<T:
    /// AtomicPrimitive> Sync for Atomic<T>`).
    pub(super) fn check_static_sync(&mut self, late: bool) -> TResult<()> {
        // A source core's statics owe its own `sync` trait (its `unsafe
        // impl Sync` declarations hold).
        let sync = match self.k.library.autos[AUTO_SYNC] {
            NONE => self
                .out
                .traits
                .lang_trait(super::traits::Lang::Sync)
                .unwrap_or(NONE),
            sync => sync,
        };
        let imported = sync != NONE && self.k.imported.contains(sync);
        if imported != late {
            return Ok(());
        }
        let solver = sync != NONE && (imported || !self.impls_naming(sync).is_empty());
        // The walks' finished parameter-free components, shared by the
        // statics (rustc caches a global goal's evaluation): N statics over
        // one wide aggregate walk it once.
        let mut proved: FxMap<TyId, ()> = FxMap::default();
        for def in self.k.own_defs() {
            let d = &self.k.defs[def as usize];
            if d.kind != crate::names::DefKind::Static
                || d.file == NONE
                || d.flags & crate::names::DEF_THREAD_LOCAL != 0
                || self.k.foreign.contains_key(&def)
            {
                continue;
            }
            let (file, node, item) = self.item_of(def);
            let ty = self.out.def_ty[def as usize];
            if ty == NONE || !matches!(item.kind, ItemKind::Static { mutable: false, .. }) {
                continue;
            }
            // A `no_core` crate's static owes the `sync` language trait
            // (rustc's `require_lang_item`), before any body.
            if self.lacks_source_lang(super::opcall::LANG_SYNC) {
                return Err(self.error(file, node, super::opcall::SYNC_MISSING));
            }
            let held = match solver {
                true => None,
                false => self.static_sync_walk(ty, sync == NONE, &mut proved),
            };
            let held = match held {
                Some(held) => held,
                // An unpublished `Sync`'s walk stopped at a projection: its
                // normal form's walk (one still stopping holds).
                None if sync == NONE => {
                    let signature = std::mem::replace(&mut self.ready.signature, true);
                    let normal = self.normalize_assuming(ty, &[]);
                    self.ready.signature = signature;
                    self.static_sync_walk(normal, true, &mut proved) != Some(false)
                }
                None => {
                    // Before the impls are indexed, a goal readies its
                    // trait's impls on demand, as a signature's does.
                    let signature = std::mem::replace(&mut self.ready.signature, true);
                    let mut held = self.proves(&[], sync, &[ty], &[], 0, file, node);
                    // A selected impl's bounds name traits whose impls are
                    // not ready yet (core's `unsafe impl<T:
                    // AtomicPrimitive> Sync for Atomic<T>`): they are made
                    // ready, as a use's selection does, and the goal tried
                    // again.
                    if matches!(held, Ok(false)) && !self.ready.indexed {
                        let impls = self.impls_naming(sync);
                        held = self
                            .ready_selected_bounds(&impls)
                            .and_then(|()| self.proves(&[], sync, &[ty], &[], 0, file, node));
                    }
                    self.ready.signature = signature;
                    held?
                }
            };
            if !held {
                return Err(self.error(file, node, STATIC_SYNC));
            }
        }
        Ok(())
    }

    /// Whether static type `ty` is `Sync` when no impl names `Sync`, by a
    /// structural walk that interns nothing (the earlier stages' views
    /// number every interned type): an aggregate's fields are walked under
    /// a frame of its arguments. An object is not `Sync` when `unnamed`
    /// (no source names `Sync`). `None` leaves it to the solver: an object
    /// otherwise, a projection or a walk past the component budget.
    /// A static's type is global (no parameter, only `'static`), so rustc
    /// evaluates it as one query: a component nested 128 levels below it
    /// overflows (E0275; `struct S0(u8)`, `S{i}(S{i-1})`: `E<'static>`
    /// holding `&'a S124` is `Sync`, `&'a S125` overflows at `S0`).
    /// A component in `proved` (an earlier walk finished it) holds within
    /// the limit, as rustc's cached evaluation does; this walk adds the
    /// parameter-free components it finishes.
    fn static_sync_walk(
        &self,
        ty: TyId,
        unnamed: bool,
        proved: &mut FxMap<TyId, ()>,
    ) -> Option<bool> {
        use super::autoproof::{AUTO_COMPONENTS, AUTO_DEPTH};
        let types = &self.out.types;
        // Per aggregate visit, its arguments and the frame they are under.
        let mut frames: Vec<(super::ty::List, u32)> = Vec::new();
        // Each component with its frame and the nesting it has left, or
        // (`room` DONE) the end of a parameter-free component's subtree.
        const DONE: u32 = u32::MAX;
        let mut stack: Vec<(TyId, u32, u32)> = vec![(ty, NONE, AUTO_DEPTH)];
        let mut seen: FxMap<(TyId, u32), ()> = FxMap::default();
        while let Some((t, frame, room)) = stack.pop() {
            if room == DONE {
                proved.insert(t, ());
                continue;
            }
            if room == 0 {
                return Some(false);
            }
            if seen.len() > AUTO_COMPONENTS {
                return None;
            }
            let frame = if types.has_params(t) { frame } else { NONE };
            if (frame == NONE && proved.contains_key(&t)) || seen.insert((t, frame), ()).is_some() {
                continue;
            }
            if frame == NONE {
                stack.push((t, NONE, DONE));
            }
            match types.kind(t) {
                TyKind::Never
                | TyKind::Prim(_)
                | TyKind::FnItem { .. }
                | TyKind::Function { .. } => {}
                TyKind::Pointer { .. } => return Some(false),
                TyKind::Dynamic { .. } if unnamed => return Some(false),
                TyKind::Reference { referent: e, .. }
                | TyKind::Array { elem: e, .. }
                | TyKind::ArrayN { elem: e, .. }
                | TyKind::Slice(e) => stack.push((e, frame, room - 1)),
                TyKind::Tuple(items) => {
                    stack.extend(types.list(items).iter().map(|&x| (x, frame, room - 1)))
                }
                // A field's parameter is its argument at the field's level.
                TyKind::Param { index, .. } => {
                    let &(targs, parent) = frames.get(frame as usize)?;
                    stack.push((*types.list(targs).get(index as usize)?, parent, room));
                }
                TyKind::Adt { def, targs, .. } if def == self.out.records.phantom_data => {
                    let items = types.list(targs);
                    stack.extend(items.iter().map(|&x| (x, frame, room - 1)));
                }
                TyKind::Adt { def, targs, .. } => {
                    let a = self.out.records.adts[*self.out.records.of_def.get(&def)? as usize];
                    frames.push((targs, frame));
                    let at = frames.len() as u32 - 1;
                    for v in a.first..a.first + a.count {
                        stack.extend(
                            self.out
                                .records
                                .variant_fields(v)
                                .iter()
                                .map(|f| (f.ty, at, room - 1)),
                        );
                    }
                }
                _ => return None,
            }
        }
        Some(true)
    }

    /// Rejects a bound naming a builtin auto trait with generic
    /// arguments (`T: Send<u8>`), at its path.
    pub(super) fn check_auto_bound_args(&self, file: u32, bound: NodeId) -> TResult<()> {
        let ast = &self.k.files[file as usize].ast;
        let crate::syntax::Kind::Bound { value, .. } = ast.node(bound).kind else {
            return Ok(());
        };
        if !self.path_args(file, value).is_empty() {
            return Err(self.error(file, value, super::generics::TRAIT_ARGS));
        }
        Ok(())
    }

    /// Rejects an impl of a builtin auto trait whose path writes generic
    /// arguments (at the path) or that declares members (at the impl).
    pub(super) fn check_auto_impl_syntax(
        &self,
        file: u32,
        node: NodeId,
        path: NodeId,
        item: &Item,
    ) -> TResult<()> {
        if !self.path_args(file, path).is_empty() {
            return Err(self.error(file, path, super::generics::TRAIT_ARGS));
        }
        let ItemKind::Impl { items, .. } = item.kind else {
            return Ok(());
        };
        let source = &self.k.files[file as usize];
        let ast = &source.ast;
        if ast
            .list(items)
            .iter()
            .any(|&raw| walk::active(ast, &source.configured, NodeId::from_index(raw)).is_some())
        {
            return Err(self.error(file, node, MEMBERS));
        }
        Ok(())
    }

    /// Rejects an impl of a builtin auto trait whose target is not a
    /// local nominal type (an array, reference, tuple, primitive or
    /// parameter; an alias counts as its target), at the impl.
    pub(super) fn check_auto_impl_target(
        &self,
        file: u32,
        node: NodeId,
        tref: TraitRef,
    ) -> TResult<()> {
        let types: &Types = &self.out.types;
        let local = types
            .list(tref.targs)
            .first()
            .is_some_and(|&t| match types.kind(t) {
                TyKind::Adt { def, .. } => self.k.defs[def as usize].file != NONE,
                _ => false,
            });
        match local {
            true => Ok(()),
            false => Err(self.error(file, node, LOCAL)),
        }
    }
}

impl super::Typed {
    /// Whether concrete type `ty` meets auto trait `def`: by the published
    /// traits' pointer rules, else, when an impl of the trait names the
    /// type's head, by the one that matches under its conditions, else by
    /// each component (fields under the aggregate's arguments, normalized);
    /// an object by its listed traits, an opaque type by its bounds or
    /// hidden type. A goal met again holds, as auto traits are coinductive.
    /// A parameter, a projection, a closure or aggregate not stated yet and
    /// a walk past rustc's component budget are assumed to hold. The other
    /// conditions of an impl are asked `depth` levels deep
    /// ([`Self::goal_may_hold`]).
    pub fn auto_holds(&mut self, def: u32, ty: TyId, depth: u32) -> bool {
        let autos = self.traits.library_autos;
        let mut seen: FxMap<(u32, TyId), ()> = FxMap::default();
        let mut stack = vec![(def, ty)];
        let mut kids: Vec<TyId> = Vec::new();
        while let Some((def, t)) = stack.pop() {
            if seen.len() > super::autoproof::AUTO_COMPONENTS {
                return true;
            }
            if seen.insert((def, t), ()).is_some() {
                continue;
            }
            let kind = self.types.kind(t);
            let rule = (autos.iter().position(|&d| d == def)).and_then(|i| library_rule(i, kind));
            match rule {
                Some(Rule::Fails) => return false,
                Some(Rule::Holds) => continue,
                Some(Rule::Pointee(index)) => {
                    stack.push((autos[index], pointee(kind)));
                    continue;
                }
                None => {}
            }
            if matches!(kind, TyKind::Dynamic { .. }) && self.object_meets_auto(def, t) {
                continue;
            }
            let head = super::traits::head_key(&self.types, t);
            if head.is_some() && self.traits.relevant(def, head) {
                match self.auto_impl_holds(def, t, depth, &mut stack) {
                    true => continue,
                    false => return false,
                }
            }
            kids.clear();
            match kind {
                TyKind::Tuple(list) => kids.extend_from_slice(self.types.list(list)),
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                    kids.push(elem)
                }
                TyKind::Pointer { pointee: e, .. } | TyKind::Reference { referent: e, .. } => {
                    kids.push(e)
                }
                TyKind::Adt { def, args, targs } => {
                    self.auto_fields(def, args, targs, &mut kids);
                }
                TyKind::Closure { id, targs, .. } => {
                    let shape = self.types.closures[id as usize];
                    if shape.copy_fields {
                        let fields = self.types.closure_fields(id, targs);
                        let held = (shape.generated)
                            .and_then(|_| self.types.closure_witnesses(id, targs))
                            .unwrap_or(List::EMPTY);
                        kids.extend_from_slice(self.types.list(fields));
                        kids.extend_from_slice(self.types.list(held));
                    }
                }
                TyKind::Opaque { id, targs, .. } => {
                    let decl = &self.opaques.decls[id as usize];
                    if decl.refs.iter().any(|r| r.def == def) {
                        continue;
                    }
                    // A trait result: its impl's implementation, else the
                    // default body's hidden type.
                    let items: Vec<TyId> = self.types.list(targs).to_vec();
                    kids.extend(match decl.trait_result {
                        true => self.resolve_trait_result(t, false),
                        false => (self.opaques).applied(&mut self.types, t, &items, false),
                    });
                }
                TyKind::Dynamic { .. } | TyKind::Foreign { .. } => return false,
                _ => {}
            }
            stack.extend(kids.iter().rev().map(|&k| (def, k)));
        }
        true
    }

    /// Whether the impl of auto trait `def` that matches `ty` has
    /// conditions that hold; those on auto traits join `goals`. An impl
    /// that names the type's head rules out its structural proof, so
    /// without a match the goal fails.
    fn auto_impl_holds(
        &mut self,
        def: u32,
        ty: TyId,
        depth: u32,
        goals: &mut Vec<(u32, TyId)>,
    ) -> bool {
        for (imp, args) in self.matching_impls(def, &[ty]) {
            let self_def = self.traits.impls[imp as usize].self_def;
            let (start, end) = (self.traits.pred_range.get(&self_def)).map_or((0, 0), |&r| r);
            let clauses: Vec<TraitRef> = (start..end)
                .map(|at| self.traits.preds[at as usize].tref)
                .collect();
            let (autos, others): (Vec<TraitRef>, Vec<TraitRef>) = clauses
                .into_iter()
                .partition(|c| self.traits.is_auto(c.def));
            let holds = self.callables_may_hold(self_def, &args)
                && (others.into_iter())
                    .all(|c| self.clause_may_hold(imp, c, &args, depth + 1, None));
            if !holds {
                continue;
            }
            for clause in autos {
                let subject = self.types.list(clause.targs)[0];
                let under = Subst {
                    regions: None,
                    types: &args,
                };
                let subject = self.types.subst(subject, under);
                goals.push((clause.def, self.settled(subject)));
            }
            return true;
        }
        false
    }

    /// Adds the components of aggregate `def` over `args` and `targs`: a
    /// `PhantomData`'s argument, else its fields' normal types.
    fn auto_fields(&mut self, def: u32, args: List, targs: List, kids: &mut Vec<TyId>) {
        if def == self.adts.phantom_data {
            kids.extend_from_slice(self.types.list(targs));
            return;
        }
        let Some(&at) = self.adts.of_def.get(&def) else {
            return;
        };
        let regions: Vec<Region> = (self.types.list(args).iter())
            .map(|&r| Region::from_raw(r))
            .collect();
        let targs: Vec<TyId> = self.types.list(targs).to_vec();
        let a = self.adts.adts[at as usize];
        for v in a.first..a.first + a.count {
            for at in 0..self.adts.variant_fields(v).len() {
                let field = self.adts.variant_fields(v)[at].ty;
                let under = Subst {
                    regions: Some(&regions),
                    types: &targs,
                };
                let field = self.types.subst(field, under);
                kids.push(self.normalize(field));
            }
        }
    }
}
