//! Trait object types (PA23): `dyn` type formation.
//!
//! `dyn for<..> P<..> + Auto.. + 'r` lowers to one canonical
//! [`TyKind::Dynamic`]: its principal user trait (at most one; none for a
//! marker-only object), its auto traits (user `auto trait`s and the
//! library markers, by resolved identity), the equalities it writes for
//! the principal's associated types and those of its supertraits, and its
//! object lifetime bound. The principal's arguments and the equality
//! values lower under the object's binder (one binder level, the
//! canonical quantifier form: its own lifetimes `bound(0, i)`, outer ones
//! one binder further out); the lifetime bound lowers outside it.
//!
//! The object lifetime bound is the written one, else the default
//! (rustc's RFC 599/1156 rules, the reference's "Default trait object
//! lifetimes"): the containing reference's region, else the bound the
//! principal's traits declare on `Self` (one; `'static` wins; several
//! are ambiguous), else a fresh region in a body and `'static` outside.
//!
//! Dyn compatibility needs the principal's members elaborated, so it is
//! checked once every trait is ([`Cx::check_objects`]); an object lowered
//! later (a body's) is checked at once.

use super::declproof::map_outer;
use super::elab::{Lower, Mode};
use super::infer::T;
use super::traits::TraitRef;
use super::ty::{self, Region, TyId, TyKind, Types};
use super::{Cx, TResult, UNSUPPORTED};
use crate::names::{DefKind, FxMap, NONE, Ns};
use crate::syntax::{Kind, ListId, NodeId};

const ONE_PRINCIPAL: &str = "object requires exactly one principal trait";
const PRINCIPAL_COMPATIBLE: &str = "object principal must be dyn compatible";
const EQUALITY_EACH: &str = "object requires an equality for each associated type";
const UNIQUE_MEMBERS: &str = "dynamic associated members must be unique and ordered";
const AMBIGUOUS_LIFETIME: &str = "ambiguous trait object lifetime requires an explicit bound";
const AMBIGUOUS_BINDING: &str = "ambiguous inherited associated type binding";
const NO_TRAIT: &str = "object requires at least one trait";
const ONE_LIFETIME: &str = "object requires at most one lifetime bound";
const RELAXED: &str = "object bounds cannot be relaxed";
const NOT_COMPATIBLE: &str = "trait is not dyn compatible: definition";
const NO_SUCH_BINDING: &str = "trait bound has no such associated type";
const UNCONSTRAINED_BINDING: &str =
    "object associated result lifetime is unconstrained by its parent inputs";
const BOUND_TRAIT: &str = "bound requires a trait declaration";
const AMBIGUOUS_CONTAINER: &str = "ambiguous container object lifetime requires an explicit bound";
/// An object of a trait whose supertrait bounds name that object (the
/// reference's message; rustc E0391, a cycle computing the supertraits).
const CYCLIC_PRINCIPAL: &str = "missing object lifetime principal template";
/// An object over a published library trait (PA26: the reference has no
/// object model for them; rustc accepts): one binding an associated type
/// of a library trait, then one whose principal or a supertrait is one.
const MEMBER_OWNER: &str = "missing object member owner";
const TRAIT_OWNER: &str = "missing dyn trait owner";
/// The depth of the placeholder region a container gives its type
/// argument as object lifetime default before its own lifetime arguments
/// lower ([`Cx::container_defaults`]): index `k` its lifetime parameter
/// `k`, [`AMBIGUOUS_INDEX`] several distinct declared bounds.
pub(super) const CONTAINER_DEPTH: u32 = (1 << 14) - 1;
const AMBIGUOUS_INDEX: u32 = 0xffff;

/// A dyn compatibility violation of one trait item; its code (its
/// discriminant) travels in crate metadata (PA31).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
enum Violation {
    SizedSelf,
    AssocConst,
    GenericAssoc,
    GenericMethod,
    Receiver,
    SelfUse,
    Opaque,
    SelfRequirement,
    /// An associated function without `self`.
    Receiverless,
    /// `Self` in a supertrait's arguments.
    SuperArgument,
}

/// How many codes a stated verdict has ([`Violation::ALL`]).
pub const VERDICTS: usize = Violation::ALL.len();

impl Violation {
    const ALL: [Violation; 10] = [
        Violation::SizedSelf,
        Violation::AssocConst,
        Violation::GenericAssoc,
        Violation::GenericMethod,
        Violation::Receiver,
        Violation::SelfUse,
        Violation::Opaque,
        Violation::SelfRequirement,
        Violation::Receiverless,
        Violation::SuperArgument,
    ];

    fn text(self) -> &'static str {
        match self {
            Violation::SizedSelf => "requires Self: Sized",
            Violation::AssocConst => "has an associated constant",
            Violation::GenericAssoc => "has a generic associated type",
            Violation::GenericMethod => "has a dispatchable generic method",
            Violation::Receiverless => "has an associated function without a receiver",
            Violation::Receiver => "has a receiver that cannot be dispatched",
            Violation::SelfUse => "uses Self outside its receiver",
            Violation::SuperArgument => "uses Self as a supertrait argument",
            Violation::Opaque => "has a dispatchable opaque result",
            Violation::SelfRequirement => "method has an unsupported Self requirement",
        }
    }
}

/// The objects lowered before every trait was checked, and the traits'
/// dyn compatibility verdicts.
#[derive(Default)]
pub struct Objects {
    /// Whether traits are checked: a new object's principal is checked
    /// at once.
    pub ready: bool,
    /// `(file, node, principal, library)` of each object lowered before
    /// ([`Cx::library_object`]).
    pending: Vec<ObjectUse>,
    /// Per trait, its first violation's item and kind, or none.
    verdicts: crate::names::FxMap<u32, Option<(u32, Violation)>>,
    /// Per container definition, its parameters' object lifetime
    /// defaults ([`Cx::container_defaults`]).
    containers: crate::names::FxMap<u32, Option<std::rc::Rc<[Option<Region>]>>>,
    /// The traits whose object closures are being computed
    /// ([`Cx::object_closure`]), and those an object met while its own
    /// closure was: a principal whose supertrait bounds name its object.
    pub closing: crate::names::FxMap<u32, ()>,
    pub cyclic: crate::names::FxMap<u32, ()>,
    /// The alias whose target is lowering, and per alias the objects its
    /// target names: checked at its first use, as rustc checks no unused
    /// alias.
    pub alias: Option<u32>,
    alias_objects: crate::names::FxMap<u32, Vec<ObjectUse>>,
}

/// An object to check: its file, node, principal, and its library
/// verdict ([`Cx::library_object`]).
type ObjectUse = (u32, u32, u32, u8);

/// An object's principal application, its equalities, the principal's
/// closure and the application's local arguments, if any
/// ([`Cx::object_principal`]).
type Principal = (TraitRef, Vec<(u32, T)>, Vec<TraitRef>, Option<Vec<T>>);

/// Numbers the `count` lifetimes an object's binder declares by their
/// first appearance in its region arguments `args`, then in its type
/// arguments `targs`, as a function pointer's are: `dyn for<'a, 'b> T<'b,
/// 'a>` is `dyn for<'a, 'b> T<'a, 'b>`. Returns how many appear.
fn number_lifetimes(types: &mut Types, count: u32, args: &mut [Region], targs: &mut [TyId]) -> u32 {
    let own = |r: Region, depth: u32| r.as_bound().filter(|&(d, _)| d == depth);
    let order = std::cell::RefCell::new(Vec::<u32>::new());
    let note = |r: Region, depth: u32| {
        if let Some((_, i)) = own(r, depth)
            && !order.borrow().contains(&i)
        {
            order.borrow_mut().push(i);
        }
        r
    };
    args.iter().for_each(|&r| _ = note(r, 0));
    let mut memo = FxMap::default();
    for &t in targs.iter() {
        map_outer::<true, true>(types, t, 0, &note, &mut memo);
    }
    let order = order.into_inner();
    if order.iter().copied().eq(0..count) {
        return count;
    }
    let renumber = |r: Region, depth: u32| match own(r, depth) {
        Some((d, i)) => {
            let at = order.iter().position(|&j| j == i);
            Region::bound(d, at.expect("a noted lifetime") as u32)
        }
        None => r,
    };
    args.iter_mut().for_each(|r| *r = renumber(*r, 0));
    let mut memo = FxMap::default();
    for t in targs.iter_mut() {
        *t = map_outer::<true, true>(types, *t, 0, &renumber, &mut memo);
    }
    order.len() as u32
}

impl Cx<'_> {
    /// Lowers the trait object type `dyn bounds` at `node`; `default` is
    /// the containing type's object lifetime default.
    pub(super) fn lower_dynamic(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        bounds: ListId,
        default: Option<Region>,
    ) -> TResult<T> {
        let ast = &self.k.files[lower.file as usize].ast;
        let bounds: Vec<(NodeId, Option<(bool, NodeId)>)> = (ast.list(bounds).iter())
            .map(|&raw| {
                let bound = NodeId::from_index(raw);
                match ast.node(bound).kind {
                    Kind::Bound { maybe, value, .. } => (bound, Some((maybe, value))),
                    _ => (bound, None),
                }
            })
            .collect();
        self.lower_object(lower, node, &bounds, default)
    }

    /// Whether type path `node` names a trait: a trait object written
    /// without `dyn` (PA41).
    pub(super) fn names_trait(&self, file: u32, node: NodeId) -> bool {
        self.reference(file, node, Ns::Type).is_some_and(|def| {
            matches!(
                self.k.defs[def as usize].kind,
                DefKind::Trait | DefKind::TraitAlias | DefKind::BuiltinTrait
            )
        })
    }

    /// Trait path `node` written as a type: edition 2015 and 2018's bare
    /// trait object, `dyn PATH` (PA41; the declaration checks lint it, or
    /// reject it from edition 2021).
    pub(super) fn lower_bare_object(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        default: Option<Region>,
    ) -> TResult<T> {
        self.lower_object(lower, node, &[(node, Some((false, node)))], default)
    }

    /// The trait object at `node` over `bounds`: each bound node with its
    /// relaxation and value, or `None` for a bound of another form.
    fn lower_object(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        bounds: &[(NodeId, Option<(bool, NodeId)>)],
        default: Option<Region>,
    ) -> TResult<T> {
        let file = lower.file;
        let mut principal: Option<(u32, NodeId, NodeId)> = None;
        let mut autos: Vec<u32> = Vec::new();
        let mut written: Option<NodeId> = None;
        for &(bound, form) in bounds {
            let Some((maybe, value)) = form else {
                return Err(self.error(file, bound, UNSUPPORTED));
            };
            if maybe {
                return Err(self.error(file, bound, RELAXED));
            }
            if self.is_lifetime(file, value) {
                if written.is_some() {
                    return Err(self.error(file, bound, ONE_LIFETIME));
                }
                written = Some(value);
                continue;
            }
            let Some(def) = self.reference(file, value, Ns::Type) else {
                return Err(self.error(file, bound, UNSUPPORTED));
            };
            if self.is_object_auto(def) {
                if !self.path_args(file, value).is_empty() {
                    return Err(self.error(file, value, super::generics::TRAIT_ARGS));
                }
                if !autos.contains(&def) {
                    autos.push(def);
                }
                continue;
            }
            if principal.is_some() {
                return Err(self.error(file, bound, ONE_PRINCIPAL));
            }
            // A bound naming a type (`dyn S` for `struct S`).
            if matches!(
                self.k.defs[def as usize].kind,
                DefKind::Struct | DefKind::Enum | DefKind::Alias
            ) && !self.is_trait_alias(def)
            {
                return Err(self.error(file, value, BOUND_TRAIT));
            }
            // A callable principal (PA24, [`super::callobj`]).
            if self.k.callable_kind(def).is_some() {
                principal = Some((def, bound, value));
                continue;
            }
            if !self.is_user_trait(def)
                || self.is_trait_alias(def)
                || self.k.library.is_clone_trait(def)
            {
                // A library trait other than a marker (`dyn Copy`).
                if self.k.defs[def as usize].kind == DefKind::BuiltinTrait
                    && self.builtin_bound(file, bound)?.is_some()
                {
                    return Err(self.error(file, value, PRINCIPAL_COMPATIBLE));
                }
                return Err(self.error(file, bound, UNSUPPORTED));
            }
            principal = Some((def, bound, value));
        }
        if principal.is_none() && autos.is_empty() {
            return Err(self.error(file, node, NO_TRAIT));
        }
        autos.sort_unstable();
        let Some((def, bound, value)) = principal else {
            let region = match (written, default) {
                (Some(lifetime), _) => self.region(lower, lifetime, Some(lifetime))?,
                (None, Some(r)) => self.container_region(lower, node, r)?,
                (None, None) => self.inferred_object_region(lower, node),
            };
            let shape = self.out.types.intern_dyn_shape(NONE, 0, &[], &autos);
            return Ok(T::canon(self.out.types.dynamic(shape, &[], &[], region)));
        };
        if self.k.callable_kind(def).is_some() {
            let region = match (written, default) {
                (Some(lifetime), _) => self.region(lower, lifetime, Some(lifetime))?,
                (None, Some(r)) => self.container_region(lower, node, r)?,
                (None, None) => self.inferred_object_region(lower, node),
            };
            return self.lower_callable_object(lower, (bound, value), def, &autos, region);
        }
        let own = match self.k.files[file as usize].ast.node(bound).kind {
            Kind::Bound {
                has_binder: true,
                binders,
                ..
            } => self.binder_lifetimes(file, binders),
            _ => Vec::new(),
        };
        let written_binders = own.len() as u32;
        // A parenthesized source callable principal's elided lifetimes
        // are the object's own late ones (PA33 audit: `dyn Fn(&str) ->
        // usize` is `dyn for<'a> Fn(&'a str) -> usize`, which meets
        // `F: Fn(&str) -> usize`); another principal's follow the
        // enclosing context's elision.
        let sugar = self.object_sugar(lower, value, def, written_binders);
        let parenthesized = sugar.is_some();
        let saved = lower.open_object(own, sugar);
        let inner = self.object_principal(lower, node, def, value);
        let elided = lower.close_object(saved, parenthesized);
        let binders = written_binders + elided;
        let (tref, bindings, apps, local) = inner?;
        let region = match written {
            Some(lifetime) => self.region(lower, lifetime, Some(lifetime))?,
            None => match (self.trait_object_default(lower, node, &apps)?, default) {
                (Some(r), _) => r,
                (None, Some(r)) => self.container_region(lower, node, r)?,
                (None, None) => self.inferred_object_region(lower, node),
            },
        };
        let (assoc, values): (Vec<u32>, Vec<T>) = bindings.into_iter().unzip();
        let mut targs: Vec<TyId> = self.out.types.list(tref.targs)[1..].to_vec();
        targs.extend(values.iter().map(|v| v.as_canon().unwrap_or(ty::UNIT)));
        let mut args: Vec<Region> = self
            .out
            .types
            .list(tref.args)
            .iter()
            .map(|&raw| Region::from_raw(raw))
            .collect();
        let binders = match local.is_none() && binders > 0 {
            true => number_lifetimes(&mut self.out.types, binders, &mut args, &mut targs),
            false => binders,
        };
        let shape = self
            .out
            .types
            .intern_dyn_shape(def, binders, &assoc, &autos);
        // A binding naming a library trait's member, a library principal
        // or an alias's object over a library supertrait fails as it
        // lowers, unused aliases included (reference probes
        // `audit154/dyn/f1`, `f7`, `g1`); another source principal over a
        // library supertrait is checked as objects are, its own
        // violations first (`f5`).
        let library = self.library_object(&assoc, &apps);
        if library == 1 {
            return Err(self.error(file, node, MEMBER_OWNER));
        }
        let alias = self.out.objects.alias.is_some() && lower.mode == Mode::Alias;
        if library == 2 && (alias || self.library_trait(def).is_some()) {
            return Err(self.error(file, node, TRAIT_OWNER));
        }
        match self.out.objects.alias {
            Some(alias) if lower.mode == Mode::Alias => {
                self.out
                    .objects
                    .alias_objects
                    .entry(alias)
                    .or_default()
                    .push((file, node.index(), def, library));
            }
            _ => self.note_object(file, node, (def, library))?,
        }
        // A body annotation's `dyn A<_>` or `dyn A<Out = _>` is local, its
        // `_` inferred.
        if local.is_some() || values.iter().any(|v| v.as_canon().is_none()) {
            let mut children: Vec<T> = match local {
                Some(terms) => terms[1..].to_vec(),
                None => {
                    let own = &self.out.types.list(tref.targs)[1..];
                    own.iter().map(|&t| T::canon(t)).collect()
                }
            };
            children.extend(values);
            let raws: Vec<u32> = args.iter().map(|r| r.raw()).collect();
            let args = self.out.types.intern_list(&raws);
            let infer = lower.infer.as_mut().expect("a body annotation");
            return Ok(infer.dynamic((shape, args, region), &children));
        }
        Ok(T::canon(
            self.out.types.dynamic(shape, &args, &targs, region),
        ))
    }

    /// The object lifetime default `r` an enclosing type gives the
    /// object at `node`: a container's placeholder records its lifetime
    /// parameter for the container to fill in once its lifetime arguments
    /// lower (`'static` until then), or is ambiguous.
    fn container_region(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        r: Region,
    ) -> TResult<Region> {
        match r.as_bound() {
            Some((CONTAINER_DEPTH, AMBIGUOUS_INDEX)) => {
                Err(self.error(lower.file, node, AMBIGUOUS_CONTAINER))
            }
            Some((CONTAINER_DEPTH, k)) => {
                lower.container_hit = Some(k);
                Ok(Region::STATIC)
            }
            _ => Ok(r),
        }
    }

    /// The object lifetime defaults container `def` (an aggregate or an
    /// alias) gives its type parameters, in declaration order: a
    /// parameter's one distinct declared outlives bound (`T: 'a`, inline
    /// or in a where-clause; `'static` included), as a placeholder
    /// ([`CONTAINER_DEPTH`]); several are ambiguous, none none (rustc's
    /// `object_lifetime_default`). `None` when no parameter has one.
    pub(super) fn container_defaults(&mut self, def: u32) -> Option<std::rc::Rc<[Option<Region>]>> {
        if let Some(known) = self.out.objects.containers.get(&def) {
            return known.clone();
        }
        let terms: Vec<TyId> = self.params_of(def).iter().map(|p| p.term).collect();
        // An alias's bounds are not its type's predicates (rustc ignores
        // them but for this default): lowered from its syntax here.
        // An imported alias (version 24) carries no bounds.
        let preds = match self.k.defs[def as usize].kind {
            DefKind::Alias if self.k.imported.contains(def) => Vec::new(),
            DefKind::Alias => {
                let (file, _, item) = self.item_of(def);
                let frame = self.declared_lifetimes(file, &item);
                let mut nodes = Vec::new();
                let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
                lower.declare(frame);
                self.item_predicates(&mut lower, &item).unwrap_or_default()
            }
            _ => self.owner_outlives(def),
        };
        let mut out: Vec<Option<Region>> = Vec::with_capacity(terms.len());
        for term in terms {
            let mut found: Vec<Region> = Vec::new();
            for q in &preds {
                if q.subject == super::Subject::Type(term) && !found.contains(&q.bound) {
                    found.push(q.bound);
                }
            }
            out.push(match found.as_slice() {
                [] => None,
                [r] if *r == Region::STATIC => Some(Region::STATIC),
                [r] => r.as_bound().map(|(_, k)| Region::bound(CONTAINER_DEPTH, k)),
                _ => Some(Region::bound(CONTAINER_DEPTH, AMBIGUOUS_INDEX)),
            });
        }
        let result: Option<std::rc::Rc<[Option<Region>]>> =
            out.iter().any(Option::is_some).then(|| out.into());
        self.out.objects.containers.insert(def, result.clone());
        result
    }

    /// Fills in the object lifetimes of container type arguments `targs`
    /// that took a placeholder default (`lower.container_fixups`) from the
    /// container's lifetime arguments `args`.
    pub(super) fn fill_container_defaults(
        &mut self,
        lower: &mut Lower<'_>,
        targs: &mut [T],
        args: &[Region],
    ) {
        for (at, k) in std::mem::take(&mut lower.container_fixups) {
            let Some(ty) = targs.get(at).and_then(|t| t.as_canon()) else {
                continue;
            };
            if let TyKind::Dynamic {
                shape,
                args: a,
                targs: t,
                ..
            } = self.out.types.kind(ty)
            {
                let region = args.get(k as usize).copied().unwrap_or(Region::STATIC);
                targs[at] = T::canon(self.out.types.intern(TyKind::Dynamic {
                    shape,
                    args: a,
                    targs: t,
                    region,
                }));
            }
        }
    }

    /// Whether trait `def` is an auto trait an object may add: a user
    /// `auto trait` or a library marker.
    pub(super) fn is_object_auto(&self, def: u32) -> bool {
        self.out.traits.is_auto(def) || self.builtin_auto(def).is_some()
    }

    /// The principal application of an object at `node` (its `Self` the
    /// trait's own, a placeholder), its equalities `(associated type,
    /// value)` sorted by declaration, under the object's binder, and the
    /// principal's supertrait closure ([`Cx::object_closure`]).
    /// A body annotation's `_` argument is local (with the arguments,
    /// returned): `()` stands for it in the closure, which reads only
    /// the arguments' regions.
    fn object_principal(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        def: u32,
        value: NodeId,
    ) -> TResult<Principal> {
        let file = lower.file;
        let Some(&at) = self.out.traits.of_def.get(&def) else {
            return Err(self.error(file, value, UNSUPPORTED));
        };
        let self_term = self.out.traits.decls[at as usize].self_term;
        // Its supertrait bounds name this object: the closure is a cycle
        // (rustc E0391), whichever lowering meets it first.
        if self.out.objects.closing.contains_key(&def) {
            self.out.objects.cyclic.insert(def, ());
        }
        if self.out.objects.cyclic.contains_key(&def) {
            return Err(self.error(file, node, CYCLIC_PRINCIPAL));
        }
        let (args, terms) = self.trait_ref_terms(lower, value, def, T::canon(self_term))?;
        let items: Vec<TyId> = terms
            .iter()
            .map(|t| t.as_canon().unwrap_or(ty::UNIT))
            .collect();
        let local = terms
            .iter()
            .any(|t| t.as_canon().is_none())
            .then_some(terms);
        let tref = TraitRef {
            def,
            args,
            targs: self.out.types.intern_list(&items),
        };
        let regions: Vec<Region> = self
            .out
            .types
            .list(tref.args)
            .iter()
            .map(|&raw| Region::from_raw(raw))
            .collect();
        let targs: Vec<TyId> = self.out.types.list(tref.targs).to_vec();
        let apps = self.closure_apps(def, &regions, &targs);
        if self.out.objects.cyclic.contains_key(&def) {
            return Err(self.error(file, node, CYCLIC_PRINCIPAL));
        }
        let mut bindings: Vec<(u32, T)> = Vec::new();
        for arg in self.path_args(file, value) {
            let Kind::Constraint { target, eq, .. } =
                self.k.files[file as usize].ast.node(arg).kind
            else {
                continue;
            };
            let Some(eq) = eq else {
                return Err(self.error(file, arg, UNSUPPORTED));
            };
            let Some((name, _)) = self.constraint_member(file, target) else {
                return Err(self.error(file, arg, NO_SUCH_BINDING));
            };
            let mut found: Vec<(u32, usize)> = Vec::new();
            for (k, app) in apps.iter().enumerate() {
                if let Some(decl) = self.assoc_named(app.def, file, name)
                    && !found.iter().any(|&(d, _)| d == decl)
                {
                    found.push((decl, k));
                }
            }
            let (decl, owner) = match found.as_slice() {
                [] => return Err(self.error(file, arg, NO_SUCH_BINDING)),
                [one] => *one,
                _ => return Err(self.error(file, arg, AMBIGUOUS_BINDING)),
            };
            if bindings.iter().any(|&(d, _)| d == decl) {
                return Err(self.error(file, node, UNIQUE_MEMBERS));
            }
            let t = self.lower(lower, eq)?;
            match t.as_canon() {
                Some(t) if !self.binding_constrained(t, apps[owner]) => {
                    return Err(self.error(file, arg, UNCONSTRAINED_BINDING));
                }
                // (A lifetime of the object's own beside a `_` is not
                // checked so.)
                None if lower.quantifier.as_ref().is_some_and(|q| !q.0.is_empty()) => {
                    return Err(self.error(file, eq, UNSUPPORTED));
                }
                _ => {}
            }
            bindings.push((decl, t));
        }
        // A source callable principal's parenthesized output (PA32).
        if let Some(output) = self.sugar_binding(lower, value, def, &apps)? {
            bindings.push(output);
        }
        bindings.sort_unstable_by_key(|&(d, _)| d);
        self.require_equalities(file, node, &apps, &bindings)?;
        Ok((tref, bindings, apps, local))
    }

    /// Whether every lifetime of the object's own binder that equality
    /// value `value` names appears in the inputs of `owner`, the trait
    /// application declaring the associated type (rustc E0582).
    fn binding_constrained(&self, value: TyId, owner: TraitRef) -> bool {
        let named = own_regions(&self.out.types, value, None);
        if named.is_empty() {
            return true;
        }
        let inputs = own_regions(&self.out.types, NONE, Some(owner));
        named.iter().all(|i| inputs.contains(i))
    }

    /// Requires an equality for each associated type of the principal and
    /// its supertraits that no supertrait bound fixes and that does not
    /// opt out by `where Self: Sized`.
    fn require_equalities(
        &mut self,
        file: u32,
        node: NodeId,
        apps: &[TraitRef],
        bindings: &[(u32, T)],
    ) -> TResult<()> {
        let fixed: Vec<(u32, u32)> = match apps.first() {
            Some(app) => self
                .object_closure(app.def)
                .fixed
                .iter()
                .map(|&(d, k, _)| (d, k))
                .collect(),
            None => Vec::new(),
        };
        for (k, app) in apps.iter().enumerate() {
            let Some(&at) = self.out.traits.of_def.get(&app.def) else {
                continue;
            };
            // A library trait has no syntax: its object's verdict is the
            // library's ([`Cx::library_object`]).
            if self.library_trait(app.def).is_some() {
                continue;
            }
            let assoc = self.out.traits.decls[at as usize].assoc.clone();
            let self_def = self.out.traits.decls[at as usize].self_def;
            for decl in assoc {
                if bindings.iter().any(|&(d, _)| d == decl) || fixed.contains(&(decl, k as u32)) {
                    continue;
                }
                if self.sized_params(decl).contains(&self_def) {
                    continue;
                }
                // A generic associated type is a dyn compatibility
                // violation instead ([`Cx::own_violation`]).
                if self
                    .out
                    .traits
                    .families
                    .get(&decl)
                    .is_some_and(|f| f.regions > 0 || f.params > 0)
                {
                    continue;
                }
                return Err(self.error(file, node, EQUALITY_EACH));
            }
        }
        Ok(())
    }

    /// The lifetime bound of an object without one inside a body with no
    /// containing default: a fresh region; `'static` outside bodies.
    fn inferred_object_region(&mut self, lower: &mut Lower<'_>, node: NodeId) -> Region {
        match lower.mode {
            Mode::Body => self.fresh_region(lower, node),
            _ => Region::STATIC,
        }
    }

    /// The default object lifetime bound from the principal's traits
    /// (`apps`, under the object's binder): the regions their `Self`
    /// bounds name, skipping the object's own binder's and a function's
    /// late-bound ones (rustc's `required_region_bounds` skips escaping
    /// bound regions); `'static` among them wins, one is the default,
    /// several are ambiguous; none gives none. It precedes the containing
    /// type's default (rustc's `compute_object_lifetime_bound` first:
    /// `fn f<'a>(x: &'a dyn A)` for `trait A: 'static` is `dyn A +
    /// 'static`, reference probes `/tmp/pa23p/p9.rs`, `p10.rs`).
    fn trait_object_default(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        apps: &[TraitRef],
    ) -> TResult<Option<Region>> {
        let mut found: Vec<Region> = Vec::new();
        for app in apps {
            let Some(&t) = self.out.traits.of_def.get(&app.def) else {
                continue;
            };
            let self_term = self.out.traits.decls[t as usize].self_term;
            let regions: Vec<Region> = self
                .out
                .types
                .list(app.args)
                .iter()
                .map(|&x| Region::from_raw(x))
                .collect();
            for q in self.owner_outlives(app.def) {
                if q.subject != super::Subject::Type(self_term) {
                    continue;
                }
                let inside = match q.bound.as_bound() {
                    Some((0, k)) => regions.get(k as usize).copied().unwrap_or(Region::STATIC),
                    Some(_) => continue,
                    None => q.bound,
                };
                let outside = match inside.as_bound() {
                    // The object's own binder, or a quantified supertrait's.
                    Some((0, _)) => continue,
                    Some((d, _)) if d >= super::quantified::QDEPTH => continue,
                    Some((d, i)) => Region::bound(d - 1, i),
                    None => inside,
                };
                if self.late_bound_at(lower, outside) {
                    continue;
                }
                if !found.contains(&outside) {
                    found.push(outside);
                }
            }
        }
        if found.contains(&Region::STATIC) {
            return Ok(Some(Region::STATIC));
        }
        match found.as_slice() {
            [] => Ok(None),
            [one] => Ok(Some(*one)),
            _ => Err(self.error(lower.file, node, AMBIGUOUS_LIFETIME)),
        }
    }

    /// Whether `r` (outside the object) is a late-bound lifetime of the
    /// function whose signature is lowering: a binder region of a
    /// function frame that is elided or that no bound or where-clause of
    /// its function names (rustc's late-bound set).
    fn late_bound_at(&self, lower: &Lower<'_>, r: Region) -> bool {
        let Some((d, i)) = r.as_bound() else {
            return false;
        };
        let Some((declared, pointer, def)) = lower.frame_region(d, i) else {
            return false;
        };
        if declared {
            return false;
        }
        let Some(def) = def else {
            return true;
        };
        if pointer {
            return true;
        }
        let scope = self.k.defs[def as usize].scope;
        let owner = self.k.scopes[scope as usize].owner;
        if owner == NONE || self.k.defs[owner as usize].kind != DefKind::Function {
            return false;
        }
        let (file, _, item) = self.item_of(owner);
        !self.bound_lifetime_order(file, &item).contains(&def)
    }

    /// Records object `node`'s principal for its dyn compatibility check,
    /// checking it at once when traits are checked.
    fn note_object(
        &mut self,
        file: u32,
        node: NodeId,
        (principal, library): (u32, u8),
    ) -> TResult<()> {
        if self.out.objects.ready {
            return self.check_compatible(file, node, (principal, library));
        }
        self.out
            .objects
            .pending
            .push((file, node.index(), principal, library));
        Ok(())
    }

    /// An object's library verdict: 1 when a binding names an associated
    /// type of a published library trait, 2 when its principal closure
    /// `apps` holds one, else 0 (reference probes `audit154/dyn`: `dyn
    /// Iterator<Item = u8>`, `dyn PartialEq<u8>`, `dyn W` for `trait W:
    /// Iterator<Item = u8>`).
    fn library_object(&self, assoc: &[u32], apps: &[TraitRef]) -> u8 {
        let traits = &self.out.traits;
        let owner = |a: &u32| {
            traits
                .assoc_of
                .get(a)
                .map(|&d| traits.decls[d as usize].def)
        };
        if assoc
            .iter()
            .filter_map(owner)
            .any(|t| self.library_trait(t).is_some())
        {
            return 1;
        }
        u8::from(apps.iter().any(|app| self.library_trait(app.def).is_some())) * 2
    }

    /// Notes the objects alias `def`'s target names at a use of it: within
    /// another alias's target they become that alias's, else each is
    /// checked (once).
    pub(super) fn use_alias_objects(&mut self, def: u32) -> TResult<()> {
        if !self.out.objects.alias_objects.contains_key(&def) {
            return Ok(());
        }
        match self.out.objects.alias {
            Some(outer) if outer != def => {
                let objects = self.out.objects.alias_objects[&def].clone();
                self.out
                    .objects
                    .alias_objects
                    .entry(outer)
                    .or_default()
                    .extend(objects);
            }
            _ => {
                for (file, node, principal, library) in self
                    .out
                    .objects
                    .alias_objects
                    .remove(&def)
                    .unwrap_or_default()
                {
                    self.note_object(file, NodeId::from_index(node), (principal, library))?;
                }
            }
        }
        Ok(())
    }

    /// Checks the dyn compatibility of every object lowered before the
    /// traits were checked, in lowering order.
    pub(super) fn check_objects(&mut self) -> TResult<()> {
        self.out.objects.ready = true;
        for (file, node, principal, library) in std::mem::take(&mut self.out.objects.pending) {
            self.check_compatible(file, NodeId::from_index(node), (principal, library))?;
        }
        Ok(())
    }

    fn check_compatible(
        &mut self,
        file: u32,
        node: NodeId,
        (principal, library): (u32, u8),
    ) -> TResult<()> {
        // A source principal's own violations come first (`trait W:
        // PartialEq {}`: `Self` in its supertrait's arguments), then a
        // library trait in its closure ([`Cx::library_object`]).
        let verdict = match self.library_trait(principal) {
            Some(_) => None,
            None => self.compatibility(principal),
        };
        match verdict {
            None if library == 2 => Err(self.error(file, node, TRAIT_OWNER)),
            None => Ok(()),
            Some((item, v)) => {
                // The message names the violating item's definition: an
                // error ends the compilation, so its text is leaked once.
                let number = item + self.unbuilt_builtins();
                let message = format!("{NOT_COMPATIBLE} {number}: {}", v.text());
                let mut error = self.error(file, node, UNSUPPORTED);
                error.message = Box::leak(message.into_boxed_str());
                Err(error)
            }
        }
    }

    /// The builtin macros' definitions a `no_core` crate does without:
    /// the reference numbers its own after them all the same.
    fn unbuilt_builtins(&self) -> u32 {
        match self.k.no_core && self.k.builtin_macros == 0 {
            true => crate::expand::BUILTIN_COUNT,
            false => 0,
        }
    }

    /// Records every trait's dyn compatibility verdict, and the members
    /// its objects lack, for a source core's metadata (PA31): a source
    /// core without a graph publishes each trait, and its clients name no
    /// syntax. So does a library over one (PA46: `Read::read_array`'s
    /// `Self: Sized` keeps it out of `dyn Read`'s table).
    pub(super) fn publish_verdicts(&mut self) {
        let core = self.k.no_core && self.k.imported.is_empty();
        if !core && !self.k.source_library {
            return;
        }
        for at in 0..self.out.traits.decls.len() {
            let def = self.out.traits.decls[at].def;
            if self.k.defs[def as usize].file == NONE {
                continue;
            }
            let verdict = match self.library_trait(def) {
                Some(_) => None,
                None => self.compatibility(def).map(|(item, v)| (item, v as u8)),
            };
            self.out.dyn_verdicts.insert(def, verdict);
        }
    }

    /// States imported trait `def`'s verdict (PA31): its violating item
    /// `item` and the violation's code, or `None`.
    pub(super) fn import_verdict(&mut self, def: u32, verdict: Option<(u32, u8)>) {
        let v =
            verdict.and_then(|(item, code)| Some((item, *Violation::ALL.get(usize::from(code))?)));
        self.out.objects.verdicts.insert(def, v);
    }

    /// The first dyn compatibility violation of trait `def` and its
    /// supertraits (memoized).
    fn compatibility(&mut self, def: u32) -> Option<(u32, Violation)> {
        if let Some(&v) = self.out.objects.verdicts.get(&def) {
            return v;
        }
        self.out.objects.verdicts.insert(def, None);
        let mut v = self.own_violation(def);
        if v.is_none() {
            let supers: Vec<u32> = self.out.traits.supers_of(def).map(|p| p.tref.def).collect();
            for s in supers {
                if self.is_user_trait(s)
                    && self.library_trait(s).is_none()
                    && let Some(found) = self.compatibility(s)
                {
                    v = Some(found);
                    break;
                }
            }
        }
        self.out.objects.verdicts.insert(def, v);
        v
    }

    /// The first violation trait `def`'s own header and items make.
    fn own_violation(&mut self, def: u32) -> Option<(u32, Violation)> {
        let at = *self.out.traits.of_def.get(&def)?;
        if self.sized_self(def) {
            return Some((def, Violation::SizedSelf));
        }
        let decl = self.out.traits.decls[at as usize].clone();
        // A supertrait naming `Self` in its arguments.
        let self_term = decl.self_term;
        for p in self.out.traits.supers_of(def) {
            let targs = self.out.types.list(p.tref.targs);
            if targs.iter().skip(1).any(|&t| self.names_self(t, self_term)) {
                return Some((def, Violation::SuperArgument));
            }
        }
        for &c in &decl.consts {
            if !self.sized_params(c).contains(&decl.self_def) {
                return Some((def, Violation::AssocConst));
            }
        }
        for &a in &decl.assoc {
            if self.sized_params(a).contains(&decl.self_def) {
                continue;
            }
            // A family with parameters of its own (a where-clause alone
            // makes none generic).
            if self
                .out
                .traits
                .families
                .get(&a)
                .is_some_and(|f| f.regions > 0 || f.params > 0)
            {
                return Some((a, Violation::GenericAssoc));
            }
            // An item bound naming `Self` outside its subject (rustc's
            // `bounds_reference_self`: `type X: P<Self>`).
            let bounds = self.out.traits.preds_of(a).iter().any(|p| {
                let targs = self.out.types.list(p.tref.targs);
                let own = targs.first().is_some_and(|&s| matches!(self.out.types.kind(s), TyKind::Projection { def, .. } if def == a));
                own && targs[1..].iter().any(|&t| self.names_self(t, self_term))
            });
            if bounds {
                return Some((a, Violation::SelfUse));
            }
        }
        let trait_params = self.params_of(def).len();
        for &m in &decl.members {
            if self.sized_params(m).contains(&decl.self_def) {
                self.out.object_optouts.insert(m, ());
                continue;
            }
            if self.params_of(m).len() > trait_params {
                return Some((m, Violation::GenericMethod));
            }
            if !self.has_receiver(m) {
                return Some((m, Violation::Receiverless));
            }
            if let Some(v) = self.method_violation(m, self_term) {
                return Some((m, v));
            }
        }
        None
    }

    /// A method's signature violation: a receiver that is neither `self`
    /// nor dispatched ([`Cx::dispatches`]), `Self` named outside a
    /// projection in another parameter or the result, or an opaque
    /// result.
    fn method_violation(&mut self, method: u32, self_term: TyId) -> Option<Violation> {
        let item = self
            .out
            .def_ty
            .get(method as usize)
            .copied()
            .unwrap_or(NONE);
        if item == NONE {
            return None;
        }
        let TyKind::FnItem { sig, .. } = self.out.types.kind(item) else {
            return None;
        };
        let TyKind::Function { params, result, .. } = self.out.types.kind(sig) else {
            return None;
        };
        let receiver = self.out.types.list(params).first().copied()?;
        if receiver != self_term && !self.dispatches(receiver, self_term) {
            return Some(Violation::Receiver);
        }
        let params = self.out.types.list(params);
        if params[1..].iter().any(|&p| self.names_self(p, self_term))
            || self.names_self(result, self_term)
        {
            return Some(Violation::SelfUse);
        }
        if self.out.types.has_opaques(result) {
            return Some(Violation::Opaque);
        }
        // A where-clause naming `Self` other than `Self: Auto` (reference
        // probes `/tmp/pa23t/se*.rs`: `where Self: E`, `where u8: E<Self>`,
        // `where &'static Self: Send`, `where X: E<Out = Self>`; `where
        // Self: Send` and `where Self::I: Copy` are dispatchable).
        let traits = &self.out.traits;
        let requires = traits.preds_of(method).iter().any(|p| {
            let targs = self.out.types.list(p.tref.targs);
            let auto = traits.is_auto(p.tref.def) || self.builtin_auto(p.tref.def).is_some();
            !(auto && targs.first() == Some(&self_term))
                && targs.iter().any(|&t| self.names_self(t, self_term))
        });
        if requires {
            return Some(Violation::SelfRequirement);
        }
        None
    }

    /// Whether `ty` names `Self` outside an associated projection.
    fn names_self(&self, ty: TyId, self_term: TyId) -> bool {
        let types = &self.out.types;
        let mut stack = vec![ty];
        while let Some(t) = stack.pop() {
            if t == self_term {
                return true;
            }
            if !types.has_params(t) {
                continue;
            }
            match types.kind(t) {
                // A method's own opaque result is `Self`'s projection in
                // rustc (`/tmp/pa23t/se24.rs`: the opaque violation wins).
                TyKind::Projection { .. }
                | TyKind::Opaque { .. }
                | TyKind::Param { .. }
                | TyKind::ConstParam { .. } => {}
                TyKind::Tuple(l)
                | TyKind::Adt { targs: l, .. }
                | TyKind::FnItem { targs: l, .. }
                | TyKind::Dynamic { targs: l, .. } => stack.extend_from_slice(types.list(l)),
                TyKind::Function { params, result, .. } => {
                    stack.extend_from_slice(types.list(params));
                    stack.push(result);
                }
                TyKind::Array { elem, .. } | TyKind::Slice(elem) | TyKind::ArrayN { elem, .. } => {
                    stack.push(elem)
                }
                TyKind::Pointer { pointee: x, .. } | TyKind::Reference { referent: x, .. } => {
                    stack.push(x)
                }
                _ => {}
            }
        }
        false
    }
}

/// The lifetimes of an object's own binder that `ty` names (outside an
/// owner: at depth 0, deeper under nested binders), or that trait
/// application `owner`'s inputs name.
fn own_regions(types: &super::ty::Types, ty: TyId, owner: Option<TraitRef>) -> Vec<u32> {
    let mut out: Vec<u32> = Vec::new();
    let mut stack: Vec<(TyId, u32)> = Vec::new();
    let region = |r: Region, depth: u32, out: &mut Vec<u32>| {
        if let Some((d, i)) = r.as_bound()
            && d == depth
            && !out.contains(&i)
        {
            out.push(i);
        }
    };
    match owner {
        Some(app) => {
            for &raw in types.list(app.args) {
                region(Region::from_raw(raw), 0, &mut out);
            }
            stack.extend(types.list(app.targs).iter().map(|&t| (t, 0)));
        }
        None => stack.push((ty, 0)),
    }
    // A type without regions names none; a shared component is walked
    // once per binder depth (a nested tuple alias is a DAG).
    let mut seen: crate::names::FxMap<(TyId, u32), ()> = crate::names::FxMap::default();
    while let Some((t, depth)) = stack.pop() {
        if !types.has_regions(t) || seen.insert((t, depth), ()).is_some() {
            continue;
        }
        match types.kind(t) {
            TyKind::Reference {
                region: r,
                referent,
                ..
            } => {
                region(r, depth, &mut out);
                stack.push((referent, depth));
            }
            TyKind::Function { params, result, .. } => {
                stack.extend(types.list(params).iter().map(|&p| (p, depth + 1)));
                stack.push((result, depth + 1));
            }
            TyKind::Dynamic {
                shape,
                args,
                targs,
                region: r,
            } => {
                region(r, depth, &mut out);
                let inner = depth + types.object_level(types.list(shape));
                for &raw in types.list(args) {
                    region(Region::from_raw(raw), inner, &mut out);
                }
                stack.extend(types.list(targs).iter().map(|&p| (p, inner)));
            }
            TyKind::Adt { args, targs, .. }
            | TyKind::Projection { args, targs, .. }
            | TyKind::Opaque { args, targs, .. }
            | TyKind::FnItem { args, targs, .. } => {
                for &raw in types.list(args) {
                    region(Region::from_raw(raw), depth, &mut out);
                }
                stack.extend(types.list(targs).iter().map(|&p| (p, depth)));
            }
            TyKind::Tuple(items) => stack.extend(types.list(items).iter().map(|&p| (p, depth))),
            TyKind::Array { elem, .. }
            | TyKind::ArrayN { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pointer { pointee: elem, .. } => stack.push((elem, depth)),
            _ => {}
        }
    }
    out
}
