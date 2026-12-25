//! Declaration proofs: user-trait obligations a declaration must
//! satisfy without inference.
//!
//! A nominal type use `W<A>` in a signature, a field, a constant's type
//! or a body annotation must satisfy `W`'s trait predicates under its
//! arguments (rustc's well-formedness of `W<A>`), in the environment of
//! the declaring item ([`Cx::assumptions`]). Uses are queued while
//! signatures are lowered, since aggregate predicates are recorded after
//! every signature, and checked in use order once they are; a body's
//! uses are checked at once. A Drop impl's predicates must be implied
//! by its aggregate's, and its method must restate the aggregate's.
//!
//! A goal holds by an assumption equal to it or by the unique impl whose
//! header matches it and whose conditions hold. Regions outside the
//! goal's own function binders never decide (lifetime requirements are
//! checked separately); regions bound inside a function pointer type
//! must agree exactly, and an impl parameter never captures one.

use super::declregions::{ALIAS_EQUATIONS, ARGUMENT_LIFETIME, Need, RNode};
use super::elab::NominalUse;
use super::quantified::{local_slot, own_regions};
use super::regionnorm::bind_kept;
use super::settled::Lifetimes;
use super::solve::{DEPTH, EXHAUSTED};
use super::traits::{TraitRef, match_concrete};
use super::ty::{List, Region, Subst, TyId, TyKind, Types};
use super::{Cx, TResult};
use crate::names::{FxMap, NONE};
use crate::short::Short;
use crate::syntax::{ItemKind, NodeId};

pub(super) const NOMINAL_TRAIT: &str = "nominal type argument must implement its declared trait";
/// A declaration's projection whose trait application does not hold.
pub(super) const PROJECTION_IMPL: &str = "associated type requires an unambiguous implementation";
/// A projection written in a bound whose trait application does not hold.
pub(super) const PROJECTION_VALIDATED: &str =
    "associated type requires an unambiguous validated implementation";
/// A body's well-formedness obligation (an annotation's or a called
/// function pointer's aggregate use) that fails.
pub(super) const NOMINAL_BODY: &str =
    "user trait obligation requires a matching assumption or implementation";
/// [`NOMINAL_TRAIT`] of a quantified predicate (`for<'a> T: A<'a>`; the
/// reference's own message).
pub(super) const NOMINAL_QUANTIFIED: &str =
    "nominal type argument must satisfy its quantified bound";
/// A projection selecting an assumed quantified value whose binder
/// lifetime its inputs do not name (the reference's).
pub(super) const UNMAPPED: &str = "selected type retains an unmapped lifetime";
/// [`NOMINAL_BODY`] of a quantified predicate: an annotation's, or an
/// opaque's quantified bound on its hidden type (the reference's).
pub(super) const QUANTIFIED_BODY: &str =
    "quantified body requirement needs a matching assumption or implementation";
const ADDS_TYPES: &str = "Drop impl adds type requirements to its nominal type";
const ADDS_LIFETIMES: &str = "Drop impl adds lifetime requirements to its nominal type";
/// The most candidate evaluations of one proof query (a depth-0
/// [`Cx::proves`] with its nested impl conditions).
const MAX_WORK: u64 = 1_000_000;

/// A queued nominal use: the declaring item, the use's source and the
/// use.
pub struct TraitUse {
    pub owner: u32,
    pub file: u32,
    pub node: u32,
    pub nominal: NominalUse,
}

/// What a goal on the proof stack keeps to be taken off
/// ([`Cx::leave_proof`]).
struct EnteredProof {
    /// The provisional proofs recorded before it.
    mark: usize,
    /// The [`DeclProofs::cycles`] it interrupts.
    outer: Option<usize>,
    /// [`Cx::proof_waits`] before it.
    waits: (usize, u32, usize),
}

/// Whether an assumption of `env` is of a type naming no parameter,
/// region or projection.
fn assumes_global(types: &Types, env: &[TraitRef]) -> bool {
    env.iter().any(|a| {
        types.list(a.targs).first().is_some_and(|&t| {
            !types.has_params(t) && !types.has_regions(t) && !types.has_projections(t)
        })
    })
}

/// The declaration proof state.
#[derive(Default)]
pub struct DeclProofs {
    /// Uses waiting for the aggregates' predicates.
    pub queue: Vec<TraitUse>,
    /// Whether every predicate is recorded (uses are checked at once).
    pub ready: bool,
    /// Per trait, its built-in supertrait bits, once asked.
    pub supers: std::cell::RefCell<FxMap<u32, u8>>,
    /// Per trait, the source core's `copy`/`clone` language traits it is
    /// or has as supertraits, as [`super::adt::COPY`] and
    /// [`super::adt::CLONE`] bits ([`Cx::builtin_implied`]), once asked.
    pub lang_supers: std::cell::RefCell<FxMap<u32, u8>>,
    /// Per trait, the user traits its `Self` bounds name, once asked
    /// ([`Cx::self_supertraits`]).
    pub self_supers: std::cell::RefCell<FxMap<u32, std::rc::Rc<[u32]>>>,
    /// Trait impl headers' projection uses, by impl, awaiting the impl
    /// check ([`Cx::check_header_projections`]).
    pub header_uses: FxMap<u32, Vec<TraitUse>>,
    /// Per trait, its impls in index order (built with
    /// [`DeclProofs::header_uses`]).
    impls_of: FxMap<u32, Vec<u32>>,
    /// The goals being proved (an inductive cycle fails).
    stack: Vec<(u32, TyId)>,
    /// The lowest [`DeclProofs::stack`] index a coinductive cycle reached
    /// since an auto trait proof began: a proof leaning on an unfinished
    /// goal caches nothing.
    cycles: Option<usize>,
    /// The search's proofs that lean on a goal of the stack.
    pub(super) provisional: super::provisional::Provisional,
    /// While a goal's own conditions are asked ([`super::fulfill`]), those
    /// met so far: the prover takes them to hold.
    pub(super) step: Option<Vec<TraitRef>>,
    /// The global types (no parameter, region or projection) and auto
    /// traits a structural proof settled, in any environment without a
    /// global assumption: rustc's evaluation cache. `auto_top` is the
    /// largest type it or [`DeclProofs::object_proved`] names.
    auto_proved: crate::names::FxSet<(TyId, u32)>,
    auto_top: TyId,
    /// The closed types whose unsizing to an object needs nothing of any
    /// region, with the object ([`Cx::object_needs`]).
    object_proved: crate::names::FxSet<(TyId, TyId)>,
    /// The region-free parent applications (trait, type arguments) the
    /// alias-bound step proved recording nothing, under the assumptions
    /// [`DeclProofs::alias_env`] spells: N nested projection uses
    /// re-proved each one's parent chain, N^2 steps.
    alias_proved: FxMap<(u32, Box<[TyId]>), ()>,
    /// The assumptions behind [`DeclProofs::alias_proved`]: each one's
    /// trait, then its region and type arguments, counted.
    alias_env: Vec<u32>,
    /// The largest type either names (a rollback past it forgets both).
    alias_top: TyId,
    pub(super) work: u64,
    /// While an owner is checked, the lifetime requirements its proofs
    /// record ([`super::declregions`]).
    pub needs: Option<Vec<Need>>,
    /// The source and message a recorded requirement reports.
    pub site: (u32, u32, &'static str),
    /// Whether the proofs replay a body use's selection
    /// ([`super::useneeds`]): its goal's regions, projections' included,
    /// are the use's slots, matched up to regions.
    pub use_site: bool,
    /// While a body annotation's uses are checked
    /// ([`Cx::check_body_uses`]).
    pub annotation: bool,
    /// How many leading type arguments of a use have their `'static`
    /// regions slots too: a method call's receiver ones, which the region
    /// check makes fresh ([`super::useneeds::fresh_statics`]).
    pub slot_statics: usize,
    /// The type arguments among them that keep theirs, as written
    /// ([`super::Fact::WrittenArgs`]).
    pub slot_written: u32,
    /// Whether the next proof is a written projection's own trait
    /// application in its owner's raw environment: an assumption meets it
    /// only with the same family arguments (the reference: `for<'x>
    /// P::Searcher<'x>: Tr` does not make `<P::Searcher<'a> as Tr>` well
    /// formed, `raw-environment-premise`), consumed by the proof's first
    /// step.
    pub exact_families: bool,
    /// The assumptions of the owner being checked, interned in its
    /// check's scratch extent.
    pub env: Option<(u32, Vec<TraitRef>)>,
    /// Per aggregate, the outlives predicates its field types imply of
    /// its parameters ([`Cx::field_outlives`]).
    pub field_outlives: FxMap<u32, std::rc::Rc<Vec<super::Predicate>>>,
    /// The associated constants and their written types, checked once the
    /// aggregates' fields are lowered ([`Cx::check_const_wf`]).
    pub const_types: Vec<(u32, TyId)>,
    /// The associated constants whose types' requirements on projections
    /// wait for the traits' bounds ([`Cx::check_const_lifetimes`]).
    pub const_lifetimes: Vec<(u32, Vec<(super::RNode, super::RNode)>)>,
    /// Per trait with a declared frame, its alias-`Self` outlives
    /// requirements ([`Cx::alias_self_outlives`]) and its `Self`
    /// outlives bounds ([`Cx::self_outlives_of`]): both read only the
    /// trait's declaration, and every bound use asks for them.
    pub alias_self: FxMap<u32, std::rc::Rc<[super::Predicate]>>,
    pub self_outlives: FxMap<u32, std::rc::Rc<[Region]>>,
    /// The existential regions a use's quantified obligation gave its
    /// impls' unconstrained lifetimes ([`super::quantified::EXISTENTIAL`]).
    pub existentials: u32,
    /// The owner whose predicates and uses are being checked
    /// ([`Cx::check_trait_uses`]).
    pub owner: Option<u32>,
    /// Whether the use goal whose impl the next [`Cx::impl_holds`] checks
    /// names no type parameter and no free region (a closed dispatch,
    /// [`super::declregions::CLOSED_DISPATCH`]), consumed by it.
    pub closed_goal: bool,
    /// The use predicate being proved when it is a trait member use's
    /// own `Self: Trait` goal (its method dispatch, [`super::useneeds`]).
    pub dispatch: Option<usize>,
    /// Whether the next proof is a selected impl's condition, consumed
    /// by its first step ([`super::familycond`]).
    pub condition: bool,
    /// Whether impl conditions on family projections are unprovable (an
    /// impl method's own predicates, [`super::familycond`]).
    pub method_predicates: bool,
    /// Whether the proofs are a lookup candidate's leak check
    /// ([`super::body::Body::quantified_fails`]): an opaque `Self`'s
    /// bound holds there up to regions (the reference blames
    /// `W(f()).get()` of `impl<T: for<'a> Read<'a>> W<T>` for `f() ->
    /// impl Read<'static>` in the region phase, not the lookup).
    pub probing: bool,
    /// Whether the semantic view checks a use's quantified conditions
    /// ([`Cx::quantified_use_holds`]): an assumption on a type parameter
    /// meets a goal there relating none of the goal's own regions
    /// (`take(x)` of `take<T: for<'a> Read<'a>>` under `T:
    /// Read<'static>` or `T: Read<'b>` passes, the region phase
    /// rejecting it; `impl Read<'static> for u8` fails `take(31u8)`, and
    /// so does an impl condition `u16: Aux<'r>` under `u16: Aux<'x>`,
    /// `O-p/d4/x2`, `universal-inherent/capture-outlives-invalid`).
    pub assumed_free: bool,
    /// Whether the last failing nominal use failed on a quantified
    /// predicate ([`NOMINAL_QUANTIFIED`]).
    pub quantified_failure: bool,
}

/// `ty` with every region outside its own function binders `'static`
/// and every binder count zero: the identity proofs compare.
pub(super) fn erase_outer(
    types: &mut Types,
    ty: TyId,
    depth: u32,
    memo: &mut FxMap<(TyId, u32), TyId>,
) -> TyId {
    let erase = |r: Region, depth: u32| match r.as_bound() {
        Some((d, _)) if d < depth => r,
        _ => Region::STATIC,
    };
    map_outer::<false, false>(types, ty, depth, &erase, memo)
}

/// [`erase_outer`] also erasing the regions of projections (a use's
/// replayed goal matches its assumptions up to regions).
pub(super) fn erase_deep(types: &mut Types, ty: TyId, memo: &mut FxMap<(TyId, u32), TyId>) -> TyId {
    let erase = |r: Region, depth: u32| match r.as_bound() {
        Some((d, _)) if d < depth => r,
        _ => Region::STATIC,
    };
    map_outer::<false, true>(types, ty, 0, &erase, memo)
}

/// `ty` (a part `amount` function binders down) as a part of the
/// binders' parent: regions bound outside them shift out (none bound by
/// them may remain); binder counts are zero.
pub(super) fn shift_out(types: &mut Types, ty: TyId, amount: u32) -> TyId {
    let shift = |r: Region, depth: u32| match r.as_bound() {
        Some((d, k)) if d >= depth + amount => Region::bound(d - amount, k),
        _ => r,
    };
    // A projection's arguments are shifted too (`fn(<<T as A<'a>>::Out
    // as A<'a>>::Out)` kept `'a` under the pointer in its `Self`).
    map_outer::<false, true>(types, ty, 0, &shift, &mut FxMap::default())
}

/// [`shift_out`] keeping the binder counts: the semantic view's goal of
/// a part below function binders (`callable-predicate-captured-outer`).
pub(super) fn shift_out_kept(types: &mut Types, ty: TyId, amount: u32) -> TyId {
    let shift = |r: Region, depth: u32| match r.as_bound() {
        Some((d, k)) if d >= depth + amount => Region::bound(d - amount, k),
        _ => r,
    };
    map_outer::<true, false>(types, ty, 0, &shift, &mut FxMap::default())
}

/// [`shift_out`] of a part one binder down, keeping the binder counts
/// and shifting a projection's arguments: a written type as its parent
/// writes it.
pub(super) fn shift_out_whole(types: &mut Types, ty: TyId) -> TyId {
    let shift = |r: Region, depth: u32| match r.as_bound() {
        Some((d, k)) if d > depth => Region::bound(d - 1, k),
        _ => r,
    };
    map_outer::<true, true>(types, ty, 0, &shift, &mut FxMap::default())
}

/// `ty` with each region `r` (`depth` binders down) replaced by
/// `map(r, depth)` and every binder count zero, unless `KEEP`.
pub(super) fn map_outer<const KEEP: bool, const DEEP: bool>(
    types: &mut Types,
    ty: TyId,
    depth: u32,
    map: &impl Fn(Region, u32) -> Region,
    memo: &mut FxMap<(TyId, u32), TyId>,
) -> TyId {
    if !types.has_regions(ty) {
        return ty;
    }
    if let Some(&done) = memo.get(&(ty, depth)) {
        return done;
    }
    let region = |r: Region| map(r, depth);
    let raws = |types: &mut Types, list: List| -> List {
        let items: Vec<u32> = types
            .list(list)
            .iter()
            .map(|&raw| region(Region::from_raw(raw)).raw())
            .collect();
        types.intern_list(&items)
    };
    let kind = match types.kind(ty) {
        TyKind::Tuple(items) => {
            let items: Vec<TyId> = types.list(items).to_vec();
            let mut items: Vec<TyId> = items
                .into_iter()
                .rev()
                .map(|t| map_outer::<KEEP, DEEP>(types, t, depth, map, memo))
                .collect();
            items.reverse();
            TyKind::Tuple(types.intern_list(&items))
        }
        TyKind::Array {
            elem,
            len_lo,
            len_hi,
        } => TyKind::Array {
            elem: map_outer::<KEEP, DEEP>(types, elem, depth, map, memo),
            len_lo,
            len_hi,
        },
        TyKind::ArrayN { elem, len } => TyKind::ArrayN {
            elem: map_outer::<KEEP, DEEP>(types, elem, depth, map, memo),
            len,
        },
        TyKind::Slice(elem) => {
            TyKind::Slice(map_outer::<KEEP, DEEP>(types, elem, depth, map, memo))
        }
        TyKind::Pattern { base, pat } => TyKind::Pattern {
            base: map_outer::<KEEP, DEEP>(types, base, depth, map, memo),
            pat,
        },
        TyKind::Pointer { mutable, pointee } => TyKind::Pointer {
            mutable,
            pointee: map_outer::<KEEP, DEEP>(types, pointee, depth, map, memo),
        },
        TyKind::Reference {
            mutable,
            region: r,
            referent,
        } => TyKind::Reference {
            mutable,
            region: region(r),
            referent: map_outer::<KEEP, DEEP>(types, referent, depth, map, memo),
        },
        TyKind::Function {
            binders,
            is_unsafe,
            c_abi,
            params,
            result,
        } => {
            let items: Vec<TyId> = types.list(params).to_vec();
            let items: Vec<TyId> = items
                .into_iter()
                .map(|t| map_outer::<KEEP, DEEP>(types, t, depth + 1, map, memo))
                .collect();
            TyKind::Function {
                binders: if KEEP { binders } else { 0 },
                is_unsafe,
                c_abi,
                params: types.intern_list(&items),
                result: map_outer::<KEEP, DEEP>(types, result, depth + 1, map, memo),
            }
        }
        TyKind::FnItem {
            def, sig, targs, ..
        } => {
            let items: Vec<TyId> = types.list(targs).to_vec();
            let items: Vec<TyId> = items
                .into_iter()
                .map(|t| map_outer::<KEEP, DEEP>(types, t, depth, map, memo))
                .collect();
            TyKind::FnItem {
                def,
                sig: map_outer::<KEEP, DEEP>(types, sig, depth, map, memo),
                args: List::EMPTY,
                targs: types.intern_list(&items),
            }
        }
        TyKind::Adt { def, args, targs } => {
            let items: Vec<TyId> = types.list(targs).to_vec();
            let items: Vec<TyId> = items
                .into_iter()
                .map(|t| map_outer::<KEEP, DEEP>(types, t, depth, map, memo))
                .collect();
            TyKind::Adt {
                def,
                args: raws(types, args),
                targs: types.intern_list(&items),
            }
        }
        TyKind::Projection {
            def,
            owner,
            args,
            targs,
        } if DEEP => {
            let items: Vec<TyId> = types.list(targs).to_vec();
            let items: Vec<TyId> = items
                .into_iter()
                .map(|t| map_outer::<KEEP, DEEP>(types, t, depth, map, memo))
                .collect();
            TyKind::Projection {
                def,
                owner,
                args: raws(types, args),
                targs: types.intern_list(&items),
            }
        }
        // An opaque application's captured regions (the subject of a
        // quantified opaque bound sits under its binder).
        TyKind::Opaque { id, args, targs } if DEEP => {
            let items: Vec<TyId> = types.list(targs).to_vec();
            let items: Vec<TyId> = items
                .into_iter()
                .map(|t| map_outer::<KEEP, DEEP>(types, t, depth, map, memo))
                .collect();
            TyKind::Opaque {
                id,
                args: raws(types, args),
                targs: types.intern_list(&items),
            }
        }
        // A closure names its environment's regions where a use's slots or
        // marks do (`Vec<F>: FromIterator<F>` of an async closure's
        // futures `F`, [`super::useneeds`]), as an aggregate its
        // lifetimes.
        TyKind::Closure { id, args, targs } => {
            let items: Vec<TyId> = types.list(targs).to_vec();
            let items: Vec<TyId> = items
                .into_iter()
                .map(|t| map_outer::<KEEP, DEEP>(types, t, depth, map, memo))
                .collect();
            TyKind::Closure {
                id,
                args: raws(types, args),
                targs: types.intern_list(&items),
            }
        }
        // An object's bound as an aggregate's lifetime, its arguments
        // under its binder (`impl B for dyn A`'s `'static` matches a
        // use's `dyn A + 'a` up to regions, which then relate).
        TyKind::Dynamic {
            shape,
            args,
            targs,
            region: r,
        } => {
            let inner = depth + types.object_level(types.list(shape));
            let raws: Vec<u32> = types
                .list(args)
                .iter()
                .map(|&raw| map(Region::from_raw(raw), inner).raw())
                .collect();
            let items: Vec<TyId> = types.list(targs).to_vec();
            let items: Vec<TyId> = items
                .into_iter()
                .map(|t| map_outer::<KEEP, DEEP>(types, t, inner, map, memo))
                .collect();
            TyKind::Dynamic {
                shape,
                args: types.intern_list(&raws),
                targs: types.intern_list(&items),
                region: region(r),
            }
        }
        // A family application's own arguments are mapped as an
        // aggregate's are (`P::Searcher<'b>: ReverseSearcher<'b>`
        // matches `P::Searcher<'a>` up to regions); the trait part is
        // mapped only when `DEEP`.
        TyKind::Projection {
            def,
            owner,
            args,
            targs,
        } if types.family_counts(def) != (0, 0) => {
            let (r, p) = types.family_split(def, args, targs);
            let regions: Vec<u32> = types.list(args).to_vec();
            let regions: Vec<u32> = regions
                .into_iter()
                .enumerate()
                .map(|(i, raw)| {
                    if i < r {
                        raw
                    } else {
                        region(Region::from_raw(raw)).raw()
                    }
                })
                .collect();
            let items: Vec<TyId> = types.list(targs).to_vec();
            let items: Vec<TyId> = items
                .into_iter()
                .enumerate()
                .map(|(i, t)| {
                    if i < p {
                        t
                    } else {
                        map_outer::<KEEP, DEEP>(types, t, depth, map, memo)
                    }
                })
                .collect();
            TyKind::Projection {
                def,
                owner,
                args: types.intern_list(&regions),
                targs: types.intern_list(&items),
            }
        }
        _ => return ty,
    };
    let out = types.intern(kind);
    memo.insert((ty, depth), out);
    out
}

/// Whether `ty` names a region bound by one of the `binders` function
/// binders enclosing it.
pub(super) fn escapes(types: &Types, ty: TyId, binders: u32) -> bool {
    escapes_in::<false>(types, ty, binders)
}

/// [`escapes`], projections' arguments included.
pub(super) fn escapes_deep(types: &Types, ty: TyId, binders: u32) -> bool {
    escapes_in::<true>(types, ty, binders)
}

/// [`escapes`], looking into projections' arguments too when `DEEP`: a
/// use's goal under a pointer whose `Self` is a projection naming the
/// pointer's region is not checked ([`Cx::use_holds_under`]; a matched
/// template's projections name their declaration's own lifetimes,
/// which [`escapes`] does not count).
fn escapes_in<const DEEP: bool>(types: &Types, ty: TyId, binders: u32) -> bool {
    let mut stack = Short::<_, 16>::of(&[(ty, 0u32)], (ty, 0u32));
    while let Some((ty, depth)) = stack.pop() {
        if !types.has_regions(ty) {
            continue;
        }
        let escapes = |r: Region| {
            r.as_bound()
                .is_some_and(|(d, _)| d >= depth && d - depth < binders)
        };
        match types.kind(ty) {
            TyKind::Tuple(items) => stack.extend(types.list(items).iter().map(|&t| (t, depth))),
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                stack.push((elem, depth))
            }
            TyKind::Pointer { pointee, .. } => stack.push((pointee, depth)),
            TyKind::Reference {
                region, referent, ..
            } => {
                if escapes(region) {
                    return true;
                }
                stack.push((referent, depth));
            }
            TyKind::Function { params, result, .. } => {
                stack.extend(types.list(params).iter().map(|&t| (t, depth + 1)));
                stack.push((result, depth + 1));
            }
            TyKind::FnItem { sig, targs, .. } => {
                stack.push((sig, depth));
                stack.extend(types.list(targs).iter().map(|&t| (t, depth)));
            }
            TyKind::Adt { args, targs, .. } => {
                if types
                    .list(args)
                    .iter()
                    .any(|&raw| escapes(Region::from_raw(raw)))
                {
                    return true;
                }
                stack.extend(types.list(targs).iter().map(|&t| (t, depth)));
            }
            TyKind::Dynamic {
                shape,
                args,
                targs,
                region,
            } => {
                let inner = depth + types.object_level(types.list(shape));
                let own = |r: Region| {
                    r.as_bound()
                        .is_some_and(|(d, _)| d >= inner && d - inner < binders)
                };
                if escapes(region)
                    || (types.list(args).iter()).any(|&raw| own(Region::from_raw(raw)))
                {
                    return true;
                }
                stack.extend(types.list(targs).iter().map(|&t| (t, inner)));
            }
            TyKind::Projection { args, targs, .. } if DEEP => {
                if types
                    .list(args)
                    .iter()
                    .any(|&raw| escapes(Region::from_raw(raw)))
                {
                    return true;
                }
                stack.extend(types.list(targs).iter().map(|&t| (t, depth)));
            }
            _ => {}
        }
    }
    false
}

/// Whether `a` and `b` (equal up to regions) apply one family to
/// different own arguments somewhere.
fn family_arguments_differ(types: &Types, a: TyId, b: TyId) -> bool {
    let mut stack = Short::<_, 16>::of(&[(a, b)], (a, b));
    while let Some((a, b)) = stack.pop() {
        if a == b || !types.has_projections(a) {
            continue;
        }
        let mut both = |x: List, y: List, from: usize| {
            stack.extend(
                types
                    .list(x)
                    .iter()
                    .zip(types.list(y))
                    .skip(from)
                    .map(|(&p, &q)| (p, q)),
            );
        };
        match (types.kind(a), types.kind(b)) {
            (
                TyKind::Projection {
                    def,
                    args: r,
                    targs: x,
                    ..
                },
                TyKind::Projection {
                    def: e,
                    args: s,
                    targs: y,
                    ..
                },
            ) if def == e => {
                let (nr, np) = types.family_split(def, r, x);
                if types.list(r)[nr.min(types.list(r).len())..]
                    != types.list(s)[nr.min(types.list(s).len())..]
                {
                    return true;
                }
                // The trait part's projections, then the family's own
                // arguments as they are.
                both(x, y, 0);
                let own = types.list(x).iter().zip(types.list(y)).skip(np);
                if own.clone().any(|(p, q)| p != q) {
                    return true;
                }
            }
            (TyKind::Adt { targs: x, .. }, TyKind::Adt { targs: y, .. })
            | (TyKind::Tuple(x), TyKind::Tuple(y)) => both(x, y, 0),
            (TyKind::Reference { referent: x, .. }, TyKind::Reference { referent: y, .. })
            | (TyKind::Pointer { pointee: x, .. }, TyKind::Pointer { pointee: y, .. })
            | (TyKind::Slice(x), TyKind::Slice(y))
            | (TyKind::Array { elem: x, .. }, TyKind::Array { elem: y, .. }) => stack.push((x, y)),
            _ => {}
        }
    }
    false
}

/// Matches `template` (over the parameters `params`, binding `out` by
/// ordinal) against `ty`, both with outer regions erased.
pub(super) fn match_erased(
    types: &mut Types,
    template: TyId,
    ty: TyId,
    params: &[u32],
    out: &mut [TyId],
) -> bool {
    match_erased_in(types, template, ty, params, out, None)
}

/// [`match_erased`] that sets aside, with `aside`, each projection part of
/// `template` over the parameters meeting another type than an application
/// of its item, for the caller to normalize once the rest binds them
/// (release repair, repair review: `impl<'de, A: Seq<'de>> Convert<'de,
/// W2<A::Error>> for D<A>` proves `D<S>: Convert<'static, W2<u16>>`
/// `rv_h04`).
fn match_erased_in(
    types: &mut Types,
    template: TyId,
    ty: TyId,
    params: &[u32],
    out: &mut [TyId],
    mut aside: Option<&mut Vec<(TyId, TyId)>>,
) -> bool {
    let mut pairs = Short::<_, 16>::of(&[(template, ty)], (template, ty));
    while let Some((a, b)) = pairs.pop() {
        if a == b && !types.has_params(a) {
            continue;
        }
        match (types.kind(a), types.kind(b)) {
            (TyKind::Param { def, index } | TyKind::ConstParam { def, index, .. }, _)
                if params.contains(&def) =>
            {
                // Outer regions are erased: any bound one is captured.
                if escapes(types, b, u32::MAX) {
                    return false;
                }
                let slot = &mut out[index as usize];
                if *slot == NONE {
                    *slot = b;
                } else if *slot != b {
                    return false;
                }
            }
            (
                TyKind::Adt {
                    def: d,
                    args: r,
                    targs: x,
                },
                TyKind::Adt {
                    def: e,
                    args: s,
                    targs: y,
                },
            ) if d == e => {
                if types.list(r) != types.list(s) {
                    return false;
                }
                pairs.extend(
                    types
                        .list(x)
                        .iter()
                        .copied()
                        .zip(types.list(y).iter().copied()),
                );
            }
            (TyKind::Tuple(x), TyKind::Tuple(y)) if types.list(x).len() == types.list(y).len() => {
                pairs.extend(
                    types
                        .list(x)
                        .iter()
                        .copied()
                        .zip(types.list(y).iter().copied()),
                );
            }
            (
                TyKind::Reference {
                    mutable: m,
                    region: r,
                    referent: x,
                },
                TyKind::Reference {
                    mutable: n,
                    region: s,
                    referent: y,
                },
            ) if m == n && r == s => pairs.push((x, y)),
            (
                TyKind::Pointer {
                    mutable: m,
                    pointee: x,
                },
                TyKind::Pointer {
                    mutable: n,
                    pointee: y,
                },
            ) if m == n => {
                pairs.push((x, y));
            }
            (TyKind::Slice(x), TyKind::Slice(y)) => pairs.push((x, y)),
            // A header projection over the impl's parameters matches a
            // rigid one of the same item (tinyvec's `impl<A: Array>
            // Borrow<[A::Item]> for ArrayVec<A>` for its `BorrowMut`
            // impl's supertrait).
            (
                TyKind::Projection {
                    def: d,
                    owner: o,
                    args: r,
                    targs: x,
                },
                TyKind::Projection {
                    def: e,
                    owner: p,
                    args: s,
                    targs: y,
                },
            ) if d == e
                && o == p
                && types.list(r) == types.list(s)
                && types.list(x).len() == types.list(y).len() =>
            {
                pairs.extend(
                    types
                        .list(x)
                        .iter()
                        .copied()
                        .zip(types.list(y).iter().copied()),
                );
            }
            (
                TyKind::Array {
                    elem: x,
                    len_lo: l,
                    len_hi: h,
                },
                TyKind::Array {
                    elem: y,
                    len_lo: m,
                    len_hi: i,
                },
            ) if (l, h) == (m, i) => {
                pairs.push((x, y));
            }
            (
                TyKind::ArrayN { elem: x, len },
                TyKind::Array {
                    elem: y,
                    len_lo,
                    len_hi,
                },
            ) => {
                let n = u128::from(len_lo) | u128::from(len_hi) << 32;
                let value = types.const_value(super::ty::USIZE, n);
                pairs.push((x, y));
                pairs.push((len, value));
            }
            (TyKind::ArrayN { elem: x, len: n }, TyKind::ArrayN { elem: y, len: m }) => {
                pairs.push((x, y));
                pairs.push((n, m));
            }
            (
                TyKind::Function {
                    is_unsafe: u,
                    c_abi: c,
                    params: x,
                    result: r,
                    ..
                },
                TyKind::Function {
                    is_unsafe: v,
                    c_abi: d,
                    params: y,
                    result: q,
                    ..
                },
            ) if (u, c) == (v, d) && types.list(x).len() == types.list(y).len() => {
                pairs.extend(
                    types
                        .list(x)
                        .iter()
                        .copied()
                        .zip(types.list(y).iter().copied()),
                );
                pairs.push((r, q));
            }
            (TyKind::Projection { .. }, _) if types.has_params(a) && aside.is_some() => {
                if let Some(list) = aside.as_mut() {
                    list.push((a, b));
                }
            }
            _ => {
                if a != b {
                    return false;
                }
            }
        }
    }
    true
}

impl Cx<'_> {
    /// Checks (or queues, before every predicate is recorded) the trait
    /// predicates of a nominal use `u` in `owner`. A predicate naming a
    /// region of an enclosing function pointer binder is not checked
    /// (rustc drops well-formedness obligations with escaping bound
    /// regions).
    pub(super) fn nominal_traits(
        &mut self,
        owner: u32,
        file: u32,
        node: NodeId,
        u: &NominalUse,
    ) -> TResult<()> {
        if !self.proofs.ready {
            self.proofs.queue.push(TraitUse {
                owner,
                file,
                node: node.index(),
                nominal: NominalUse {
                    def: u.def,
                    targs: u.targs.clone(),
                    regions: u.regions.clone(),
                    binders: u.binders,
                    projection: u.projection,
                    member: u.member,
                    node: u.node,
                },
            });
            return Ok(());
        }
        let callable = u.projection == NONE && self.callables.contains_key(&u.def);
        if u.projection == NONE && self.out.traits.preds_of(u.def).is_empty() && !callable {
            return Ok(());
        }
        // A projection's lifetime needs are its own, at the projection
        // (at its written self projection, whose contract the proof
        // reads: `canonical-queries/different-result-lifetime`).
        let site = (u.projection != NONE).then(|| {
            let at = self.projection_site(file, NodeId::from_index(u.projection));
            // A trait impl method's family application owes its contract
            // as the method's lifetime contract (the reference; rustc
            // E0309 for `fn f<'a>(x: Self::Out<'a>)` whose definition
            // erases the family, `erased-late-type`).
            let here = match u.member != NONE
                && self.out.traits.families.contains_key(&u.member)
                && self.out.traits.impl_member.contains_key(&owner)
            {
                true => {
                    let (f, n, _) = self.item_of(owner);
                    (f, n.index(), super::family::METHOD_CONTRACT)
                }
                false => (file, at.index(), super::assoc::LIFETIME),
            };
            std::mem::replace(&mut self.proofs.site, here)
        });
        // A proof's scratch types are not the crate's (the type table is
        // printed), but for one a requirement still to be checked names.
        let mark = self.out.types.mark();
        let recorded = self.proofs.needs.as_ref().map_or(0, Vec::len);
        let mut held = self.use_holds(owner, file, node, u);
        if callable && matches!(held, Ok(true)) {
            let env = self.assumptions(owner);
            held = Ok(self.own_callables_hold(&env, owner, u.def, (&u.targs, &u.regions)));
        }
        let needs = self
            .proofs
            .needs
            .as_ref()
            .map_or(&[][..], |n| &n[recorded..]);
        let named: Vec<RNode> = needs.iter().map(|n| n.long).collect();
        self.forget_unnamed(mark, named.into_iter());
        if let Some(site) = site {
            self.proofs.site = site;
        }
        let quantified = std::mem::take(&mut self.proofs.quantified_failure);
        match (held?, u.projection) {
            (true, _) => Ok(()),
            // An impl header's is any requirement of its own.
            (false, NONE) if quantified && !self.out.traits.impl_of.contains_key(&owner) => {
                Err(self.error(file, node, NOMINAL_QUANTIFIED))
            }
            (false, NONE) => Err(self.error(file, node, NOMINAL_TRAIT)),
            (false, at) => Err(self.error(file, NodeId::from_index(at), PROJECTION_IMPL)),
        }
    }

    /// The node a projection use's lifetime needs are reported at: its
    /// self type when that is a qualified projection, else itself.
    fn projection_site(&self, file: u32, at: NodeId) -> NodeId {
        let ast = &self.k.files[file as usize].ast;
        match ast.node(at).kind {
            crate::syntax::Kind::Qualified { ty, .. }
                if matches!(ast.node(ty).kind, crate::syntax::Kind::Qualified { .. }) =>
            {
                ty
            }
            _ => at,
        }
    }

    /// Whether the aggregate uses of function pointer type `sig` meet
    /// their trait predicates in `owner` (regions aside).
    pub(super) fn pointer_wf(
        &mut self,
        owner: u32,
        sig: TyId,
        file: u32,
        node: NodeId,
    ) -> TResult<bool> {
        let mut uses: Vec<(u32, TyId)> = Vec::new();
        let mut stack = vec![sig];
        while let Some(t) = stack.pop() {
            match self.out.types.kind(t) {
                TyKind::Adt { def, targs, .. } => {
                    if !self.out.traits.preds_of(def).is_empty() {
                        uses.push((def, t));
                    }
                    stack.extend(self.out.types.list(targs).iter().copied());
                }
                TyKind::Function { params, result, .. } => {
                    stack.extend(self.out.types.list(params).iter().copied());
                    stack.push(result);
                }
                TyKind::Tuple(items) => stack.extend(self.out.types.list(items).iter().copied()),
                TyKind::Reference { referent: e, .. }
                | TyKind::Pointer { pointee: e, .. }
                | TyKind::Slice(e)
                | TyKind::Array { elem: e, .. }
                | TyKind::ArrayN { elem: e, .. } => stack.push(e),
                _ => {}
            }
        }
        if uses.is_empty() {
            return Ok(true);
        }
        let mark = self.out.types.mark();
        let held = self.uses_hold(owner, &uses, file, node);
        self.out.types.rollback(mark);
        held
    }

    fn uses_hold(
        &mut self,
        owner: u32,
        uses: &[(u32, TyId)],
        file: u32,
        node: NodeId,
    ) -> TResult<bool> {
        let env = self.assumptions(owner);
        for &(def, t) in uses {
            let TyKind::Adt { args, targs, .. } = self.out.types.kind(t) else {
                continue;
            };
            let targs: Vec<TyId> = self.out.types.list(targs).to_vec();
            let regions: Vec<Region> = self
                .out
                .types
                .list(args)
                .iter()
                .map(|&r| Region::from_raw(r))
                .collect();
            let preds: Vec<TraitRef> = self
                .out
                .traits
                .preds_of(def)
                .iter()
                .map(|p| p.tref)
                .collect();
            for p in preds {
                let goal = self.instantiate_pred(p, &targs, Some(&regions));
                let pr = self.instantiate_regions(p.args, Some(&regions));
                if !self.proves(&env, p.def, &goal, &pr, 0, file, node)? {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    /// Whether every checked predicate of nominal use `u` holds.
    fn use_holds(&mut self, owner: u32, file: u32, node: NodeId, u: &NominalUse) -> TResult<bool> {
        // Assumptions that interned their lists here are the caller's
        // scratch ([`Cx::nominal_traits`] rolls them back): the next use
        // states them again, where kept ones would name freed lists (a
        // body's first use under `impl<B: Node, C> Claims for With<B, C>
        // where Self: Kinds<FamilyOf<B>>`).
        let before = self.out.types.mark();
        let (env, scratch) = match self.proofs.env.take() {
            Some((o, env)) if o == owner => (env, false),
            _ => {
                let env = self.assumptions(owner);
                (env, self.out.types.grown(before))
            }
        };
        let held = self.use_holds_under(owner, &env, file, node, u);
        if self.proofs.needs.is_some() && !scratch {
            self.proofs.env = Some((owner, env));
        }
        held
    }

    /// Whether an associated equality the aggregate of failed nominal use
    /// `u` declares does not hold (`R = u8` of `Job<F, u8>` for `struct
    /// Job<F: FnOnce(bool) -> R, R>`).
    pub(super) fn use_equality_fails(
        &mut self,
        owner: u32,
        file: u32,
        node: NodeId,
        u: &NominalUse,
    ) -> TResult<bool> {
        let traits = &self.out.traits;
        let equalities: Vec<TraitRef> = traits
            .preds_of(u.def)
            .iter()
            .map(|p| p.tref)
            .filter(|p| traits.is_equality(p.def))
            .collect();
        if equalities.is_empty() {
            return Ok(false);
        }
        let env = self.assumptions(owner);
        for p in equalities {
            let goal = self.instantiate_pred(p, &u.targs, Some(&u.regions));
            let regions = self.instantiate_regions(p.args, Some(&u.regions));
            if !self.proves(&env, p.def, &goal, &regions, 0, file, node)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether nothing proves a quantified predicate of aggregate `def`
    /// under lifetime arguments `args` and type arguments `targs` in
    /// `owner`, whatever its lifetimes, for a use at `node` of `file`.
    pub(super) fn quantified_unproved(
        &mut self,
        owner: u32,
        (def, args, targs): (u32, List, List),
        (file, node): (u32, NodeId),
    ) -> bool {
        let (traits, types) = (&self.out.traits, &self.out.types);
        let quantified: Vec<TraitRef> = (traits.preds_of(def).iter())
            .map(|p| p.tref)
            .filter(|p| {
                traits.quantified_refs.contains_key(p) || super::quantified::ref_has_local(types, p)
            })
            .collect();
        if quantified.is_empty() {
            return false;
        }
        let regions: Vec<Region> = (types.list(args).iter())
            .map(|&r| Region::from_raw(r))
            .collect();
        let targs = types.list(targs).to_vec();
        let mark = self.out.types.mark();
        let env = self.assumptions(owner);
        let unproved = quantified.into_iter().any(|p| {
            let goal = self.instantiate_pred(p, &targs, Some(&regions));
            let own = self.instantiate_regions(p.args, Some(&regions));
            matches!(
                self.proves(&env, p.def, &goal, &own, 0, file, node),
                Ok(false)
            )
        });
        self.out.types.rollback(mark);
        unproved
    }

    /// Whether projection use `u` (its trait application) of `owner`
    /// holds under assumptions `env`.
    pub(super) fn projection_use_holds(
        &mut self,
        owner: u32,
        env: &[TraitRef],
        file: u32,
        node: NodeId,
        u: &NominalUse,
    ) -> TResult<bool> {
        self.use_holds_under(owner, env, file, node, u)
    }

    /// Whether assumed equality `a` (environment form) names in its value
    /// an own region of its quantifier that its inputs (lifetime and type
    /// arguments) do not, or, with `constrained`, name only as an input of
    /// a projection.
    pub(super) fn unmapped_value(&self, a: TraitRef, constrained: bool) -> bool {
        let types = &self.out.types;
        let Some((&value, inputs)) = types.list(a.targs).split_last() else {
            return false;
        };
        if !super::quantified::has_local(types, value) {
            return false;
        }
        let inputs = own_regions(types, (types.list(a.args), inputs), constrained, local_slot);
        own_regions(types, (&[], &[value]), false, local_slot)
            .iter()
            .any(|i| !inputs.contains(i))
    }

    /// Whether projection use `u` selects an assumed quantified equality
    /// of `env` whose value names an own region its inputs (lifetime and
    /// type arguments) do not.
    fn selects_unmapped(&mut self, env: &[TraitRef], u: &NominalUse) -> bool {
        let n = u.targs.len();
        let types = &self.out.types;
        let mut selected = env.iter().filter(|a| {
            a.def == u.member && {
                let x = types.list(a.targs);
                x.len() == n + 1
                    && x[..n]
                        .iter()
                        .zip(&u.targs)
                        .all(|(&p, &q)| super::assoc::same_erased(types, p, q))
            }
        });
        // Several make the projection ambiguous instead.
        match (selected.next().copied(), selected.next()) {
            (Some(a), None) => self.unmapped_value(a, false),
            _ => false,
        }
    }

    /// [`Cx::use_holds`] under assumptions `env`.
    fn use_holds_under(
        &mut self,
        owner: u32,
        env: &[TraitRef],
        file: u32,
        node: NodeId,
        u: &NominalUse,
    ) -> TResult<bool> {
        // Two assumed values for the projection make its written use
        // ambiguous ([`super::assoc::conflicting_equality`]).
        if u.member != NONE
            && self
                .out
                .traits
                .equated
                .get(&u.member)
                .is_some_and(|&n| n > 1)
        {
            let types = &self.out.types;
            let n = u.targs.len();
            let at = env.iter().position(|a| {
                let x = types.list(a.targs);
                a.def == u.member
                    && x.len() == n + 1
                    && x[..n]
                        .iter()
                        .zip(&u.targs)
                        .all(|(&p, &q)| super::assoc::same_erased(types, p, q))
            });
            if at.is_some_and(|at| self.conflicting_equality(env, at)) {
                return Err(self.error(
                    file,
                    NodeId::from_index(u.projection),
                    super::assoc::AMBIGUOUS_EQUALITY,
                ));
            }
        }
        // An assumed quantified value naming a lifetime of its binder that
        // its inputs do not is unmapped where the projection selects it
        // (rustc E0582 at the bound; the reference at the projection:
        // `<T as A<'x>>::Out` under `for<'a> T: A<'x, Out = &'a u8>`).
        if u.member != NONE
            && self.out.traits.unmapped_equated.contains_key(&u.member)
            && self.selects_unmapped(env, u)
        {
            return Err(self.error(file, NodeId::from_index(u.projection), UNMAPPED));
        }
        // A projection's use is its trait application itself.
        let preds: Vec<TraitRef> = match u.projection {
            NONE => self
                .out
                .traits
                .preds_of(u.def)
                .iter()
                .map(|p| p.tref)
                .collect(),
            _ => {
                let lifetimes = self
                    .out
                    .traits
                    .of_def
                    .get(&u.def)
                    .map_or(0, |&t| self.out.traits.decls[t as usize].lifetimes);
                let regions: Vec<u32> = (0..lifetimes).map(|i| Region::bound(0, i).raw()).collect();
                let terms: Vec<TyId> = self.params_of(u.def).iter().map(|p| p.term).collect();
                vec![TraitRef {
                    def: u.def,
                    args: self.out.types.intern_list(&regions),
                    targs: self.out.types.intern_list(&terms),
                }]
            }
        };
        for p in preds {
            let goal = self.instantiate_pred(p, &u.targs, Some(&u.regions));
            let regions = self.instantiate_regions(p.args, Some(&u.regions));
            if u.binders > 0 {
                let escaping = goal
                    .iter()
                    .any(|&t| escapes_in::<true>(&self.out.types, t, u.binders))
                    || self.out.types.list(p.args).iter().any(|&raw| {
                        let r = Region::from_raw(raw);
                        let r = match r.as_bound() {
                            Some((0, i)) => {
                                u.regions.get(i as usize).copied().unwrap_or(Region::STATIC)
                            }
                            _ => r,
                        };
                        r.as_bound().is_some_and(|(d, _)| d < u.binders)
                    });
                if escaping {
                    continue;
                }
            }
            // The goal as one of the declaration's own.
            let (goal, regions) = if u.binders > 0 {
                let goal: Vec<TyId> = goal
                    .iter()
                    .map(|&t| shift_out(&mut self.out.types, t, u.binders))
                    .collect();
                let regions = regions
                    .iter()
                    .map(|&r| super::declregions::free(r, u.binders).unwrap_or(r))
                    .collect();
                (goal, regions)
            } else {
                (goal, regions)
            };
            if u.projection != NONE && self.ambiguous_assumptions(env, p.def, &goal) {
                return Ok(false);
            }
            self.proofs.exact_families = u.projection != NONE && !self.proofs.use_site;
            let held = self.proves(env, p.def, &goal, &regions, 0, file, node);
            self.proofs.exact_families = false;
            if !held? {
                self.proofs.quantified_failure = self.out.traits.quantified_refs.contains_key(&p)
                    || super::quantified::ref_has_local(&self.out.types, &p);
                return Ok(false);
            }
        }
        // A family application's contract.
        if u.projection != NONE
            && u.member != NONE
            && !self.family_use_holds(owner, env, file, node, u)?
        {
            return Ok(false);
        }
        Ok(true)
    }

    /// Whether two assumptions of `env` apart only by lifetimes (in
    /// normal form) match goal `def` over `goal` up to regions: the
    /// projection's selection is ambiguous, reported at the projection
    /// before the owner's predicates are compared (reference
    /// `alternative-mixed`: `<T as A<'x>>::Out` under `T: A<'x>` and
    /// `for<'a> T: A<'a>`; also under `T: A<'x>, T: A<'y>`).
    fn ambiguous_assumptions(&mut self, env: &[TraitRef], def: u32, goal: &[TyId]) -> bool {
        let mut memo = FxMap::default();
        let mut key: Option<TyId> = None;
        let mut first: Option<TraitRef> = None;
        for &a in env {
            if a.def != def || self.out.types.list(a.targs).len() != goal.len() {
                continue;
            }
            let key = *key.get_or_insert_with(|| {
                let erased: Vec<TyId> = goal
                    .iter()
                    .map(|&t| erase_outer(&mut self.out.types, t, 0, &mut memo))
                    .collect();
                self.key_tuple(&erased)
            });
            let items: Vec<TyId> = self.out.types.list(a.targs).to_vec();
            let erased: Vec<TyId> = items
                .into_iter()
                .map(|t| erase_outer(&mut self.out.types, t, 0, &mut memo))
                .collect();
            if self.key_tuple(&erased) != key {
                continue;
            }
            let normal = self.alpha_normal(a);
            match first {
                None => first = Some(normal),
                Some(f) if f != normal => return true,
                Some(_) => {}
            }
        }
        false
    }

    /// Region arguments `args` of a template (over `bound(0, k)`) under
    /// `regions`, when given.
    pub(super) fn instantiate_regions(
        &self,
        args: List,
        regions: Option<&[Region]>,
    ) -> Vec<Region> {
        self.out
            .types
            .list(args)
            .iter()
            .map(|&raw| {
                let r = Region::from_raw(raw);
                match (r.as_bound(), regions) {
                    (Some((0, k)), Some(rs)) => {
                        rs.get(k as usize).copied().unwrap_or(Region::STATIC)
                    }
                    _ => r,
                }
            })
            .collect()
    }

    /// Predicate template `p`'s arguments under `args` (and lifetime
    /// arguments `regions`, when given).
    pub(super) fn instantiate_pred(
        &mut self,
        p: TraitRef,
        args: &[TyId],
        regions: Option<&[Region]>,
    ) -> Vec<TyId> {
        let items: Vec<TyId> = self.out.types.list(p.targs).to_vec();
        items
            .into_iter()
            .map(|t| {
                self.out.types.subst(
                    t,
                    Subst {
                        regions,
                        types: args,
                    },
                )
            })
            .collect()
    }

    /// Sets aside the projection uses queued by trait impl headers (a
    /// default argument's `<Self as Source>::Item`), by impl, for
    /// [`Cx::check_header_projections`].
    pub(super) fn split_header_projections(&mut self) {
        let queue = std::mem::take(&mut self.proofs.queue);
        for u in queue {
            if u.nominal.projection != NONE && self.out.traits.impl_of.contains_key(&u.owner) {
                self.proofs.header_uses.entry(u.owner).or_default().push(u);
            } else {
                self.proofs.queue.push(u);
            }
        }
        // Each trait's impls in index order, for [`Cx::impls_settled`].
        if !self.proofs.header_uses.is_empty() {
            for (at, i) in self.out.traits.impls.iter().enumerate() {
                self.proofs
                    .impls_of
                    .entry(i.tref.def)
                    .or_default()
                    .push(at as u32);
            }
        }
    }

    /// Checks trait impl `at`'s header projection uses under its
    /// assumptions before its members are compared with their trait's
    /// (`self-defaults/impl-missing`). A failure is final once the
    /// impls it could select are indexed ([`Cx::impls_settled`]);
    /// otherwise the use waits for
    /// [`Cx::check_trait_uses`]. What a proof requires of the impl's
    /// lifetimes is checked too (`forwarded-inputs/static-only`: `type
    /// Output = <&'a [u8] as Encode>::Output` over `impl Encode for
    /// &'static [u8]`). Scratch types roll back.
    pub(super) fn check_header_projections(&mut self, at: u32, self_def: u32) -> TResult<()> {
        let Some(uses) = self.proofs.header_uses.remove(&self_def) else {
            return Ok(());
        };
        // Every use is the impl's own: its assumptions are closed once,
        // rolled back with the proofs (once per use made an impl with N
        // projected members quadratic).
        let outer = self.out.types.mark();
        let env = self.assumptions(self_def);
        for u in uses {
            debug_assert_eq!(u.owner, self_def);
            let indexed = self.impls_settled(at, u.nominal.def);
            let mark = self.out.types.mark();
            let node = NodeId::from_index(u.node);
            let regions = !u.nominal.regions.is_empty()
                || (u.nominal.targs.iter()).any(|&t| self.out.types.has_regions(t));
            let outside = std::mem::replace(&mut self.proofs.needs, regions.then(Vec::new));
            let site = self.impl_projection_site(at, &u);
            let site = std::mem::replace(&mut self.proofs.site, site);
            let mut held = self.projection_use_holds(self_def, &env, u.file, node, &u.nominal);
            self.proofs.site = site;
            self.proofs.env = None;
            let needs = std::mem::replace(&mut self.proofs.needs, outside).unwrap_or_default();
            if matches!(held, Ok(true)) {
                held = self.check_needs(self_def, &needs).map(|()| true);
            }
            self.out.types.rollback(mark);
            match (held, indexed) {
                (Ok(true), _) => {}
                (Ok(false), true) => {
                    self.out.types.rollback(outer);
                    return Err(self.error(
                        u.file,
                        NodeId::from_index(u.nominal.projection),
                        PROJECTION_IMPL,
                    ));
                }
                (Ok(false), false) => self.proofs.queue.push(u),
                (Err(e), _) => {
                    self.out.types.rollback(outer);
                    return Err(e);
                }
            }
        }
        self.out.types.rollback(outer);
        Ok(())
    }

    /// Where the lifetime requirements of trait impl `at`'s own projection
    /// use `u` are reported: a header's at the trait or self type naming
    /// it, a definition's at the item when its declaration has bounds
    /// (whose goals the reference proves first), else at the projection.
    fn impl_projection_site(&self, at: u32, u: &TraitUse) -> (u32, u32, &'static str) {
        let i = &self.out.traits.impls[at as usize];
        let (_, node, item) = self.item_of(i.self_def);
        if u.node == node.index()
            && let ItemKind::Impl {
                trait_path: Some(path),
                ty,
                ..
            } = item.kind
        {
            let ast = &self.k.files[u.file as usize].ast;
            let named = ast.node(NodeId::from_index(u.nominal.projection)).span.lo;
            let at = match named < ast.node(ty).span.lo {
                true => path,
                false => ty,
            };
            return (u.file, at.index(), ARGUMENT_LIFETIME);
        }
        let bounded = (i.assoc_defined.iter())
            .find(|&&own| self.k.defs[own as usize].node == u.node)
            .and_then(|&own| self.declaration_of(own))
            .is_some_and(|decl| {
                let bits = self.out.records.assoc_bits.get(&decl).copied();
                !self.out.traits.preds_of(decl).is_empty()
                    || bits.unwrap_or(0) & !super::generics::SIZED_BOUND != 0
            });
        let site = match bounded {
            true => u.node,
            false => u.nominal.projection,
        };
        (u.file, site, super::assoc::LIFETIME)
    }

    /// Whether, while trait impl `at` is checked, every impl of
    /// `trait_def` and of the traits its indexed impls' predicates name
    /// is indexed (impls from `at` on are indexed only if made ready
    /// early).
    fn impls_settled(&self, at: u32, trait_def: u32) -> bool {
        let traits = &self.out.traits;
        let mut named = vec![trait_def];
        for &i in traits
            .by_trait
            .get(&trait_def)
            .map_or(&[][..], Vec::as_slice)
        {
            named.extend(
                traits
                    .preds_of(traits.impls[i as usize].self_def)
                    .iter()
                    .map(|p| p.tref.def),
            );
        }
        // Per named trait, its impls from `at` on (a suffix of its list).
        named.iter().all(|t| {
            let all = self.proofs.impls_of.get(t).map_or(&[][..], Vec::as_slice);
            all[all.partition_point(|&j| j < at)..]
                .iter()
                .all(|j| self.ready.impls.contains_key(j))
        })
    }

    /// Checks, once every predicate is recorded, each owner's queued
    /// uses and declared predicates in definition order, then the Drop
    /// impls' predicates.
    pub(super) fn check_trait_uses(&mut self) -> TResult<()> {
        self.proofs.ready = true;
        self.out.types.settled.kept =
            !(self.semantics || self.types_view || self.generic_semantics);
        let mut queue = std::mem::take(&mut self.proofs.queue);
        queue.sort_by_key(|u| u.owner);
        let mut owners: Vec<u32> = self.out.traits.pred_range.keys().copied().collect();
        owners.extend(self.out.traits.impls.iter().map(|i| i.self_def));
        owners.extend(queue.iter().map(|u| u.owner));
        self.projection_clause_owners(&mut owners);
        owners.extend(self.callable_declarations());
        self.callable_need_owners(&mut owners);
        owners.sort_unstable();
        owners.dedup();
        // The library's stated declarations need no proof. An item
        // type's constant has its uses under the root, which is no
        // source file's in a whole graph.
        queue.retain(|u| (u.file as usize) < self.k.files.len());
        owners.retain(|&o| {
            self.k.defs[o as usize].file != NONE
                || queue.binary_search_by_key(&o, |u| u.owner).is_ok()
        });
        let settled = self.unimplemented_projections(&queue)?;
        let copy_cover = self.source_copy_cover();
        let mut next = 0;
        let mut scratch = super::body::Scratch::default();
        for owner in owners {
            let mark = self.out.types.mark();
            let d = self.k.defs[owner as usize];
            let at = match d.file {
                NONE => (queue[next].file, queue[next].node),
                file => (file, d.node),
            };
            // A constant's or static's type is proved where its value is.
            self.proofs.site = match self.item_value(owner) {
                Some(value) => (at.0, value.index(), super::quantified::REQUIRED),
                None => (at.0, at.1, ARGUMENT_LIFETIME),
            };
            let site = self.proofs.site.1;
            self.proofs.needs = Some(Vec::new());
            self.proofs.owner = Some(owner);
            if next < queue.len() && queue[next].owner == owner {
                let env = self.assumptions(owner);
                self.proofs.env = Some((owner, env));
            }
            let of_impl = self.out.traits.impl_of.contains_key(&owner);
            let mut checked = Ok(());
            while checked.is_ok() && next < queue.len() && queue[next].owner == owner {
                let u = &queue[next];
                // An impl header's use at the type that names it
                // ([`Cx::trait_impl_header`]).
                if of_impl {
                    self.proofs.site.1 = u.node;
                }
                if !settled[next] {
                    checked = self.nominal_traits(
                        u.owner,
                        u.file,
                        NodeId::from_index(u.node),
                        &u.nominal,
                    );
                }
                next += 1;
            }
            self.proofs.site.1 = site;
            let checked = checked
                .and_then(|()| self.check_where_projections(owner))
                .and_then(|()| self.check_clause_subjects(owner))
                .and_then(|()| self.check_owner_preds(owner))
                .and_then(|()| self.callable_bounds_formed(owner))
                .map(|()| self.callable_bound_needs(owner))
                .and_then(
                    |()| match (copy_cover.as_ref(), self.out.traits.impl_of.get(&owner)) {
                        // A `no_core` crate's `impl Copy`.
                        (Some(cover), Some(&at)) => self.check_source_copy(at, cover),
                        _ => Ok(()),
                    },
                );
            let needs = self.proofs.needs.take().unwrap_or_default();
            self.proofs.env = None;
            self.proofs.owner = None;
            let needed = checked.is_ok();
            let checked = checked.and_then(|()| self.check_needs(owner, &needs));
            self.out.types.rollback(mark);
            if needed
                && checked.is_err()
                && !self.semantics
                && let Some(&at) = self.out.traits.impl_of.get(&owner)
            {
                self.impl_contracts_first(at)?;
            }
            // An earlier owner's projection use precedes a deferred
            // equality conflict ([`Cx::check_equality_conflicts`]).
            if let Err(e) = checked {
                if matches!(
                    e.message,
                    PROJECTION_IMPL | super::assoc::AMBIGUOUS_EQUALITY
                ) {
                    self.precedes_conflicts(owner, false);
                }
                return Err(e);
            }
            if let Some(&at) = self.out.traits.impl_of.get(&owner) {
                if self.semantics {
                    self.impl_requirement_goals(&mut scratch, at);
                    self.impl_super_instances(at);
                }
                self.check_member_requirements(at)?;
                self.check_const_param_impl(at)?;
                self.check_result_callables(at)?;
            }
        }
        self.conflict_first(Ok(()))?;
        for self_def in self.drops.impls.clone() {
            let Some(template) = self.drops.selfs.get(&self_def).map(|s| s.template) else {
                continue;
            };
            let mark = self.out.types.mark();
            let checked = self.check_drop_traits(self_def, template);
            self.out.types.rollback(mark);
            checked?;
        }
        self.check_source_drops()?;
        self.check_contracts_early()?;
        // A family application's lifetime contract at a use yields to
        // every owner's other needs and the impl method contracts (the
        // reference).
        match self.family_lifetime.take() {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    /// Reports the first queued projection use (an item signature's,
    /// field's, `const`/`static` type's or where clause's, in owner
    /// order) that no implementation proves, before any owner's other
    /// uses, predicates, impl requirements or lifetime needs: the
    /// reference proves them as it lowers the item types (`fn b(_: <W as
    /// A<u8>>::O)` after `fn a() where u8: C`, after `struct S<T: C>`'s
    /// use `S<u8>`, or an impl method's `Self::Output` with the impl's
    /// supertrait missing, `index-mut/missing-supertrait`). Only that
    /// failure is final here; a use that holds without lifetime needs is
    /// settled (its owner's turn skips it, the result, by queue index),
    /// and the others are checked again in their owner's turn, which
    /// keeps their needs and other errors in place.
    fn unimplemented_projections(&mut self, queue: &[TraitUse]) -> TResult<Vec<bool>> {
        let mut settled = vec![false; queue.len()];
        let mut start = 0;
        while start < queue.len() {
            let owner = queue[start].owner;
            let end = queue[start..]
                .iter()
                .position(|u| u.owner != owner)
                .map_or(queue.len(), |n| start + n);
            let (first, uses) = (start, &queue[start..end]);
            start = end;
            if !uses.iter().any(|u| u.nominal.projection != NONE)
                || self.k.defs[owner as usize].file == NONE
            {
                continue;
            }
            let mark = self.out.types.mark();
            let d = self.k.defs[owner as usize];
            let saved = (self.proofs.site, self.family_lifetime.take());
            self.proofs.site = (d.file, d.node, ARGUMENT_LIFETIME);
            self.proofs.needs = Some(Vec::new());
            self.proofs.owner = Some(owner);
            let env = self.assumptions(owner);
            self.proofs.env = Some((owner, env));
            let mut failed = None;
            for (at, u) in uses
                .iter()
                .enumerate()
                .filter(|(_, u)| u.nominal.projection != NONE)
            {
                let before = self.proofs.needs.as_ref().map_or(0, Vec::len);
                match self.nominal_traits(owner, u.file, NodeId::from_index(u.node), &u.nominal) {
                    Ok(()) => {
                        let after = self.proofs.needs.as_ref().map_or(0, Vec::len);
                        settled[first + at] = after == before && self.family_lifetime.is_none();
                    }
                    Err(e) if e.message == PROJECTION_IMPL => {
                        failed = Some(e);
                        break;
                    }
                    Err(_) => {}
                }
            }
            self.proofs.quantified_failure = false;
            self.proofs.needs = None;
            self.proofs.env = None;
            self.proofs.owner = None;
            (self.proofs.site, self.family_lifetime) = saved;
            self.out.types.rollback(mark);
            // One that does not precede a deferred equality conflict
            // leaves it to an earlier owner's.
            if let Some(e) = failed
                && self.precedes_conflicts(owner, true)
            {
                return Err(e);
            }
        }
        Ok(settled)
    }

    /// Whether predicate template `p` under `args` holds under `env`.
    fn holds_under(
        &mut self,
        env: &[TraitRef],
        p: TraitRef,
        args: &[TyId],
        node: NodeId,
        file: u32,
    ) -> TResult<bool> {
        let goal = self.instantiate_pred(p, args, None);
        let regions = self.instantiate_regions(p.args, None);
        self.proves(env, p.def, &goal, &regions, 0, file, node)
    }

    /// Whether `trait_def` over `goal` (and region arguments `regions`)
    /// holds under `env`, by an assumption or a unique impl whose
    /// conditions hold; while recording, what the proof requires of
    /// regions is recorded.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn proves(
        &mut self,
        env: &[TraitRef],
        trait_def: u32,
        goal: &[TyId],
        regions: &[Region],
        depth: u32,
        file: u32,
        node: NodeId,
    ) -> TResult<bool> {
        // Each query has its own budget: work across unrelated uses grows
        // with the crate, not with one proof's search.
        let condition = std::mem::take(&mut self.proofs.condition);
        if depth == 0 {
            self.proofs.work = 0;
        }
        self.proofs.work += 1;
        if self.proofs.work > MAX_WORK {
            return Err(self.error(file, node, EXHAUSTED));
        }
        if depth > DEPTH {
            return Err(self.error(file, node, EXHAUSTED));
        }
        if self.out.traits.is_equality(trait_def) {
            return Ok(self.equality_holds(env, trait_def, goal, regions));
        }
        // A projection in the goal is its definition where one applies;
        // a rigid one stays. While lifetime requirements are recorded,
        // the definition keeps the goal's regions (an erased `'static`
        // would hold any bound: `where Self::Out: Need<'a>`).
        let normalized: Vec<TyId>;
        let raw = if goal.iter().any(|&t| self.out.types.has_projections(t)) {
            let keep = self.proofs.needs.is_some();
            normalized = goal
                .iter()
                .map(|&t| match keep {
                    true => self.normalize_keeping(t, env),
                    false => self.normalize_assuming(t, env),
                })
                .collect();
            &normalized[..]
        } else {
            goal
        };
        if depth > 0 && self.records(trait_def, raw, regions) {
            return Ok(true);
        }
        if regions.is_empty()
            && let Some(far) = self.lifetimes_seen()
            && self.out.types.is_known(trait_def, raw, far)
        {
            return Ok(true);
        }
        self.proofs.condition = condition;
        if depth > 0 || !self.proofs.stack.is_empty() {
            return self.proves_normal(env, trait_def, raw, regions, depth, (file, node));
        }
        let search = &mut self.proofs.provisional;
        (search.mixed, search.crossed) = (false, false);
        let recorded = self.proofs.needs.as_ref().map_or(0, Vec::len);
        let held = self.proves_normal(env, trait_def, raw, regions, depth, (file, node))?;
        if !self.asks_fulfillment(held, raw) {
            return Ok(held);
        }
        self.proofs
            .needs
            .iter_mut()
            .for_each(|n| n.truncate(recorded));
        self.fulfills(env, (trait_def, raw, regions), (file, node))
    }

    /// [`Cx::proves`] of goal `raw` in normal form. A proof's key: the
    /// tuple of `items`, which the plain types view never lists unless
    /// something else interns it (the reference's table has none,
    /// `source-field-autorefs`).
    fn key_tuple(&mut self, items: &[TyId]) -> TyId {
        match self.types_view {
            true => self.out.types.key_tuple(items),
            false => self.out.types.tuple(items),
        }
    }

    fn proves_normal(
        &mut self,
        env: &[TraitRef],
        trait_def: u32,
        raw: &[TyId],
        regions: &[Region],
        depth: u32,
        (file, node): (u32, NodeId),
    ) -> TResult<bool> {
        let exact = std::mem::take(&mut self.proofs.exact_families);
        let condition = std::mem::take(&mut self.proofs.condition);
        let mut memo = FxMap::default();
        let deep = self.proofs.use_site;
        let mut erase = |types: &mut Types, t: TyId| match deep {
            true => erase_deep(types, t, &mut memo),
            false => erase_outer(types, t, 0, &mut memo),
        };
        let goal: Vec<TyId> = raw.iter().map(|&t| erase(&mut self.out.types, t)).collect();
        let goal_tuple = self.key_tuple(&goal);
        // An opaque `Self` meets its published bounds first, as the body
        // solver's selection does; at a LowIR use the bound's regions are
        // the goal's ([`Cx::opaque_proves`]).
        if deep
            && self.proofs.needs.is_some()
            && !self.semantics
            && self.opaque_proves(
                env,
                (trait_def, raw),
                &goal,
                regions,
                !self.proofs.probing,
                deep,
            )
        {
            return Ok(true);
        }
        for a in env.iter().filter(|a| a.def == trait_def) {
            // A region-free atomic `Self` erases to itself, so it matches
            // only an equal one: others are skipped before any erasure (an
            // impl's N member bounds `<T as Ai>::Out: B` under its N closed
            // results were N^2 erasures).
            let types = &self.out.types;
            let x = types.list(a.targs);
            if let (Some(&c), Some(&g)) = (x.first(), goal.first())
                && c != g
                && !types.has_regions(c)
                && matches!(
                    types.kind(c),
                    TyKind::Projection { .. }
                        | TyKind::Param { .. }
                        | TyKind::Prim(_)
                        | TyKind::Never
                )
            {
                continue;
            }
            let items: Vec<TyId> = x.to_vec();
            // Item by item, `Self` first (most assumptions differ there).
            let matched = items.len() == goal.len()
                && items.iter().zip(&goal).all(|(&t, &g)| {
                    let t = erase(&mut self.out.types, t);
                    match_erased(&mut self.out.types, t, g, &[], &mut [])
                })
                && !(exact
                    && items
                        .iter()
                        .zip(raw)
                        .any(|(&t, &g)| family_arguments_differ(&self.out.types, t, g)));
            // An elaborated premise on a family projection meets no impl
            // condition (the reference, [`super::familycond`]).
            if matched && condition && self.elaborated_family_premise(*a) {
                continue;
            }
            if matched {
                if self.proofs.needs.is_some() {
                    let (a, before) = (*a, self.proofs.needs.as_ref().map_or(0, Vec::len));
                    self.assumption_needs(a, raw, regions, deep);
                    if self.proofs.assumed_free
                        && matches!(
                            raw.first().map(|&t| self.out.types.kind(t)),
                            Some(TyKind::Param { .. })
                        )
                    {
                        self.free_own_regions(before);
                    }
                }
                return Ok(true);
            }
        }
        // An object `Self` meets its principal's closure as a quantified
        // assumption (`static-membership`): `dyn for<'a> T<'a>` proves
        // `T<'x>` for any `'x`, `dyn T<'static>` only `T<'static>`.
        if let Some(&s) = raw.first()
            && matches!(self.out.types.kind(s), TyKind::Dynamic { .. })
        {
            for a in self
                .object_bounds(s, true, env)
                .iter()
                .copied()
                .filter(|a| a.def == trait_def)
            {
                let items: Vec<TyId> = self.out.types.list(a.targs).to_vec();
                let matched = items.len() == goal.len()
                    && items.iter().zip(&goal).all(|(&t, &g)| {
                        let t = erase(&mut self.out.types, t);
                        match_erased(&mut self.out.types, t, g, &[], &mut [])
                    });
                if matched {
                    if self.proofs.needs.is_some() {
                        self.assumption_needs(a, raw, regions, deep);
                        self.object_outlives_needs(trait_def, s, regions);
                    }
                    return Ok(true);
                }
            }
        }
        // An opaque `Self` meets its bounds' closure (`-> W<impl E>` for
        // `struct W<T: E>`).
        let record = self.proofs.needs.is_some();
        if self.opaque_proves(env, (trait_def, raw), &goal, regions, record, deep) {
            return Ok(true);
        }
        // A `no_core` crate's builtin language traits hold by their rules
        // ([`super::Typed::builtin_lang_holds`]).
        if let Some(holds) = self.out.builtin_lang_holds(trait_def, raw[0]) {
            // A coroutine's argument is the one type it is resumed with.
            if self.proofs.needs.is_some()
                && let Some(input) = self.out.marked_resume(trait_def, raw[0])
            {
                self.relate(input, raw[1], &[], &mut [], None);
            }
            // The projection of a `?Sized` associated type has the sized
            // bit of any.
            let sized = self.out.traits.lang_of(trait_def) == Some(super::traits::Lang::Sized);
            return Ok(holds && (!sized || self.tail_sized_here(raw[0])));
        }
        // A source core's function items, pointers and closures.
        if let Some(holds) = self.source_callable_proves(trait_def, raw) {
            return Ok(holds);
        }
        if let Some((holds, future)) = self.async_callable_proves(trait_def, raw) {
            let known = self.suspension().future;
            let (Some(future), Some(known), true) = (future, known, holds) else {
                return Ok(holds);
            };
            let depth = depth + 1;
            return self.proves(env, known.future_def, &[future], &[], depth, file, node);
        }
        // rustc's own `Copy` and `Clone` of tuples, pattern types and
        // functions ([`Body::builtin_copy_clone`](super::body::Body)).
        if let Some(
            super::traits::Lang::Copy
            | super::traits::Lang::Clone
            | super::traits::Lang::TrivialClone,
        ) = self.out.traits.lang_of(trait_def)
        {
            let parts: Option<Vec<TyId>> = match self.out.types.kind(raw[0]) {
                TyKind::Tuple(items) => Some(self.out.types.list(items).to_vec()),
                TyKind::Pattern { base, .. } => Some(vec![base]),
                TyKind::Function { .. } | TyKind::FnItem { .. } => Some(Vec::new()),
                // A closure's environment fields once capture
                // analysis states them; until then it holds for now
                // (a wait).
                TyKind::Closure { id, targs, .. } => {
                    match self.out.types.closures[id as usize].copy_fields {
                        true => {
                            let fields = self.out.types.closure_fields(id, targs);
                            Some(self.out.types.list(fields).to_vec())
                        }
                        false => {
                            self.closure_owed.waits += 1;
                            Some(Vec::new())
                        }
                    }
                }
                _ => None,
            };
            if let Some(parts) = parts {
                for t in parts {
                    if !self.proves(env, trait_def, &[t], &[], depth + 1, file, node)? {
                        return Ok(false);
                    }
                }
                return Ok(true);
            }
        }
        let auto = self.out.traits.is_auto(trait_def);
        if auto && self.proofs.step.is_none() && self.auto_proved(trait_def, raw[0]) {
            return Ok(true);
        }
        if let Some(at) = self
            .proofs
            .stack
            .iter()
            .position(|g| *g == (trait_def, goal_tuple))
        {
            // A cycle of auto trait goals is coinductive: it holds.
            let traits = &self.out.traits;
            let holds = (self.proofs.stack[at..].iter()).all(|g| traits.is_auto(g.0));
            match holds {
                true => self.proofs.cycles = Some(self.proofs.cycles.map_or(at, |c| c.min(at))),
                false => self.proofs.provisional.mixed = true,
            }
            return Ok(holds);
        }
        // The library's comparison implementations.
        if let Some(held) =
            self.cmp_library_proves(env, trait_def, raw, regions, depth, (file, node))?
        {
            return Ok(held);
        }
        // Its primitive operator implementations (`struct S<T:
        // Add<Output = T>>` at `S<u8>`, `where u8: Shl<u8>`).
        if self.library_primitive_holds(trait_def, raw) {
            return Ok(true);
        }
        let structural = auto && !self.relevant_auto_impl(trait_def, goal[0])?;
        let entered = self.enter_proof((trait_def, goal_tuple));
        let held = match structural {
            true => self.auto_proves(env, trait_def, raw[0], depth, file, node),
            // An alias holds by its bounds (nothing implements it).
            false if self.is_trait_alias(trait_def) => {
                self.alias_proves(env, trait_def, raw, depth, (file, node))
            }
            false => self.impl_proves(
                env,
                trait_def,
                (raw, regions),
                goal_tuple,
                depth,
                file,
                node,
            ),
        };
        let held = match held {
            Ok(false) if !structural => {
                self.alias_bound_proves(env, trait_def, (raw, &goal), regions, depth, (file, node))
            }
            held => held,
        };
        let goal = auto.then_some((trait_def, raw[0]));
        let plain = self.leave_proof(env, entered, goal, matches!(held, Ok(true)));
        let search = &self.proofs.provisional;
        if plain
            && !(auto || exact || search.mixed || search.crossed)
            && regions.is_empty()
            && self.out.types.are_settled(raw)
            && let Some(far) = self.lifetimes_seen()
            && !assumes_global(&self.out.types, env)
        {
            self.out.types.set_known(trait_def, raw, far);
        }
        held
    }

    /// How far a proof that starts here looks at lifetimes; `None` in one
    /// that answers for its place only.
    fn lifetimes_seen(&self) -> Option<Lifetimes> {
        let p = &self.proofs;
        if p.step.is_some()
            || p.exact_families
            || p.probing
            || p.method_predicates
            || p.dispatch.is_some()
        {
            return None;
        }
        Some(match (&p.needs, p.use_site) {
            (None, _) => Lifetimes::Ignored,
            (Some(_), false) => Lifetimes::Declared,
            (Some(_), true) => Lifetimes::Used,
        })
    }

    /// Whether auto trait `trait_def` of `ty` is proved, or proved leaning
    /// on a goal still on the stack ([`super::provisional`]), which an
    /// ordinary trait may use.
    fn auto_proved(&mut self, trait_def: u32, ty: TyId) -> bool {
        self.forget_rolled();
        if self.proofs.auto_proved.contains(&(ty, trait_def)) {
            return true;
        }
        let generation = self.out.types.rollbacks();
        let Some(at) = (self.proofs.provisional).leans_on((trait_def, ty), generation) else {
            return false;
        };
        let traits = &self.out.traits;
        if !self.proofs.stack[at..].iter().all(|g| traits.is_auto(g.0)) {
            self.proofs.provisional.crossed = true;
        }
        self.proofs.cycles = Some(self.proofs.cycles.map_or(at, |c| c.min(at)));
        true
    }

    /// Proves `Copy` for a field of `Copy` impl `subject` when the fast
    /// structural check in [`Cx::check_source_copy`] cannot certify it
    /// (composite, conditional, lifetime-constrained, or supertrait-implied
    /// bounds), reusing the normal proof stack API, preserving required
    /// lifetime facts on success, and propagating errors such as overflow.
    pub(super) fn prove_source_copy_field(
        &mut self,
        env: &[TraitRef],
        copy: u32,
        subject: TyId,
        field: TyId,
        file: u32,
        node: NodeId,
    ) -> TResult<bool> {
        let mut memo = FxMap::default();
        let erased = erase_outer(&mut self.out.types, subject, 0, &mut memo);
        let guard = (copy, self.key_tuple(&[erased]));
        let entered = self.enter_proof(guard);
        let norm = if self.proofs.needs.is_some() {
            self.normalize_keeping(field, env)
        } else {
            self.normalize_assuming(field, env)
        };
        let recorded = self.proofs.needs.as_ref().map_or(0, Vec::len);
        let res = self.proves(env, copy, &[norm], &[], 0, file, node);
        let held = matches!(res, Ok(true));
        if !held && let Some(needs) = self.proofs.needs.as_mut() {
            needs.truncate(recorded);
        }
        self.leave_proof(env, entered, None, held);
        res
    }

    fn enter_proof(&mut self, goal: (u32, TyId)) -> EnteredProof {
        self.proofs.stack.push(goal);
        EnteredProof {
            mark: (self.proofs.provisional).mark(self.out.types.rollbacks()),
            outer: self.proofs.cycles.take(),
            waits: self.proof_waits(),
        }
    }

    /// What a proof may leave beside its outcome: leaked opaque types and
    /// closures it waited on, and the lifetime requirements it recorded.
    fn proof_waits(&self) -> (usize, u32, usize) {
        (
            self.leaks.found.len(),
            self.closure_owed.waits,
            self.proofs.needs.as_ref().map_or(0, Vec::len),
        )
    }

    /// Takes the last goal, `held` or not, off the stack: what leaned on
    /// it is proved with it, waits for the goal it leans on, or is
    /// discarded. `goal` is the goal of an auto trait. Returns whether the
    /// goal holds by itself, its proof leaving nothing beside it.
    fn leave_proof(
        &mut self,
        env: &[TraitRef],
        entered: EnteredProof,
        goal: Option<(u32, TyId)>,
        held: bool,
    ) -> bool {
        self.proofs.stack.pop();
        let own = self.proofs.stack.len();
        let leaned = self.proofs.cycles.filter(|&c| c < own);
        self.proofs.cycles = match (entered.outer, leaned) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        let mark = (self.proofs.provisional)
            .mark(self.out.types.rollbacks())
            .min(entered.mark);
        let plain = held && self.proofs.step.is_none() && self.proof_waits() == entered.waits;
        match (goal, leaned) {
            (Some(goal), Some(lowest)) if plain && !self.out.types.has_regions(goal.1) => {
                self.proofs.provisional.keep(mark, goal, lowest);
            }
            (_, None) if plain => {
                let types = &self.out.types;
                let global = |t: TyId| {
                    !types.has_params(t) && !types.has_regions(t) && !types.has_projections(t)
                };
                let mut settled: Vec<(TyId, u32)> = Vec::new();
                let mut settle = |(def, ty): (u32, TyId)| {
                    if global(ty) {
                        settled.push((ty, def));
                    }
                };
                goal.into_iter().for_each(&mut settle);
                self.proofs.provisional.settle(mark, settle);
                // (An assumption of a global type could decide one.)
                if !settled.is_empty() && !assumes_global(types, env) {
                    self.forget_rolled();
                    let top = settled.iter().map(|&(ty, _)| ty).max().unwrap_or(0);
                    self.proofs.auto_top = self.proofs.auto_top.max(top);
                    self.proofs.auto_proved.extend(settled);
                }
            }
            _ => self.proofs.provisional.discard(mark),
        }
        plain && leaned.is_none()
    }

    /// Whether rigid projection `raw[0]` meets goal `trait_def` over `raw`
    /// (`goal` erased) by an item bound of its associated type or a
    /// where-clause of its trait on that type, instantiated over the
    /// projection's arguments, its trait application holding in turn
    /// (rustc's alias-bound candidate). The assumptions hold such bounds
    /// two levels deep ([`Cx::close_results`]); a longer chain is proved
    /// here, after every other candidate failed, so no proof that holds
    /// otherwise interns more (`<<<<<&'b T as P<'a>>::Value as A<'a>>::Out
    /// as A<'a>>::Out as A<'a>>::Out as A<'a>>::Out` for `type Out:
    /// A<'a>`).
    fn alias_bound_proves(
        &mut self,
        env: &[TraitRef],
        trait_def: u32,
        (raw, goal): (&[TyId], &[TyId]),
        regions: &[Region],
        depth: u32,
        (file, node): (u32, NodeId),
    ) -> TResult<bool> {
        let Some(&s) = raw.first() else {
            return Ok(false);
        };
        let TyKind::Projection {
            def,
            owner,
            args,
            targs,
        } = self.out.types.kind(s)
        else {
            return Ok(false);
        };
        let (bounds, applied) = self.out.alias_bounds(s, trait_def);
        if bounds.is_empty() {
            return Ok(false);
        }
        let items: Vec<TyId> = self.out.types.list(targs).to_vec();
        let parent: Vec<Region> = self
            .out
            .types
            .list(args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        let mut memo = FxMap::default();
        // The parent application is the trait part (a family's own
        // arguments follow it).
        let (nr, nt) = self.out.types.family_split(def, args, targs);
        let (trait_regions, trait_items) = (&parent[..nr], &items[..nt]);
        for b in bounds {
            let mut instance = match applied {
                true => self.out.types.list(b.targs).to_vec(),
                false => self.instantiate_pred(b, &items, Some(&parent)),
            };
            if instance.len() != goal.len() {
                continue;
            }
            if instance[1..]
                .iter()
                .any(|&t| self.out.types.has_projections(t))
            {
                let keep = self.proofs.needs.is_some();
                for t in &mut instance[1..] {
                    *t = match keep {
                        true => self.normalize_keeping(*t, env),
                        false => self.normalize_assuming(*t, env),
                    };
                }
            }
            let matched = instance.iter().zip(goal).all(|(&t, &g)| {
                let t = match self.proofs.use_site {
                    true => erase_deep(&mut self.out.types, t, &mut memo),
                    false => erase_outer(&mut self.out.types, t, 0, &mut memo),
                };
                match_erased(&mut self.out.types, t, g, &[], &mut [])
            });
            if !matched {
                continue;
            }
            // The parent application's `Self` is the projection's own,
            // strictly smaller and already normal: a chain recurses once
            // per level without spending nesting depth or normalizing
            // again (rustc and the reference accept 96 levels).
            self.proofs.work += 1;
            if self.proofs.work > MAX_WORK {
                return Err(self.error(file, node, EXHAUSTED));
            }
            let types = &self.out.types;
            let plain = parent.is_empty() && !items.iter().any(|&t| types.has_regions(t));
            let key = (owner, items.as_slice().into());
            if !(plain && self.alias_proved(env).contains_key(&key)) {
                let (recorded, cycles) =
                    (self.proofs.needs.as_ref().map(Vec::len), self.proofs.cycles);
                if !self.proves_normal(
                    env,
                    owner,
                    trait_items,
                    trait_regions,
                    depth,
                    (file, node),
                )? {
                    continue;
                }
                // Only a proof that recorded nothing and leaned on no
                // unfinished goal holds wherever these assumptions do.
                if plain
                    && recorded.is_some()
                    && self.proofs.needs.as_ref().map(Vec::len) == recorded
                    && self.proofs.cycles == cycles
                {
                    self.alias_proved(env).insert(key, ());
                    self.proofs.alias_top =
                        items.iter().fold(self.proofs.alias_top, |m, &t| m.max(t));
                }
            }
            if self.proofs.needs.is_some() {
                let bound_regions: Vec<u32> = match applied {
                    true => self.out.types.list(b.args).to_vec(),
                    false => self
                        .instantiate_regions(b.args, Some(&parent))
                        .iter()
                        .map(|r| r.raw())
                        .collect(),
                };
                let a = TraitRef {
                    def: trait_def,
                    args: self.out.types.intern_list(&bound_regions),
                    targs: self.out.types.intern_list(&instance),
                };
                self.assumption_needs(a, raw, regions, self.proofs.use_site);
            }
            return Ok(true);
        }
        Ok(false)
    }

    /// Whether auto trait `trait_def` has an impl that may name `ty`'s
    /// head (rustc's relevant impls): a blanket one, or one of that head.
    fn relevant_auto_impl(&mut self, trait_def: u32, ty: TyId) -> TResult<bool> {
        let head = super::traits::head_key(&self.out.types, ty);
        self.ready_trait_for(trait_def, head)?;
        Ok(self.out.traits.relevant(trait_def, head))
    }

    /// Auto trait `trait_def` of `ty`, a type no relevant impl names:
    /// rustc's structural candidate (the body solver's
    /// `auto_components`). Each component meets it: elements, referents,
    /// pointees and an aggregate's fields under its regions and types,
    /// so a component's impl requires what it says of them (`impl A for
    /// W<'static>` makes `S<'a>(W<'a>)` need `'a: 'static`); one an impl
    /// may name, a parameter or a projection is a goal of its own.
    fn auto_proves(
        &mut self,
        env: &[TraitRef],
        trait_def: u32,
        ty: TyId,
        depth: u32,
        file: u32,
        node: NodeId,
    ) -> TResult<bool> {
        let outer = self.proofs.cycles.take();
        let held = self.auto_walk(env, trait_def, ty, depth, file, node);
        self.proofs.cycles = match (outer, self.proofs.cycles) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        held
    }

    /// [`Cx::auto_proves`]' walk. A component overflows rustc's
    /// recursion limit as the body solver's does: a global goal is one
    /// query, so a global component of another one starts afresh. A
    /// proof that holds settles its global components for later ones
    /// (`struct G{i}(W<S{i}>)` over a chain of N aggregates is linear).
    fn auto_walk(
        &mut self,
        env: &[TraitRef],
        trait_def: u32,
        ty: TyId,
        depth: u32,
        file: u32,
        node: NodeId,
    ) -> TResult<bool> {
        use super::autoproof::{AUTO_COMPONENTS, AUTO_DEPTH};
        let keep = self.proofs.needs.is_some();
        let global = |types: &Types, t: TyId| {
            !types.has_params(t) && !types.has_regions(t) && !types.has_projections(t)
        };
        self.forget_rolled();
        let first = if global(&self.out.types, ty) {
            AUTO_DEPTH
        } else {
            AUTO_DEPTH + 1
        };
        let mut seen: FxMap<TyId, ()> = FxMap::default();
        let mut stack = vec![(ty, first)];
        let mut kids: Vec<TyId> = Vec::new();
        let waits = self.leaks.found.len();
        let closure_waits = self.closure_owed.waits;
        // The heads of the types the assumptions say meet the trait: a
        // component of such a head is a goal of its own, which an
        // assumption may decide (`where W<T>: Send` proves `(W<T>,)`).
        let assumed: Vec<u64> = {
            let types = &self.out.types;
            env.iter()
                .filter(|a| a.def == trait_def)
                .filter_map(|a| {
                    types
                        .list(a.targs)
                        .first()
                        .and_then(|&s| super::traits::head_key(types, s))
                })
                .collect()
        };
        while let Some((t, room)) = stack.pop() {
            if room == 0 || seen.len() > AUTO_COMPONENTS {
                return Ok(false);
            }
            if seen.insert(t, ()).is_some()
                || self.proofs.step.is_none() && self.proofs.auto_proved.contains(&(t, trait_def))
            {
                continue;
            }
            let kind = self.out.types.kind(t);
            let rigid = matches!(kind, TyKind::Param { .. } | TyKind::Projection { .. });
            // A pointer a library implementation of a builtin auto trait
            // decides is a goal of its own, decided by that rule.
            let rule = self
                .builtin_auto(trait_def)
                .and_then(|i| super::autotraits::library_rule(i, kind));
            let named = !assumed.is_empty()
                && super::traits::head_key(&self.out.types, t)
                    .is_some_and(|k| assumed.contains(&k));
            if t != ty
                && (rigid || rule.is_some() || named || self.relevant_auto_impl(trait_def, t)?)
            {
                if !self.proves(env, trait_def, &[t], &[], depth + 1, file, node)? {
                    return Ok(false);
                }
                continue;
            }
            if let Some(rule) = rule {
                use super::autotraits::Rule;
                let held = match rule {
                    Rule::Fails => false,
                    Rule::Holds => true,
                    Rule::Pointee(index) => {
                        let pointee = super::autotraits::pointee(kind);
                        let other = self.auto_def(index);
                        self.proves(env, other, &[pointee], &[], depth + 1, file, node)?
                    }
                };
                if !held {
                    return Ok(false);
                }
                continue;
            }
            kids.clear();
            if let TyKind::Closure { id, targs, .. } = self.out.types.kind(t) {
                kids = self.closure_components(id, targs);
            }
            let types = &self.out.types;
            match types.kind(t) {
                TyKind::Tuple(list) => kids.extend_from_slice(types.list(list)),
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                    kids.push(elem)
                }
                TyKind::Pointer { pointee: e, .. } | TyKind::Reference { referent: e, .. } => {
                    kids.push(e)
                }
                TyKind::Adt { def, targs, .. } if def == self.out.records.phantom_data => {
                    kids.extend_from_slice(types.list(targs));
                }
                TyKind::Adt { def, args, targs } => {
                    let Some(&at) = self.out.records.of_def.get(&def) else {
                        continue;
                    };
                    let regions: Vec<Region> = types
                        .list(args)
                        .iter()
                        .map(|&r| Region::from_raw(r))
                        .collect();
                    let targs: Vec<TyId> = types.list(targs).to_vec();
                    let a = self.out.records.adts[at as usize];
                    for v in a.first..a.first + a.count {
                        kids.extend(self.out.records.variant_fields(v).iter().map(|f| f.ty));
                    }
                    for f in kids.iter_mut() {
                        *f = self.out.types.subst(
                            *f,
                            Subst {
                                regions: Some(&regions),
                                types: &targs,
                            },
                        );
                        if self.out.types.has_projections(*f) {
                            *f = match keep {
                                true => self.normalize_keeping(*f, env),
                                false => self.normalize_assuming(*f, env),
                            };
                        }
                    }
                }
                TyKind::Param { .. } | TyKind::Projection { .. } => return Ok(false),
                // An opaque type meets it as its hidden type does.
                TyKind::Opaque { id, args, targs } => {
                    match self.leaked_hidden(trait_def, id, (args, targs)) {
                        super::autotraits::Leaked::Hidden(hidden) => kids.push(hidden),
                        super::autotraits::Leaked::Fails => return Ok(false),
                        super::autotraits::Leaked::Holds => {}
                    }
                }
                TyKind::Dynamic { .. } if !self.out.object_meets_auto(trait_def, t) => {
                    return Ok(false);
                }
                _ => {}
            }
            if self.records_parts(trait_def, &kids) {
                continue;
            }
            let types = &self.out.types;
            let parent = global(types, t);
            for &k in kids.iter().rev() {
                let fresh = !parent && global(types, k);
                stack.push((k, if fresh { AUTO_DEPTH } else { room - 1 }));
            }
        }
        // Held under no unfinished goal and no assumption of a global
        // type (which could decide a global component).
        let own = self.proofs.stack.len().saturating_sub(1);
        let assumed = assumes_global(&self.out.types, env);
        if self.proofs.cycles.is_none_or(|c| c >= own)
            && self.proofs.step.is_none()
            && !assumed
            && self.leaks.found.len() == waits
            && self.closure_owed.waits == closure_waits
        {
            self.forget_rolled();
            let types = &self.out.types;
            for t in seen.into_keys().filter(|&t| global(types, t)) {
                self.proofs.auto_top = self.proofs.auto_top.max(t);
                self.proofs.auto_proved.insert((t, trait_def));
            }
        }
        Ok(true)
    }

    /// Whether closed type `x` unsizes to `object` whatever the regions are
    /// ([`DeclProofs::object_proved`]).
    pub(super) fn object_is_proved(&mut self, x: TyId, object: TyId) -> bool {
        self.forget_rolled();
        self.proofs.object_proved.contains(&(x, object))
    }

    /// Notes [`Cx::object_is_proved`].
    pub(super) fn note_object_proved(&mut self, x: TyId, object: TyId) {
        self.forget_rolled();
        self.proofs.auto_top = self.proofs.auto_top.max(x).max(object);
        self.proofs.object_proved.insert((x, object));
    }

    /// Drops the types a rollback forgot from the caches of proofs.
    fn forget_rolled(&mut self) {
        if let Some(rolled) = self.out.types.take_rolled() {
            if rolled <= self.proofs.auto_top {
                self.proofs.auto_proved.retain(|&(t, _)| t < rolled);
                (self.proofs.object_proved).retain(|&(x, object)| x.max(object) < rolled);
                self.proofs.auto_top = rolled.saturating_sub(1);
            }
            if rolled <= self.proofs.alias_top {
                self.proofs.alias_proved.clear();
                self.proofs.alias_env.clear();
                self.proofs.alias_top = 0;
            }
        }
    }

    /// [`DeclProofs::alias_proved`] for assumptions `env` (forgotten
    /// when they differ or a rollback passed its types).
    fn alias_proved(&mut self, env: &[TraitRef]) -> &mut FxMap<(u32, Box<[TyId]>), ()> {
        self.forget_rolled();
        let types = &self.out.types;
        let (mut key, mut top) = (Vec::with_capacity(self.proofs.alias_env.len()), 0);
        for a in env {
            let (args, targs) = (types.list(a.args), types.list(a.targs));
            key.extend([a.def, args.len() as u32]);
            key.extend_from_slice(args);
            key.push(targs.len() as u32);
            key.extend_from_slice(targs);
            top = targs.iter().fold(top, |m, &t| m.max(t));
        }
        if key != self.proofs.alias_env {
            self.proofs.alias_proved.clear();
            self.proofs.alias_env = key;
            self.proofs.alias_top = top;
        }
        &mut self.proofs.alias_proved
    }

    /// What matching assumption `a` to `goal` (with region arguments
    /// `regions`) requires: the two equal region by region. At a use
    /// (`alias`), an assumption on a projection is its alias bound
    /// (rustc's `item_bounds` instantiated with the goal's own alias
    /// arguments): the regions its projection names are the goal
    /// projection's, the use's slots, which the region check ties to the
    /// use's values (`projected-receivers/static-escape`: the receiver).
    fn assumption_needs(&mut self, a: TraitRef, goal: &[TyId], regions: &[Region], alias: bool) {
        // A quantified assumption's own regions are the goal's.
        let a = self.instantiate_quantified(a, goal, regions);
        let items: Vec<TyId> = self.out.types.list(a.targs).to_vec();
        let mut own: Vec<(Region, Region)> = Vec::new();
        if alias
            && let (Some(&t), Some(&g)) = (items.first(), goal.first())
            && let (
                TyKind::Projection { def, args, .. },
                TyKind::Projection {
                    def: d, args: b, ..
                },
            ) = (self.out.types.kind(t), self.out.types.kind(g))
            && def == d
        {
            let pairs = self.out.types.list(args).iter().zip(self.out.types.list(b));
            own = pairs
                .map(|(&x, &y)| (Region::from_raw(x), Region::from_raw(y)))
                .filter(|(x, _)| x.as_bound().is_some())
                .collect();
        }
        if own.is_empty() {
            for (&t, &g) in items.iter().zip(goal) {
                self.relate(t, g, &[], &mut [], None);
            }
            for (r, &g) in self
                .instantiate_regions(a.args, None)
                .into_iter()
                .zip(regions)
            {
                self.need_equal(r, g, 0);
            }
            return;
        }
        let map = |r: Region, depth: u32| match r.as_bound() {
            Some((d, k)) if d >= depth => {
                match own.iter().find(|(x, _)| *x == Region::bound(d - depth, k)) {
                    Some(&(_, y)) => y,
                    None => r,
                }
            }
            _ => r,
        };
        let mut memo = FxMap::default();
        for (&t, &g) in items.iter().zip(goal).skip(1) {
            let t = map_outer::<true, false>(&mut self.out.types, t, 0, &map, &mut memo);
            self.relate(t, g, &[], &mut [], None);
        }
        for (r, &g) in self
            .instantiate_regions(a.args, None)
            .into_iter()
            .zip(regions)
        {
            self.need_equal(map(r, 0), g, 0);
        }
    }

    /// Drops the needs recorded from `from` on that name a quantified
    /// goal's own region ([`DeclProofs::assumed_free`]).
    fn free_own_regions(&mut self, from: usize) {
        let own = |n: &RNode| matches!(*n, RNode::Region(r) if super::quantified::is_local(r));
        if let Some(needs) = self.proofs.needs.as_mut() {
            let mut at = from;
            while at < needs.len() {
                match own(&needs[at].long) || own(&needs[at].short) {
                    true => drop(needs.remove(at)),
                    false => at += 1,
                }
            }
        }
    }

    /// Whether opaque `Self` `raw[0]` publishes a bound of `trait_def`
    /// matching `goal` (erased, `deep` at a LowIR use), recording that the
    /// bound's regions under the application's lifetime arguments equal
    /// the goal's as an assumption's do (`f()` of `-> impl Read<'static>`
    /// meets no `T: for<'a> Read<'a>`, and makes `'a` of `take<'a, T:
    /// Read<'a>>(f(), &local)` `'static`; the body solver proved the goal
    /// by the bound, relating no region).
    fn opaque_proves(
        &mut self,
        env: &[TraitRef],
        (trait_def, raw): (u32, &[TyId]),
        goal: &[TyId],
        regions: &[Region],
        record: bool,
        deep: bool,
    ) -> bool {
        let Some(mut subject) = raw.first().copied() else {
            return false;
        };
        // `impl E<Out: D>` publishes its projection's bound.
        while let TyKind::Projection { targs, .. } = self.out.types.kind(subject) {
            match self.out.types.list(targs).first() {
                Some(&t) => subject = t,
                None => return false,
            }
        }
        if !matches!(self.out.types.kind(subject), TyKind::Opaque { .. }) {
            return false;
        }
        let refs = self.out.opaque_refs_for(subject, Some(trait_def));
        let mut memo = FxMap::default();
        for mut r in refs.into_iter().filter(|r| r.def == trait_def) {
            let mut items: Vec<TyId> = self.out.types.list(r.targs).to_vec();
            // One that projects the application's arguments is its normal
            // form (`impl Parser<I, I::Slice>` for a borrowed `I`,
            // `projected-inputs`).
            let projects = |&t: &TyId| self.out.types.has_projections(t);
            if items[1..].iter().any(projects) {
                for t in &mut items[1..] {
                    *t = self.normalize_keeping(*t, env);
                }
                r.targs = self.out.types.intern_list(&items);
            }
            let matched = items.len() == goal.len()
                && items.iter().zip(goal).all(|(&t, &g)| {
                    let t = match deep {
                        true => erase_deep(&mut self.out.types, t, &mut memo),
                        false => erase_outer(&mut self.out.types, t, 0, &mut memo),
                    };
                    match_erased(&mut self.out.types, t, g, &[], &mut [])
                });
            if matched {
                if record {
                    self.assumption_needs(r, raw, regions, deep);
                }
                return true;
            }
        }
        false
    }

    /// Whether the associated equality `<goal[..n] as Tr>::D == goal[n]`
    /// of declaration `decl` holds under `env`: both sides normalize to
    /// the same type up to regions.
    fn equality_holds(
        &mut self,
        env: &[TraitRef],
        decl: u32,
        goal: &[TyId],
        regions: &[Region],
    ) -> bool {
        let Some((&value, inputs)) = goal.split_last() else {
            return false;
        };
        let owner = self.out.traits.decls[self.out.traits.assoc_of[&decl] as usize].def;
        // A library operator's `Output` over primitives is its primitive
        // implementation's (`T: Add<Output = T>` at `u8`); a written
        // `<u8 as Add>::Output` keeps the reference's rule
        // ([`Cx::nominal_traits`]).
        if self.library_trait(owner).is_some() {
            let normal: Vec<TyId> = inputs
                .iter()
                .map(|&t| self.normalize_assuming(t, env))
                .collect();
            if let Some(output) = self.library_primitive_output(owner, &normal) {
                let b = self.normalize_assuming(value, env);
                return self.out.types.erase_regions(b) == output;
            }
        }
        let targs = self.out.types.intern_list(inputs);
        let raws: Vec<u32> = regions.iter().map(|r| r.raw()).collect();
        let args = self.out.types.intern_list(&raws);
        let proj = self.out.types.intern(TyKind::Projection {
            def: decl,
            owner,
            args,
            targs,
        });
        // While lifetime requirements are recorded, the two normal forms
        // keep their regions and are equal region by region (`S:
        // Stream<Item = Self::Item>` at a use makes `S`'s item lifetime
        // the receiver's: `shared-item-region-cannot-escape`).
        if self.proofs.needs.is_some() {
            let a = self.normalize_keeping(proj, env);
            let b = self.normalize_keeping(value, env);
            if self.out.types.erase_regions(a) != self.out.types.erase_regions(b)
                || !super::eqshape::same_binders(&self.out.types, b, a)
            {
                return false;
            }
            let site = self.proofs.site;
            if self.proofs.use_site {
                self.proofs.site.2 = super::declregions::EQUATION;
            }
            self.relate(a, b, &[], &mut [], None);
            self.proofs.site = site;
            return true;
        }
        let a = self.normalize_assuming(proj, env);
        let b = self.normalize_assuming(value, env);
        self.out.types.erase_regions(a) == self.out.types.erase_regions(b)
            && self.equality_binders_hold((proj, value), b, env)
    }

    /// Whether each header projection `aside` set apart from an impl's
    /// match normalizes, under the impl's arguments `out` and the
    /// assumptions `env`, to its erased counterpart in the goal.
    fn aside_holds(&mut self, aside: &[(TyId, TyId)], out: &[TyId], env: &[TraitRef]) -> bool {
        aside.iter().all(|&(template, goal)| {
            let t = self.out.types.subst(
                template,
                super::ty::Subst {
                    regions: None,
                    types: out,
                },
            );
            let normal = self.normalize_assuming(t, env);
            super::assoc::same_erased(&self.out.types, normal, goal)
        })
    }

    /// Whether an impl of `trait_def` matching `goal` (and its region
    /// arguments; erased, interned as `goal_tuple`) has conditions that
    /// hold.
    #[allow(clippy::too_many_arguments)]
    fn impl_proves(
        &mut self,
        env: &[TraitRef],
        trait_def: u32,
        (goal, regions): (&[TyId], &[Region]),
        goal_tuple: TyId,
        depth: u32,
        file: u32,
        node: NodeId,
    ) -> TResult<bool> {
        let mut memo = FxMap::default();
        let head = erase_outer(&mut self.out.types, goal[0], 0, &mut memo);
        let impls = self.out.traits.candidates(&self.out.types, trait_def, head);
        for imp in impls {
            self.proofs.step.iter_mut().for_each(Vec::clear);
            let (self_def, tref) = {
                let i = &self.out.traits.impls[imp as usize];
                (i.self_def, i.tref)
            };
            let mut params = Short::<u32, 16>::new(NONE);
            params.extend(self.params_of(self_def).iter().map(|p| p.def));
            let mut out = Short::<TyId, 16>::new(NONE);
            out.extend(std::iter::repeat_n(NONE, params.len()));
            let items = Short::<TyId, 16>::of(self.out.types.list(tref.targs), NONE);
            let goal_items = match self.out.types.kind(goal_tuple) {
                TyKind::Tuple(l) => Short::<TyId, 16>::of(self.out.types.list(l), NONE),
                _ => Short::new(NONE),
            };
            // A closed projection in the header (a default argument's
            // `<Self as Other>::X`) is its definition, as the goal's is;
            // one over the impl's parameters is set aside until the rest
            // binds them (`aside`).
            let mut erased = Short::<TyId, 16>::new(NONE);
            let mut aside = Vec::new();
            for (k, &t) in items.iter().enumerate() {
                let projected = matches!(self.out.types.kind(t), TyKind::Projection { .. });
                if projected && self.out.types.has_params(t) && k < goal_items.len() {
                    aside.push((t, goal_items[k]));
                    erased.push(goal_items[k]);
                    continue;
                }
                let t = match self.out.types.has_projections(t) && !self.out.types.has_params(t) {
                    true => self.normalize_assuming(t, env),
                    false => t,
                };
                erased.push(match self.proofs.use_site {
                    true => erase_deep(&mut self.out.types, t, &mut memo),
                    false => erase_outer(&mut self.out.types, t, 0, &mut memo),
                });
            }
            let items = erased;
            let tuple = self.key_tuple(&items);
            let nested = Some(&mut aside);
            if !match_erased_in(
                &mut self.out.types,
                tuple,
                goal_tuple,
                &params,
                &mut out,
                nested,
            ) {
                continue;
            }
            // A parameter only an associated equality fixes (`impl<I, U>
            // Super for Wrap<I> where I: Source<Out = U>`) is its
            // projection's normal form; an unconstrained one is rejected
            // elsewhere.
            if out.contains(&NONE)
                && !self.bind_from_equalities(
                    env,
                    (self_def, &params),
                    &mut out,
                    None,
                    (depth, file, node),
                )?
            {
                continue;
            }
            if out.contains(&NONE) {
                self.bind_from_callables(env, (self_def, &params), &mut out, None);
            }
            if out.contains(&NONE) {
                // Nor does a blanket impl over callables apply to a type
                // that is not one: the next is the goal's.
                if !self.out.callables_may_hold(self_def, &out) {
                    continue;
                }
                return Ok(true);
            }
            // A header projection set aside is its normal form under the
            // bound arguments (release repair: `impl<'de, A: Seq<'de>>
            // Convert<'de, A::Error> for D<A>` proves `D<S>: Convert<'static,
            // u16>` `a8`).
            if !self.aside_holds(&aside, &out, env) {
                continue;
            }
            // Headers can match impls their where-clauses keep disjoint
            // (`rigid-candidate-headers`): a failed one leaves the next
            // to try.
            if self.proofs.needs.is_none() {
                if self.impl_holds(env, self_def, &params, (&out, &[]), depth, file, node)? {
                    return Ok(true);
                }
                continue;
            }
            let recorded = self.proofs.needs.as_ref().map_or(0, Vec::len);
            // The impl's parameters take the goal's types and regions.
            let count = self.impl_lifetime_count(self_def) as usize;
            let mut types = Short::<TyId, 16>::new(NONE);
            types.extend(std::iter::repeat_n(NONE, params.len()));
            let mut slots: Vec<Option<Region>> = vec![None; count];
            let items = Short::<TyId, 16>::of(self.out.types.list(tref.targs), NONE);
            for (&t, &g) in items.iter().zip(goal) {
                self.relate(t, g, &params, &mut types, Some(&mut slots));
            }
            if self.proofs.use_site
                && let Some(&written) = self.out.traits.written_headers.get(&imp)
            {
                self.mark_alias_equations(recorded, written, goal, &params, count);
            }
            for (r, &g) in self
                .instantiate_regions(tref.args, None)
                .into_iter()
                .zip(regions)
            {
                self.relate_region(r, g, 0, Some(&mut slots));
            }
            // A parameter only an associated equality fixes is its
            // projection's normal form over the goal's regions, which the
            // equality's proof relates ([`Cx::equality_holds`]): `B` of
            // `impl<B, I: Iterator, F: FnMut(I::Item) -> B> Iterator for
            // Map<I, F>` at core's `LinesMap` (`impl<'a> FnOnce<(&'a
            // str,)>`) is `&'2 str`, not the erased match's `&'static str`.
            // So is a lifetime.
            if types.contains(&NONE) || slots.contains(&None) {
                let keep = Some(&mut slots[..]);
                let at = (depth, file, node);
                self.bind_from_equalities(env, (self_def, &params), &mut types, keep, at)?;
            }
            if types.contains(&NONE) {
                self.bind_from_callables(env, (self_def, &params), &mut types, Some(&slots));
            }
            for (t, &o) in types.iter_mut().zip(out.iter()) {
                if *t == NONE {
                    *t = o;
                }
            }
            // An unconstrained impl lifetime is the proof's own existential,
            // apart from a use's slots (`impl<'a: 'static> Tr for u8 where
            // u16: Aux<'a>` at a use under `u16: Aux<'x>` needs `'x:
            // 'static`, as a declaration does
            // ([`super::declregions::chained`])).
            let existential = self.proofs.needs.is_some();
            let mut bound: Vec<Region> = Vec::with_capacity(slots.len());
            for (s, k) in slots.iter().zip(1..) {
                bound.push(match (s, existential) {
                    (Some(s), _) => *s,
                    (None, false) => Region::var(k),
                    (None, true) => {
                        self.proofs.existentials =
                            (self.proofs.existentials + 1) % super::quantified::EXISTENTIAL;
                        Region::var(super::quantified::EXISTENTIAL + self.proofs.existentials)
                    }
                });
            }
            if !aside.is_empty() {
                self.relate_projected(tref.targs, goal, (&types, &bound), env);
            }
            self.proofs.closed_goal = self.proofs.dispatch.is_some()
                && depth == 0
                && regions.is_empty()
                && goal
                    .iter()
                    .all(|&t| super::callable::closed_type(&self.out.types, t, 0));
            if self.impl_holds(env, self_def, &params, (&types, &bound), depth, file, node)? {
                return Ok(true);
            }
            if let Some(needs) = self.proofs.needs.as_mut() {
                needs.truncate(recorded);
            }
        }
        Ok(false)
    }

    /// Relates each argument of an impl's header `items` that names a
    /// projection over the impl's parameters to the goal's, region by
    /// region: its normal form under the impl's arguments `(types,
    /// regions)` (`callback-inputs/mapped-other-reject`: `impl<I:
    /// Source> Parser<I, (u8, I::Tail)> for Split` at `Split: Parser<&'a
    /// u8, (u8, &'b u8)>` makes `'b` `'a`).
    fn relate_projected(
        &mut self,
        items: List,
        goal: &[TyId],
        (types, regions): (&[TyId], &[Region]),
        env: &[TraitRef],
    ) {
        for (at, &given) in goal.iter().enumerate() {
            let table = &self.out.types;
            let Some(&template) = table.list(items).get(at) else {
                break;
            };
            if !table.has_projections(template) || !table.has_params(template) {
                continue;
            }
            let regions = Some(regions);
            let written = (self.out.types).subst(template, super::ty::Subst { regions, types });
            let normal = self.normalize_keeping(written, env);
            self.relate(normal, given, &[], &mut [], None);
        }
    }

    /// Marks the needs recorded from `from` on that relating the impl's
    /// written application `written` (over `params` and `count` impl
    /// lifetimes) to `goal` does not give: the header's lifetime alias
    /// equations, which only its normal forms relate.
    fn mark_alias_equations(
        &mut self,
        from: usize,
        written: List,
        goal: &[TyId],
        params: &[u32],
        count: usize,
    ) {
        let end = self.proofs.needs.as_ref().map_or(0, Vec::len);
        let mut types = vec![NONE; params.len()];
        let mut slots: Vec<Option<Region>> = vec![None; count];
        let items: Vec<TyId> = self.out.types.list(written).to_vec();
        for (&t, &g) in items.iter().zip(goal) {
            self.relate(t, g, params, &mut types, Some(&mut slots));
        }
        let Some(needs) = self.proofs.needs.as_mut() else {
            return;
        };
        let direct: Vec<(RNode, RNode)> = needs.drain(end..).map(|n| (n.long, n.short)).collect();
        for n in &mut needs[from..end] {
            if !direct.contains(&(n.long, n.short)) {
                n.message = ALIAS_EQUATIONS;
            }
        }
    }

    /// Binds the impl parameters of `self_def` (definitions `params`)
    /// left unbound in `out` that an associated equality's value names
    /// (`I: Source<Out = U>`, `I: It<Item = (U, u16)>`) to what they
    /// match in the equality's projection normalized under `env`, once
    /// its inputs are bound; false when a concrete normal form cannot
    /// match the value (`Item = (U, U)` for `(u8, u16)`, rustc E0271), or
    /// when nothing implements the projection's trait: `T: Deref<Target =
    /// C>` names no `C` for a `T` that is not `Deref`, and `C: Ct` before
    /// it would ask the same impl of `Ct` again, for ever.
    /// `keep` keeps the normal form's regions (the region proof's
    /// bindings, [`Cx::impl_proves`]), and binds there the impl's lifetimes
    /// that only an equality's value names.
    fn bind_from_equalities(
        &mut self,
        env: &[TraitRef],
        (self_def, params): (u32, &[u32]),
        out: &mut [TyId],
        mut keep: Option<&mut [Option<Region>]>,
        (depth, file, node): (u32, u32, NodeId),
    ) -> TResult<bool> {
        let preds: Vec<TraitRef> = self
            .out
            .traits
            .preds_of(self_def)
            .iter()
            .map(|p| p.tref)
            .filter(|p| self.out.traits.is_equality(p.def))
            .collect();
        loop {
            let mut progress = false;
            for p in &preds {
                let items: Vec<TyId> = self.out.types.list(p.targs).to_vec();
                let Some((&value, inputs)) = items.split_last() else {
                    continue;
                };
                let unbound = |t: TyId| {
                    (0..out.len()).any(|i| {
                        out[i] == NONE && super::adt::mentions_param(&self.out.types, t, i as u32)
                    })
                };
                // A bare parameter is the normal form; a composite value
                // binds what it matches there.
                let index = match self.out.types.kind(value) {
                    TyKind::Param { index, .. } => Some(index),
                    _ => None,
                };
                let open = match index {
                    Some(index) => out.get(index as usize) == Some(&NONE),
                    None => {
                        unbound(value)
                            || (keep.as_ref())
                                .is_some_and(|slots| self.names_open_lifetime(value, slots))
                    }
                };
                if !open || inputs.iter().any(|&t| unbound(t)) {
                    continue;
                }
                let owner = self.out.traits.decls[self.out.traits.assoc_of[&p.def] as usize].def;
                let targs = self.out.types.intern_list(inputs);
                let mut projection = self.out.types.intern(TyKind::Projection {
                    def: p.def,
                    owner,
                    args: p.args,
                    targs,
                });
                if let Some(regions) = &keep {
                    match self.out.types.bound_lifetimes(projection, 0, regions) {
                        Some(bound) => projection = bound,
                        None => continue,
                    }
                }
                let s = Subst {
                    regions: None,
                    types: out,
                };
                let projection = self.out.types.subst(projection, s);
                let normal = match &keep {
                    Some(_) => self.normalize_keeping(projection, env),
                    None => self.normalize_assuming(projection, env),
                };
                if keep.is_some() && self.out.types.names_local(normal) {
                    continue;
                }
                if let (None, TyKind::Projection { def, targs, .. }) =
                    (&keep, self.out.types.kind(normal))
                    && def == p.def
                {
                    let mut goal = self.out.types.list(targs).to_vec();
                    goal.truncate(goal.len() - self.out.types.family_counts(def).1);
                    let needs = self.proofs.needs.take();
                    let held = self.proves(env, owner, &goal, &[], depth + 1, file, node);
                    self.proofs.needs = needs;
                    if !held? {
                        return Ok(false);
                    }
                }
                let before = open_slots(out, keep.as_deref());
                match index {
                    Some(index) => out[index as usize] = normal,
                    None => {
                        let types = &mut self.out.types;
                        let matched = match &mut keep {
                            Some(slots) => bind_kept(types, params, (value, normal), out, slots),
                            None => {
                                let mut bound = out.to_vec();
                                let matched =
                                    match_concrete(types, value, normal, params, &mut bound);
                                if matched {
                                    out.copy_from_slice(&bound);
                                }
                                matched
                            }
                        };
                        if !matched {
                            if !types.has_projections(normal) && !types.has_params(normal) {
                                return Ok(false);
                            }
                            continue;
                        }
                    }
                }
                progress |= open_slots(out, keep.as_deref()) < before;
            }
            if !progress {
                return Ok(true);
            }
        }
    }

    /// Whether `ty` constrains a lifetime of an impl's that `slots` leave
    /// open.
    fn names_open_lifetime(&self, ty: TyId, slots: &[Option<Region>]) -> bool {
        let mut named = Vec::new();
        if self.out.types.has_regions(ty) && slots.contains(&None) {
            super::assoc::constraining_regions(&self.out.types, ty, 0, &mut named);
        }
        named.iter().any(|&k| slots.get(k as usize) == Some(&None))
    }

    /// Whether impl `self_def`'s conditions hold under its arguments.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn impl_holds(
        &mut self,
        env: &[TraitRef],
        self_def: u32,
        params: &[u32],
        (out, regions): (&[TyId], &[Region]),
        depth: u32,
        file: u32,
        node: NodeId,
    ) -> TResult<bool> {
        let closed = std::mem::take(&mut self.proofs.closed_goal);
        // A blanket impl over callables is none of a type that is not one:
        // taken for the goal's, it would hide what the real one requires.
        if !self.out.callables_may_hold(self_def, out) {
            return Ok(false);
        }
        // A declaration's own assumptions meet them (`impl<P: Fn(u8) -> u8>
        // V for F<P>` of `trait V: M` and `impl<P: Fn(u8) -> bool> M for
        // F<P>`); a body's selection has compared its closures' signatures.
        if let Some(owner) = self.proofs.owner
            && self.callables.contains_key(&self_def)
            && !self.own_callables_hold(env, owner, self_def, (out, regions))
        {
            return Ok(false);
        }
        let traits = super::adt::IMPL_BUILTINS;
        for (at, &pdef) in params.iter().enumerate() {
            let flag = self
                .out
                .records
                .param_bounds
                .get(&pdef)
                .copied()
                .unwrap_or(0)
                & traits;
            if flag != 0
                && !self
                    .out
                    .records
                    .implements_erased(&self.out.types, out[at], flag)
            {
                return Ok(false);
            }
        }
        // So are its built-in where-clauses on composite subjects, in
        // normal form (`where T::Out: Copy`).
        for (subject, flag) in self.impl_wheres(self_def) {
            let t = self.out.types.subst(
                subject,
                Subst {
                    regions: None,
                    types: out,
                },
            );
            let t = self.normalize_assuming(t, env);
            let flag = flag & traits;
            if flag != 0 && !self.out.records.implements_erased(&self.out.types, t, flag) {
                return Ok(false);
            }
        }
        let preds: Vec<TraitRef> = self
            .out
            .traits
            .preds_of(self_def)
            .iter()
            .map(|p| p.tref)
            .collect();
        self.record_sized(self_def, out);
        let given = (!regions.is_empty()).then_some(regions);
        for p in preds {
            let goal = self.instantiate_pred(p, out, given);
            let args = self.instantiate_regions(p.args, given);
            if self.proofs.method_predicates
                && goal.first().is_some_and(|&s| self.is_family_projection(s))
            {
                return Ok(false);
            }
            self.proofs.condition = true;
            if !self.proves(env, p.def, &goal, &args, depth + 1, file, node)? {
                return Ok(false);
            }
        }
        if self.proofs.needs.is_some() {
            let outlives = self.owner_outlives(self_def);
            let mut pairs = Vec::new();
            self.predicate_pairs(&outlives, regions, out, 0, &mut pairs);
            if self.proofs.use_site || self.proofs.annotation {
                pairs = self.use_pairs(env, pairs);
            }
            let site = self.proofs.site;
            if self.proofs.use_site && site.2.is_empty() || self.proofs.annotation {
                self.proofs.site.2 = super::declregions::IMPL_OUTLIVES;
            }
            for (long, short) in pairs {
                self.need(long, short);
            }
            self.proofs.site = site;
            if self.proofs.use_site && !self.semantics {
                let bounds = self.callables.get(&self_def).cloned().unwrap_or_default();
                self.callable_condition_needs(env, &bounds, (out, regions), closed);
            }
        }
        Ok(true)
    }

    /// A Drop impl's predicates must follow from its aggregate's, and
    /// its method's environment must prove the aggregate's.
    pub(super) fn check_drop_traits(&mut self, self_def: u32, template: TyId) -> TResult<()> {
        let TyKind::Adt {
            def: adt_def,
            targs,
            ..
        } = self.out.types.kind(template)
        else {
            return Ok(());
        };
        let adt_preds: Vec<TraitRef> = self
            .out
            .traits
            .preds_of(adt_def)
            .iter()
            .map(|p| p.tref)
            .collect();
        let own: Vec<TraitRef> = self
            .out
            .traits
            .preds_of(self_def)
            .iter()
            .map(|p| p.tref)
            .collect();
        let method = self
            .drops
            .methods
            .get(&self_def)
            .and_then(|m| m.first().copied())
            .unwrap_or(NONE);
        let method_preds: Vec<TraitRef> = match method {
            NONE => Vec::new(),
            m => self.out.traits.preds_of(m).iter().map(|p| p.tref).collect(),
        };
        let args: Vec<TyId> = self.out.types.list(targs).to_vec();
        let (file, node, _) = self.item_of(self_def);
        if !self.drop_callables_hold(self_def, adt_def, &args, true) {
            return Err(self.error(file, node, ADDS_TYPES));
        }
        if !self.drop_callables_hold(self_def, adt_def, &args, false) {
            let at = if method == NONE { self_def } else { method };
            let (file, node, _) = self.item_of(at);
            return Err(self.error(file, node, NOMINAL_TRAIT));
        }
        if adt_preds.is_empty() && own.is_empty() && method_preds.is_empty() {
            return Ok(());
        }
        // The aggregate's region arguments over the impl's parameters.
        let adt_regions: Vec<Region> = match self
            .drop_self_type(0, self_def)
            .map(|t| self.out.types.kind(t))
        {
            Some(TyKind::Adt { args: r, .. }) => self
                .out
                .types
                .list(r)
                .iter()
                .map(|&raw| Region::from_raw(raw))
                .collect(),
            _ => Vec::new(),
        };
        // The aggregate's predicates over the impl's parameters.
        let mut declared: Vec<TraitRef> = Vec::with_capacity(adt_preds.len());
        for p in &adt_preds {
            let items = self.instantiate_pred(*p, &args, Some(&adt_regions));
            let regions: Vec<u32> = self
                .instantiate_regions(p.args, Some(&adt_regions))
                .into_iter()
                .map(Region::raw)
                .collect();
            declared.push(TraitRef {
                def: p.def,
                args: self.out.types.intern_list(&regions),
                targs: self.out.types.intern_list(&items),
            });
        }
        let implied = self.close_supers(declared.clone());
        let identity: Vec<TyId> = self.params_of(self_def).iter().map(|p| p.term).collect();
        // What the proofs require of the target's regions must follow
        // from the target's well-formedness (`impl<'a, T: 'a> A<'a> for
        // T` proves `U: A<'b>` only with `U: 'b`:
        // `declaration-drop-type-outlives-missing`); an impl lifetime
        // the target does not name is unconstrained.
        let saved = self.proofs.needs.replace(Vec::new());
        for p in own.iter().chain(&method_preds) {
            if !self.holds_under(&implied, *p, &identity, node, file)? {
                self.proofs.needs = saved;
                return Err(self.error(file, node, ADDS_TYPES));
            }
        }
        let needs = std::mem::replace(&mut self.proofs.needs, saved).unwrap_or_default();
        let in_target = |n: RNode| match n {
            RNode::Region(r) => {
                r.as_bound().is_none_or(|(depth, _)| depth != 0) || adt_regions.contains(&r)
            }
            RNode::Param(_) | RNode::Held(_) => true,
        };
        let needs: Vec<Need> = needs
            .into_iter()
            .filter(|n| in_target(n.long) && in_target(n.short))
            .collect();
        if !needs.is_empty() {
            let mut env = self.region_env(self_def);
            if needs.iter().any(|n| !env.holds(n.long, n.short)) {
                return Err(self.error(file, node, ADDS_LIFETIMES));
            }
        }
        if method == NONE {
            return Ok(());
        }
        let (mfile, mnode, _) = self.item_of(method);
        let env = self.assumptions(method);
        self.proofs.site = (mfile, mnode.index(), ARGUMENT_LIFETIME);
        self.proofs.needs = Some(Vec::new());
        let mut held = Ok(true);
        for p in declared {
            held = self.holds_under(&env, p, &identity, mnode, mfile);
            if !matches!(held, Ok(true)) {
                break;
            }
        }
        let needs = self.proofs.needs.take().unwrap_or_default();
        if !held? {
            return Err(self.error(mfile, mnode, NOMINAL_TRAIT));
        }
        self.check_needs(method, &needs)
    }
}

/// How many of an impl's parameters and lifetimes have no binding yet.
fn open_slots(types: &[TyId], lifetimes: Option<&[Option<Region>]>) -> usize {
    let lifetimes = lifetimes.unwrap_or(&[]).iter().filter(|r| r.is_none());
    types.iter().filter(|&&t| t == NONE).count() + lifetimes.count()
}
