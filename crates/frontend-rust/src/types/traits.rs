//! User traits and their implementations: the inventory of trait and
//! impl owners, the trait's `Self` parameter, member signatures, the
//! trait predicates items declare and the impl index by `Self` head.
//! Impl headers and conformance are [`super::traitimpls`]'s, coherence
//! [`super::overlap`]'s and concrete selection [`super::implselect`]'s.
//!
//! [`Cx::find_traits`] marks every source trait and trait impl with their
//! member functions before signatures, as inherent impls are marked, so a
//! member's signature waits for its owner's frame. A trait's parameters
//! are its `Self` (index 0) followed by its own type and const
//! parameters; a member's are its owner's followed by its own, so a trait
//! method's function item carries `[Self, trait args.., own..]` and an
//! impl method's `[impl args.., own..]`. Lifetimes of an owner are the
//! first early binder indices of its members (the impl frame).
//!
//! Trait predicates (`T: Tr<..>`, where-clauses, supertraits) are kept per
//! item as [`TraitPred`]s over the item's parameters; a body's
//! assumptions are its own predicates, its owner's, a trait member's
//! `Self: Trait<..>`, and their supertrait closure ([`super::paramenv`]).

use super::drops::{ImplFrame, SelfInfo};
use super::elab::{Lower, Mode};
use super::features::Feature;
use super::generics::{Omitted, ParamDecl};
use super::infer::T;
use super::sigprobe::BoundStep;
use super::ty::{List, Region, TyId, TyKind, Types};
use super::{Cx, Subject, TResult};
use crate::attr::{AttrInput, AttrKind};
use crate::names::{DefKind, FxMap, NONE, Ns, node_key};
use crate::short::Short;
use crate::syntax::{ItemKind, Kind, ListId, NodeId};

/// A clause's subject template, outlives bound (`None` for a built-in one),
/// binder region count and the user-trait bounds written before it.
pub type QuantifiedExtra = (TyId, Option<super::ty::Region>, u32, u32);

const AUTO_EXPERIMENTAL: &str = "auto traits are experimental and possibly buggy";
const AUTO_GENERICS: &str = "auto traits cannot have generic parameters";
const AUTO_ITEMS: &str = "auto traits cannot have associated items";
const AUTO_BOUNDS: &str = "auto traits cannot have super traits or lifetime bounds";

/// An impl of a library trait for a type the crate does not declare.
pub(super) const FOREIGN_IMPL: &str = "implementation requires a trait declaration";

/// A user-trait bound under its own binder (`T: for<'a> A<'a>`).
pub(super) const HIGHER_RANKED: &str =
    "higher-ranked trait bounds require advanced generic relationships";
pub const MISSING_METHOD: &str = "implementation is missing a required trait method";
pub(super) const RECEIVER_PRESENCE: &str =
    "implementation method receiver presence disagrees with trait";
pub(super) const ARITY: &str = "implementation method generic parameter arity mismatch";
pub(super) const OVERLAP: &str = "overlapping trait implementation headers require coherence proof";
const CYCLE: &str = "cycle in supertrait requirements";

/// One source trait.
#[derive(Clone, Debug)]
pub struct TraitDecl {
    pub def: u32,
    /// The trait's `Self` definition.
    pub self_def: u32,
    /// `Self` as a type: parameter 0 of the trait.
    pub self_term: TyId,
    /// The member functions in definition order.
    pub members: Vec<u32>,
    /// The associated type declarations in definition order.
    pub assoc: Vec<u32>,
    /// The associated constant declarations in definition order.
    pub consts: Vec<u32>,
    /// The number of lifetime parameters.
    pub lifetimes: u32,
    /// Whether the header and members are checked.
    pub checked: bool,
    /// An `auto trait`: a type without its own implementation meets it
    /// through its components (`custom-auto-source`).
    pub auto: bool,
    /// The language item its `#[lang = "..."]` names, if the typer gives
    /// it meaning (a `no_core` crate declares its own).
    pub lang: Option<Lang>,
}

/// The language items a source trait can be (`no_core` fixtures).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    /// `sized`: met by every sized type.
    Sized,
    /// `meta_sized` and `pointee_sized`: met by every type.
    Unsized,
    /// `const_param_ty`: the types const parameters may have.
    ConstParamTy,
    /// `clone`, its `clone_fn` member and `copy`.
    Clone,
    CloneFn,
    Copy,
    /// `fn`, `fn_mut` and `fn_once`: the callable traits, whose members
    /// alone may declare the `"rust-call"` convention and whose paths take
    /// parenthesized arguments ([`Lang::callable_kind`]).
    Fn,
    FnMut,
    FnOnce,
    /// `phantom_data`: a struct whose type parameter counts as used
    /// covariantly.
    PhantomData,
    /// `destruct`: met by every type; a `[const]` bound lets a `const
    /// fn` destroy its subject.
    Destruct,
    /// `pointee_trait`: met by every type, its `metadata_type` the
    /// built-in pointer metadata ([`super::pointee`]).
    Pointee,
    /// `tuple_trait`: met by the tuple types (the callable traits'
    /// argument bound).
    Tuple,
    /// `sync`: a source core's `Sync` auto trait, which its statics
    /// owe.
    Sync,
    /// `fn_ptr_trait`: met by the function pointers alone (under
    /// `with_negative_coherence` a rigid other type refutes it in the
    /// overlap check, [`Cx::where_disjoint`]).
    FnPtr,
    /// `discriminant_kind`: met by every type, its `discriminant_type`
    /// an enum's discriminant integer, `u8` for another type
    /// ([`super::pointee::discriminant`]).
    DiscriminantKind,
    /// `index` and `index_mut`: the traits a source core's index
    /// expressions call ([`super::indexsource`]).
    Index,
    IndexMut,
    /// `Try`: the trait whose `branch` the `?` operator calls
    /// ([`super::tryop`]).
    Try,
    /// `iterator`: the trait whose `next` a source core's `for` loop
    /// calls ([`super::forsource`]).
    Iterator,
    /// `structural_peq`: the marker a source core's `PartialEq` derive
    /// implements, which its constant patterns owe
    /// ([`super::structural`]).
    StructuralPeq,
    /// `deref`: the trait an overloaded dereference calls
    /// ([`super::derefsource`]).
    Deref,
    /// `deref_mut`: the trait a mutable overloaded dereference calls.
    DerefMut,
    /// `unsize`: met by the builtin unsizings alone (an object of a
    /// sized type, a slice of an array, a struct's tail), and
    /// `coerce_unsized`: the trait whose impls a struct value's
    /// coercion selects ([`super::coerceunsized`]).
    Unsize,
    CoerceUnsized,
    /// `dispatch_from_dyn`: the trait by whose impls a method of an object
    /// takes a struct receiver ([`super::dispatch`]).
    DispatchFromDyn,
    /// `trivial_clone`: rustc's own for the types it implements `Copy`
    /// and `Clone` for (alloc's `ConvertVec` specialization of a tuple
    /// slice's `to_vec`).
    TrivialClone,
    /// `future_trait`, `fused_iterator` and `coroutine`: the traits the
    /// generated bodies implement ([`super::generated`]).
    Future,
    FusedIterator,
    Coroutine,
    /// `unpin`: an auto trait no async or `static` coroutine body meets.
    Unpin,
    /// `legacy_receiver`: the trait a typed receiver's steps hold
    /// ([`super::receiver`]).
    LegacyReceiver,
    /// `async_fn`, `async_fn_mut` and `async_fn_once`: the callable
    /// traits whose calls give futures ([`super::asyncclosure`]).
    AsyncFn,
    AsyncFnMut,
    AsyncFnOnce,
}

impl Lang {
    /// The language item `#[lang = "spelling"]` names, if the typer knows
    /// it.
    pub(super) fn of(spelling: &str) -> Option<Lang> {
        Some(match spelling {
            "sized" => Lang::Sized,
            "meta_sized" | "pointee_sized" => Lang::Unsized,
            "const_param_ty" => Lang::ConstParamTy,
            "clone" => Lang::Clone,
            "clone_fn" => Lang::CloneFn,
            "copy" => Lang::Copy,
            "fn" => Lang::Fn,
            "fn_mut" => Lang::FnMut,
            "fn_once" => Lang::FnOnce,
            "phantom_data" => Lang::PhantomData,
            "destruct" => Lang::Destruct,
            "pointee_trait" => Lang::Pointee,
            "tuple_trait" => Lang::Tuple,
            "sync" => Lang::Sync,
            "fn_ptr_trait" => Lang::FnPtr,
            "discriminant_kind" => Lang::DiscriminantKind,
            "index" => Lang::Index,
            "index_mut" => Lang::IndexMut,
            "Try" => Lang::Try,
            "iterator" => Lang::Iterator,
            "structural_peq" => Lang::StructuralPeq,
            "deref" => Lang::Deref,
            "deref_mut" => Lang::DerefMut,
            "unsize" => Lang::Unsize,
            "coerce_unsized" => Lang::CoerceUnsized,
            "dispatch_from_dyn" => Lang::DispatchFromDyn,
            "trivial_clone" => Lang::TrivialClone,
            "future_trait" => Lang::Future,
            "fused_iterator" => Lang::FusedIterator,
            "coroutine" => Lang::Coroutine,
            "unpin" => Lang::Unpin,
            "legacy_receiver" => Lang::LegacyReceiver,
            "async_fn" => Lang::AsyncFn,
            "async_fn_mut" => Lang::AsyncFnMut,
            "async_fn_once" => Lang::AsyncFnOnce,
            _ => return None,
        })
    }

    /// A callable trait's kind: `Fn` 0, `FnMut` 1, `FnOnce` 2.
    pub fn callable_kind(self) -> Option<u8> {
        match self {
            Lang::Fn => Some(0),
            Lang::FnMut => Some(1),
            Lang::FnOnce => Some(2),
            _ => None,
        }
    }

    /// An async callable trait's kind: `AsyncFn` 0, `AsyncFnMut` 1,
    /// `AsyncFnOnce` 2.
    pub fn async_callable_kind(self) -> Option<u8> {
        match self {
            Lang::AsyncFn => Some(0),
            Lang::AsyncFnMut => Some(1),
            Lang::AsyncFnOnce => Some(2),
            _ => None,
        }
    }

    /// Whether its paths take parenthesized arguments: the callable
    /// traits' and the async ones'.
    pub fn is_callable(self) -> bool {
        self.callable_kind().is_some() || self.async_callable_kind().is_some()
    }
}

const CLONE_FN_MISSING: &str = "source Clone requires its actual clone_fn declaration";

/// The number of [`Lang`] items.
const LANGS: usize = 35;

/// A trait per [`Lang`] item.
struct Langs([Option<u32>; LANGS]);

impl Default for Langs {
    fn default() -> Self {
        Langs([None; LANGS])
    }
}

/// A trait application: the trait, its region arguments and its type and
/// const arguments with `Self` first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TraitRef {
    pub def: u32,
    pub args: List,
    pub targs: List,
}

/// A trait predicate an item declares: its application over the item's
/// parameters and the bound's source.
#[derive(Clone, Copy, Debug)]
pub struct TraitPred {
    pub tref: TraitRef,
    pub file: u32,
    pub node: u32,
}

/// One trait impl.
#[derive(Clone, Debug)]
pub struct ImplDecl {
    pub self_def: u32,
    /// The implemented application over the impl's parameters (`Self` is
    /// the impl's target); [`TraitRef::def`] is [`NONE`] until checked.
    pub tref: TraitRef,
    /// `(trait member, impl member)` in trait member order; an impl member
    /// of [`NONE`] selects the trait's default body.
    pub members: Vec<(u32, u32)>,
    /// The impl's own member functions in definition order.
    pub defined: Vec<u32>,
    /// The impl's own associated type definitions in definition order.
    pub assoc_defined: Vec<u32>,
    /// `(trait declaration, impl definition)` of each associated type,
    /// in the trait's order, once checked.
    pub assoc: Vec<(u32, u32)>,
    /// The impl's own associated constants in definition order.
    pub consts_defined: Vec<u32>,
    /// `(trait declaration, impl constant)` of each associated constant
    /// in the trait's order, once checked; an impl constant of [`NONE`]
    /// selects the trait's default.
    pub consts: Vec<(u32, u32)>,
    /// The impl's lifetime parameter count.
    pub lifetimes: u32,
}

/// Trait-to-impl lifetime map for a [`MethodContract`], built once during
/// conformance with a linear reverse index over the trait method's early
/// parameters.
#[derive(Clone, Debug)]
pub struct ContractRegionMap {
    /// The trait method whose lifetime indices are mapped.
    pub declared: u32,
    /// The impl method whose contract universal numbering is the target.
    pub own: u32,
    /// Number of trait-level lifetimes at the start of `declared`.
    pub trait_lifetimes: u32,
    /// Number of impl-method lifetimes (`0..own_lifetimes`).
    pub own_lifetimes: u32,
    /// Exclusive range `(own_lifetimes, own_lifetimes + late)` of liberated
    /// late-bound trait lifetimes in the contract's universals.
    pub late_range: (u32, u32),
    /// Region in `own`'s contract frame for each lifetime index of `declared`.
    pub regions: Vec<Region>,
}

/// A trait impl method's lifetime contract (rustc's region part of
/// `compare_method_predicate_entailment`), over universals `bound(0, i)`:
/// the impl method's lifetime parameters in index order, then the trait
/// method's late-bound ones, liberated. The region check checks that the
/// impl method's signature, its late-bound lifetimes fresh, is a subtype
/// of the trait method's under the assumptions and the implied bounds of
/// the trait method's signature, and that the requirements hold.
#[derive(Clone, Debug)]
pub struct MethodContract {
    /// The impl method.
    pub own: u32,
    /// The impl method's item, where a failure is reported.
    pub source: (u32, u32),
    pub universals: u32,
    /// Trait-to-impl lifetime correspondence, range and owner built once
    /// during conformance.
    pub region_map: ContractRegionMap,
    /// The trait method's parameter and result types under the impl's
    /// application.
    pub params: Vec<TyId>,
    pub result: TyId,
    /// Projection-bearing types of the trait method's signature under the
    /// impl's application before associated type normalization, whose
    /// well-formedness the signature implies (`NonNull<Self::Target>`).
    pub trait_implied: Vec<TyId>,
    /// The impl's outlives predicates and the trait method's.
    pub assumptions: Vec<crate::types::Predicate>,
    /// The impl method's own outlives predicates.
    pub requirements: Vec<crate::types::Predicate>,
    /// The trait applications the impl method's predicates need, each
    /// with the trait method's that implies it.
    pub applications: Vec<(TraitRef, TraitRef)>,
    /// The signatures of its callable bounds, likewise.
    pub callables: Vec<(TyId, TyId)>,
    /// The impl method's implementations of the trait method's trait
    /// results, each well-formed under the assumptions.
    pub implementations: Vec<TyId>,
    /// The trait method's parameter and result types with its family
    /// applications normalized, when that changes them: the impl
    /// method's relate to these.
    pub normal: Vec<TyId>,
    /// The impl method's own, its projections normalized with their
    /// lifetimes, when that changes them (`signature-binders/
    /// fixed-lifetime`).
    pub own_normal: Vec<TyId>,
}

/// What a bound implies of its subject's sizedness.
pub(super) enum Sizing {
    No,
    Sized,
    /// A user trait, sizing when its `Self` is sized.
    Trait(u32),
}

/// The crate's traits and trait impls.
#[derive(Default)]
pub struct Traits {
    pub decls: Vec<TraitDecl>,
    /// The library's stated impls, by index in [`Traits::impls`].
    pub library_impls: FxMap<u32, ()>,
    /// Whether every impl is indexed ([`Cx::check_trait_impls`]): only
    /// then does a missing candidate refute a nested where-clause
    /// ([`Typed::where_may_hold_under`]).
    pub all_indexed: bool,
    /// How often recorded predicates or families were taken back: the other
    /// tables' lengths alone do not tell ([`super::paramenv::EnvCache`]).
    pub withdrawn: u32,
    /// The first source trait that is each language item ([`Lang`]).
    langs: Langs,
    /// The language traits of [`super::opcall::SOURCE_LANGS`] a `no_core`
    /// crate or its graph's source cores declare, one bit each.
    pub source_langs: u32,
    /// A `no_core` crate's own trait of each such bit (by its index;
    /// core's operators of non-primitive operands call its method).
    pub source_defs: FxMap<u32, u32>,
    /// A trait definition to its declaration.
    pub of_def: FxMap<u32, u32>,
    /// A trait's `Self` definition to its declaration.
    pub of_self: FxMap<u32, u32>,
    /// A trait member function or associated constant declaration to its
    /// trait's declaration.
    pub member_of: FxMap<u32, u32>,
    /// Per (trait definition, member name), its first member of that name.
    pub member_named: FxMap<(u32, u32), u32>,
    /// Per member name, the trait members of that name in definition
    /// order (lexical method candidates are found by name).
    pub members_by_name: FxMap<u32, Vec<u32>>,
    pub impls: Vec<ImplDecl>,
    /// An impl's `Self` definition to its impl.
    pub impl_of: FxMap<u32, u32>,
    /// An impl member function or associated constant to its impl.
    pub impl_member: FxMap<u32, u32>,
    /// Per (trait definition, name), its associated constant declaration
    /// (functions are in [`Traits::member_named`]).
    pub const_named: FxMap<(u32, u32), u32>,
    /// Per name, the trait constant declarations of that name in
    /// definition order (lexical lookup, as for methods).
    pub consts_by_name: FxMap<u32, Vec<u32>>,
    /// An impl's associated type definition to its elaborated template
    /// over the impl's parameters.
    pub assoc_ty: FxMap<u32, TyId>,
    /// A trait's associated type declaration to its trait's
    /// declaration.
    pub assoc_of: FxMap<u32, u32>,
    /// Per (trait definition, name), its associated type declaration.
    pub assoc_named: FxMap<(u32, u32), u32>,
    /// An associated type declaration's outlives bounds over its trait's
    /// lifetimes.
    pub assoc_outlives: FxMap<u32, Vec<Region>>,
    /// The outlives bounds its trait's where-clauses give its projection
    /// (`where Self::Out: 'a`; implied by the trait, not declared).
    pub assoc_where_outlives: FxMap<u32, Vec<Region>>,
    /// Per trait predicate (an index into [`Traits::preds`]), the
    /// outlives bounds its associated constraints write (`T: A<Out:
    /// 'a>`): the projection and the region.
    pub constraint_outlives: FxMap<u32, Vec<(TyId, Region)>>,
    /// A trait's outlives bounds on `Self` (`trait A<'a>: 'a`, `where
    /// Self: 'static`) over its lifetimes; a projection whose trait
    /// bounds name the trait outlives them.
    pub self_outlives: FxMap<u32, Vec<Region>>,
    /// An impl's associated type definition to its impl.
    pub impl_assoc: FxMap<u32, u32>,
    /// The generic associated type declarations and definitions.
    pub families: FxMap<u32, super::family::Family>,
    /// A trait definition to its checked impls, in definition order.
    pub by_trait: FxMap<u32, Vec<u32>>,
    /// Per trait and `Self` head ([`head_key`]), its checked impls; a
    /// `Self` parameter's impls are in [`Traits::blanket`].
    pub by_head: FxMap<(u32, u64), Vec<u32>>,
    /// The [`Traits::by_head`] impls again, by the head of their `Self`'s
    /// first type argument ([`first_child`]); those whose first argument
    /// has none (a parameter) are in [`Traits::open_head`]. 2000 impls
    /// `H for W<Si>` matched each goal `W<Sj>` against all 2000. Those of a
    /// settled `Self` ([`Types::is_settled`]), which no other settled type
    /// matches, are apart: all in [`Traits::settled_arg`], and by the type
    /// in [`Traits::by_self`]. `typenum`'s integers are `UInt<..>` all of
    /// them.
    pub by_arg: FxMap<(u32, u64, u64), Vec<u32>>,
    pub settled_arg: FxMap<(u32, u64, u64), Vec<u32>>,
    pub by_self: FxMap<(u32, TyId), Vec<u32>>,
    pub open_head: FxMap<(u32, u64), Vec<u32>>,
    pub blanket: FxMap<u32, Vec<u32>>,
    /// The negative impls (`impl !Trait for T`, `negative_impls`): never
    /// candidates, but relevant to an auto trait's goals of their head
    /// ([`Traits::relevant`]), whose structural proof they rule out.
    pub negative: FxMap<u32, ()>,
    /// The reservation impls (`#[rustc_reservation_impl]`, core's
    /// `impl<T> From<!> for T`): never indexed nor selected, overlapping
    /// no impl, but possible where the overlap check decides a
    /// where-clause ([`Traits::reserved_of`], rustc's ambiguous
    /// coherence candidate).
    pub reserved: FxMap<u32, ()>,
    pub reserved_of: FxMap<u32, Vec<u32>>,
    /// The const traits (`const trait`) by definition and the const
    /// impls (`const impl`) by `Self` definition (`const_trait_impl`).
    pub const_items: FxMap<u32, ()>,
    /// The trait members a const context may not call
    /// (`#[rustc_non_const_trait_method]`).
    pub nonconst_members: FxMap<u32, ()>,
    /// The source functions whose bodies the const checker skips
    /// (`#[rustc_do_not_const_check]`, core's `ptr_guaranteed_cmp`
    /// compares its raw pointers).
    pub unchecked_const: FxMap<u32, ()>,
    /// The source functions callable only at compile time
    /// (`#[rustc_comptime]`): const to the const checker (rustc's
    /// `Constness::Const { always: true }`).
    pub comptime_fns: FxMap<u32, ()>,
    /// The source core's declared intrinsics written with a fallback
    /// body (`#[rustc_intrinsic] const fn const_eval_select(..) { ..
    /// }`): lowering selects them by role as the bodiless ones,
    /// [`crate::lower::intrinsic_decl`].
    pub fallback_intrinsics: FxMap<u32, ()>,
    /// The functions of inherent `const impl`s, each with its impl
    /// (core's `const impl<I: [const] Clone> Cycle<I>`): `const` members
    /// whose impl's `[const]` bounds are their call obligations.
    pub const_inherent: FxMap<u32, u32>,
    /// Each imported trait member's record flags, read once as its trait
    /// is declared.
    pub imported_flags: FxMap<u32, u8>,
    /// The traits whose source declaration prohibits explicit impls
    /// (`#[rustc_deny_explicit_impl]`).
    pub deny_explicit: FxMap<u32, ()>,
    /// The published builtin auto traits ([`crate::names::library`]'s, by
    /// index), whose pointer rules no impl states.
    pub library_autos: [u32; 5],
    pub negative_head: FxMap<(u32, u64), Vec<u32>>,
    pub negative_blanket: FxMap<u32, Vec<u32>>,
    /// The `Self` templates of traits and impls, by `Self` definition.
    pub selfs: FxMap<u32, SelfInfo>,
    /// Per item, a range of [`Traits::preds`].
    pub pred_range: FxMap<u32, (u32, u32)>,
    pub preds: Vec<TraitPred>,
    /// The constness of imported predicates' bounds that are `[const]` or
    /// `const` ([`crate::syntax::BOUND_MAYBE_CONST`],
    /// [`crate::syntax::BOUND_CONST`]), by predicate index.
    pub imported_constness: FxMap<u32, u8>,
    /// Each specializing trait impl's parent: the most specific impl it
    /// specializes (`min_specialization`, [`super::specialize`]), by
    /// impl index; a source impl's from its overlap check, an imported
    /// one's from its record (version 15).
    pub spec_parent: FxMap<u32, u32>,
    /// The quantified predicates' sources ([`TraitPred`] file and node)
    /// with their binder's region count ([`super::quantified`]).
    pub quantified: FxMap<u64, u32>,
    /// The quantified predicates' environment forms with their binder's
    /// region count: a use's goal of one is proved under its binder
    /// ([`super::proofrows`]).
    pub quantified_refs: FxMap<TraitRef, u32>,
    /// Each function's quantified where-clauses that name no trait, in
    /// order: `(subject template, outlives bound or None for a built-in
    /// one, binder region count, user-trait bounds written before it)`
    /// ([`super::quantified`]).
    pub quantified_extras: FxMap<u32, std::rc::Rc<Vec<QuantifiedExtra>>>,
    /// How many recorded predicates equate each associated type (`T:
    /// A<Out = X>`): only a projection of one equated twice can meet two
    /// assumed values ([`super::Cx::conflicting_equality`]).
    pub equated: FxMap<u32, u32>,
    /// The associated types an elaborated quantified predicate equates with
    /// a value naming a lifetime of its binder that its inputs do not (a
    /// written one is rejected at its bound, [`super::constraints`]): only
    /// their projections can select an unmapped value
    /// ([`super::Cx::selects_unmapped`]).
    pub unmapped_equated: FxMap<u32, ()>,
    /// Per trait definition, its direct supertrait predicates (subject
    /// `Self`), a range of [`Traits::preds`].
    pub supers: FxMap<u32, (u32, u32)>,
    /// Per trait definition, its `where Self: B` predicates (indices into
    /// [`Traits::preds`]): supertraits as its bound list's are (rustc's
    /// `super_predicates_of` takes both).
    pub where_supers: FxMap<u32, Vec<u32>>,
    /// The impl methods' lifetime contracts, in impl order (not for the
    /// semantic view, whose type table they would extend).
    pub contracts: Vec<MethodContract>,
    /// Per impl whose header named closed projections, its written
    /// application (its [`ImplDecl::tref`] holds the normal forms): the
    /// regions only the normal forms relate are its lifetime alias
    /// equations.
    pub written_headers: FxMap<u32, List>,
    /// The open predicate frames, innermost last: each the indices of
    /// the predicates its recorder pushed itself ([`Cx::open_preds`]).
    frames: Vec<Vec<u32>>,
    /// How many frames closed inside another one: a recorder that
    /// truncates its scratch predicates keeps those blocks.
    pub nested_closes: u32,
}

impl Traits {
    /// Pushes predicate `p`, owned by the innermost open frame; its
    /// index.
    pub fn push_pred(&mut self, p: TraitPred) -> u32 {
        let at = self.preds.len() as u32;
        self.preds.push(p);
        self.count_equality(p.tref.def);
        if let Some(frame) = self.frames.last_mut() {
            frame.push(at);
        }
        at
    }

    /// Counts a stated equality of associated type `def` ([`Self::equated`]),
    /// nothing for a trait.
    pub(super) fn count_equality(&mut self, def: u32) {
        if self.assoc_of.contains_key(&def) {
            *self.equated.entry(def).or_default() += 1;
        }
    }

    /// How many predicates the innermost open frame owns.
    pub fn frame_len(&self) -> u32 {
        self.frames.last().map_or(0, |f| f.len() as u32)
    }

    /// Whether trait `def` is an `auto trait`.
    pub fn is_auto(&self, def: u32) -> bool {
        self.of_def
            .get(&def)
            .is_some_and(|&at| self.decls[at as usize].auto)
    }

    /// The language item source trait `def` is, if any.
    pub fn lang_of(&self, def: u32) -> Option<Lang> {
        self.of_def
            .get(&def)
            .and_then(|&at| self.decls[at as usize].lang)
    }

    /// The source trait that is language item `lang`, if one is.
    pub fn lang_trait(&self, lang: Lang) -> Option<u32> {
        self.langs.0[lang as usize]
    }

    /// States that trait `def` is language item `lang`, unless another
    /// is.
    pub(super) fn state_lang(&mut self, lang: Lang, def: u32) {
        self.langs.0[lang as usize].get_or_insert(def);
    }

    /// The trait predicates `def` declares.
    pub fn preds_of(&self, def: u32) -> &[TraitPred] {
        let (a, b) = self.pred_range.get(&def).copied().unwrap_or((0, 0));
        &self.preds[a as usize..b as usize]
    }

    /// The definitions with predicates recorded, in no order.
    pub fn predicated(&self) -> impl Iterator<Item = u32> + '_ {
        self.pred_range.keys().copied()
    }

    /// Whether a predicate of `def` is an associated equality: `def` is
    /// an associated type declaration, its arguments the trait's then
    /// the value (`T: A<Out = X>` records `<T as A>::Out == X`).
    pub fn is_equality(&self, def: u32) -> bool {
        self.assoc_of.contains_key(&def)
    }

    /// The direct supertrait predicates of trait `def`: its bound list's,
    /// then its `where Self:` clauses'.
    pub fn supers_of(&self, def: u32) -> impl Iterator<Item = &TraitPred> + '_ {
        let (a, b) = self.supers.get(&def).copied().unwrap_or((0, 0));
        let wheres = self.where_supers.get(&def).map_or(&[][..], Vec::as_slice);
        self.preds[a as usize..b as usize]
            .iter()
            .chain(wheres.iter().map(|&i| &self.preds[i as usize]))
    }

    /// Whether `self_def` is a trait's `Self` (not an impl's).
    pub fn of_self(&self, self_def: u32) -> bool {
        self.selfs.contains_key(&self_def) && !self.impl_of.contains_key(&self_def)
    }

    /// The trait declaring member function `def`, if any.
    pub fn trait_of_member(&self, def: u32) -> Option<&TraitDecl> {
        self.member_of.get(&def).map(|&t| &self.decls[t as usize])
    }
}

impl Cx<'_> {
    /// The whole-graph crate of impl `imp` (a library impl's is core's).
    pub(super) fn impl_crate(&mut self, imp: u32) -> u32 {
        if let Some(&c) = self.impl_crates.get(imp as usize)
            && c != NONE
        {
            return c;
        }
        let file = self.k.defs[self.out.traits.impls[imp as usize].self_def as usize].file;
        let c = match file {
            NONE => 0,
            file => self.k.crate_of_file(file),
        };
        if self.impl_crates.len() <= imp as usize {
            self.impl_crates.resize(imp as usize + 1, NONE);
        }
        self.impl_crates[imp as usize] = c;
        c
    }

    /// Whether definition `def` is a source trait or a builtin auto
    /// trait (object typing's `Send`, `Sync`, `Unpin`, `UnwindSafe` and
    /// `RefUnwindSafe`, which bounds, impls and goals name as they name
    /// a source auto trait).
    pub fn is_user_trait(&self, def: u32) -> bool {
        let d = &self.k.defs[def as usize];
        matches!(d.kind, DefKind::Trait | DefKind::TraitAlias)
            && (d.file != NONE || self.k.imported.contains(def))
            || self.builtin_auto(def).is_some()
            || self.library_trait(def).is_some()
    }

    /// Whether trait `def` is stated without syntax: a builtin auto
    /// trait, a published library trait or an imported source trait,
    /// none with lifetime parameters.
    pub fn stated_trait(&self, def: u32) -> bool {
        self.builtin_auto(def).is_some()
            || self.library_trait(def).is_some()
            || self.imported_unsafety(def).is_some()
    }

    /// The [`crate::names::library::AUTO_TRAITS`] index of builtin auto
    /// trait `def`, if it is one.
    pub fn builtin_auto(&self, def: u32) -> Option<usize> {
        self.k.library.auto_index(def)
    }

    /// The language item item `def`'s `#[lang = "..."]` names, if the
    /// typer knows it.
    pub(super) fn item_lang(&self, def: u32) -> Option<Lang> {
        self.item_lang_as(def, Lang::of)
    }

    /// What `of` makes of the language item spelling item `def`'s `#[lang
    /// = "..."]` names.
    pub(super) fn item_lang_as<R>(&self, def: u32, of: impl Fn(&str) -> Option<R>) -> Option<R> {
        let d = self.k.defs[def as usize];
        // An imported declaration's is its source core's role.
        if d.file == NONE {
            return of(self.k.imported.role_of(crate::metadata::LANG_ROLE, def)?);
        }
        self.item_attr_value(def, "lang", of)
    }

    /// The string value of item `def`'s `#[KEY = "value"]` attribute
    /// mapped by `of` (a sourced item's).
    pub(super) fn item_attr_value<R>(
        &self,
        def: u32,
        key: &str,
        of: impl Fn(&str) -> Option<R>,
    ) -> Option<R> {
        let d = self.k.defs[def as usize];
        if d.file == NONE {
            return None;
        }
        let &wrapper = self.wrappers.get(&node_key(d.file, d.node))?;
        let source = &self.k.files[d.file as usize];
        let attrs = self
            .expansion
            .effective_attrs(&source.ast, &source.text, d.file, wrapper)
            .ok()?;
        let forest = source.ast.attr_forest();
        let src = source.text.as_str();
        for effect in attrs.iter() {
            let AttrKind::Normal(item) = effect.attr.kind else {
                continue;
            };
            if let AttrInput::Value { first, after } = item.input
                && item.path.is_word(forest, src, key)
            {
                let value =
                    (self.expansion).attr_string(&source.ast, src, d.file, (first, after))?;
                return of(&value);
            }
        }
        None
    }

    /// Whether an impl item's generic parameter carries `#[may_dangle]`.
    pub(super) fn has_may_dangle(&self, file: u32, item: &crate::syntax::Item) -> bool {
        let source = &self.k.files[file as usize];
        let ast = &source.ast;
        let forest = ast.attr_forest();
        ast.list(item.generics).iter().any(|&raw| {
            let node = NodeId::from_index(raw);
            matches!(ast.node(node).kind, crate::syntax::Kind::Attributed { .. })
                && self.expansion.effective_attrs(ast, &source.text, file, node).is_ok_and(|attrs| {
                    attrs.iter().any(|e| matches!(e.attr.kind, AttrKind::Normal(a) if a.path.is_word(forest, &source.text, "may_dangle")))
                })
        })
    }

    /// Whether item `def` carries attribute `word` (a bare path).
    pub(super) fn has_attr_word(&self, def: u32, word: &str) -> bool {
        let d = self.k.defs[def as usize];
        let Some(&wrapper) = self.wrappers.get(&node_key(d.file, d.node)) else {
            return false;
        };
        let source = &self.k.files[d.file as usize];
        let forest = source.ast.attr_forest();
        self.expansion.effective_attrs(&source.ast, &source.text, d.file, wrapper).is_ok_and(|attrs| {
            attrs.iter().any(|e| matches!(e.attr.kind, AttrKind::Normal(item) if item.path.is_word(forest, &source.text, word)))
        })
    }

    /// Notes the source functions marked `#[rustc_do_not_const_check]`
    /// ([`Traits::unchecked_const`]) and `#[rustc_comptime]`
    /// ([`Traits::comptime_fns`]); a `rustc_attrs` crate's, each item's
    /// attributes read once.
    pub(super) fn find_const_attrs(&mut self) {
        if !self.features.any(Feature::RustcAttrs) {
            return;
        }
        let k = self.k;
        for (def, d) in k
            .own_defs()
            .map(|def| (def as usize, &k.defs[def as usize]))
        {
            if d.kind != DefKind::Function || d.file == NONE {
                continue;
            }
            let Some(&wrapper) = self.wrappers.get(&node_key(d.file, d.node)) else {
                continue;
            };
            let source = &k.files[d.file as usize];
            let forest = source.ast.attr_forest();
            let Ok(attrs) =
                self.expansion
                    .effective_attrs(&source.ast, &source.text, d.file, wrapper)
            else {
                continue;
            };
            for e in attrs.iter() {
                let AttrKind::Normal(item) = e.attr.kind else {
                    continue;
                };
                let traits = &mut self.out.traits;
                if item
                    .path
                    .is_word(forest, &source.text, "rustc_do_not_const_check")
                {
                    traits.unchecked_const.insert(def as u32, ());
                } else if item.path.is_word(forest, &source.text, "rustc_comptime") {
                    traits.comptime_fns.insert(def as u32, ());
                } else if item.path.is_word(forest, &source.text, "rustc_intrinsic")
                    && crate::sysroot::intrinsics::is_declared(k, def as u32, |_| true)
                    && !k.imported.contains(def as u32)
                    && self.has_body(def as u32)
                {
                    self.out.traits.fallback_intrinsics.insert(def as u32, ());
                }
            }
        }
    }

    /// Whether function `def` is a bodiless declared intrinsic of a
    /// source core, which binding validated
    /// ([`crate::sysroot::intrinsics`]).
    pub(super) fn bodiless_intrinsic(&self, def: u32) -> bool {
        let k = self.k;
        let d = k.defs[def as usize];
        if d.kind != DefKind::Function || d.file == NONE || !k.no_core || self.has_body(def) {
            return false;
        }
        crate::sysroot::intrinsics::is_declared(k, def, |name| {
            let Some(&wrapper) = self.wrappers.get(&node_key(d.file, d.node)) else {
                return false;
            };
            let source = &k.files[d.file as usize];
            let forest = source.ast.attr_forest();
            self.expansion.effective_attrs(&source.ast, &source.text, d.file, wrapper).is_ok_and(|attrs| {
                attrs.iter().any(|e| matches!(e.attr.kind, AttrKind::Normal(item) if item.path.is_word(forest, &source.text, name)))
            })
        })
    }

    /// Whether function `def` is compile-time only (`#[rustc_comptime]`):
    /// callable in constant contexts and comptime bodies, never at
    /// runtime. An imported one carries its provider's flag.
    pub(super) fn is_comptime(&mut self, def: u32) -> bool {
        let k = self.k;
        let d = k.defs[def as usize];
        let imported = k.imported.contains(def);
        if d.kind != DefKind::Function
            || !imported && (d.file == NONE || !self.feature(d.file, Feature::RustcAttrs))
        {
            return false;
        }
        // Each callee's answer is read once (an imported one's payload
        // decodes on demand).
        if let Some(&known) = self.comptime.get(&def) {
            return known;
        }
        let known = if imported {
            matches!(
                k.imported.decl(def),
                Some((_, crate::metadata::Decl::Function { comptime: true, .. }))
            )
        } else {
            self.out.traits.comptime_fns.contains_key(&def)
        };
        self.comptime.insert(def, known);
        known
    }

    /// Whether definition `def` is a trait alias (`trait X = B + C;`).
    pub fn is_trait_alias(&self, def: u32) -> bool {
        self.k.defs[def as usize].kind == DefKind::TraitAlias
    }

    /// Whether `def` is the library's `marker::Copy` or `marker::Sized`.
    fn library_marker(&self, def: u32) -> bool {
        let d = &self.k.defs[def as usize];
        d.kind == DefKind::BuiltinTrait
            && d.file == NONE
            && d.scope == self.k.library.marker
            && matches!(self.k.name(d.name), "Copy" | "Sized")
    }

    /// Rejects an impl of a trait the crate does not declare (a library
    /// trait other than `Drop`) for a `Self` that is not one of the
    /// crate's aggregates (`impl Clone for [S; 1]`, `impl Clone for
    /// &S`; rustc's orphan and overlap errors E0117/E0119), at its trait
    /// path.
    pub(super) fn check_foreign_impl(&mut self, self_def: u32) -> TResult<()> {
        let d = self.k.defs[self_def as usize];
        if d.file == NONE || self.out.traits.impl_of.contains_key(&self_def) {
            return Ok(());
        }
        let ast = &self.k.files[d.file as usize].ast;
        let Kind::Item(id) = ast.node(NodeId::from_index(d.node)).kind else {
            return Ok(());
        };
        let ItemKind::Impl {
            trait_path: Some(path),
            ty,
            ..
        } = ast.item(id).kind
        else {
            return Ok(());
        };
        let local = matches!(ast.node(ty).kind, Kind::Path { .. })
            && self.reference(d.file, ty, Ns::Type).is_some_and(|t| {
                let t = &self.k.defs[t as usize];
                t.file != NONE && matches!(t.kind, DefKind::Struct | DefKind::Enum | DefKind::Alias)
            });
        match self.reference(d.file, path, Ns::Type) {
            // Nothing implements a trait alias. Nor the library's `Clone`,
            // typed or not (the reference), nor its `Copy` or `Sized`
            // (rustc's E0204 or E0322 for `impl<S> Copy for W<S>`).
            Some(t)
                if self.is_trait_alias(t)
                    || self.k.library.is_clone_trait(t)
                    || self.library_marker(t)
                    || !local && !self.is_user_trait(t) && !self.is_drop_trait(t) =>
            {
                Err(self.error(d.file, path, FOREIGN_IMPL))
            }
            _ => Ok(()),
        }
    }

    /// Rejects an `auto trait` outside the `auto_traits` feature or with
    /// generic parameters, associated items, supertraits or a where-clause
    /// (rustc's E0658, E0567, E0380 and E0568), at its item.
    fn check_auto_traits(&mut self) -> TResult<()> {
        for at in 0..self.out.traits.decls.len() {
            if !self.out.traits.decls[at].auto
                || self.builtin_auto(self.out.traits.decls[at].def).is_some()
            {
                continue;
            }
            let (file, node, item) = self.item_of(self.out.traits.decls[at].def);
            let ItemKind::Trait { bounds, items, .. } = item.kind else {
                continue;
            };
            let source = &self.k.files[file as usize];
            let active = |list: ListId| {
                let ast = &source.ast;
                ast.list(list).iter().any(|&raw| {
                    crate::names::walk::active(ast, &source.configured, NodeId::from_index(raw))
                        .is_some()
                })
            };
            let message = if !self.feature(file, Feature::AutoTraits) {
                AUTO_EXPERIMENTAL
            } else if active(item.generics) {
                AUTO_GENERICS
            } else if active(items) {
                AUTO_ITEMS
            } else if active(bounds) || active(item.where_clause) {
                AUTO_BOUNDS
            } else {
                continue;
            };
            return Err(self.error(file, node, message));
        }
        Ok(())
    }

    /// Marks the source traits and trait impls with their member
    /// functions.
    pub fn find_traits(&mut self) {
        let k = self.k;
        // Member scope to (trait declaration or impl index, is trait).
        let mut by_scope: FxMap<u32, (u32, bool)> = FxMap::default();
        let mut reserving: FxMap<u32, bool> = FxMap::default();
        for (def, d) in (k.trait_pass_defs()).map(|def| (def as usize, &k.defs[def as usize])) {
            if d.file == NONE {
                // A published library trait, its members with it.
                if let Some(t) = k.library.lib_trait_of(def as u32) {
                    match t.kind {
                        crate::names::library::LibTraitKind::Iter(_) => self.find_iter_trait(t),
                        _ => self.find_library_trait(t),
                    }
                } else if let Some(bit) = k.library.cmp_trait_bit(def as u32)
                    && super::cmplib::with_supers(k.library.cmp_named) & bit != 0
                    && let Some(t) = k.library.cmp_trait(bit)
                {
                    // A comparison trait a path or method name names.
                    self.find_cmp_trait(t);
                }
                continue;
            }
            if matches!(d.kind, DefKind::Trait | DefKind::TraitAlias) {
                let at = self.out.traits.decls.len() as u32;
                self.out.traits.of_def.insert(def as u32, at);
                let ast = &k.files[d.file as usize].ast;
                let (auto, is_const) = match ast.node(NodeId::from_index(d.node)).kind {
                    Kind::Item(id) => match ast.item(id).kind {
                        ItemKind::Trait {
                            is_auto, is_const, ..
                        } => (is_auto, is_const),
                        _ => (false, false),
                    },
                    _ => (false, false),
                };
                if is_const {
                    self.out.traits.const_items.insert(def as u32, ());
                }
                let (lang, source_lang) = self
                    .item_lang_as(def as u32, |s| {
                        Some((Lang::of(s), super::opcall::source_lang_bit(s)))
                    })
                    .unwrap_or((None, 0));
                if let Some(l) = lang {
                    self.out.traits.state_lang(l, def as u32);
                }
                self.out.traits.source_langs |= source_lang;
                if source_lang != 0 {
                    self.out
                        .traits
                        .source_defs
                        .entry(source_lang.trailing_zeros())
                        .or_insert(def as u32);
                }
                if self.k.no_core && self.has_attr_word(def as u32, "rustc_deny_explicit_impl") {
                    self.out.traits.deny_explicit.insert(def as u32, ());
                }
                self.out.traits.decls.push(TraitDecl {
                    def: def as u32,
                    self_def: NONE,
                    self_term: NONE,
                    members: Vec::new(),
                    assoc: Vec::new(),
                    consts: Vec::new(),
                    // Counted from syntax now: an impl header's early
                    // constant can name a later trait before its header
                    // is built (its count read 0).
                    lifetimes: super::generics::declared_lifetimes(k, def as u32),
                    checked: false,
                    auto,
                    lang,
                });
                // An alias's `Self` is its next definition, without members.
                match d.kind == DefKind::TraitAlias {
                    true => self.link_alias_self(def as u32, at),
                    false => {
                        by_scope.insert(d.members, (at, true));
                    }
                }
                continue;
            }
            if d.kind != DefKind::SelfType {
                continue;
            }
            let ast = &k.files[d.file as usize].ast;
            let Kind::Item(id) = ast.node(NodeId::from_index(d.node)).kind else {
                continue;
            };
            match ast.item(id).kind {
                ItemKind::Trait { .. } => {
                    if let Some(&(at, true)) = by_scope.get(&d.members) {
                        self.out.traits.decls[at as usize].self_def = def as u32;
                        self.out.traits.of_self.insert(def as u32, at);
                    }
                }
                ItemKind::Impl {
                    trait_path: Some(path),
                    ..
                } if self.reference(d.file, path, Ns::Type).is_some_and(|t| {
                    self.is_user_trait(t)
                        && !self.is_trait_alias(t)
                        && !self.k.library.is_clone_trait(t)
                }) =>
                {
                    let at = self.out.traits.impls.len() as u32;
                    self.out.traits.impl_of.insert(def as u32, at);
                    if matches!(ast.item(id).kind, ItemKind::Impl { negative: true, .. }) {
                        self.out.traits.negative.insert(at, ());
                    }
                    let spelled = *reserving.entry(d.file).or_insert_with(|| {
                        k.files[d.file as usize]
                            .text
                            .contains("rustc_reservation_impl")
                    });
                    if spelled && self.has_attr_word(def as u32, "rustc_reservation_impl") {
                        self.out.traits.reserved.insert(at, ());
                    }
                    if matches!(ast.item(id).kind, ItemKind::Impl { is_const: true, .. }) {
                        self.out.traits.const_items.insert(def as u32, ());
                    }
                    self.out.traits.impls.push(ImplDecl {
                        self_def: def as u32,
                        tref: TraitRef {
                            def: NONE,
                            args: List::EMPTY,
                            targs: List::EMPTY,
                        },
                        members: Vec::new(),
                        defined: Vec::new(),
                        assoc_defined: Vec::new(),
                        assoc: Vec::new(),
                        consts_defined: Vec::new(),
                        consts: Vec::new(),
                        lifetimes: 0,
                    });
                    by_scope.insert(d.members, (at, false));
                }
                _ => {}
            }
        }
        // The published builtin auto traits follow the source traits.
        self.out.traits.library_autos = k.library.autos;
        for def in k.library.autos {
            if def == NONE {
                continue;
            }
            let at = self.out.traits.decls.len() as u32;
            self.out.traits.of_def.insert(def, at);
            self.out.traits.decls.push(TraitDecl {
                def,
                self_def: NONE,
                self_term: NONE,
                members: Vec::new(),
                assoc: Vec::new(),
                consts: Vec::new(),
                lifetimes: 0,
                checked: true,
                auto: true,
                lang: None,
            });
        }
        if by_scope.is_empty() {
            return;
        }
        for (def, d) in k
            .own_defs()
            .map(|def| (def as usize, &k.defs[def as usize]))
        {
            if d.kind == DefKind::Alias && d.file != NONE {
                match by_scope.get(&d.scope) {
                    Some(&(at, true)) => {
                        let traits = &mut self.out.traits;
                        traits.assoc_of.insert(def as u32, at);
                        traits.decls[at as usize].assoc.push(def as u32);
                        let trait_def = traits.decls[at as usize].def;
                        traits
                            .assoc_named
                            .entry((trait_def, d.name.0))
                            .or_insert(def as u32);
                    }
                    Some(&(at, false)) => {
                        self.out.traits.impl_assoc.insert(def as u32, at);
                        self.out.traits.impls[at as usize]
                            .assoc_defined
                            .push(def as u32);
                    }
                    None => {}
                }
                continue;
            }
            if d.kind == DefKind::Const && d.file != NONE {
                let traits = &mut self.out.traits;
                match by_scope.get(&d.scope) {
                    Some(&(at, true)) => {
                        traits.member_of.insert(def as u32, at);
                        traits.decls[at as usize].consts.push(def as u32);
                        let trait_def = traits.decls[at as usize].def;
                        traits
                            .const_named
                            .entry((trait_def, d.name.0))
                            .or_insert(def as u32);
                        traits
                            .consts_by_name
                            .entry(d.name.0)
                            .or_default()
                            .push(def as u32);
                    }
                    Some(&(at, false)) => {
                        traits.impl_member.insert(def as u32, at);
                        traits.impls[at as usize].consts_defined.push(def as u32);
                    }
                    None => {}
                }
                continue;
            }
            if d.kind != DefKind::Function || d.file == NONE {
                continue;
            }
            match by_scope.get(&d.scope) {
                Some(&(at, true)) => {
                    let traits = &mut self.out.traits;
                    traits.member_of.insert(def as u32, at);
                    traits.decls[at as usize].members.push(def as u32);
                    let trait_def = traits.decls[at as usize].def;
                    traits
                        .member_named
                        .entry((trait_def, d.name.0))
                        .or_insert(def as u32);
                    traits
                        .members_by_name
                        .entry(d.name.0)
                        .or_default()
                        .push(def as u32);
                    if traits.const_items.contains_key(&trait_def)
                        && self.has_attr_word(def as u32, "rustc_non_const_trait_method")
                    {
                        self.out.traits.nonconst_members.insert(def as u32, ());
                    }
                }
                Some(&(at, false)) => {
                    self.out.traits.impl_member.insert(def as u32, at);
                    self.out.traits.impls[at as usize].defined.push(def as u32);
                }
                None => {}
            }
        }
    }

    /// Whether function `def` is a trait or trait impl member, whose
    /// signature waits for its owner.
    pub fn is_trait_member(&self, def: u32) -> bool {
        self.out.traits.member_of.contains_key(&def)
            || self.out.traits.impl_member.contains_key(&def)
    }

    /// Declares every trait's `Self`, then every trait's own parameters
    /// (the declaration order: they precede the impls and functions
    /// that name them).
    pub fn declare_trait_params(&mut self) -> TResult<()> {
        self.check_auto_traits()?;
        let mut owns = Vec::with_capacity(self.out.traits.decls.len());
        for at in 0..self.out.traits.decls.len() {
            let (def, self_def) = {
                let t = &self.out.traits.decls[at];
                (t.def, t.self_def)
            };
            if let Some(t) = self.library_trait(def) {
                let own = self.library_self(t);
                self.out.traits.decls[at].self_term = own.term;
                owns.push(own);
                continue;
            }
            // A builtin auto trait's `Self` has no definition: its
            // parameter is named by the trait itself.
            if self.builtin_auto(def).is_some() {
                let term = self.out.types.param(def, 0, false);
                self.out.traits.decls[at].self_term = term;
                owns.push(ParamDecl {
                    def,
                    term,
                    ty: NONE,
                    node: NONE,
                    default: NONE,
                });
                continue;
            }
            let (_, node, _) = self.item_of(def);
            let sized = self.sized_self(def);
            let term = self.out.types.param(self_def, 0, sized);
            self.out.param_terms.insert(self_def, term);
            // A `Copy`/`Clone` supertrait is the default bodies' `Self`
            // bound (ownership copies it), as is a comparison trait.
            let copy = self.builtin_implied(def)
                & (super::adt::COPY | super::adt::CLONE | super::adt::CMP_TRAITS);
            if copy != 0 {
                *self.out.records.param_bounds.entry(self_def).or_default() |= copy;
            }
            self.out.traits.decls[at].self_term = term;
            owns.push(ParamDecl {
                def: self_def,
                term,
                ty: NONE,
                node: node.index(),
                default: NONE,
            });
        }
        for (at, own) in owns.into_iter().enumerate() {
            let def = self.out.traits.decls[at].def;
            if self.builtin_auto(def).is_some() {
                self.declare_builtin_self(def, own);
                continue;
            }
            if let Some(t) = self.library_trait(def) {
                match t.kind {
                    crate::names::library::LibTraitKind::Cmp(_) => self.declare_cmp_trait(t, own),
                    crate::names::library::LibTraitKind::Iter(_) => self.declare_iter_trait(t, own),
                    crate::names::library::LibTraitKind::Clone => self.declare_clone_trait(t, own),
                    _ => self.declare_library_trait(t, own),
                }
                continue;
            }
            self.declare_params_after(def, &[own])?;
        }
        // Family declarations' parameters follow every trait's.
        self.declare_trait_family_params()
    }

    /// Elaborates a trait member's signature in definition order.
    pub fn trait_member(&mut self, method: u32) -> TResult<()> {
        let t = self.out.traits.member_of[&method];
        let def = self.out.traits.decls[t as usize].def;
        let prefix: Vec<ParamDecl> = self.params_of(def).to_vec();
        let self_def = self.out.traits.decls[t as usize].self_def;
        if !self.impl_frames.contains_key(&self_def) {
            self.trait_header(t as usize);
        }
        let frame = self.impl_frames[&self_def].clone();
        self.intern_receiver_first(method, &frame);
        self.declare_params_after(method, &prefix)?;
        self.early_fn_bounds(method)?;
        self.check_member_header(method)?;
        // Its own where clauses on `Self` and the trait's parameters hold
        // in its signature.
        let own = self.own_param_bounds(method);
        let saved = self.assume_param_bounds(&own);
        let signed = self.drop_signature(method, &frame);
        self.restore_param_bounds(saved);
        signed?;
        let term = self.out.traits.decls[t as usize].self_term;
        self.check_member_receiver(method, term)
    }

    /// Elaborates a trait impl member's signature in definition order.
    pub fn trait_impl_member(&mut self, method: u32) -> TResult<()> {
        self.check_impl_member_header(method)?;
        let at = self.out.traits.impl_member[&method];
        let self_def = self.out.traits.impls[at as usize].self_def;
        let prefix: Vec<ParamDecl> = self.params_of(self_def).to_vec();
        let frame = self.impl_frames[&self_def].clone();
        self.intern_receiver_first(method, &frame);
        self.declare_params_after(method, &prefix)?;
        self.early_fn_bounds(method)?;
        self.drop_signature(method, &frame)
    }

    /// Declares a `no_core` crate's `clone_fn` signature with the
    /// language items, before every impl header (the reference's type
    /// order); a client's imported `Clone` has its provider's. Then the
    /// members of the crate's own callable, `drop` and deref language
    /// traits, in definition order, and its `drop_glue` function
    /// (`source-field-autorefs`; an `index` trait's keep their place).
    pub fn declare_lang_members(&mut self) -> TResult<()> {
        if let Some(clone) = self
            .out
            .traits
            .lang_trait(Lang::Clone)
            .filter(|&c| !self.k.imported.contains(c))
        {
            let t = self.out.traits.of_def[&clone] as usize;
            let members = self.out.traits.decls[t].members.clone();
            let Some(m) = members
                .into_iter()
                .find(|&m| self.item_lang(m) == Some(Lang::CloneFn))
            else {
                // The reference.
                let (file, node, _) = self.item_of(clone);
                return Err(self.error(file, node, CLONE_FN_MISSING));
            };
            if self.lang_declared.insert(m, ()).is_none() {
                self.trait_member(m)?;
            }
        }
        self.declare_early_lang_members()
    }

    /// [`Cx::declare_lang_members`]' callable, `drop` and deref traits'
    /// members and `drop_glue` function. The traits go in this language
    /// order, which is a source core's definition order (core's `Fn`
    /// precedes the `FnMut` and `FnOnce` its members' `Output` needs).
    fn declare_early_lang_members(&mut self) -> TResult<()> {
        const EARLY: [&str; 7] = [
            "fn_once",
            "fn_mut",
            "fn",
            "drop",
            "deref",
            "deref_mut",
            "future_trait",
        ];
        let k = self.k;
        let mut glue = NONE;
        let mut traits: Vec<(usize, u32)> = Vec::new();
        for def in k.own_defs() {
            let d = &k.defs[def as usize];
            if d.file == NONE {
                continue;
            }
            match d.kind {
                DefKind::Trait => {
                    if let Some(at) = self.item_lang_as(def, |s| EARLY.iter().position(|&e| e == s))
                    {
                        traits.push((at, def));
                    }
                }
                // `IntoFuture` is the trait of its member's item.
                DefKind::Function
                    if let Some(at) = self.out.traits.member_of.get(&def)
                        && self
                            .item_lang_as(def, |s| (s == "into_future").then_some(()))
                            .is_some() =>
                {
                    traits.push((EARLY.len(), self.out.traits.decls[*at as usize].def));
                }
                DefKind::Function
                    if glue == NONE
                        && self
                            .item_lang_as(def, |s| (s == "drop_glue").then_some(()))
                            .is_some() =>
                {
                    glue = def;
                }
                _ => {}
            }
        }
        traits.sort_by_key(|t| t.0);
        for (_, def) in traits {
            let Some(&t) = self.out.traits.of_def.get(&def) else {
                continue;
            };
            let members = self.out.traits.decls[t as usize].members.clone();
            for m in members {
                if k.defs[m as usize].kind == DefKind::Function
                    && self.lang_declared.insert(m, ()).is_none()
                {
                    self.trait_member(m)?;
                }
            }
        }
        if glue != NONE && self.out.def_ty[glue as usize] == NONE {
            self.declare_item_params(glue)?;
            self.early_fn_bounds(glue)?;
            self.function_signature(glue)?;
        }
        Ok(())
    }

    /// After every trait impl header, before the inherent ones, the
    /// reference completes each `no_core` `Clone` impl of a primitive
    /// that also has a `Copy` impl, in definition order: its member
    /// signatures, each compared with its trait member (without a `Copy`
    /// impl they keep their place in the signature loop; `array-value`: a
    /// later impl header's types come first; `u8e`: either impl order;
    /// `cc3`, `cc4`: a struct's, tuple's or array's keep their place,
    /// compared after every signature).
    pub fn complete_copied_clones(&mut self) -> TResult<()> {
        let traits = &self.out.traits;
        let (Some(copy), Some(clone)) = (
            traits.lang_trait(Lang::Copy),
            traits.lang_trait(Lang::Clone),
        ) else {
            return Ok(());
        };
        if self.k.imported.contains(clone) {
            return Ok(());
        }
        let types = &self.out.types;
        let subject = |i: &ImplDecl| types.list(i.tref.targs).first().copied();
        let copied: FxMap<Option<TyId>, ()> = traits
            .impls
            .iter()
            .filter(|i| i.tref.def == copy)
            .map(|i| (subject(i), ()))
            .collect();
        let clones: Vec<u32> = (0..traits.impls.len() as u32)
            .filter(|&c| {
                let i = &traits.impls[c as usize];
                let s = subject(i);
                i.tref.def == clone
                    && s.is_some_and(|s| matches!(types.kind(s), TyKind::Prim(_)))
                    && copied.contains_key(&s)
            })
            .collect();
        for c in clones {
            let tref = self.out.traits.impls[c as usize].tref;
            for m in self.impl_members(c) {
                if self.lang_declared.insert(m, ()).is_some() {
                    continue;
                }
                self.trait_impl_member(m)?;
                // The semantic view's conformance types follow the
                // member's signature.
                self.member_conformance(m, tref);
            }
        }
        Ok(())
    }

    /// Interns the conformance types of member function `method` of the
    /// implementation of `tref`.
    fn member_conformance(&mut self, method: u32, tref: TraitRef) {
        let name = self.k.defs[method as usize].name.0;
        if let Some(&declared) = self.out.traits.member_named.get(&(tref.def, name))
            && self.out.def_ty[declared as usize] != NONE
        {
            let args = self.trait_to_impl(method, tref);
            self.intern_conformance_views(declared, method, tref, &args);
        }
    }

    /// The constants view of a source crate
    /// ([`Cx::lists_source_constants`]) interns the trait member
    /// functions' signatures before every implementation header.
    pub(super) fn trait_members_first(&mut self) -> TResult<()> {
        for def in self.k.own_defs() {
            if self.k.defs[def as usize].kind == DefKind::Function
                && self.out.traits.member_of.contains_key(&def)
                && self.lang_declared.insert(def, ()).is_none()
            {
                self.trait_member(def)?;
            }
        }
        Ok(())
    }

    /// It interns the implementations' member functions next, each with
    /// its conformance types, before the crate's other items.
    pub(super) fn impl_members_first(&mut self) -> TResult<()> {
        for def in self.k.own_defs() {
            if self.k.defs[def as usize].kind == DefKind::Function
                && let Some(&at) = self.out.traits.impl_member.get(&def)
                && self.lang_declared.insert(def, ()).is_none()
            {
                self.trait_impl_member(def)?;
                let tref = self.out.traits.impls[at as usize].tref;
                self.member_conformance(def, tref);
            }
        }
        Ok(())
    }

    /// The member functions of trait impl `at` in definition order.
    pub fn impl_members(&self, at: u32) -> Vec<u32> {
        self.out.traits.impls[at as usize].defined.clone()
    }

    /// Whether trait `def`'s `Self` is sized: a `Sized`, `Copy` or
    /// `Clone` bound on it, directly or through its supertraits
    /// ([`Self::builtin_supers`], memoized; a source core's `copy` and
    /// `clone` language traits, [`Self::builtin_implied`]).
    pub(super) fn sized_self(&self, def: u32) -> bool {
        self.builtin_implied(def)
            & (super::adt::COPY | super::adt::CLONE | super::generics::SIZED_BOUND)
            != 0
    }

    /// What bound node `b` implies of its subject's sizedness: `Sized`,
    /// `Copy` and `Clone` size it (`?Sized` does not), a user trait
    /// sizes it when that trait's `Self` is sized.
    pub(super) fn sizing_bound(&self, file: u32, b: NodeId) -> Sizing {
        let ast = &self.k.files[file as usize].ast;
        let Kind::Bound {
            maybe: false,
            value,
            ..
        } = ast.node(b).kind
        else {
            return Sizing::No;
        };
        if let Ok(Some(_)) = self.builtin_bound(file, b) {
            return Sizing::Sized;
        }
        match self.reference(file, value, Ns::Type) {
            // A source core's `sized` language item is `Sized` (`fn
            // make() -> Self where Self: Sized` opts out of objects).
            Some(d) if self.k.no_core && matches!(self.item_lang(d), Some(Lang::Sized)) => {
                Sizing::Sized
            }
            Some(d)
                if matches!(
                    self.k.defs[d as usize].kind,
                    DefKind::Trait | DefKind::TraitAlias
                ) =>
            {
                Sizing::Trait(d)
            }
            _ => Sizing::No,
        }
    }

    /// Whether bound node `b` sizes its subject.
    pub(super) fn bound_sizes(&self, file: u32, b: NodeId) -> bool {
        match self.sizing_bound(file, b) {
            Sizing::Sized => true,
            Sizing::Trait(d) => self.sized_self(d),
            Sizing::No => false,
        }
    }

    /// Checks every trait's header and members, in definition order.
    pub fn check_traits(&mut self) -> TResult<()> {
        self.intern_family_result_wf();
        for at in 0..self.out.traits.decls.len() {
            // An early evaluation checked it ([`Cx::early_trait_preds`]).
            if self.out.traits.decls[at].checked {
                continue;
            }
            self.check_trait(at)?;
        }
        self.check_super_cycles()?;
        Ok(())
    }

    /// A trait's lifetimes and member frame.
    pub fn trait_header(&mut self, at: usize) {
        let (def, self_def, term) = {
            let t = &self.out.traits.decls[at];
            (t.def, t.self_def, t.self_term)
        };
        // A builtin auto trait has no source header.
        if self_def == NONE {
            return;
        }
        let (file, _node, item) = self.item_of(def);
        let lifetimes = self.declared_lifetimes(file, &item);
        let count = lifetimes.len() as u32;
        self.out.traits.decls[at].lifetimes = count;
        self.out.traits.selfs.insert(
            self_def,
            SelfInfo {
                template: term,
                count,
            },
        );
        if self.semantics {
            self.trait_composite_subjects(file, &item, &lifetimes);
            self.trait_header_projections(file, &item, &lifetimes);
        }
        self.impl_frames.insert(
            self_def,
            ImplFrame {
                lifetimes,
                count,
                self_def,
                item,
            },
        );
    }

    /// The semantic view lowers a trait's composite where-clause subjects
    /// with built-in bounds (`where (Self,): Copy`) with its header, after
    /// its parameters (`trait-nonself-composite-given`); one that does
    /// not lower is reported by the trait's checks.
    fn trait_composite_subjects(
        &mut self,
        file: u32,
        item: &crate::syntax::Item,
        lifetimes: &[(u32, u32)],
    ) {
        let Ok(wheres) = self.builtin_wheres(file, item) else {
            return;
        };
        for (subject, _, _) in wheres {
            let mut nodes = Vec::new();
            let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
            lower.declare(lifetimes.to_vec());
            if let Ok(t) = self.lower(&mut lower, subject)
                && let Some(t) = t.as_canon()
            {
                self.out
                    .semantic
                    .subject_at
                    .insert(node_key(file, subject.index()), t);
            }
        }
    }

    /// The semantic view lowers a trait's where-clauses on projection
    /// subjects with its header (`where Self::Out: A<Out = Self::Out>`
    /// interns the formal projection, then the constraint's projection);
    /// one that does not lower is reported by the trait's checks.
    fn trait_header_projections(
        &mut self,
        file: u32,
        item: &crate::syntax::Item,
        lifetimes: &[(u32, u32)],
    ) {
        let wheres: Vec<u32> = self.k.files[file as usize]
            .ast
            .list(item.where_clause)
            .to_vec();
        for raw in wheres {
            let Kind::Where {
                has_binder: false,
                subject,
                bounds,
                ..
            } = self.k.files[file as usize]
                .ast
                .node(NodeId::from_index(raw))
                .kind
            else {
                continue;
            };
            if self.is_lifetime(file, subject) {
                continue;
            }
            // A named subject other than a parameter is lowered here only
            // for its outlives bounds (`where S<'a, u16>: 'a`, `u32: 'a`,
            // listed by the view; the reference interns them with the
            // header, in written order).
            if let Some(def) = self.reference(file, subject, Ns::Type) {
                let named = !matches!(
                    self.k.defs[def as usize].kind,
                    DefKind::Parameter | DefKind::SelfType
                );
                let ast = &self.k.files[file as usize].ast;
                let outlives =
                    ast.list(bounds)
                        .iter()
                        .any(|&b| match ast.node(NodeId::from_index(b)).kind {
                            Kind::Bound {
                                value,
                                maybe: false,
                                ..
                            } => self.is_lifetime(file, value),
                            _ => self.is_lifetime(file, NodeId::from_index(b)),
                        });
                if !(named && outlives) {
                    continue;
                }
            }
            let mut nodes = Vec::new();
            let lowered = {
                let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
                lower.declare(lifetimes.to_vec());
                self.lower(&mut lower, subject)
            };
            let Ok(t) = lowered else {
                continue;
            };
            // Its outlives bounds' subject (the semantic view).
            if let (Some(t), true) = (t.as_canon(), self.semantics) {
                self.out
                    .semantic
                    .outlives_at
                    .insert(node_key(file, subject.index()), t);
            }
            if !t
                .as_canon()
                .is_some_and(|t| self.out.types.has_projections(t))
            {
                continue;
            }
            self.record_nodes(file, &nodes);
            let mut nodes = Vec::new();
            let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
            lower.declare(lifetimes.to_vec());
            let written: Vec<u32> = self.k.files[file as usize].ast.list(bounds).to_vec();
            for b in written {
                let bound = NodeId::from_index(b);
                let Some(trait_def) = self.user_trait_of(file, bound) else {
                    continue;
                };
                let Kind::Bound { value, .. } = self.k.files[file as usize].ast.node(bound).kind
                else {
                    continue;
                };
                let Ok(tref) = self.trait_ref(&mut lower, value, trait_def, t) else {
                    continue;
                };
                self.intern_constraints(&mut lower, value, tref);
            }
        }
    }

    /// Pushes trait `item`'s supertraits, then its own predicates, into
    /// the open frame; how many are supertraits.
    fn push_trait_preds(
        &mut self,
        file: u32,
        item: &crate::syntax::Item,
        lifetimes: &[(u32, u32)],
        term: TyId,
    ) -> TResult<u32> {
        if let ItemKind::Trait { bounds, .. } = item.kind {
            let nodes: Vec<u32> = self.k.files[file as usize].ast.list(bounds).to_vec();
            for raw in nodes {
                self.push_trait_bound(file, lifetimes, T::canon(term), NodeId::from_index(raw))?;
            }
        }
        let supers = self.out.traits.frame_len();
        self.push_item_bounds(file, item, lifetimes)?;
        Ok(supers)
    }

    /// [`Cx::push_item_bounds`] in a frame of its own: the result and
    /// the predicates' range.
    pub(super) fn item_bounds(
        &mut self,
        file: u32,
        item: &crate::syntax::Item,
        lifetimes: &[(u32, u32)],
    ) -> (TResult<()>, (u32, u32)) {
        self.open_preds();
        let done = self.push_item_bounds(file, item, lifetimes);
        (done, self.close_preds())
    }

    /// Checks trait `trait_def` for an early evaluation's member use (a
    /// const argument's `<S as A<u8>>::C`), whose goals include the
    /// trait's own predicates: the reference proves `trait A<T: P>`'s `u8:
    /// P` there, readying `P`'s impls first (`generic-callable-late`). A
    /// trait that fails to check is left to [`Cx::check_traits`]; the
    /// semantic view's order only (LowIR checks traits in order). Not in
    /// the declaration dry run, whose types may be rolled back under the
    /// trait's records (a struct bound's `<S as A>::C` with `trait A where
    /// Option<(Self, u16)>: P` panicked).
    pub(super) fn early_trait_preds(&mut self, trait_def: u32) {
        if !self.semantics
            || self.anon.depth == 0
            || self.declaration_dry
            || self.out.traits.pred_range.contains_key(&trait_def)
        {
            return;
        }
        let Some(&at) = self.out.traits.of_def.get(&trait_def) else {
            return;
        };
        if self.out.traits.decls[at as usize].checked
            || self.early_bounds.insert(trait_def, ()).is_some()
        {
            return;
        }
        let _ = self.check_trait(at as usize);
    }

    fn check_trait(&mut self, at: usize) -> TResult<()> {
        let (def, self_def, term) = {
            let t = &self.out.traits.decls[at];
            (t.def, t.self_def, t.self_term)
        };
        if !self.impl_frames.contains_key(&self_def) {
            self.trait_header(at);
        }
        let (file, _node, item) = self.item_of(def);
        let lifetimes = self.impl_frames[&self_def].lifetimes.clone();
        // Supertraits are predicates of `Self`; where-clauses and inline
        // bounds of the trait's parameters are its own predicates.
        self.open_preds();
        let pushed = self.push_trait_preds(file, &item, &lifetimes, term);
        let (start, end) = self.close_preds();
        let supers_end = start + pushed?;
        self.out.traits.supers.insert(def, (start, supers_end));
        self.out.traits.pred_range.insert(def, (start, end));
        let traits = &self.out.traits;
        let wheres: Vec<u32> = (supers_end..end)
            .filter(|&i| {
                self.out
                    .types
                    .list(traits.preds[i as usize].tref.targs)
                    .first()
                    == Some(&term)
            })
            .collect();
        if !wheres.is_empty() {
            self.out.traits.where_supers.insert(def, wheres);
        }
        self.trait_result_wheres(at, (start, end))?;
        self.trait_self_outlives(def, term, &item);
        self.out.traits.decls[at].checked = true;
        Ok(())
    }

    /// Records trait `def`'s outlives bounds on `Self` (its header's
    /// lifetime bounds and `where Self: 'a` clauses), lowered only when
    /// the trait writes a lifetime bound or a where-clause, and not for
    /// the semantic views (no region check reads them; lowering would
    /// extend their type tables).
    fn trait_self_outlives(&mut self, def: u32, term: TyId, item: &crate::syntax::Item) {
        if self.semantics {
            return;
        }
        let file = self.k.defs[def as usize].file;
        let ast = &self.k.files[file as usize].ast;
        let ItemKind::Trait { bounds, .. } = item.kind else {
            return;
        };
        let header = ast.list(bounds).iter().any(|&raw| {
            matches!(ast.node(NodeId::from_index(raw)).kind, Kind::Bound { value, .. } if self.is_lifetime(file, value))
        });
        if !header && ast.list(item.where_clause).is_empty() {
            return;
        }
        let bounds: Vec<Region> = self
            .owner_outlives(def)
            .into_iter()
            .filter(|p| p.subject == Subject::Type(term))
            .map(|p| p.bound)
            .collect();
        if !bounds.is_empty() {
            self.out.traits.self_outlives.insert(def, bounds);
        }
    }

    /// Rejects a trait that is its own supertrait through any chain.
    fn check_super_cycles(&self) -> TResult<()> {
        let traits = &self.out.traits;
        let n = traits.decls.len();
        // 0 unvisited, 1 on the walk, 2 done.
        let mut state = vec![0u8; n];
        for root in 0..n {
            if state[root] != 0 {
                continue;
            }
            let mut stack: Vec<(usize, usize)> = vec![(root, 0)];
            state[root] = 1;
            while let Some(&mut (t, ref mut next)) = stack.last_mut() {
                let Some(s) = traits
                    .supers_of(traits.decls[t].def)
                    .nth(*next)
                    .map(|p| p.tref.def)
                else {
                    state[t] = 2;
                    stack.pop();
                    continue;
                };
                *next += 1;
                let Some(&u) = traits.of_def.get(&s) else {
                    continue;
                };
                match state[u as usize] {
                    0 => {
                        state[u as usize] = 1;
                        stack.push((u as usize, 0));
                    }
                    1 => {
                        let (file, node, _) = self.item_of(traits.decls[u as usize].def);
                        return Err(self.error(file, node, CYCLE));
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }

    /// Records the trait bounds of an item's generics and where-clauses
    /// (builtin traits keep their instantiation capability bits). The
    /// lifetimes an item's user-trait and callable bounds name, with the
    /// subjects of where-clauses carrying them (rustc binds every lifetime a
    /// bound names early).
    pub(super) fn trait_bound_lifetimes(&self, file: u32, item: &crate::syntax::Item) -> Vec<u32> {
        let source = &self.k.files[file as usize];
        let ast = &source.ast;
        // A callable bound's lifetimes are early bound too (rustc: any
        // lifetime a where clause names, `F: Fn(&'a u8)`).
        let is_user = |b: &u32| {
            let b = NodeId::from_index(*b);
            self.user_trait_of(file, b).is_some() || self.callable_trait_of(file, b).is_some()
        };
        let mut stack: Vec<NodeId> = Vec::new();
        for &raw in ast.list(item.generics) {
            let Some(node) =
                crate::names::walk::active(ast, &source.configured, NodeId::from_index(raw))
            else {
                continue;
            };
            if let Kind::Generic(id) = ast.node(node).kind {
                stack.extend(
                    ast.list(ast.generic(id).bounds)
                        .iter()
                        .filter(|b| is_user(b))
                        .map(|&b| NodeId::from_index(b)),
                );
            }
        }
        for &raw in ast.list(item.where_clause) {
            if let Kind::Where {
                subject, bounds, ..
            } = ast.node(NodeId::from_index(raw)).kind
                && ast.list(bounds).iter().any(is_user)
            {
                stack.push(subject);
                stack.extend(
                    ast.list(bounds)
                        .iter()
                        .filter(|b| is_user(b))
                        .map(|&b| NodeId::from_index(b)),
                );
            }
        }
        let mut out = Vec::new();
        let mut kids = Vec::new();
        while let Some(node) = stack.pop() {
            if let Some(def) = self.reference(file, node, Ns::Lifetime) {
                out.push(def);
            }
            kids.clear();
            crate::names::walk::children(ast, node, &mut kids);
            stack.extend_from_slice(&kids);
        }
        out
    }

    /// The lifetimes the bounds of `item` name (each once): first the
    /// bounds on types (type parameter bounds, then where-clauses with a
    /// type subject, subject first), then those on lifetimes (a bounded
    /// lifetime parameter itself, then its bounds; lifetime where-clauses).
    pub(super) fn bound_lifetime_order(&self, file: u32, item: &crate::syntax::Item) -> Vec<u32> {
        let source = &self.k.files[file as usize];
        let ast = &source.ast;
        // Roots: a syntax subtree, or a lifetime parameter definition.
        let mut types: Vec<Result<NodeId, u32>> = Vec::new();
        let mut lifetimes: Vec<Result<NodeId, u32>> = Vec::new();
        for &raw in ast.list(item.generics) {
            let Some(node) =
                crate::names::walk::active(ast, &source.configured, NodeId::from_index(raw))
            else {
                continue;
            };
            let Kind::Generic(id) = ast.node(node).kind else {
                continue;
            };
            let bounds = ast
                .list(ast.generic(id).bounds)
                .iter()
                .map(|&b| Ok(NodeId::from_index(b)));
            if ast.generic(id).kind != crate::syntax::GenericKind::Lifetime {
                types.extend(bounds);
            } else if !ast.list(ast.generic(id).bounds).is_empty()
                && let Some(&def) = self.def_at.get(&node_key(file, node.index()))
            {
                lifetimes.push(Err(def));
                lifetimes.extend(bounds);
            }
        }
        for &raw in ast.list(item.where_clause) {
            if let Kind::Where {
                subject, bounds, ..
            } = ast.node(NodeId::from_index(raw)).kind
            {
                let roots = match self.is_lifetime(file, subject) {
                    true => &mut lifetimes,
                    false => &mut types,
                };
                roots.push(Ok(subject));
                roots.extend(ast.list(bounds).iter().map(|&b| Ok(NodeId::from_index(b))));
            }
        }
        let mut out: Vec<u32> = Vec::new();
        let mut kids = Vec::new();
        for root in types.into_iter().chain(lifetimes) {
            let mut stack = match root {
                Ok(node) => vec![node],
                Err(def) => {
                    if !out.contains(&def) {
                        out.push(def);
                    }
                    continue;
                }
            };
            while let Some(node) = stack.pop() {
                if let Some(def) = self.reference(file, node, Ns::Lifetime)
                    && !out.contains(&def)
                {
                    out.push(def);
                }
                kids.clear();
                crate::names::walk::children(ast, node, &mut kids);
                stack.extend(kids.iter().rev());
            }
        }
        out
    }

    /// A free function's binder order read from its syntax: the
    /// lifetimes its parameter and result types name in source order,
    /// then those its type bounds name, then the rest; `None` when an
    /// elided lifetime would take an index.
    fn syntax_lifetime_order(
        &self,
        file: u32,
        item: &crate::syntax::Item,
        declared: &[(u32, u32)],
    ) -> Option<Vec<(u32, u32)>> {
        let ItemKind::Function(sig) = item.kind else {
            return None;
        };
        let ast = &self.k.files[file as usize].ast;
        let mut roots: Vec<NodeId> = Vec::new();
        for &raw in ast.list(sig.params) {
            match ast.node(NodeId::from_index(raw)).kind {
                Kind::Parameter { ty: Some(t), .. } => roots.push(t),
                _ => return None,
            }
        }
        roots.extend(sig.result);
        let is_declared = |def: u32| declared.iter().any(|&(d, _)| d == def);
        let mut named: Vec<(u32, u32)> = Vec::new();
        let mut kids = Vec::new();
        for root in roots {
            let mut stack = vec![root];
            while let Some(node) = stack.pop() {
                match ast.node(node).kind {
                    Kind::Type {
                        flavor: crate::syntax::TyFlavor::Ref | crate::syntax::TyFlavor::RefMut,
                        children,
                    } if ast.list(children).len() < 2 => return None,
                    Kind::Path { .. } | Kind::Name => {
                        // A shorthand `T::Out` names the lifetimes of the
                        // bound supplying it (`T: A<'a>` lowers it to `<T
                        // as A<'a>>::Out`: `fn f<'z, 'a, T: A<'a>>(x:
                        // T::Out, w: &'z u8)` binds `'a` first).
                        if let Some(param) = self.shorthand_param(file, node) {
                            let at = self.span(file, node).lo;
                            let lifetimes = self.shorthand_lifetimes(file, item, param)?;
                            named.extend(
                                lifetimes
                                    .into_iter()
                                    .filter(|&d| is_declared(d))
                                    .map(|d| (at, d)),
                            );
                        } else if let Some(def) = self.reference(file, node, Ns::Type)
                            && !self.out.generics_of(def).0.is_empty()
                        {
                            let written = self
                                .path_args(file, node)
                                .iter()
                                .filter(|&&a| self.is_lifetime(file, a))
                                .count();
                            if written < self.out.generics_of(def).0.len() {
                                return None;
                            }
                        }
                    }
                    _ => {}
                }
                if self.is_lifetime(file, node) {
                    let text = &self.k.files[file as usize].text[self.span(file, node).range()];
                    if text == "'_" {
                        return None;
                    }
                    if let Some(def) = self.reference(file, node, Ns::Lifetime)
                        && is_declared(def)
                    {
                        named.push((self.span(file, node).lo, def));
                    }
                }
                kids.clear();
                crate::names::walk::children(ast, node, &mut kids);
                stack.extend(kids.iter().rev());
            }
        }
        named.sort_by_key(|&(at, _)| at);
        let mut order: Vec<u32> = Vec::new();
        let bounds = self.bound_lifetime_order(file, item);
        let rest = declared.iter().map(|&(d, _)| d);
        for def in named
            .into_iter()
            .map(|(_, d)| d)
            .chain(bounds.into_iter().filter(|&d| is_declared(d)))
            .chain(rest)
        {
            if !order.contains(&def) {
                order.push(def);
            }
        }
        Some(order.into_iter().zip(0..).collect())
    }

    /// The type parameter a shorthand path `T::Out` (`node`) projects
    /// from ([`Cx::param_paths`]).
    fn shorthand_param(&self, file: u32, node: NodeId) -> Option<u32> {
        self.param_paths.get(&node_key(file, node.index())).copied()
    }

    /// The lifetimes the one trait bound of type parameter `param` that
    /// names any (inline or in a where-clause) names, in source order;
    /// `None` when several do (the syntax does not show which supplies a
    /// shorthand's member). Outlives bounds name none.
    fn shorthand_lifetimes(
        &self,
        file: u32,
        item: &crate::syntax::Item,
        param: u32,
    ) -> Option<Vec<u32>> {
        let source = &self.k.files[file as usize];
        let ast = &source.ast;
        let mut bounds: Vec<NodeId> = Vec::new();
        for &raw in ast.list(item.generics) {
            let Some(node) =
                crate::names::walk::active(ast, &source.configured, NodeId::from_index(raw))
            else {
                continue;
            };
            if let Kind::Generic(id) = ast.node(node).kind
                && self.def_at.get(&node_key(file, node.index())) == Some(&param)
            {
                bounds.extend(
                    ast.list(ast.generic(id).bounds)
                        .iter()
                        .map(|&b| NodeId::from_index(b)),
                );
            }
        }
        for &raw in ast.list(item.where_clause) {
            if let Kind::Where {
                subject,
                bounds: list,
                ..
            } = ast.node(NodeId::from_index(raw)).kind
                && self.reference(file, subject, Ns::Type) == Some(param)
                && matches!(ast.node(subject).kind, Kind::Name)
            {
                bounds.extend(ast.list(list).iter().map(|&b| NodeId::from_index(b)));
            }
        }
        let mut found: Option<Vec<u32>> = None;
        let mut kids = Vec::new();
        for bound in bounds {
            if self.is_lifetime(file, bound) {
                continue;
            }
            let mut names: Vec<(u32, u32)> = Vec::new();
            let mut stack = vec![bound];
            while let Some(node) = stack.pop() {
                if self.is_lifetime(file, node)
                    && let Some(def) = self.reference(file, node, Ns::Lifetime)
                {
                    names.push((self.span(file, node).lo, def));
                }
                kids.clear();
                crate::names::walk::children(ast, node, &mut kids);
                stack.extend(kids.iter().rev());
            }
            if names.is_empty() {
                continue;
            }
            if found.is_some() {
                return None;
            }
            names.sort_by_key(|&(at, _)| at);
            found = Some(names.into_iter().map(|(_, d)| d).collect());
        }
        Some(found.unwrap_or_default())
    }

    pub fn push_item_bounds(
        &mut self,
        file: u32,
        item: &crate::syntax::Item,
        lifetimes: &[(u32, u32)],
    ) -> TResult<()> {
        let source = &self.k.files[file as usize];
        let ast = &source.ast;
        let mut found: Vec<(TyId, u32)> = Vec::new();
        for &raw in ast.list(item.generics) {
            let Some(node) =
                crate::names::walk::active(ast, &source.configured, NodeId::from_index(raw))
            else {
                continue;
            };
            let Kind::Generic(id) = ast.node(node).kind else {
                continue;
            };
            let Some(&pdef) = self.def_at.get(&node_key(file, node.index())) else {
                continue;
            };
            let Some(&term) = self.out.param_terms.get(&pdef) else {
                continue;
            };
            for &bound in ast.list(ast.generic(id).bounds) {
                found.push((term, bound));
            }
        }
        let mut wheres: Vec<(NodeId, ListId, Option<ListId>)> = Vec::new();
        for &raw in ast.list(item.where_clause) {
            if let Kind::Where {
                has_binder,
                binders,
                subject,
                bounds,
            } = ast.node(NodeId::from_index(raw)).kind
                && !self.is_lifetime(file, subject)
                && (self.quantifiers || !has_binder)
            {
                wheres.push((subject, bounds, has_binder.then_some(binders)));
            }
        }
        // A parameter's or where-clause's bound with an elided lifetime is
        // rustc's E0637 (a supertrait's stays the elision failure).
        for (term, bound) in found {
            self.push_trait_bound(file, lifetimes, T::canon(term), NodeId::from_index(bound))
                .map_err(super::assume::anonymous_bound)?;
        }
        for (subject, bounds, binder) in wheres {
            let bound_nodes: Vec<u32> = self.k.files[file as usize].ast.list(bounds).to_vec();
            if !bound_nodes
                .iter()
                .any(|&b| self.user_trait_of(file, NodeId::from_index(b)).is_some())
            {
                continue;
            }
            // A where-clause binder scopes its subject and bounds.
            let own = binder.map(|b| self.binder_lifetimes(file, b));
            let outer = self.open_quantifier(own);
            let done = self.push_where_bounds(file, lifetimes, subject, &bound_nodes);
            self.close_quantifier(outer);
            done?;
        }
        Ok(())
    }

    /// Pushes where-clause `subject: bounds`' user-trait predicates.
    fn push_where_bounds(
        &mut self,
        file: u32,
        lifetimes: &[(u32, u32)],
        subject: NodeId,
        bounds: &[u32],
    ) -> TResult<()> {
        let mut nodes = Vec::new();
        let t = {
            let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
            lower.declare(lifetimes.to_vec());
            self.quantify(&mut lower);
            self.lower(&mut lower, subject)?
        };
        self.record_nodes(file, &nodes);
        for &b in bounds {
            self.push_trait_bound(file, lifetimes, t, NodeId::from_index(b))
                .map_err(super::assume::anonymous_bound)?;
        }
        Ok(())
    }

    /// The source trait a bound names, if any.
    pub fn user_trait_of(&self, file: u32, bound: NodeId) -> Option<u32> {
        let ast = &self.k.files[file as usize].ast;
        let Kind::Bound {
            value,
            maybe: false,
            ..
        } = ast.node(bound).kind
        else {
            return None;
        };
        // A `Clone` bound stays builtin when the trait is typed.
        self.reference(file, value, Ns::Type)
            .filter(|&d| self.is_user_trait(d) && !self.k.library.is_clone_trait(d))
    }

    /// [`Cx::push_trait_bound`] for another owner's bound list (an
    /// associated type declaration's).
    pub(super) fn push_trait_bound_on(
        &mut self,
        file: u32,
        lifetimes: &[(u32, u32)],
        subject: T,
        bound: NodeId,
    ) -> TResult<Option<u32>> {
        self.push_trait_bound(file, lifetimes, subject, bound)
    }

    /// Pushes the predicate `subject: Trait<..>` of a user-trait bound.
    fn push_trait_bound(
        &mut self,
        file: u32,
        lifetimes: &[(u32, u32)],
        subject: T,
        bound: NodeId,
    ) -> TResult<Option<u32>> {
        if let Some(t) = self.user_trait_of(file, bound)
            && self.builtin_auto(t).is_some()
        {
            self.check_auto_bound_args(file, bound)?;
        }
        let Some(trait_def) = self.user_trait_of(file, bound) else {
            // The generic view's callable bound rows.
            if let (Some(kind), Some(t)) =
                (self.callable_view_kind(file, bound), subject.as_canon())
            {
                self.callable_header_types(file, lifetimes, t, (bound, kind));
            }
            return Ok(None);
        };
        let ast = &self.k.files[file as usize].ast;
        let Kind::Bound { value, .. } = ast.node(bound).kind else {
            return Ok(None);
        };
        // A trait-position binder scopes the bound.
        let Some(own) = self.bound_binder(file, bound)? else {
            return self.push_trait_bound_in(file, lifetimes, subject, (bound, value, trait_def));
        };
        let outer = self.open_quantifier(Some(own));
        // The subject, lowered outside the binder, sits under it; a new
        // shifted one interns after the bound's constraint values
        // (`result-captured-owner`: `type Item: for<'a> A<'a, Out = (&'a
        // u8, &'x u8)>` in `trait Family<'x>` interns `&'^1_0 u8` and the
        // tuple before `<Self as Family<'^1_0>>::Item`).
        let subject = match subject.as_canon() {
            Some(t) => {
                let mark = self.out.types.mark();
                let mut shifted = self.canonical_subject(t);
                if shifted as usize >= mark.types() {
                    self.out.types.rollback(mark);
                    self.lower_constraint_values(file, lifetimes, value);
                    shifted = self.canonical_subject(t);
                }
                T::canon(shifted)
            }
            None => subject,
        };
        let done = self.push_trait_bound_in(file, lifetimes, subject, (bound, value, trait_def));
        self.close_quantifier(outer);
        done
    }

    /// [`Cx::push_trait_bound`] under the active quantifier.
    fn push_trait_bound_in(
        &mut self,
        file: u32,
        lifetimes: &[(u32, u32)],
        subject: T,
        (bound, value, trait_def): (NodeId, NodeId, u32),
    ) -> TResult<Option<u32>> {
        let segment = self.callable_sugar(file, value, trait_def);
        let mut nodes = Vec::new();
        let (tref, sugar) = {
            let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
            lower.declare(lifetimes.to_vec());
            self.quantify(&mut lower);
            lower.sugar = segment.map(|_| self.sugar_state(&lower));
            (
                self.trait_ref(&mut lower, value, trait_def, subject)?,
                lower.sugar,
            )
        };
        self.record_nodes(file, &nodes);
        // A callable bound's elided input lifetimes are its own late ones.
        let opened = self.open_sugar_binder(sugar);
        let done = self.push_bound_pred(file, lifetimes, (bound, value), tref, segment.zip(sugar));
        if let Some(outer) = opened {
            self.close_quantifier(outer);
        }
        done
    }

    /// Pushes bound predicate `tref` and its constraints (a callable
    /// bound's output equality, `sugar`).
    fn push_bound_pred(
        &mut self,
        file: u32,
        lifetimes: &[(u32, u32)],
        (bound, value): (NodeId, NodeId),
        tref: TraitRef,
        sugar: Option<(NodeId, super::callsugar::Sugar)>,
    ) -> TResult<Option<u32>> {
        let env = self.env_ref(tref);
        if self.canonical_quantifier {
            let subject = self.out.types.list(tref.targs)[0];
            let key = crate::names::node_key(file, bound.index());
            self.out
                .quantified_canon
                .insert(key, (subject, super::semantic::Bound::Trait(tref)));
        }
        let at = self.out.traits.push_pred(TraitPred {
            tref: env,
            file,
            node: bound.index(),
        });
        self.note_quantified(file, bound.index());
        self.push_constraints(file, lifetimes, value, tref)?;
        if let Some((segment, sugar)) = sugar {
            self.push_sugar_output(file, lifetimes, segment, tref, sugar)?;
        }
        Ok(Some(at))
    }

    /// Opens a predicate frame: the predicates pushed until the matching
    /// [`Cx::close_preds`] are its recorder's. A bound's const argument
    /// can make an early evaluation record another item's predicates
    /// (an aggregate's, an impl's) while a recorder pushes; ranges are
    /// contiguous per item, so those must not land inside its range.
    pub(super) fn open_preds(&mut self) {
        self.out.traits.frames.push(Vec::new());
    }

    /// Closes the innermost predicate frame: its predicates as one
    /// contiguous range, moved after the blocks other recorders pushed
    /// meanwhile when they interleave (with their constraint outlives).
    pub(super) fn close_preds(&mut self) -> (u32, u32) {
        let t = &mut self.out.traits;
        let own = t.frames.pop().expect("an open predicate frame");
        if !t.frames.is_empty() {
            t.nested_closes += 1;
        }
        let n = own.len() as u32;
        let (Some(&first), Some(&last)) = (own.first(), own.last()) else {
            let end = t.preds.len() as u32;
            return (end, end);
        };
        if last - first + 1 == n {
            return (first, last + 1);
        }
        let start = t.preds.len() as u32;
        for (k, &i) in (0u32..).zip(&own) {
            let p = t.preds[i as usize];
            t.preds.push(p);
            if let Some(outlives) = t.constraint_outlives.remove(&i) {
                t.constraint_outlives.insert(start + k, outlives);
            }
        }
        (start, start + n)
    }

    /// Drops scratch range `range` (a closed frame's) when nothing was
    /// pushed after it; otherwise it stays, unreferenced.
    pub(super) fn drop_preds(&mut self, range: (u32, u32)) {
        if range.0 < range.1 && range.1 as usize == self.out.traits.preds.len() {
            self.out.traits.withdrawn += 1;
            self.out.traits.preds.truncate(range.0 as usize);
        }
    }

    /// The canonical application of `trait_def` a path writes for
    /// `subject` in a declaration frame.
    pub fn trait_ref(
        &mut self,
        lower: &mut Lower<'_>,
        path: NodeId,
        trait_def: u32,
        subject: T,
    ) -> TResult<TraitRef> {
        let (args, targs) = self.trait_ref_terms(lower, path, trait_def, subject)?;
        let Some(items) = targs
            .iter()
            .map(|t| t.as_canon())
            .collect::<Option<Vec<TyId>>>()
        else {
            // A body annotation's `_` where no local object takes it: at
            // the first written argument naming one, else the path.
            let file = lower.file;
            let written = self.path_args(file, path);
            let written = self.positional_args(file, &written);
            let at = targs[1..]
                .iter()
                .zip(&written)
                .find(|(t, _)| t.as_canon().is_none())
                .map_or(path, |(_, &n)| n);
            return Err(self.error(file, at, super::UNSUPPORTED));
        };
        let targs = self.out.types.intern_list(&items);
        Ok(TraitRef {
            def: trait_def,
            args,
            targs,
        })
    }

    /// [`Cx::trait_ref`]'s lifetime arguments and type arguments, local
    /// where a body's annotation writes `_` (an object's).
    pub fn trait_ref_terms(
        &mut self,
        lower: &mut Lower<'_>,
        path: NodeId,
        trait_def: u32,
        subject: T,
    ) -> TResult<(List, Vec<T>)> {
        let file = lower.file;
        if let Some(segment) = self.paren_segment(file, path) {
            // A source callable trait's inputs are its tuple argument
            // ([`super::callsugar`]).
            if self.callable_sugar(file, path, trait_def) != Some(segment) {
                return Err(self.error(file, segment, super::elab::PAREN_ARGS));
            }
            let tuple = self.sugar_inputs(lower, segment)?;
            return Ok((List::EMPTY, vec![subject, tuple]));
        }
        let written = self.path_args(file, path);
        let regions = self.trait_lifetime_args(lower, path, trait_def)?;
        // Its parameters' object lifetime defaults under its lifetime
        // arguments.
        lower.containers = self.container_defaults(trait_def).map(|c| {
            c.iter()
                .map(|d| {
                    d.map(|r| match r.as_bound() {
                        Some((super::object::CONTAINER_DEPTH, k))
                            if (k as usize) < regions.len() =>
                        {
                            regions[k as usize]
                        }
                        _ => r,
                    })
                })
                .collect()
        });
        let saved_regions = lower.path_regions.replace(regions);
        lower.path_lifetimes = Some((path, trait_def));
        let targs_res = self.type_args_with(
            lower,
            path,
            &written,
            trait_def,
            Omitted::Default,
            &[subject],
        );
        let regions = lower.path_regions.take().unwrap_or_default();
        lower.path_regions = saved_regions;
        let targs = targs_res?;
        let raws: Vec<u32> = regions.iter().map(|r| r.raw()).collect();
        Ok((self.out.types.intern_list(&raws), targs))
    }

    /// The lifetime arguments a trait path writes, or fresh ones.
    pub(super) fn trait_lifetime_args(
        &mut self,
        lower: &mut Lower<'_>,
        path: NodeId,
        trait_def: u32,
    ) -> TResult<Vec<super::ty::Region>> {
        // An imported trait's are its provider's (version 12).
        if self.k.imported.contains(trait_def) {
            let count = self
                .out
                .traits
                .of_def
                .get(&trait_def)
                .map_or(0, |&at| self.out.traits.decls[at as usize].lifetimes);
            return self.lifetime_list(lower, path, count as usize);
        }
        if self.stated_trait(trait_def) {
            return Ok(Vec::new());
        }
        let count = {
            let (tf, _, titem) = self.item_of(trait_def);
            self.declared_lifetimes(tf, &titem).len()
        };
        self.lifetime_list(lower, path, count)
    }

    /// Whether function `def` has a body.
    pub fn has_body(&self, def: u32) -> bool {
        // An imported trait's member by its provider's record.
        if let Some(flags) = self.imported_member_flags(def) {
            return flags & crate::metadata::MEMBER_PROVIDED != 0;
        }
        // A library trait's methods are required, but for the
        // comparison traits' provided ones (`ne`, `lt`, `min`, ...).
        if self.is_library_trait_member(def) {
            return self.k.library.cmp_method(def).is_some_and(|(_, i)| i > 0);
        }
        let (_, _, item) = self.item_of(def);
        matches!(item.kind, ItemKind::Function(sig) if sig.body.is_some())
    }

    /// The number of type and const parameters `def` declares itself.
    pub fn own_param_count(&self, def: u32) -> usize {
        let parent = match (
            self.out.traits.member_of.get(&def),
            self.out.traits.impl_member.get(&def),
        ) {
            (Some(&t), _) => self.params_of(self.out.traits.decls[t as usize].def).len(),
            (_, Some(&i)) => self
                .params_of(self.out.traits.impls[i as usize].self_def)
                .len(),
            _ => match self.out.inherent.members.get(&def) {
                Some(&s) => self.params_of(s).len(),
                None => 0,
            },
        };
        self.params_of(def).len() - parent
    }

    /// Records a function's trait predicates with its parameters, before
    /// its signature, when it declares no lifetimes (the declaration
    /// order); a function with lifetimes records them after every
    /// signature, in its binder frame.
    pub fn early_fn_bounds(&mut self, def: u32) -> TResult<()> {
        let (file, _, item) = self.item_of(def);
        let declared = self.declared_lifetimes(file, &item);
        let step = if declared.is_empty() {
            BoundStep::Record
        } else {
            // The bounds' types are interned before the signature in its
            // binder order, when the syntax shows that order; the
            // predicates are recorded after every signature.
            match self.syntax_lifetime_order(file, &item, &declared) {
                Some(order) => BoundStep::Ordered(order),
                None => return Ok(()),
            }
        };
        // The semantic view interns a free function's parameter and
        // result types before its bounds' (`dot-context-run`; with
        // lifetimes, the types that order is read from, `subject-
        // equivalent`: `x: &'b u8` before the where subject `&'a u8`),
        // which lower at its first projection node.
        let (step, error) = match self.semantics {
            true => self.intern_signature_types(def, Some(step)),
            false => (Some(step), None),
        };
        if let Some(error) = error {
            return Err(error);
        }
        match step {
            Some(step) => self.run_bound_step(def, step),
            None => Ok(()),
        }
    }

    /// Records aggregate `def`'s trait predicates for an early evaluation
    /// (a const argument, or an initializer it reads), which proves them
    /// at its struct expressions, constructor calls and values before
    /// [`Cx::collect_fn_bounds`] records every item's: rustc proves an
    /// aggregate's bounds wherever its type is used (E0277 for
    /// `W::<u16>(3, None)` in `X<{..}>` with `struct W<T: P>`). A bound
    /// that fails to lower is left to the later collection.
    pub(super) fn early_adt_bounds(&mut self, def: u32) {
        if self.bounds_collected || self.anon.depth == 0 || self.early_bounds.contains_key(&def) {
            return;
        }
        if !matches!(
            self.k.defs[def as usize].kind,
            DefKind::Struct | DefKind::Enum
        ) || self.k.defs[def as usize].file == NONE
        {
            return;
        }
        // Re-entering while its bounds lower finds none yet.
        self.early_bounds.insert(def, ());
        let (file, _, item) = self.item_of(def);
        let lifetimes = self.declared_lifetimes(file, &item);
        let (done, (start, end)) = self.item_bounds(file, &item, &lifetimes);
        match done {
            Ok(()) => {
                if end > start {
                    self.out.traits.pred_range.insert(def, (start, end));
                }
                self.early_adts.push(def);
            }
            Err(_) => {
                self.drop_preds((start, end));
                self.early_bounds.remove(&def);
            }
        }
    }

    /// Records the trait predicates of every function, aggregate and
    /// inherent impl (traits and trait impls record theirs when checked).
    pub fn collect_fn_bounds(&mut self) -> TResult<()> {
        let k = self.k;
        self.bounds_collected = true;
        for def in k.own_defs() {
            let d = &k.defs[def as usize];
            // An aggregate an early evaluation recorded still has its
            // semantic view's late steps.
            let aggregate = matches!(d.kind, DefKind::Struct | DefKind::Enum);
            let early = self.early_bounds.contains_key(&def);
            if d.file == NONE || early && !aggregate {
                continue;
            }
            let lifetimes: Vec<(u32, u32)> = match d.kind {
                DefKind::Function if self.out.def_ty[def as usize] != NONE => self
                    .out
                    .generics_of(def)
                    .0
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| p.def != NONE)
                    .map(|(index, p)| (p.def, index as u32))
                    .collect(),
                DefKind::Struct | DefKind::Enum => {
                    let (file, _, item) = self.item_of(def);
                    self.declared_lifetimes(file, &item)
                }
                // An alias's written bounds, for the semantic view.
                DefKind::Alias
                    if self.semantics
                        && !self.out.traits.assoc_of.contains_key(&def)
                        && self.out.generics.contains_key(&def) =>
                {
                    let (file, _, item) = self.item_of(def);
                    self.declared_lifetimes(file, &item)
                }
                DefKind::SelfType
                    if self.out.inherent.selfs.contains_key(&def)
                        || self.drops.selfs.contains_key(&def) =>
                {
                    let (file, _, item) = self.item_of(def);
                    self.declared_lifetimes(file, &item)
                }
                _ => continue,
            };
            let (file, _, item) = self.item_of(def);
            if !early {
                let (done, (start, end)) = self.item_bounds(file, &item, &lifetimes);
                done?;
                if end > start {
                    self.out.traits.pred_range.insert(def, (start, end));
                }
            }
            if self.semantics && aggregate {
                self.late_adt_wheres(def)?;
                self.late_header_predicates(def, &lifetimes);
                self.normal_predicates(def);
            }
        }
        // Impls' built-in where-clauses on composite subjects, once the
        // impls are indexed, and what every declaration's clauses size.
        for def in k.own_defs() {
            let d = &k.defs[def as usize];
            if d.file != NONE
                && d.kind == DefKind::SelfType
                && (self.out.traits.impl_of.contains_key(&def)
                    || self.out.inherent.selfs.contains_key(&def))
            {
                self.impl_assumptions(def, false)?;
            }
            if d.file != NONE
                && matches!(
                    d.kind,
                    DefKind::Function
                        | DefKind::SelfType
                        | DefKind::Trait
                        | DefKind::Struct
                        | DefKind::Enum
                )
            {
                self.assume_sized_wheres(def);
            }
        }
        self.judge_late_sizes()?;
        self.judge_deferred_uses()?;
        self.judge_deferred_unions()?;
        // Functions' predicate nodes, normalized once the impls are indexed
        // (an impl member's `Self::Len` is the impl's own definition).
        if self.semantics {
            for def in k.own_defs() {
                if k.defs[def as usize].file != NONE
                    && k.defs[def as usize].kind == DefKind::Function
                    && self.out.def_ty[def as usize] != NONE
                {
                    let lifetimes: Vec<(u32, u32)> = self
                        .out
                        .generics_of(def)
                        .0
                        .iter()
                        .enumerate()
                        .filter(|(_, p)| p.def != NONE)
                        .map(|(index, p)| (p.def, index as u32))
                        .collect();
                    self.late_header_predicates(def, &lifetimes);
                }
            }
        }
        Ok(())
    }
}

/// The outermost constructor of a `Self` type, which an impl must share
/// with a goal to match it; `None` for a parameter.
pub fn head_key(types: &Types, ty: TyId) -> Option<u64> {
    Some(match types.kind(ty) {
        TyKind::Param { .. }
        | TyKind::ConstParam { .. }
        | TyKind::Projection { .. }
        | TyKind::Opaque { .. } => return None,
        TyKind::Never => 1,
        TyKind::Prim(p) => 2 | u64::from(p) << 8,
        TyKind::Tuple(items) => 3 | (types.list(items).len() as u64) << 8,
        TyKind::Array { .. } | TyKind::ArrayN { .. } => 4,
        TyKind::Slice(_) => 5,
        TyKind::Pointer { mutable, .. } => 6 | u64::from(mutable) << 8,
        TyKind::Reference { mutable, .. } => 7 | u64::from(mutable) << 8,
        TyKind::Function { params, .. } => 8 | (types.list(params).len() as u64) << 8,
        TyKind::FnItem { def, .. } => 9 | u64::from(def) << 8,
        TyKind::Adt { def, .. } => adt_head(def),
        TyKind::ConstValue { .. } => 11,
        // A trait object by its principal.
        TyKind::Dynamic { shape, .. } => 12 | u64::from(types.dyn_shape(shape).principal) << 8,
        // A closure by its id: only the builtin rules apply.
        TyKind::Closure { id, .. } => 13 | u64::from(id) << 8,
        // A pattern type by its pattern.
        TyKind::Pattern { pat, .. } => 14 | u64::from(pat) << 8,
        // An extern type by its definition.
        TyKind::Foreign { def } => 15 | u64::from(def) << 8,
    })
}

/// [`head_key`] of an aggregate `def`'s types.
pub fn adt_head(def: u32) -> u64 {
    10 | u64::from(def) << 8
}

/// The first type child of `ty`, the second level of the impl index
/// ([`Traits::by_arg`]): an aggregate's first type argument, a
/// reference's or pointer's referent, an element, a tuple's first item.
pub fn first_child(types: &Types, ty: TyId) -> Option<TyId> {
    match types.kind(ty) {
        TyKind::Adt { targs: list, .. } | TyKind::Tuple(list) => types.list(list).first().copied(),
        TyKind::Reference {
            referent: inner, ..
        }
        | TyKind::Pointer { pointee: inner, .. } => Some(inner),
        TyKind::Array { elem, .. }
        | TyKind::ArrayN { elem, .. }
        | TyKind::Slice(elem)
        | TyKind::Pattern { base: elem, .. } => Some(elem),
        _ => None,
    }
}

/// Inserts `at` into the ascending `list`.
pub(super) fn insert_sorted(list: &mut Vec<u32>, at: u32) {
    if list.last().is_none_or(|&l| l < at) {
        list.push(at);
    } else {
        let place = list.partition_point(|&i| i < at);
        list.insert(place, at);
    }
}

impl Traits {
    /// Indexes impl `at` of `trait_def` by its `Self` template
    /// `self_ty`'s head and first argument's head, in impl order.
    pub fn index_head(&mut self, types: &Types, trait_def: u32, at: u32, self_ty: TyId) {
        if self.negative.contains_key(&at) {
            match head_key(types, self_ty) {
                Some(key) => {
                    insert_sorted(self.negative_head.entry((trait_def, key)).or_default(), at)
                }
                None => insert_sorted(self.negative_blanket.entry(trait_def).or_default(), at),
            }
            return;
        }
        let Some(key) = head_key(types, self_ty) else {
            insert_sorted(self.blanket.entry(trait_def).or_default(), at);
            return;
        };
        insert_sorted(self.by_head.entry((trait_def, key)).or_default(), at);
        match first_child(types, self_ty).and_then(|c| head_key(types, c)) {
            Some(sub) if types.is_plain(self_ty) => {
                let list = self.settled_arg.entry((trait_def, key, sub));
                insert_sorted(list.or_default(), at);
                insert_sorted(self.by_self.entry((trait_def, self_ty)).or_default(), at);
            }
            Some(sub) => insert_sorted(self.by_arg.entry((trait_def, key, sub)).or_default(), at),
            None => insert_sorted(self.open_head.entry((trait_def, key)).or_default(), at),
        }
    }

    /// Whether `trait_def` has a blanket impl or one of head `key`
    /// ([`head_key`]): whether [`Traits::candidates`] is nonempty for a
    /// `Self` of that head, without listing it.
    pub fn may_have_head(&self, trait_def: u32, key: u64) -> bool {
        self.has_blanket(trait_def)
            || self
                .by_head
                .get(&(trait_def, key))
                .is_some_and(|v| !v.is_empty())
    }

    /// Whether an impl of `trait_def`, positive or negative, may name a
    /// `Self` of head `key` (`None`: no head): rustc's relevant impls,
    /// which rule out an auto trait's structural candidate.
    pub fn relevant(&self, trait_def: u32, key: Option<u64>) -> bool {
        let negative_blanket = self
            .negative_blanket
            .get(&trait_def)
            .is_some_and(|b| !b.is_empty());
        match key {
            Some(key) => {
                negative_blanket
                    || self.may_have_head(trait_def, key)
                    || self
                        .negative_head
                        .get(&(trait_def, key))
                        .is_some_and(|v| !v.is_empty())
            }
            None => negative_blanket || self.has_blanket(trait_def),
        }
    }

    /// The negative impls of `trait_def` that may name a `Self` of head
    /// `key` (`None`: any head), unordered.
    pub fn negatives(&self, trait_def: u32, key: Option<u64>) -> impl Iterator<Item = u32> + '_ {
        let blanket = self
            .negative_blanket
            .get(&trait_def)
            .into_iter()
            .flatten()
            .copied();
        let headed: Box<dyn Iterator<Item = u32> + '_> = match key {
            Some(key) => Box::new(
                self.negative_head
                    .get(&(trait_def, key))
                    .into_iter()
                    .flatten()
                    .copied(),
            ),
            // Negative impls are few: a blanket impl reads every head's.
            None => Box::new(
                self.negative_head
                    .iter()
                    .filter(move |((t, _), _)| *t == trait_def)
                    .flat_map(|(_, v)| v.iter().copied()),
            ),
        };
        blanket.chain(headed)
    }

    /// Whether `trait_def` has a blanket impl.
    pub fn has_blanket(&self, trait_def: u32) -> bool {
        self.blanket.get(&trait_def).is_some_and(|b| !b.is_empty())
    }

    /// The impls of `trait_def` whose `Self` may match `self_ty`, in
    /// definition order.
    pub fn candidates(
        &self,
        types: &Types,
        trait_def: u32,
        self_ty: TyId,
    ) -> crate::short::Short<u32, 8> {
        let Some(key) = head_key(types, self_ty) else {
            return crate::short::Short::of(
                self.blanket.get(&trait_def).map_or(&[][..], Vec::as_slice),
                0,
            );
        };
        let sub = first_child(types, self_ty).and_then(|c| head_key(types, c));
        match sub {
            Some(sub) if types.is_plain(self_ty) => {
                let own = self.by_self.get(&(trait_def, self_ty));
                self.narrowed((trait_def, key, sub), listed(own))
            }
            _ => self.candidates_by(trait_def, key, sub),
        }
    }

    /// [`Traits::candidates`] for a `Self` of head `key` whose first
    /// argument has head `sub` (`None`: unknown or a parameter).
    pub fn candidates_by(
        &self,
        trait_def: u32,
        key: u64,
        sub: Option<u64>,
    ) -> crate::short::Short<u32, 8> {
        match sub {
            Some(sub) => {
                let settled = self.settled_arg.get(&(trait_def, key, sub));
                self.narrowed((trait_def, key, sub), listed(settled))
            }
            None => merged(&[
                listed(self.blanket.get(&trait_def)),
                listed(self.by_head.get(&(trait_def, key))),
            ]),
        }
    }

    /// The impls of a trait that may match a `Self` of a head and a first
    /// argument's head, those of a settled `Self` being `settled`.
    fn narrowed(
        &self,
        (trait_def, key, sub): (u32, u64, u64),
        settled: &[u32],
    ) -> crate::short::Short<u32, 8> {
        merged(&[
            listed(self.blanket.get(&trait_def)),
            listed(self.open_head.get(&(trait_def, key))),
            listed(self.by_arg.get(&(trait_def, key, sub))),
            settled,
        ])
    }
}

fn listed(list: Option<&Vec<u32>>) -> &[u32] {
    list.map_or(&[], Vec::as_slice)
}

/// The members of up to four ascending `lists`, which share none, in order.
fn merged(lists: &[&[u32]]) -> crate::short::Short<u32, 8> {
    let total: usize = lists.iter().map(|l| l.len()).sum();
    if let Some(all) = lists.iter().find(|l| l.len() == total) {
        return crate::short::Short::of(all, 0);
    }
    let mut out = match total <= 8 {
        true => crate::short::Short::new(0),
        false => crate::short::Short::Spilled(Vec::with_capacity(total)),
    };
    let mut at = [0; 4];
    for _ in 0..total {
        let rest = lists.iter().zip(&at).enumerate();
        let first = rest.filter_map(|(i, (l, &k))| l.get(k).map(|&imp| (imp, i)));
        let (imp, i) = first.min().expect("a member is left");
        out.push(imp);
        at[i] += 1;
    }
    out
}

/// Matches `template` (over the parameters whose definitions `params`
/// lists, by index) against the concrete `ty`, binding `out[index]`;
/// regions never decide. The goal is erased; the template is compared
/// up to regions without interning its erased form (the reference
/// interns none: `erased-input-lifetime`, no `&'static T` for `impl<'b,
/// T> P for &'b T`).
pub fn match_concrete(
    types: &mut Types,
    template: TyId,
    ty: TyId,
    params: &[u32],
    out: &mut [TyId],
) -> bool {
    let mut deferred = Vec::new();
    match_deferring(types, template, ty, params, out, &mut deferred) && deferred.is_empty()
}

/// [`match_concrete`] that sets aside each projection part of
/// `template` naming the parameters (`<I as IntoIterator>::Item`) with
/// its counterpart in `deferred`, for the caller to normalize once the
/// other parts bind them (alloc's `impl<I: IntoIterator, A: Allocator>
/// SpecExtend<I> for LinkedList<I::Item, A>`).
pub fn match_deferring(
    types: &mut Types,
    template: TyId,
    ty: TyId,
    params: &[u32],
    out: &mut [TyId],
    deferred: &mut Vec<(TyId, TyId)>,
) -> bool {
    let ty = types.erase_regions(ty);
    let mut pairs = Short::<_, 16>::of(&[(template, ty)], (template, ty));
    while let Some((a, b)) = pairs.pop() {
        if !types.has_params(a) {
            if super::assoc::same_erased(types, a, b) {
                continue;
            }
            return false;
        }
        match (types.kind(a), types.kind(b)) {
            (TyKind::Param { def, index } | TyKind::ConstParam { def, index, .. }, _)
                if params.contains(&def) =>
            {
                let slot = &mut out[index as usize];
                // Erased types that differ only in how they spell their
                // regions are one binding: a struct expression type
                // checking typed without an expectation has no lifetime
                // arguments (`Vec<R<'static>>: FromIterator<R<>>` at a
                // collect's instance).
                if *slot == NONE {
                    *slot = b;
                } else if *slot != b && !super::assoc::same_erased(types, *slot, b) {
                    return false;
                }
            }
            (
                TyKind::Adt {
                    def: d, targs: x, ..
                },
                TyKind::Adt {
                    def: e, targs: y, ..
                },
            ) if d == e => {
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
                    referent: x,
                    ..
                },
                TyKind::Reference {
                    mutable: n,
                    referent: y,
                    ..
                },
            )
            | (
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
            // An object's arguments (`impl<T> K for dyn A<T>`), where no
            // binder of its own could escape into a parameter: in the
            // typer a quantified object's never do, and an instance's
            // binder tells `dyn FnMut(A)` from `dyn FnMut(&A)`.
            (
                TyKind::Dynamic {
                    shape: s, targs: x, ..
                },
                TyKind::Dynamic {
                    shape: t, targs: y, ..
                },
            ) if s == t && (types.keeps_binders() || types.dyn_shape(s).binders == 0) => {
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
            ) if (l, h) == (m, i) => pairs.push((x, y)),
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
                    binders: h,
                    is_unsafe: u,
                    c_abi: c,
                    params: x,
                    result: r,
                },
                TyKind::Function {
                    binders: k,
                    is_unsafe: v,
                    c_abi: d,
                    params: y,
                    result: q,
                },
            ) if (u, c) == (v, d)
                && (h == k || !types.keeps_binders())
                && types.list(x).len() == types.list(y).len() =>
            {
                pairs.extend(
                    types
                        .list(x)
                        .iter()
                        .copied()
                        .zip(types.list(y).iter().copied()),
                );
                pairs.push((r, q));
            }
            (TyKind::Projection { .. }, _) => deferred.push((a, b)),
            _ => {
                if !super::assoc::same_erased(types, a, b) {
                    return false;
                }
            }
        }
    }
    true
}
