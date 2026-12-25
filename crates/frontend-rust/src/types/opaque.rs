//! Return-position `impl Trait` (the opaque types).
//!
//! A function's result type `impl Bounds` is an opaque type: a
//! declaration of its own ([`Opaque`], in signature lowering order)
//! applied to every lifetime and type parameter of its function
//! (edition 2024's implicit capture: the named lifetimes in declaration
//! order, then the elided input lifetimes, then the type and const
//! parameters), lowered where the signature lowers it.
//!
//! Callers see only its declared bounds: a goal whose `Self` is an
//! opaque application meets the declaration's bounds under the
//! application's arguments as it meets an assumption
//! ([`Typed::opaque_refs`]), its projections normalize through their
//! equalities, and its built-in Copy/Clone bits are its bounds'.
//!
//! A use whose type arguments are still pending (`id(3u8)` for `fn
//! id<T: Copy>(x: T) -> impl Copy`) is a variable that settles to its
//! application once they are known ([`Body::settle_opaques`]).
//!
//! Its defining body checks against its hidden type instead: one
//! inference variable per declaration, whose bounds the body owes once
//! typed ([`Body::owe_opaque_bounds`]). The resolved hidden type, its
//! regions erased, becomes the declaration's, and the function's body
//! signature names it, so the region phase (where the signature's
//! lifetimes in it are universals and its other regions fresh), BodyIR
//! and lowering of the defining body see the hidden type. Two
//! declarations are never equal, whatever their hidden types.
//!
//! Concrete phases reveal opaque applications ([`Typed::reveal`]): every
//! body's BodyIR once its ownership checks are done, before destruction
//! planning (`crate::monomorphization::reveal_crate`), so instances copy revealed
//! templates; instance identities keep them unrevealed except where a
//! trait member's selection reads its `Self` (`crate::monomorphization`). A function
//! defining one is lowered only as instances, as a generic one is.

use super::body::Body;
use super::elab::Lower;
use super::infer::{T, View};
use super::regionfold::{RegionFold, fold_regions};
use super::traits::{TraitPred, TraitRef};
use super::ty::{List, Region, Subst, TyId, TyKind, Types};
use super::{Cx, TResult, Typed};
use crate::names::{FxMap, NONE};
use crate::syntax::{Kind, ListId, NodeId};

/// A result with its opaque types opened, and their variables.
pub(super) type OpenedResult = (T, Vec<(u32, T)>);

/// The most nested reveals one type takes (a hidden type naming another
/// function's opaque result).
pub const REVEAL_DEPTH: u32 = 64;

const UNSUPPORTED: &str = "construct is outside the type profile";
pub(super) const MULTIPLE_CAPTURES: &str = "opaque result has multiple capture bounds";
pub(super) const APIT_CAPTURE: &str = "precise captures require return-position impl Trait";
const ANONYMOUS_CAPTURE: &str = "precise capture cannot name an anonymous input parameter";
const CAPTURE_ORDER: &str = "captured lifetimes must precede type and const parameters";
const STATIC_CAPTURE: &str = "precise capture requires a lifetime parameter";
const REPEATED_CAPTURE: &str = "precise capture repeats a parameter";
const NON_PARAMETER: &str = "precise capture names a non-parameter";
const OMITTED_CAPTURE: &str = "precise capture omits a type or const parameter";
const TRAIT_LIFETIME_CAPTURE: &str = "precise trait result capture omits a trait lifetime";
const EXCLUDED_CAPTURE: &str = "opaque bound uses an excluded lifetime capture";
const RELAXED: &str = "opaque result bounds cannot be relaxed";

/// The bounds of an opaque declaration its body met before the numeric
/// defaults ([`Body::meet_opaque_bounds`]).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Met {
    Every,
    /// The equalities and the bounds of traits with type arguments.
    Inputs,
    Equalities,
}

impl Met {
    fn covers(self, typed: &Typed, bound: &TraitRef) -> bool {
        self == Met::Every
            || typed.traits.is_equality(bound.def)
            || self == Met::Inputs && typed.types.list(bound.targs).len() > 1
    }
}

/// One opaque declaration.
#[derive(Clone, Debug)]
pub struct Opaque {
    /// Its `impl` type node.
    pub source: (u32, u32),
    /// Its application over its owner's captured lifetimes (every one in
    /// edition 2024, a `use<..>` bound's otherwise, in the owner's index
    /// order) and all its type and const parameters.
    pub app: TyId,
    /// Its trait bounds, each followed by its associated equalities
    /// (`Self` the application), in bound order.
    pub refs: Vec<TraitRef>,
    /// Its lifetime bounds.
    pub outlives: Vec<Region>,
    /// The defining body's result over the owner's parameters, regions
    /// erased; [`NONE`] until that body is checked.
    pub hidden: TyId,
    /// [`Self::hidden`] with the lifetimes its own binders name (a
    /// `&dyn Fn(&u8)`'s input): the defining body's region check.
    pub bound_hidden: TyId,
    /// The semantic view's hidden type: the defining body's result when
    /// it names no free lifetime (a function pointer's own bound ones
    /// kept), else [`NONE`].
    pub view_hidden: TyId,
    /// The function whose result declares it.
    pub owner: u32,
    /// Whether it is a trait method's result (each impl method's result
    /// refines it, [`Opaques::implementations`]), rather than its
    /// defining body's.
    pub trait_result: bool,
    /// Its bounds in written order (the semantic view's `opaque-bound`
    /// rows): each subject (the application, or an equality's
    /// projection) and bound.
    pub bounds: Vec<(TyId, super::semantic::Bound)>,
    /// Per bound, when a `for<..>` binder scopes it, its own lifetime
    /// count (the bound is then canonical: its own lifetimes `bound(0,
    /// i)` and the owner's one binder further out, the view's `forall`
    /// rows; `polymorphic-outputs`).
    pub foralls: Vec<Option<u32>>,
    /// Each quantified bound's own lifetime count and range of `refs`
    /// (empty for a built-in bound), in written order: the defining
    /// body's retained proof ([`Body::quantified_opaque_proofs`]).
    pub quantified: Vec<(u32, u32, u32)>,
    /// The quantifier rows a quantified trait bound's elaboration adds
    /// after its own: the bound's index, subject and bound
    /// ([`Cx::elaborate_opaque_bounds`]).
    pub elaborated: Vec<(u32, TyId, super::semantic::Bound)>,
    /// The traits of its `[const]` (or `const`) bounds, which it meets as
    /// a const context's (core's `NeverShortCircuit::wrap_mut_1` result,
    /// `impl [const] FnMut(A) -> Self + [const] Destruct`).
    pub const_traits: Vec<u32>,
}

/// The opaque declarations of a crate.
#[derive(Default)]
pub struct Opaques {
    pub decls: Vec<Opaque>,
    /// The declaration of an `impl` type node (its key).
    pub at: FxMap<u64, u32>,
    /// Each defining function's declarations.
    pub owned: FxMap<u32, Vec<u32>>,
    /// Each defining function's checked body result, its hidden types
    /// in place of its opaque results (the semantic view's
    /// `opaque-body-result` rows).
    pub body_results: Vec<(u32, TyId)>,
    /// The trait results' implementations, in impl validation order.
    pub implementations: Vec<Implementation>,
    /// Each implementation's index by its impl's `Self` definition and
    /// trait result ([`Opaques::implementation`]).
    pub implemented: FxMap<(u32, u32), u32>,
    /// Each declaration's hidden type with its lifetimes over its owner's
    /// `bound(0, k)`, for a crate that publishes its signatures
    /// ([`crate::regions::published`]); [`NONE`] where its lifetimes are
    /// not known.
    pub regional: FxMap<u32, TyId>,
    /// The hidden type each function's opaque result publishes, naming no
    /// further one, with its lifetimes; [`NONE`] where they are not known
    /// ([`Typed::publish_hidden`]).
    pub published: FxMap<u32, TyId>,
    /// The published signature of each function with an opaque result
    /// bounded by a built-in trait, which no metadata names (`Fn` without
    /// a source `core`): its hidden types in place, as in `published`.
    pub revealed: FxMap<u32, TyId>,
    /// The types a reveal gave ([`Typed::reveal`]): a value of one may
    /// have an opaque result's region type.
    pub concealing: FxMap<TyId, ()>,
    /// Whether the hidden types are final ([`Typed::finish_hidden`]): the
    /// concrete phases, which follow, know no opaque type.
    pub(super) revealing: bool,
}

impl Opaques {
    /// Whether a bound of declaration `id` on trait `trait_def` is
    /// quantified (`impl for<'a> A<'a>`).
    pub fn quantifies(&self, id: u32, trait_def: u32) -> bool {
        let decl = &self.decls[id as usize];
        decl.bounds.iter().zip(&decl.foralls).any(|(row, binder)| {
            binder.is_some()
                && matches!(row.1, super::semantic::Bound::Trait(r) if r.def == trait_def)
        })
    }

    /// The implementation of trait result `id` by the impl whose `Self`
    /// definition is `owner` (one lookup per use and contract: linear in
    /// the impls, `scale.py`).
    pub fn implementation(&self, owner: u32, id: u32) -> Option<&Implementation> {
        self.implemented
            .get(&(owner, id))
            .map(|&at| &self.implementations[at as usize])
    }

    /// Records implementation `m` (the first per impl and trait result).
    pub(super) fn implement(&mut self, m: Implementation) {
        let at = self.implementations.len() as u32;
        self.implemented.entry((m.owner, m.id)).or_insert(at);
        self.implementations.push(m);
    }
}

/// An impl method's refinement of its trait method's opaque result
/// (the semantic view's `opaque-implementation` row).
#[derive(Clone, Debug)]
pub struct Implementation {
    /// The impl's `Self` definition.
    pub owner: u32,
    /// The trait result's declaration.
    pub id: u32,
    /// The impl method's type in its place, over the trait method's own
    /// parameters (the semantic view's template).
    pub ty: TyId,
    /// That type over the impl method's own parameters (the impl's, then
    /// its own: a use's substitution).
    pub template: TyId,
    /// The impl's lifetime count.
    pub parent_regions: u32,
    /// The trait method's lifetime slots in the template's coordinates.
    pub regions: Vec<Region>,
}

/// A hidden type's free regions `'static`, the lifetimes its own function
/// types bind kept, and an environment's or item's lifetimes unstated as
/// [`Types::erase_regions`] leaves them.
struct FreeErased;

impl RegionFold for FreeErased {
    fn region(&mut self, r: Region, depth: u32) -> Region {
        match r.as_bound() {
            Some((d, _)) if d < depth => r,
            _ => Region::STATIC,
        }
    }

    fn named(&self, types: &mut Types, kind: TyKind, args: List) -> List {
        match kind {
            TyKind::Closure { .. } => List::EMPTY,
            TyKind::FnItem { .. } if args != types.item_marker => List::EMPTY,
            _ => args,
        }
    }

    fn item_signature(&self, types: &mut Types, sig: TyId, depth: u32) -> TyId {
        fold_regions(types, sig, depth, &mut Self)
    }
}

/// `ty` as [`Opaque::bound_hidden`] holds it.
fn erase_free(types: &mut Types, ty: TyId) -> TyId {
    match types.has_regions(ty) {
        true => fold_regions(types, ty, 0, &mut FreeErased),
        false => ty,
    }
}

impl Typed {
    /// Whether `def`'s result names an opaque type it defines.
    pub fn defines_opaque(&self, def: u32) -> bool {
        self.opaques.owned.contains_key(&def)
    }

    /// Whether `def` is a function of this crate that defines an opaque
    /// type: it is lowered only as instances, as a generic one is. (Another
    /// crate's record says how its own is called.)
    pub fn reveals_result(&self, def: u32) -> bool {
        let owned = self.opaques.owned.get(&def);
        owned.is_some_and(|ids| {
            ids.iter()
                .any(|&id| self.opaques.decls[id as usize].source.0 != NONE)
        })
    }

    /// Whether opaque application `ty`'s bounds name trait `trait_def`,
    /// directly or as a source supertrait: its item bounds decide the
    /// trait's goals and projections, an impl another trait's (rustc's
    /// alias-bound and impl candidates; operator typing a `for` loop over
    /// an `impl Iterator` through `impl<I: Iterator> IntoIterator for I`).
    pub fn opaque_bounds_name(&mut self, ty: TyId, trait_def: u32) -> bool {
        let mut work: Vec<u32> = self
            .opaque_refs(ty)
            .iter()
            .map(|r| r.def)
            .filter(|&d| !self.traits.is_equality(d))
            .collect();
        let mut seen: Vec<u32> = Vec::new();
        while let Some(d) = work.pop() {
            if d == trait_def {
                return true;
            }
            if !seen.contains(&d) {
                seen.push(d);
                work.extend(self.traits.supers_of(d).map(|p| p.tref.def));
            }
        }
        false
    }

    /// The bounds opaque application `ty` publishes: its declaration's,
    /// under its type arguments (regions never decide a selection).
    pub fn opaque_refs(&mut self, ty: TyId) -> Vec<TraitRef> {
        self.opaque_refs_for(ty, None)
    }

    /// [`Typed::opaque_refs`] for a goal of trait `goal`: a goal of
    /// another trait than an equality's needs no equality, whose value
    /// the semantic view interns only as a projection normalizes
    /// (`return-regions/receiver-item`: `f.get()`'s `opaque<'3>: Get`
    /// interns no `&'3 u8`, its `<opaque<'3> as Get>::Item` first).
    pub fn opaque_refs_for(&mut self, ty: TyId, goal: Option<u32>) -> Vec<TraitRef> {
        let TyKind::Opaque { id, args, targs } = self.types.kind(ty) else {
            return Vec::new();
        };
        let decl = &self.opaques.decls[id as usize];
        let (app, mut refs) = (decl.app, decl.refs.clone());
        if let Some(g) = goal
            && !self.traits.is_equality(g)
        {
            refs.retain(|r| !self.traits.is_equality(r.def));
        }
        let items: Vec<TyId> = self.types.list(targs).to_vec();
        // The owner's captured lifetimes are the application's
        // (reference probes: `f.get()` for `f: opaque<'4>` of `-> impl
        // Get<Item = &u8>` is `&'4 u8`); an uncaptured one is `'static`.
        let regions = opaque_regions(&self.types, app, args);
        let s = Subst {
            regions: regions.as_deref(),
            types: &items,
        };
        let mut out: Vec<TraitRef> = refs
            .into_iter()
            .map(|r| {
                let mut targs: Vec<TyId> = self.types.list(r.targs).to_vec();
                for t in &mut targs {
                    *t = match *t == app {
                        true => ty,
                        false => self.types.subst(*t, s),
                    };
                }
                let args = match &regions {
                    Some(rs) => {
                        let raws: Vec<u32> = self
                            .types
                            .list(r.args)
                            .iter()
                            .map(|&raw| super::semantic::alias(rs, Region::from_raw(raw)).raw())
                            .collect();
                        self.types.intern_list(&raws)
                    }
                    None => r.args,
                };
                TraitRef {
                    def: r.def,
                    args,
                    targs: self.types.intern_list(&targs),
                }
            })
            .collect();
        self.close_applied(&mut out);
        out
    }

    /// Erases the regions of each defining body's hidden type, which the
    /// semantic view keeps until its types are complete
    /// ([`Body::record_hidden`]).
    pub fn erase_hidden(&mut self) {
        for at in 0..self.opaques.decls.len() {
            let h = self.opaques.decls[at].hidden;
            if h != NONE {
                self.opaques.decls[at].bound_hidden = erase_free(&mut self.types, h);
                self.opaques.decls[at].hidden = self.types.erase_regions(h);
            }
        }
    }

    /// Reveals each declaration's hidden type in turn, those it names
    /// first (an explicit walk), so that no hidden type names an opaque
    /// type; the declaration on a cycle, if any (a recursive hidden type).
    pub fn finish_hidden(&mut self) -> Result<(), u32> {
        let n = self.opaques.decls.len();
        let mut state = vec![0u8; n];
        for root in 0..n {
            if state[root] != 0 {
                continue;
            }
            state[root] = 1;
            let mut stack: Vec<(usize, Vec<u32>, usize)> =
                vec![(root, self.opaques_in(self.opaques.decls[root].hidden), 0)];
            while let Some(top) = stack.last_mut() {
                if let Some(&d) = top.1.get(top.2) {
                    top.2 += 1;
                    match state[d as usize] {
                        0 => {
                            state[d as usize] = 1;
                            let deps = self.opaques_in(self.opaques.decls[d as usize].hidden);
                            stack.push((d as usize, deps, 0));
                        }
                        1 => return Err(d),
                        _ => {}
                    }
                    continue;
                }
                let id = top.0;
                stack.pop();
                let h = self.opaques.decls[id].hidden;
                if h != NONE {
                    // (A trait method's result waits for its `Self`.)
                    let opaques = &self.opaques;
                    let hidden = |types: &mut Types, id: u32, app: TyId, items: &[TyId]| match types
                        .is_trait_result(id)
                    {
                        true => None,
                        false => opaques.applied(types, app, items, false),
                    };
                    let revealed = self.types.map_opaques(h, &hidden, 1);
                    self.opaques.decls[id].hidden = revealed;
                }
                state[id] = 2;
            }
        }
        self.opaques.revealing = true;
        Ok(())
    }

    /// The opaque types its owner defines that opaque declaration `id`'s
    /// bounds equate to an associated type (`impl Iterator<Item = impl
    /// Debug>`): the defining body gives their hidden types through that
    /// of `id`.
    pub fn nested_opaques(&self, id: u32) -> Vec<u32> {
        let decl = &self.opaques.decls[id as usize];
        let mut out = Vec::new();
        for r in decl.refs.iter().filter(|r| self.traits.is_equality(r.def)) {
            let value = self.types.list(r.targs).last().copied().unwrap_or(NONE);
            for nested in self.opaques_in(value) {
                let owner = self.opaques.decls[nested as usize].owner;
                if nested != id && owner == decl.owner && !out.contains(&nested) {
                    out.push(nested);
                }
            }
        }
        out
    }

    /// The opaque declarations type `ty` names.
    fn opaques_in(&self, ty: TyId) -> Vec<u32> {
        let mut out = Vec::new();
        if ty == NONE || !self.types.has_opaques(ty) {
            return out;
        }
        let mut stack = vec![ty];
        while let Some(t) = stack.pop() {
            if !self.types.has_opaques(t) {
                continue;
            }
            let types = &self.types;
            match types.kind(t) {
                TyKind::Opaque { id, targs, .. } => {
                    if !out.contains(&id) {
                        out.push(id);
                    }
                    stack.extend_from_slice(types.list(targs));
                }
                TyKind::Tuple(l)
                | TyKind::Adt { targs: l, .. }
                | TyKind::Dynamic { targs: l, .. }
                | TyKind::Projection { targs: l, .. } => stack.extend_from_slice(types.list(l)),
                // A function item is no storage of its signature's
                // (`fn f() -> impl Copy { f }`).
                TyKind::FnItem { targs, .. } => stack.extend_from_slice(types.list(targs)),
                TyKind::Function { params, result, .. } => {
                    stack.extend_from_slice(types.list(params));
                    stack.push(result);
                }
                TyKind::Array { elem: x, .. }
                | TyKind::ArrayN { elem: x, .. }
                | TyKind::Slice(x)
                | TyKind::Pointer { pointee: x, .. }
                | TyKind::Reference { referent: x, .. } => stack.push(x),
                _ => {}
            }
        }
        out
    }

    /// Reveals the opaque types in aggregate field types (a type alias's
    /// `impl Trait` field: std's `backtrace::Inner`), once every hidden
    /// type is known. Whether any changed: those aggregates and the
    /// types holding them must be laid out again.
    pub fn reveal_fields(&mut self) -> bool {
        let mut changed = false;
        for at in 0..self.adts.fields.len() {
            let ty = self.adts.fields[at].ty;
            if ty != NONE && self.types.has_opaques(ty) {
                self.adts.fields[at].ty = self.reveal(ty);
                changed = true;
            }
        }
        changed
    }

    /// Reveals the opaque types in closure shapes: a closure's signature,
    /// body signature and environment (stated ones too). An adapter's
    /// instance calls it through `FnOnce::Output`, which must name the
    /// hidden type (`flat_map(|t| arguments(t))` for `fn arguments(..)
    /// -> impl Iterator`: `FlatMap`'s `U::IntoIter` and `into_iter`).
    /// Whether an environment changed, which must be laid out again.
    pub fn reveal_closures(&mut self) -> bool {
        let mut changed = false;
        for id in 0..self.types.closures.len() {
            let shape = self.types.closures[id];
            let (sig, call) = (self.reveal(shape.sig), self.reveal(shape.call));
            let fields = self.reveal_list(shape.fields);
            changed |= fields != shape.fields;
            let s = &mut self.types.closures[id];
            (s.sig, s.call, s.fields) = (sig, call, fields);
        }
        for ((id, targs), fields) in self.types.stated_closure_envs() {
            let revealed = self.reveal_and_normalize_list(fields);
            if revealed != fields {
                self.types.state_closure_env(id, targs, revealed);
                changed = true;
            }
        }
        changed
    }

    fn reveal_list(&mut self, list: super::ty::List) -> super::ty::List {
        let items: Vec<TyId> = self.types.list(list).to_vec();
        if !items.iter().any(|&t| self.types.has_opaques(t)) {
            return list;
        }
        let items: Vec<TyId> = items.into_iter().map(|t| self.reveal(t)).collect();
        self.types.intern_list(&items)
    }

    /// Reveals opaque types and normalizes closed projections in stated
    /// closure environment list `list` (an RPIT closure instantiated with
    /// concrete arguments may capture `<I as IntoIterator>::IntoIter`, which
    /// must normalize before `layout::extend` caches the closure's layout).
    fn reveal_and_normalize_list(&mut self, list: super::ty::List) -> super::ty::List {
        let items: Vec<TyId> = self.types.list(list).to_vec();
        let needs = items.iter().any(|&t| {
            self.types.has_opaques(t)
                || (self.types.has_projections(t) && !self.types.has_params(t))
        });
        if !needs {
            return list;
        }
        let mut out = Vec::with_capacity(items.len());
        for mut t in items {
            t = self.reveal(t);
            if self.types.has_projections(t) && !self.types.has_params(t) {
                t = self.normalize(t);
                t = self.reveal(t);
            }
            out.push(t);
        }
        self.types.intern_list(&out)
    }

    /// Normalizes any closed projection in the stated environment of a
    /// closure type reachable within `root` (when `reveal` runs after
    /// `reveal_closures`, e.g. during monomorphization).
    fn normalize_revealed_closure_envs(&mut self, root: TyId) {
        let mut stack = vec![root];
        let mut seen = FxMap::default();
        while let Some(ty) = stack.pop() {
            if seen.insert(ty, ()).is_some() {
                continue;
            }
            match self.types.kind(ty) {
                TyKind::Closure { id, targs, .. } => {
                    let fields = self.types.closure_fields(id, targs);
                    let normalized = self.reveal_and_normalize_list(fields);
                    if normalized != fields {
                        self.types.state_closure_env(id, targs, normalized);
                    }
                    stack.extend_from_slice(self.types.list(normalized));
                }
                TyKind::Adt { targs, .. } | TyKind::Tuple(targs) => {
                    stack.extend_from_slice(self.types.list(targs));
                }
                TyKind::Array { elem, .. }
                | TyKind::ArrayN { elem, .. }
                | TyKind::Slice(elem)
                | TyKind::Pattern { base: elem, .. }
                | TyKind::Reference { referent: elem, .. }
                | TyKind::Pointer { pointee: elem, .. } => stack.push(elem),
                TyKind::Function { params, result, .. } => {
                    stack.extend_from_slice(self.types.list(params));
                    stack.push(result);
                }
                _ => {}
            }
        }
    }

    /// States the hidden type each function's opaque result publishes, as
    /// [`Self::reveal`] states its body's without lifetimes.
    pub fn publish_hidden(&mut self) {
        if self.opaques.regional.is_empty() {
            return;
        }
        for id in 0..self.opaques.decls.len() as u32 {
            let decl = &self.opaques.decls[id as usize];
            if decl.source.0 != NONE && decl.hidden != NONE && !self.types.is_trait_result(id) {
                let revealed = self.reveal_as(decl.app, true).unwrap_or(NONE);
                self.opaques.published.insert(id, revealed);
            }
        }
        let built_in = |id: &u32| {
            let (traits, decl) = (&self.traits, &self.opaques.decls[*id as usize]);
            let mut bounds = decl.refs.iter().filter(|r| !traits.is_equality(r.def));
            !decl.trait_result && bounds.any(|r| !traits.of_def.contains_key(&r.def))
        };
        let owners: Vec<(u32, TyId)> = (self.functions.iter())
            .filter(|f| {
                let owned = self.opaques.owned.get(&f.def);
                owned.is_some_and(|ids| ids.iter().any(built_in))
            })
            .map(|f| (f.def, f.signature))
            .collect();
        for (def, signature) in owners {
            let revealed = self.reveal_as(signature, true).unwrap_or(NONE);
            self.opaques.revealed.insert(def, revealed);
        }
    }

    /// Reveals the signatures of the imported functions with opaque
    /// results, as their crate's templates call them.
    pub fn reveal_imported(&mut self) {
        let imported = |id: &u32| self.opaques.decls[*id as usize].source.0 == NONE;
        let owners: Vec<u32> = (self.opaques.owned.iter())
            .filter(|(_, ids)| (ids.first()).is_some_and(imported))
            .map(|(&def, _)| def)
            .collect();
        for def in owners {
            let ty = self.def_ty[def as usize];
            if ty == NONE {
                continue;
            }
            let revealed = self.reveal(ty);
            self.def_ty[def as usize] = revealed;
            if let Ok(at) = self.def_types.binary_search_by_key(&def, |d| d.0) {
                self.def_types[at].1 = revealed;
            }
        }
    }

    /// `ty` with each opaque application its hidden type (the concrete
    /// phases' reveal), memoized per type.
    pub fn reveal(&mut self, ty: TyId) -> TyId {
        if !self.types.has_opaques(ty) {
            return ty;
        }
        if let Some(&done) = self.revealed.get(&ty) {
            return done;
        }
        let out = self.reveal_as(ty, false).unwrap_or(ty);
        self.normalize_revealed_closure_envs(out);
        self.revealed.insert(ty, out);
        self.opaques.concealing.insert(out, ());
        out
    }

    /// `ty` with each opaque application its hidden type: without
    /// lifetimes, or `regional` under the application's own, then `None`
    /// when one's are not known. A trait method's result is the type of
    /// the impl its `Self` selects, which a default body's is only when
    /// that impl keeps it; what it is may reveal further.
    fn reveal_as(&mut self, ty: TyId, regional: bool) -> Option<TyId> {
        let mut out = ty;
        for _ in 0..REVEAL_DEPTH {
            let opaques = &self.opaques;
            let unknown = std::cell::Cell::new(false);
            let hidden = |types: &mut Types, id: u32, app: TyId, items: &[TyId]| {
                let found = match types.is_trait_result(id) {
                    true => None,
                    false => opaques.applied(types, app, items, regional),
                };
                unknown.set(unknown.get() || found == Some(NONE));
                found.filter(|&t| t != NONE)
            };
            let revealed = self.types.map_opaques(out, &hidden, REVEAL_DEPTH);
            if unknown.get() {
                return None;
            }
            // A projection of the opaque type is its hidden type's
            // (`<impl AsyncFn(u8) as AsyncFnMut<(u8,)>>::CallRefFuture`).
            let revealed = match !regional && self.types.has_projections(revealed) {
                true => self.normalize(revealed),
                false => revealed,
            };
            let selected = self.select_trait_results(revealed, regional)?;
            if selected == out {
                break;
            }
            out = selected;
        }
        Some(out)
    }
}

impl Opaques {
    /// The hidden type of application `app` under its type arguments
    /// `items`, `None` without one; `regional`, under its lifetimes too,
    /// [`NONE`] when the hidden type's are not known.
    pub(super) fn applied(
        &self,
        types: &mut Types,
        app: TyId,
        items: &[TyId],
        regional: bool,
    ) -> Option<TyId> {
        let TyKind::Opaque { id, args, .. } = types.kind(app) else {
            return None;
        };
        let decl = &self.decls[id as usize];
        if decl.hidden == NONE {
            return None;
        }
        let hidden = match regional {
            true => self.hidden_regions(types, id)?,
            false => decl.hidden,
        };
        if hidden == NONE {
            return Some(NONE);
        }
        let regions = match regional {
            true => opaque_regions(types, decl.app, args),
            false => None,
        };
        let s = Subst {
            regions: regions.as_deref(),
            types: items,
        };
        Some(types.subst(hidden, s))
    }

    /// Declaration `id`'s hidden type with its lifetimes over its owner's
    /// `bound(0, k)`: [`NONE`] when they are not known, `None` without a
    /// hidden type.
    pub fn hidden_regions(&self, types: &Types, id: u32) -> Option<TyId> {
        let hidden = self.decls[id as usize].hidden;
        match self.regional.get(&id) {
            _ if hidden == NONE => None,
            Some(&stated) => Some(stated),
            None if holds_regions(types, hidden) => Some(NONE),
            None => Some(hidden),
        }
    }
}

/// The owner lifetimes `bound(0, k)` of opaque identity application
/// `app` under application arguments `args`, by index (`None` when
/// they are the identity's or there are none).
pub(super) fn opaque_regions(types: &Types, app: TyId, args: List) -> Option<Vec<Region>> {
    let TyKind::Opaque { args: identity, .. } = types.kind(app) else {
        return None;
    };
    if args == identity || types.list(args).is_empty() {
        return None;
    }
    let (from, to) = (types.list(identity), types.list(args));
    let count = from
        .iter()
        .filter_map(|&r| Region::from_raw(r).as_bound())
        .filter(|b| b.0 == 0)
        .map(|b| b.1 + 1)
        .max()
        .unwrap_or(0);
    let mut out = vec![Region::STATIC; count as usize];
    for (&f, &t) in from.iter().zip(to) {
        if let Some((0, k)) = Region::from_raw(f).as_bound() {
            out[k as usize] = Region::from_raw(t);
        }
    }
    Some(out)
}

/// Whether erased type `ty` names a lifetime, a closure's environment
/// included.
fn holds_regions(types: &Types, ty: TyId) -> bool {
    use crate::regions::rty;
    let mut closures = Vec::new();
    rty::held_closures(types, ty, &mut closures, &|_| false);
    types.has_regions(ty) || closures.iter().any(|&id| rty::env_regions(types, id) > 0)
}

impl Cx<'_> {
    /// Lowers the `impl Bounds` type `node` of the result of the function
    /// whose signature is lowering ([`Cx::opaque_owner`]): its
    /// declaration (once) and its application.
    pub(super) fn lower_opaque(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        bounds: ListId,
    ) -> TResult<T> {
        let file = lower.file;
        // A parenthesized signature (`Fn() -> impl Debug`) holds none (rustc
        // E0562).
        if lower.sugar.is_some() {
            return Err(self.error(file, node, super::generics::TYPE_KIND));
        }
        // An object's associated type (`dyn Iterator<Item = impl Debug>`) is
        // the owner's as any: its declaration knows nothing of the object's
        // binder, only the use lies within.
        let within = lower.item_depth();
        let (outer, quantifier, canonical) = (
            std::mem::take(&mut lower.outer),
            lower.quantifier.take(),
            lower.canonical,
        );
        let app = self.lower_owned_opaque(lower, node, bounds);
        (lower.outer, lower.quantifier, lower.canonical) = (outer, quantifier, canonical);
        Ok(T::canon(self.out.types.shift(app?, within)))
    }

    /// The application of `impl Bounds` type `node` at its owner's level,
    /// which the first call declares.
    fn lower_owned_opaque(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        bounds: ListId,
    ) -> TResult<TyId> {
        let file = lower.file;
        let key = crate::names::node_key(file, node.index());
        if let Some(&id) = self.out.opaques.at.get(&key) {
            return Ok(self.out.opaques.decls[id as usize].app);
        }
        // A type alias's `impl Trait` is its defining function's
        // ([`super::tait`]), over the alias's lifetimes only.
        let alias = (lower.mode == super::elab::Mode::Alias)
            .then_some(self.out.objects.alias)
            .flatten();
        let owner = match alias {
            Some(alias) => self.tait_owner(alias),
            None => self.opaque_owner,
        };
        let position = match alias {
            Some(alias) => {
                lower.frame_depth() <= 1
                    && self.params_of(alias).is_empty()
                    && self.params_of(owner).is_empty()
            }
            None => lower.in_output() && lower.frame_depth() == 1,
        };
        if owner == NONE || !position {
            return Err(self.error(file, node, super::generics::TYPE_KIND));
        }
        let ast = &self.k.files[file as usize].ast;
        if let Some(nested) = crate::names::apit::nested_impl(ast, bounds) {
            return Err(self.error(file, nested, super::generics::TYPE_KIND));
        }
        let mut regions = lower.capture_regions();
        let bounds: Vec<u32> = self.k.files[file as usize].ast.list(bounds).to_vec();
        let ast = &self.k.files[file as usize].ast;
        let capture = bounds
            .iter()
            .map(|&raw| NodeId::from_index(raw))
            .find(|&b| matches!(ast.node(b).kind, Kind::PreciseCapture(_)));
        // A precise capture list keeps the lifetimes it names; its errors
        // follow the bounds' own ([`Cx::precise_captures`]).
        let precise = capture.map(|c| self.precise_captures(lower, owner, c));
        if let Some(Ok(kept)) = &precise {
            regions.retain(|r| kept.contains(r));
        }
        // Before edition 2024 a result outside a trait or trait impl captures
        // only the lifetimes its bounds name (rustc's
        // `opaque_captures_all_in_scope_lifetimes` by the opaque's span
        // edition): a trial declaration over every lifetime finds them. It is
        // the declaration when they are all named; otherwise it and its
        // interned types are withdrawn.
        let member = self.out.traits.member_of.contains_key(&owner)
            || self.out.traits.impl_member.contains_key(&owner);
        let lo = self.k.files[file as usize].ast.node(node).span.lo;
        if capture.is_none() && !member && !self.edition_at(file, lo).at_least_2024() {
            let mark = self.out.types.mark();
            let id =
                self.declare_opaque(lower, (node, key, owner), &regions, &bounds, (None, None))?;
            let named = self.bound_lifetimes(id);
            if regions.iter().all(|r| named.contains(r)) {
                return Ok(self.out.opaques.decls[id as usize].app);
            }
            self.withdraw_opaques(id);
            self.out.types.rollback_grown(mark);
            regions.retain(|r| named.contains(r));
        }
        let id = self.declare_opaque(
            lower,
            (node, key, owner),
            &regions,
            &bounds,
            (capture, precise),
        )?;
        Ok(self.out.opaques.decls[id as usize].app)
    }

    /// Declares opaque type `node` (`key`) of `owner`'s result over the
    /// captured `regions` and records its bounds; a failed declaration
    /// is withdrawn.
    pub(super) fn declare_opaque(
        &mut self,
        lower: &mut Lower<'_>,
        (node, key, owner): (NodeId, u64, u32),
        regions: &[Region],
        bounds: &[u32],
        (capture, precise): (Option<NodeId>, Option<TResult<Vec<Region>>>),
    ) -> TResult<u32> {
        let file = lower.file;
        let mut regions = regions.to_vec();
        // The application lists them by binder index (the reference's
        // order: `fn f<'a, 'b>(_: &u8, _: &'b u8)` captures 0, 1, 2).
        regions.sort_unstable_by_key(|r| r.as_bound());
        let raws: Vec<u32> = regions.iter().map(|r| r.raw()).collect();
        let args = self.out.types.intern_list(&raws);
        let targs = self.identity_targs(owner);
        let id = self.out.opaques.decls.len() as u32;
        // A member's application prints its own parameters first, then
        // its owner's (a trait's `Self` last; the reference's order); a
        // trait's is a trait result before it is interned.
        let parent = self.member_parent_params(owner);
        if parent > 0 {
            let rotate = self.out.traits.member_of.contains_key(&owner);
            self.out.types.opaque_order.insert(id, (parent, rotate));
        }
        let app = self.out.types.intern(TyKind::Opaque { id, args, targs });
        self.out.opaques.decls.push(Opaque {
            source: (file, node.index()),
            app,
            refs: Vec::new(),
            outlives: Vec::new(),
            hidden: NONE,
            bound_hidden: NONE,
            view_hidden: NONE,
            owner,
            trait_result: self.out.traits.member_of.contains_key(&owner),
            bounds: Vec::new(),
            foralls: Vec::new(),
            quantified: Vec::new(),
            elaborated: Vec::new(),
            const_traits: Vec::new(),
        });
        self.out.opaques.at.insert(key, id);
        self.out.opaques.owned.entry(owner).or_default().push(id);
        if self.out.records.opaque_bits.len() <= id as usize {
            self.out.records.opaque_bits.resize(id as usize + 1, 0);
        }
        let mut done = Ok(());
        for &raw in bounds {
            if done.is_ok() && Some(NodeId::from_index(raw)) != capture {
                done = self.opaque_bound(lower, id, NodeId::from_index(raw));
            }
        }
        if let (Ok(()), Some(precise)) = (&done, precise) {
            done = precise.and_then(|_| self.excluded_captures(file, node, id, &regions));
        }
        // A failed declaration is withdrawn: the semantic view's signature
        // probe ([`Cx::intern_signature_types`]) ignores the error, and
        // the signature's own lowering must meet it again.
        if let Err(error) = done {
            self.withdraw_opaques(id);
            return Err(error);
        }
        Ok(id)
    }

    /// Withdraws opaque declarations `from..` (one and any its bounds
    /// declared), and their bounds' equalities from the equated counts
    /// ([`super::traits::Traits::equated`]; each counted once as pushed).
    fn withdraw_opaques(&mut self, from: u32) {
        let opaques = &mut self.out.opaques;
        let traits = &mut self.out.traits;
        for decl in opaques.decls.drain(from as usize..) {
            for r in &decl.refs {
                if traits.assoc_of.contains_key(&r.def)
                    && let Some(count) = traits.equated.get_mut(&r.def)
                {
                    *count = count.saturating_sub(1);
                }
            }
            opaques
                .at
                .remove(&crate::names::node_key(decl.source.0, decl.source.1));
            if let Some(owned) = opaques.owned.get_mut(&decl.owner) {
                owned.retain(|&o| o < from);
                if owned.is_empty() {
                    opaques.owned.remove(&decl.owner);
                }
            }
        }
        if let Some(bits) = self.out.records.opaque_bits.get_mut(from as usize..) {
            bits.fill(0);
        }
    }

    /// The lifetimes precise capture list `capture` of an `impl` type in
    /// `owner`'s result names (rustc's `use<..>`, edition 2024), checking
    /// in list order: an anonymous input parameter cannot be named, so
    /// any is an error at the list; lifetimes precede the type and const
    /// parameters; a lifetime is a parameter (`'_` the elided output one)
    /// and a type or const name one of `owner`'s parameters, each once;
    /// then every type and const parameter is captured.
    fn precise_captures(
        &mut self,
        lower: &mut Lower<'_>,
        owner: u32,
        capture: NodeId,
    ) -> TResult<Vec<Region>> {
        let file = lower.file;
        let params: Vec<super::generics::ParamDecl> = self.params_of(owner).to_vec();
        if params.iter().any(|p| self.is_synthetic(p)) {
            return Err(self.error(file, capture, ANONYMOUS_CAPTURE));
        }
        let Kind::PreciseCapture(names) = self.k.files[file as usize].ast.node(capture).kind else {
            unreachable!("a precise capture list");
        };
        let names_list = names;
        let names: Vec<u32> = self.k.files[file as usize].ast.list(names).to_vec();
        let mut regions: Vec<Region> = Vec::new();
        let mut seen = vec![false; params.len()];
        let mut typed = false;
        for raw in names {
            let name = NodeId::from_index(raw);
            if self.is_lifetime(file, name) {
                if typed {
                    return Err(self.error(file, name, CAPTURE_ORDER));
                }
                let text = &self.k.files[file as usize].text[self.span(file, name).range()];
                if text == "'static" {
                    return Err(self.error(file, name, STATIC_CAPTURE));
                }
                let region = self.region(lower, name, Some(name))?;
                if regions.contains(&region) {
                    return Err(self.error(file, name, REPEATED_CAPTURE));
                }
                regions.push(region);
                continue;
            }
            typed = true;
            let def = self
                .reference(file, name, crate::names::Ns::Type)
                .or_else(|| self.reference(file, name, crate::names::Ns::Value));
            let Some(at) = def.and_then(|def| params.iter().position(|p| p.def == def)) else {
                return Err(self.error(file, name, NON_PARAMETER));
            };
            if std::mem::replace(&mut seen[at], true) {
                return Err(self.error(file, name, REPEATED_CAPTURE));
            }
        }
        if seen.contains(&false) {
            return Err(self.error(file, capture, OMITTED_CAPTURE));
        }
        // A trait result captures every trait lifetime (rustc E0801's
        // RPITIT rule: `use<..>` must list the trait's lifetimes).
        if let Some(&t) = self.out.traits.member_of.get(&owner) {
            let trait_def = self.out.traits.decls[t as usize].def;
            let (trait_file, _, item) = self.item_of(trait_def);
            let lifetimes = self.declared_lifetimes(trait_file, &item);
            let names: Vec<u32> = self.k.files[file as usize].ast.list(names_list).to_vec();
            let named = |cx: &Self, def: u32| {
                names.iter().any(|&raw| {
                    let name = NodeId::from_index(raw);
                    cx.is_lifetime(file, name)
                        && cx.reference(file, name, crate::names::Ns::Lifetime) == Some(def)
                })
            };
            if lifetimes.iter().any(|&(def, _)| !named(self, def)) {
                return Err(self.error(file, capture, TRAIT_LIFETIME_CAPTURE));
            }
        }
        Ok(regions)
    }

    /// Rejects a bound of opaque declaration `id` (`impl` type `node`)
    /// that names one of its owner's lifetimes outside `captured`.
    fn excluded_captures(
        &self,
        file: u32,
        node: NodeId,
        id: u32,
        captured: &[Region],
    ) -> TResult<()> {
        match self
            .bound_lifetimes(id)
            .iter()
            .any(|r| !captured.contains(r))
        {
            true => Err(self.error(file, node, EXCLUDED_CAPTURE)),
            false => Ok(()),
        }
    }

    /// The owner's lifetimes the lifetime and trait bounds of opaque
    /// declaration `id` name (the trait refs' arguments after `Self`), as
    /// owner-level bound regions, deduplicated.
    fn bound_lifetimes(&self, id: u32) -> Vec<Region> {
        let decl = &self.out.opaques.decls[id as usize];
        let types = &self.out.types;
        let mut named: Vec<Region> = Vec::new();
        let mut name = |r: Region, depth: u32| {
            if let Some((d, i)) = r.as_bound()
                && d == depth
                && !named.contains(&Region::bound(0, i))
            {
                named.push(Region::bound(0, i));
            }
        };
        let mut stack: Vec<(TyId, u32)> = Vec::new();
        decl.outlives.iter().for_each(|&r| name(r, 0));
        for r in &decl.refs {
            types
                .list(r.args)
                .iter()
                .for_each(|&raw| name(Region::from_raw(raw), 0));
            stack.extend(types.list(r.targs).iter().skip(1).map(|&t| (t, 0)));
        }
        while let Some((ty, depth)) = stack.pop() {
            if !types.has_regions(ty) {
                continue;
            }
            let (args, items, inner) = match types.kind(ty) {
                TyKind::Reference {
                    region, referent, ..
                } => {
                    name(region, depth);
                    stack.push((referent, depth));
                    continue;
                }
                TyKind::Function { params, result, .. } => {
                    stack.extend(types.list(params).iter().map(|&t| (t, depth + 1)));
                    stack.push((result, depth + 1));
                    continue;
                }
                TyKind::Tuple(items) => (super::ty::List::EMPTY, items, None),
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                    (super::ty::List::EMPTY, super::ty::List::EMPTY, Some(elem))
                }
                TyKind::Pointer { pointee, .. } => (
                    super::ty::List::EMPTY,
                    super::ty::List::EMPTY,
                    Some(pointee),
                ),
                TyKind::FnItem { args, targs, .. }
                | TyKind::Adt { args, targs, .. }
                | TyKind::Projection { args, targs, .. }
                | TyKind::Opaque { args, targs, .. } => (args, targs, None),
                _ => continue,
            };
            types
                .list(args)
                .iter()
                .for_each(|&raw| name(Region::from_raw(raw), depth));
            stack.extend(types.list(items).iter().map(|&t| (t, depth)));
            stack.extend(inner.map(|t| (t, depth)));
        }
        named
    }

    /// Records bound `bound` of opaque declaration `id`.
    fn opaque_bound(&mut self, lower: &mut Lower<'_>, id: u32, bound: NodeId) -> TResult<()> {
        let file = lower.file;
        let Kind::Bound { value, maybe, .. } = self.k.files[file as usize].ast.node(bound).kind
        else {
            return Err(self.error(file, bound, UNSUPPORTED));
        };
        if maybe {
            return Err(self.error(file, bound, RELAXED));
        }
        // A callable bound's binder is its signature's.
        if let Some(kind) = self.callable_trait_of(file, bound) {
            return self.opaque_callable_bound(lower, id, bound, kind);
        }
        // A `for<..>` binder scopes the bound ([`super::quantified`]); the
        // semantic views lower it canonically.
        let own = self.bound_binder(file, bound)?;
        let named = own.as_ref().map(|o| o.len() as u32);
        let saved = (lower.quantifier.take(), lower.canonical);
        let outer = self.open_quantifier(own);
        if self.quantifier.is_some() {
            self.quantify(lower);
        }
        // A source callable bound's elided input lifetimes join the
        // binder ([`super::callsugar`]).
        let sugar = self
            .user_trait_of(file, bound)
            .and_then(|t| self.callable_sugar(file, value, t));
        let state = sugar.map(|_| self.sugar_state(lower));
        let saved_sugar = std::mem::replace(&mut lower.sugar, state);
        let before = (
            self.out.opaques.decls[id as usize].bounds.len(),
            self.out.opaques.decls[id as usize].refs.len(),
        );
        let done = self.opaque_bound_in(lower, id, bound, value);
        let late = std::mem::replace(&mut lower.sugar, saved_sugar).map_or(0, |s| s.count);
        let count = match (named, late) {
            (None, 0) => None,
            (named, late) => Some(named.unwrap_or(0) + late),
        };
        self.close_quantifier(outer);
        (lower.quantifier, lower.canonical) = saved;
        let decl = &mut self.out.opaques.decls[id as usize];
        let added = decl.bounds.len() - before.0;
        decl.foralls.extend(std::iter::repeat_n(count, added));
        if let Some(count) = count
            && added > 0
        {
            decl.quantified
                .push((count, before.1 as u32, decl.refs.len() as u32));
        }
        done
    }

    /// [`Cx::opaque_bound`] under its binder.
    fn opaque_bound_in(
        &mut self,
        lower: &mut Lower<'_>,
        id: u32,
        bound: NodeId,
        value: NodeId,
    ) -> TResult<()> {
        let file = lower.file;
        let app = self.out.opaques.decls[id as usize].app;
        // Under a canonical binder the subject sits one binder further in.
        let subject = self.canonical_subject(app);
        use super::semantic::Bound;
        if self.is_lifetime(file, value) {
            let region = self.region(lower, value, Some(value))?;
            let decl = &mut self.out.opaques.decls[id as usize];
            decl.outlives.push(region);
            decl.bounds.push((app, Bound::Outlives(region)));
            return Ok(());
        }
        let builtin = match self.builtin_bound(file, bound)? {
            Some(super::generics::Builtin::Copy) => {
                self.out.records.opaque_bits[id as usize] |= super::adt::COPY | super::adt::CLONE;
                Some(Bound::Copy)
            }
            Some(super::generics::Builtin::Clone) => {
                self.out.records.opaque_bits[id as usize] |= super::adt::CLONE;
                Some(Bound::Clone)
            }
            Some(super::generics::Builtin::Sized) => Some(Bound::Sized),
            None => None,
        };
        if let Some(b) = builtin {
            self.out.opaques.decls[id as usize]
                .bounds
                .push((subject, b));
            return Ok(());
        }
        let Some(trait_def) = self.user_trait_of(file, bound) else {
            return Err(self.error(file, bound, UNSUPPORTED));
        };
        if self.is_trait_alias(trait_def) {
            return Err(self.error(file, value, super::traitalias::OPAQUE_ALIAS));
        }
        if let Kind::Bound { constness, .. } = self.k.files[file as usize].ast.node(bound).kind
            && constness != crate::syntax::BOUND_PLAIN
        {
            self.out.opaques.decls[id as usize]
                .const_traits
                .push(trait_def);
        }
        self.out.records.opaque_bits[id as usize] |=
            self.builtin_implied(trait_def) & (super::adt::COPY | super::adt::CLONE);
        let tref = self.trait_ref(lower, value, trait_def, T::canon(subject))?;
        let sugar = self.callable_sugar(file, value, trait_def).zip(lower.sugar);
        let opened = self.open_sugar_binder(lower.sugar);
        let done = self.opaque_bound_rows(lower, id, (bound, value), (subject, tref), sugar);
        if let Some(outer) = opened {
            self.close_quantifier(outer);
        }
        done
    }

    /// [`Cx::opaque_bound_in`]'s predicates for bound application `tref`
    /// (`subject` its `Self`) and their rows; `sugar` a source callable
    /// bound's parenthesized segment (its output equality).
    fn opaque_bound_rows(
        &mut self,
        lower: &mut Lower<'_>,
        id: u32,
        (bound, value): (NodeId, NodeId),
        (subject, tref): (TyId, TraitRef),
        sugar: Option<(NodeId, super::callsugar::Sugar)>,
    ) -> TResult<()> {
        use super::semantic::Bound;
        let file = lower.file;
        let app = self.out.opaques.decls[id as usize].app;
        // The bound and its equalities as a scratch predicate range of
        // their own: they are the declaration's, never its owner's.
        let lifetimes = lower.frame_lifetimes();
        self.open_preds();
        let env = self.env_ref(tref);
        self.out.traits.push_pred(TraitPred {
            tref: env,
            file,
            node: bound.index(),
        });
        self.note_quantified(file, bound.index());
        let carried = std::mem::replace(&mut self.carried_elision, lower.carried_elision());
        let mut pushed = self.push_constraints(file, &lifetimes, value, tref);
        if let (Ok(()), Some((segment, sugar))) = (&pushed, sugar) {
            pushed = self.push_sugar_output(file, &lifetimes, segment, tref, sugar);
        }
        self.carried_elision = carried;
        let range = self.close_preds();
        pushed?;
        let preds: Vec<TraitPred> = (range.0..range.1)
            .map(|i| self.out.traits.preds[i as usize])
            .collect();
        self.drop_preds(range);
        let refs: Vec<TraitRef> = preds.iter().map(|p| p.tref).collect();
        // An equality's row names its projection (interned with the
        // bound); a canonical binder's rows are its canonical forms.
        for (k, p) in preds.iter().enumerate() {
            let canon = self
                .out
                .quantified_canon
                .get(&crate::names::node_key(p.file, p.node))
                .copied();
            let row = match (self.out.traits.assoc_of.contains_key(&p.tref.def), canon) {
                (true, Some(row)) if self.canonical_quantifier => row,
                (true, _) => {
                    let (proj, value) = self.equality_parts(p.tref);
                    (proj, Bound::Equal(value))
                }
                (false, _) if k == 0 => (subject, Bound::Trait(tref)),
                (false, _) => (app, Bound::Trait(p.tref)),
            };
            self.out.opaques.decls[id as usize].bounds.push(row);
        }
        self.out.opaques.decls[id as usize].refs.extend(refs);
        Ok(())
    }

    /// The number of type and const parameters member function `def`
    /// takes from its owner (a trait's, `Self` first, or an impl's).
    pub(super) fn member_parent_params(&self, def: u32) -> u32 {
        let owner = match (
            self.out.traits.member_of.get(&def),
            self.out.traits.impl_member.get(&def),
        ) {
            (Some(&t), _) => self.out.traits.decls[t as usize].def,
            (_, Some(&i)) => self.out.traits.impls[i as usize].self_def,
            _ => match self.out.inherent.members.get(&def) {
                Some(&s) => s,
                None => return 0,
            },
        };
        self.params_of(owner).len() as u32
    }

    /// The opaque applications of `ty` that `def` defines.
    pub(super) fn owned_opaques(&self, def: u32) -> Vec<u32> {
        self.out
            .opaques
            .owned
            .get(&def)
            .cloned()
            .unwrap_or_default()
    }

    /// `signature` with its result's opaque applications that `def`
    /// defines replaced by their hidden types (the defining body's view).
    pub(super) fn defining_signature(&mut self, def: u32, signature: TyId) -> TyId {
        let owned = self.owned_opaques(def);
        if owned.is_empty() {
            return signature;
        }
        let decls = &self.out.opaques.decls;
        let hidden = |id: u32| match owned.contains(&id) {
            true => decls[id as usize].bound_hidden,
            false => NONE,
        };
        // The owner's own parameters stay themselves.
        self.out.types.reveal_with(signature, &hidden, 1)
    }
}

impl Body<'_, '_> {
    /// The semantic view of defining body `def` whose opaque results
    /// capture lifetimes: its universal aliases from its start, at its
    /// root, and each such result's application under them (`fn f(x:
    /// &u8) -> impl V { x }` interns `opaque<'1>` with `'1` its alias
    /// before the body's own regions; `impl V + use<>` and `impl Sized`
    /// over no lifetimes create none).
    pub(super) fn opaque_aliases(&mut self, def: u32) {
        if !self.cx.semantics {
            return;
        }
        let types = &self.cx.out.types;
        let decls = &self.cx.out.opaques.decls;
        let apps: Vec<TyId> = self
            .cx
            .owned_opaques(def)
            .iter()
            .map(|&id| decls[id as usize].app)
            .filter(|&app| matches!(types.kind(app), TyKind::Opaque { args, .. } if !types.list(args).is_empty()))
            .collect();
        if apps.is_empty() {
            return;
        }
        let root = self.root;
        self.ensure_aliases(root);
        let aliases = self.aliases.clone();
        for app in apps {
            self.cx.out.types.substitute(app, &aliases);
        }
    }

    /// The expected result of `def`'s body: `result` with each opaque
    /// application `def` defines replaced by a fresh variable, and those
    /// variables by declaration, with the types nested in an opened one's
    /// bounds ([`Typed::nested_opaques`]). `None` when `result` names none.
    pub(super) fn open_opaques(&mut self, def: u32, result: TyId) -> TResult<Option<OpenedResult>> {
        let owned = self.cx.owned_opaques(def);
        if owned.is_empty() || !self.cx.out.types.has_opaques(result) {
            return Ok(None);
        }
        let mut vars = Vec::new();
        let opened = self.open_in(result, &mut vars)?;
        let mut next = 0;
        while let Some(&(id, _)) = vars.get(next) {
            next += 1;
            for nested in self.cx.out.nested_opaques(id) {
                let app = self.cx.out.opaques.decls[nested as usize].app;
                self.open_in(app, &mut vars)?;
            }
        }
        Ok(Some((opened, vars)))
    }

    fn open_in(&mut self, ty: TyId, vars: &mut Vec<(u32, T)>) -> TResult<T> {
        if !self.cx.out.types.has_opaques(ty) {
            return Ok(T::canon(ty));
        }
        match self.cx.out.types.kind(ty) {
            TyKind::Opaque { id, .. } => {
                if let Some(&(_, v)) = vars.iter().find(|(i, _)| *i == id) {
                    return Ok(v);
                }
                let v = self.inf.new_var(super::infer::VarKind::General);
                vars.push((id, v));
                let app = self.cx.out.opaques.decls[id as usize].app;
                let TyKind::Opaque {
                    targs: identity, ..
                } = self.cx.out.types.kind(app)
                else {
                    unreachable!("an opaque declaration's application");
                };
                self.inf.defining.push((id, v, identity));
                Ok(v)
            }
            TyKind::Tuple(items) => {
                let items: Vec<TyId> = self.cx.out.types.list(items).to_vec();
                let mut out = Vec::with_capacity(items.len());
                for t in items {
                    out.push(self.open_in(t, vars)?);
                }
                Ok(self.inf.tuple(&out))
            }
            // A type alias's opaque types in an aggregate's arguments
            // (std's `SplitPaths<'a>`, [`super::tait`]).
            TyKind::Adt { def, args, targs } => {
                let items: Vec<TyId> = self.cx.out.types.list(targs).to_vec();
                let mut out = Vec::with_capacity(items.len());
                for t in items {
                    out.push(self.open_in(t, vars)?);
                }
                Ok(self.inf.adt(def, args, &out))
            }
            // Behind a reference, pointer or slice (std's `fn as_mut_buf(
            // &mut self) -> &mut BufReader<impl Read>`).
            TyKind::Reference {
                mutable,
                region,
                referent,
            } => {
                let referent = self.open_in(referent, vars)?;
                Ok(self
                    .inf
                    .shape(super::infer::Shape::Reference(mutable, region, referent)))
            }
            TyKind::Pointer { mutable, pointee } => {
                let pointee = self.open_in(pointee, vars)?;
                Ok(self
                    .inf
                    .shape(super::infer::Shape::Pointer(mutable, pointee)))
            }
            TyKind::Slice(elem) => {
                let elem = self.open_in(elem, vars)?;
                Ok(self.inf.shape(super::infer::Shape::Slice(elem)))
            }
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => {
                let len = u64::from(len_lo) | u64::from(len_hi) << 32;
                let elem = self.open_in(elem, vars)?;
                Ok(self.inf.shape(super::infer::Shape::Array(elem, len)))
            }
            TyKind::ArrayN { elem, len } => {
                let elem = self.open_in(elem, vars)?;
                let shape = super::infer::Shape::ArrayN(elem, T::canon(len));
                Ok(self.inf.shape(shape))
            }
            // What an object's associated types equal (`dyn Iterator<Item =
            // impl Debug>`).
            TyKind::Dynamic {
                shape,
                args,
                targs,
                region,
            } => {
                let items: Vec<TyId> = self.cx.out.types.list(targs).to_vec();
                let mut out = Vec::with_capacity(items.len());
                for t in items {
                    out.push(self.open_in(t, vars)?);
                }
                Ok(self.inf.dynamic((shape, args, region), &out))
            }
            _ => {
                let (file, node) = (self.file, self.root);
                Err(self.cx.error(file, node, UNSUPPORTED))
            }
        }
    }

    /// The result `result` of a call in a defining body: the hidden
    /// variable of each of the body's opaque results it applies to the
    /// body's own arguments (the callee item's type keeps the
    /// application).
    pub(super) fn defining_result(&mut self, result: T, node: NodeId) -> T {
        if self.inf.defining.is_empty() {
            return result;
        }
        match result.as_canon() {
            // The body's own identity application is a use of its hidden
            // variable, equated with it once the body is typed.
            Some(r)
                if let TyKind::Opaque { id, targs, .. } = self.cx.out.types.kind(r)
                    && let Some(&(_, hidden, _)) =
                        self.inf.defining.iter().find(|d| d.0 == id && d.2 == targs) =>
            {
                let var = self.inf.new_var(super::infer::VarKind::General);
                self.defining_uses.push((var, hidden, node, T::canon(r)));
                if self.cx.semantics
                    && matches!(self.cx.out.types.kind(r), TyKind::Opaque { args, .. } if args != super::ty::List::EMPTY)
                {
                    self.sem.defining_apps.push((var, r));
                }
                var
            }
            Some(r) if self.cx.out.types.has_opaques(r) => {
                self.inf.instantiate(&mut self.cx.out.types, r, &[])
            }
            Some(_) => result,
            // One over pending arguments settles as the body's.
            None => match self.inf.opaque_entry(result).cloned() {
                Some((_, id, args, targs, _)) => {
                    match self.inf.opaques.iter().rposition(|o| o.0 == result) {
                        Some(at) => self.inf.opaques[at].4 = false,
                        None => {
                            self.inf.parked.entry(result.0).and_modify(|e| e.4 = false);
                            self.inf.released.push(result.0);
                        }
                    }
                    let var = self.inf.new_var(super::infer::VarKind::General);
                    self.inf.push_opaque((var, id, args, targs, true));
                    // A use once its arguments prove the identity.
                    self.pending_uses.push((var, node));
                    var
                }
                None => result,
            },
        }
    }

    /// The semantic view's join of a later branch `b` that is a recursive
    /// call over other lifetimes (`tb` its result variable) with an
    /// earlier branch of known type `ta`: the call's application is the
    /// hidden type there, its lifetimes equal to the identity's universal
    /// aliases (recorded twice), and it takes `ta` before the branches
    /// join (`recursive-results/ref`: `if n == 0 { x } else { f(n - 1, x)
    /// }` records `'2 = '1` twice, joins both `&'a u8` branches at a
    /// fresh region at the `if` and makes the hidden type `&'a u8`).
    pub(super) fn defining_branch(&mut self, b: NodeId, ta: T, tb: T) -> TResult<()> {
        if self.sem.defining_apps.is_empty()
            || !matches!(self.view(tb), super::infer::View::Var(_))
            || self.resolve(ta).is_none()
        {
            return Ok(());
        }
        let tb = self.inf.shallow(tb);
        let Some(&(var, app)) = self
            .sem
            .defining_apps
            .iter()
            .find(|u| self.inf.shallow(u.0) == tb)
        else {
            return Ok(());
        };
        let Some(&(_, hidden, ..)) = self.defining_uses.iter().find(|u| u.0 == var) else {
            return Ok(());
        };
        let TyKind::Opaque { id, args, .. } = self.cx.out.types.kind(app) else {
            return Ok(());
        };
        let root = self.root;
        self.ensure_aliases(root);
        let aliases = self.aliases.clone();
        let identity = self
            .cx
            .out
            .types
            .substitute(self.cx.out.opaques.decls[id as usize].app, &aliases);
        let TyKind::Opaque { args: own, .. } = self.cx.out.types.kind(identity) else {
            return Ok(());
        };
        let pairs: Vec<(u32, u32)> = self
            .cx
            .out
            .types
            .list(args)
            .iter()
            .copied()
            .zip(self.cx.out.types.list(own).iter().copied())
            .collect();
        for _ in 0..2 {
            self.sem.defining_rows.extend_from_slice(&pairs);
        }
        if self.inf.unify(tb, hidden, &self.cx.out.types).is_err()
            || self.inf.unify(tb, ta, &self.cx.out.types).is_err()
        {
            return Err(self.error(b, super::INCOMPATIBLE));
        }
        Ok(())
    }

    /// Records the equalities of [`Body::defining_branch`]'s recursive
    /// uses, after the defining body's opaque bound proofs (integration
    /// `recursive-results/reference`: `'1 = '5` of `&'1 u8: Value`,
    /// then the aliases' own, then `'2 = '1` twice).
    pub(super) fn defining_rows(&mut self) {
        if self.sem.defining_rows.is_empty() {
            return;
        }
        if self.lazy_aliases {
            self.alias_equalities();
            self.lazy_aliases = false;
        }
        let body = (self.file, self.root.index());
        for (left, right) in std::mem::take(&mut self.sem.defining_rows) {
            self.push_region(super::RegionRecord::Equal { body, left, right });
        }
    }

    /// Settles each call of the defining body's own item (rustc: inside
    /// its defining body the call's type is the opaque type itself): a
    /// use the body decided equals the hidden variable, a mismatch blamed
    /// at the call (`(f(n - 1),)` beside `(1u8,)`); an undecided one is
    /// the rigid opaque application (`(f(),)` names itself: infinite
    /// storage). A hidden variable still unknown, the uses merely being
    /// it, is `()` (rustc's fallback: `fn f() -> impl Copy { f() }`).
    pub(super) fn settle_defining_uses(&mut self, vars: &[(u32, T)]) -> TResult<()> {
        if self.defining_uses.is_empty() && self.pending_uses.is_empty() {
            return Ok(());
        }
        self.process_goals()?;
        self.pending_uses.clear();
        let uses = std::mem::take(&mut self.defining_uses);
        let open = |this: &mut Self, t: T| match this.view(t) {
            super::infer::View::Var(v) => {
                matches!(this.inf.var_kind(v), super::infer::VarKind::General).then_some(v)
            }
            _ => None,
        };
        for &(id, hidden) in vars {
            let app = T::canon(self.cx.out.opaques.decls[id as usize].app);
            for &(var, _, node, _) in uses.iter().filter(|u| u.1 == hidden) {
                let (v, h) = (open(self, var), open(self, hidden));
                if v.is_some() && v == h {
                    continue;
                }
                // A method its bounds gave the use made it the application
                // already (`let mut i = f(n - 1); i.next();`).
                if self.resolve(var).is_some_and(|t| self.applies(t, id)) {
                    continue;
                }
                let target = if v.is_some() { app } else { hidden };
                if self.inf.unify(var, target, &self.cx.out.types).is_err() {
                    return Err(self.error(node, super::INCOMPATIBLE));
                }
            }
            if open(self, hidden).is_some() && uses.iter().any(|u| u.1 == hidden) {
                let _ = self
                    .inf
                    .unify(hidden, T::canon(super::ty::UNIT), &self.cx.out.types);
            }
        }
        Ok(())
    }

    /// Method receiver `recv`, or the opaque application it is as an
    /// undecided use of the defining body's own item: its methods are its
    /// bounds', as rustc keeps the type opaque there (`let mut i = f(n -
    /// 1); i.next();` in `f() -> impl Iterator`).
    pub(super) fn defining_receiver(&mut self, recv: T) -> T {
        if self.defining_uses.is_empty() {
            return recv;
        }
        let at = self.inf.shallow(recv);
        let uses: Vec<(T, T)> = self.defining_uses.iter().map(|u| (u.0, u.3)).collect();
        for (var, app) in uses {
            if self.inf.shallow(var) == at {
                let _ = self.inf.unify(var, app, &self.cx.out.types);
                return app;
            }
        }
        recv
    }

    /// Whether `ty` is an application of opaque declaration `id`.
    fn applies(&self, ty: TyId, id: u32) -> bool {
        matches!(self.cx.out.types.kind(ty), TyKind::Opaque { id: of, .. } if of == id)
    }

    /// Meets the bounds of each opened opaque declaration whose hidden type
    /// still holds an undecided variable, before the numeric defaults: `gen
    /// { yield 5 }` and `once(5)` of `impl Iterator<Item = u16>` give `u16`
    /// (`generator-item-context`), and a closure's literal the type a
    /// bound's input gives its result (`callback-inputs/opaque-nested`), as
    /// rustc selects any obligation it can. Returns those declarations and
    /// which of their bounds were met. The course defaults a literal behind
    /// a reference before a bound without inputs decides it
    /// (`local-reference`: `let x = 7; &x` is `&i32`, not the one impl's
    /// `&u8`).
    pub(super) fn meet_opaque_bounds(&mut self, vars: &[(u32, T)]) -> TResult<Vec<(u32, Met)>> {
        let mut met = Vec::new();
        for &(id, hidden) in vars {
            if !self.inf.holds_unbound(hidden, &self.cx.out.types) && !self.undecided_closure() {
                continue;
            }
            let how = match self.view(hidden) {
                View::Reference(..) => Met::Inputs,
                _ => Met::Every,
            };
            let decl = &self.cx.out.opaques.decls[id as usize];
            let refs = decl.refs.iter().enumerate().filter(|&(at, r)| {
                let within = |&(_, from, to): &(_, u32, u32)| (from..to).contains(&(at as u32));
                how.covers(&self.cx.out, r) && !decl.quantified.iter().any(within)
            });
            let refs: Vec<TraitRef> = refs.map(|(_, r)| *r).collect();
            let node = decl.source.1;
            if refs.is_empty() {
                continue;
            }
            self.opaque_nodes.insert(node, ());
            self.push_goals(NodeId::from_index(node), &refs, &[]);
            met.push((id, how));
        }
        if !met.is_empty() {
            self.process_goals()?;
        }
        // The semantic view proves the trait bounds that decided a type
        // again at the end, as any known hidden type's.
        if self.cx.semantics {
            for (id, how) in &mut met {
                let hidden = vars.iter().find(|v| v.0 == *id).map(|v| v.1);
                if hidden.is_some_and(|h| !self.inf.holds_unbound(h, &self.cx.out.types)) {
                    *how = Met::Equalities;
                }
            }
        }
        Ok(met)
    }

    /// Owes the bounds of each opened opaque declaration on its hidden
    /// variable once the body is typed: its trait bounds and equalities
    /// as goals over its application, which is the hidden variable there
    /// ([`super::infer::Infer::defining`]), so an integer literal's
    /// default decides them as it does any goal (`fn f() -> impl Copy {
    /// 1 }`); its Copy/Clone bits once the body is finished
    /// ([`Body::record_hidden`]).
    /// Those of the declarations `met` that were met before are not owed.
    pub(super) fn owe_opaque_bounds(
        &mut self,
        vars: &[(u32, T)],
        met: &[(u32, Met)],
    ) -> TResult<()> {
        for &(id, hidden) in vars {
            let decl = &self.cx.out.opaques.decls[id as usize];
            let (mut refs, node) = (decl.refs.clone(), decl.source.1);
            // The semantic views prove a quantified bound as a retained
            // proof instead ([`Body::quantified_opaque_proofs`]).
            if self.cx.semantics {
                for &(_, from, to) in decl.quantified.iter().rev() {
                    refs.drain(from as usize..to as usize);
                }
            }
            if let Some(&(_, how)) = met.iter().find(|m| m.0 == id) {
                // (A quantified bound is owed still; the semantic views'
                // are drained above.)
                let quantified = match self.cx.semantics {
                    true => &[][..],
                    false => &self.cx.out.opaques.decls[id as usize].quantified[..],
                };
                let mut at = 0;
                refs.retain(|r| {
                    at += 1;
                    quantified.iter().any(|q| (q.1..q.2).contains(&(at - 1)))
                        || !how.covers(&self.cx.out, r)
                });
            }
            if !refs.is_empty() {
                // Blamed at the `impl` type (rustc's obligation span).
                self.opaque_nodes.insert(node, ());
                let known = !self.inf.holds_unbound(hidden, &self.cx.out.types);
                match self.cx.semantics && known {
                    true => self.sem.opaque_goals.push((NodeId::from_index(node), refs)),
                    false => self.push_goals(NodeId::from_index(node), &refs, &[]),
                }
            }
            // The semantic view's lifetime bounds: the hidden type
            // outlives each, as written (`-> impl V + 'a` records
            // `type-outlives ... shorter=bound:0:0`).
            if self.cx.semantics {
                for &r in &self.cx.out.opaques.decls[id as usize].outlives {
                    self.sem
                        .outlives
                        .push((NodeId::from_index(node), hidden, r));
                }
            }
        }
        Ok(())
    }

    /// Interns projection `p` over an opaque `Self` when its type
    /// arguments are known: the semantic view's normalization through the
    /// opaque's published bounds interns it before their value
    /// (`return-regions/receiver-item`).
    pub(super) fn opaque_projection(&mut self, p: &super::infer::Projection) {
        let mut items = Vec::with_capacity(p.targs.len());
        for &t in &p.targs {
            match self.inf.resolved_ty(t) {
                Some(ty) => items.push(ty),
                None => return,
            }
        }
        let targs = self.cx.out.types.intern_list(&items);
        self.cx.out.types.intern(TyKind::Projection {
            def: p.def,
            owner: p.owner,
            args: p.args,
            targs,
        });
    }

    /// The semantic view's defining-body opaque bounds
    /// ([`Pending::opaque_goals`](super::semantic::Pending)), after the
    /// body's writeback: their equalities' projections are proved at the
    /// opaque type as a use's where-clauses' are.
    pub(super) fn prove_opaque_goals(&mut self) -> TResult<()> {
        // Its quantified bounds' proofs come first, after writeback too
        // (`captured-hidden`: the argument's `&'3 u8`, then the proof's
        // `S<'7>`).
        if !self.inf.defining.is_empty() {
            let vars: Vec<(u32, T)> = self.inf.defining.iter().map(|d| (d.0, d.1)).collect();
            self.quantified_opaque_proofs(&vars);
            self.quantified_hidden_holds(&vars)?;
        }
        if self.sem.opaque_goals.is_empty() {
            return Ok(());
        }
        for (node, refs) in std::mem::take(&mut self.sem.opaque_goals) {
            if self.opaque_goals_alias(&refs) {
                self.ensure_aliases(node);
            }
            let (first, own) = (self.inf.projections.len(), self.goals.len());
            self.push_goals(node, &refs, &[]);
            self.goal_subjects(node, first, own);
        }
        self.sem.opaque_site = true;
        let done = self.finish_goals();
        self.sem.opaque_site = false;
        done
    }

    /// Whether the semantic view proves an opaque declaration's bound
    /// goals `refs` (`Self` its application) under the body's universal
    /// aliases: when they name a region, or when the hidden type is not a
    /// parameter or projection, which an assumption proves (reference
    /// probes: a pre-2024 or `use<T>` result capturing no lifetime over
    /// `T: Marker` creates none; over `u8` or `W<T>` it does).
    fn opaque_goals_alias(&mut self, refs: &[super::traits::TraitRef]) -> bool {
        let types = &self.cx.out.types;
        if refs.iter().any(|r| {
            r.args != super::ty::List::EMPTY
                || types.list(r.targs).iter().any(|&t| types.has_regions(t))
        }) {
            return true;
        }
        let Some(&app) = refs.first().and_then(|r| types.list(r.targs).first()) else {
            return false;
        };
        let TyKind::Opaque { id, .. } = types.kind(app) else {
            return true;
        };
        let Some(&(_, hidden, _)) = self.inf.defining.iter().find(|d| d.0 == id) else {
            return true;
        };
        let hidden = self.complete(hidden).map(|h| self.cx.out.types.kind(h));
        !matches!(
            hidden,
            Some(TyKind::Param { .. } | TyKind::Projection { .. })
        )
    }

    /// Settles the pending opaque applications whose arguments are now
    /// known ([`super::infer::Infer::opaques`]); whether any did. A
    /// completed one over a defining body's identity arguments is its
    /// hidden variable. One a unification already bound to an
    /// application of its declaration takes that application's arguments
    /// (`let mut a = wrap(1); a = wrap(2u8);`).
    pub(super) fn settle_opaques(&mut self) -> TResult<bool> {
        self.settle_opaques_of(0, NONE)
    }

    /// [`Body::settle_opaques`] over the pending applications from `from`
    /// on, only the trait results use `node` brought unless `NONE`: a
    /// path proves its trait results before its call's arguments
    /// (`reference`: `<u8 as Make>::make` opens `'1` before the call's
    /// `'2`).
    pub(super) fn settle_opaques_of(&mut self, from: usize, node: u32) -> TResult<bool> {
        if self.inf.probing() {
            return Ok(false);
        }
        // A full pass first takes back the parked applications a variable
        // they wait on released, in creation order, then meets them.
        let full = from == 0 && node == NONE;
        let mut failed = full && self.unpark_and_meet();
        let pending = self.inf.opaques.split_off(from);
        let mut kept = Vec::with_capacity(pending.len());
        let mut progress = false;
        for entry in pending {
            if failed {
                kept.push(entry);
                continue;
            }
            // A use's trait result is proved once its `Self` is known
            // (`proof` rows).
            let (var, id) = (entry.0, entry.1);
            let at = match self.cx.semantics && self.cx.out.types.is_trait_result(id) {
                true => self.sem.proofs.result_use(var),
                false => NONE,
            };
            if node != NONE && at != node {
                kept.push(entry);
                continue;
            }
            let proof = self
                .proof_due(at)
                .then(|| self.open_result_proof(at, id, &entry.3, entry.2));
            let settled = self.settle_opaque(&entry, proof.is_some());
            if let Some(complete) = proof {
                self.close_result_proof(at, id, (&entry.3, entry.2), complete, settled.is_some());
            }
            match settled {
                Some((f, p)) => {
                    failed = f;
                    progress |= p;
                    if at != NONE {
                        self.sem.proofs.take_result(var);
                    }
                }
                None => {
                    if let Some(entry) = self.park_opaque(entry) {
                        kept.push(entry);
                    }
                }
            }
        }
        let new = self.inf.opaques.split_off(from);
        self.inf.opaques.extend(kept);
        self.inf.opaques.extend(new);
        if failed {
            let root = self.root;
            return Err(self.error(root, super::INCOMPATIBLE));
        }
        Ok(progress)
    }

    /// Unifies the type arguments of pending applications of one opaque
    /// declaration whose variables met, regions ignored: whether one failed
    /// (`x = f((a, b)); x = f((b, a))` for `let a = 1u8; let b = 2;` makes
    /// `b` a `u8`, where waiting on each application let integer defaulting
    /// drive the two apart; a general variable is inferred likewise, `n21`);
    /// others are local applications at once ([`Body::local_application`]),
    /// so these are a defining body's own (`f(n - 1, (a, b))` in `f`). Trait
    /// results are their impls' types, which equal ones of different
    /// arguments may share, and are left. Only a merge of two such classes
    /// since the last look starts a scan (a defining body's N waiting
    /// applications stay linear).
    fn meet_pending_opaques(&mut self) -> bool {
        if !std::mem::take(&mut self.inf.opaque_met) || self.inf.opaques.len() < 2 {
            return false;
        }
        let mut first: FxMap<(T, u32), usize> = FxMap::default();
        let mut met: Vec<(usize, usize)> = Vec::new();
        for k in 0..self.inf.opaques.len() {
            let (var, id) = (self.inf.opaques[k].0, self.inf.opaques[k].1);
            if self.cx.out.types.is_trait_result(id) {
                continue;
            }
            let root = self.inf.shallow(var);
            if !self.inf.is_var(root) {
                continue;
            }
            match first.entry((root, id)) {
                std::collections::hash_map::Entry::Occupied(o) => met.push((*o.get(), k)),
                std::collections::hash_map::Entry::Vacant(v) => {
                    v.insert(k);
                }
            }
        }
        let mut failed = false;
        for (a, b) in met {
            for at in 0..self.inf.opaques[a].3.len().min(self.inf.opaques[b].3.len()) {
                let (x, y) = (self.inf.opaques[a].3[at], self.inf.opaques[b].3[at]);
                failed |= self.inf.unify(x, y, &self.cx.out.types).is_err();
            }
        }
        failed
    }

    /// Parks waiting application `entry` stalled on its type arguments'
    /// unbound variables and its own ([`super::infer::Infer::parked`]):
    /// only their binding or merging settles it (a defining body's own
    /// over open arguments, [`Body::settle_opaque`]), so a pass visits
    /// no parked one (fourteenth: N such applications in one body were
    /// N^2 visits, `gen4.py`). A trait result's settling rests on its
    /// selection and stays, returned.
    fn park_opaque(
        &mut self,
        entry: (T, u32, List, Vec<T>, bool),
    ) -> Option<(T, u32, List, Vec<T>, bool)> {
        if self.cx.out.types.is_trait_result(entry.1) {
            return Some(entry);
        }
        let mut vars = Vec::new();
        for &t in &entry.3 {
            self.unbound_vars(t, &mut vars);
        }
        if let super::infer::View::Var(var) = self.inf.view(entry.0, &self.cx.out.types) {
            vars.push(var);
        }
        if vars.is_empty() {
            return Some(entry);
        }
        self.inf.park_opaque(entry, &vars, &self.cx.out.types);
        None
    }

    /// Takes back the released parked applications into the pending ones
    /// in creation order ([`super::infer::Infer::unpark_opaques`]), then
    /// [`Body::meet_pending_opaques`]: whether a meeting failed.
    fn unpark_and_meet(&mut self) -> bool {
        let back = self.inf.unpark_opaques();
        if !back.is_empty() {
            let mut merged = Vec::with_capacity(self.inf.opaques.len() + back.len());
            let mut back = back.into_iter().peekable();
            for e in std::mem::take(&mut self.inf.opaques) {
                while back.peek().is_some_and(|b| b.0.0 < e.0.0) {
                    merged.extend(back.next());
                }
                merged.push(e);
            }
            merged.extend(back);
            self.inf.opaques = merged;
        }
        self.meet_pending_opaques()
    }

    /// Settles pending opaque application `entry` (variable, declaration,
    /// lifetime and type arguments, hidden) if its arguments decide it:
    /// whether the unification failed and whether it progressed; `None`
    /// while it waits.
    fn settle_opaque(
        &mut self,
        entry: &(T, u32, List, Vec<T>, bool),
        proved: bool,
    ) -> Option<(bool, bool)> {
        let (var, id, args, ref targs, hidden) = *entry;
        // A trait result whose `Self` selects an impl is its
        // implementation, open method arguments and all.
        let defined = hidden && self.inf.defining.iter().any(|d| d.0 == id);
        if !defined
            && self.cx.out.types.is_trait_result(id)
            && let Some(target) = self.trait_result_target(id, (targs, args), proved)
        {
            return Some((
                self.inf.unify(var, target, &self.cx.out.types).is_err(),
                true,
            ));
        }
        if let Some(target) = self.local_application(entry) {
            return Some((
                self.inf.unify(var, target, &self.cx.out.types).is_err(),
                true,
            ));
        }
        let items: Option<Vec<TyId>> = targs.iter().map(|&t| self.complete(t)).collect();
        let Some(items) = items else {
            let now = self.inf.shallow(var);
            let bound = now.as_canon().map(|c| self.cx.out.types.kind(c));
            return match bound {
                Some(TyKind::Opaque {
                    id: j, targs: list, ..
                }) if j == id => {
                    let known: Vec<TyId> = self.cx.out.types.list(list).to_vec();
                    Some((
                        targs.iter().zip(known).any(|(&t, u)| {
                            self.inf.unify(t, T::canon(u), &self.cx.out.types).is_err()
                        }),
                        true,
                    ))
                }
                // A local application of it ([`Body::local_application`])
                // likewise.
                None if !self.inf.is_var(now) => match self.inf.local_opaque(now) {
                    Some((j, _, known)) if j == id => Some((
                        targs
                            .iter()
                            .zip(known)
                            .any(|(&t, u)| self.inf.unify(t, u, &self.cx.out.types).is_err()),
                        true,
                    )),
                    _ => None,
                },
                _ => None,
            };
        };
        let list = self.cx.out.types.intern_list(&items);
        let found = self
            .inf
            .defining
            .iter()
            .find(|d| hidden && d.0 == id && d.2 == list);
        if let Some(&(_, h, _)) = found
            && let Some(at) = self.pending_uses.iter().position(|u| u.0 == var)
        {
            let (_, node) = self.pending_uses.swap_remove(at);
            let app = match self.cx.semantics {
                true => self.cx.out.opaques.decls[id as usize].app,
                false => self.cx.out.types.intern(TyKind::Opaque {
                    id,
                    args,
                    targs: list,
                }),
            };
            self.defining_uses.push((var, h, node, T::canon(app)));
            return Some((false, false));
        }
        let target = match found {
            Some(&(_, hidden, _)) => hidden,
            // The semantic view interns a use's application as the
            // writeback walk or a goal reaches it (`return-types/
            // capture-type`: `let _ = f(7u8); let _ = f(false);` interns
            // `opaque<u8>` with its call's signature, before `opaque<bool>`).
            // A trait result's interns as it settles (`trait-default-result`).
            None if self.cx.semantics && !self.cx.out.types.is_trait_result(id) => {
                let targs: Vec<T> = items.iter().map(|&t| T::canon(t)).collect();
                self.inf.opaque(id, args, &targs)
            }
            None => {
                let app = T::canon(self.cx.out.types.intern(TyKind::Opaque {
                    id,
                    args,
                    targs: list,
                }));
                if self.cx.out.types.is_trait_result(id) {
                    self.default_result_rows(id, targs, args);
                }
                app
            }
        };
        Some((
            self.inf.unify(var, target, &self.cx.out.types).is_err(),
            true,
        ))
    }

    /// The application of a function's opaque result over type arguments
    /// still open: a local application, interned as the writeback walk
    /// reaches it (`guarantees/type-capture`: `x = f(&a)` for `let a = 1;`
    /// generalizes `opaque<&'2 ?int>` to `opaque<&'3 ?int>` at the
    /// assignment). Two such applications meet by their type arguments as
    /// they unify (both views, general variables too: `x = f((b, a))` after
    /// `x = f((a, b))` makes `b` a `u8` before integer defaulting; `x =
    /// g(..)` for another opaque fails at the assignment, as the reference
    /// reports). A defining body's own applications wait
    /// ([`Body::meet_pending_opaques`]).
    fn local_application(&mut self, entry: &(T, u32, List, Vec<T>, bool)) -> Option<T> {
        let (_, id, args, ref targs, hidden) = *entry;
        if hidden && self.inf.defining.iter().any(|d| d.0 == id)
            || self.cx.out.types.is_trait_result(id) && !self.keeps_result(id, targs)
        {
            return None;
        }
        let mut vars = Vec::new();
        for &t in targs {
            self.unbound_vars(t, &mut vars);
        }
        if vars.is_empty() {
            return None;
        }
        Some(self.inf.opaque(id, args, targs))
    }

    /// Records each opened declaration's hidden type, regions erased, once
    /// the body is finished: it meets its declaration's Copy/Clone bits
    /// there ([`Body::owe_opaque_bounds`]). A hidden type that is still
    /// open, or names itself through a variable (`fn f() -> impl Sized {
    /// f }` makes its function item's signature its own result), is
    /// outside the profile.
    pub(super) fn record_hidden(&mut self, vars: &[(u32, T)], result: T) -> TResult<Vec<TyId>> {
        let mut found = Vec::with_capacity(vars.len());
        if self.cx.semantics
            && let Some(ty) = self.inf.resolve(result, &mut self.cx.out.types)
        {
            self.cx.out.opaques.body_results.push((self.def, ty));
        }
        for &(id, v) in vars {
            let Some(hidden) = self.inf.resolve(v, &mut self.cx.out.types) else {
                return Err(self.cx.error(self.file, self.root, UNSUPPORTED));
            };
            let bits = self
                .cx
                .out
                .records
                .opaque_bits
                .get(id as usize)
                .copied()
                .unwrap_or(0);
            let flags = bits & (super::adt::COPY | super::adt::CLONE);
            if flags != 0 && !self.cx.meets_builtin_in(self.def, hidden, flags) {
                let node = NodeId::from_index(self.cx.out.opaques.decls[id as usize].source.1);
                // A closure environment capture analysis has not stated
                // yet waits for it ([`super::capture::Owed`]).
                if self.cx.out.types.unstated_closure(hidden) {
                    self.cx.closure_owed.scratch.push((hidden, flags));
                    self.cx
                        .closure_owed
                        .stamp(self.def, self.file, node, &self.aliases);
                } else {
                    let message = match flags & super::adt::COPY {
                        0 => super::assume::ARGUMENT_CLONE,
                        _ => super::assume::ARGUMENT_COPY,
                    };
                    return Err(self.cx.error(self.file, node, message));
                }
            }
            // The semantic view erases it outside its types
            // ([`Typed::erase_hidden`]; the reference interns no erased
            // `&'static u8` for `fn f<'a>(x: &'a u8) -> impl Copy { x }`).
            let types = &mut self.cx.out.types;
            let (erased, bound) = match self.cx.semantics {
                true => (hidden, hidden),
                false => (types.erase_regions(hidden), erase_free(types, hidden)),
            };
            // The function's own lifetimes are no free ones there
            // (`recursive-results/ref`: `hidden=` the parameter's `&'a
            // u8`).
            let view = match self.cx.out.types.names_free_region(hidden, 1) {
                true => NONE,
                false => hidden,
            };
            let decl = &mut self.cx.out.opaques.decls[id as usize];
            decl.hidden = erased;
            decl.bound_hidden = bound;
            decl.view_hidden = view;
            found.push(hidden);
        }
        // (A bound may name another's hidden type.)
        if !self.cx.semantics {
            let env = self.env();
            for &(id, _) in vars {
                self.cx.record_hidden_needs(&env, id)?;
            }
        }
        Ok(found)
    }
}
