//! Method calls and trait member paths.
//!
//! A dot call `recv.name(args)` considers each built-in dereference of the
//! receiver's type, and at each the value, shared-borrow and
//! mutable-borrow adjustments in that order; after the final dereference
//! an array also converts to a slice. At each adjusted receiver,
//! inherent methods of a local aggregate precede methods of the
//! parameter bounds whose `Self` is that type, which precede methods of
//! the traits in lexical scope. A candidate applies when its declared
//! receiver type (its owner's parameters fresh) unifies with the adjusted
//! receiver and, for a lexical trait, the trait may hold for the
//! resulting `Self`; every candidate is tried in an inference probe
//! ([`super::infer::Infer::probe`]), so only the selected one publishes
//! equations. The selection records the callee function item and the
//! adjustment ([`super::Fact::Method`]); the trait goal and the callee's
//! own predicates become body goals ([`super::solve`]).
//!
//! A value path names a trait member directly (`Trait::f`), through a
//! qualified path (`<T as Trait>::f`), or relative to a type (`T::f`,
//! `Self::f`, `<T>::f`, `S::f` after its inherent members). Its function
//! item carries `[Self, trait args.., own args..]`; the path's reference
//! becomes the trait member, so later phases see a generic function item,
//! and instance selection resolves it to the impl's member or the
//! trait's default body ([`crate::monomorphization`]).

use std::rc::Rc;

use super::body::{Body, PFact};
use super::infer::{Shape, T, VarKind, View};
use super::semantic::Arguments;
use super::solve::ScopeSet;
use super::traits::TraitRef;
use super::ty::{Region, Subst, TyId, TyKind};
use super::unstable::{Named, Unready};
use super::{Cx, TResult, UNSUPPORTED};
use crate::metadata::{HEAD_SKIP_ARRAY, HEAD_SKIP_BOXED_SLICE};
use crate::names::{DefKind, FxMap, NONE, Ns, ScopeKind};
use crate::syntax::{Kind, ListId, NodeId};

pub const NO_METHOD: &str = "no applicable method for this receiver";
pub const NO_INHERENT_METHOD: &str = "no applicable inherent method for this receiver";
/// The method is missing from an aggregate receiver.
const NO_NAMED_METHOD: &str = "no inherent method with this name";
/// The method is missing from another receiver.
const NO_NOMINAL_METHOD: &str = "receiver has no inherent nominal method";
/// A method receiver's autoref or reborrow record: the reference lists a
/// body's receiver coercions before its other coercions (projection:
/// `k(&0u8); 0u8.f();` records `f`'s autoref first), the prefix stripped
/// as the body ends ([`super::RegionRecord::rank`]).
pub(super) const RECEIVER_SAME: &str = "receiver:same-shape";
pub(super) const RECEIVER_UNSIZE: &str = "receiver:array-to-slice";
pub const AMBIGUOUS_METHOD: &str = "multiple applicable methods for this receiver";
pub const NO_TRAIT_METHOD: &str = "no applicable trait method for this prefix";
/// A type-relative member no trait of the crate declares (the
/// unresolved value path: `bool::MAX`, `<[u8; 3]>::len`).
pub(super) const MISSING_VALUE: &str = "missing value resolution";
pub const AMBIGUOUS_TRAIT: &str = "multiple applicable trait methods";
pub const NO_SUCH_METHOD: &str = "qualified trait has no such method";
const NO_PREPARED_TYPE: &str = "qualified trait has no prepared associated type";
const AMBIGUOUS_SHORTHAND: &str =
    "ambiguous shorthand associated type; qualify the intermediate type";
const METHOD_KIND: &str = "method argument has the wrong generic kind";
/// The most receiver dereferences a probe considers.
pub(super) const MAX_DEREFS: usize = 64;

/// Where a selected method came from.
pub use super::semantic::Origin;

/// One applicable method: the method and how its owner applies.
#[derive(Clone, Copy, Debug)]
pub(super) struct Cand {
    pub(super) method: u32,
    pub(super) origin: Origin,
    /// A bound candidate's assumption index in the body's environment.
    assume: u32,
}

impl Cx<'_> {
    /// The edition of position `offset` of unit `file`
    /// ([`crate::expand::editions`]).
    pub(super) fn edition_at(&self, file: u32, offset: u32) -> crate::edition::Edition {
        self.expansion.edition_at(self.k, file, offset)
    }

    /// Trait `def`'s `#[rustc_skip_during_method_dispatch(..)]` flags
    /// ([`HEAD_SKIP_ARRAY`], [`HEAD_SKIP_BOXED_SLICE`]; core's
    /// `IntoIterator`), read on demand for a by-value array or boxed slice
    /// probe step.
    pub(super) fn skip_dispatch(&self, def: u32) -> u8 {
        if self.k.imported.contains(def) {
            return self.k.imported.trait_flags(def) & (HEAD_SKIP_ARRAY | HEAD_SKIP_BOXED_SLICE);
        }
        let d = self.k.defs[def as usize];
        let Some(source) = self.k.files.get(d.file as usize) else {
            return 0;
        };
        // [`Cx::wrappers`] holds every attributed item's owner, so an
        // unattributed trait costs one lookup.
        let wrapper = self
            .wrappers
            .get(&crate::names::node_key(d.file, d.node))
            .copied();
        let Some(attrs) = wrapper.and_then(|w| {
            self.expansion
                .effective_attrs(&source.ast, &source.text, d.file, w)
                .ok()
        }) else {
            return 0;
        };
        crate::names::walk::dispatch_skips(|word| {
            crate::names::walk::lists_word(
                &source.ast,
                &source.text,
                &attrs,
                "rustc_skip_during_method_dispatch",
                word,
            )
        })
    }
}

impl Cx<'_> {
    /// Whether function `def` declares a `self` receiver.
    pub fn has_receiver(&self, def: u32) -> bool {
        if let Some(flags) = self.imported_member_flags(def) {
            return flags & crate::metadata::MEMBER_RECEIVER != 0;
        }
        if self.is_library_member(def) || self.is_library_trait_member(def) {
            return true;
        }
        // A library impl's method stated without syntax (`next`,
        // `into_iter`) takes its receiver, as does an imported member
        // whose provider declared one.
        if self.k.defs[def as usize].file == NONE {
            return self.out.traits.impl_member.contains_key(&def)
                || self.out.inherent.receivers.contains_key(&def);
        }
        declares_receiver(self.k, def)
    }

    /// The source traits visible from `scope`: its bindings and its
    /// enclosing scopes' up to the module, and `_` imports. Memoized per
    /// scope, so nested scopes share their parents' sets.
    pub fn traits_in_scope(&mut self, scope: u32) -> Rc<ScopeSet> {
        if let Some(found) = self.scope_traits.get(&scope) {
            return found.clone();
        }
        let k = self.k;
        let mut chain = Vec::new();
        let mut s = scope;
        while s != NONE && (s as usize) < k.scopes.len() {
            if self.scope_traits.contains_key(&s) {
                break;
            }
            chain.push(s);
            if k.scopes[s as usize].kind == ScopeKind::Module {
                s = NONE;
                break;
            }
            s = k.scopes[s as usize].parent;
        }
        let mut inherited: Rc<ScopeSet> = match s {
            NONE => {
                let module = chain.last().map_or(NONE, |&m| k.scopes[m as usize].module);
                Rc::new(self.prelude_traits(module))
            }
            s => self.scope_traits.get(&s).cloned().unwrap_or_default(),
        };
        for &s in chain.iter().rev() {
            let own = self.scope_own_traits(s);
            if own.iter().any(|t| !inherited.pos.contains_key(t)) {
                let mut set = ScopeSet {
                    list: inherited.list.clone(),
                    pos: inherited.pos.clone(),
                };
                for t in own {
                    set.add(t);
                }
                inherited = Rc::new(set);
            }
            self.scope_traits.insert(s, inherited.clone());
        }
        inherited
    }

    /// The traits a scope binds itself (type namespace) or imports as `_`.
    fn scope_own_traits(&mut self, s: u32) -> Vec<u32> {
        let k = self.k;
        let mut out = ScopeSet::default();
        if let Some(&(first, _)) = k.scope_bindings.get(s as usize) {
            let mut at = first;
            while at != NONE {
                let b = &k.bindings[at as usize];
                if b.ns == Ns::Type && self.is_user_trait(b.def) {
                    out.add(b.def);
                }
                at = k.binding_next[at as usize];
            }
        }
        // A procedural macro's def-site traits and trait imports are in
        // scope for every method call, as rustc's `traits_in_module`
        // takes a module's traits without hygiene.
        for (b, _) in k.def_site_bindings_of(s) {
            if b.ns == Ns::Type && self.is_user_trait(b.def) {
                out.add(b.def);
            }
        }
        if self.underscore_traits.is_none() {
            let mut by_scope: FxMap<u32, Vec<u32>> = FxMap::default();
            for &(scope, def, _) in &k.underscore_imports {
                by_scope.entry(scope).or_default().push(def);
            }
            self.underscore_traits = Some(by_scope);
        }
        let underscore = self.underscore_traits.as_ref().and_then(|m| m.get(&s));
        for &def in underscore.map_or(&[][..], Vec::as_slice) {
            if self.is_user_trait(def) {
                out.add(def);
            }
        }
        out.list
    }

    /// The member function named `name` of trait `trait_def` (its first).
    pub fn trait_member_named(&self, trait_def: u32, name: &str) -> Option<u32> {
        let id = self.k.names.find(name)?;
        self.out
            .traits
            .member_named
            .get(&(trait_def, id.0))
            .copied()
    }

    /// The parameter count of the trait owning member `method`, `Self`
    /// included.
    pub fn trait_param_count(&self, method: u32) -> usize {
        match self.out.traits.member_of.get(&method) {
            Some(&t) => self.params_of(self.out.traits.decls[t as usize].def).len(),
            None => 0,
        }
    }
}

impl Body<'_, '_> {
    /// Whether the use of function item type `item` at `vars` is known as
    /// its method is picked: no argument is open ([`Body::known_part`]),
    /// and its signature binds no lifetime and results in no projection.
    pub(super) fn settled_pick(&mut self, item: TyId, vars: &[T]) -> bool {
        let closed = vars.iter().all(|&t| self.known_part(t).is_some());
        let types = &self.cx.out.types;
        let signature = super::elab::signature_of(types, item);
        closed
            && !self.projected_result(item)
            && matches!(types.kind(signature), TyKind::Function { binders: 0, .. })
    }

    /// Whether the signature of function item type `item` results in a
    /// projection.
    fn projected_result(&self, item: TyId) -> bool {
        let types = &self.cx.out.types;
        match types.kind(super::elab::signature_of(types, item)) {
            TyKind::Function { result, .. } => {
                matches!(types.kind(result), TyKind::Projection { .. })
            }
            _ => false,
        }
    }

    /// The source text of `span` without a raw prefix.
    fn span_name(&self, span: crate::lexer::Span) -> String {
        let text = &self.cx.k.files[self.file as usize].text[span.range()];
        text.strip_prefix("r#").unwrap_or(text).to_string()
    }

    /// The members named `name` of the traits lexically eligible in this
    /// body, as `(trait, member)` in their visibility order: the traits in
    /// scope, and within a trait impl member its implemented trait (last).
    /// Found through the members of that name, not by scanning the scope.
    fn lexical_methods(&mut self, name: &str) -> Vec<(u32, u32)> {
        self.lexical_members(name, false)
    }

    /// [`Body::lexical_methods`], with the traits' associated constants
    /// of that name when `values` (a value path).
    pub(super) fn lexical_members(&mut self, name: &str, values: bool) -> Vec<(u32, u32)> {
        let k = self.cx.k;
        let Some(id) = k.names.find(name) else {
            return Vec::new();
        };
        let scope = match self.scopes.last() {
            Some(&s) => s,
            None => k.defs[self.def as usize].scope,
        };
        let set = self.cx.traits_in_scope(scope);
        let traits = &self.cx.out.traits;
        let members = traits
            .members_by_name
            .get(&id.0)
            .map_or(&[][..], Vec::as_slice);
        let consts = match values {
            true => traits
                .consts_by_name
                .get(&id.0)
                .map_or(&[][..], Vec::as_slice),
            false => &[][..],
        };
        let mut out: Vec<(u32, u32, u32)> = Vec::new();
        for &m in members {
            let t = traits.decls[traits.member_of[&m] as usize].def;
            if let Some(&pos) = set.pos.get(&t)
                && traits.member_named.get(&(t, id.0)) == Some(&m)
            {
                out.push((pos, t, m));
            }
        }
        for &m in consts {
            let t = traits.decls[traits.member_of[&m] as usize].def;
            if let Some(&pos) = set.pos.get(&t)
                && traits.const_named.get(&(t, id.0)) == Some(&m)
            {
                out.push((pos, t, m));
            }
        }
        out.sort_unstable_by_key(|c| c.0);
        let mut out: Vec<(u32, u32)> = out.into_iter().map(|(_, t, m)| (t, m)).collect();
        // The trait of an enclosing trait impl, nested items included
        // (rustc's current trait reference).
        let self_name = k.names.find("Self");
        let mut at = scope;
        while at != NONE && (at as usize) < k.scopes.len() {
            let sc = k.scopes[at as usize];
            if sc.kind == ScopeKind::Impl
                && let Some(name) = self_name
                && let Some(b) = k.binding(at, Ns::Type, name)
                && let Some(&i) = self.cx.out.traits.impl_of.get(&b.def)
            {
                let t = self.cx.out.traits.impls[i as usize].tref.def;
                let traits = &self.cx.out.traits;
                let m = traits.member_named.get(&(t, id.0)).copied();
                let m = match values {
                    true => m.or_else(|| traits.const_named.get(&(t, id.0)).copied()),
                    false => m,
                };
                if !set.pos.contains_key(&t)
                    && let Some(m) = m
                {
                    out.push((t, m));
                }
                break;
            }
            if sc.kind == ScopeKind::Module {
                break;
            }
            at = sc.parent;
        }
        out
    }

    /// Checks a method call `node` of receiver `recv` (already typed):
    /// selects the method, then checks the arguments against its
    /// signature.
    pub fn method_call(
        &mut self,
        node: NodeId,
        recv: T,
        name: crate::lexer::Span,
        turbofish: Option<NodeId>,
        args: ListId,
    ) -> TResult<T> {
        let name_at = name.lo;
        let name = self.span_name(name);
        let expect = self.call_expect.take();
        self.sem.item_uses |= self.cx.semantics;
        self.sem.known_receiver = self.cx.semantics && self.has_known_type(node, recv);
        let mut recv = self.interned_opaque(recv);
        if matches!(self.view(recv), View::Var(_)) {
            self.process_goals()?;
            if !self.sem.quantified_results.is_empty() {
                self.quantified_result(recv)?;
            }
            if matches!(self.view(recv), View::Var(_)) {
                recv = self.defining_receiver(recv);
            }
        } else if !self.goals.is_empty() && self.has_vars(recv) {
            // An open receiver's variables take what the goals sharing
            // them decide first: rustc structurally resolves a receiver
            // with its obligations (std's `create_dir_all`: `v.extend(
            // ancestors.take(n))` selects `Extend<T> for Vec<T>` with `T
            // = &Path` before `v.iter()`).
            self.progress_goals_for(recv)?;
        }
        // A receiver holding a pending projection normalizes it first, as
        // rustc's instantiated signatures are (core's
        // `self.it.next().cloned()`: `Option<I::Item>` under `I:
        // Iterator<Item = &'a T>` picks `Option<&T>`'s, not `Option<&mut
        // T>`'s).
        if self.inf.has_projection_work()
            && self.inf.holds_pending_projection(recv, &self.cx.out.types)
        {
            self.normalize_projections()?;
        }
        self.known_receiver(node, recv, &name)?;
        self.sem.probe_mark = self.sem.probe_steps.len() as u32;
        self.receiver_derefs.clear();
        let mut steps: Vec<T> = Vec::new();
        let mut t = recv;
        // The first step after the last overloaded `Deref` step
        // ([`Body::receiver_deref`]): the dereferences a pick makes
        // count from it.
        let mut from = 0;
        let mut named;
        let mut unready = Unready::default();
        loop {
            self.builtin_steps(t, &mut steps)?;
            // A local object's arguments the pending goals decide first
            // (`let q: &dyn A<_> = &4u8; q.a()`: its candidates are the
            // object's).
            if !self.goals.is_empty()
                && steps.last().is_some_and(|&s| {
                    s.as_canon().is_none() && self.inf.object_targs(s, &self.cx.out.types).is_some()
                })
            {
                self.progress_goals_for(recv)?;
            }
            // A typed receiver's `Self` below a `Pin` step meets its
            // candidates there too ([`Body::pinned_referents`]).
            let pinned = self.pinned_referents(&steps);
            let owners: &[T] = if pinned.is_empty() {
                &steps
            } else {
                &[&steps[..], &pinned[..]].concat()
            };
            let mut cands = Named::default();
            (named, cands.inherent) = self.inherent_candidates(owners, &name)?;
            // An early evaluation readies its inherent candidates'
            // signatures (`u8::BITS.ilog2()` read by a signature).
            if self.cx.anon.depth > 0 {
                for &(method, _) in &cands.inherent {
                    self.cx.ready_function(method)?;
                }
            }
            cands.bounds = self.bound_candidates(owners, &name);
            cands.lexical = self.lexical_methods(&name);
            cands.objects = self.object_methods(owners, &name);
            // A method a procedural macro named at its def site answers
            // only that expansion's def-site calls.
            if !self.cx.k.def_site_members.is_empty() {
                cands.retain(|m| !self.cx.hides_member(m, self.file, name_at));
            }
            self.split_unstable(node, &mut cands, &mut unready);
            for (derefs, &step) in steps.iter().enumerate().skip(from) {
                for borrow in 0..3u8 {
                    if let Some(c) = self.probe_adjusted(node, step, borrow, &cands)? {
                        self.deprecated_method(node, c.method)?;
                        return self.apply_method(
                            node,
                            c,
                            step,
                            ((derefs - from) as u8, borrow),
                            None,
                            (turbofish, expect),
                            args,
                        );
                    }
                    self.probe_unstable(node, (step, borrow), &mut unready);
                }
            }
            // After the final dereference, an array converts to a slice.
            let last = *steps.last().expect("a receiver step");
            let derefs = (steps.len() - 1 - from) as u8;
            match self.receiver_deref(node, last, derefs)? {
                Some(referent) if steps.len() < MAX_DEREFS => {
                    (t, from) = (referent, steps.len());
                    continue;
                }
                _ => {}
            }
            let elem = match self.view(last) {
                View::Array(elem, _) | View::ArrayN(elem, _) => Some(elem),
                _ => None,
            };
            if let Some(elem) = elem {
                let slice = match elem.as_canon() {
                    Some(e) => T::canon(self.cx.out.types.intern(TyKind::Slice(e))),
                    None => self.inf.shape(Shape::Slice(elem)),
                };
                for borrow in 1..3u8 {
                    if let Some(c) = self.probe_adjusted(node, slice, borrow, &cands)? {
                        self.deprecated_method(node, c.method)?;
                        return self.apply_method(
                            node,
                            c,
                            slice,
                            (derefs, borrow),
                            Some(last),
                            (turbofish, expect),
                            args,
                        );
                    }
                    self.probe_unstable(node, (slice, borrow), &mut unready);
                }
            }
            // After the final dereference, a `*mut T` raw pointer converts
            // by value to `*const T` (rustc's `MutPtr` -> `ConstPtr`
            // receiver adjustment; inherent `*const` methods do not apply).
            if let View::Pointer(true, pointee) = self.view(last) {
                let const_ptr = match pointee.as_canon() {
                    Some(p) => T::canon(self.cx.out.types.intern(TyKind::Pointer {
                        mutable: false,
                        pointee: p,
                    })),
                    None => self.inf.shape(Shape::Pointer(false, pointee)),
                };
                let ptr_cands = Named {
                    inherent: Vec::new(),
                    objects: Vec::new(),
                    bounds: Vec::new(),
                    lexical: std::mem::take(&mut cands.lexical),
                };
                if let Some(c) = self.probe_adjusted(node, const_ptr, 0, &ptr_cands)? {
                    self.deprecated_method(node, c.method)?;
                    return self.apply_method(
                        node,
                        c,
                        const_ptr,
                        (derefs, 0),
                        None,
                        (turbofish, expect),
                        args,
                    );
                }
                self.probe_unstable(node, (const_ptr, 0), &mut unready);
                cands.lexical = ptr_cands.lexical;
            }
            break;
        }
        self.refuse_unstable(node, &unready)?;
        let message = match named || steps.iter().any(|&step| self.keeps_private(step, &name)) {
            true => NO_INHERENT_METHOD,
            false => self.missing_method(&name, &steps),
        };
        Err(self.error(node, message))
    }

    /// The error of a call to method `name`, which no receiver step of
    /// `steps` has and none declares inherently.
    pub(super) fn missing_method(&mut self, name: &str, steps: &[T]) -> &'static str {
        // No declared or published trait has a method of this name:
        // another crate's or the library's nominal receiver names its own
        // (`Some(1).foo()`, `missing-method`), and any other the crate's
        // lookup, by traits too once it states one
        // (`overlap-projections/missing`).
        let k = self.cx.k;
        // A compound assignment trait an operator publishes is not yet
        // one before a typed assignment demands it (the reference's
        // `x.add_assign(&y); x += &y;`, in typing order).
        let assign = crate::names::library::ASSIGN_TRAITS
            .iter()
            .position(|t| t.1 == name);
        // `Clone::clone` always exists (the library's derive and prelude
        // trait), named or not.
        let declared = name == "clone"
            || k.names.find(name).is_some_and(|id| {
                self.cx
                    .out
                    .traits
                    .members_by_name
                    .get(&id.0)
                    .is_some_and(|m| !m.is_empty())
                    || assign.is_none() && k.library_trait_method(id)
            });
        // The library's slice `iter` and `iter_mut` (not yet stated: the
        // iteration hooks) exist for an array or slice receiver.
        let slice = |b: &mut Self, s: T| {
            matches!(
                b.view(s),
                View::Array(..) | View::ArrayN(..) | View::Slice(_)
            )
        };
        let iterator = matches!(name, "iter" | "iter_mut") && steps.iter().any(|&s| slice(self, s));
        if declared || iterator {
            return NO_METHOD;
        }
        let nominal = (steps.iter()).find_map(|&s| match self.view(s) {
            View::Adt(def, _) => Some(def),
            _ => None,
        });
        let awaited = assign.is_some_and(|i| {
            k.library.assign_traits[i] != NONE && self.cx.assign_typed & (1 << i) == 0
        });
        let mut traits = self.cx.out.traits.decls.iter();
        if nominal.is_some_and(|d| (k.imported.start..k.imported.end).contains(&d)) {
            NO_NAMED_METHOD
        } else if nominal.is_none() && awaited {
            NO_NOMINAL_METHOD
        } else if k.library.cmp_items != 0 || traits.any(|t| self.cx.is_user_trait(t.def)) {
            NO_METHOD
        } else {
            NO_INHERENT_METHOD
        }
    }

    /// Pushes receiver type `t`'s builtin autoderef steps onto `steps`:
    /// `t`, then each reference's referent, to a known type
    /// ([`Body::known_receiver`]).
    fn builtin_steps(&mut self, mut t: T, steps: &mut Vec<T>) -> TResult<()> {
        let (mut normalized, mut resolved) = (false, false);
        loop {
            let v = self.view(t);
            // A step that is a pending projection's value normalizes first
            // (rustc resolves each autoderef step structurally; core's
            // `self.get_unchecked_mut(alive).assume_init_drop()` on `&mut
            // <IndexRange as SliceIndex<[MaybeUninit<T>]>>::Output`).
            if let View::Var(var) = v
                && !normalized
                && self.inf.pending_projection_of(var).is_some()
            {
                normalized = true;
                self.normalize_projections()?;
                if !matches!(self.view(t), View::Var(_)) {
                    continue;
                }
            }
            // A referent the pending goals decide resolves first, as the
            // receiver itself does (rustc's structurally resolved step;
            // core's `self.as_ref().as_ptr()` on `&mut Iter<'a, T>`:
            // `&mut I: AsRef<?U>` leaves `Iter<'a, T>: AsRef<?U>`).
            if let View::Var(var) = v
                && !resolved
                && !steps.is_empty()
                && !self.goals.is_empty()
                && self.inf.var_kind(var) == VarKind::General
            {
                resolved = true;
                self.process_goals()?;
                if !matches!(self.view(t), View::Var(_)) {
                    continue;
                }
            }
            if let View::Var(var) = v {
                // A numeric variable is a known step (rustc probes it by
                // value and autoref, its `Self` selecting among impls),
                // as is a pending GAT projection whose declared item
                // bounds may decide a trait method call.
                if self.inf.var_kind(var) != VarKind::General
                    || self.has_pending_family_projection(t)
                {
                    steps.push(t);
                }
                return Ok(());
            }
            steps.push(t);
            match v {
                View::Reference(_, _, inner) if steps.len() < MAX_DEREFS => t = inner,
                // alloc's `Box` steps builtin (rustc's `builtin_deref`
                // in autoderef).
                View::Adt(def, targs)
                    if def == self.cx.k.owned_box_def()
                        && steps.len() < MAX_DEREFS
                        && self.inf.child_count(targs, &self.cx.out.types) > 0 =>
                {
                    t = self.inf.child(targs, &self.cx.out.types, 0);
                }
                _ => return Ok(()),
            }
        }
    }

    /// The inherent methods named `name` of the aggregates among receiver
    /// steps `steps` that the body may call (rustc assembles them from
    /// every step, a private one only for its error), and whether any
    /// inherent member has that name.
    fn inherent_candidates(&mut self, steps: &[T], name: &str) -> TResult<(bool, Vec<(u32, u32)>)> {
        let k = self.cx.k;
        let mut named = false;
        let mut out: Vec<(u32, u32)> = Vec::new();
        // A slice step, or an array's unsized one after the last, meets
        // the published slice members.
        let sliced = |v: View| matches!(v, View::Slice(_) | View::Array(..) | View::ArrayN(..));
        // A source slice member of that name hides them.
        let own = self.cx.out.inherent.primitive
            && !self
                .cx
                .inherent_members(super::inherent::PRIMITIVE_OWNERS, name)
                .is_empty();
        if !own
            && steps.iter().any(|&s| sliced(self.view(s)))
            && let Some(member) = self.cx.reach_slice_members(name)
        {
            named = true;
            out.push(member);
        }
        // A primitive step's, an array's unsized one after the last.
        let mut owners: Vec<u32> = Vec::new();
        if self.cx.out.inherent.primitive {
            for &step in steps {
                owners.extend(self.primitive_step_owner(step));
            }
            if steps
                .last()
                .is_some_and(|&s| matches!(self.view(s), View::Array(..) | View::ArrayN(..)))
            {
                owners.push(super::inherent::PRIMITIVE_OWNERS);
            }
        }
        for &step in steps {
            // An object's inherent members are its principal's.
            let adt_def = match self.view(step) {
                View::Adt(adt_def, _) => adt_def,
                View::Rigid => match self.known_canon(step).map(|s| self.cx.out.types.kind(s)) {
                    Some(TyKind::Dynamic { shape, .. }) => {
                        self.cx.out.types.dyn_shape(shape).principal
                    }
                    _ => continue,
                },
                _ => continue,
            };
            owners.push(adt_def);
        }
        for adt_def in owners {
            self.cx.ready_inherent(adt_def)?;
            // An imported member its provider could not transport.
            if let Some(&member) = k
                .names
                .find(name)
                .and_then(|id| self.cx.out.inherent.refused.get(&(adt_def, id.0)))
            {
                self.cx.refuse_import(member);
            }
            for &(method, self_def) in self.cx.inherent_members(adt_def, name) {
                named = true;
                if self.cx.has_receiver(method)
                    && k.accessible(k.defs[method as usize].access, self.module)
                    && !out.iter().any(|c| c.0 == method)
                {
                    out.push((method, self_def));
                }
            }
        }
        Ok((named, out))
    }

    /// The methods named `name` of the assumptions whose `Self` is a
    /// parameter among receiver steps `steps` (rustc assembles them from
    /// every step with the inherent ones). Several assumptions of one
    /// method collapse to a trait pick (`assume` NONE).
    fn bound_candidates(&mut self, steps: &[T], name: &str) -> Vec<Cand> {
        let env = self.env();
        let mut out: Vec<Cand> = Vec::new();
        for &step in steps {
            // A step a variable stands for is its value (a binding of a
            // variant's field instantiated at the parameter: `Some(kind)
            // => kind.fmt(f)` over `&Option<K>` with `K: fmt::Debug`, the
            // trait itself not in scope).
            let step = self.inf.shallow(step);
            let Some(s) = step.as_canon() else {
                continue;
            };
            if !matches!(self.cx.out.types.kind(s), TyKind::Param { .. }) {
                continue;
            }
            // `Clone::clone` of a parameter whose builtin bounds give it
            // `Clone`.
            if let Some(method) = self.clone_bound_candidate(step, name)
                && !out.iter().any(|c| c.method == method)
            {
                out.push(Cand {
                    method,
                    origin: Origin::Bound,
                    assume: NONE,
                });
            }
            for (i, a) in env.iter().enumerate() {
                if self.cx.out.types.list(a.targs)[0] != s {
                    continue;
                }
                let Some(method) = self.cx.trait_member_named(a.def, name) else {
                    continue;
                };
                if !self.cx.has_receiver(method) {
                    continue;
                }
                match out.iter_mut().find(|c| c.method == method) {
                    Some(c) => c.assume = NONE,
                    None => out.push(Cand {
                        method,
                        origin: Origin::Bound,
                        assume: i as u32,
                    }),
                }
            }
        }
        out
    }

    /// Whether `step` is a shared reference to a slice, `str` or object (a
    /// wide one). The pick's receiver adjustment at `step` (below `derefs`
    /// references, autoref `borrow`) after the receiver's overloaded
    /// `Deref` steps at `steps`: its dereferences, autoref and whether the
    /// receiver is reborrowed. A by-value pick at a `&mut` step behind a
    /// dereference is rustc's `pick_by_value_method` reborrow `&mut *step`
    /// (one more dereference, a mutable autoref), not a move out of the
    /// reference; at the receiver itself it is an ordinary argument
    /// reborrow, and a shared step is copied, but for a wide one, which
    /// the reference reborrows as `&*step` too, its parts read and rebuilt
    /// (`s.len()` of `s: &&[u8]`, a trait method's alike). A step after an
    /// overloaded `Deref` is behind its call's reference, never the
    /// receiver itself; a mutable autoref makes the steps `deref_mut`
    /// calls.
    fn pick_adjustment(
        &mut self,
        node: NodeId,
        step: T,
        (derefs, borrow): (u8, u8),
        steps: &[usize],
    ) -> TResult<(u8, u8, bool)> {
        let wide = self.shared_wide_step(step);
        let behind = derefs > 0 || !steps.is_empty();
        let adjustment = match (behind, borrow, self.view(step)) {
            (true, 0, View::Reference(true, ..)) => (derefs + 1, 2, false),
            (true, 0, View::Reference(false, ..)) if wide => (derefs + 1, 1, false),
            (false, 0, View::Reference(true, ..)) => (0, 0, true),
            _ => (derefs, borrow, false),
        };
        if adjustment.1 == 2 && !steps.is_empty() {
            self.mutable_steps(node, steps)?;
        }
        Ok(adjustment)
    }

    fn shared_wide_step(&mut self, step: T) -> bool {
        let View::Reference(false, _, t) = self.view(step) else {
            return false;
        };
        matches!(self.view(t), View::Slice(_))
            || self.known_canon(t).is_some_and(|c| {
                c == super::ty::STR || matches!(self.cx.out.types.kind(c), TyKind::Dynamic { .. })
            })
    }

    /// The adjusted receiver type of `step` under `borrow`.
    pub(super) fn adjusted(&mut self, step: T, borrow: u8) -> T {
        match borrow {
            0 => step,
            b => {
                let mutable = b == 2;
                // The views' autoref'd steps are `&'static` (the types
                // view's too); elsewhere a placeholder the region check
                // reads.
                let region = if self.cx.semantics || self.cx.types_view {
                    Region::STATIC
                } else {
                    Region::AUTOREF
                };
                match step.as_canon() {
                    Some(s) => T::canon(self.cx.out.types.intern(TyKind::Reference {
                        mutable,
                        region,
                        referent: s,
                    })),
                    None => self.inf.shape(Shape::Reference(mutable, region, step)),
                }
            }
        }
    }

    /// The applicable candidate for receiver step `step` under `borrow`,
    /// by priority: inherent, then bound, then lexical (`cands`, the
    /// call's methods of its name).
    pub(super) fn probe_adjusted(
        &mut self,
        node: NodeId,
        step: T,
        borrow: u8,
        cands: &Named,
    ) -> TResult<Option<Cand>> {
        let Named {
            inherent,
            objects,
            bounds,
            lexical,
        } = cands;
        // The views' tables hold no inherent probe's adjusted receiver
        // (a local shape stands for it).
        let local = match (self.cx.semantics || self.cx.types_view) && borrow > 0 {
            true => self
                .inf
                .shape(Shape::Reference(borrow == 2, Region::STATIC, step)),
            false => self.adjusted(step, borrow),
        };
        // Inherent methods whose receiver fits and whose impl bounds do
        // not definitely fail.
        let mut hits = Vec::new();
        for &(method, self_def) in inherent {
            self.inf.probe();
            // The impl target's projections normalize against the
            // receiver (`Flow<R, R::Output>` meets no `Flow<Num, u16>`).
            let mark = self.inf.projections.len();
            let ok = match self.receiver_vars(method, local, None) {
                Some(vars) => {
                    self.normalize_in_probe(mark) && !self.impl_bounds_fail(self_def, &vars)?
                }
                None => false,
            };
            self.inf.rollback();
            if ok {
                hits.push(Cand {
                    method,
                    origin: Origin::Inherent,
                    assume: NONE,
                });
            }
        }
        match hits.len() {
            0 => {}
            // An object step's own trait method that fits as well is an
            // inherent candidate too (rustc E0034: `impl dyn A { fn f }`
            // beside `A::f`).
            1 if !objects.is_empty()
                && self
                    .probe_trait_methods(node, objects, local, true)?
                    .is_some() =>
            {
                return Err(self.error(node, AMBIGUOUS_METHOD));
            }
            1 => return Ok(Some(hits[0])),
            _ => return Err(self.error(node, AMBIGUOUS_METHOD)),
        }
        // An object step's own traits' methods, at inherent priority
        // (rustc's object candidates).
        if !objects.is_empty()
            && let Some(c) = self.probe_trait_methods(node, objects, local, true)?
        {
            return Ok(Some(c));
        }
        // The semantic view interns an autoref'd step that a bound or
        // lexical candidate is probed against; an inherent pick interns
        // the others as the body ends, before its callee
        // (`generic-copy-dereference`; the types view as the writeback
        // leaves its receiver, [`super::viewcall`]).
        let views = self.cx.semantics || self.cx.types_view;
        if views && borrow > 0 && bounds.is_empty() && lexical.is_empty() {
            self.sem.probe_steps.push((step, borrow));
            return Ok(None);
        }
        // A step only lexical candidates are probed against is interned
        // by the selection whose goal `Self` it is (a by-value receiver
        // whose head may have an impl); the pick interns the others
        // before its callee (`slice-reference-self`,
        // `receiver-returned-exclusive-borrow`), and an uninterned step
        // itself (a lazy local's type) only as such a `Self`
        // (`reference-self-borrowed-reborrows-outer-reference`).
        let deferred = self.cx.semantics && bounds.is_empty();
        let adjusted = match deferred && borrow > 0 {
            true => {
                self.sem.probe_steps.push((step, borrow));
                local
            }
            // Left a local shape until interned below.
            false if self.cx.semantics && borrow > 0 => local,
            false => self.adjusted(step, borrow),
        };
        // Methods of the bounds whose `Self` is a step's parameter.
        let mut hits: Vec<Cand> = Vec::new();
        for &c in bounds {
            let bound = (c.assume != NONE).then(|| self.env()[c.assume as usize]);
            self.inf.probe();
            let ok = self.receiver_fits(c.method, adjusted, bound);
            self.inf.rollback();
            if ok {
                hits.push(c);
            }
        }
        // A bound pick interns its autoref'd step after its early item
        // ([`Body::apply_method`]; `fn read<'a>` of `T: for<'b> Read<'b>`,
        // then `&'static T`).
        if self.cx.semantics && !deferred && hits.len() != 1 {
            let _ = self.complete(adjusted);
        }
        match hits.len() {
            0 => {}
            1 => return Ok(Some(hits[0])),
            _ => return Err(self.error(node, AMBIGUOUS_METHOD)),
        }
        // Methods of the traits in lexical scope that may hold; a by-value
        // array (boxed slice) step skips the traits that ask it before
        // edition 2021 (2024) of the method's name.
        let skipped = match borrow {
            0 => self.skipped_dispatch(node, step),
            _ => 0,
        };
        let lexical: Vec<(u32, u32)> = lexical
            .iter()
            .copied()
            .filter(|&(trait_def, method)| {
                (skipped == 0 || self.cx.skip_dispatch(trait_def) & skipped == 0)
                    && !self.lexical_impossible(trait_def, method, adjusted)
                    && self.cx.has_receiver(method)
            })
            .collect();
        self.probe_trait_methods(node, &lexical, adjusted, false)
    }

    /// The `#[rustc_skip_during_method_dispatch]` flag a by-value probe
    /// step of the method call at `node` is subject to (rustc's
    /// `consider_probe` of a trait candidate): [`HEAD_SKIP_ARRAY`] for an
    /// array before edition 2021 of the method name's origin (a 2018
    /// macro's `$values.into_iter()`), [`HEAD_SKIP_BOXED_SLICE`] for a
    /// boxed slice before 2024, else 0.
    fn skipped_dispatch(&mut self, node: NodeId, step: T) -> u8 {
        let Kind::MethodCall(id) = self.ast.node(node).kind else {
            return 0;
        };
        let flag = match self.view(step) {
            View::Array(..) | View::ArrayN(..) => HEAD_SKIP_ARRAY,
            View::Adt(def, _) if def == self.cx.k.owned_box_def() => {
                let resolved = self.resolve(step);
                let boxed_slice = resolved.is_some_and(|ty| {
                    let types = &self.cx.out.types;
                    matches!(types.kind(ty), TyKind::Adt { targs, .. }
                        if types.list(targs).first().is_some_and(|&t| matches!(types.kind(t), TyKind::Slice(_))))
                });
                if !boxed_slice {
                    return 0;
                }
                HEAD_SKIP_BOXED_SLICE
            }
            _ => return 0,
        };
        let name = self.ast.method(id).name;
        let edition = self.cx.edition_at(self.file, name.lo);
        let skips = match flag {
            HEAD_SKIP_ARRAY => edition < crate::edition::Edition::E2021,
            _ => edition < crate::edition::Edition::E2024,
        };
        if skips { flag } else { 0 }
    }

    /// The origin the semantic view lists for a pick of origin `origin`.
    fn listed_origin(&self, origin: Origin) -> Origin {
        match origin {
            Origin::Lexical if self.sem.declared_pick => Origin::Bound,
            _ => origin,
        }
    }

    /// The one trait method among `(trait, method)` candidates whose
    /// receiver fits `adjusted` and whose trait may hold for it. When
    /// `object_only`, only candidates whose unified `Self` is a `dyn`
    /// object covering `trait_def` apply (rustc's object candidates).
    fn probe_trait_methods(
        &mut self,
        node: NodeId,
        cands: &[(u32, u32)],
        adjusted: T,
        object_only: bool,
    ) -> TResult<Option<Cand>> {
        let mut hits: Vec<(Cand, bool)> = Vec::new();
        for &(trait_def, method) in cands {
            self.inf.probe();
            let mut ok = false;
            let mut proved = false;
            if let Some(vars) = self.receiver_vars(method, adjusted, None)
                && (!object_only || self.is_object_for(vars[0], trait_def))
            {
                let n = self.cx.trait_param_count(method);
                // The selection interns its goal's `Self` (an uninterned
                // autoref step of a by-value receiver, a lazy local's type).
                let subject = match self.cx.semantics {
                    true => self.complete(vars[0]),
                    false => None,
                };
                self.sem.selected = NONE;
                let outcome = self.query_goal(node, trait_def, &vars[..n])?;
                ok = outcome != super::solve::Outcome::Failed;
                proved = outcome == super::solve::Outcome::Proved;
                if ok && self.sem.selected != NONE && self.freshens_probe(subject) {
                    self.probe_instance(self.sem.selected, &vars[..n]);
                }
                if ok && let Some(t) = subject {
                    let env = self.env();
                    let types = &self.cx.out.types;
                    self.sem.declared_pick = matches!(types.kind(t), TyKind::Projection { .. })
                        && (env.iter()).any(|a| a.def == trait_def && types.list(a.targs)[0] == t);
                }
            }
            self.inf.rollback();
            if ok {
                hits.push((
                    Cand {
                        method,
                        origin: Origin::Lexical,
                        assume: NONE,
                    },
                    proved,
                ));
            }
        }
        if hits.len() > 1 && hits.iter().any(|&(_, p)| p) {
            let mut inner = adjusted;
            while let View::Reference(_, _, next) = self.view(inner) {
                inner = next;
            }
            if self.has_pending_family_projection(inner) {
                hits.retain(|&(_, p)| p);
            }
        }
        match hits.len() {
            0 => Ok(None),
            1 => Ok(Some(hits[0].0)),
            _ => Err(self.error(node, AMBIGUOUS_METHOD)),
        }
    }

    /// Whether `ty` is a `dyn` trait object whose trait closure includes
    /// `trait_def`: an object candidate matches only its object `Self`,
    /// never a wrapper such as `Box<dyn Error>` whose own trait impls
    /// belong to lexical lookup.
    fn is_object_for(&mut self, ty: T, trait_def: u32) -> bool {
        if let Some(s) = self.known_object(ty) {
            return self
                .cx
                .out
                .object_refs(s)
                .iter()
                .any(|r| r.def == trait_def);
        }
        let t = self.inf.shallow(ty);
        if t.as_canon().is_some() {
            return false;
        }
        let types = &self.cx.out.types;
        let Some((shape, _)) = self.inf.object_targs(t, types) else {
            return false;
        };
        let principal = types.dyn_shape(shape).principal;
        self.cx
            .out
            .object_closures
            .get(&principal)
            .is_some_and(|closure| closure.apps.iter().any(|r| r.def == trait_def))
    }

    /// The methods named `name` of the traits object steps among
    /// `steps` implement by their closure, as `(trait, method)`. An
    /// object whose arguments are still inferred has them too
    /// (`plan().process(&mut v)` of a `Box<dyn Process<?T>>`).
    fn object_methods(&mut self, steps: &[T], name: &str) -> Vec<(u32, u32)> {
        let mut out: Vec<(u32, u32)> = Vec::new();
        for &step in steps {
            let refs = match self.known_canon(step) {
                Some(s) if matches!(self.cx.out.types.kind(s), TyKind::Dynamic { .. }) => {
                    self.cx.out.object_refs(s)
                }
                Some(_) => continue,
                None => {
                    let t = self.inf.shallow(step);
                    if t.as_canon().is_some() {
                        continue;
                    }
                    let types = &self.cx.out.types;
                    let Some((shape, _)) = self.inf.object_targs(t, types) else {
                        continue;
                    };
                    let principal = types.dyn_shape(shape).principal;
                    let Some(closure) = self.cx.out.object_closures.get(&principal) else {
                        continue;
                    };
                    closure.apps.clone().into()
                }
            };
            for &r in refs.iter() {
                if let Some(method) = self.cx.trait_member_named(r.def, name)
                    && self.cx.has_receiver(method)
                    && !out.iter().any(|c| c.1 == method)
                {
                    out.push((r.def, method));
                }
            }
        }
        out
    }

    /// Whether lexical candidate `method` of `trait_def` certainly fails
    /// for `adjusted` without a probe (rustc excludes impossible receiver
    /// depths and outer heads first): its receiver is `Self` under
    /// reference layers that `adjusted` does not have, or the `Self` they
    /// leave is complete, no assumption is of the trait and the trait has
    /// no impl for its head nor a blanket one (where [`Body::select_goal`]
    /// fails). Until the body's aliased assumptions exist (the semantic
    /// view interns them at its first goal) every candidate is probed.
    fn lexical_impossible(&mut self, trait_def: u32, method: u32, adjusted: T) -> bool {
        if !self.aliases.is_empty() && self.aliased_env.is_none() {
            return false;
        }
        let types = &self.cx.out.types;
        let sig = super::elab::signature_of(types, self.cx.out.def_ty[method as usize]);
        let TyKind::Function { params, .. } = types.kind(sig) else {
            return false;
        };
        let Some(&(mut formal)) = types.list(params).first() else {
            return false;
        };
        let mut actual = adjusted;
        loop {
            match self.cx.out.types.kind(formal) {
                TyKind::Reference {
                    mutable, referent, ..
                } => match self.view(actual) {
                    View::Reference(m, _, inner) if m == mutable => {
                        actual = inner;
                        formal = referent;
                    }
                    View::Var(_) if self.has_pending_family_projection(actual) => return true,
                    View::Var(_) | View::Never | View::Len(_) => return false,
                    _ => return true,
                },
                TyKind::Param { index: 0, .. } => break,
                _ => return false,
            }
        }
        // The library implements its operator traits for primitives,
        // and its comparison traits for its rules' heads. And `Clone`
        // by its builtin rules.
        if self.cx.out.library_traits.contains_key(&trait_def)
            && matches!(self.view(actual), View::Prim)
            || self.cx.cmp_bit(trait_def).is_some()
            || self.cx.k.library.is_clone_trait(trait_def)
        {
            return false;
        }
        // A source core's `Clone` and `Copy` hold for closures, tuples,
        // function items and pointers by rustc's builtin rules, which no impl
        // header states (probes `closure-clones/m1.rs`: `s.clone()` of a
        // `move` closure; `tuple-clones/t1.rs`: a tuple's).
        if matches!(
            self.cx.out.traits.lang_of(trait_def),
            Some(super::traits::Lang::Clone | super::traits::Lang::Copy)
        ) && matches!(
            self.view(actual),
            View::Closure(_) | View::FnItem(..) | View::Tuple(_) | View::Function { .. }
        ) {
            return false;
        }
        // A generated body implements its own traits with no impl.
        if let View::Closure(id) = self.view(actual)
            && let Some(kind) = self.cx.out.types.closures[id as usize].generated
            && kind.implements_trait(&self.cx.out.traits, trait_def)
        {
            return false;
        }
        // The semantic view's uninterned autoref step has a reference head.
        let key = match self.inf.shallow(actual).as_canon() {
            // An opaque `Self` may publish the trait, and a rigid
            // projection's item bounds may name it (a generic associated
            // type's, which no assumption elaborates: core's
            // `self.matcher.haystack()` for `matcher: P::Searcher<'a>`
            // under `type Searcher<'a>: Searcher<'a>`).
            Some(s)
                if matches!(
                    self.cx.out.types.kind(s),
                    TyKind::Opaque { .. } | TyKind::Projection { .. }
                ) =>
            {
                return false;
            }
            Some(s) => super::traits::head_key(&self.cx.out.types, s),
            None => match self.view(actual) {
                View::Reference(mutable, ..) => Some(7 | u64::from(mutable) << 8),
                _ => return false,
            },
        };
        if self.env().iter().any(|a| a.def == trait_def) {
            return false;
        }
        match key {
            Some(key) => !self.cx.out.traits.may_have_head(trait_def, key),
            None => !self.cx.out.traits.has_blanket(trait_def),
        }
    }

    /// Whether `method`'s declared receiver (fresh owner parameters, or
    /// the trait arguments of assumption `bound`) unifies with `adjusted`.
    fn receiver_fits(&mut self, method: u32, adjusted: T, bound: Option<TraitRef>) -> bool {
        self.receiver_vars(method, adjusted, bound).is_some()
    }

    /// The fresh arguments of `method` under which its receiver unifies
    /// with `adjusted`.
    pub(super) fn receiver_vars(
        &mut self,
        method: u32,
        adjusted: T,
        bound: Option<TraitRef>,
    ) -> Option<Vec<T>> {
        let n = self.cx.params_of(method).len();
        let vars: Vec<T> = (0..n).map(|_| self.inf.new_var(VarKind::General)).collect();
        if let Some(a) = bound {
            let items: Vec<TyId> = self.cx.out.types.list(a.targs).to_vec();
            for (at, t) in items.into_iter().enumerate() {
                if self
                    .inf
                    .unify(vars[at], T::canon(t), &self.cx.out.types)
                    .is_err()
                {
                    return None;
                }
            }
        }
        let sig =
            super::elab::signature_of(&self.cx.out.types, self.cx.out.def_ty[method as usize]);
        let TyKind::Function { params, .. } = self.cx.out.types.kind(sig) else {
            return None;
        };
        let first = *self.cx.out.types.list(params).first()?;
        let own = self.inf.instantiate(&mut self.cx.out.types, first, &vars);
        // A pending rigid GAT projection (`<Self as Allocator>::BufferUninit<?T>`)
        // is an unnormalized associated type, not a fresh reference/smart-pointer
        // variable: do not unify it directly with `&mut Self` / `&Self` / `Box<Self>`
        // at `borrow == 0` so autoref (`borrow == 1`/`2`) binds `Self` to it instead.
        let (mut o, mut a) = (own, adjusted);
        while let (View::Reference(mo, _, io), View::Reference(ma, _, ia)) =
            (self.view(o), self.view(a))
        {
            if mo != ma {
                return None;
            }
            (o, a) = (io, ia);
        }
        if !matches!(self.view(o), View::Var(_)) && self.has_pending_family_projection(a) {
            return None;
        }
        self.inf.unify(own, adjusted, &self.cx.out.types).ok()?;
        Some(vars)
    }

    /// Owes a method use's predicates (at the item's early regions) and
    /// its callable bounds' goals; returns the predicates. The semantic
    /// view proves the callable goals after the pick's call regions and
    /// instantiated signature (`late_callables`).
    fn push_method_goals(
        &mut self,
        node: NodeId,
        method: u32,
        item: TyId,
        vars: &[T],
        late_callables: bool,
    ) -> Vec<TraitRef> {
        self.region_written(node);
        let preds = self.cx.use_preds(method);
        match self.early_regions(method, item) {
            Some(regions) => self.push_goals_at(node, &preds, vars, &regions),
            None => self.push_goals(node, &preds, vars),
        }
        let stated = self.cx.trait_source_callables(method);
        if !stated.is_empty() {
            self.push_goals(node, &stated, vars);
        }
        let callables = self.cx.use_callables(method);
        if !callables.is_empty() {
            self.push_goals(node, &callables, vars);
            if !late_callables {
                self.callable_use_proofs(node, method, vars);
            }
        }
        preds
    }

    /// Interns the adjusted receivers of probe steps `from..to` at once
    /// (a pick [`Body::apply_method`] does not defer).
    fn intern_probe_steps(&mut self, (from, to): (u32, u32)) {
        if from >= to {
            return;
        }
        let first = self.cx.out.types.len() as u32;
        for at in from..to {
            let (s, b) = self.sem.probe_steps[at as usize];
            let adjusted = self.adjusted(s, b);
            let _ = self.complete(adjusted);
        }
        self.sem.probe_steps.truncate(from as usize);
        self.note_view_only(first);
    }

    /// Whether the semantic view records by-value pick `c` of receiver
    /// step `step` as its reborrow. A shared reference is the `&self` of a
    /// pick no bound made itself (`selection/recursive-walk/semantics/
    /// bounded`).
    fn reborrows_receiver(&mut self, c: Cand, step: T) -> bool {
        if !self.cx.semantics {
            return false;
        }
        let View::Reference(mutable, ..) = self.view(step) else {
            return false;
        };
        mutable
            || c.origin == Origin::Bound
            || c.origin == Origin::Inherent && self.environment_pick(c)
            || self.by_value_self(c.method)
    }

    /// The result type of function item `item`'s signature.
    fn item_result(&self, item: TyId) -> Option<TyId> {
        let types = &self.cx.out.types;
        match types.kind(super::elab::signature_of(types, item)) {
            TyKind::Function { result, .. } => Some(result),
            _ => None,
        }
    }

    /// The outlives predicates of a trait's method, picked as `c` at call
    /// `node` and `item` over `vars`, owed there as a path's are.
    fn trait_pick_outlives(&mut self, node: NodeId, (c, item): (Cand, TyId), vars: &[T]) {
        if self.cx.semantics && c.origin != Origin::Inherent {
            let regions = self.early_regions(c.method, item);
            self.use_outlives(node, c.method, vars, regions.as_deref());
        }
    }

    /// The variables of picked `method`'s parameters: those its receiver,
    /// of type `adjusted`, gives (with its freshened `Self`, `general`),
    /// fresh ones for a `reborrowed` receiver, which meets them later.
    fn pick_vars(
        &mut self,
        method: u32,
        adjusted: T,
        general: Option<T>,
        reborrowed: bool,
    ) -> Vec<T> {
        if reborrowed {
            return (0..self.cx.params_of(method).len())
                .map(|_| self.inf.new_var(VarKind::General))
                .collect();
        }
        let met = match general {
            Some(own) if self.by_value_self(method) => own,
            Some(own) => self.inf.shape(Shape::Reference(false, Region::STATIC, own)),
            None => adjusted,
        };
        self.receiver_vars(method, met, None)
            .expect("the probed candidate applies")
    }

    /// Applies the selected candidate: its equations, goals, adjustment
    /// fact and the call's argument checks.
    #[allow(clippy::too_many_arguments)]
    fn apply_method(
        &mut self,
        node: NodeId,
        c: Cand,
        step: T,
        (derefs, borrow): (u8, u8),
        unsized_from: Option<T>,
        (turbofish, expect): (Option<NodeId>, Option<T>),
        args: ListId,
    ) -> TResult<T> {
        let unsize = unsized_from.is_some();
        // The receiver's overloaded `Deref` steps: the pick's
        // dereferences count from the last one's referent.
        let steps = std::mem::take(&mut self.receiver_derefs);
        let first_projection = self.inf.projections.len();
        let first_opaque = self.inf.opaques.len();
        // An inherent pick's probe steps, adjusted receiver and autoref
        // borrow are interned around its callee as the body ends
        // (`former-pa18-boundary`); another pick interns its probe's
        // steps at once.
        let probes = (self.sem.probe_mark, self.sem.probe_steps.len() as u32);
        let reborrows = borrow == 0 && self.reborrows_receiver(c, step);
        let freshens = match c.origin {
            Origin::Inherent => None,
            _ => self.freshens_self(node, c.method, (step, borrow)),
        };
        // One only literals leave open waits for them too.
        let open = freshens.is_some_and(|(_, own)| self.open_numbers(own));
        let defer = self.cx.semantics
            && matches!(c.origin, Origin::Inherent | Origin::Lexical | Origin::Bound)
            && !reborrows
            && (freshens.is_none() || open);
        // A lexical pick also interns its callee, instantiated signature
        // and autoref borrow as its `Method` fact materializes, after the
        // body's goal commits (`dot-reference-self-borrowed`,
        // `receiver-two-phase-argument`: in fact order), but for a
        // freshened `Self`, whose pick interns them at once.
        let lazy_callee = defer && matches!(c.origin, Origin::Lexical | Origin::Bound);
        let view_pick = self.cx.types_view && c.origin == Origin::Inherent;
        if !defer && !view_pick {
            self.intern_probe_steps(probes);
        }
        let general = freshens.map(|(at, own)| self.freshened_self(at, own));
        // The semantic view interns the adjusted receiver once the
        // callee is instantiated (an inherent probe interns none). A
        // trait member's by-value `Self` receiver is the autoref itself
        // (rustc's `unify_receivers`; `explicit-self-reference-value`).
        let self_borrow = match self.cx.semantics && borrow > 0 && self.by_value_self(c.method) {
            true => Some(self.fresh_region(node, "expression-borrow")),
            false => None,
        };
        let adjusted = match ((self.cx.semantics || view_pick) && borrow > 0, self_borrow) {
            (true, Some(region)) => self.inf.shape(Shape::Reference(borrow == 2, region, step)),
            (true, None) => self
                .inf
                .shape(Shape::Reference(borrow == 2, Region::STATIC, step)),
            (false, _) => self.adjusted(step, borrow),
        };
        // The semantic view records a by-value pick of a reference step
        // as its reborrow, `&*r` or `&mut *r` (rustc's
        // `pick_by_value_method` adjustment), which the receiver then
        // meets (`dot-reference-self`, `hidden-bound-reference-receiver`).
        let reborrow = match (reborrows, self.view(step)) {
            (true, View::Reference(mutable, _, inner)) => Some((mutable, inner)),
            _ => None,
        };
        let mut vars = self.pick_vars(c.method, adjusted, general, reborrow.is_some());
        if let (Some(own), Some(_)) = (general, reborrow) {
            self.unify(node, vars[0], own)?;
        }
        if borrow > 0 && derefs == 0 && steps.is_empty() {
            self.autoref_place(node);
        }
        self.push_pick_goal(node, c, &vars, turbofish, lazy_callee);
        let pin_regions = self.pin_regions(node, c, turbofish);
        if let Some(generic) = turbofish {
            self.own_args(node, generic, c.method, &vars)?;
        }
        let ty = self.cx.out.def_ty[c.method as usize];
        let autoref = lazy_callee && !unsize && borrow > 0;
        let (known, probes) = self.known_probes(autoref, c, (step, adjusted), probes);
        let item = self.picked_item(node, c, ty);
        let early = self.aliased_autoref(node, (c, item), step, (borrow, unsized_from));
        if let (Some((_, borrowed)), false) = (&early, known) {
            let _ = self.complete(*borrowed);
        }
        let known = known && !self.lists_as_typed(c.method, derefs == 0 && steps.is_empty());
        if !defer {
            self.bound_step(c, step, borrow);
        }
        // An inherent pick's receiver is aliased and freshened before
        // the item is instantiated.
        let receiver_of = match c.origin {
            Origin::Inherent => self.pick_receiver(
                node,
                (item, ty, step, borrow),
                (reborrow, unsized_from.is_some()),
                (c.method, &mut vars),
            ),
            _ => None,
        };
        self.trait_pick_outlives(node, (c, item), &vars);
        // A reborrowed receiver's borrow comes first.
        let aliasing = expect
            .filter(|_| item != ty)
            .and_then(|e| Some((self.item_result(item)?, e)));
        if let (Some((result, e)), None) = (aliasing, reborrow) {
            self.alias_expectation(node, result, e);
        }
        // The reference proves a pick's callable goals once its call
        // regions and signature are made (`scoped-lookup/static-
        // result-receiver`: `'2` call-argument, `'3` its autoref, then the
        // proofs' `'4`–`'11`).
        let late_callables = self.cx.semantics && reborrow.is_none();
        let preds = self.push_method_goals(node, c.method, item, &vars, late_callables);
        self.inf.quiet_closed = turbofish.is_some() && self.list_known_use(c.method, &vars);
        let callee = match item == ty {
            true => self.inf.instantiate(&mut self.cx.out.types, ty, &vars),
            false => self.early_use(item, &vars),
        };
        self.inf.quiet_closed = false;
        if !preds.is_empty()
            || c.origin != Origin::Inherent
            || self.cx.out.types.has_projections(ty)
            || self.cx.projects_callables(c.method)
        {
            self.region_use(node, callee);
        }
        let View::FnItem(_, mut signature, _) = self.view(callee) else {
            unreachable!("a method's item type");
        };
        self.check_comptime_call(node, c.method);
        if self.quantified_pick(pin_regions, c.assume) {
            self.quantified_use(node.index(), c.method);
        }
        self.proof_use(node.index(), c.method, signature, first_opaque);
        if let Some((mutable, inner)) = reborrow {
            let (sig, receiver, borrowed) = self.reborrowed_call(
                node,
                c,
                (callee, signature, expect),
                &vars,
                (mutable, inner),
                aliasing,
            )?;
            signature = sig;
            if let Some(r) = receiver_of {
                self.reborrowed_receiver(node, r, (step, borrowed, receiver));
            }
            // The pick's goal commits once the receiver is met.
            if !self.quantified_pick(pin_regions, c.assume) {
                self.pick_regions(
                    node,
                    pin_regions,
                    &vars[..self.cx.trait_param_count(c.method)],
                    c.assume as usize,
                );
            }
            self.sem.calls.push(super::semantic::PendingCall {
                node,
                method: c.method,
                origin: self.listed_origin(c.origin),
                callee,
                derefs: derefs + 1,
                borrowed: Some(borrowed),
                receiver,
                borrow_record: None,
            });
        } else if self.cx.semantics {
            // The view's table holds a complete callee signature from
            // the selection on.
            // A trait method's callable is interned at its selection,
            // an inherent one's once the body's types resolve.
            // The goal of an autoref `Self` commits first.
            if self_borrow.is_some() {
                self.process_goals()?;
                self.resolve_let_borrows();
            }
            if !self.quantified_pick(pin_regions, c.assume) {
                self.pick_regions(
                    node,
                    pin_regions,
                    &vars[..self.cx.trait_param_count(c.method)],
                    c.assume as usize,
                );
            }
            let passed = borrow == 0 && matches!(self.view(step), View::Reference(..));
            if match c.origin {
                Origin::Inherent => passed,
                _ => !lazy_callee || borrow == 0 && self.settled_pick(ty, &vars),
            } {
                let _ = self.complete(callee);
            }
            let declared = signature;
            let late = (early.as_ref().map(|e| e.0.clone()))
                .or_else(|| known.then(|| self.call_regions(node, signature)));
            signature = self.instantiate_pick(node, signature, lazy_callee, late.as_deref());
            if !defer {
                let _ = self.complete(adjusted);
            }
            let receiver = match self.view(signature) {
                View::Function { params, .. } => self.inf.child(params, &self.cx.out.types, 0),
                _ => adjusted,
            };
            let (borrowed, unsized_borrow, mut borrow_record) = match early {
                Some((_, b)) => {
                    let record = self.aliased_autoref_record(node, b, receiver, lazy_callee);
                    (Some(b), None, record)
                }
                None => self.semantic_borrow(
                    node,
                    (step, adjusted, receiver),
                    (borrow, self_borrow, unsized_from),
                    lazy_callee,
                    defer,
                ),
            };
            if let (Some(r), Some(b)) = (&receiver_of, borrowed) {
                self.aliased_receiver_borrow(r, b);
            }
            if let (true, Some(late), Some(b)) = (known, late, borrowed) {
                let direct = derefs == 0 && steps.is_empty();
                let types = (callee, declared, signature);
                self.known_pick(c.method, types, (direct, &late), (receiver, b))?;
            }
            // A shared reference passed as it is meets the receiver.
            let met = (passed && receiver_of.is_none()).then_some(step);
            if met.is_some() {
                borrow_record = self.met_receiver(node, step, receiver, lazy_callee);
            }
            if late_callables {
                self.callable_use_proofs(node, c.method, &vars);
            }
            if defer {
                let late = lazy_callee.then(|| super::semantic::LateCall {
                    callee,
                    signature,
                    receiver,
                    borrowed: borrowed.or(met),
                    unsized_borrow,
                    record: borrow_record.take(),
                    open: borrow > 0 && self.open_numbers(vars[0]),
                });
                self.defer_pick(node, probes, (borrow > 0).then_some(adjusted), late);
                self.list_known_steps((node, c, borrow), ty, step, &vars);
            }
            if let Some(r) = receiver_of {
                self.receiver_records(node, r, receiver);
            }
            self.sem.calls.push(super::semantic::PendingCall {
                node,
                method: c.method,
                origin: self.listed_origin(c.origin),
                callee,
                derefs,
                borrowed,
                receiver,
                borrow_record,
            });
        } else if self.cx.types_view && c.origin == Origin::Inherent {
            // (A trait or object pick's view differs further: an object's
            // universal aliases.)
            signature = self.types_view_call(node, signature, (step, borrow), probes);
        }
        let (derefs, borrow, reborrow) =
            self.pick_adjustment(node, step, (derefs, borrow), &steps)?;
        self.method_fact(node, callee, (derefs, borrow), unsize, reborrow)?;
        self.method_arguments(
            node,
            c.method,
            (callee, signature),
            borrow > 0,
            (args, expect),
            first_projection,
        )
    }

    /// Progresses the pending goals before an argument whose `formal` is
    /// an open parameter of `method`'s trait in `callee`: the receiver's
    /// application decides it before the argument is checked, as rustc
    /// selects what it can for an argument's expectation (`x.g(|y| y +
    /// 1)` for `x: &dyn C<fn(u8) -> u8>` and `fn g(&self, f: F)` of
    /// `trait C<F>`; `borrowed-dispatch/slice`: `word.read(&data)` for a
    /// function item of a `&mut &[u8]` coerces the array borrow). An
    /// application an assumption of the method's trait may decide is met
    /// after the arguments, but for a closure
    /// (`pending-joins/wrong-rhs`: the reference's error is the call's).
    fn trait_argument(
        &mut self,
        arg: NodeId,
        (method, callee): (u32, T),
        formal: T,
    ) -> TResult<()> {
        let Some((at, on)) = self.open_trait_input(method, callee, formal) else {
            return Ok(());
        };
        if super::control::closure_argument(self.ast, arg) {
            return self.progress_pending();
        }
        let formal = self.inf.shallow(formal);
        match self.view(on) {
            View::Var(_) => Ok(()),
            _ => {
                let owner = self.cx.out.traits.trait_of_member(method).map(|t| t.def);
                if let Some(input) = owner.and_then(|t| self.coercion_input(t, on, at)) {
                    let _ = self.inf.unify(T::canon(input), formal, &self.cx.out.types);
                    return Ok(());
                }
                self.trait_input(method, formal)
            }
        }
    }

    /// The argument of `method`'s trait in `callee` that open type
    /// `formal` is, and the application's `Self`. An open `Self` decides
    /// no input: its goals stay pending, and a body of such calls would
    /// visit them all at each one.
    pub(super) fn open_trait_input(
        &mut self,
        method: u32,
        callee: T,
        formal: T,
    ) -> Option<(usize, T)> {
        if !matches!(self.view(formal), View::Var(_)) {
            return None;
        }
        let View::FnItem(_, _, targs) = self.view(callee) else {
            return None;
        };
        let formal = self.inf.shallow(formal);
        let own = self.cx.trait_param_count(method);
        let at = (0..own).find(|&at| {
            let param = self.inf.child(targs, &self.cx.out.types, at);
            self.inf.shallow(param) == formal
        })?;
        Some((at, self.inf.child(targs, &self.cx.out.types, 0)))
    }

    /// The call's side of method `method` picked at `node` (its callee and
    /// instantiated `signature`; `autoref` when the receiver is borrowed):
    /// the arguments coerced to the formal inputs (seeing the inputs the
    /// result's expectation `expect` implies), the projections the
    /// signature closed proved and well formed, the call's well-formedness
    /// rows, pins and opaques, then its fact. The call's result.
    fn method_arguments(
        &mut self,
        node: NodeId,
        method: u32,
        (callee, signature): (T, T),
        autoref: bool,
        (args, expect): (ListId, Option<T>),
        first_projection: usize,
    ) -> TResult<T> {
        let View::Function {
            params,
            result,
            is_unsafe,
            c_abi,
            ..
        } = self.view(signature)
        else {
            unreachable!("a signature");
        };
        let types = &self.cx.out.types;
        let count = self.inf.child_count(params, types);
        let formals: Vec<T> = (1..count)
            .map(|at| self.inf.child(params, types, at))
            .collect();
        let actuals: Vec<u32> = self.ast.list(args).to_vec();
        self.call_arity(node, c_abi, actuals.len(), formals.len())?;
        let (fixed, further) = actuals.split_at(formals.len());
        if expect.is_some() {
            self.bound_inputs(Some((method, callee)), result)?;
        }
        // A generic method's arguments, or a generic trait's method's, see
        // the inputs its result's expectation implies, as a call's do.
        let mut expected = match expect {
            Some(e) if result.as_canon().is_none() => self.expected_inputs(result, e, &formals),
            _ => Vec::new(),
        };
        let late_callee = self.sem.late_callee.take();
        let brought = first_projection.min(self.inf.projections.len())..self.inf.projections.len();
        self.inf.bring_from(brought.start, node.index());
        self.equate_results(brought.start);
        let own_projections = self.projections_in(brought.clone(), signature);
        // The semantic view normalizes the projections the receiver
        // closed before the arguments coerce, as a path's are
        // ([`Body::call`]; `7u8.get(&a)` proves `<u8 as Get>::Item`
        // before `&a`'s regions). A late family application of its
        // signature likewise (`x.get()` for `fn get<'a>(&'a self) ->
        // Self::V<'a>` proves `<opaque as Get>::V<'3>` before the goal
        // `opaque: Get`'s instance).
        let late = || self.sem.late_families.iter().any(|l| l.1 == node);
        if self.cx.semantics
            && (!own_projections.is_empty() || late())
            && self.inf.has_projection_work()
        {
            self.method_site_proofs(node, &own_projections, autoref, callee)?;
        }
        if self.cx.semantics {
            self.list_known_pick(node);
        }
        if !own_projections.is_empty() {
            self.needed_inputs(method, &own_projections);
        }
        let stated = expect.filter(|_| result.as_canon().is_none());
        let outer = std::mem::replace(&mut self.expected_result, stated.map(|e| (result, e)));
        // Closure arguments are checked after the others, as a path call's
        // are (`s.map(|x| x.count_ones(), 5u32)`).
        let arguments = Arguments {
            receiver: false,
            // Its receiver's borrow waits for the walk.
            plain: false,
            picked: std::mem::take(&mut self.sem.picked) == node.index() + 1,
            ..self.arguments_of(callee)
        };
        let outer_arguments = self.sem.arguments;
        for at in super::control::argument_order(self.ast, fixed) {
            let (raw, formal) = (fixed[at], formals[at]);
            let arg = self.site_item_argument(node, NodeId::from_index(raw));
            let goals = (self.goals.len(), self.inf.goal_serial);
            self.bound_inputs(Some((method, callee)), formal)?;
            self.trait_argument(arg, (method, callee), formal)?;
            // A goal that decided the input lets the expectation say more
            // of it (`Z.mk(&s)` for `E<dyn Tr>` with `impl<T: ?Sized>
            // Mk<&T, E<T>> for Z` takes `&dyn Tr`).
            if goals != (self.goals.len(), self.inf.goal_serial)
                && expected.get(at).is_some_and(Option::is_none)
                && let Some(e) = expect
            {
                expected = self.expected_inputs(result, e, &formals);
            }
            self.sem.arguments = arguments;
            match expected.get(at).copied().flatten() {
                Some(input) => {
                    self.note_open_referent(arg, input);
                    self.arg_coerce(arg, input, None)?;
                    self.unify(arg, formal, input)?;
                }
                None => {
                    self.arg_coerce(arg, formal, Some(node))?;
                }
            }
        }
        self.expected_result = outer;
        self.sem.arguments = outer_arguments;
        for &raw in further {
            self.variadic_arg(NodeId::from_index(raw))?;
        }
        self.note_open_result(node, result);
        // The call's unsafety follows its arguments' (the reference).
        self.call_permitted(node, is_unsafe, method);
        // The signature's projections the arguments completed are well
        // formed (`wrong-rhs`: `a.shift(1u16)` under `Shift<u32>`).
        if !own_projections.is_empty() {
            self.reject_unnormalizable(&own_projections, node)?;
        }
        let expected = expect.map(|e| (result, e));
        self.note_open_projections(brought, &own_projections, expected);
        if let Some((record, callee, receiver, signature)) = late_callee {
            let _ = self.complete(callee);
            let receiver = self.complete(receiver);
            let _ = self.complete(signature);
            if let Some(ty) = receiver {
                self.set_coerced(record, ty);
            }
        }
        self.call_pins()?;
        // A pending opaque result over the arguments' types is now their
        // application, or a defining body's hidden variable, before the
        // call's consumer meets it (the reference: `f(n - 1, true)` in
        // `f<T>` is `f::<bool>`'s opaque type at the `if`,
        // `recursive-results/changed`; `f(n - 1, x)` is the hidden type).
        if self.inf.has_opaques() {
            self.settle_opaques()?;
        }
        if self.cx.semantics {
            self.result_wf(node, callee, signature, Vec::new());
        }
        self.list_member_result(callee, result);
        self.fact(node, PFact::Call { signature });
        Ok(result)
    }

    /// The trait goal of pick `c` at `node` over its variables `vars`: a
    /// where-clause pick's trait arguments are the assumption's, checked
    /// once the arguments are; a trait member's pick proves its trait
    /// over them (`turbofish` gives the member's own arguments).
    fn push_pick_goal(
        &mut self,
        node: NodeId,
        c: Cand,
        vars: &[T],
        turbofish: Option<NodeId>,
        lazy_callee: bool,
    ) {
        if c.origin == Origin::Bound && c.assume != NONE {
            let n = self.cx.trait_param_count(c.method);
            self.pick_pin(node, vars[..n].to_vec(), c.assume, lazy_callee);
        } else if c.origin != Origin::Inherent {
            let trait_def = self
                .cx
                .out
                .traits
                .trait_of_member(c.method)
                .expect("a trait member")
                .def;
            let n = self.cx.trait_param_count(c.method);
            let own_args = turbofish.map_or_else(Vec::new, |g| self.written_args(g));
            let regions = self.member_regions(node, c.method, &[], &own_args);
            if vars.first().is_some_and(|&on| {
                matches!(self.view(on), View::Rigid) && self.known_object(on).is_none()
            }) {
                self.bound_traits.insert(trait_def, ());
            }
            if self.cx.semantics && c.origin == Origin::Bound {
                self.sem.picks.push((node, vars[..n].to_vec(), trait_def));
            }
            if self.cx.semantics {
                self.sem.pick_traits.insert(node.index(), trait_def);
            }
            self.push_member_goal(node, trait_def, vars[..n].to_vec(), regions);
        }
    }

    /// The semantic view's autoref borrow of a call `node`'s receiver
    /// `step` (`adjusted` the autoref, `receiver` the instantiated
    /// formal) under `borrow`, by kind: a by-value `Self`'s own autoref
    /// (region `self_borrow`), a deferred pick's borrow interned after its
    /// callee (an unsizing one of array `unsized_from` only for a lazy
    /// callee), or an eager one. Returns the borrow, an unsizing borrow's
    /// slice reference and the coercion record to patch.
    fn semantic_borrow(
        &mut self,
        node: NodeId,
        (step, adjusted, receiver): (T, T, T),
        (borrow, self_borrow, unsized_from): (u8, Option<Region>, Option<T>),
        lazy_callee: bool,
        defer: bool,
    ) -> (Option<T>, Option<T>, Option<u32>) {
        let mutable = borrow == 2;
        match self_borrow {
            Some(region) => (
                Some(self.self_borrow(node, (mutable, region), unsized_from, adjusted)),
                None,
                None,
            ),
            None if defer && borrow > 0 && unsized_from.is_none() => {
                let (borrowed, record) =
                    self.deferred_borrow(node, step, mutable, receiver, lazy_callee);
                (Some(borrowed), None, record)
            }
            None if lazy_callee && borrow > 0 => {
                let base = unsized_from.expect("an unsizing autoref");
                let (borrowed, unsized_, record) =
                    self.lazy_unsized_borrow(node, (step, base), mutable, receiver);
                (Some(borrowed), Some(unsized_), record)
            }
            None => (
                (borrow > 0)
                    .then(|| self.receiver_borrow(node, step, mutable, unsized_from, receiver)),
                None,
                None,
            ),
        }
    }

    /// Defers an inherent or lexical pick's probe steps `probes` and
    /// adjusted receiver to its `Method` fact (a lexical pick's callee
    /// and `late` types to the body's node types).
    fn defer_pick(
        &mut self,
        node: NodeId,
        probes: (u32, u32),
        adjusted: Option<T>,
        late: Option<super::semantic::LateCall>,
    ) {
        let lexical = late.is_some();
        let pick = super::semantic::DeferredPick {
            probes,
            adjusted,
            fresh: None,
            late,
            known: None,
        };
        self.sem.deferred_picks.insert(node.index(), pick);
        if lexical {
            self.sem.lexical_picks.push(node.index());
        }
    }

    /// The semantic view of a call `node` whose by-value receiver is the
    /// reborrow of a reference step: the call's late-bound regions, the
    /// universal aliases a where-clause pick needs, then the reborrow's
    /// `expression-borrow` region and type, which the method's receiver
    /// (under `vars`) meets; the callee and its instantiated signature
    /// after. Returns the instantiated signature, its receiver and the
    /// reborrow; the reborrow meets a receiver of another region by a
    /// same-shape coercion.
    fn reborrowed_call(
        &mut self,
        node: NodeId,
        c: Cand,
        (callee, signature, expect): (T, T, Option<T>),
        vars: &[T],
        (mutable, inner): (bool, T),
        aliasing: Option<(TyId, T)>,
    ) -> TResult<(T, T, T)> {
        let late = self.call_regions(node, signature);
        let expected = match (expect, self.view(signature)) {
            (Some(e), View::Function { result, .. }) => Some((result, e)),
            _ => None,
        };
        let pinned = self.probe_pins(node, expected);
        if pinned {
            self.inf.rollback();
        }
        let environment = self.environment_pick(c);
        let region = self.fresh_region(node, "expression-borrow");
        // A known reborrow is interned as the body ends, unless a goal
        // needs it first (`borrowed-receiver-reborrows-mutable-reference`,
        // `reference-self-reborrows-mutable-reference`).
        let lazy = inner.as_canon().is_some() && c.origin != Origin::Bound;
        let late = &late[..];
        let bound =
            c.origin == Origin::Bound && matches!(self.ast.node(node).kind, Kind::MethodCall(_));
        let (borrowed, mut actual) = match lazy {
            true => {
                let shape = self.inf.shape(Shape::Reference(mutable, region, inner));
                self.lazy_borrows.insert(shape, ());
                (shape, None)
            }
            false if bound => {
                let borrow = Shape::Reference(mutable, region, inner);
                (self.inf.shape(borrow), None)
            }
            false => {
                let borrowed = self.reference(mutable, region, inner);
                (borrowed, self.complete(borrowed))
            }
        };
        let sig =
            super::elab::signature_of(&self.cx.out.types, self.cx.out.def_ty[c.method as usize]);
        let TyKind::Function { params, result, .. } = self.cx.out.types.kind(sig) else {
            unreachable!("a method signature");
        };
        let first = self.cx.out.types.list(params)[0];
        if bound {
            let own = self.inf.instantiate(&mut self.cx.out.types, first, vars);
            self.unify(node, own, borrowed)?;
            self.known_signature(c.method, signature, late)?;
            actual = self.complete(borrowed);
        }
        match (aliasing, expect) {
            (Some((result, e)), _) => self.alias_expectation(node, result, e),
            // A late-bound result meets the expectation under the aliases
            // (`named-iter-mut`: `IterMut<'2, T>` for `s.iter_mut()`
            // returning `IterMut<'a, T>`).
            (None, Some(e)) if environment => self.alias_late_expectation(result, e),
            _ => {}
        }
        if !bound {
            let own = self.inf.instantiate(&mut self.cx.out.types, first, vars);
            self.unify(node, own, borrowed)?;
        }
        // A trait candidate's goal, its `Self` now the reborrow, commits
        // before the callee is interned (`dot-reference-self`).
        if c.origin == Origin::Lexical {
            self.process_goals()?;
            self.resolve_let_borrows();
        }
        // The callee as the pick makes it (rolled back after).
        let probed = pinned && self.probe_pins(node, expected);
        self.sem.picks.retain(|p| p.0 != node);
        // A callee its arguments still decide (a method's own type
        // parameter) is interned after them; its receiver's coercion is
        // recorded here (`bound-method-other-subject`).
        if self.has_vars(callee) {
            if probed {
                self.inf.rollback();
            }
            let signature = self.instantiate_late(signature, late);
            let receiver = match self.view(signature) {
                View::Function { params, .. } => self.inf.child(params, &self.cx.out.types, 0),
                _ => borrowed,
            };
            if lazy {
                self.sem.late_callee = Some((self.region_count(), callee, receiver, signature));
                self.lazy_coercion(node, borrowed, NONE, RECEIVER_SAME);
            } else if let Some(actual) = actual {
                self.sem.late_callee = Some((self.region_count(), callee, receiver, signature));
                self.push_region(super::RegionRecord::Coercion {
                    body: (self.file, self.root.index()),
                    source: (self.file, node.index()),
                    actual,
                    expected: actual,
                    kind: RECEIVER_SAME,
                });
            }
            return Ok((signature, receiver, borrowed));
        }
        if bound {
            return Ok(self.late_bound_callee(
                node,
                (callee, signature),
                late,
                (borrowed, actual),
                probed,
            ));
        }
        if c.origin != Origin::Inherent {
            let _ = self.complete(callee);
        }
        let _ = self.complete(signature);
        let instantiated = self.instantiate_late(signature, late);
        if probed {
            if let View::Function { params, .. } = self.view(instantiated) {
                let receiver = self.inf.child(params, &self.cx.out.types, 0);
                let _ = self.complete(receiver);
            }
            let _ = self.complete(instantiated);
            self.inf.rollback();
        }
        let signature = self.instantiate_late(signature, late);
        let receiver = match self.view(signature) {
            View::Function { params, .. } => self.inf.child(params, &self.cx.out.types, 0),
            _ => borrowed,
        };
        if lazy {
            let differs = match self.view(receiver) {
                View::Reference(_, r, _) => r != region,
                _ => true,
            };
            if differs && let Some(expected) = self.complete(receiver) {
                self.lazy_coercion(node, borrowed, expected, RECEIVER_SAME);
            }
        } else if let (Some(actual), Some(expected)) = (actual, self.complete(receiver))
            && actual != expected
        {
            self.push_region(super::RegionRecord::Coercion {
                body: (self.file, self.root.index()),
                source: (self.file, node.index()),
                actual,
                expected,
                kind: RECEIVER_SAME,
            });
        }
        Ok((signature, receiver, borrowed))
    }

    /// Interns what a where-clause pick of a reference's referent knows
    /// of its callee's `signature` before the receiver's borrow: its
    /// inputs, the signature, unless `method`'s result is a projection or
    /// it has early lifetimes, and then its form under the call's `late`
    /// regions where an input is a projection, which the arguments' check
    /// needs normalized (`r.a()` for `r: &C`, `C: A` interns `fn(&C)`
    /// before `&'3 C`; `r.run(i)` for `fn run(&self, i: Self::I)` also
    /// `&'1 C` and `fn(&'1 C, C::I)`; `r.make()` for `-> Self::I` only
    /// `&C`).
    fn known_signature(&mut self, method: u32, signature: T, late: &[Region]) -> TResult<()> {
        let (known, projects) = self.projected_signature(method);
        if !known || self.cx.out.generics_of(method).0.iter().any(|p| p.early) {
            self.known_inputs(signature);
            return Ok(());
        }
        if projects {
            self.normalize_projections()?;
        }
        let _ = self.complete(signature);
        if projects {
            let instance = self.instantiate_late(signature, late);
            let _ = self.complete(instance);
        }
        Ok(())
    }

    /// Whether `method`'s declared result has no projection, and whether
    /// an input has one.
    fn projected_signature(&self, method: u32) -> (bool, bool) {
        let types = &self.cx.out.types;
        let declared = super::elab::signature_of(types, self.cx.out.def_ty[method as usize]);
        match types.kind(declared) {
            TyKind::Function { params, result, .. } => (
                !types.has_projections(result),
                (types.list(params).iter()).any(|&p| types.has_projections(p)),
            ),
            _ => (false, false),
        }
    }

    /// Interns the known inputs of `signature`.
    fn known_inputs(&mut self, signature: T) {
        let View::Function { params, .. } = self.view(signature) else {
            return;
        };
        for at in 0..self.inf.child_count(params, &self.cx.out.types) {
            let input = self.inf.child(params, &self.cx.out.types, at);
            let _ = self.complete(input);
        }
    }

    /// Whether pick `c`'s `autoref` of `step` is a [`Body::known_autoref`]:
    /// it interns the probe steps `probes` and the `adjusted` receiver
    /// here; the steps left to defer.
    fn known_probes(
        &mut self,
        autoref: bool,
        c: Cand,
        (step, adjusted): (T, T),
        probes: (u32, u32),
    ) -> (bool, (u32, u32)) {
        if !autoref || !self.known_autoref(c, step) {
            return (false, probes);
        }
        self.intern_probe_steps(probes);
        let _ = self.complete(adjusted);
        (true, (0, 0))
    }

    /// Whether where-clause pick `c`'s autoref of `step` interns its types
    /// at its selection ([`Body::known_pick`]): not by a quantified
    /// assumption, whose instances come first, nor in the bound checking
    /// view of an argument-position `impl` type in a body with lifetimes,
    /// whose borrow does (`anonymous-inputs/captured-lifetime`).
    fn known_autoref(&mut self, c: Cand, step: T) -> bool {
        if c.origin != Origin::Bound || self.by_value_self(c.method) || c.assume == NONE {
            return false;
        }
        let assumed = self.env()[c.assume as usize];
        if super::quantified::ref_has_local(&self.cx.out.types, &assumed) {
            return false;
        }
        let step = self.inf.shallow(step).as_canon();
        let synthetic = self.cx.generic_semantics
            && self.has_lifetimes()
            && (self.cx.params_of(self.def).iter())
                .any(|p| Some(p.term) == step && self.cx.is_synthetic(p));
        !synthetic
    }

    /// The item type of pick `c`, declared as `ty`, at call `node` over its
    /// early lifetimes; a trait method's receiver is listed first
    /// ([`Body::list_built_receiver`]).
    fn picked_item(&mut self, node: NodeId, c: Cand, ty: TyId) -> TyId {
        match c.origin {
            Origin::Inherent => self.inherent_item(node, c.method, ty),
            _ => {
                self.list_built_receiver(node);
                self.early_item(node, c.method, ty)
            }
        }
    }

    /// Whether a known pick of `method` is listed as its call is typed
    /// ([`Body::list_known_pick`]), not at its selection: of a place that
    /// is no reference's referent (`direct`), with a projection in its
    /// result, which the call's proofs normalize
    /// ([`Body::waits_result`]).
    fn lists_as_typed(&self, method: u32, direct: bool) -> bool {
        direct && !self.projected_signature(method).0 && !self.waits_result(method)
    }

    /// Whether `method`'s result is itself a projection, whose signature
    /// the projection view lists at the write-back: the bound checking
    /// view, and either of one inside another type (`V<Self::I>`), as the
    /// call is typed.
    pub(super) fn waits_result(&self, method: u32) -> bool {
        let types = &self.cx.out.types;
        let declared = super::elab::signature_of(types, self.cx.out.def_ty[method as usize]);
        !self.cx.generic_semantics
            && matches!(types.kind(declared), TyKind::Function { result, .. }
                if matches!(types.kind(result), TyKind::Projection { .. }))
    }

    /// Interns a where-clause pick's types at its selection, of a receiver
    /// of known type its autoref `borrowed` last: of a place that is no
    /// reference's referent (`direct`) its inputs, callee, formal receiver
    /// and `instance`, unless the result has a projection
    /// ([`Body::known_signature`]).
    fn known_pick(
        &mut self,
        method: u32,
        (callee, signature, instance): (T, T, T),
        (direct, late): (bool, &[Region]),
        (receiver, borrowed): (T, T),
    ) -> TResult<()> {
        if direct {
            let settled = self.projected_signature(method).0;
            self.known_inputs(signature);
            if settled {
                self.normalize_projections()?;
                let _ = self.complete(signature);
                let _ = self.complete(callee);
            }
            let _ = self.complete(receiver);
            if settled {
                let _ = self.complete(instance);
            }
        } else {
            self.known_signature(method, signature, late)?;
        }
        if self.sem.known_receiver {
            let _ = self.complete(borrowed);
        }
        Ok(())
    }

    /// A reborrowed where-clause pick's callee, formal receiver and
    /// instantiated signature at call `node`, interned as the body's walk
    /// leaves its receiver, after the types the statements after it
    /// intern; its receiver coercion's record is patched then (`let v =
    /// t.value(); let w = &3u16;` for `t: &T`, `T: R` interns `&'5 u16`
    /// before `<T as R>::value`, `&'1 T` and `fn(&'1 T) -> u8`). Returns
    /// the instantiated signature, its receiver and the reborrow.
    fn late_bound_callee(
        &mut self,
        node: NodeId,
        (callee, signature): (T, T),
        late: &[Region],
        (borrowed, actual): (T, Option<TyId>),
        probed: bool,
    ) -> (T, T, T) {
        if probed {
            self.inf.rollback();
        }
        let signature = self.instantiate_late_lazy(node, signature, late);
        let receiver = match self.view(signature) {
            View::Function { params, .. } => self.inf.child(params, &self.cx.out.types, 0),
            _ => borrowed,
        };
        let record = actual.map(|actual| {
            self.push_region_at(super::RegionRecord::Coercion {
                body: (self.file, self.root.index()),
                source: (self.file, node.index()),
                actual,
                expected: actual,
                kind: RECEIVER_SAME,
            })
        });
        let late = super::semantic::LateCall {
            callee,
            signature,
            receiver,
            borrowed: Some(borrowed),
            unsized_borrow: None,
            record,
            open: false,
        };
        self.defer_pick(node, (0, 0), None, Some(late));
        (signature, receiver, borrowed)
    }

    /// Whether a where-clause pick (lifetime arguments `pin`) meets
    /// quantified assumption `assume`, whose instances
    /// [`Body::pin_regions`] records.
    fn quantified_pick(&mut self, pin: Option<super::ty::List>, assume: u32) -> bool {
        if pin.is_none() {
            return false;
        }
        let a = self.env()[assume as usize];
        super::quantified::ref_has_local(&self.cx.out.types, &a)
    }

    /// A where-clause pick's lifetime arguments at `node` (its goal's),
    /// recording a quantified assumption's instances
    /// (`inherited-universal`).
    fn pin_regions(
        &mut self,
        node: NodeId,
        c: Cand,
        turbofish: Option<NodeId>,
    ) -> Option<super::ty::List> {
        if c.origin != Origin::Bound || c.assume == NONE {
            return None;
        }
        let own_args = turbofish.map_or_else(Vec::new, |g| self.written_args(g));
        let regions = self.member_regions(node, c.method, &[], &own_args);
        if self.cx.semantics {
            let r = self.env()[c.assume as usize];
            let commit = super::solve::Commit {
                node,
                top: true,
                regions,
                binder: 0,
                elaborated: false,
                serial: 0,
            };
            self.alias_assumption_regions(commit, r);
        }
        regions
    }

    /// Whether the body's function has lifetime parameters.
    fn has_lifetimes(&self) -> bool {
        if !self.aliases.is_empty() {
            return true;
        }
        let count = match self.cx.impl_frames.get(&self.def) {
            Some(frame) => frame.count,
            None if self.def != NONE => self.cx.out.generics_of(self.def).0.len() as u32,
            None => 0,
        };
        count != 0 && self.cx.k.defs[self.def as usize].kind != DefKind::Const
    }

    /// The semantic view's autoref of a where-clause pick's receiver
    /// `step` at call `node` in a body with lifetime parameters, before
    /// the pick's step: the call's late-bound regions (under its early
    /// `item`), the body's universal aliases, then the borrow's
    /// `expression-borrow` region and type (`x.value()` for `x: T`, `T:
    /// Value` in `fn f<'a, T: Value>(x: T, y: &'a u8)` interns `&'3 T`
    /// before `&'static T` and `<T as Value>::value`;
    /// `anonymous-inputs/captured-lifetime`). Without lifetimes the borrow
    /// waits for the body's end (`fn f<T: Value>(x: T)`). Returns the late
    /// regions and the borrow.
    fn aliased_autoref(
        &mut self,
        node: NodeId,
        (c, item): (Cand, TyId),
        step: T,
        (borrow, unsized_from): (u8, Option<T>),
    ) -> Option<(Vec<Region>, T)> {
        if !self.cx.semantics
            || c.origin != Origin::Bound
            || borrow == 0
            || unsized_from.is_some()
            || self.by_value_self(c.method)
        {
            return None;
        }
        if !self.has_lifetimes() {
            return None;
        }
        let signature = super::elab::signature_of(&self.cx.out.types, item);
        let late = self.call_regions(node, T::canon(signature));
        self.ensure_aliases(node);
        let region = self.fresh_region(node, "expression-borrow");
        let borrowed = self.inf.shape(Shape::Reference(borrow == 2, region, step));
        Some((late, borrowed))
    }

    /// A pick's instantiated signature: a lazy callee's left uninterned,
    /// else under the late regions [`Body::aliased_autoref`] made first
    /// (`late`) or fresh ones.
    fn instantiate_pick(
        &mut self,
        node: NodeId,
        signature: T,
        lazy_callee: bool,
        late: Option<&[Region]>,
    ) -> T {
        if lazy_callee {
            let late = match late {
                Some(late) => late.to_vec(),
                None => self.call_regions(node, signature),
            };
            return self.instantiate_late_lazy(node, signature, &late);
        }
        let _ = self.complete(signature);
        match late {
            Some(late) => self.instantiate_late(signature, late),
            None => self.instantiate_call(node, signature),
        }
    }

    /// The same-shape record of [`Body::aliased_autoref`]'s `borrowed`
    /// meeting the instantiated formal receiver; the borrow.
    /// A lazy callee's record is filled once its formal receiver is
    /// interned with it (its index returned).
    fn aliased_autoref_record(
        &mut self,
        node: NodeId,
        borrowed: T,
        formal: T,
        lazy: bool,
    ) -> Option<u32> {
        let types = match lazy {
            true => (!self.has_vars(formal)).then_some((NONE, NONE)),
            false => self.complete(borrowed).zip(self.complete(formal)),
        };
        let (actual, expected) = types?;
        let at = self.push_region_at(super::RegionRecord::Coercion {
            body: (self.file, self.root.index()),
            source: (self.file, node.index()),
            actual,
            expected,
            kind: RECEIVER_SAME,
        });
        lazy.then_some(at)
    }

    /// A bound pick's autoref'd step, interned after its early item
    /// ([`Body::probe_adjusted`]).
    fn bound_step(&mut self, c: Cand, step: T, borrow: u8) {
        if self.cx.semantics && c.origin == Origin::Bound && borrow > 0 {
            let step = self.adjusted(step, borrow);
            let _ = self.complete(step);
        }
    }

    /// The semantic view's autoref of receiver `step` (the array an
    /// unsizing autoref borrows, `unsized_from`): a fresh
    /// `expression-borrow` region at call `node`, whose reference meets
    /// the instantiated formal receiver by a same-shape (or
    /// array-to-slice) coercion.
    fn receiver_borrow(
        &mut self,
        node: NodeId,
        step: T,
        mutable: bool,
        unsized_from: Option<T>,
        formal: T,
    ) -> T {
        let region = self.fresh_region(node, "expression-borrow");
        let base = unsized_from.unwrap_or(step);
        // A known receiver's autoref is interned as the body ends
        // (`borrowed-receiver-reborrows-mutable-reference`).
        if unsized_from.is_none() && base.as_canon().is_some() {
            let borrowed = self.inf.shape(Shape::Reference(mutable, region, base));
            self.lazy_borrows.insert(borrowed, ());
            if let Some(expected) = self.complete(formal) {
                self.lazy_coercion(node, borrowed, expected, RECEIVER_SAME);
                // Interned as the writeback leaves the receiver, before
                // the arguments' borrows (`x.read(&a)` for `x: T`
                // interns `&'3 T`, then `&'4 u8`).
                if self.cx.semantics
                    && let Kind::MethodCall(m) = self.ast.node(node).kind
                {
                    let at = self.deferred_count() - 1;
                    self.sem
                        .join_borrows
                        .insert(at, self.ast.method(m).receiver.index());
                }
            }
            return borrowed;
        }
        let borrowed = self.reference(mutable, region, base);
        let actual = self.complete(borrowed);
        let kind = match unsized_from {
            Some(_) => {
                let unsized_ = self.reference(mutable, region, step);
                let _ = self.complete(unsized_);
                RECEIVER_UNSIZE
            }
            None => RECEIVER_SAME,
        };
        if let (Some(actual), Some(expected)) = (actual, self.complete(formal)) {
            let record = super::RegionRecord::Coercion {
                body: (self.file, self.root.index()),
                source: (self.file, node.index()),
                actual,
                expected,
                kind,
            };
            self.push_region(record);
        }
        borrowed
    }

    /// The same-shape coercion of a shared reference `step` to the formal
    /// receiver it is passed as at call `node`; a lazy callee's, interned
    /// with it, is patched then (its record's index returned).
    fn met_receiver(&mut self, node: NodeId, step: T, formal: T, lazy: bool) -> Option<u32> {
        let types = match lazy {
            true => Some((NONE, NONE)),
            false => self.complete(step).zip(self.complete(formal)),
        };
        let at = types.map(|(actual, expected)| {
            self.push_region_at(super::RegionRecord::Coercion {
                body: (self.file, self.root.index()),
                source: (self.file, node.index()),
                actual,
                expected,
                kind: RECEIVER_SAME,
            })
        });
        at.filter(|_| lazy)
    }

    /// An inherent pick's autoref of receiver `step`: a fresh
    /// `expression-borrow` region at call `node` whose reference, interned
    /// after the callee as the body ends, meets the instantiated formal
    /// receiver by a same-shape coercion (its record's index returned).
    fn deferred_borrow(
        &mut self,
        node: NodeId,
        step: T,
        mutable: bool,
        formal: T,
        lazy: bool,
    ) -> (T, Option<u32>) {
        let region = self.fresh_region(node, "expression-borrow");
        let borrowed = self.inf.shape(Shape::Reference(mutable, region, step));
        // A lazy callee's formal receiver is interned with it.
        let expected = match lazy {
            true => (!self.has_vars(formal) || self.open_numbers(formal)).then_some(NONE),
            false => self.complete(formal),
        };
        let record = expected.map(|expected| {
            self.push_region_at(super::RegionRecord::Coercion {
                body: (self.file, self.root.index()),
                source: (self.file, node.index()),
                actual: NONE,
                expected,
                kind: RECEIVER_SAME,
            })
        });
        (borrowed, record)
    }

    /// A lazy callee's unsizing autoref of array `base` to slice `step`
    /// at call `node`: a fresh `expression-borrow` region, the array's
    /// borrow and its slice, interned after the callee with the formal
    /// receiver, which they meet by an array-to-slice coercion (the
    /// record's index returned).
    fn lazy_unsized_borrow(
        &mut self,
        node: NodeId,
        (step, base): (T, T),
        mutable: bool,
        formal: T,
    ) -> (T, T, Option<u32>) {
        let region = self.fresh_region(node, "expression-borrow");
        let borrowed = self.inf.shape(Shape::Reference(mutable, region, base));
        let unsized_ = self.inf.shape(Shape::Reference(mutable, region, step));
        let record = (!self.has_vars(formal) && !self.has_vars(base)).then(|| {
            self.push_region_at(super::RegionRecord::Coercion {
                body: (self.file, self.root.index()),
                source: (self.file, node.index()),
                actual: NONE,
                expected: NONE,
                kind: RECEIVER_UNSIZE,
            })
        });
        (borrowed, unsized_, record)
    }

    /// Whether pick `c` resolves its obligations under the body's
    /// environment at the call, creating the universal aliases after its
    /// late-bound regions and before its receiver's borrow: a trait
    /// member's pick, or an inherent method of a `Self` that is not an
    /// aggregate (the slice `len` and `iter_mut`; operator typing:
    /// `x.m()` for `impl Tr for S`, `s.iter_mut()`; none for an
    /// aggregate's inherent `x.m()`, `w0`–`w2`).
    fn environment_pick(&self, c: Cand) -> bool {
        match c.origin {
            Origin::Lexical => true,
            Origin::Bound => false,
            Origin::Inherent => self
                .cx
                .out
                .inherent
                .members
                .get(&c.method)
                .and_then(|owner| self.cx.out.inherent.selfs.get(owner))
                .is_some_and(|s| !matches!(self.cx.out.types.kind(s.template), TyKind::Adt { .. })),
        }
    }

    /// Whether trait member `method` takes its `Self` by value.
    pub(super) fn by_value_self(&self, method: u32) -> bool {
        let Some(t) = self.cx.out.traits.trait_of_member(method) else {
            return false;
        };
        let types = &self.cx.out.types;
        let sig = super::elab::signature_of(types, self.cx.out.def_ty[method as usize]);
        match types.kind(sig) {
            TyKind::Function { params, .. } => types.list(params).first() == Some(&t.self_term),
            _ => false,
        }
    }

    /// The autoref of a by-value `Self` receiver, which is `Self` (the
    /// borrow of an unsized array step coerces to it as the body ends).
    fn self_borrow(
        &mut self,
        node: NodeId,
        (mutable, region): (bool, Region),
        unsized_from: Option<T>,
        adjusted: T,
    ) -> T {
        let Some(base) = unsized_from else {
            return adjusted;
        };
        let borrowed = self.inf.shape(Shape::Reference(mutable, region, base));
        self.lazy_borrows.insert(borrowed, ());
        if let Some(expected) = self.complete(adjusted) {
            self.lazy_coercion(node, borrowed, expected, RECEIVER_UNSIZE);
        }
        borrowed
    }

    /// `&'region (mut) referent`, canonical when the referent is.
    pub(super) fn reference(&mut self, mutable: bool, region: Region, referent: T) -> T {
        match referent.as_canon() {
            Some(r) => T::canon(self.cx.out.types.intern(TyKind::Reference {
                mutable,
                region,
                referent: r,
            })),
            None => self.inf.shape(Shape::Reference(mutable, region, referent)),
        }
    }

    /// Records an autoref of a field or element receiver for the packed
    /// borrow check (the rule for `&place`, at the call).
    fn autoref_place(&mut self, node: NodeId) {
        let mut place = match self.ast.node(node).kind {
            Kind::MethodCall(id) => self.ast.method(id).receiver,
            Kind::GenericMethodCall { receiver, .. } => receiver,
            _ => return,
        };
        while let Kind::Group(inner) = self.ast.node(place).kind {
            place = inner;
        }
        if matches!(
            self.ast.node(place).kind,
            Kind::Field { .. } | Kind::Index { .. }
        ) {
            let record = super::layout::PlaceBorrow {
                file: self.file,
                node: node.index(),
                place: place.index(),
                function: self.packed_reference_site(place),
                binding: false,
                pattern: 0,
            };
            self.cx.place_borrows.push(record);
        }
    }

    /// Unifies a method's own parameters with the arguments its
    /// turbofish writes.
    pub(super) fn own_args(
        &mut self,
        node: NodeId,
        generic: NodeId,
        method: u32,
        vars: &[T],
    ) -> TResult<()> {
        let owner = self.cx.params_of(method).len() - self.cx.own_param_count(method);
        let written = self.written_args(generic);
        // Leading lifetimes name the member's own early-bound ones.
        let lifetimes = written
            .iter()
            .take_while(|&&a| self.cx.is_lifetime(self.file, a))
            .count();
        if lifetimes > 0 {
            // A method call may give any number of them to a method that has
            // a late-bound one too, `&self`'s say.
            let call = matches!(self.ast.node(node).kind, Kind::GenericMethodCall { .. });
            let late = self.cx.out.generics_of(method).0.iter().any(|p| !p.early);
            if !(call && late) && lifetimes != self.cx.out.own_early(method).len() {
                return Err(self.error(node, super::pathlifetimes::LATE_EXPLICIT));
            }
            if late {
                self.lifetimes_beside_late(written[0])?;
            }
        }
        let written: Vec<NodeId> = written
            .into_iter()
            .filter(|&a| !self.cx.is_lifetime(self.file, a))
            .collect();
        if written.is_empty() {
            return Ok(());
        }
        let mut params: Vec<super::generics::ParamDecl> =
            self.cx.params_of(method)[owner..].to_vec();
        // Synthetic parameters are inferred.
        params.truncate(self.cx.explicit_count(&params));
        // rustc reports a wrong count at a path's member segment (a
        // method call's at the call).
        if written.len() != params.len() {
            let at = match self.ast.node(node).kind {
                Kind::MethodCall { .. } | Kind::GenericMethodCall { .. } => node,
                _ => generic,
            };
            return Err(self.error(at, super::generics::VALUE_COUNT));
        }
        for (at, (param, arg)) in params.iter().zip(written).enumerate() {
            // An ill-formed argument's built-in failure is reported late,
            // at the argument ([`super::builtinwf`]).
            let lowered =
                self.in_body_lower_as(arg, false, |cx, lower| cx.lower_arg(lower, param, arg));
            let t = match lowered {
                Ok(t) => t,
                // A type for a const parameter, or the reverse.
                Err(e)
                    if e.message == super::generics::TYPE_KIND
                        || e.message == super::generics::CONST_KIND =>
                {
                    return Err(self.error(node, METHOD_KIND));
                }
                Err(e) => return Err(e),
            };
            let t = self.aliased_own(node, method, t);
            self.unify(arg, vars[owner + at], t)?;
        }
        Ok(())
    }

    /// Whether the use at `node`, a path, a call or a method call, writes
    /// generic arguments.
    pub(super) fn use_writes_args(&self, node: NodeId) -> bool {
        match self.ast.node(node).kind {
            Kind::GenericMethodCall { .. } => true,
            Kind::Call { callee, .. } => self.use_writes_args(callee),
            _ => !self.written_args(node).is_empty(),
        }
    }

    /// The arguments an applied segment `f::<..>` (`generic` itself, or
    /// a path ending in it) writes.
    fn written_args(&self, generic: NodeId) -> Vec<NodeId> {
        match self.ast.node(generic).kind {
            Kind::Applied { args, .. } => self
                .ast
                .list(args)
                .iter()
                .map(|&raw| NodeId::from_index(raw))
                .collect(),
            _ => self.cx.path_args(self.file, generic),
        }
    }

    /// The arguments of a direct trait member path `Trait::f` (`def` the
    /// member): a fresh `Self`, the trait segment's written arguments or
    /// fresh ones, and the member's own; the trait goal is pushed.
    pub fn trait_member_targs(&mut self, node: NodeId, def: u32) -> TResult<Vec<T>> {
        let n = self.cx.trait_param_count(def);
        let total = self.cx.params_of(def).len();
        let vars: Vec<T> = (0..total)
            .map(|_| self.inf.new_var(VarKind::General))
            .collect();
        let trait_def = self
            .cx
            .out
            .traits
            .trait_of_member(def)
            .expect("a trait member")
            .def;
        let mut trait_args: Vec<NodeId> = Vec::new();
        let mut trait_targs: Vec<T> = Vec::new();
        // `Trait::<A>::f` writes the trait's arguments on its segment.
        if let Kind::Path { segments, .. } = self.ast.node(node).kind {
            let segs: Vec<u32> = self.ast.list(segments).to_vec();
            if segs.len() >= 2 {
                let seg = NodeId::from_index(segs[segs.len() - 2]);
                if let Kind::Applied { args, .. } = self.ast.node(seg).kind {
                    let key = crate::names::node_key(self.file, node.index());
                    self.cx.out.trait_segments.insert(key, seg.index());
                    let written: Vec<NodeId> = self
                        .ast
                        .list(args)
                        .iter()
                        .map(|&raw| NodeId::from_index(raw))
                        .collect();
                    trait_args.clone_from(&written);
                    let has_types = written.iter().any(|&a| !self.cx.is_lifetime(self.file, a));
                    let lifetimes = written
                        .iter()
                        .take_while(|&&a| self.cx.is_lifetime(self.file, a))
                        .count();
                    let declared = self
                        .cx
                        .out
                        .traits
                        .trait_of_member(def)
                        .map_or(0, |t| t.lifetimes as usize);
                    if lifetimes != 0 && lifetimes != declared {
                        return Err(self.error(node, super::elab::LIFETIME_COUNT));
                    }
                    // Only lifetimes written: the trait's arguments are
                    // inferred; otherwise omitted ones take defaults.
                    if has_types {
                        let prefix = [vars[0]];
                        let targs = self.in_body_lower_pub(seg, |cx, lower| {
                            cx.type_args_with(
                                lower,
                                seg,
                                &written,
                                trait_def,
                                super::generics::Omitted::Default,
                                &prefix,
                            )
                        })?;
                        trait_targs = targs;
                    }
                }
            }
        }
        let own_args = self.cx.path_args(self.file, node);
        let regions = self.member_regions(node, def, &trait_args, &own_args);
        let trait_targs = self.aliased_member_args(node, def, trait_targs);
        for (at, t) in trait_targs.into_iter().enumerate().skip(1) {
            self.unify(node, vars[at], t)?;
        }
        self.push_member_goal(node, trait_def, vars[..n].to_vec(), regions);
        self.last_segment_args(node, def, &vars)?;
        self.trait_path(node, def, trait_def, true, false, None);
        Ok(vars)
    }

    /// Whether an assumption of the body is on trait `trait_def` with
    /// the arguments `targs`.
    fn assumption_names(&mut self, trait_def: u32, targs: &[T]) -> bool {
        let env = self.env();
        !self.env_matches(&env, trait_def, targs).is_empty()
    }

    /// Records a trait member path's selection for the semantic view. In
    /// a body typed early for a type's constant only its own trait's
    /// `Self` assumption names a member, its item's bounds coming later
    /// (`const-arguments/transitive-value`,
    /// `definition-readiness/generic-callable-early`).
    fn trait_path(
        &mut self,
        node: NodeId,
        method: u32,
        trait_def: u32,
        explicit: bool,
        bound: bool,
        subject: Option<NodeId>,
    ) {
        if !self.cx.semantics {
            return;
        }
        let file = self.file;
        let traits = &self.cx.out.traits;
        let ready = self.cx.anon.depth == 0
            || (traits.trait_of_member(self.def)).is_some_and(|t| t.def == trait_def);
        self.sem.paths.push(super::semantic::Path {
            source: (file, node.index()),
            method,
            kind: super::semantic::PathKind::Trait {
                trait_def,
                explicit,
                bound: bound && ready,
                subject: subject.map(|n| (file, n.index())),
            },
        });
    }

    /// Unifies a member's own parameters with the arguments the last
    /// segment of path `node` writes.
    fn last_segment_args(&mut self, node: NodeId, def: u32, vars: &[T]) -> TResult<()> {
        let Kind::Path { segments, .. } = self.ast.node(node).kind else {
            return Ok(());
        };
        let Some(&last) = self.ast.list(segments).last() else {
            return Ok(());
        };
        let last = NodeId::from_index(last);
        if !matches!(self.ast.node(last).kind, Kind::Applied { .. }) {
            return Ok(());
        }
        self.own_args(node, last, def, vars)
    }

    /// A value path relative to a type that names a trait member
    /// (`T::f`, `Self::f`, `S::f`, `u8::f`): the member and its arguments.
    pub fn relative_member(&mut self, node: NodeId) -> TResult<Option<(u32, Vec<T>)>> {
        let key = crate::names::node_key(self.file, node.index());
        let Some(&base) = self.cx.drops.associated.get(&key) else {
            return Ok(None);
        };
        let Kind::Path { segments, .. } = self.ast.node(node).kind else {
            return Ok(None);
        };
        let Some(&last) = self.ast.list(segments).last() else {
            return Ok(None);
        };
        let last = NodeId::from_index(last);
        let name_span = match self.ast.node(last).kind {
            Kind::Name => self.ast.node(last).span,
            Kind::Applied { base: inner, .. } => self.ast.node(inner).span,
            _ => return Ok(None),
        };
        let name = self.span_name(name_span);
        let k = self.cx.k;
        let segs = self.ast.list(segments);
        if segs.len() >= 3
            && matches!(
                k.defs[base as usize].kind,
                DefKind::Generic | DefKind::SelfType
            )
            && matches!(self.ast.node(NodeId::from_index(segs[1])).kind, Kind::Name)
        {
            return self.projected_member(node, base, segs);
        }
        // An associated type of any other base is ambiguous (rustc
        // E0223: `u8::Nothing::MAX`, `S::Out::f`); its member is not the
        // base's.
        if self.cx.ambiguous_associated(self.file, node) {
            return Err(self.error(node, MISSING_VALUE));
        }
        // A parameter or `Self` prefix takes no arguments.
        if let Some(&prefix) = segs.len().checked_sub(2).and_then(|at| segs.get(at))
            && let Kind::Applied { args, .. } = self.ast.node(NodeId::from_index(prefix)).kind
            && !self.ast.list(args).is_empty()
        {
            match k.defs[base as usize].kind {
                DefKind::Generic | DefKind::Primitive => {
                    return Err(self.error(node, super::elab::LIFETIME_COUNT));
                }
                DefKind::SelfType => return Err(self.error(node, super::body::SELF_ARGS)),
                _ => {}
            }
        }
        let self_ty: T = match k.defs[base as usize].kind {
            DefKind::Generic => match self.cx.out.param_terms.get(&base) {
                Some(&term) => T::canon(term),
                None => return Ok(None),
            },
            DefKind::SelfType => match self.trait_impl_self(node, base)? {
                Some(template) => T::canon(template),
                None => match self.cx.out.traits.selfs.get(&base) {
                    Some(info) => T::canon(info.template),
                    None => match self.cx.out.inherent.selfs.get(&base) {
                        Some(info) => T::canon(info.template),
                        None => return Ok(None),
                    },
                },
            },
            DefKind::Primitive => T::canon(self.cx.out.def_ty[base as usize]),
            // The arguments it writes are in normal form in the member's
            // signature too (`Bytes::<K>::default()` of `type Bytes<T> =
            // Array<u8, <T as Key>::Size>`).
            DefKind::Struct | DefKind::Enum | DefKind::Alias => {
                let t = self.path_prefix(node, base)?;
                self.closed_alias_prefix(t)?
            }
            _ => return Ok(None),
        };
        let segs = self.ast.list(segments);
        let subject = NodeId::from_index(segs[segs.len().saturating_sub(2)]);
        let name_node = match self.ast.node(last).kind {
            Kind::Applied { base: inner, .. } => inner,
            _ => last,
        };
        if let Some(def) = self.primitive_member(node, self_ty, name_node, Some(last))? {
            return Ok(Some((def, Vec::new())));
        }
        let (def, vars) = self.member_of_type(node, self_ty, &name, subject)?;
        self.last_segment_args(node, def, &vars)?;
        self.cx
            .refs
            .insert(super::ref_key(self.file, node.index(), Ns::Value), def);
        Ok(Some((def, vars)))
    }

    /// The trait member named `name` for `Self` type `self_ty`: from the
    /// bounds whose `Self` it is (a parameter), else from the traits in
    /// lexical scope that may hold for it.
    fn member_of_type(
        &mut self,
        node: NodeId,
        self_ty: T,
        name: &str,
        subject: NodeId,
    ) -> TResult<(u32, Vec<T>)> {
        if let Some(s) = self.inf.shallow(self_ty).as_canon()
            && matches!(self.cx.out.types.kind(s), TyKind::Param { .. })
        {
            let env = self.env();
            let mut hit: Option<(u32, TraitRef, u32)> = None;
            for (i, a) in env.iter().enumerate() {
                if self.cx.out.types.list(a.targs)[0] != s {
                    continue;
                }
                let Some(method) = self.cx.trait_value_named(a.def, name) else {
                    continue;
                };
                if self.sets_aside(node, method) {
                    continue;
                }
                match &mut hit {
                    // Several assumptions of one method: a trait pick.
                    Some((m, _, assume)) if *m == method => *assume = NONE,
                    Some(_) => return Err(self.error(node, AMBIGUOUS_TRAIT)),
                    None => hit = Some((method, *a, i as u32)),
                }
            }
            // Without an assumption naming it, the traits in scope whose
            // impls may hold for the parameter follow (rustc's extension
            // candidates: a blanket impl, `blanket-trait`).
            if let Some((method, a, assume)) = hit {
                // A trait constant an early evaluation reads before its
                // trait's members are declared (`T::J` in a blanket
                // impl's constant) is declared on demand.
                if self.cx.out.def_ty[method as usize] == NONE
                    && self.cx.k.defs[method as usize].kind == DefKind::Const
                {
                    self.cx.ensure_item_type(method)?;
                }
                let total = self.cx.params_of(method).len();
                let vars: Vec<T> = (0..total)
                    .map(|_| self.inf.new_var(VarKind::General))
                    .collect();
                self.unify(node, vars[0], self_ty)?;
                let n = self.cx.trait_param_count(method);
                let own_args = self.member_segment_args(node);
                let regions = self.member_regions(node, method, &[], &own_args);
                if assume == NONE {
                    if self.cx.semantics {
                        self.sem.picks.push((node, vars[..n].to_vec(), a.def));
                    }
                    self.push_member_goal(node, a.def, vars[..n].to_vec(), regions);
                } else {
                    self.pin(node, vars[..n].to_vec(), assume);
                }
                self.trait_path(node, method, a.def, false, true, Some(subject));
                return Ok((method, vars));
            }
        }
        let mut hits: Vec<u32> = Vec::new();
        for (trait_def, method) in self.lexical_members(name, true) {
            let n = self.cx.trait_param_count(method);
            self.inf.probe();
            let mut targs = vec![self_ty];
            targs.extend((1..n).map(|_| self.inf.new_var(VarKind::General)));
            self.sem.selected = NONE;
            let outcome = self.query_goal(node, trait_def, &targs)?;
            // The probe interns its selected impl's header, as a dot
            // call's lexical probe does (`prefix-reference-type`), unless
            // the annotation pass probed the path.
            let probed = self
                .cx
                .annotation_regions
                .probed_paths
                .contains_key(&super::node_key(self.file, node.index()));
            if outcome != super::solve::Outcome::Failed
                && self.cx.semantics
                && self.sem.selected != NONE
                && !probed
            {
                // A const argument's body numbers it after the highest
                // region recorded so far, as the annotation pass does
                // (`f1`'s argument interns `S<'5>` after `f0`'s
                // `'1`–`'4`; an early initializer's continues its own).
                let base = match self.def == self.cx.k.root_def {
                    true => self.cx.region_high() + 1,
                    false => self.cx.next_region,
                };
                self.probe_instance_at(self.sem.selected, &targs, base);
            }
            self.inf.rollback();
            if outcome != super::solve::Outcome::Failed {
                hits.push(method);
            }
        }
        if hits.len() > 1 {
            self.prefer_stable(node, &mut hits);
        }
        let method = match hits.as_slice() {
            // An inherent member of that name that does not apply, when
            // no trait declares a value of that name (else the trait
            // lookup's error: the reference, `S::<u16>::new()` under
            // `impl<F: Tr> S<F>` with a trait declaring `new`).
            [] if !std::mem::take(&mut self.leak_rejected)
                && !self.trait_value_declared(name)
                && matches!(self.view(self_ty), View::Adt(adt, _) if self.cx.inherent_members(adt, name).iter().any(|&(m, _)| self.cx.k.defs[m as usize].kind == DefKind::Function)) =>
            {
                return Err(self.error(node, super::inherent::NO_METHOD));
            }
            [] => return Err(self.no_member(node, self_ty, name)),
            &[one] => one,
            _ => return Err(self.error(node, AMBIGUOUS_TRAIT)),
        };
        let trait_def = self
            .cx
            .out
            .traits
            .trait_of_member(method)
            .expect("a trait member")
            .def;
        let n = self.cx.trait_param_count(method);
        let total = self.cx.params_of(method).len();
        let mut vars = vec![self_ty];
        vars.extend((1..total).map(|_| self.inf.new_var(VarKind::General)));
        let own_args = self.member_segment_args(node);
        let regions = self.member_regions(node, method, &[], &own_args);
        // A prefix naming the function's lifetimes selects under the
        // universal aliases, created at the path after the member's
        // regions (`trait-caller-lifetime`: `S::<'a>::C` in `fn
        // read<'a>` uses `S<'2>` after the trait's `'1`).
        vars[0] = self.aliased_written(node, vars[0]);
        self.push_member_goal(node, trait_def, vars[..n].to_vec(), regions);
        // A rigid projection's member is its bound's (`T::Out::make()`).
        let bound = self.cx.semantics
            && self
                .complete(vars[0])
                .is_some_and(|t| matches!(self.cx.out.types.kind(t), TyKind::Projection { .. }))
            && self.assumption_names(trait_def, &vars[..n]);
        self.trait_path(node, method, trait_def, false, bound, Some(subject));
        Ok((method, vars))
    }

    /// The error of type `self_ty`'s member `name` no candidate provides:
    /// trait selection's `no applicable trait method` when some trait of
    /// the crate declares a value member of that name; else a parameter's
    /// or written nominal's path (`T::f`, `S::f`) is unresolved, as is an
    /// array's of a slice method's name, and any other type's (`<_>::f`,
    /// an alias's, a projection's) names no constructor
    /// (`inferred-self-paths/inherent-only`). Only this error path scans.
    fn no_member(&mut self, node: NodeId, self_ty: T, name: &str) -> super::TypeError {
        if self.keeps_private(self_ty, name) {
            return self.error(node, super::inherent::PRIVATE_METHOD);
        }
        if self.trait_value_declared(name) {
            return self.error(node, NO_TRAIT_METHOD);
        }
        let key = crate::names::node_key(self.file, node.index());
        let parameter = self
            .known_canon(self_ty)
            .is_some_and(|c| matches!(self.cx.out.types.kind(c), TyKind::Param { .. }));
        let aliased = !parameter
            && self
                .cx
                .drops
                .associated
                .get(&key)
                .is_some_and(|&base| self.cx.k.defs[base as usize].kind == DefKind::Alias);
        // A header constant's omitted alias argument stays unresolved
        // (`alias-value-without-type`).
        let open = self.def == self.cx.k.root_def && self.known_canon(self_ty).is_none();
        let type_path = aliased && !open
            || self.cx.multi_associated(self.file, node)
            || matches!(self.ast.node(node).kind, Kind::Qualified { .. });
        let array = matches!(self.view(self_ty), View::Array(..) | View::ArrayN(..))
            && matches!(name, "len" | "iter" | "iter_mut");
        self.error(
            node,
            match type_path && !array {
                true => super::aggr::NO_CONSTRUCTOR,
                false => MISSING_VALUE,
            },
        )
    }

    /// Whether `t` is another crate's type with a private inherent member
    /// `name`: asked when nothing else has the name.
    fn keeps_private(&mut self, t: T, name: &str) -> bool {
        let member = crate::metadata::private::Kind::Member;
        matches!(self.view(t), View::Adt(def, _) if self.cx.k.imported.private(def, member, name))
    }

    /// Whether some trait of the crate (or an imported one) declares a
    /// value member `name` (the local names collected once: an inherent
    /// constant path asks per use).
    pub(super) fn trait_value_declared(&mut self, name: &str) -> bool {
        let k = self.cx.k;
        let Some(id) = k.names.find(name) else {
            return false;
        };
        let traits = &self.cx.out.traits;
        if traits.members_by_name.contains_key(&id.0) || traits.consts_by_name.contains_key(&id.0) {
            return true;
        }
        let names = self.cx.trait_value_names.get_or_insert_with(|| {
            let scopes: crate::names::FxMap<u32, ()> = k
                .defs
                .iter()
                .filter(|t| t.kind == DefKind::Trait)
                .map(|t| (t.members, ()))
                .collect();
            k.defs
                .iter()
                .filter(|d| d.ns == Ns::Value && scopes.contains_key(&d.scope))
                .map(|d| (d.name.0, ()))
                .collect()
        });
        names.contains_key(&id.0)
    }

    /// The arguments written on the member segment of value path `node`
    /// (`T::f::<..>`, `<T as A>::f::<..>`).
    pub(super) fn member_segment_args(&self, node: NodeId) -> Vec<NodeId> {
        match self.ast.node(node).kind {
            Kind::Qualified { rest, .. } => self.cx.path_args(self.file, rest),
            _ => self.cx.path_args(self.file, node),
        }
    }

    /// Whether a lexical trait member named `name` may apply to `Self`
    /// type `self_ty` (each tried in a probe, as [`Body::member_of_type`]
    /// selects them).
    pub(super) fn trait_member_may_apply(&mut self, self_ty: T, name: &str) -> TResult<bool> {
        for (trait_def, method) in self.lexical_members(name, true) {
            let n = self.cx.trait_param_count(method);
            self.inf.probe();
            let mut targs = vec![self_ty];
            targs.extend((1..n).map(|_| self.inf.new_var(VarKind::General)));
            let outcome = self.select_goal(trait_def, &targs, 0, None);
            self.inf.rollback();
            if outcome? != super::solve::Outcome::Failed {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The arguments written on a qualified path's trait `path` to
    /// `trait_def`: only its last segment takes arguments, and written
    /// lifetimes are exactly the trait's.
    fn qualified_trait_args(&mut self, path: NodeId, trait_def: u32) -> TResult<Vec<NodeId>> {
        if let Kind::Path { segments, .. } = self.ast.node(path).kind {
            let segs = self.ast.list(segments);
            for &seg in &segs[..segs.len().saturating_sub(1)] {
                if let Kind::Applied { args, .. } = self.ast.node(NodeId::from_index(seg)).kind
                    && !self.ast.list(args).is_empty()
                {
                    return Err(self.error(path, super::pathlifetimes::OWNER_SEGMENT));
                }
            }
        }
        let written = self.cx.path_args(self.file, path);
        let lifetimes = written
            .iter()
            .take_while(|&&a| self.cx.is_lifetime(self.file, a))
            .count();
        let declared = self.cx.out.traits.of_def.get(&trait_def).map_or(0, |&d| {
            self.cx.out.traits.decls[d as usize].lifetimes as usize
        });
        if lifetimes > 0 && lifetimes != declared {
            return Err(self.error(path, super::elab::LIFETIME_COUNT));
        }
        Ok(written)
    }

    /// A qualified value path `<T as Trait>::f` or `<T>::f`: the member
    /// and its arguments; `None` for other qualified paths.
    pub fn qualified_member(&mut self, node: NodeId) -> TResult<Option<(u32, Vec<T>)>> {
        let Kind::Qualified {
            ty,
            trait_path,
            rest,
        } = self.ast.node(node).kind
        else {
            return Ok(None);
        };
        let (name_node, generic) = match self.ast.node(rest).kind {
            Kind::Name => (rest, None),
            Kind::Path { segments, .. } if self.ast.list(segments).len() == 1 => {
                let seg = NodeId::from_index(self.ast.list(segments)[0]);
                match self.ast.node(seg).kind {
                    Kind::Applied { base, .. } => (base, Some(seg)),
                    Kind::Name => (seg, None),
                    _ => return Ok(None),
                }
            }
            // `<T as Trait>::Item::ZERO`: a projection prefix;
            // otherwise no associated type prefixes a member.
            Kind::Path { segments, .. } if trait_path.is_some() => {
                return self.qualified_projected(node, self.ast.list(segments));
            }
            _ => return Ok(None),
        };
        let name = self.span_name(self.ast.node(name_node).span);
        let Some(path) = trait_path else {
            let t = self.annotation(ty)?;
            let t = self.closed_alias_prefix(t)?;
            return self
                .member_of_prefix(node, t, (rest, name_node, generic), ty)
                .map(Some);
        };
        let Some(trait_def) = self.cx.reference(self.file, path, Ns::Type) else {
            return Err(self.error(node, UNSUPPORTED));
        };
        if !self.cx.is_user_trait(trait_def) {
            return Err(self.error(node, UNSUPPORTED));
        }
        // A trait alias is no trait to qualify by (the reference's impl
        // message, at the trait path).
        if self.cx.is_trait_alias(trait_def) {
            return Err(self.error(path, super::traits::FOREIGN_IMPL));
        }
        let first = self.inf.projections.len();
        let self_ty = self.annotation(ty)?;
        let self_ty = match self.qualified_self_proof(ty, first, None) {
            Some(t) => T::canon(t),
            None => self.aliased_written(node, self_ty),
        };
        let Some(method) = self.cx.trait_value_named(trait_def, &name) else {
            return Err(self.error(node, NO_SUCH_METHOD));
        };
        let written = self.qualified_trait_args(path, trait_def)?;
        // Without written types the trait's defaults apply, as in a type;
        // otherwise a wrong count is a value path's.
        let omitted = match written.iter().all(|&a| self.cx.is_lifetime(self.file, a)) {
            true => super::generics::Omitted::Default,
            false => super::generics::Omitted::Infer,
        };
        let targs = self.in_body_lower_pub(node, |cx, lower| {
            cx.type_args_with(lower, path, &written, trait_def, omitted, &[self_ty])
        })?;
        let own_args = self.member_segment_args(node);
        let regions = self.member_regions(node, method, &written, &own_args);
        let targs = self.aliased_member_args(node, method, targs);
        let n = targs.len();
        let total = self.cx.params_of(method).len();
        let mut vars = targs.clone();
        vars.extend((vars.len()..total).map(|_| self.inf.new_var(VarKind::General)));
        match self.cx.semantics {
            true => self.sem.member_goal = Some((node, trait_def, targs, regions)),
            false => self.push_member_goal(node, trait_def, targs, regions),
        }
        if let Some(g) = generic {
            self.own_args(node, g, method, &vars)?;
        }
        // An assumption's constant is the bound's own; a function's path
        // stays the trait's (`projected-storage/nested-size`).
        let bound = self.cx.semantics
            && self.cx.k.defs[method as usize].kind == DefKind::Const
            && self.assumption_names(trait_def, &vars[..n]);
        self.trait_path(node, method, trait_def, true, bound, Some(ty));
        self.cx
            .refs
            .insert(super::ref_key(self.file, node.index(), Ns::Value), method);
        Ok(Some((method, vars)))
    }

    /// Inherent member `found` of value path `node` whose prefix `prefix`
    /// has type `t`: its written own arguments, and the semantic view's
    /// path record.
    fn inherent_path_found(
        &mut self,
        node: NodeId,
        t: T,
        generic: Option<NodeId>,
        prefix: NodeId,
        found: (u32, Vec<T>),
    ) -> TResult<(u32, Vec<T>)> {
        if let Some(g) = generic {
            self.own_args(node, g, found.0, &found.1)?;
        }
        if self.cx.semantics {
            self.sem.paths.push(super::semantic::Path {
                source: (self.file, node.index()),
                method: found.0,
                kind: super::semantic::PathKind::Inherent {
                    implementation: self.cx.out.inherent.members[&found.0],
                    prefix: (self.file, prefix.index()),
                    annotation: true,
                },
            });
            // The user `Self` type its item relates to.
            self.prefix = Some((node, t));
        }
        Ok(found)
    }

    /// The member of value path `node` relative to the type `t` of its
    /// prefix `prefix` (`<T>::f`, `T::Int::ZERO`): an enum's variant,
    /// an inherent or published member, else a trait member. `member`
    /// is the member segment, its name and its applied form.
    fn member_of_prefix(
        &mut self,
        node: NodeId,
        t: T,
        member: (NodeId, NodeId, Option<NodeId>),
        prefix: NodeId,
    ) -> TResult<(u32, Vec<T>)> {
        let (rest, name_node, generic) = member;
        let name = self.span_name(self.ast.node(name_node).span);
        if let Some(def) = self.primitive_member(node, t, name_node, generic)? {
            return Ok((def, Vec::new()));
        }
        // `<E>::V` keeps instantiation's variant lookup, then inherent
        // members.
        if let View::Adt(def, _) = self.view(t) {
            if self.cx.k.defs[def as usize].kind == DefKind::Enum
                && self.names_variant_strict(t, name_node)
            {
                // `<E>::V::<A>`: rustc's E0109 on the variant segment.
                if generic.is_some() {
                    return Err(self.error(rest, super::pattern::QUALIFIED_ARGS));
                }
                return self.enum_member(node, t, rest);
            }
            if let Some(found) = self.inherent_in(node, t, name_node)? {
                return self.inherent_path_found(node, t, generic, prefix, found);
            }
        }
        // An object prefix's inherent members are its principal's
        // (`<dyn Value>::forward`).
        if let Some(object) = self
            .known_canon(t)
            .filter(|&s| matches!(self.cx.out.types.kind(s), TyKind::Dynamic { .. }))
            && let Some(found) = self.inherent_in(node, t, name_node)?
        {
            // The object's own traits' member of that name is an inherent
            // candidate too (rustc E0034).
            if self
                .cx
                .out
                .object_refs(object)
                .iter()
                .any(|r| self.cx.trait_member_named(r.def, &name).is_some())
            {
                return Err(self.error(node, AMBIGUOUS_METHOD));
            }
            return self.inherent_path_found(node, t, generic, prefix, found);
        }
        // A slice prefix's published members (`<[u8]>::len`).
        if matches!(self.view(t), View::Slice(_))
            && let Some(found) = self.inherent_in(node, t, name_node)?
        {
            if let Some(g) = generic {
                self.own_args(node, g, found.0, &found.1)?;
            }
            return Ok(found);
        }
        // A primitive prefix's own members, as its path's (core's
        // `NonZero<u32>::BITS` is `<u32>::BITS`).
        if self.cx.out.inherent.primitive
            && self.primitive_step_owner(t).is_some()
            && let Some(found) = self.inherent_in(node, t, name_node)?
        {
            return self.inherent_path_found(node, t, generic, prefix, found);
        }
        let (def, vars) = self.member_of_type(node, t, &name, prefix)?;
        if let Some(g) = generic {
            self.own_args(node, g, def, &vars)?;
        }
        self.cx
            .refs
            .insert(super::ref_key(self.file, node.index(), Ns::Value), def);
        Ok((def, vars))
    }

    /// A qualified value path whose first suffix segment names an
    /// associated type of its trait (`<T as Tr>::Item::ZERO`): the
    /// member of that projection, as on `<<T as Tr>::Item>::ZERO`.
    fn qualified_projected(
        &mut self,
        node: NodeId,
        segs: &[u32],
    ) -> TResult<Option<(u32, Vec<T>)>> {
        let first = NodeId::from_index(segs[0]);
        let Kind::Qualified {
            trait_path: Some(path),
            ..
        } = self.ast.node(node).kind
        else {
            return Ok(None);
        };
        let named = match self.cx.reference(self.file, path, Ns::Type) {
            Some(trait_def) if matches!(self.ast.node(first).kind, Kind::Name) => {
                self.cx.out.traits.of_def.contains_key(&trait_def)
                    && self.cx.assoc_named(trait_def, self.file, first).is_some()
            }
            _ => false,
        };
        if !named {
            return Err(self.error(first, NO_PREPARED_TYPE));
        }
        if segs.len() > 2 {
            return Err(self.error(NodeId::from_index(segs[1]), AMBIGUOUS_SHORTHAND));
        }
        let last = NodeId::from_index(segs[1]);
        let (name_node, generic) = match self.ast.node(last).kind {
            Kind::Name => (last, None),
            Kind::Applied { base: inner, .. } => (inner, Some(last)),
            _ => return Ok(None),
        };
        let t = self.in_body_lower_pub(node, |cx, lower| cx.qualified_named(lower, node, first))?;
        self.normalize_projections()?;
        self.prefix_wf(first, t);
        self.member_of_prefix(node, t, (last, name_node, generic), first)
            .map(Some)
    }

    /// A value path whose type prefix is a shorthand projection of a
    /// parameter or `Self` (`T::Int::ZERO`, `Self::Item::V`): the
    /// prefix lowers as the type `T::Int` would and settles, then the
    /// member is looked up as on `<T::Int>::ZERO`. A longer chain
    /// (`T::Int::Repr::ZERO`) names an associated type of a projection,
    /// which must be qualified.
    fn projected_member(
        &mut self,
        node: NodeId,
        base: u32,
        segs: &[u32],
    ) -> TResult<Option<(u32, Vec<T>)>> {
        if segs.len() > 3 {
            return Err(self.error(NodeId::from_index(segs[2]), AMBIGUOUS_SHORTHAND));
        }
        let mid = NodeId::from_index(segs[1]);
        let last = NodeId::from_index(segs[2]);
        let (name_node, generic) = match self.ast.node(last).kind {
            Kind::Name => (last, None),
            Kind::Applied { base: inner, .. } => (inner, Some(last)),
            _ => return Ok(None),
        };
        let t =
            self.in_body_lower_pub(node, |cx, lower| cx.shorthand_named(lower, node, base, mid))?;
        // The prefix settles before its members are probed.
        self.normalize_projections()?;
        self.member_of_prefix(node, t, (last, name_node, generic), mid)
            .map(Some)
    }
}

impl Body<'_, '_> {
    /// Whether a lexical method probe over `subject` lists the header its
    /// selection meets: a reference's whose lifetime is inferred (`(&n)
    /// .f()`; not a parameter's `&'a u8` or `W(&n)`).
    fn freshens_probe(&self, subject: Option<TyId>) -> bool {
        self.cx.semantics
            && subject.is_some_and(|t| {
                matches!(self.cx.out.types.kind(t),
                    TyKind::Reference { region, .. } if region.as_var().is_some())
            })
    }

    /// Interns the header of impl `imp` that a lexical method probe
    /// selects for goal arguments `targs` (inside the probe), its
    /// lifetimes the regions the body would create next (the
    /// reference's probe instance, whose regions roll back:
    /// `dot-reference-self-borrowed`, `reference-self-borrowed-reborrows-
    /// outer-reference`).
    pub(super) fn probe_instance(&mut self, imp: u32, targs: &[T]) {
        let base = self.cx.next_region;
        self.probe_instance_at(imp, targs, base);
    }

    /// [`Body::probe_instance`] over the regions numbered from `base`.
    pub(super) fn probe_instance_at(&mut self, imp: u32, targs: &[T], base: u32) {
        let (self_def, tref) = {
            let i = &self.cx.out.traits.impls[imp as usize];
            (i.self_def, i.tref)
        };
        let count = self.cx.impl_lifetime_count(self_def);
        if count == 0 {
            return;
        }
        let Some(vars) = self.match_impl(imp, targs) else {
            return;
        };
        let regions: Vec<Region> = (0..count).map(|k| Region::var(base + k)).collect();
        let items: Vec<TyId> = self.cx.out.types.list(tref.targs).to_vec();
        for t in items {
            let s = Subst {
                regions: Some(&regions),
                types: &[],
            };
            // Under the impl's own type parameters, as
            // [`Body::impl_commit`]'s (`item-outlives-iterator`: no
            // `IterMut<'4, V>`).
            let t = self.cx.out.types.subst(t, s);
            let inst = (!self.cx.out.types.has_params(t))
                .then(|| self.inf.instantiate(&mut self.cx.out.types, t, &vars));
            let _ = inst.map(|i| self.complete(i));
        }
    }
}

/// Whether sourced function `def` declares a `self` receiver: its first
/// parameter is a receiver form or the `self` binding.
pub fn declares_receiver(k: &crate::names::Crate, def: u32) -> bool {
    let d = &k.defs[def as usize];
    let source = &k.files[d.file as usize];
    let ast = &source.ast;
    let Kind::Item(id) = ast.node(NodeId::from_index(d.node)).kind else {
        return false;
    };
    let crate::syntax::ItemKind::Function(sig) = ast.item(id).kind else {
        return false;
    };
    let Some(&first) = ast.list(sig.params).first() else {
        return false;
    };
    let param = NodeId::from_index(first);
    match ast.node(param).kind {
        Kind::Parameter { pat, .. } => {
            super::drops::receiver_binding(ast, param).is_some()
                || matches!(ast.node(pat).kind, Kind::Binding { name, sub: None, .. } if &source.text[name.range()] == "self")
        }
        _ => false,
    }
}
