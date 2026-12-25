//! Region contracts: the lifetime constraint graph of every typed body
//! and its outlives check.
//!
//! Type checking owns type syntax: it lowers signatures, aggregates,
//! aliases and body annotations to canonical types whose regions are
//! `'static`, an item parameter (`bound(0, INDEX)` outside function
//! pointers), a bound region of a function pointer or a fresh annotation
//! region, and it records each item's lifetime parameters, their early
//! binding and its predicates ([`crate::types::Generics`]). This phase
//! imports those types into its own region types ([`rty`]) over one body's
//! graph regions ([`graph`]) and walks each body in evaluation order
//! ([`walk`]), creating semantic variables where the contract needs fresh
//! regions and requirement edges where values flow ([`relate`]).
//!
//! A body's universals are its function's parameters in index order; its
//! assumptions are the explicit predicates, then the implied
//! well-formedness of its inputs and output. Its requirements start with
//! the parameters' well-formedness. Bodies follow type checking's order:
//! functions, initializers, then tuple constructors. The first body whose
//! check fails is the error; the text is written only once every body
//! holds.

mod bindings;
mod contract;
mod dynobj;
pub mod facts;
mod generated;
mod graph;
mod held;
pub mod ident;
mod identnorm;
mod inferred;
mod member;
pub mod projbound;
mod published;
mod relate;
pub mod rty;
mod signature;
mod walk;

use std::io::{self, Write};

use crate::names::{Crate, DefKind, FxMap, NONE};
use crate::syntax::{ItemKind, Kind, NodeId};
use crate::types::ty::{List, Region, TyId, TyKind};
use crate::types::{
    ALIAS_EQUATIONS, ASSOCIATED_LIFETIME, FnRecord, InitRecord, Subject, TResult, TypeError, Typed,
};
use graph::{CheckScratch, Graph, Rg, STATIC};
use relate::Variance;
use rty::{RTy, RTypes};

pub const REQUIRED: &str = "required lifetime does not outlive its target";
/// A borrow of a closure's own body in a part of its signature that only
/// the body fixes ([`graph::Graph::unnamed`]).
const UNNAMED: &str = "closure signature has an unresolved lifetime";
/// A failure through a projection's declared bound (rustc's failed type
/// test, E0309).
const TYPE_REQUIRED: &str = "required type does not outlive its target";
/// An associated constant use whose selections need more of the caller's
/// lifetimes than its inputs give (`caller-input-premises`).
const PREMISE: &str = "source initializer declared lifetime premise is not paid by caller inputs";
const LIMIT: &str = "region contract graph exceeds its limit";
/// A closure's failure after another's, never told ([`Rx::defer`]).
const DEFERRED: &str = "closure lifetime failure";
/// How many failing paths' requirements of closures are taken from their
/// owner one path at a time; then all are ([`Rx::defer`]).
const ROUNDS: usize = 8;

/// A function item's contract template: its signature (a function
/// pointer whose binder is the item's parameters in index order) and the
/// range of its early flags and predicates in [`Decls`].
#[derive(Clone, Copy, Debug)]
pub struct ItemDecl {
    pub sig: RTy,
    pub early: (u32, u32),
    pub preds: (u32, u32),
    /// Whether the signature applies an associated type to a type that is
    /// well formed only under some lifetimes (`<Task<S> as Link>::Target`
    /// of `struct Task<S: 'static>`). Its definition does not show them:
    /// a use proves the signature as written, and the body assumes it.
    pub applies: bool,
}

/// A predicate over an item's parameters: `subject: bound`, the subject a
/// region or a type, both over `bound(0, INDEX)` parameters.
#[derive(Clone, Copy, Debug)]
pub struct PredDecl {
    pub subject: Result<Region, RTy>,
    pub bound: Region,
}

/// An aggregate's contract: its predicates (explicit, then inferred) as
/// a range of [`Decls::preds`].
#[derive(Clone, Copy, Debug)]
pub struct AdtDecl {
    pub preds: (u32, u32),
}

/// The crate's item contracts.
#[derive(Default)]
pub struct Decls {
    pub items: FxMap<u32, ItemDecl>,
    pub early: Vec<bool>,
    pub preds: Vec<PredDecl>,
    pub adts: FxMap<u32, AdtDecl>,
    /// Associated constants' predicate ranges, declared on first use.
    pub consts: FxMap<u32, (u32, u32)>,
    /// Each family's outlives contract over its frame.
    pub families: FxMap<u32, (u32, u32)>,
}

impl Decls {
    pub fn item(&self, def: u32) -> ItemDecl {
        self.items[&def]
    }

    pub fn early(&self, item: ItemDecl) -> &[bool] {
        &self.early[item.early.0 as usize..item.early.1 as usize]
    }

    /// Type checking's variance of an aggregate's parameter (invariant
    /// when unknown).
    pub fn variance(&self, typed: &Typed, def: u32, at: usize) -> Variance {
        typed
            .variances_of(def)
            .get(at)
            .copied()
            .unwrap_or(Variance::Inv)
    }
}

/// The checking context of the crate.
pub struct Rx<'a> {
    pub k: &'a Crate,
    pub typed: &'a Typed,
    pub rt: RTypes,
    pub g: Graph,
    /// The body's universe counter.
    pub universe: u32,
    pub decls: Decls,
    /// Scratch outlives pairs.
    pairs: Vec<(Rg, Rg)>,
    /// Scratch type-parameter components of [`Self::outlives`].
    param_scratch: Vec<RTy>,
    /// The body's explicit outlives assumptions on projections (`where
    /// T::Out: 'a`, `T: A<Out: 'a>`), declared bounds of the
    /// projections with their trait and type arguments.
    pub proj_env: Vec<(RTy, Rg)>,
    /// The `bound: target` requirements projections' declared bounds
    /// gave (type tests: a failure through one is a type's).
    pub type_tests: Vec<(Rg, Rg)>,
    /// The projections an assumed well-formedness bounds (`v: &'a T::Out`
    /// implies `T::Out: 'a`), and the requirements of their own regions
    /// ([`projbound`]): a failure of one is a type's.
    implied: Vec<(RTy, Rg)>,
    implied_tests: Vec<(Rg, Rg)>,
    /// The `long: short` requirements a use's impl header's lifetime
    /// alias equations gave (a failure through one is reported as the
    /// caller's debt, [`ALIAS_EQUATIONS`]).
    pub alias_tests: Vec<(Rg, Rg)>,
    /// The `long: short` requirements of a use's closed dispatch
    /// conditions ([`crate::types::CLOSED_DISPATCH`]).
    pub closed_tests: Vec<(Rg, Rg)>,
    /// The `long: short` requirements of the higher-ranked conditions of
    /// the impls trait members' uses select, with the use's node
    /// ([`crate::types::NEED_DISPATCH`]: a method call's failure through
    /// one is its lookup's, as rustc's leak check is).
    pub dispatch_tests: Vec<(Rg, Rg, u32)>,
    /// The requirements (edge indices, increasing) of closed annotation
    /// projections written under a fn pointer (a failure through one is
    /// the projection's, [`ASSOCIATED_LIFETIME`]).
    pub projection_tests: Vec<u32>,
    /// The requirements (edge ranges) a copied value's `Copy` made, with
    /// the read's node ([`crate::types::Typed::copy_needs`]).
    pub copy_tests: Vec<(u32, u32, u32)>,
    /// The requirements (edge ranges, increasing) an associated constant
    /// use's selections needed of the caller's inputs, with the use's
    /// node and whether a pattern reads it (a failure through one is the
    /// initializer's unpaid premise, [`PREMISE`]).
    pub premise_tests: Vec<walk::Premise>,
    /// Whether outlives pairs are being assumed (a projection then
    /// decomposes into its components).
    pub assuming: bool,
    /// The constants whose values hold interior-mutable storage
    /// ([`crate::types::layout::value_interior`]).
    pub interior: FxMap<u32, bool>,
    /// The current body's records and the checked bodies' facts, when
    /// retained for the loan check.
    pub rec: Option<facts::Recorder>,
    /// Whether the retained facts are the loans view's.
    pub view: bool,
    retained: Option<(Vec<facts::BodyFacts>, facts::FactsArenas)>,
    /// Reusable local-binding map swapped into and out of each [`walk::Walk`].
    pub(super) walk_locals: facts::EpochMap<RTy>,
    /// A defining body's hidden regions and their opaque declarations
    /// ([`member`]).
    members: Vec<(Rg, u32)>,
    /// The opaque declarations the current body defines.
    defined: Vec<u32>,
    /// The hidden types of the ones nested in another's bounds.
    nested: Vec<(u32, RTy)>,
    /// Each one's hidden regions in preorder, and the checked bodies'
    /// with their choices ([`published`]).
    slots: Vec<(u32, Vec<Rg>)>,
    chosen: published::Slots,
    /// The current body's generated bodies' value regions.
    values: generated::Values,
    /// Per principal trait, the equalities its supertraits bind for
    /// `Self` whose values hold a reference, over its own parameters
    /// ([`bindings`]).
    principal_fixed: FxMap<u32, Option<std::rc::Rc<[bindings::Fixed]>>>,
    /// Whether any principal's supertraits bind an equality whose value
    /// holds a reference.
    any_bindings: bool,
    /// The ranges of the pairs [`Rx::require_wf`]'s walk took from
    /// objects' inherited values (object binding requirements).
    binding_ranges: Vec<(usize, usize)>,
    /// The first closure's failure, which bodies are checked past, and the
    /// one that ended the checks.
    unmet: Vec<Unmet>,
    /// Whether a closure's failure is kept: another is not told.
    deferred: bool,
}

/// The rendered graphs and their totals.
#[derive(Default)]
pub struct Regions {
    text: Vec<u8>,
    bodies: u64,
    universals: u64,
    variables: u64,
    regions: u64,
    assumptions: u64,
    requirements: u64,
}

/// Each opaque declaration's lifetime bounds as capture positions (`None`
/// for `'static`): its own (`impl Copy + 'a`) and, through its trait
/// bounds and their supertraits, their bounds on `Self` (`trait Forever:
/// 'static`; rustc's elaborated item bounds). A bound naming no capture
/// is dropped (the fallback, every capture, is the conservative one).
pub fn opaque_bounds(typed: &Typed) -> Vec<Vec<Option<u32>>> {
    let traits = &typed.traits;
    // A trait's region under that trait's arguments.
    let inst = |r: Region, space: &[Option<Region>]| match r.as_bound() {
        Some((0, k)) => space.get(k as usize).copied().flatten(),
        Some(_) => None,
        None => (r == Region::STATIC).then_some(r),
    };
    let mut out = Vec::with_capacity(typed.opaques.decls.len());
    for d in &typed.opaques.decls {
        let TyKind::Opaque { args, .. } = typed.types.kind(d.app) else {
            out.push(Vec::new());
            continue;
        };
        let captures = typed.types.list(args);
        let at = |r: Region| match r == Region::STATIC {
            true => Some(None),
            false => captures
                .iter()
                .position(|&c| c == r.raw())
                .map(|k| Some(k as u32)),
        };
        let mut bounds: Vec<Option<u32>> = d.outlives.iter().filter_map(|&r| at(r)).collect();
        if !traits.self_outlives.is_empty() {
            let mut work: Vec<(u32, Vec<Option<Region>>)> = d
                .refs
                .iter()
                .filter(|t| typed.types.list(t.targs).first() == Some(&d.app))
                .map(|t| {
                    (
                        t.def,
                        typed
                            .types
                            .list(t.args)
                            .iter()
                            .map(|&raw| Some(Region::from_raw(raw)))
                            .collect(),
                    )
                })
                .collect();
            let mut seen: Vec<u32> = Vec::new();
            while let Some((t, regions)) = work.pop() {
                if seen.contains(&t) {
                    continue;
                }
                seen.push(t);
                for &r in traits.self_outlives.get(&t).map_or(&[][..], Vec::as_slice) {
                    bounds.extend(inst(r, &regions).and_then(at));
                }
                for p in traits.supers_of(t) {
                    let inner = typed
                        .types
                        .list(p.tref.args)
                        .iter()
                        .map(|&raw| inst(Region::from_raw(raw), &regions))
                        .collect();
                    work.push((p.tref.def, inner));
                }
            }
        }
        out.push(bounds);
    }
    out
}

pub fn check_crate(k: &Crate, typed: &Typed) -> TResult<Regions> {
    check(k, typed, false, false).map(|(regions, ..)| regions)
}

/// A body whose lifetimes fail, by its file and node, its error, and
/// whether that is of a closure it holds.
pub struct Unmet {
    pub body: (u32, u32),
    pub error: TypeError,
    pub in_closure: bool,
}

/// Checks the crate's contracts and retains each body's graph and region
/// types for the loan check, `checked` for a checked program's or the loans
/// view's. The bodies whose lifetimes fail come with their errors, which
/// [`crate::loans::first_error`] orders among the crate's.
pub fn check_retained(
    k: &Crate,
    typed: &Typed,
    checked: bool,
) -> TResult<(facts::Retained, Vec<Unmet>)> {
    let (_, retained, unmet) = check(k, typed, true, checked)?;
    Ok((retained.expect("retained facts"), unmet))
}

/// Checks the crate's impl method contracts only (the semantic views).
pub fn check_contracts(k: &Crate, typed: &Typed) -> TResult<()> {
    if typed.traits.contracts.is_empty() {
        return Ok(());
    }
    let mut rx = Rx::new(k, typed, false);
    rx.declare_items();
    rx.contracts(&mut CheckScratch::default())
}

fn check(
    k: &Crate,
    typed: &Typed,
    retain: bool,
    checked: bool,
) -> TResult<(Regions, Option<facts::Retained>, Vec<Unmet>)> {
    let mut rx = Rx::new(k, typed, retain);
    rx.view = retain && !checked;
    let out = match check_bodies(&mut rx) {
        // The bodies before the one that fails are checked further.
        Err(_) if rx.unmet.last().is_some_and(|u| !u.in_closure) => Regions::default(),
        checked => checked?,
    };
    let retained = rx.retained.take().map(|(bodies, mut arenas)| {
        arenas.shrink_excess();
        facts::Retained {
            hidden: rx.chosen,
            ..facts::Retained::new(rx.rt, bodies, arenas)
        }
    });
    Ok((out, retained, rx.unmet))
}

/// Checks the crate's contracts, then each body.
fn check_bodies(rx: &mut Rx<'_>) -> TResult<Regions> {
    let (k, typed) = (rx.k, rx.typed);
    rx.declare_items();
    let mut out = Regions::default();
    let mut scratch = CheckScratch::default();
    rx.contracts(&mut scratch)?;
    for f in &typed.functions {
        rx.function_body(f)?;
        rx.finish(f.body, &mut scratch, &mut out)?;
    }
    for i in &typed.initializers {
        rx.initializer_body(i)?;
        rx.finish(i.value, &mut scratch, &mut out)?;
    }
    // An anonymous constant is a constant body, listed only when its
    // types name regions (the reference's views).
    let mut unlisted = Regions::default();
    for d in typed.anon_bodies(k) {
        rx.anon_body(d);
        let listed = if d.listed(k, typed) {
            &mut out
        } else {
            &mut unlisted
        };
        rx.finish((d.file, d.node), &mut scratch, listed)?;
    }
    for (at, v) in typed.adts.variants.iter().enumerate() {
        if v.shape != crate::syntax::Shape::Tuple || v.ctor == NONE {
            continue;
        }
        // A generic aggregate's constructor is one body, its instances'
        // records none.
        if let TyKind::Adt { def, .. } = typed.types.kind(typed.adts.adts[v.adt as usize].ty)
            && typed.adts.of_def.get(&def) != Some(&v.adt)
        {
            continue;
        }
        let file = typed.adts.adts[v.adt as usize].file;
        rx.constructor_body(at as u32);
        rx.finish((file, v.node), &mut scratch, &mut out)?;
    }
    Ok(out)
}

impl<'a> Rx<'a> {
    /// A region checker over `typed` (retaining body facts with `retain`).
    fn new(k: &'a Crate, typed: &'a Typed, retain: bool) -> Self {
        let mut rx = Rx {
            k,
            typed,
            rt: RTypes::new(),
            g: Graph::default(),
            universe: 0,
            decls: Decls::default(),
            pairs: Vec::new(),
            param_scratch: Vec::new(),
            proj_env: Vec::new(),
            type_tests: Vec::new(),
            implied: Vec::new(),
            implied_tests: Vec::new(),
            alias_tests: Vec::new(),
            closed_tests: Vec::new(),
            dispatch_tests: Vec::new(),
            projection_tests: Vec::new(),
            copy_tests: Vec::new(),
            premise_tests: Vec::new(),
            assuming: false,
            interior: FxMap::default(),
            rec: retain.then(facts::Recorder::default),
            view: false,
            retained: retain.then(|| (Vec::new(), facts::FactsArenas::new())),
            walk_locals: facts::EpochMap::default(),
            members: Vec::new(),
            defined: Vec::new(),
            nested: Vec::new(),
            slots: Vec::new(),
            chosen: Vec::new(),
            values: generated::Values::default(),
            principal_fixed: FxMap::default(),
            any_bindings: typed.object_closures.values().any(|c| {
                c.fixed
                    .iter()
                    .any(|&(_, _, v)| crate::types::binding_holds_reference(&typed.types, v))
            }),
            binding_ranges: Vec::new(),
            unmet: Vec::new(),
            deferred: false,
        };
        rx.g.hosted = k.hosted;
        rx.rt.opaque_bounds = opaque_bounds(typed);
        rx.rt.t.fn_traits = k.library.fn_traits;
        for (id, rec) in typed.closures.recs.iter().enumerate() {
            if rec.is_imported() {
                rx.rt.imported_closures.insert(id as u32, ());
            } else if typed.types.closures[id].is_call_future() {
                let origins = rty::future_origins(&typed.types, id as u32);
                rx.rt.futures.insert(id as u32, origins);
            }
        }
        for a in &typed.adts.adts {
            if let crate::types::ty::TyKind::Adt { def, .. } = typed.types.kind(a.ty) {
                let count = typed.generics_of(def).0.len() as u32;
                if count > 0 {
                    rx.rt.adt_lifetimes.insert(def, count);
                }
            }
        }
        rx
    }
}

impl Rx<'_> {
    /// Starts a body's graph over `universals`.
    fn reset(&mut self, universals: u32) {
        self.g.reset(universals);
        self.rt.closure_args.clear();
        self.members.clear();
        self.defined.clear();
        self.nested.clear();
        self.slots.clear();
        self.reset_values();
        self.proj_env.clear();
        self.type_tests.clear();
        self.implied.clear();
        self.implied_tests.clear();
        self.alias_tests.clear();
        self.closed_tests.clear();
        self.dispatch_tests.clear();
        self.projection_tests.clear();
        self.copy_tests.clear();
        self.premise_tests.clear();
        if let Some(rec) = &mut self.rec {
            rec.reset();
        }
    }

    /// Whether failing `path` runs through what a projection with an
    /// implied bound needs of a parameter, and no other type needs the
    /// same of it. (A call's formal states nothing its argument does not:
    /// the argument's lifetime fails there.)
    #[cold]
    fn implied_failure(&self, path: &[u32]) -> bool {
        let pair = |e: &graph::Edge| (e.long, e.short);
        let mut tests: FxMap<(Rg, Rg), usize> = FxMap::default();
        for &t in &self.implied_tests {
            *tests.entry(t).or_default() += 1;
        }
        path.iter()
            .map(|&k| &self.g.edges[k as usize])
            .filter(|e| !e.quiet)
            .find_map(|e| Some((pair(e), *tests.get(&pair(e))?)))
            .is_some_and(|(t, made)| self.g.edges.iter().filter(|e| pair(e) == t).count() <= made)
    }

    /// Assumes `ty: bound`: a projection subject is one of the body's
    /// declared projection bounds; any other type's components outlive
    /// `bound`.
    fn assume_outlives(&mut self, ty: RTy, bound: Rg, out: &mut Vec<(Rg, Rg)>) {
        if matches!(self.rt.kind(ty), TyKind::Projection { .. }) {
            self.proj_env.push((ty, bound));
            return;
        }
        self.assuming = true;
        self.outlives(ty, bound, out);
        self.assuming = false;
    }

    /// The predicates of `preds` as templates.
    fn declare_predicates(&mut self, preds: &[crate::types::Predicate]) -> (u32, u32) {
        let typed = self.typed;
        let first = self.decls.preds.len() as u32;
        for p in preds {
            let subject = match p.subject {
                Subject::Region(r) => Ok(r),
                Subject::Type(ty) => Err(self.rt.import_same(&typed.types, ty)),
            };
            self.decls.preds.push(PredDecl {
                subject,
                bound: p.bound,
            });
        }
        (first, self.decls.preds.len() as u32)
    }

    /// Each function item's and aggregate's template.
    fn declare_items(&mut self) {
        let typed = self.typed;
        // An aggregate's contract is its predicates, then those rustc
        // infers beyond type checking's ([`inferred`]).
        let mut inferred = self.inferred_outlives();
        for (at, a) in typed.adts.adts.iter().enumerate() {
            let TyKind::Adt { def, .. } = typed.types.kind(a.ty) else {
                continue;
            };
            if typed.adts.of_def.get(&def).is_some_and(|&t| t != at as u32) {
                continue;
            }
            let (_, preds) = typed.generics_of(def);
            let more = inferred.remove(&def).unwrap_or_default();
            if !preds.is_empty() || !more.is_empty() {
                let (first, _) = self.declare_predicates(preds);
                for (subject, k) in more {
                    let bound = Region::bound(0, k);
                    self.decls.preds.push(PredDecl { subject, bound });
                }
                let preds = (first, self.decls.preds.len() as u32);
                self.decls.adts.insert(def, AdtDecl { preds });
            }
        }
        // A family application's well-formedness is its outlives
        // contract.
        for (&def, f) in &typed.traits.families {
            if !f.outlives.is_empty() {
                let preds = self.declare_predicates(&f.outlives);
                self.decls.families.insert(def, preds);
            }
        }
        for &(def, ty) in &typed.def_types {
            let TyKind::FnItem { sig, .. } = typed.types.kind(ty) else {
                continue;
            };
            if !matches!(
                self.k.defs[def as usize].kind,
                DefKind::Function | DefKind::Constructor | DefKind::Variant
            ) {
                continue;
            }
            let (params, _) = typed.generics_of(def);
            let count = params.iter().filter(|p| p.early).count() as u32;
            if count > 0 {
                self.rt.fn_lifetimes.insert(def, count);
            }
            // An imported function's template is made at its first call
            // ([`Rx::item_declared`]): a client declares the provider's
            // functions its bodies call, not every one it stated.
            if !self.k.imported.contains(def) {
                self.declare_item(def, sig);
            }
        }
    }

    /// Function item `def`'s template, of its signature `sig`.
    fn declare_item(&mut self, def: u32, sig: crate::types::ty::TyId) {
        let typed = self.typed;
        let (params, preds) = typed.generics_of(def);
        let applies = typed.types.has_projections(sig) && self.applies_formed(sig);
        let sig = self.rt.import_same(&typed.types, sig);
        let first = self.decls.early.len() as u32;
        self.decls.early.extend(params.iter().map(|p| p.early));
        let early = (first, self.decls.early.len() as u32);
        let preds = self.declare_predicates(preds);
        let item = ItemDecl {
            sig,
            early,
            preds,
            applies,
        };
        self.decls.items.insert(def, item);
    }

    /// Whether signature `sig` applies an associated type to a type whose
    /// well-formedness may need lifetimes ([`ItemDecl::applies`]).
    fn applies_formed(&self, sig: TyId) -> bool {
        let types = &self.typed.types;
        let mut seen = crate::names::FxSet::default();
        let mut stack = vec![sig];
        while let Some(t) = stack.pop() {
            if !seen.insert(t) {
                continue;
            }
            if let TyKind::Projection { targs, .. } = types.kind(t)
                && types.list(targs).iter().any(|&t| self.may_require(t))
            {
                return true;
            }
            types.parts(t, &mut stack);
        }
        false
    }

    /// Function item `def`'s template ([`Rx::item_declared`]).
    pub(crate) fn item(&mut self, def: u32) -> ItemDecl {
        self.item_declared(def);
        self.decls.item(def)
    }

    /// Whether `def` is a declared function item. An imported one is
    /// declared here, at its first use, as [`Rx::declare_items`] declares
    /// the crate's own: under the importer's plain mode.
    pub(crate) fn item_declared(&mut self, def: u32) -> bool {
        if self.decls.items.contains_key(&def) {
            return true;
        }
        let typed = self.typed;
        if !self.k.imported.contains(def) {
            return false;
        }
        let Ok(at) = typed.def_types.binary_search_by_key(&def, |&(d, _)| d) else {
            return false;
        };
        let TyKind::FnItem { sig, .. } = typed.types.kind(typed.def_types[at].1) else {
            return false;
        };
        if !matches!(
            self.k.defs[def as usize].kind,
            DefKind::Function | DefKind::Constructor | DefKind::Variant
        ) {
            return false;
        }
        let rt = &mut self.rt;
        let modes = (rt.fill, rt.fill_adts, rt.strip);
        (rt.fill, rt.fill_adts, rt.strip) = (false, false, false);
        self.declare_item(def, sig);
        let rt = &mut self.rt;
        (rt.fill, rt.fill_adts, rt.strip) = modes;
        true
    }

    /// Requires a defining body's hidden types (in `result`, the body's
    /// view of `f`'s declared result) to outlive their opaque types'
    /// lifetime bounds, at the `impl` type (`impl Sized + 'static` of
    /// `&'a u8` is an error).
    fn hidden_outlives(&mut self, f: &FnRecord, result: RTy, universals: &[Rg]) {
        let typed = self.typed;
        let mut pairs = Vec::new();
        for (id, hidden) in self.opaque_results(f, result).into_iter().rev() {
            let decl = &typed.opaques.decls[id as usize];
            // At the `impl` type (a type parameter's test there:
            // `required-results/escape`).
            let source = match decl.source.0 == f.body.0 {
                true => decl.source.1,
                false => f.body.1,
            };
            for &b in &decl.outlives {
                if let Some(bound) = Self::param_region(b, universals) {
                    self.outlives(hidden, bound, &mut pairs);
                }
            }
            for (long, short) in pairs.drain(..) {
                self.g.require(long, short, source);
            }
        }
    }

    /// A parameter template's region under `args` (missing ones
    /// `'static`).
    pub fn param_region(region: Region, args: &[Rg]) -> Option<Rg> {
        match region.as_bound() {
            Some((0, index)) => Some(args.get(index as usize).copied().unwrap_or(STATIC)),
            Some(_) => None,
            None => rty::rg(region),
        }
    }

    /// Pushes the outlives pairs of predicates `preds` under region
    /// arguments `args` and type arguments `targs` (a type predicate's
    /// subject is skipped when it names parameters `targs` does not
    /// give).
    pub fn predicate_pairs(
        &mut self,
        preds: (u32, u32),
        args: &[Rg],
        targs: List,
        out: &mut Vec<(Rg, Rg)>,
    ) {
        for at in preds.0..preds.1 {
            let p = self.decls.preds[at as usize];
            // A quantified predicate's own regions are fresh placeholders
            // ([`crate::types::quantified`]).
            let mut locals: Vec<(u32, Rg)> = Vec::new();
            let bound = match crate::types::quantified::local_slot(p.bound, 0) {
                Some(i) => self.local(i, &mut locals, true),
                None => match Self::param_region(p.bound, args) {
                    Some(bound) => bound,
                    None => continue,
                },
            };
            match p.subject {
                Ok(r) => {
                    if let Some(r) = Self::param_region(r, args) {
                        out.push((r, bound));
                    }
                }
                Err(ty) => {
                    if targs == List::EMPTY && self.rt.t.has_params(ty) {
                        continue;
                    }
                    let ty = self.rt.substitute_all(ty, args, targs);
                    let ty = self.open_locals(ty, &mut locals, true);
                    self.outlives(ty, bound, out);
                }
            }
        }
    }

    /// The placeholder (else the existential) of a quantified predicate's
    /// own region `i` in one instantiation (`locals`), created on first
    /// need.
    pub(super) fn local(&mut self, i: u32, locals: &mut Vec<(u32, Rg)>, placeholder: bool) -> Rg {
        if let Some(&(_, rg)) = locals.iter().find(|(j, _)| *j == i) {
            return rg;
        }
        // One instantiation's regions share its universe.
        if locals.is_empty() {
            self.universe += 1;
        }
        let rg = self.g.hidden(self.universe, placeholder);
        locals.push((i, rg));
        rg
    }

    /// `ty` with a quantified predicate's own regions replaced by those of
    /// one instantiation ([`Rx::local`]).
    pub(super) fn open_locals(
        &mut self,
        ty: RTy,
        locals: &mut Vec<(u32, Rg)>,
        placeholder: bool,
    ) -> RTy {
        let mut slots: Vec<u32> = Vec::new();
        self.rt.visit(ty, 0, &mut |r, depth| {
            if let Some(i) = crate::types::quantified::local_slot(r, depth)
                && !slots.contains(&i)
            {
                slots.push(i);
            }
        });
        if slots.is_empty() {
            return ty;
        }
        for &i in &slots {
            self.local(i, locals, placeholder);
        }
        let table = locals.clone();
        self.rt.fold(rty::Src::Own, ty, 0, &mut |r, depth| {
            match crate::types::quantified::local_slot(r, depth) {
                Some(i) => table
                    .iter()
                    .find(|(j, _)| *j == i)
                    .map_or(r, |&(_, rg)| rty::region(rg)),
                None => r,
            }
        })
    }

    /// The well-formedness pairs of aggregate `def` under `args` (raw
    /// regions) and type arguments `targs`.
    pub fn adt_pairs(&mut self, def: u32, args: &[u32], targs: List, out: &mut Vec<(Rg, Rg)>) {
        let Some(&AdtDecl { preds }) = self.decls.adts.get(&def) else {
            return;
        };
        self.applied_pairs(preds, args, targs, out);
    }

    /// The well-formedness pairs of family `def`'s application under
    /// `args` (raw regions) and type arguments `targs`.
    pub fn family_pairs(&mut self, def: u32, args: &[u32], targs: List, out: &mut Vec<(Rg, Rg)>) {
        let Some(&preds) = self.decls.families.get(&def) else {
            return;
        };
        // A type clause whose subject names a binder outside the
        // application owes nothing (the reference: `for<'a> fn(T::H<'b,
        // &'a T>)` of `U: 'x` owes no `T: 'b`).
        if !self.rt.list(targs).iter().any(|&t| self.escapes(t)) {
            return self.applied_pairs(preds, args, targs, out);
        }
        let rgs: Vec<Rg> = args
            .iter()
            .map(|&raw| rty::rg(Region::from_raw(raw)).unwrap_or(STATIC))
            .collect();
        for at in preds.0..preds.1 {
            if let Err(ty) = self.decls.preds[at as usize].subject {
                let ty = self.rt.substitute_all(ty, &rgs, targs);
                if self.escapes(ty) {
                    continue;
                }
            }
            self.applied_pairs((at, at + 1), args, targs, out);
        }
    }

    /// The pairs of an application's predicates `preds` under `args` (raw
    /// regions) and `targs`: one naming an argument a binder inside the
    /// type binds owes nothing here (rustc drops each well-formedness
    /// obligation with escaping bound regions; `for<'a> fn(T::G<'a,
    /// 'b>)` still owes `G`'s `Self: 'b`).
    fn applied_pairs(
        &mut self,
        preds: (u32, u32),
        args: &[u32],
        targs: List,
        out: &mut Vec<(Rg, Rg)>,
    ) {
        let bound: Vec<bool> = args
            .iter()
            .map(|&raw| Region::from_raw(raw).as_bound().is_some())
            .collect();
        let args: Vec<Rg> = args
            .iter()
            .map(|&raw| rty::rg(Region::from_raw(raw)).unwrap_or(STATIC))
            .collect();
        if !bound.contains(&true) {
            self.predicate_pairs(preds, &args, targs, out);
            return;
        }
        for at in preds.0..preds.1 {
            if !self.names_argument(self.decls.preds[at as usize], &bound) {
                self.predicate_pairs((at, at + 1), &args, targs, out);
            }
        }
    }

    /// Whether predicate `p` names a region parameter `mask` selects.
    fn names_argument(&self, p: PredDecl, mask: &[bool]) -> bool {
        let selected = |r: Region, depth: u32| matches!(r.as_bound(), Some((d, k)) if d == depth && mask.get(k as usize) == Some(&true));
        if selected(p.bound, 0) {
            return true;
        }
        match p.subject {
            Ok(r) => selected(r, 0),
            Err(ty) => {
                let mut found = false;
                self.rt
                    .visit(ty, 0, &mut |r, depth| found |= selected(r, depth));
                found
            }
        }
    }

    fn function_body(&mut self, f: &FnRecord) -> TResult<()> {
        let typed = self.typed;
        let (params, preds) = typed.generics_of(f.def);
        // A variadic definition's arguments have a lifetime past the
        // signature's.
        let tail = typed.va_lists.get(&f.def).copied();
        self.reset(params.len() as u32 + u32::from(tail.is_some()));
        self.universe = 0;
        let TyKind::Function {
            params: inputs,
            result,
            ..
        } = typed.types.kind(f.body_signature)
        else {
            unreachable!("a function signature");
        };
        let mut universal = |r: Region, depth: u32| match r.as_bound() {
            Some((d, index)) if d == depth => rty::region(graph::universal(index)),
            _ => r,
        };
        let inputs: Vec<RTy> = (typed.types.list(inputs).iter().chain(&tail))
            .map(|&ty| self.rt.import(&typed.types, ty, &mut universal))
            .collect();
        // A defining body's opaque results are their hidden types.
        let hidden = typed.defines_opaque(f.def);
        let result = match hidden {
            false => self.rt.import(&typed.types, result, &mut universal),
            true => self.defining_result(f),
        };
        if hidden {
            self.hidden_members(f, result);
        }
        // Explicit predicates, then the implied bounds of the inputs and
        // the output.
        let universals: Vec<Rg> = (0..params.len() as u32).map(graph::universal).collect();
        let mut pairs = Vec::new();
        let mut subjects = Vec::new();
        for p in preds {
            // A quantified predicate's own region is any: `for<'a> T: 'a`
            // assumes `T: 'static`.
            let bound = match crate::types::quantified::is_local(p.bound) {
                true => Some(STATIC),
                false => Self::param_region(p.bound, &universals),
            };
            let Some(bound) = bound else {
                continue;
            };
            match p.subject {
                Subject::Region(r) => {
                    if let Some(r) = Self::param_region(r, &universals) {
                        pairs.push((r, bound));
                    }
                }
                Subject::Type(ty) => {
                    let ty = self.rt.import(&typed.types, ty, &mut universal);
                    self.assume_outlives(ty, bound, &mut pairs);
                    subjects.push(ty);
                }
            }
        }
        self.assume_implied(f.def, &universals, &mut pairs);
        // Associated constraints' outlives bounds (`T: A<Out: 'a>`).
        let (first, end) = typed
            .traits
            .pred_range
            .get(&f.def)
            .copied()
            .unwrap_or((0, 0));
        if !typed.traits.constraint_outlives.is_empty() {
            for at in first..end {
                for &(proj, r) in typed
                    .traits
                    .constraint_outlives
                    .get(&at)
                    .map_or(&[][..], Vec::as_slice)
                {
                    if let Some(bound) = Self::param_region(r, &universals) {
                        let proj = self.rt.import(&typed.types, proj, &mut universal);
                        self.proj_env.push((proj, bound));
                    }
                }
            }
        }
        for (long, short) in pairs {
            self.g.assume(long, short, true);
        }
        // Hidden types imply nothing, nor does what a future gives.
        let implied = match hidden {
            false => vec![result],
            true if typed.async_fns.contains_key(&f.def) => Vec::new(),
            true => (self.result_parts(f, result).into_iter())
                .filter_map(|(id, r)| id.is_none().then_some(r))
                .collect(),
        };
        for &ty in inputs.iter().chain(&implied) {
            self.assume_wf(ty);
        }
        // So does the signature as written, before an implementation's
        // definitions replaced the associated types it names.
        if f.signature != f.body_signature
            && (self.decls.items.get(&f.def)).is_some_and(|item| item.applies)
            && let TyKind::Function { params, result, .. } = typed.types.kind(f.signature)
        {
            let result = (!hidden).then_some(result);
            for &ty in typed.types.list(params).iter().chain(&result) {
                let ty = self.rt.import(&typed.types, ty, &mut universal);
                self.assume_wf(ty);
            }
        }
        // An impl member's header is implied well formed too (rustc's
        // implied bounds of the impl).
        let header: Vec<TyId> = match (
            typed.inherent_headers.get(&f.def),
            typed.traits.impl_member.get(&f.def),
        ) {
            (Some(&t), _) => vec![t],
            (_, Some(&i)) => typed
                .types
                .list(typed.traits.impls[i as usize].tref.targs)
                .to_vec(),
            _ => Vec::new(),
        };
        for t in header {
            let ty = self.rt.import(&typed.types, t, &mut universal);
            self.assume_wf(ty);
        }
        // What the body's annotation types require of its lifetimes
        // through trait selection: what is written its own, the rest
        // the body's, between the universals' aliases (the reference's
        // selection equalities relate the aliases its goals use, which
        // equal the universals at the end).
        let needs = typed.body_needs.get(&f.def).map_or(&[][..], |v| &v[..]);
        let aliases: Option<Vec<Rg>> = (needs.iter())
            .any(|n| n.2 == NONE)
            .then(|| universals.iter().map(|_| self.g.var()).collect());
        let mut pairs = Vec::new();
        let written = needs.iter().filter(|n| n.2 != NONE);
        for &(long, short, node) in written.chain(needs.iter().filter(|n| n.2 == NONE)) {
            let (named, node) = match (node, &aliases) {
                (NONE, Some(aliases)) => (&aliases[..], f.body.1),
                _ => (&universals[..], node),
            };
            let Some(short) = Self::param_region(short, named) else {
                continue;
            };
            match long {
                crate::types::RNode::Region(long) => {
                    if let Some(long) = Self::param_region(long, named) {
                        self.g.require(long, short, node);
                    }
                }
                // A type's components.
                crate::types::RNode::Param(t) | crate::types::RNode::Held(t) => {
                    let ty = self.rt.import(&typed.types, t, &mut universal);
                    self.outlives(ty, short, &mut pairs);
                    for (long, short) in pairs.drain(..) {
                        self.g.require(long, short, node);
                    }
                }
            }
        }
        if hidden {
            self.hidden_outlives(f, result, &universals);
            self.hidden_bound_needs(f, result);
        }
        // A type predicate's subject must be well-formed.
        for ty in subjects {
            self.require_wf(ty, f.body.1);
        }
        // So must a where clause's trait subject, blamed at its bound
        // (rustc's wfcheck of the predicates); a parameter or primitive
        // subject requires nothing.
        for p in typed.traits.preds_of(f.def).iter().rev() {
            let Some(&subject) = typed.types.list(p.tref.targs).first() else {
                continue;
            };
            if matches!(
                typed.types.kind(subject),
                TyKind::Param { .. } | TyKind::Prim(_)
            ) {
                continue;
            }
            let ty = self.rt.import(&typed.types, subject, &mut universal);
            self.require_wf(ty, p.node);
        }
        let (file, item_node) = f.source;
        let ast = &self.k.files[file as usize].ast;
        let Kind::Item(id) = ast.node(NodeId::from_index(item_node)).kind else {
            unreachable!("a function item");
        };
        let ItemKind::Function(sig) = ast.item(id).kind else {
            unreachable!("a function item");
        };
        let param_nodes: Vec<NodeId> = ast
            .list(sig.params)
            .iter()
            .map(|&raw| NodeId::from_index(raw))
            .collect();
        for (&node, &ty) in param_nodes.iter().zip(&inputs) {
            let source = match ast.node(node).kind {
                Kind::Parameter { ty: Some(t), .. } => t.index(),
                _ => node.index(),
            };
            self.require_wf(ty, source);
        }
        let root = NodeId::from_index(f.body.1);
        // A result that is wholly an opaque type was an inference variable
        // when the body was typed: its value moves there unreborrowed
        // (rustc's defining body).
        let opaque_result = hidden
            && (self.declared_result(f))
                .is_some_and(|d| matches!(typed.types.kind(d.0), TyKind::Opaque { .. }));
        let mut w = walk::Walk::new(self, file, root, Some(result), Some(f.def));
        if let Some(aliases) = aliases {
            w.adopt_aliases(aliases);
        }
        if opaque_result {
            w.move_into(result);
        }
        for (&node, &ty) in param_nodes.iter().zip(&inputs) {
            if let Kind::Parameter { pat, .. } = ast.node(node).kind {
                let pat = crate::types::drops::receiver_binding(ast, node).unwrap_or(pat);
                w.bind(pat, ty, walk::Place::Local);
            }
        }
        w.body(root, result);
        if hidden {
            w.hidden_callables(f, root, result);
        }
        w.retire();
        Ok(())
    }

    /// Assumes what the trait assumptions of body `def` imply (`T: A`
    /// with `trait A: 'static`); their subjects' formation is the
    /// bounds' own.
    fn assume_implied(&mut self, def: u32, universals: &[Rg], pairs: &mut Vec<(Rg, Rg)>) {
        let typed = self.typed;
        let mut universal = |r: Region, depth: u32| match r.as_bound() {
            Some((d, index)) if d == depth => rty::region(graph::universal(index)),
            _ => r,
        };
        for p in typed
            .implied_outlives
            .get(&def)
            .map_or(&[][..], Vec::as_slice)
        {
            let (Subject::Type(ty), Some(bound)) =
                (p.subject, Self::param_region(p.bound, universals))
            else {
                continue;
            };
            let ty = self.rt.import(&typed.types, ty, &mut universal);
            self.assume_outlives(ty, bound, pairs);
        }
    }

    /// A constant initializer's body: its owner's lifetimes are its
    /// universals, its explicit predicates and its impl header's implied
    /// bounds its assumptions (rustc's generic constant bodies,
    /// `lifetime-initializer-open`). The constants view's semantic typing
    /// records constant uses' requirements but not the normalization and
    /// use facts that relate a body's lifetimes to these universals: its
    /// initializers are checked without them
    /// (`projected-initializer-patterns/selected-scalar`).
    fn initializer_body(&mut self, i: &InitRecord) -> TResult<()> {
        let typed = self.typed;
        let of_static = self.k.defs[i.def as usize].kind == crate::names::DefKind::Static;
        if typed.constants.is_some() {
            self.reset(0);
            self.universe = 0;
            let ty = self.rt.import_same(&typed.types, i.ty);
            let root = NodeId::from_index(i.value.1);
            let mut w = walk::Walk::new(self, i.value.0, root, None, None);
            w.initializer(root, ty, of_static);
            w.retire();
            return Ok(());
        }
        let (params, preds) = typed.generics_of(i.def);
        let header: Vec<TyId> = match (
            typed.inherent_headers.get(&i.def),
            typed.traits.impl_member.get(&i.def),
        ) {
            (Some(&t), _) => vec![t],
            (_, Some(&at)) => typed
                .types
                .list(typed.traits.impls[at as usize].tref.targs)
                .to_vec(),
            _ => Vec::new(),
        };
        // An impl header's elided lifetimes are the constant's universals
        // too, after its owner's named ones (`impl<A> Zeroed for Draft<'_,
        // A> { const ZEROED: Self = Self::empty(); }`: `Self` names one).
        let mut count = params.len() as u32;
        for &t in header.iter().chain([&i.ty]) {
            self.rt
                .import(&typed.types, t, &mut |r, depth| match r.as_bound() {
                    Some((d, index)) if d == depth => {
                        count = count.max(index + 1);
                        r
                    }
                    _ => r,
                });
        }
        self.reset(count);
        self.universe = 0;
        let mut universal = |r: Region, depth: u32| match r.as_bound() {
            Some((d, index)) if d == depth => rty::region(graph::universal(index)),
            _ => r,
        };
        let ty = self.rt.import(&typed.types, i.ty, &mut universal);
        let universals: Vec<Rg> = (0..count).map(graph::universal).collect();
        let mut pairs = Vec::new();
        for p in preds {
            let Some(bound) = Self::param_region(p.bound, &universals) else {
                continue;
            };
            match p.subject {
                Subject::Region(r) => {
                    if let Some(r) = Self::param_region(r, &universals) {
                        pairs.push((r, bound));
                    }
                }
                Subject::Type(t) => {
                    let t = self.rt.import(&typed.types, t, &mut universal);
                    self.assume_outlives(t, bound, &mut pairs);
                }
            }
        }
        self.assume_implied(i.def, &universals, &mut pairs);
        for (long, short) in pairs {
            self.g.assume(long, short, true);
        }
        for t in header {
            let t = self.rt.import(&typed.types, t, &mut universal);
            self.assume_wf(t);
        }
        let (file, node) = i.value;
        let root = NodeId::from_index(node);
        let mut w = walk::Walk::new(self, file, root, None, Some(i.def));
        w.initializer(root, ty, of_static);
        w.retire();
        Ok(())
    }

    /// An anonymous constant's body: a constant of its type.
    fn anon_body(&mut self, d: crate::types::AnonBody) {
        self.reset(0);
        self.universe = 0;
        let ty = self.rt.import_same(&self.typed.types, d.ty);
        let root = NodeId::from_index(d.node);
        let mut w = walk::Walk::new(self, d.file, root, None, None);
        w.initializer(root, ty, false);
        w.retire();
    }

    /// A tuple constructor's body: its aggregate's parameters as
    /// universals and the implied bounds of its fields and result as
    /// assumptions.
    fn constructor_body(&mut self, variant: u32) {
        let typed = self.typed;
        let adts = &typed.adts;
        let adt = adts.adts[adts.variants[variant as usize].adt as usize];
        let TyKind::Adt { def, .. } = typed.types.kind(adt.ty) else {
            unreachable!("an aggregate type");
        };
        let (params, _) = typed.generics_of(def);
        self.reset(params.len() as u32);
        self.universe = 0;
        let universals: Vec<Rg> = (0..params.len() as u32).map(graph::universal).collect();
        let mut universal = |r: Region, depth: u32| match r.as_bound() {
            Some((d, index)) if d == depth => rty::region(graph::universal(index)),
            _ => r,
        };
        let fields: Vec<RTy> = adts
            .variant_fields(variant)
            .iter()
            .map(|f| self.rt.import(&typed.types, f.ty, &mut universal))
            .collect();
        let raws: Vec<u32> = universals.iter().map(|&u| rty::region(u).raw()).collect();
        let args = self.rt.t.intern_list(&raws);
        let terms: Vec<TyId> = typed.params_of(def).iter().map(|p| p.term).collect();
        let terms: Vec<RTy> = terms
            .into_iter()
            .map(|t| self.rt.import_same(&typed.types, t))
            .collect();
        let targs = self.rt.t.intern_list(&terms);
        let result = self.rt.t.intern(TyKind::Adt { def, args, targs });
        for &ty in fields.iter().chain([&result]) {
            self.assume_wf(ty);
        }
    }

    /// Checks the body just built, and renders it or retains its facts,
    /// with its error if it fails.
    fn finish(
        &mut self,
        source: (u32, u32),
        scratch: &mut CheckScratch,
        out: &mut Regions,
    ) -> TResult<()> {
        if let Err(error) = self.check_built(source, scratch) {
            if self.retained.is_none() {
                return Err(error);
            }
            self.defer(source, error, scratch)?;
        }
        match (&mut self.retained, &mut self.rec) {
            (Some((bodies, arenas)), Some(rec)) => {
                bodies.push(facts::BodyFacts::finish_into(source, &self.g, rec, arenas));
            }
            // A library ADT's constructor (no source file) is checked but
            // not listed, as the reference's views omit library bodies.
            _ if source.0 == NONE => {}
            _ => self.render(source, out),
        }
        Ok(())
    }

    /// Keeps failure `error` of `body`, just checked, if it is a closure's:
    /// reported within it, or where it requires `'static`. Such a failure
    /// comes after its owner's, so the first in which no closure has a part
    /// is the error instead. What closures require on a failing path is no
    /// requirement of their owner's.
    #[cold]
    fn defer(
        &mut self,
        body: (u32, u32),
        error: TypeError,
        scratch: &mut CheckScratch,
    ) -> TResult<()> {
        let ast = &self.k.files[body.0 as usize].ast;
        let span = |node: u32| ast.node(NodeId::from_index(node)).span;
        let closures = self.g.bodies.iter().map(|closure| span(closure.node));
        let closures: Vec<_> = closures.collect();
        let within = |at: u32| closures.iter().any(|c| c.lo < at && at < c.hi);
        let made = |e: &graph::Edge| e.source != NONE && within(span(e.source).lo);
        if !self.deferred {
            let last = scratch.path.last().map(|&k| self.g.edges[k as usize]);
            let first = scratch.path.first().map(|&k| self.g.edges[k as usize]);
            // A closure the body gives may not borrow the body's locals.
            let given = |e: graph::Edge| {
                self.g.number(e.long) == graph::LOCAL
                    && self.gives_value(body.0, NodeId::from_index(body.1), e.source)
            };
            let leaves = |e: graph::Edge| self.g.number(e.short) == graph::STATIC && made(&e);
            let in_closure = within(error.offset)
                || closures.iter().any(|c| c.lo == error.offset)
                    && last.is_some_and(leaves)
                    && !first.is_some_and(given);
            let failure = Unmet {
                body,
                error: error.clone(),
                in_closure,
            };
            self.unmet.push(failure);
            if !in_closure {
                return Err(error);
            }
            self.deferred = true;
        }
        for round in 0..=ROUNDS {
            let all = 0..self.g.edges.len() as u32;
            let last = (round == ROUNDS).then_some(all).into_iter().flatten();
            for k in last.chain(scratch.path.iter().copied()) {
                let edge = &mut self.g.edges[k as usize];
                if made(edge) {
                    edge.long = edge.short;
                }
            }
            match self.check_built(body, scratch) {
                Err(error) if error.message != DEFERRED => {
                    self.unmet.push(Unmet {
                        body,
                        error: error.clone(),
                        in_closure: false,
                    });
                    return Err(error);
                }
                Err(_) => {}
                Ok(()) => break,
            }
        }
        Ok(())
    }

    /// Whether a closure has a part in failing `path` of unit `file`.
    fn of_closures(&self, file: u32, path: &[u32]) -> bool {
        let ast = &self.k.files[file as usize].ast;
        let span = |node: u32| ast.node(NodeId::from_index(node)).span;
        path.iter().any(|&k| {
            let at = self.g.edges[k as usize].source;
            at != NONE && {
                let at = span(at).lo;
                let mut bodies = self.g.bodies.iter().map(|closure| span(closure.node));
                bodies.any(|closure| closure.lo <= at && at < closure.hi)
            }
        })
    }

    /// Checks the body just built.
    fn check_built(&mut self, source: (u32, u32), scratch: &mut CheckScratch) -> TResult<()> {
        scratch.path.clear();
        let (file, node) = source;
        let span = |node: u32| {
            self.k.files[file as usize]
                .ast
                .node(NodeId::from_index(node))
                .span
        };
        if self.g.overflow {
            return Err(TypeError::new(file, span(node).lo, LIMIT));
        }
        scratch.prefer.clear();
        let premises = self
            .premise_tests
            .iter()
            .map(|p| (p.edges.start, p.edges.end));
        scratch.prefer.extend(premises);
        scratch.tests.clear();
        scratch.tests.extend_from_slice(&self.type_tests);
        match self.g.check(scratch) {
            Ok(None) => {}
            Ok(Some(_)) if self.deferred && self.of_closures(file, &scratch.path) => {
                return Err(TypeError::new(file, span(node).lo, DEFERRED));
            }
            Ok(Some(_)) if let Some(read) = self.failed_copy(scratch) => {
                return Err(TypeError::new(file, span(read).lo, REQUIRED));
            }
            Ok(Some(at)) => {
                if let Some((closure, own)) = self.g.unnamed_at(&scratch.path) {
                    let message = if own { UNNAMED } else { REQUIRED };
                    return Err(TypeError::new(file, span(closure).lo, message));
                }
                if let Some((at, unnamed)) = self.input_escape(file, &scratch.path) {
                    let message = if unnamed { UNNAMED } else { REQUIRED };
                    return Err(TypeError::new(file, span(at).lo, message));
                }
                let mut at = if at == NONE { node } else { at };
                // A requirement made in closure bodies between their
                // exterior regions is the closures'.
                // Into a higher-ranked relation's placeholder through
                // such a requirement: the requirement into the placeholder,
                // the relation's (`signature-slot-ownership/
                // outer-result-cannot-be-local`: a closure's result met by
                // `dyn for<'a> Fn(&'a u8) -> &'a u8` at the coercion).
                // Without closures the path runs through the first failing
                // requirement ([`Graph::first_failing`]).
                if let Some(&first) = scratch.path.first()
                    && (self.g.edges[first as usize].source == at || self.g.bodies.is_empty())
                {
                    let (path, aliased) = self.g.unaliased(&scratch.path);
                    let bound = self.loop_bindings(file, path);
                    let from = self.g.edges[first as usize].long;
                    let settled = self.g.between_given(&scratch.path) && self.settled(file, path);
                    let captured = settled && self.starts_captured(file, path);
                    // A type parameter's test is its closure's own.
                    let propagated = (!self.g.is_param(from))
                        .then(|| (self.g).propagated_source(from, path, (settled, captured)));
                    at = match propagated.flatten() {
                        _ if 0 < bound && bound < path.len() => {
                            let path = &path[bound..];
                            self.past_openings(source, (path, path[0]), None)
                        }
                        Some(propagated) => match (scratch.into_relation, scratch.path.last()) {
                            (true, Some(&last)) => {
                                self.goal_argument(file, self.g.edges[last as usize].source)
                            }
                            _ => self.past_openings(source, (path, NONE), Some(propagated)),
                        },
                        None if self.g.bodies.is_empty() && scratch.chosen == NONE => at,
                        // What flows into an inferred type argument, unless
                        // the use's implementation leaves that open.
                        None if scratch.flow != NONE && !self.opens_header(file, scratch.flow) => {
                            at
                        }
                        None if scratch.flow == NONE
                            && scratch.chosen != NONE
                            && self.g.edges[scratch.chosen as usize].goal =>
                        {
                            at
                        }
                        None => match self.past_named(source, path, aliased) {
                            Some(named) => named,
                            None if self.g.leaves_relation(path) => self.goal_argument(file, at),
                            None if scratch.into_relation && self.names_input(path) => {
                                self.goal_argument(file, self.g.edges[path[1] as usize].source)
                            }
                            None => self.past_openings(source, (path, scratch.chosen), None),
                        },
                    };
                }
                // Into a closure's late-bound region from outside it: the
                // first requirement of the path made in the closure's body,
                // but the closure when a region outside is known to outlive
                // the late-bound one (rustc then requires that one of the
                // closure's owner).
                if let Some(closure) = scratch.entered.and_then(|s| self.g.scope_node(s)) {
                    let outer = span(closure);
                    let sources = scratch.path.iter();
                    let sources = sources.map(|&k| self.g.edges[k as usize].source);
                    let mut within = sources.filter(|&src| {
                        src != NONE && {
                            let sp = span(src);
                            outer.lo < sp.lo && sp.lo < outer.hi
                        }
                    });
                    let into = scratch.path.last().map(|&k| self.g.edges[k as usize].short);
                    let raised = self.g.raised();
                    at = match into.is_some_and(|to| raised.contains_key(&self.g.number(to))) {
                        true => closure,
                        false => within.next().unwrap_or(at),
                    };
                }
                // A failed type test is reported at its own requirement.
                let tested = scratch
                    .path
                    .iter()
                    .map(|&k| self.g.edges[k as usize])
                    .find(|e| self.type_tests.contains(&(e.long, e.short)));
                if let Some(e) = tested {
                    let at = if e.source == NONE { at } else { e.source };
                    return Err(TypeError::new(file, span(at).lo, TYPE_REQUIRED));
                }
                if self.implied_failure(&scratch.path) {
                    return Err(TypeError::new(file, span(at).lo, TYPE_REQUIRED));
                }
                let alias = scratch
                    .path
                    .iter()
                    .map(|&k| self.g.edges[k as usize])
                    .any(|e| self.alias_tests.contains(&(e.long, e.short)));
                if alias {
                    return Err(TypeError::new(file, span(at).lo, ALIAS_EQUATIONS));
                }
                if scratch
                    .path
                    .iter()
                    .map(|&k| self.g.edges[k as usize])
                    .any(|e| self.closed_tests.contains(&(e.long, e.short)))
                {
                    return Err(TypeError::new(
                        file,
                        span(at).lo,
                        crate::types::CLOSED_DISPATCH,
                    ));
                }
                if let Some(site) = self.premise_site(&scratch.path) {
                    let at = if site == NONE { at } else { site };
                    return Err(TypeError::new(file, span(at).lo, PREMISE));
                }
                if scratch
                    .path
                    .iter()
                    .any(|k| self.projection_tests.binary_search(k).is_ok())
                {
                    return Err(TypeError::new(file, span(at).lo, ASSOCIATED_LIFETIME));
                }
                if let Some(call) = self.inapplicable_method(file, &scratch.path) {
                    let at = span(call).lo;
                    return Err(TypeError::new(file, at, crate::types::NO_METHOD));
                }
                let message = match self.breaks_signature(file, at, &scratch.path) {
                    true => crate::types::ARGUMENT_LIFETIME,
                    false => REQUIRED,
                };
                return Err(TypeError::new(file, span(at).lo, message));
            }
            Err(()) => return Err(TypeError::new(file, span(node).lo, LIMIT)),
        }
        self.check_members(source, scratch)
    }

    /// The read whose `Copy` made a requirement of the failing path.
    fn failed_copy(&self, scratch: &CheckScratch) -> Option<u32> {
        let made = |t: &&(u32, u32, u32)| scratch.path.iter().any(|k| (t.0..t.1).contains(k));
        self.copy_tests.iter().find(made).map(|t| t.2)
    }

    /// Lists the body's graph; a variable the typing shares with another
    /// region ([`Graph::shared_var`]) is that region.
    fn render(&self, (file, node): (u32, u32), out: &mut Regions) {
        let g = &self.g;
        let text = &mut out.text;
        let first_var = 2 + g.universals;
        let first_hidden = first_var + g.vars;
        // Each region's listed number: its class's, the merged variables
        // skipped.
        let merged = g.merged(false);
        let mut listed: Vec<u32> = (0..first_hidden + g.hidden.len() as u32).collect();
        let mut vars = g.vars;
        if !merged.is_empty() {
            let mut next = 0;
            for at in 0..listed.len() {
                listed[at] = next;
                next += u32::from(merged[at] == at as u32);
            }
            vars = listed[first_hidden as usize..]
                .first()
                .map_or(next, |&at| at)
                - first_var;
            for at in 0..listed.len() {
                listed[at] = listed[merged[at] as usize];
            }
        }
        let number = |rg: u32| listed[g.number(rg) as usize];
        let _ = writeln!(text, "body {} source={file}:{node}", out.bodies);
        for i in 0..g.universals {
            let _ = writeln!(text, "  universal b{i}=g{}", 2 + i);
        }
        // Variables are numbered through the crate's listed bodies.
        let first = out.variables + 1;
        for i in 0..vars {
            let r = first + u64::from(i);
            let _ = writeln!(text, "  variable r{r}=g{}", first_var + i);
        }
        text.extend_from_slice(b"  region g0 static\n  region g1 local\n");
        for i in 0..g.universals {
            let _ = writeln!(text, "  region g{} universal universe=0", 2 + i);
        }
        for i in 0..vars {
            let _ = writeln!(text, "  region g{} variable universe=0", first_var + i);
        }
        for (i, h) in g.hidden.iter().enumerate() {
            let class = if h.placeholder {
                "universal"
            } else {
                "variable"
            };
            let _ = writeln!(
                text,
                "  region g{} {class} universe={}",
                first_var + vars + i as u32,
                h.universe
            );
        }
        let mut assumptions: Vec<(u32, u32)> = g
            .assumptions
            .iter()
            .map(|&(l, s)| (number(l), number(s)))
            .collect();
        assumptions.sort_unstable();
        for (l, s) in &assumptions {
            let _ = writeln!(text, "  assume g{l}:g{s}");
        }
        let mut requirements: Vec<(u32, u32)> = g
            .edges
            .iter()
            .filter(|e| {
                let at = g.number(e.long) as usize;
                !e.quiet && (merged.get(at).is_none_or(|&of| of == at as u32) || e.source != NONE)
            })
            .map(|e| (number(e.long), number(e.short)))
            .filter(|(l, s)| l != s)
            .collect();
        requirements.sort_unstable();
        for (l, s) in &requirements {
            let _ = writeln!(text, "  require g{l}:g{s}");
        }
        text.extend_from_slice(b"end-body\n");
        out.bodies += 1;
        out.universals += u64::from(g.universals);
        out.variables += u64::from(vars);
        out.regions += u64::from(first_var + vars) + g.hidden.len() as u64;
        out.assumptions += assumptions.len() as u64;
        out.requirements += requirements.len() as u64;
    }
}

/// Writes the `--emit-regions` view.
pub fn write_view(regions: &Regions, out: &mut dyn Write) -> io::Result<()> {
    out.write_all(b"regions-crate 1\n")?;
    out.write_all(&regions.text)?;
    writeln!(
        out,
        "eof bodies={} universals={} variables={} regions={} assumptions={} requirements={}",
        regions.bodies,
        regions.universals,
        regions.variables,
        regions.regions,
        regions.assumptions,
        regions.requirements
    )
}

/// The type checking type of a node, or `None`.
pub fn node_type(typed: &Typed, file: u32, node: NodeId) -> Option<TyId> {
    match typed.node_types[file as usize][node.index() as usize] {
        NONE => None,
        ty => Some(ty),
    }
}
