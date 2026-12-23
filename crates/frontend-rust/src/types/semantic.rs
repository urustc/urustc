//! The `--emit-semantics` view (PA19): the associated-item inventory,
//! declared parameters and predicates, validated user-trait impls, and
//! the method and path selections body typing made.
//!
//! [`Cx::collect_semantics`](super::semantic_decls) gathers the
//! declaration records once every body is typed; body typing appends
//! calls, paths and implementation uses as it selects them. The writer
//! ([`super::semantic_text`]) sorts maps by declaration or `(file, node)`
//! identity only at this boundary.

use super::TResult;
use super::infer::{T, View};
use super::traits::TraitRef;
use super::ty::{List, Region, Subst, TyId, TyKind};
use crate::names::{DefKind, FxMap, NONE, Ns, node_key};
use crate::syntax::{Kind, NodeId};

/// A site, a projection there and its regions, each with its opened one.
pub type OpenedSignature = (u32, TyId, Vec<(Region, Region)>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnerKind {
    Inherent,
    Trait,
    TraitImpl,
}

#[derive(Clone, Copy, Debug)]
pub struct Owner {
    pub kind: OwnerKind,
    pub self_def: u32,
    pub self_ty: TyId,
    /// The trait a trait owner declares, else [`NONE`].
    pub trait_def: u32,
    pub is_unsafe: bool,
    /// An `auto trait`'s owner.
    pub is_auto: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Member {
    pub def: u32,
    pub owner: u32,
    /// The receiver's type and reference depth.
    pub receiver: Option<(TyId, u32)>,
}

#[derive(Clone, Copy, Debug)]
pub enum Arg {
    Type(TyId),
    Region(Region),
}

#[derive(Clone, Copy, Debug)]
pub struct Param {
    pub owner: u32,
    pub binding: u32,
    pub arg: Arg,
    pub default: TyId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bound {
    Copy,
    Clone,
    Sized,
    Outlives(Region),
    Trait(TraitRef),
    /// An associated equality's value; the subject is its projection
    /// (`projection-equal`, PA20).
    Equal(TyId),
}

#[derive(Clone, Copy, Debug)]
pub struct Pred {
    pub owner: u32,
    pub source: (u32, u32),
    pub subject: TyId,
    pub bound: Bound,
}

#[derive(Clone, Copy, Debug)]
pub struct Impl {
    pub self_def: u32,
    pub subject: TyId,
    pub tref: TraitRef,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Inherent,
    Bound,
    Lexical,
}

#[derive(Clone, Copy, Debug)]
pub struct Call {
    pub source: (u32, u32),
    pub method: u32,
    pub callable: TyId,
    pub derefs: u32,
    pub borrow: TyId,
    pub receiver: TyId,
    pub origin: Origin,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PathKind {
    Inherent {
        implementation: u32,
        prefix: (u32, u32),
        /// Whether the prefix is a qualified type (`<S>::C`).
        annotation: bool,
    },
    Trait {
        trait_def: u32,
        explicit: bool,
        bound: bool,
        subject: Option<(u32, u32)>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Path {
    pub source: (u32, u32),
    pub method: u32,
    pub kind: PathKind,
}

#[derive(Clone, Copy, Debug)]
pub struct ImplUse {
    pub source: (u32, u32),
    pub owner: u32,
    pub args: List,
    pub targs: List,
}

/// A method call a body selected, completed with the body.
#[derive(Clone, Copy, Debug)]
pub struct PendingCall {
    pub node: NodeId,
    pub method: u32,
    pub origin: Origin,
    pub callee: T,
    pub derefs: u8,
    /// The autoref's borrow, if any.
    pub borrowed: Option<T>,
    /// The instantiated formal receiver.
    pub receiver: T,
    /// An inherent pick's coercion record whose actual type is its
    /// autoref borrow, interned after its callee as the body ends.
    pub borrow_record: Option<u32>,
}

/// An inherent pick's types the semantic view interns as the body ends
/// just before its callee (with the call's facts): its probe's autoref
/// steps (a range of [`Pending::probe_steps`]), then its adjusted
/// receiver (`former-pa18-boundary`, `generic-copy-dereference`).
#[derive(Clone, Copy, Debug)]
pub struct DeferredPick {
    pub probes: (u32, u32),
    pub adjusted: Option<T>,
    /// A by-value receiver's fresh instance ([`Body::receiver_records`]),
    /// interned after the adjusted receiver.
    pub fresh: Option<T>,
    /// A lexical pick's types interned right after its callee.
    pub late: Option<LateCall>,
    /// The types are listed as the call is typed ([`super::knownpick`]),
    /// and its receiver's borrow with them.
    pub known: Option<bool>,
}

/// An inherent receiver's aggregate `def` with its fresh lifetime
/// arguments `general` and type arguments `items`
/// ([`Body::fresh_receiver_args`]).
pub struct FreshReceiver {
    pub def: u32,
    pub general: List,
    pub items: Vec<T>,
}

/// An early inherent pick's receiver ([`Body::inherent_receiver`]): the
/// actual receiver, its form under the universal aliases, its fresh
/// arguments, and the pick's autoref (0 by value, 1 shared, 2 mutable).
pub struct InherentReceiver {
    pub actual: TyId,
    pub aliased: TyId,
    pub fresh: Option<FreshReceiver>,
    pub borrow: u8,
}

/// A lexical pick's callee, then its instantiated signature (its formal
/// receiver first) and autoref borrow, interned after the body's node
/// types, with the borrow's coercion record patched then.
#[derive(Clone, Copy, Debug)]
pub struct LateCall {
    pub callee: T,
    pub signature: T,
    pub receiver: T,
    pub borrowed: Option<T>,
    /// An unsizing autoref's slice reference, interned after its borrow.
    pub unsized_borrow: Option<T>,
    pub record: Option<u32>,
    /// Only literals left its `Self` open ([`Body::intern_open_picks`]).
    pub open: bool,
}

/// A call's side of its arguments in the semantic view.
#[derive(Clone, Copy, Default)]
pub struct Arguments {
    /// The callee has trait predicates to prove (a trait's member its own
    /// application): a reference passed to a type parameter generalizes.
    pub obliged: bool,
    /// The first argument is a trait member's by-value `self`.
    pub receiver: bool,
    /// The value is assigned to a local, which takes its type.
    pub assigned: bool,
    /// The callee is a path's, without type parameters and predicates.
    pub plain: bool,
    /// The callee was interned as it was picked, its `Self` freshened: a
    /// borrow of a known place follows it at once.
    pub picked: bool,
}

/// A body's selections for the semantic view, completed once its
/// inference ends.
#[derive(Default)]
pub struct Pending {
    /// The body's assumptions are its owner's own, without result
    /// contracts ([`Body::declaration_goals`]).
    pub direct_env: bool,
    /// An unannotated `let`'s initializer is being coerced into its
    /// local: its generalization creates no universal aliases (the
    /// reference: `let y = s;` for `s: S<'b>`, `loop115/t61`; `id(s)`
    /// does, `t71`).
    pub let_coercion: bool,
    /// The tuple expression a borrow's operand is, or an element of one,
    /// about to be typed: its elements keep the types they have when the
    /// expected ones differ in regions only, which the borrow's own
    /// coercion relates (`selection/tuple-receiver/semantics`).
    pub borrowed_tuple: Option<u32>,
    /// The tuple expression whose element is about to be typed against a
    /// function pointer type while obligations are pending: a function
    /// path there names the body's lifetimes under their universal
    /// aliases, created at the tuple (`captured-input-established-by-
    /// callable`: `(take::<&'a u8>, x)` for `(fn(<_ as A>::Out), _)`).
    pub callable_tuple: Option<NodeId>,
    /// The last trait pick is a method of a trait the body assumes of its
    /// receiver, an associated type: listed as a bound's
    /// (`t.into_iter().next()` for `type IntoIter: Iter`; a generic
    /// associated type's declared bound is no assumption).
    pub declared_pick: bool,
    /// How the arguments being checked meet their formals, and, while one
    /// coerces, the argument itself ([`Body::generalized`]).
    pub arguments: Arguments,
    pub argument: Option<Arguments>,
    /// The argument expression being typed and its call's side, which a
    /// constructor called there takes for its own.
    pub argument_of: Option<(NodeId, Arguments)>,
    /// The last call of an item whose declared result names a projection
    /// its path's own arguments normalize.
    pub projected_result: Option<NodeId>,
    /// The body is a const argument a declaration writes, typed while its
    /// declarations are ([`Body::declared_constant_element`]).
    pub declared_constant: bool,
    /// An array literal's element is being coerced into the element type:
    /// a deferred local does not generalize there (the reference joins
    /// array elements, `loop115/ar`; `audit/review117/defer_*`).
    pub array_element: bool,
    /// The only element of an array literal whose element type is open
    /// is being coerced into it: it is the element type itself, with no
    /// region and no coercion (the reference types the elements first
    /// and merges only later ones, `l158/arr`, `l163/arr`).
    pub array_single: bool,
    /// A method probe is checking an inherent candidate's impl bounds:
    /// its callable bounds' goal types are interned
    /// ([`Body::callable_probe_types`]).
    pub method_probe: bool,
    pub calls: Vec<PendingCall>,
    pub paths: Vec<Path>,
    /// `(node, impl Self definition, impl arguments)` per use's own goal
    /// an impl proves, in commit order.
    /// The impl's lifetimes are its fresh inference regions.
    pub uses: Vec<(NodeId, u32, Vec<T>, Vec<Region>)>,
    /// Those of the method calls' own traits, by the call's node in
    /// `pick_traits`: listed after its other goals.
    pub pick_uses: Vec<(NodeId, u32, Vec<T>, Vec<Region>)>,
    pub pick_traits: FxMap<u32, u32>,
    /// `(path, type, region)` per outlives predicate an impl's selection
    /// or a proof requires.
    pub outlives: Vec<(NodeId, T, Region)>,
    /// The call whose pick freshened its `Self` last, counted from one
    /// ([`Body::freshens_self`]).
    pub picked: u32,
    /// The selection keys left to the end of a goal pass, and those left
    /// to the body's end ([`Body::late_keys`]).
    pub late_keys: Vec<super::selkeys::LateKeys>,
    pub open_keys: Vec<super::selkeys::LateKeys>,
    /// `(path, type, region)` per outlives predicate of a used item
    /// ([`Body::use_outlives`]), recorded after every selection's
    /// (`loop106/g13`: `<S as A<'static, u8>>::f() + k::<'static,
    /// u16>()` lists the impl's `u8: '1`, then `u8: 'static`, then
    /// `u16: 'static`).
    pub use_outlives: Vec<(NodeId, T, Region)>,
    /// The early lifetime arguments of the trait member selected at a
    /// node, for its item ([`Body::member_regions`]).
    pub member: Option<(NodeId, Vec<Region>)>,
    /// The trait goal of a qualified member path (`<u8 as A<'_>>::f`),
    /// pushed once its early item is interned: the reference instantiates
    /// the trait's where-clauses after the item (`header-projections/
    /// captured-result-default`: `<u8 as A<'1>>::Out` after `fn(<Self as
    /// A<'1>>::Out) -> u8`).
    pub member_goal: Option<(NodeId, u32, Vec<T>, Option<List>)>,
    /// A goal-subject projection's region pairs (its goal's region, its
    /// impl's fresh one), by the projection's variable, recorded once a
    /// goal over it is proved ([`Body::flush_goal_pairs`]).
    pub goal_pairs: FxMap<T, Vec<(Region, Region)>>,
    /// The goal-subject projections ([`Projection::goal_at`]) a
    /// normalization outside the goal pass held, by variable: the
    /// reference normalizes one as the goals reach it, after the earlier
    /// goals' selections and the call's arguments (`loop103/m7`: the
    /// argument's borrow, `T: A<'a>`'s impl region, then the subject's).
    /// A goal's visit looks up its own arguments, so a pass over N
    /// calls' goals stays linear (`goalscale.py repeated`).
    pub held: super::FxMap<T, Vec<u32>>,
    /// Whether the goal pass settles the held projections.
    pub goal_pass: bool,
    /// The held goal-subject projections under a fn pointer of their
    /// goal's argument, held under that argument: its goal's visit proves
    /// them together ([`Body::pointer_goal_proof`]).
    pub pointer_held: super::FxMap<u32, ()>,
    /// The held pointer projections that proof normalized: their normal
    /// forms keep the subject's binder regions, so impl selection compares
    /// binder identities through them ([`Body::match_impl_under`]).
    pub pointer_normal: super::FxMap<u32, ()>,
    /// The templates and closed arguments of the goal arguments whose
    /// instantiation interned no closed projection ([`Body::goal_item`]).
    pub pointer_templates: super::FxMap<T, (super::ty::TyId, Vec<super::ty::TyId>)>,
    /// A use's quantified equalities proved as goals, by goal serial
    /// ([`Body::quantified_equality_proof`]).
    pub equality_goals: super::FxMap<u32, (TraitRef, Vec<super::ty::TyId>, Vec<Region>)>,
    /// The quantified projections of proved equality goals, interned as
    /// their path node's type resolves ([`Body::prefix_checks_before`]).
    pub equality_tails: super::FxMap<u32, Vec<super::ty::TyKind>>,
    /// The early lifetime arguments of the inherent member a path at a
    /// node names with written arguments, for its item
    /// ([`Body::inherent_regions`]).
    pub inherent: Option<(NodeId, Vec<Region>)>,
    /// The early lifetime arguments of the generic constructor named at a
    /// node, for its item ([`Body::ctor_item`]).
    pub ctor: Option<(NodeId, Vec<Region>)>,
    /// `(node, trait arguments, trait)` per trait pick among several
    /// assumptions of one method, which the call's expectation may
    /// settle in its probe ([`Body::probe_pins`]).
    pub picks: Vec<(NodeId, Vec<T>, u32)>,
    /// A reborrowed call's callee its arguments decide: `(receiver
    /// coercion record, callee, formal receiver, instantiated
    /// signature)`, completed after them.
    pub late_callee: Option<(usize, T, T, T)>,
    /// `(aggregate definition, type)` whose field types are interned as
    /// the body ends.
    pub fields: Vec<TyId>,
    /// The deferred borrows whose local initializers a goal commit has
    /// already resolved ([`Body::resolve_let_borrows`]).
    pub lets_resolved: usize,
    /// The leading where-clause pins whose trait arguments already are
    /// their assumption's, so that [`Body::probe_pins`] skips them (a
    /// body's pins drain as a call ends or its goals are processed).
    pub pins_settled: usize,
    /// The nodes of the pending pins, by index ([`Body::coerce`]).
    pub pin_nodes: FxMap<u32, ()>,
    /// Where-clause picks whose quantified assumption names its own
    /// regions only inside its type arguments, by node: their trait
    /// arguments and assumption, instantiated as the pick interns
    /// ([`Body::type_instances`]).
    pub instance_pins: FxMap<u32, (Vec<T>, u32)>,
    /// Those picks' nodes, trait arguments and assumptions not yet
    /// unified with the assumption's types ([`Body::call_pins`]).
    pub lazy_pins: Vec<(NodeId, Vec<T>, u32)>,
    /// The value expression being checked and the node its produced
    /// value is consumed at: a `let` initializer's pattern, a field
    /// initializer's own node ([`Body::consumer`]).
    pub consumer: Option<(NodeId, NodeId)>,
    /// The well-formedness goals proved as the body ends
    /// ([`Body::finish_wf`]).
    pub wf: super::valuewf::WfGoals,
    /// Whether those are the written types' ([`Body::finish_wf`]).
    pub written_wf: bool,
    /// The value of the constant or static this body types.
    pub declared_value: Option<NodeId>,
    /// The value being assigned to a place ([`Body::constructor_wf`]).
    pub assigned: Option<NodeId>,
    /// The `let` annotations and patterns whose goals are written types' or
    /// the local's ([`Body::written_message`]).
    pub wf_written: FxMap<u32, ()>,
    /// The initializer and pattern of the innermost `let` without
    /// annotation, but for their parentheses ([`Body::literal_wf`]; the
    /// types view's too, [`Body::struct_wf`]).
    pub let_init: Option<(NodeId, NodeId)>,
    /// See [`EqualitySteps`](super::writtenuse::EqualitySteps).
    pub equality_steps: super::writtenuse::EqualitySteps,
    /// See [`Built`](super::knownpick::Built).
    pub built: super::knownpick::Built,
    /// `(callee node, instantiated signature)` per call, interned with
    /// the callee's node type as the body ends.
    pub call_sigs: FxMap<u32, T>,
    /// `(call node, callee node)` per item call whose result names one of
    /// its late-bound regions ([`Body::write_nodes`]).
    pub late_calls: FxMap<u32, u32>,
    /// The generic calls' argument types a body whose function binds
    /// late-bound regions knew as it typed them, with the table's extent
    /// then: the reference interns them there, which the view lists
    /// ([`super::ty::Types::list_earlier`]; PA28 `backend-loop`).
    pub eager_args: Vec<(u32, super::infer::T)>,
    /// Per use, its quantified extra goals' subjects naming their binder
    /// ([`Body::push_quantified_extras`]).
    pub extra_subjects: FxMap<u32, Vec<T>>,
    /// Per aggregate definition, the region parameters a projection in
    /// its fields names ([`Body::projected_region_params`]).
    pub projected_params: FxMap<u32, Vec<bool>>,
    /// The leading pending goals known to be of no trait the body
    /// assumes ([`Body::inferred_inputs`]); kept by the goal passes'
    /// compaction ([`Body::progress_goals_from`]).
    pub unassumed: usize,
    /// The traits the body's assumptions name, sorted and deduplicated
    /// once ([`Body::assumed_callee_goal`]).
    pub assumed_traits: Option<Vec<u32>>,
    /// The autoref'd receiver steps `(step, borrow)` a method probe tried
    /// with no bound or lexical candidate to check them against: an
    /// inherent pick interns them as the body ends, before its callee;
    /// any other outcome at its selection ([`Body::probe_adjusted`]).
    pub probe_steps: Vec<(T, u8)>,
    /// Where the current method call's probe steps start.
    pub probe_mark: u32,
    /// The current method call's receiver has its type without an
    /// inference variable ([`super::knownpick`]).
    pub known_receiver: bool,
    /// The items and arguments whose signatures are listed
    /// ([`Body::list_known_use`]).
    pub known_uses: FxMap<(u32, super::ty::List), ()>,
    /// `(instantiated signature, pending projections, proved)` by path
    /// whose item's signature brought projections: once a quantified
    /// proof normalized one (`proved`) and none is pending, the signature
    /// is interned, before the use's goals commit
    /// (`specialization/static-application`).
    pub proof_sigs: FxMap<u32, (T, u32, bool)>,
    /// By trait member path, its trait's built-in where-clause subjects
    /// its instantiated signature brings, proved again after their
    /// quantified proofs ([`Body::member_where_again`]).
    pub member_wheres: FxMap<u32, Vec<TyId>>,
    /// The inherent picks' deferred types by call node.
    pub deferred_picks: FxMap<u32, DeferredPick>,
    /// The call nodes of the lexical picks among them, in pick order.
    pub lexical_picks: Vec<u32>,
    /// The deferred borrows a join created, by index, interned as its
    /// node's writeback ends ([`super::body::Body::finish`]).
    pub join_borrows: FxMap<usize, u32>,
    /// The impl the last depth-0 selection found the only viable one.
    pub selected: u32,
    /// `(coercion record, local type)` per generalized local whose type
    /// is interned with the body's node types, its record patched then.
    pub lazy_lets: Vec<(u32, T)>,
    /// The generalized reference locals' types among them, which a
    /// check-time autoderef leaves to their pattern's writeback
    /// ([`Body::autoderef`](super::body::Body)).
    pub let_shapes: FxMap<T, ()>,
    /// The general types of tuple elements and lets that wait for the
    /// writeback walk (`aggr.rs::element_general`, `Body::deferred_let`).
    pub deferred: FxMap<T, ()>,
    /// The local tuples built from such deferred types (a tuple
    /// expression's or a deferred generalization's), which a `let` of
    /// them generalizes the deferred way (`Body::deferred_shape`).
    pub deferred_tuples: FxMap<T, ()>,
    /// Deferred joins (`Body::deferred_join`): their nodes' types intern
    /// after the walk, so a coercion's leaving its node interns them.
    pub deferred_joins: FxMap<T, ()>,
    /// The deferred borrow of each lazily borrowed local's `let`, by the
    /// local's type, until a tuple element's generalization records it.
    pub let_borrows: FxMap<T, u32>,
    /// The types the writeback walk interns as it reaches a node
    /// ([`Body::write_nodes`](super::body::Body)): each such local's at
    /// its pattern, before the initializer's types, and a generalized
    /// lazy borrow's at its coerced node.
    pub pattern_opens: Vec<(u32, T)>,
    /// The inline constants whose holder meets them as the writeback
    /// walk leaves them (PA25, [`Body::inline_instance`](super::body::
    /// Body)), with their results.
    pub inline_exits: Vec<(u32, T)>,
    /// The inline constants whose node types the walk could not resolve
    /// as it left them, written with the body's other node types.
    pub inline_unwritten: Vec<(u32, T)>,
    /// The inline constants whose result is a fresh copy of their
    /// block's borrow ([`Body::inline_result`](super::body::Body)).
    pub inline_own: FxMap<u32, ()>,
    /// The closures whose types the writeback walk lists as it leaves
    /// them (PA25, [`Body::closure_exit`](super::body::Body)): node, id,
    /// type.
    pub closure_exits: Vec<(u32, u32, TyId)>,
    /// The closures whose bodies hold an inline constant typed as the
    /// writeback walk leaves it: their types list on exit.
    pub closure_inline: FxMap<u32, ()>,
    /// The closures [`closure_exits`](Self::closure_exits) held that list
    /// on exit whatever their signatures' open parts become.
    pub closure_late: Vec<(u32, u32, TyId)>,
    /// The closures a call of this body met.
    pub called_closures: FxMap<u32, ()>,
    /// Whether an element of the aggregate expression being typed met an
    /// expected type still open below its top ([`Body::aggregate_copy`](
    /// super::body::Body)).
    pub open_element: bool,
    /// An element of the tuple expression being typed was inferred.
    pub inferred_element: bool,
    /// The aggregate expressions' types whose copy under fresh regions
    /// waits for their pending projections, with their nodes
    /// ([`Body::delayed_copy`](super::body::Body)).
    pub aggregate_copies: FxMap<T, NodeId>,
    /// The distinct regions of the body's trait assumptions under its
    /// universal aliases, each projection proof's `r = r` rows
    /// ([`Body::projection_rows`]), once computed.
    pub env_rows: Option<std::rc::Rc<Vec<Region>>>,
    /// The distinct function lifetimes the body's trait assumptions
    /// name, an annotation query's ([`Cx::annotation_query`]), once
    /// computed; the rigid projections the body's annotations proved
    /// ([`Body::annotation_queries`]), and those its last lowered
    /// annotation queried.
    pub query_env: Option<std::rc::Rc<super::prepass::QueryEnv>>,
    pub queried: FxMap<TyId, ()>,
    pub last_queried: Vec<(u32, TyId)>,
    /// The rigid projections value paths' written arguments proved
    /// before their queries ([`Body::written_targs`]), and those
    /// arguments' projections under the universal aliases, which a
    /// same-shape coercion from them proves.
    pub written: FxMap<TyId, ()>,
    /// Where the universal aliases' equalities end among the body's rows,
    /// when listed before its statements ([`Body::let_annotation`]).
    pub aliases_end: Option<usize>,
    pub written_aliased: FxMap<TyId, ()>,
    /// Whether the body has typed a use that instantiates an item's
    /// generic arguments ([`Body::instantiating_use`], a method call, an
    /// annotation querying a rigid projection): a later `let` of a local
    /// of rigid projection type generalizes it, an earlier one keeps it
    /// (PA20 eleventh audit, `review121/let_*`).
    pub item_uses: bool,
    /// The projections item calls' declared results proved
    /// ([`Body::projection_rows_in`]).
    pub result_proofs: FxMap<(u32, List), ()>,
    /// Whether an argument's coercion just proved its formal input as a
    /// rigid same-shape coercion (`loop99/n5`: the call proves it no
    /// more).
    pub formal_proved: bool,
    /// The rigid projections under the universal aliases whose normal
    /// form the body computed (an opened pointer's result, a same-shape
    /// coercion's target), and those a copy under new regions met (a
    /// generalized value, a reborrow's target referent, a field template
    /// under its aggregate's regions), in order ([`Body::copy_rows`]).
    pub normal_forms: FxMap<TyId, ()>,
    pub copies: Vec<TyId>,
    /// The field initializer value whose coercion to its field computes
    /// no normal form: the field's copy needs one (`semrows9/fv1`, `fv5`).
    pub field_value: Option<super::storagefields::FieldValue>,
    /// The last same-shape coercion that proved its declared source under
    /// the aliases, and that source: a function pointer's argument
    /// computes the source's normal form (`semrows2/b9`: `f(x)` for `f:
    /// fn(T::Out) -> &'a T::Out` copies no `T::Out` it returns), an
    /// item's does not (`repair-probes/review.txt` `rv_l09`, `rv_v13`).
    pub proved_source: Option<(NodeId, TyId)>,
    /// Function-pointer coercion records of lazy items whose type
    /// arguments were still inferred, kept only when the item names a
    /// region as the body ends (`region-coercion kind=function-pointer`).
    pub reified: Vec<(usize, T)>,
    /// Function-pointer coercion records whose target named a projection
    /// still open at the coercion, retargeted to its resolution as the
    /// body ends (`captured-input-established-by-callable`: `fn(&'2
    /// u8)`, the normal form of `fn(<&'2 u8 as A>::Out)`).
    pub retarget: Vec<(usize, T)>,
    /// The `(trait, arguments)` of committed use goals whose equality
    /// instances are interned ([`Body::goal_equalities`]), valid while
    /// the type table's rollback count is `equality_rollbacks`.
    pub equality_uses: FxMap<(u32, Vec<TyId>), ()>,
    pub equality_rollbacks: u32,
    /// Whether projections are of families ([`super::Cx::projection_equalities`]),
    /// under the same rollback count.
    pub equality_families: FxMap<TyId, bool>,
    /// A function body's declared result and parameter types, whose
    /// storage is walked after typing, the return place's first
    /// ([`Body::output_storage`]).
    pub output: Option<(TyId, Vec<TyId>)>,
    /// `(cast node, function item, signature)` per cast of a function
    /// item to a function pointer, checked once numeric defaults apply
    /// (rustc's deferred cast checks).
    pub casts: Vec<(NodeId, T, T)>,
    /// The node where a projection normalized now is proved, its impl's
    /// lifetimes `inference` regions there (PA20: a struct expression's
    /// field initializer, a local's storage at the body).
    pub proof_site: Option<NodeId>,
    /// The call-site proofs of reference arguments ([`super::siteproof::CallSite`]).
    pub site: super::siteproof::CallSite,
    /// Set while normalizing only through such a proof (a local's
    /// storage): another normalization gives nothing.
    pub site_only: bool,
    /// Set while a body annotation's written closed projections are
    /// proved ([`Body::annotation_sites`]): each at its own site, not
    /// reusing an earlier one's normal form (`let x: <S as
    /// A<'static>>::Out` twice proves twice).
    pub site_each: bool,
    /// The paths of functions other than trait members, whose callee's
    /// listed predicates are proved at the call
    /// ([`Body::listed_proofs`]), by path node: the callee, its type
    /// arguments and its lifetimes' regions, while waiting.
    pub listed_uses: FxMap<u32, (u32, Vec<T>, Vec<Region>)>,
    /// Their instantiated signatures their quantified proofs completed,
    /// interned after those proofs.
    pub listed_sigs: FxMap<u32, T>,
    /// Those paths, whose signature projections' header contracts are
    /// not proved ([`Body::use_header_contracts`]).
    pub plain_paths: FxMap<u32, ()>,
    /// The path node the innermost call of the chain being typed applies
    /// (`f::<u8>` of `f::<u8>(x)`, through parentheses), while its head
    /// types ([`Body::listed_value`]).
    pub callee: Option<u32>,
    /// A defining body's opaque trait bounds over its known hidden
    /// types, proved after its writeback (PA21 reference probes: `fn
    /// f<'a>(x: &'a u8) -> impl V { &*x }` interns the borrow's `&'2 u8`
    /// before the bound's impl region `&'4 u8`).
    pub opaque_goals: Vec<(NodeId, Vec<super::traits::TraitRef>)>,
    /// Set while those goals settle.
    pub opaque_site: bool,
    /// Set while an alias annotation's target is proved once
    /// ([`AliasSite::single`](super::elab::AliasSite)): the lifetime
    /// arguments its site proofs open as a function lifetime's; their
    /// normal forms are the definition under the goal's regions, its
    /// value under the impl's not interned (`let x: X<'_>`: `&'1 u8`, no
    /// `&'3 u8`).
    pub alias_site: Option<Vec<Region>>,
    /// The regions [`Body::signature_proofs`] opened for each signature
    /// projection at its site: `(site, projection, (region, opened))`
    /// (its family contract rows take them, [`Body::family_wf_rows`]).
    pub sig_opened: Vec<OpenedSignature>,
    /// A lexical method call's family applications under its late-bound
    /// regions, normalized once the pending projection under the binder
    /// settles: `(projection, call, regions, variable)`
    /// ([`Body::late_child`]).
    pub late_families: Vec<(u32, NodeId, Vec<Region>, T)>,
    /// The site at which the annotation pass proves a body annotation's
    /// projections ([`Body::annotation_sites`],
    /// [`Body::settle_annotation_sites`]).
    pub annotation_site: Option<super::annotproof::AnnotationSite>,
    /// Set while the body's value goals are proved
    /// ([`Body::finish_wf`]): a quantified one's proof is the
    /// body's, its goal's node a source (PA21 `nominal-bound`).
    pub value_wf: bool,
    /// The type templates and arguments of quantified goals whose types
    /// name the binder's regions, by `(use node, trait)`: their proofs
    /// intern them opened ([`Body::opened_goal_types`]).
    pub goal_templates: FxMap<(u32, u32), (Vec<TyId>, Vec<T>)>,
    /// Set while a trait constant's use proves its type's projections at
    /// its path ([`Body::const_use_proofs`]): a selection that declared
    /// its impl's header proves quantified.
    pub const_site: bool,
    /// The `quantified-proof` regions a trait constant's type proof made
    /// with its impl's header before elaborating the definition
    /// ([`Body::const_proof_header`]), taken by its site proof.
    pub proof_regions: Option<Vec<Region>>,
    /// The `quantified-proof` regions a projection's header match under a
    /// fn pointer's binder gave its open arguments
    /// ([`Body::open_header_regions`]): its site proof maps them to the
    /// goal's regions and rebinds the arguments (PA20 loop 126
    /// `captured-outer-input`: `W<_>` matches `W<&'2 u8>`, then `_` is
    /// `&'b u8`).
    pub matched_regions: Option<Vec<Region>>,
    /// Set once the typing settled an open alias annotation under the
    /// universal aliases: a later annotated `let` types its initializer
    /// against its annotation under them ([`Body::aliased_expectation`];
    /// PA20 loop 126 `c21`, `c22`: not an earlier one, nor under aliases
    /// the body created otherwise, `s4`).
    pub aliased_lets: bool,
    /// The values of trait constants an early body read, whose storage
    /// is laid out once the body is written back
    /// ([`Body::early_read_storage`]).
    pub early_reads: Vec<T>,
    /// The values of constants and statics an ordinary body read, laid
    /// out after its writeback ([`Body::value_layouts`]).
    pub value_reads: Vec<T>,
    /// The root variables call arguments met as their bare formals, and
    /// whether a `let`'s pre-generalization progress holds the goals on
    /// them and on known types ([`Body::unknown_self`]).
    pub bare_vars: FxMap<u32, ()>,
    pub hold_bare: bool,
    /// Whether a failing goal stays pending, to fail as the body ends:
    /// outside the semantic view a `let`'s progress reports none, as any
    /// mismatch of the body is reported before its unmet bounds. (A use that
    /// needs a type's structure reports one at once.)
    pub hold_failed: bool,
    /// The projections of calls' signatures their arguments decided and
    /// nothing normalizes, with the call's error
    /// ([`Body::refuse_projections`]).
    pub refused_projections: FxMap<u32, super::TypeError>,
    /// The first goal so held, by serial, with the error it failed with.
    pub held_failure: Option<(u32, super::TypeError)>,
    /// A defining body's recursive calls over other lifetimes: each
    /// result variable's application ([`Body::defining_branch`]).
    pub defining_apps: Vec<(T, TyId)>,
    /// Their lifetimes' equalities to the identity's aliases, recorded
    /// after the opaque bounds' proofs ([`Body::defining_rows`]).
    pub defining_rows: Vec<(u32, u32)>,
    /// Projections normalized while their arguments were open, whose
    /// applications are interned as the body's types are resolved
    /// ([`Body::open_applications`]).
    pub open_apps: Vec<u32>,
    /// The quantified equalities' projections whose results decide no
    /// open value ([`Body::decides_nothing`]), with those results.
    pub(super) quantified_results: Vec<(u32, T)>,
    /// The qualified `Self` projections the body (or its annotation
    /// pass) proved ([`Body::qualified_self_proof`]).
    pub selves: FxMap<TyId, ()>,
    /// `(function lifetime, universal alias)` per opened goal lifetime a
    /// site proof's normal form names by the alias an assumption gave
    /// the impl's where-clause: related after the alias equalities, as
    /// the body ends (PA20 loop 110 `caller-bound-matches`: `'a = '1`).
    pub alias_rows: Vec<(Region, Region)>,
    /// The body's retained proofs (PA21).
    pub proofs: super::proofrows::BodyProofs,
    /// The goals a quantified opaque bound met, instantiated again as the
    /// body ends ([`Body::opaque_assumption_regions`]): node, each goal
    /// position's own lifetime, the first instance's regions.
    pub opaque_instances: Vec<(NodeId, Vec<usize>, Vec<Region>)>,
    /// The quantified opaque bounds a projection normalized through,
    /// instantiated again once its use's proof closes
    /// ([`Body::opaque_commits`]): node, the bound's parts, its binder
    /// size, the goal's lifetime arguments.
    pub opaque_commits: Vec<(NodeId, Vec<super::traits::TraitRef>, u32, Vec<Region>)>,
    /// The goals a quantified result bound met, both instances made as
    /// typing ends ([`Body::alias_assumption_regions`]): node, the bound's
    /// lifetime arguments, the goal's.
    pub alias_instances: Vec<(NodeId, Vec<u32>, Vec<Region>)>,
    /// The goals a quantified where-clause met, instantiated likewise
    /// ([`Body::alias_instances`]), and their goal equalities, recorded
    /// after the universal aliases' ([`Body::clause_rows`]).
    pub clause_instances: Vec<(NodeId, Vec<u32>, Vec<Region>)>,
    pub clause_rows: Vec<(Region, Region)>,
    /// The borrows a coercion resolved before their literals' types were
    /// listed ([`Body::literal_borrow`](super::body::Body)).
    pub literal_borrows: Vec<TyId>,
    /// The projections before this one settle at a later expression's
    /// call: what that opens is `settled`, listed as the body's goals are
    /// met (`let w: &A<u8, T2> = &A([3, 4]); f(1);`).
    pub earlier: u32,
    pub settled: Vec<TyId>,
    /// The types of the annotations' projections proved over the body's
    /// lifetimes, whose storage is listed before the body's own types
    /// ([`Body::proved_storage`]).
    pub proved: Vec<TyId>,
    /// The types of the struct expressions whose arguments are inferred,
    /// outer first: the first the body interns as it ends (`let a = [1, 2];
    /// N { f: m }`: `N<u8>` before `[i32; 2]`).
    pub literals: Vec<T>,
    /// The deferred prefix of the inherent member path at a node
    /// ([`Body::inherent_path_item`]).
    pub deferred_prefix: Option<(NodeId, super::inherentpath::DeferredPrefix)>,
    /// The impl arguments of the inherent member path at a node whose
    /// prefix names an aggregate.
    pub prefix_vars: Option<(NodeId, Vec<T>)>,
    /// Those paths' prefixes, related as the body ends.
    pub prefix_checks: Vec<super::inherentpath::PrefixCheck>,
}

/// The semantic inventories and selections.
#[derive(Default)]
pub struct Semantic {
    /// Each recorded trait bound by `node_key(file, node)`.
    pub bound_at: FxMap<u64, TraitRef>,
    /// Each lowered composite where-clause subject with built-in bounds
    /// (`(T,): Copy`) by `node_key(file, subject)`.
    pub subject_at: FxMap<u64, TyId>,
    /// Each lowered where-clause type subject with other than trait
    /// bounds (`u8: 'a`, `(u8, T): 'a`), whose outlives bounds the view
    /// lists (as the reference does), by `node_key(file, subject)`.
    pub outlives_at: FxMap<u64, TyId>,
    /// A function signature's family applications' instances of their
    /// families' quantified where-clause subjects: `(declared subject,
    /// application arguments)` to the instance (PA21).
    pub family_subjects: FxMap<(TyId, List), TyId>,
    pub owners: Vec<Owner>,
    /// Each owner's index by its `Self` definition.
    pub owner_of: FxMap<u32, usize>,
    pub members: Vec<Member>,
    /// A member function to its owner's `Self` definition (a trait
    /// member's trait definition).
    pub member_owner: FxMap<u32, u32>,
    pub params: Vec<Param>,
    pub preds: Vec<Pred>,
    pub impls: Vec<Impl>,
    /// `(impl Self, trait member, selected member, default)`.
    pub impl_methods: Vec<(u32, u32, u32, bool)>,
    pub calls: Vec<Call>,
    pub paths: Vec<Path>,
    pub impl_uses: Vec<ImplUse>,
    /// The `Self` and generic parameter definitions' types.
    pub defs: Vec<(u32, TyId)>,
    /// The associated equalities a trait bound writes, by
    /// `node_key(file, bound)`: `(constraint node, equality)` (PA20).
    pub constraint_eqs: FxMap<u64, Vec<(u32, TraitRef)>>,
    /// Each family's written contract rows: its first predicate rows
    /// (PA21 `family-bound`; its elaborated rows follow).
    pub family_rows: FxMap<u32, u32>,
    /// The callable traits' records when the generic view lists them
    /// ([`super::callview`]).
    pub fn_records: Option<super::callview::FnRecords>,
    /// Each callable bound's view by `node_key(file, bound)`.
    pub callables: FxMap<u64, super::callview::CallableView>,
    /// The binder region count of a callable bound's predicate rows by
    /// source `node_key` (its bound's and its path's).
    pub callable_counts: FxMap<u64, u32>,
}

impl super::body::Body<'_, '_> {
    /// The semantic view's universal aliases of a function body whose
    /// trait assumptions name its lifetimes: an inference region per
    /// lifetime parameter, equal to it, in binder order. Its signature's
    /// projections (`sites`: each parameter's node and declared type,
    /// then the body's and the result's) are proved first
    /// ([`Body::signature_proofs`]).
    pub(super) fn universal_aliases(&mut self, sites: &[(NodeId, TyId)]) {
        if !self.cx.semantics {
            return;
        }
        let count = self.cx.out.generics_of(self.def).0.len() as u32;
        // The annotation pass's proofs defer the equalities
        // ([`Body::adopt_annotation_pass`]).
        let deferred = std::mem::take(&mut self.lazy_aliases);
        // Without aliases, the projections quantified assumptions prove.
        if count == 0 {
            self.signature_proofs(sites);
            return;
        }
        let env = self.env();
        // A composite built-in bound naming them is an assumption too
        // (`declaration-normalized-copy-assumption`).
        if !self.cx.names_own_lifetimes(self.def, &env) {
            self.signature_proofs(sites);
            return;
        }
        let root = self.root;
        self.aliases = (0..count)
            .map(|_| self.fresh_region(root, "universal-alias"))
            .collect();
        self.quantified_instances();
        self.contract_instances();
        // The aliases equal their lifetimes now, or after the body's own
        // rows when the signature proved projections
        // (`callable-projections/free-function`; `independent-
        // assumptions/lifetime-correct` has none).
        match self.signature_proofs(sites) || deferred {
            true => self.lazy_aliases = true,
            false => {
                self.alias_equalities();
                self.sem.aliases_end = Some(self.regions.len());
            }
        }
    }

    /// The semantic view's proofs of a body's signature projections the
    /// assumptions decide (rigid, over a parameter `Self`): each
    /// parameter's type, then the result's, is normalized at its site,
    /// an `inference` region per distinct region of each distinct
    /// projection, equal to it; under a function pointer's binder the
    /// proof is quantified, its `quantified-proof` regions unrelated
    /// (`specialization/same`, `callable-projections/free-function`).
    /// Without universal aliases only the projections a quantified
    /// assumption proves are ([`Body::quantified_env`]); a proof under a
    /// function pointer's binder is a retained proof whose scopes are
    /// the pointers' binders, its relations in the innermost.
    pub(super) fn signature_proofs(&mut self, sites: &[(NodeId, TyId)]) -> bool {
        let body = (self.file, self.root.index());
        let mut proved = false;
        let quantified = self.quantified_env();
        for &(node, ty) in sites {
            if !self.cx.out.types.has_projections(ty) {
                continue;
            }
            for (depth, regions, projection, scopes) in
                signature_projections(&self.cx.out.types, ty, !quantified.is_empty())
            {
                let by = super::proofrows::quantifying(&self.cx.out.types, &quantified, projection);
                if (regions.is_empty() || self.aliases.is_empty()) && by.is_none() {
                    continue;
                }
                let origin = if depth == 0 {
                    "inference"
                } else {
                    "quantified-proof"
                };
                if depth > 0 && self.cx.semantics {
                    self.open_scoped_proof(node.index(), &scopes);
                }
                let mut vars: Vec<Region> = Vec::with_capacity(regions.len());
                for &r in &regions {
                    let var = self.fresh_region(node, origin);
                    vars.push(var);
                    proved = true;
                    match depth {
                        0 => self.push_region(super::RegionRecord::Equal {
                            body,
                            left: var.raw(),
                            right: r.raw(),
                        }),
                        _ => self.proof_relation(false, var, r),
                    }
                }
                if depth == 0 {
                    self.sem.sig_opened.push((
                        node.index(),
                        projection,
                        regions.iter().copied().zip(vars.iter().copied()).collect(),
                    ));
                }
                if let Some(a) = by {
                    self.assumption_instance(
                        node,
                        (depth, origin),
                        (&regions, &vars),
                        projection,
                        a,
                    );
                }
                if depth > 0 {
                    self.finish_proof();
                }
                // A trait whose header lists a where-clause has its
                // application interned under them (PA20 loop 102
                // `l102/q/q3`: `<T as A<'2>>::Out` for `x: T::Out`).
                if let TyKind::Projection { owner, .. } = self.cx.out.types.kind(projection)
                    && depth == 0
                    && (self.cx.header_listed(owner) || self.own_trait_lists(projection))
                {
                    self.cx.out.types.map_vars(projection, &regions, &vars);
                }
            }
        }
        proved
    }

    /// Whether the trait of the default body lists a where-clause on
    /// another trait's projection `projection` ([`Cx::lists_other_subject`]).
    fn own_trait_lists(&mut self, projection: TyId) -> bool {
        let Some(trait_def) = self.cx.out.traits.trait_of_member(self.def).map(|d| d.def) else {
            return false;
        };
        let aliases = std::mem::take(&mut self.aliases);
        let listed = self.cx.lists_other_subject(trait_def, projection, &aliases);
        self.aliases = aliases;
        listed
    }

    /// The semantic view's proofs of the rigid projections a generic
    /// body meets in type `ty` (outside function binders): each distinct
    /// one's trait application holds by the assumptions, an `r = r`
    /// equality per distinct region the body's trait assumptions name
    /// under the universal aliases, in assumption order (PA20 loop 119:
    /// `T: A<'a>, U: A<'b>` proves `<T as A<'1>>::Out` with `1 = 1, 2 =
    /// 2`, `loop119/r3`; `T: A<'a>, U: A<'a>` with one, `v8`; outlives
    /// assumptions name none, `v4`, `v9`). A parameter or local of that
    /// type, each projection of a call's opened signature and each
    /// same-shape coercion between such projections prove one
    /// (`callable-projections/free-function`: `x: T::Out` and `f(x)` for
    /// `f: fn(T::Out) -> T::Out` give five).
    pub(super) fn projection_rows(&mut self, ty: TyId) {
        self.projection_rows_in(ty, None);
    }

    /// [`Body::projection_rows`] of the projections in `ty` that `once`
    /// (when given) has not met up to their region arguments, which it then
    /// records: a call's declared result proves each projection once per
    /// body, whatever region its call gave the callee's lifetimes (PA20
    /// eleventh audit, `review121/res_*`: `g::<T>(); h::<T>();` for results
    /// `&'a T::Out` prove `<T as A<'3>>::Out` once).
    pub(super) fn projection_rows_in(
        &mut self,
        ty: TyId,
        mut once: Option<&mut FxMap<(u32, List), ()>>,
    ) {
        if !self.cx.semantics || self.aliases.is_empty() || !self.cx.out.types.has_projections(ty) {
            return;
        }
        let body = (self.file, self.root.index());
        let mut stack = vec![ty];
        // A type met twice in `ty` adds nothing: a projection proves once
        // (`loop119/e4`: `fn() -> (T::Out, T::Out)`'s opened result), and
        // a shared part is walked once.
        let mut seen: FxMap<TyId, ()> = FxMap::default();
        let mut events = 0usize;
        while let Some(t) = stack.pop() {
            if seen.insert(t, ()).is_some() {
                continue;
            }
            let types = &self.cx.out.types;
            match types.kind(t) {
                TyKind::Projection { def, targs, .. } if types.has_params(t) => {
                    if once
                        .as_deref_mut()
                        .is_none_or(|o| o.insert((def, targs), ()).is_none())
                    {
                        events += 1;
                    }
                }
                TyKind::Reference { referent: e, .. }
                | TyKind::Pointer { pointee: e, .. }
                | TyKind::Slice(e) => stack.push(e),
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => stack.push(elem),
                TyKind::Tuple(items) | TyKind::Adt { targs: items, .. } => {
                    stack.extend(types.list(items).iter().rev().copied())
                }
                _ => {}
            }
        }
        if events == 0 {
            return;
        }
        let rows = self.env_rows();
        for _ in 0..events {
            for &r in rows.iter() {
                self.push_region(super::RegionRecord::Equal {
                    body,
                    left: r.raw(),
                    right: r.raw(),
                });
            }
        }
    }

    /// Notes the normal forms of the rigid projections in `ty` the body
    /// computed ([`Pending::normal_forms`]).
    pub(super) fn note_normal_forms(&mut self, ty: TyId) {
        if self.cx.semantics && !self.aliases.is_empty() {
            for p in rigid_projections(&self.cx.out.types, ty) {
                self.sem.normal_forms.insert(p, ());
            }
        }
    }

    /// Notes the rigid projections in `ty`, a copy of a type under new
    /// regions ([`Pending::copies`]).
    pub(super) fn note_copies(&mut self, ty: TyId) {
        if self.cx.semantics && !self.aliases.is_empty() {
            let found = rigid_projections(&self.cx.out.types, ty);
            self.sem.copies.extend(found);
        }
    }

    /// The semantic view proves, as the body ends, each projection a copy
    /// under new regions met whose normal form the body did not compute:
    /// a copy is a new application and needs its own normal form, once
    /// per application (PA20 release repair; `semrows*`: `keep(x)` for
    /// `x: T::Out` proves `<T as A<'1>>::Out` once more, `keep(x);
    /// keep(y)` once, `g(); keep(x)` for `g: fn() -> T::Out` not again;
    /// an argument's reborrow into `fn(&'a T::Out)` once).
    pub(super) fn copy_rows(&mut self) {
        let copies = std::mem::take(&mut self.sem.copies);
        if self.aliases.is_empty() {
            return;
        }
        let mut events = 0usize;
        for p in copies {
            if self.sem.normal_forms.insert(p, ()).is_none() {
                events += 1;
            }
        }
        if events == 0 {
            return;
        }
        let body = (self.file, self.root.index());
        let rows = self.env_rows();
        for _ in 0..events {
            for &r in rows.iter() {
                self.push_region(super::RegionRecord::Equal {
                    body,
                    left: r.raw(),
                    right: r.raw(),
                });
            }
        }
    }

    /// The distinct regions the body's trait assumptions name under its
    /// universal aliases (neither `'static` nor bound), in order.
    fn env_rows(&mut self) -> std::rc::Rc<Vec<Region>> {
        if let Some(rows) = &self.sem.env_rows {
            return rows.clone();
        }
        let env = self.env();
        let types = &self.cx.out.types;
        let mut rows: Vec<Region> = Vec::new();
        let mut seen: FxMap<u32, ()> = FxMap::default();
        for a in env.iter() {
            let mut found: Vec<Region> = types
                .list(a.args)
                .iter()
                .map(|&raw| Region::from_raw(raw))
                .collect();
            for &t in types.list(a.targs) {
                regions_of(types, t, &mut found);
            }
            for r in found {
                let r = alias(&self.aliases, r);
                if r.as_bound().is_none()
                    && r != Region::STATIC
                    && seen.insert(r.raw(), ()).is_none()
                {
                    rows.push(r);
                }
            }
        }
        let rows = std::rc::Rc::new(rows);
        self.sem.env_rows = Some(rows.clone());
        rows
    }

    /// Which of a callee's formal inputs, and whether its result, name
    /// projections as declared (a function pointer's own types, an
    /// item's signature before its arguments), and whether it is an
    /// item: the semantic view proves those at the call (PA20 loop 119;
    /// `loop119/q*`).
    pub(super) fn declared_projections(&mut self, callee: T) -> (Vec<bool>, bool, bool) {
        let none = (Vec::new(), false, false);
        if !self.cx.semantics {
            return none;
        }
        let (sig, item) = match self.view(callee) {
            View::FnItem(def, ..) => match self.cx.out.types.kind(self.cx.out.def_ty[def as usize])
            {
                TyKind::FnItem { sig, .. } if self.cx.out.def_ty[def as usize] != NONE => {
                    (sig, true)
                }
                _ => return none,
            },
            View::Function { .. } => match callee.as_canon() {
                Some(sig) => (sig, false),
                None => return none,
            },
            _ => return none,
        };
        let types = &self.cx.out.types;
        let TyKind::Function { params, result, .. } = types.kind(sig) else {
            return none;
        };
        (
            types
                .list(params)
                .iter()
                .map(|&p| types.has_projections(p))
                .collect(),
            types.has_projections(result),
            item,
        )
    }

    /// `t` interned when no inference variable remains in it.
    pub(super) fn complete_known(&mut self, t: T) -> Option<TyId> {
        match t.as_canon() {
            Some(ty) => Some(ty),
            None if !self.has_vars(t) => self.complete(t),
            None => None,
        }
    }

    /// The semantic view's proofs of a reborrow between referents under
    /// other regions (`<T as A<'a>>::Out` declared, `<T as A<'1>>::Out`
    /// aliased): each of its records' types that names the function's
    /// own lifetimes proves its projections under the aliases, in record
    /// order (reborrow actual and expected, then the borrow, holding the
    /// expected referent, and the expected again). An argument `x: &'a
    /// T::Out` given to `f: fn(&'a T::Out)` proves one, the call's result
    /// returned as `&'a T::Out` three (`borrowed-projection`,
    /// `loop119/bp*`); equal referents prove none (`bp14`).
    pub(super) fn reborrow_rows(&mut self, actual: TyId, expected: TyId, referent: TyId) {
        if self.aliases.is_empty() {
            return;
        }
        let outer = |t: TyId| t != NONE && names_outer(&self.cx.out.types, t);
        let slots = [
            (actual, outer(actual)),
            (expected, outer(expected)),
            (referent, outer(referent)),
            (expected, outer(expected)),
        ];
        for (t, declared) in slots {
            if declared {
                self.projection_rows(t);
            }
        }
    }

    /// Each function lifetime a site proof's normal form names by a
    /// universal alias equal to that alias ([`Pending::alias_rows`]).
    pub(super) fn alias_rows(&mut self) {
        let body = (self.file, self.root.index());
        for (g, a) in std::mem::take(&mut self.sem.alias_rows) {
            self.push_region(super::RegionRecord::Equal {
                body,
                left: g.raw(),
                right: a.raw(),
            });
        }
    }

    /// Each universal alias equal to its lifetime parameter.
    pub(super) fn alias_equalities(&mut self) {
        let body = (self.file, self.root.index());
        for k in 0..self.aliases.len() {
            let var = self.aliases[k];
            self.push_region(super::RegionRecord::Equal {
                body,
                left: var.raw(),
                right: Region::bound(0, k as u32).raw(),
            });
        }
    }

    /// The semantic view consults the pending where-clause picks at call
    /// `node`, after its late-bound regions: the assumptions under the
    /// universal aliases (created here), and a probe in which each pick's
    /// trait arguments are its assumption's, which the caller rolls back
    /// (an inherent or lexical reborrowed call interns its callee's types
    /// in it): the arguments still decide the trait arguments, and a pick
    /// they contradict fails at the pick as the call ends ([`Body::
    /// call_pins`], `semantic-errors/bound-argument-selection`). Whether a
    /// probe is open.
    pub(super) fn probe_pins(&mut self, node: NodeId, expected: Option<(T, T)>) -> bool {
        if !self.cx.semantics || (self.pinned.is_empty() && self.sem.picks.is_empty()) {
            return false;
        }
        let env = self.env();
        self.settle_pins(&env);
        self.inf.probe();
        // A trait pick among several assumptions takes the one its
        // call's expectation alone admits (`bound-argument-two-bounds`).
        let picks = std::mem::take(&mut self.sem.picks);
        let mut settled = false;
        if let (false, Some((result, e))) = (picks.is_empty(), expected) {
            let _ = self.inf.unify(result, e, &self.cx.out.types);
            for (_, targs, def) in &picks {
                let mut hit = None;
                for (at, a) in env.iter().enumerate().filter(|(_, a)| a.def == *def) {
                    if self.unify_assumption(targs, a.targs, true) {
                        hit = match hit {
                            None => Some(at),
                            Some(_) => {
                                hit = None;
                                break;
                            }
                        };
                    }
                }
                if let Some(at) = hit {
                    settled |= self.unify_assumption(targs, env[at].targs, false);
                }
            }
        }
        self.sem.picks = picks;
        if !settled && self.sem.pins_settled >= self.pinned.len() {
            self.inf.rollback();
            return false;
        }
        self.ensure_aliases(node);
        self.aliased_env();
        for at in self.sem.pins_settled..self.pinned.len() {
            let (_, targs, assume) = &self.pinned[at];
            let (targs, items) = (targs.clone(), env[*assume as usize].targs);
            if !self.unify_assumption(&targs, items, false) {
                self.inf.rollback();
                return false;
            }
        }
        true
    }

    /// Advances [`Pending::pins_settled`] over the pins whose trait
    /// arguments unify with their assumption's (`env`) without binding
    /// anything: [`Body::probe_pins`]'s unification of them is a no-op,
    /// and stays one, as no enclosing probe can undo what settled them.
    fn settle_pins(&mut self, env: &[TraitRef]) {
        if self.inf.probing() {
            return;
        }
        while let Some((_, targs, assume)) = self.pinned.get(self.sem.pins_settled) {
            let (targs, items) = (targs.clone(), env[*assume as usize].targs);
            self.inf.probe();
            let undo = self.inf.undo_len();
            let same = self.unify_assumption(&targs, items, false) && self.inf.undo_len() == undo;
            self.inf.rollback();
            if !same {
                return;
            }
            self.sem.pins_settled += 1;
        }
    }

    /// Pins where-clause pick `node`'s trait arguments `targs` to
    /// assumption `assume`, checked when the goals are processed.
    pub(super) fn pin(&mut self, node: NodeId, targs: Vec<T>, assume: u32) {
        if self.cx.semantics {
            self.sem.pin_nodes.insert(node.index(), ());
        }
        self.pinned.push((node, targs, assume));
    }

    /// Gives where-clause pick `node`'s trait arguments `targs` its
    /// assumption's `items`; whether they unify.
    pub(super) fn take_pin(&mut self, node: NodeId, targs: &[T], items: List) -> bool {
        self.inf.deciding = node.index() + 1;
        let taken = self.unify_assumption(targs, items, false);
        self.inf.deciding = 0;
        taken
    }

    /// Unifies trait arguments `targs` with an assumption's `items`
    /// (in a probe rolled back when `probe`); whether they unify.
    pub(super) fn unify_assumption(&mut self, targs: &[T], items: List, probe: bool) -> bool {
        if probe {
            self.inf.probe();
        }
        let items: Vec<TyId> = self.cx.out.types.list(items).to_vec();
        let ok = targs.iter().zip(items).all(|(&t, item)| {
            self.inf
                .unify(t, T::canon(item), &self.cx.out.types)
                .is_ok()
        });
        if probe {
            self.inf.rollback();
        }
        ok
    }

    /// The universal aliases, created at `node` when the body has none
    /// yet: a use that first needs the function's lifetimes as body
    /// regions (their equalities are recorded as the body ends).
    pub(super) fn ensure_aliases(&mut self, node: NodeId) {
        if !self.cx.semantics || !self.aliases.is_empty() || self.def == NONE {
            return;
        }
        // A constant's initializer creates no universal aliases on demand
        // (a trait's has them from its start, [`Body::universal_aliases`]).
        if self.cx.k.defs[self.def as usize].kind == DefKind::Const {
            return;
        }
        self.create_aliases(node);
    }

    /// The universal aliases constructor call `node` creates when the body
    /// has none yet: a constant's initializer does, checked for a
    /// declaration that reads its value, at a call of a type with
    /// constant arguments that nothing formed before ([`Cx::unformed`],
    /// PA20 `formation-paid-early`); the type is formed under the body's
    /// environment.
    pub(super) fn ctor_aliases(&mut self, node: NodeId, expect: super::body::Expect) {
        let super::body::Expect::Has(e) = expect else {
            return;
        };
        if !self.cx.semantics
            || !self.aliases.is_empty()
            || self.def == NONE
            || self.cx.k.defs[self.def as usize].kind != DefKind::Const
        {
            return;
        }
        let e = self.inf.shallow(e);
        if e.as_canon().is_some_and(|ty| self.cx.unformed(ty)) {
            self.create_aliases(node);
        }
    }

    /// [`Body::ensure_aliases`]' regions, one per lifetime of the body's
    /// owner, equal to them as the body ends.
    fn create_aliases(&mut self, node: NodeId) {
        // An impl's declaration body has its header's lifetimes.
        let count = match self.cx.impl_frames.get(&self.def) {
            Some(frame) => frame.count,
            None => self.cx.out.generics_of(self.def).0.len() as u32,
        };
        if count == 0 {
            return;
        }
        self.aliases = (0..count)
            .map(|_| self.fresh_region(node, "universal-alias"))
            .collect();
        self.lazy_aliases = true;
    }

    /// The body's assumptions under its universal aliases, interned in
    /// order when its first goal needs them (or as it ends).
    pub(super) fn aliased_env(&mut self) -> std::rc::Rc<Vec<Aliased>> {
        if let Some(env) = &self.aliased_env {
            return env.clone();
        }
        let env = self.env();
        let aliases = std::mem::take(&mut self.aliases);
        let mut out = Vec::with_capacity(env.len());
        for r in env.iter() {
            let items: Vec<TyId> = self.cx.out.types.list(r.targs).to_vec();
            let targs: Vec<TyId> = items
                .into_iter()
                .map(|t| self.cx.out.types.substitute(t, &aliases))
                .collect();
            let types = &self.cx.out.types;
            let args: Vec<Region> = types
                .list(r.args)
                .iter()
                .map(|&raw| alias(&aliases, Region::from_raw(raw)))
                .collect();
            out.push((r.def, targs, args));
        }
        self.aliases = aliases;
        let out = std::rc::Rc::new(out);
        self.aliased_env = Some(out.clone());
        out
    }

    /// The semantic view's equalities of a signature's well-formedness:
    /// [`Body::use_equalities`] of the aggregates its types name, outer
    /// first.
    pub(super) fn signature_equalities(&mut self, sig: &[TyId]) {
        if self.aliases.is_empty() {
            return;
        }
        let mut uses: Vec<Use> = Vec::new();
        let types = &self.cx.out.types;
        for &t in sig {
            let mut stack = vec![t];
            while let Some(t) = stack.pop() {
                match types.kind(t) {
                    TyKind::Adt { def, args, targs } => {
                        let items: Vec<TyId> = types.list(targs).to_vec();
                        let regions: Vec<Region> = types
                            .list(args)
                            .iter()
                            .map(|&r| Region::from_raw(r))
                            .collect();
                        stack.extend(items.iter().rev().copied());
                        uses.push((def, items, regions));
                    }
                    TyKind::Reference { referent: e, .. }
                    | TyKind::Pointer { pointee: e, .. }
                    | TyKind::Slice(e) => {
                        stack.push(e);
                    }
                    TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => stack.push(elem),
                    TyKind::Tuple(items) => stack.extend(types.list(items).iter().rev().copied()),
                    _ => {}
                }
            }
        }
        // The reference instantiates the result's field types with the
        // return place's storage, after typing
        // (`field-normalization/semantics/generic-lifetime-nested-context`).
        self.use_equalities(&uses, false);
    }

    /// The semantic view of parameter `node`'s type `ty` well formed: each
    /// trait predicate of an aggregate it names (outer first; inside a
    /// function pointer, shifted out of its binders unless it names their
    /// regions), under the universal aliases (created here when it names
    /// the function's lifetimes). An assumption that meets it equates
    /// their lifetimes ([`Body::use_equalities`]); otherwise its impl is
    /// selected and committed at `node` (`declaration-nominal-lifetime`).
    /// A declaration's field (`body` false) instantiates the field types
    /// of an aggregate with predicates outside function pointers; a body
    /// parameter's are its storage, walked after typing
    /// ([`Body::output_storage`]).
    pub(super) fn param_goals(&mut self, node: NodeId, ty: TyId, body: bool) {
        if !self.cx.semantics {
            self.parameter_aliases(node, ty);
            return;
        }
        if self.cx.types_view {
            self.parameter_aliases(node, ty);
        }
        // A body parameter's goals follow the reference's walk (`fn f(x:
        // (W<u8>, W<u16>))` proves `u16: A` first; its storage walk interns
        // `<u8 as A>::Out` first).
        let uses = match body {
            true => super::valuewf::param_uses(&self.cx.out.types, ty),
            false => signature_uses(&self.cx.out.types, ty),
        };
        for (def, items, regions, depth) in uses {
            let preds: Vec<TraitRef> = self
                .cx
                .out
                .traits
                .preds_of(def)
                .iter()
                .map(|p| p.tref)
                .filter(|p| !self.cx.out.traits.is_equality(p.def))
                .collect();
            if preds.is_empty() {
                continue;
            }
            for p in preds {
                let mut goal = self.cx.instantiate_pred(p, &items, Some(&regions));
                let mut goal_regions = self.cx.instantiate_regions(p.args, Some(&regions));
                if depth > 0 {
                    let types = &self.cx.out.types;
                    let inner = |r: &Region| r.as_bound().is_some_and(|(d, _)| d < depth);
                    if goal
                        .iter()
                        .any(|&t| super::declproof::escapes(types, t, depth))
                        || goal_regions.iter().any(inner)
                    {
                        continue;
                    }
                    let types = &mut self.cx.out.types;
                    goal = goal
                        .into_iter()
                        .map(|t| super::declproof::shift_out_kept(types, t, depth))
                        .collect();
                    goal_regions = goal_regions
                        .into_iter()
                        .map(|r| match r.as_bound() {
                            Some((d, k)) => Region::bound(d - depth, k),
                            None => r,
                        })
                        .collect();
                }
                self.declared_goal(node, p.def, goal, goal_regions, depth == 0);
            }
            if depth > 0 || body {
                continue;
            }
            self.instantiate_fields(def, &items, &regions);
        }
    }

    /// Interns aggregate `def`'s field types under `items` and `regions`.
    fn instantiate_fields(&mut self, def: u32, items: &[TyId], regions: &[Region]) {
        for f in self.cx.field_types(def) {
            self.cx.out.types.subst(
                f,
                Subst {
                    regions: Some(regions),
                    types: items,
                },
            );
        }
    }

    /// The node where the value expression `node` produces its value
    /// ([`Pending::consumer`]), or `node` itself.
    pub(super) fn consumer(&self, node: NodeId) -> NodeId {
        match self.sem.consumer {
            Some((value, at)) if value == node => at,
            _ => node,
        }
    }

    /// The semantic view of an aggregate declaration's well-formedness
    /// at its item `node`: each field type's goals as a parameter's
    /// ([`Body::param_goals`], under universal aliases of its lifetimes
    /// created at first use), a trait impl's `requirements` (its trait's
    /// predicates, [`Body::declared_goal`]), then its default obligations `defaults`
    /// under a second set of aliases, created at once when it has
    /// lifetimes. The reference interns their goal and impl types so
    /// (`declaration-owner-fields-and-default`: `&'1 u8`, `&'2 u8` for
    /// field `W<&'a u8>`, `&'4 u8` for default `&'static u8`).
    pub(super) fn declaration_goals(
        &mut self,
        node: NodeId,
        (fields, defaults, requirements): DeclarationGoals<'_>,
    ) {
        // An impl's requirements meet its own predicates first (rustc's
        // parameter environment); the result contracts of their
        // projections are elaborated only for a goal those miss
        // (`member-nested-default`: no `<T as A>::Out` for `impl<T: A>
        // Use<T> for u16 {}`).
        if fields.is_empty() && defaults.is_empty() {
            self.env = Some(std::rc::Rc::new(self.cx.direct_assumptions(self.def)));
            self.sem.direct_env = true;
        }
        for &f in fields {
            self.param_goals(node, f, false);
        }
        for (trait_def, goal, regions) in requirements {
            self.declared_goal(node, *trait_def, goal.clone(), regions.clone(), true);
        }
        // The equalities their selections brought settle (the reference
        // normalizes a selected impl's projection obligations): an
        // application over an impl parameter they decide is interned
        // (`proved-results/flatten-shape`: `Item = U::Item` with `U` the
        // rigid `<<I as It>::Item as IntoIt>::IntoIter` interns `<U as
        // It>::Item`); the trait goals they brought stay unproved.
        if !requirements.is_empty() {
            let _ = self.normalize_projections();
        }
        if defaults.is_empty() {
            return;
        }
        self.aliases.clear();
        self.aliased_env = None;
        self.ensure_aliases(node);
        let empty = self.cx.out.types.intern_list(&[]);
        for (trait_def, goal) in defaults {
            let targs: Vec<T> = goal.iter().map(|&t| T::canon(t)).collect();
            let commit = super::solve::Commit {
                node,
                top: true,
                regions: Some(empty),
                binder: 0,
                elaborated: false,
                serial: 0,
            };
            let _ = self.select_goal(*trait_def, &targs, 0, Some(commit));
        }
    }

    /// The semantic view of a declared goal `trait_def` over `goal` and
    /// `goal_regions` at `node`, put under the universal aliases (created
    /// here when it names the owner's lifetimes): an assumption that
    /// meets it equates their lifetimes (when `equate`), else its impl is
    /// selected and committed at `node`.
    pub(super) fn declared_goal(
        &mut self,
        node: NodeId,
        trait_def: u32,
        goal: Vec<TyId>,
        goal_regions: Vec<Region>,
        equate: bool,
    ) {
        let body = (self.file, self.root.index());
        let types = &self.cx.out.types;
        if goal.iter().any(|&t| super::declproof::escapes(types, t, 1))
            || goal_regions.iter().any(|r| r.as_bound().is_some())
        {
            self.ensure_aliases(node);
        }
        let env = self.aliased_env();
        let aliases = std::mem::take(&mut self.aliases);
        // Without aliases its types keep their parameters' regions, as
        // its lifetime arguments do ([`alias`]); none is erased
        // (`header-recursive-static`: no `<&'static u8 as A>::Out` for
        // `impl<'a> A for &'a u8`'s `Self::Out: A`).
        let goal: Vec<TyId> = match aliases.is_empty() {
            true => goal,
            false => goal
                .into_iter()
                .map(|t| self.cx.out.types.substitute(t, &aliases))
                .collect(),
        };
        let goal_regions: Vec<Region> = goal_regions
            .into_iter()
            .map(|r| alias(&aliases, r))
            .collect();
        self.aliases = aliases;
        let mut met =
            assumption_equalities(&self.cx.out.types, &env, trait_def, &goal, &goal_regions);
        if met.is_none() && std::mem::take(&mut self.sem.direct_env) {
            self.env = None;
            self.aliased_env = None;
            let env = self.aliased_env();
            met = assumption_equalities(&self.cx.out.types, &env, trait_def, &goal, &goal_regions);
        }
        match met {
            Some(pairs) => {
                for (left, right) in pairs.into_iter().filter(|_| equate) {
                    self.push_region(super::RegionRecord::Equal {
                        body,
                        left: left.raw(),
                        right: right.raw(),
                    });
                }
            }
            None => {
                let targs: Vec<T> = goal.iter().map(|&t| T::canon(t)).collect();
                let raws: Vec<u32> = goal_regions.iter().map(|r| r.raw()).collect();
                let commit = super::solve::Commit {
                    node,
                    top: true,
                    regions: Some(self.cx.out.types.intern_list(&raws)),
                    binder: 0,
                    elaborated: false,
                    serial: 0,
                };
                // A goal the body's selection cannot settle (its
                // declaration proof holds) records nothing.
                let _ = self.select_goal(trait_def, &targs, 0, Some(commit));
            }
        }
    }

    /// The semantic view's equalities of the well-formedness of aggregate
    /// uses `uses`: a trait predicate of the aggregate, instantiated and
    /// put under the universal aliases, that an assumption meets only
    /// with distinct (but equal) lifetimes equates them, goal first; the
    /// field types of an aggregate with predicates are then instantiated
    /// (its implied bounds) when `fields`.
    pub(super) fn use_equalities(&mut self, uses: &[Use], fields: bool) {
        if self.aliases.is_empty() {
            return;
        }
        let body = (self.file, self.root.index());
        for (def, items, regions) in uses {
            let preds: Vec<TraitRef> = self
                .cx
                .out
                .traits
                .preds_of(*def)
                .iter()
                .map(|p| p.tref)
                .filter(|p| !self.cx.out.traits.is_equality(p.def))
                .collect();
            if preds.is_empty() {
                continue;
            }
            for p in preds {
                let env = self.aliased_env();
                let goal = self.cx.instantiate_pred(p, items, Some(regions));
                let aliases = std::mem::take(&mut self.aliases);
                let goal: Vec<TyId> = goal
                    .into_iter()
                    .map(|t| self.cx.out.types.substitute(t, &aliases))
                    .collect();
                let goal_regions: Vec<Region> = self
                    .cx
                    .instantiate_regions(p.args, Some(regions))
                    .into_iter()
                    .map(|r| alias(&aliases, r))
                    .collect();
                self.aliases = aliases;
                let pairs =
                    assumption_equalities(&self.cx.out.types, &env, p.def, &goal, &goal_regions)
                        .unwrap_or_default();
                for (left, right) in pairs {
                    self.push_region(super::RegionRecord::Equal {
                        body,
                        left: left.raw(),
                        right: right.raw(),
                    });
                }
            }
            if fields {
                for f in self.cx.field_types(*def) {
                    self.cx.out.types.subst(
                        f,
                        Subst {
                            regions: Some(regions),
                            types: items,
                        },
                    );
                }
            }
        }
    }

    /// A free function path's item type `ty` in the semantic view: its
    /// early-bound lifetimes are the path's arguments (written ones, under
    /// the universal aliases, else fresh `item-argument` regions at
    /// `node`) substituted into its signature, whose binder keeps the
    /// late-bound ones: the item over those regions alone ([`Body::early_use`]
    /// instantiates its type arguments).
    pub(super) fn early_item(&mut self, node: NodeId, def: u32, ty: TyId) -> TyId {
        if !self.cx.semantics {
            return ty;
        }
        // A trait member's lifetime arguments were made at its selection.
        if let Some((at, regions)) = self.sem.member.take()
            && at == node
        {
            // A trait constant's use lists its trait's lifetimes, its
            // type under them (`member-lifetimes/equal-reference-early`).
            // Its type arguments follow ([`Body::const_use_proofs`]).
            if self.cx.k.defs[def as usize].kind == DefKind::Const && !regions.is_empty() {
                let raws: Vec<u32> = regions.iter().map(|r| r.raw()).collect();
                let list = self.cx.out.types.intern_list(&raws);
                self.cx
                    .out
                    .const_regions
                    .insert(node_key(self.file, node.index()), list);
                return self.cx.out.types.substitute(ty, &regions);
            }
            return self.item_over(def, ty, &regions, false);
        }
        if self.cx.k.defs[def as usize].kind == DefKind::Constructor {
            return self.ctor_item(node, def, ty);
        }
        if self.cx.out.inherent.members.contains_key(&def) {
            return self.inherent_path_item(node, def, ty);
        }
        let member = self.cx.out.traits.member_of.contains_key(&def)
            || self.cx.out.traits.impl_member.contains_key(&def)
            || self.cx.out.inherent.members.contains_key(&def);
        if member || self.cx.k.defs[def as usize].kind != DefKind::Function {
            return ty;
        }
        // Its goals need the assumptions first.
        if !self.aliases.is_empty() && !self.cx.use_preds(def).is_empty() {
            self.aliased_env();
        }
        let early = self
            .cx
            .out
            .generics_of(def)
            .0
            .iter()
            .filter(|p| p.early)
            .count();
        if early == 0 {
            return ty;
        }
        let written = self.written_lifetimes(node);
        let mut regions: Vec<Region> = Vec::with_capacity(early);
        for at in 0..early {
            let r = match written.get(at) {
                Some(&r) => r,
                None => self.fresh_region(node, "item-argument"),
            };
            regions.push(r);
        }
        // Written and fresh in declaration order, substituted in binder
        // order.
        let regions = self.cx.early_in_binder_order(def, regions);
        self.region_outlives(node, def, &regions);
        self.cx.use_contracts(def, &regions);
        self.item_over(def, ty, &regions, true)
    }

    /// The semantic view's item of an inherent member `def` selected by a
    /// dot call at `node`: its early-bound lifetimes (its impl's, then
    /// its own) are fresh `item-argument` regions at `node`
    /// (`generic-lifetime-value`), related by the item's region outlives
    /// predicates as a path use's are (`impl<'a, 'b: 'a> S<'a, 'b>`:
    /// `'2: '1`).
    pub(super) fn inherent_item(&mut self, node: NodeId, def: u32, ty: TyId) -> TyId {
        let item = self.inherent_item_with(node, def, ty, true);
        if item != ty
            && let TyKind::FnItem { args, .. } = self.cx.out.types.kind(item)
        {
            let regions: Vec<Region> = self
                .cx
                .out
                .types
                .list(args)
                .iter()
                .map(|&r| Region::from_raw(r))
                .collect();
            self.region_outlives(node, def, &regions);
        }
        item
    }

    /// [`Body::inherent_item`], interning the impl's `Self` field types
    /// first when `fields` (a path whose prefix names an aggregate does
    /// not: `loop110/prefix_j1`).
    pub(super) fn inherent_item_with(
        &mut self,
        node: NodeId,
        def: u32,
        ty: TyId,
        fields: bool,
    ) -> TyId {
        if !self.cx.semantics {
            return ty;
        }
        let early = self
            .cx
            .out
            .generics_of(def)
            .0
            .iter()
            .filter(|p| p.early)
            .count();
        if early == 0 {
            return ty;
        }
        let regions: Vec<Region> = match self.sem.inherent.take() {
            Some((at, regions)) if at == node => regions,
            other => {
                self.sem.inherent = other;
                (0..early)
                    .map(|_| self.fresh_region(node, "item-argument"))
                    .collect()
            }
        };
        // The impl's `Self` in the member's binder is well-formed first:
        // its field types.
        if fields
            && let Some(&self_def) = self.cx.out.inherent.members.get(&def)
            && let Some(info) = self.cx.out.inherent.selfs.get(&self_def)
        {
            let template = info.template;
            self.intern_fields(template);
        }
        self.item_over(def, ty, &regions, false)
    }

    /// The region outlives predicates (`'a: 'b`) of item `def` used at
    /// `node` with early lifetime arguments `regions`, each that relates
    /// two different regions (`lifetime-bound-proven`).
    pub(super) fn region_outlives(&mut self, node: NodeId, def: u32, regions: &[Region]) {
        let preds = self.cx.out.generics_of(def).1;
        if !preds
            .iter()
            .any(|p| matches!(p.subject, super::Subject::Region(_)))
        {
            return;
        }
        let params = self.cx.out.generics_of(def).0;
        let mut given = regions.iter().copied();
        let full: Vec<Region> = params
            .iter()
            .map(|p| {
                if p.early {
                    given.next().unwrap_or(Region::STATIC)
                } else {
                    Region::STATIC
                }
            })
            .collect();
        let region = |r: Region| match r.as_bound() {
            Some((0, k)) => full.get(k as usize).copied().unwrap_or(Region::STATIC),
            _ => r,
        };
        let mut rows = Vec::new();
        for p in preds {
            if let super::Subject::Region(r) = p.subject {
                let (longer, shorter) = (region(r), region(p.bound));
                if longer != shorter {
                    rows.push((longer, shorter));
                }
            }
        }
        let body = (self.file, self.root.index());
        for (longer, shorter) in rows {
            self.push_region(super::RegionRecord::RegionOutlives {
                body,
                source: (self.file, node.index()),
                longer: longer.raw(),
                shorter: shorter.raw(),
            });
        }
    }

    /// Interns the field types of aggregate `ty` when it has lifetime
    /// and type arguments (the type arguments' outlives requirements:
    /// none for `S<'a>` or `S<'a, 'static>`).
    pub(super) fn intern_fields(&mut self, ty: TyId) {
        if ty == NONE {
            return;
        }
        let TyKind::Adt { def, args, targs } = self.cx.out.types.kind(ty) else {
            return;
        };
        if args == List::EMPTY || targs == List::EMPTY {
            return;
        }
        let regions: Vec<Region> = self
            .cx
            .out
            .types
            .list(args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        let items: Vec<TyId> = self.cx.out.types.list(targs).to_vec();
        for f in self.cx.field_types(def) {
            self.cx.out.types.subst(
                f,
                Subst {
                    regions: Some(&regions),
                    types: &items,
                },
            );
        }
    }

    /// The semantic view of an early inherent item's by-value receiver
    /// `step` at call `node`, before the item is instantiated: a receiver
    /// naming the function's lifetimes creates the universal aliases and
    /// is interned under them. Returns the receiver and its aliased form.
    pub(super) fn alias_receiver(&mut self, node: NodeId, step: T) -> Option<(TyId, TyId)> {
        let actual = self.complete(step)?;
        if !super::declproof::escapes(&self.cx.out.types, actual, 1) {
            return Some((actual, actual));
        }
        // Aliases the receiver creates record their equalities there
        // (`generic-lifetime-value`).
        if self.aliases.is_empty() {
            self.ensure_aliases(node);
            if self.lazy_aliases {
                self.alias_equalities();
                self.lazy_aliases = false;
            }
        }
        if self.aliases.is_empty() {
            return Some((actual, actual));
        }
        let aliases = std::mem::take(&mut self.aliases);
        let aliased = self.cx.out.types.substitute(actual, &aliases);
        self.aliases = aliases;
        Some((actual, aliased))
    }

    /// The receiver of inherent pick `method` at call `node`
    /// ([`Body::inherent_receiver`]): `step` by value, under autoref
    /// `borrow` (not unsizing) or reborrowed (`&*x`, its referent), the
    /// borrowed ones in the semantic view. An impl without lifetimes
    /// (not `early`) freshens an aggregate receiver holding regions too
    /// (the reference: `x.run()` for `x: S<&'a u8>` under `impl<T> S<T>`
    /// takes `T = &'2 u8`; under `impl S<'static>` it records `'static
    /// == '1`).
    /// The pick's type outlives predicates are then owed with its final
    /// type arguments, as a path use's are (`impl<'a, T: 'a> S<'a, T>`:
    /// `T: '1` at the call).
    pub(super) fn pick_receiver(
        &mut self,
        node: NodeId,
        (item, ty, step, borrow): (TyId, TyId, T, u8),
        reborrow: (Option<(bool, T)>, bool),
        (method, vars): (u32, &mut [T]),
    ) -> Option<InherentReceiver> {
        let r =
            self.inherent_pick_receiver(node, (item != ty, step, borrow), reborrow, (method, vars));
        if self.cx.semantics {
            let regions: Option<Vec<Region>> = match self.cx.out.types.kind(item) {
                TyKind::FnItem { args, .. } if item != ty => Some(
                    self.cx
                        .out
                        .types
                        .list(args)
                        .iter()
                        .map(|&r| Region::from_raw(r))
                        .collect(),
                ),
                _ => None,
            };
            self.use_outlives(node, method, vars, regions.as_deref());
        }
        r
    }

    fn inherent_pick_receiver(
        &mut self,
        node: NodeId,
        (early, step, borrow): (bool, T, u8),
        (reborrow, unsize): (Option<(bool, T)>, bool),
        (method, vars): (u32, &mut [T]),
    ) -> Option<InherentReceiver> {
        let by_ref = self.cx.semantics && !self.by_value_self(method);
        let (target, borrow) = match (borrow, reborrow) {
            (0, None) => (step, 0),
            (b, None) if by_ref && !unsize => (step, b),
            (0, Some((m, inner))) if by_ref => (inner, 1 + m as u8),
            _ => return None,
        };
        if !early
            && !(self.cx.semantics
                && matches!(self.view(target), View::Adt(..))
                && self.inf.holds_regions(target, &self.cx.out.types))
        {
            return None;
        }
        self.inherent_receiver(node, (target, borrow), (method, vars))
    }

    /// The semantic view of an early inherent item's receiver `step` at
    /// call `node` with autoref `borrow`, before the item is
    /// instantiated: aliased ([`Body::alias_receiver`]), then freshened
    /// ([`Body::fresh_receiver_args`]) unless taken by mutable reference,
    /// whose `Self` is exactly the receiver's referent (the reference:
    /// `x.run()` for `fn run(&mut self)` records `'1 == 'alias`, no
    /// `inference` region; `fn run(&self)` and `fn run(self)` an
    /// `inference` region `'3` and `'1 == '3`).
    /// The impl's type parameters among `vars` are the fresh receiver's
    /// type arguments (the reference: `x.run()` for `x: S<'a, &'a u8>`
    /// and `impl<'a, T: 'a> S<'a, T>` takes `T = &'4 u8`, its fresh
    /// `inference` region, not `&'a u8`).
    pub(super) fn inherent_receiver(
        &mut self,
        node: NodeId,
        (step, borrow): (T, u8),
        (method, vars): (u32, &mut [T]),
    ) -> Option<InherentReceiver> {
        let (actual, aliased) = self.alias_receiver(node, step)?;
        let fresh = match borrow {
            2 => None,
            _ => self.fresh_receiver_args(node, actual),
        };
        let own = match &fresh {
            Some(f) => Some((self.inf.adt(f.def, f.general, &f.items), f.items.clone())),
            None if aliased != actual => match self.cx.out.types.kind(aliased) {
                TyKind::Adt { targs, .. } => {
                    let items = self.cx.out.types.list(targs).iter().map(|&t| T::canon(t));
                    Some((T::canon(aliased), items.collect()))
                }
                _ => None,
            },
            None => None,
        };
        if let Some(own) = own {
            self.receiver_type_vars(actual, own, (method, borrow), vars);
        }
        Some(InherentReceiver {
            actual,
            aliased,
            fresh,
            borrow,
        })
    }

    /// Rebinds the impl's type parameters among `vars` of `method` to the
    /// type arguments `items` of receiver `own` (fresh, or aliased under
    /// `&mut self`) when they differ from actual receiver `actual`'s
    /// ([`Body::inherent_receiver`]).
    fn receiver_type_vars(
        &mut self,
        actual: TyId,
        (own, items): (T, Vec<T>),
        (method, borrow): (u32, u8),
        vars: &mut [T],
    ) {
        let TyKind::Adt { targs, .. } = self.cx.out.types.kind(actual) else {
            return;
        };
        let same = self.cx.out.types.list(targs).iter().map(|&t| T::canon(t));
        if same.eq(items) {
            return;
        }
        let adjusted = match borrow {
            0 => own,
            b => self
                .inf
                .shape(super::infer::Shape::Reference(b == 2, Region::STATIC, own)),
        };
        let Some(bound) = self.receiver_vars(method, adjusted, None) else {
            return;
        };
        for (v, o) in vars.iter_mut().zip(bound) {
            if !matches!(self.view(o), View::Var(_)) {
                *v = o;
            }
        }
    }

    /// An early inherent pick's autoref borrow `borrowed` of receiver `r`
    /// naming the body's universals, and the borrow under the aliases,
    /// interned with the signature (the reference: `x.run()` for `x:
    /// S<'a>` and `run(&self)` interns `&'5 S<'a>` and `&'5 S<'2>` before
    /// the probe step `&'static S<'a>` and the fresh `S<'3>`; another
    /// receiver's borrow is interned after them).
    pub(super) fn aliased_receiver_borrow(&mut self, r: &InherentReceiver, borrowed: T) {
        if r.borrow == 0 || r.aliased == r.actual {
            return;
        }
        let Some(borrowed) = self.complete(borrowed) else {
            return;
        };
        let aliases = std::mem::take(&mut self.aliases);
        let _ = self.cx.out.types.substitute(borrowed, &aliases);
        self.aliases = aliases;
    }

    /// The semantic view of an early inherent `&self` or `&mut self`
    /// pick's reborrowed reference receiver `r` at call `node`: its
    /// reborrow `borrowed` of `step`, interned now when `step` is
    /// (`x.rs()` for `x: &S<'static>` interns `&'3 S<'static>` before the
    /// fresh `S<'1>`; `(&S(&v)).rs()` after it, as the walk leaves `&S(&v)`)
    /// and aliased as an autoref's, its records against
    /// formal receiver `formal`, and its fresh instance interned as the
    /// writeback walk leaves the receiver (the reference: `x.run(); let
    /// w = &3u16;` for `x: &S<'a>` interns the reborrow `&'6 S<'a>`,
    /// `&'6 S<'3>`, `w`'s `&'8 u16`, then `S<'4>` before `&'7 u16`).
    pub(super) fn reborrowed_receiver(
        &mut self,
        node: NodeId,
        r: InherentReceiver,
        (step, borrowed, formal): (T, T, T),
    ) {
        if r.fresh.is_some() && step.as_canon().is_some() {
            let _ = self.complete(borrowed);
        }
        self.aliased_receiver_borrow(&r, borrowed);
        if r.fresh.is_some() {
            let at = self.sem.probe_steps.len() as u32;
            let pick = DeferredPick {
                probes: (at, at),
                adjusted: None,
                fresh: None,
                late: None,
                known: None,
            };
            self.sem.deferred_picks.entry(node.index()).or_insert(pick);
        }
        self.receiver_records(node, r, formal);
    }

    /// The semantic view's records of an early inherent item's receiver
    /// `r` at call `node`: the impl's `Self` (formal receiver `formal`,
    /// or its referent under an autoref) is matched against the actual
    /// receiver with the fresh inference regions of
    /// [`Body::fresh_receiver_args`], or under `&mut self` against the
    /// aliased actual receiver, its regions equal to them (formal
    /// first). A by-value actual meets the formal by a same-shape
    /// receiver coercion (an autoref's borrow by its own), and both
    /// types' fields are interned as the body ends
    /// (`generic-lifetime-value`: `S<'3, T>` after the signature, `'1 =
    /// '3` for the item's `'1`, not the aliased `'2`).
    pub(super) fn receiver_records(&mut self, node: NodeId, r: InherentReceiver, formal: T) {
        let Some(formal) = self.complete(formal) else {
            return;
        };
        let own = match (r.borrow, self.cx.out.types.kind(formal)) {
            (0, _) => formal,
            (_, TyKind::Reference { referent, .. }) => referent,
            _ => return,
        };
        let mut pairs: Vec<(Region, Region)> = Vec::new();
        if r.borrow == 2 {
            region_pairs(&self.cx.out.types, own, r.aliased, &mut pairs);
        }
        if let Some(fresh) = r
            .fresh
            .and_then(|f| self.fresh_receiver(f, own, &mut pairs))
        {
            match self.sem.deferred_picks.get_mut(&node.index()) {
                Some(pick) => pick.fresh = Some(fresh),
                None => {
                    let _ = self.complete(fresh);
                }
            }
        }
        let body = (self.file, self.root.index());
        for (left, right) in pairs {
            if left != right && left.as_bound().is_none() && right.as_bound().is_none() {
                self.push_region(super::RegionRecord::Equal {
                    body,
                    left: left.raw(),
                    right: right.raw(),
                });
            }
        }
        if r.borrow > 0 {
            return;
        }
        let actual = r.actual;
        // A receiver's coercion, listed first among the body's (the
        // reference: `let x = S(&v); x.run();` before the `let`'s).
        if actual != formal {
            self.push_region(super::RegionRecord::Coercion {
                body,
                source: (self.file, node.index()),
                actual,
                expected: formal,
                kind: super::method::RECEIVER_SAME,
            });
        }
        self.sem.fields.push(actual);
        self.sem.fields.push(formal);
    }

    /// The arguments of aggregate receiver `actual` of an inherent pick
    /// at call `node` with a fresh inference region at `node` for each of
    /// its regions ([`Body::receiver_records`]), made
    /// before the method's late-bound regions are instantiated (the
    /// reference: `x.run(&v)` for `fn run<'c>(self, z: &'c u8)` numbers
    /// the receiver's `inference` region before the `call-argument` one).
    /// `None` when nothing is fresh, or outside the semantic view.
    pub(super) fn fresh_receiver_args(
        &mut self,
        node: NodeId,
        actual: TyId,
    ) -> Option<FreshReceiver> {
        if !self.cx.semantics {
            return None;
        }
        let TyKind::Adt { def, args, targs } = self.cx.out.types.kind(actual) else {
            return None;
        };
        let (general, items) = self.general_local_arguments(node, def, args, targs)?;
        Some(FreshReceiver {
            def,
            general,
            items,
        })
    }

    /// The fresh receiver `fresh`, left uninterned, and the pairs of
    /// formal receiver `formal`'s regions with its regions, in order
    /// ([`Body::receiver_records`]). `None` unless `formal` is the same
    /// aggregate.
    fn fresh_receiver(
        &mut self,
        fresh: FreshReceiver,
        formal: TyId,
        pairs: &mut Vec<(Region, Region)>,
    ) -> Option<T> {
        let FreshReceiver {
            def,
            general,
            items,
        } = fresh;
        let TyKind::Adt {
            def: same,
            args: own,
            targs: own_targs,
        } = self.cx.out.types.kind(formal)
        else {
            return None;
        };
        if same != def {
            return None;
        }
        let types = &self.cx.out.types;
        for (&f, &g) in types.list(own).iter().zip(types.list(general)) {
            pairs.push((Region::from_raw(f), Region::from_raw(g)));
        }
        let own_targs: Vec<TyId> = types.list(own_targs).to_vec();
        for (f, item) in own_targs.into_iter().zip(&items) {
            if let Some(item) = item.as_canon() {
                region_pairs(&self.cx.out.types, f, item, pairs);
            }
        }
        Some(self.inf.adt(def, general, &items))
    }

    /// The semantic view's lifetime arguments of a use at `node` of trait
    /// member `method`, its early-bound lifetimes: the trait's, then the
    /// member's own early ones. Lifetimes written on the trait
    /// (`trait_args`) or the member segment (`own_args`) are the body's
    /// (under the universal aliases), the others fresh regions, the
    /// trait's at [`Body::trait_lifetimes_at`]. Kept for the item the use
    /// interns ([`Body::early_item`]); returns the trait's, `None` outside
    /// the view.
    pub(super) fn member_regions(
        &mut self,
        node: NodeId,
        method: u32,
        trait_args: &[NodeId],
        own_args: &[NodeId],
    ) -> Option<List> {
        if !self.cx.semantics {
            return None;
        }
        let count = self
            .cx
            .out
            .traits
            .trait_of_member(method)
            .map_or(0, |t| t.lifetimes as usize);
        let early = self
            .cx
            .out
            .generics_of(method)
            .0
            .iter()
            .filter(|p| p.early)
            .count();
        let (at_trait, origin) = self.trait_lifetimes_at(node, method);
        let trait_written = self.written_regions(at_trait, trait_args, origin);
        let mut regions: Vec<Region> = Vec::with_capacity(early);
        for at in 0..count {
            let r = match trait_written.get(at) {
                Some(&r) => r,
                None => self.fresh_region(at_trait, origin),
            };
            regions.push(r);
        }
        let own_written = self.written_regions(node, own_args, "item-argument");
        for at in 0..early.saturating_sub(count) {
            let r = match own_written.get(at) {
                Some(&r) => r,
                None => self.fresh_region(node, "item-argument"),
            };
            regions.push(r);
        }
        let raws: Vec<u32> = regions[..count.min(regions.len())]
            .iter()
            .map(|r| r.raw())
            .collect();
        let trait_regions = self.cx.out.types.intern_list(&raws);
        self.sem.member = Some((node, regions));
        Some(trait_regions)
    }

    /// The applications of the projections normalized while their
    /// arguments were open ([`Pending::open_apps`]), interned once
    /// inference closed them, before the body's node types
    /// (`partial-projection-selection/structured-identity-result`:
    /// `<W<u8> as A>::Out` before the local's `(W<u8>, u8)`).
    pub(super) fn open_applications(&mut self) {
        for at in std::mem::take(&mut self.sem.open_apps) {
            let p = self.inf.projections[at as usize].clone();
            let items: Option<Vec<TyId>> = p.targs.iter().map(|&t| self.resolve(t)).collect();
            if let Some(items) = items {
                let targs = self.cx.out.types.intern_list(&items);
                self.cx.out.types.intern(TyKind::Projection {
                    def: p.def,
                    owner: p.owner,
                    args: p.args,
                    targs,
                });
            }
        }
    }

    /// The early lifetime arguments of inherent member `def` named by a
    /// path at `node` whose member segment writes `own_args`: the impl's
    /// fresh `item-argument` regions, then the member's own written ones
    /// (under the universal aliases, [`Body::written_regions`]) or fresh
    /// ones, kept for its item ([`Body::inherent_item`];
    /// `specialization/inherent`: `Use::take::<'a, &'b u8>` is `take`
    /// over `'1`). Nothing without written lifetimes.
    pub(super) fn inherent_regions(&mut self, node: NodeId, def: u32, own_args: &[NodeId]) {
        if !self.cx.semantics || self.cx.k.defs[def as usize].kind != DefKind::Function {
            return;
        }
        let own = self.cx.own_early_indices(def);
        if own.is_empty() {
            return;
        }
        let written = self.written_regions(node, own_args, "item-argument");
        if written.is_empty() {
            return;
        }
        let early: Vec<usize> = (self.cx.out.generics_of(def).0.iter().enumerate())
            .filter(|(_, p)| p.early)
            .map(|(at, _)| at)
            .collect();
        let mut regions: Vec<Region> = Vec::with_capacity(early.len());
        let mut written = written.into_iter();
        for at in early {
            let r = match own.contains(&(at as u32)) {
                true => written.next(),
                false => None,
            };
            regions.push(r.unwrap_or_else(|| self.fresh_region(node, "item-argument")));
        }
        self.sem.inherent = Some((node, regions));
    }

    /// Member `method`'s item over the early lifetime arguments its path
    /// at `node` selected (a trait member's, [`Body::member_regions`], or
    /// an inherent member's, [`Body::inherent_regions`], created here when
    /// none were written), interned before the path's written types that
    /// name the body's lifetimes, as a free function's item precedes its
    /// written types ([`Body::early_item`] before [`Body::value_targs`]).
    fn intern_member_item(&mut self, node: NodeId, method: u32) {
        if self.cx.k.defs[method as usize].kind != DefKind::Function
            || self.cx.out.def_ty[method as usize] == NONE
        {
            return;
        }
        let ty = self.cx.out.def_ty[method as usize];
        if let Some((at, regions)) = &self.sem.member
            && *at == node
        {
            let regions = regions.clone();
            self.item_over(method, ty, &regions, false);
            return;
        }
        if !self.cx.out.inherent.members.contains_key(&method) {
            return;
        }
        if !matches!(&self.sem.inherent, Some((at, _)) if *at == node) {
            let early = self
                .cx
                .out
                .generics_of(method)
                .0
                .iter()
                .filter(|p| p.early)
                .count();
            if early == 0 {
                return;
            }
            let regions: Vec<Region> = (0..early)
                .map(|_| self.fresh_region(node, "item-argument"))
                .collect();
            self.sem.inherent = Some((node, regions));
        }
        let Some((_, regions)) = &self.sem.inherent else {
            return;
        };
        let regions = regions.clone();
        let self_def = self.cx.out.inherent.members[&method];
        if let Some(info) = self.cx.out.inherent.selfs.get(&self_def) {
            let template = info.template;
            self.intern_fields(template);
        }
        self.item_over(method, ty, &regions, false);
    }

    /// A member's own written type `t` (`f::<&'b u8>`) of a path at `node`
    /// to `method` under the universal aliases, after the member's item
    /// ([`Body::intern_member_item`]).
    pub(super) fn aliased_own(&mut self, node: NodeId, method: u32, t: T) -> T {
        if !self.cx.semantics {
            return t;
        }
        if !t
            .as_canon()
            .is_some_and(|ty| super::declproof::escapes(&self.cx.out.types, ty, 1))
        {
            return t;
        }
        self.intern_member_item(node, method);
        self.aliased_written(node, t)
    }

    /// The written trait types `targs` of a trait member path at `node`
    /// to `method` under the universal aliases. As for a free function's
    /// path ([`Body::early_item`] before [`Body::value_targs`]), the
    /// member's item over its lifetimes ([`Body::member_regions`]) is
    /// interned before the aliased types (`specialization/default`:
    /// `<u32 as Use<'a, &'b u8>>::take` interns `take`'s item over `'1`,
    /// then `&'2 u8`).
    pub(super) fn aliased_member_args(
        &mut self,
        node: NodeId,
        method: u32,
        targs: Vec<T>,
    ) -> Vec<T> {
        if !self.cx.semantics {
            return targs;
        }
        let types = &self.cx.out.types;
        if !targs.iter().any(|t| {
            t.as_canon()
                .is_some_and(|ty| super::declproof::escapes(types, ty, 1))
        }) {
            return targs;
        }
        self.intern_member_item(node, method);
        targs
            .into_iter()
            .map(|t| self.aliased_written(node, t))
            .collect()
    }

    /// The semantic view of a call's expectation `expected` of its formal
    /// result `result` (rustc's `expected_inputs_for_expected_output`):
    /// where it relates the function's lifetimes to the result's region
    /// variables, the universal aliases are created at `node` and the
    /// expectation is interned under them (`receiver-trait-capture`,
    /// `prefix-trait-captured-lifetime`).
    pub(super) fn alias_expectation(&mut self, node: NodeId, result: TyId, expected: T) {
        if !self.cx.semantics || self.def == NONE {
            return;
        }
        let Some(e) = expected.as_canon() else {
            return;
        };
        let mut pairs = Vec::new();
        region_pairs(&self.cx.out.types, e, result, &mut pairs);
        if !pairs
            .iter()
            .any(|(u, r)| matches!(u.as_bound(), Some((0, _))) && r.as_var().is_some())
        {
            return;
        }
        self.ensure_aliases(node);
        if self.aliases.is_empty() {
            return;
        }
        let aliases = std::mem::take(&mut self.aliases);
        let first = self.cx.out.types.len() as u32;
        self.cx.out.types.substitute(e, &aliases);
        self.note_view_only(first);
        self.aliases = aliases;
    }

    /// Notes the types interned since `first` as the semantic view's own
    /// ([`super::Typed::view_only`]).
    pub(super) fn note_view_only(&mut self, first: u32) {
        let end = self.cx.out.types.len() as u32;
        if first < end {
            self.cx.out.view_only.push(first..end);
        }
    }

    /// [`Body::alias_expectation`] of a generic constructor call `node`
    /// whose formal result `result` is still inferred: where the
    /// expectation meets the result's region variables or its type
    /// variables with the function's lifetimes, the universal aliases are
    /// created at `node` and the expectation is interned under them
    /// (`body-equivalent`, `inherent-generic-environments`). Returns the
    /// expectation the inputs take ([`Body::expected_inputs`]).
    pub(super) fn alias_inferred_expectation(&mut self, node: NodeId, result: T, expected: T) -> T {
        if !self.cx.semantics || self.def == NONE {
            return expected;
        }
        let Some(e) = expected.as_canon() else {
            return expected;
        };
        if !super::declproof::escapes(&self.cx.out.types, e, 1) || !self.meets_inferred(result, e) {
            return expected;
        }
        self.ensure_aliases(node);
        if self.aliases.is_empty() {
            return expected;
        }
        let aliases = std::mem::take(&mut self.aliases);
        let aliased = self.cx.out.types.substitute(e, &aliases);
        self.aliases = aliases;
        T::canon(aliased)
    }

    /// The semantic view of a call `node` whose formal inputs `params`
    /// are still inferred: rustc resolves the pending goals before
    /// coercing such an argument (`resolve_vars_with_obligations` of the
    /// coerced type), and a goal of a trait the body assumes consults the
    /// assumptions under the universal aliases, created at the call
    /// (`dispatch-borrowed-generic-self`: `A::f(x)` under `T: A`).
    pub(super) fn inferred_inputs(&mut self, node: NodeId, params: &[T]) {
        if self.cx.semantics
            && self.aliases.is_empty()
            && !self.goals.is_empty()
            && params.iter().any(|&p| self.has_vars(p))
        {
            self.assumed_goal_aliases(node);
        }
    }

    /// Creates the universal aliases at `node` while a goal of a trait the
    /// body assumes is pending ([`Body::inferred_inputs`]; an array
    /// expression under an expectation resolves the goals too,
    /// `bound-const-explicit-accept`: `[7,9]` of `<T as A<2>>::f(x,
    /// [7,9])` under `T: A<1>`).
    pub(super) fn assumed_goal_aliases(&mut self, node: NodeId) {
        if !self.cx.semantics
            || !self.aliases.is_empty()
            || self.def == NONE
            || self.goals.is_empty()
        {
            return;
        }
        let env = self.env();
        if env.is_empty() {
            return;
        }
        // The scan resumes after the goals an earlier call's scan passed.
        let from = self.sem.unassumed.min(self.goals.len());
        match self.goals[from..]
            .iter()
            .position(|g| env.iter().any(|a| a.def == g.def))
        {
            Some(at) => {
                self.sem.unassumed = from + at;
                self.ensure_aliases(node);
            }
            None => self.sem.unassumed = self.goals.len(),
        }
    }

    /// Whether the callee typed at `head` left a pending goal of a trait
    /// the body assumes (the semantic view's): the reference consults the
    /// where clause for it at the call ([`Body::inferred_inputs`]), and a
    /// signature the arguments then decide is interned at the call's end,
    /// before the goal's own types (`trait-binder-prebound-outer`:
    /// `g::<T,_>(x)` under `T: A<for<'x> fn(&'x (), &'a ())>`). The
    /// callee's goals end the list; each is looked up in the body's
    /// assumed traits.
    pub(super) fn assumed_callee_goal(&mut self, head: NodeId) -> bool {
        if !self.cx.semantics
            || self.def == NONE
            || self.goals.last().is_none_or(|g| g.node != head)
        {
            return false;
        }
        if self.sem.assumed_traits.is_none() {
            let mut traits: Vec<u32> = self.env().iter().map(|a| a.def).collect();
            traits.sort_unstable();
            traits.dedup();
            self.sem.assumed_traits = Some(traits);
        }
        let traits = self.sem.assumed_traits.as_deref().unwrap_or(&[]);
        !traits.is_empty()
            && self
                .goals
                .iter()
                .rev()
                .take_while(|g| g.node == head)
                .any(|g| traits.binary_search(&g.def).is_ok())
    }

    /// Whether known type `e` meets an inference variable of `result` (a
    /// region variable, or a type variable at a part naming a function
    /// lifetime) structurally.
    fn meets_inferred(&mut self, result: T, e: TyId) -> bool {
        let mut stack = vec![(result, e)];
        // Signatures nest at most PA4's nesting budget.
        let mut budget = 4096u32;
        while let Some((f, e)) = stack.pop() {
            budget = budget.saturating_sub(1);
            if budget == 0 {
                break;
            }
            let types = &self.cx.out.types;
            if let Some(f) = f.as_canon() {
                let mut pairs = Vec::new();
                region_pairs(types, e, f, &mut pairs);
                if pairs
                    .iter()
                    .any(|(u, r)| matches!(u.as_bound(), Some((0, _))) && r.as_var().is_some())
                {
                    return true;
                }
                continue;
            }
            match (self.view(f), self.cx.out.types.kind(e)) {
                (View::Var(_), _) => {
                    if super::declproof::escapes(&self.cx.out.types, e, 1) {
                        return true;
                    }
                }
                (
                    View::Reference(m, r, x),
                    TyKind::Reference {
                        mutable,
                        region,
                        referent,
                    },
                ) if m == mutable => {
                    if matches!(region.as_bound(), Some((0, _))) && r.as_var().is_some() {
                        return true;
                    }
                    stack.push((x, referent));
                }
                (View::Adt(a, fa), TyKind::Adt { def, args, targs }) if a == def => {
                    if let Some(fr) = self.inf.adt_args(f, &self.cx.out.types) {
                        let types = &self.cx.out.types;
                        let related =
                            types.list(args).iter().zip(types.list(fr)).any(|(&u, &r)| {
                                matches!(Region::from_raw(u).as_bound(), Some((0, _)))
                                    && Region::from_raw(r).as_var().is_some()
                            });
                        if related {
                            return true;
                        }
                    }
                    let types = &self.cx.out.types;
                    let items: Vec<TyId> = types.list(targs).to_vec();
                    for (at, e) in items
                        .into_iter()
                        .enumerate()
                        .take(self.inf.child_count(fa, types))
                    {
                        stack.push((self.inf.child(fa, &self.cx.out.types, at), e));
                    }
                }
                (View::Tuple(fa), TyKind::Tuple(items)) => {
                    let types = &self.cx.out.types;
                    let items: Vec<TyId> = types.list(items).to_vec();
                    if items.len() == self.inf.child_count(fa, types) {
                        for (at, e) in items.into_iter().enumerate() {
                            stack.push((self.inf.child(fa, &self.cx.out.types, at), e));
                        }
                    }
                }
                _ => {}
            }
        }
        false
    }

    /// A written type `t` of a use at `node` in the semantic view: under
    /// the universal aliases (created at `node`) when it names the
    /// function's lifetimes (a qualified path's `Self`,
    /// `qualification-reference-self`).
    pub(super) fn aliased_written(&mut self, node: NodeId, t: T) -> T {
        if !self.cx.semantics {
            return t;
        }
        let Some(ty) = t.as_canon() else {
            return t;
        };
        if !super::declproof::escapes(&self.cx.out.types, ty, 1) {
            return t;
        }
        self.ensure_aliases(node);
        if self.aliases.is_empty() {
            return t;
        }
        let aliases = std::mem::take(&mut self.aliases);
        let ty = self.cx.out.types.substitute(ty, &aliases);
        self.aliases = aliases;
        T::canon(ty)
    }

    /// Item `ty` of `def` in the semantic view with its early-bound
    /// lifetimes `regions` substituted into its signature, whose binder
    /// keeps the late-bound ones: the item over those regions alone
    /// ([`Body::early_use`] instantiates its type arguments).
    fn item_over(&mut self, def: u32, ty: TyId, regions: &[Region], last_first: bool) -> TyId {
        let early: Vec<bool> = self
            .cx
            .out
            .generics_of(def)
            .0
            .iter()
            .map(|p| p.early)
            .collect();
        if !early.contains(&true) {
            return ty;
        }
        let TyKind::FnItem { sig, .. } = self.cx.out.types.kind(ty) else {
            return ty;
        };
        let TyKind::Function {
            params,
            result,
            is_unsafe,
            c_abi,
            ..
        } = self.cx.out.types.kind(sig)
        else {
            return ty;
        };
        let mut given = regions.iter().copied();
        let mut subst: Vec<Region> = Vec::with_capacity(early.len());
        let mut late = 0;
        for &e in &early {
            if e {
                subst.push(given.next().unwrap_or(Region::STATIC));
            } else {
                subst.push(Region::bound(0, late));
                late += 1;
            }
        }
        let regions: Vec<u32> = self
            .cx
            .early_in_declaration_order(def, regions)
            .iter()
            .map(|r| r.raw())
            .collect();
        let types = &mut self.cx.out.types;
        let s = Subst {
            regions: Some(&subst),
            types: &[],
        };
        // A free function's inputs are interned last first, then its
        // result (`two-callers`: `&'8 u8` for `&'d u8` before `&'7 u8`
        // for `&'c u8`; `fn f<'c, 'd: 'c>(&'c u8) -> &'d u32` interns
        // `&'1 u8` before `&'2 u32`); a member's in order
        // (`qualified-existential-captures`).
        let mut items: Vec<TyId> = types.list(params).to_vec();
        match last_first {
            true => items.iter_mut().rev().for_each(|t| *t = types.subst(*t, s)),
            false => items.iter_mut().for_each(|t| *t = types.subst(*t, s)),
        }
        let result = types.subst(result, s);
        let sig = types.function_abi(late, &items, result, is_unsafe, c_abi);
        let args = types.intern_list(&regions);
        types.intern(TyKind::FnItem {
            def,
            sig,
            args,
            targs: List::EMPTY,
        })
    }

    /// The lifetime arguments of an early item `item` of `def` over all
    /// of `def`'s lifetimes (a late-bound one, which no predicate names,
    /// is `'static`); `None` for another item.
    pub(super) fn early_regions(&self, def: u32, item: TyId) -> Option<Vec<Region>> {
        let TyKind::FnItem { args, .. } = self.cx.out.types.kind(item) else {
            return None;
        };
        if args == List::EMPTY || args == self.cx.out.types.item_marker {
            return None;
        }
        let listed: Vec<Region> = self
            .cx
            .out
            .types
            .list(args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        let mut given = self.cx.early_in_binder_order(def, listed).into_iter();
        let params = self.cx.out.generics_of(def).0;
        Some(
            params
                .iter()
                .map(|p| {
                    if p.early {
                        given.next().unwrap_or(Region::STATIC)
                    } else {
                        Region::STATIC
                    }
                })
                .collect(),
        )
    }

    /// [`Body::early_regions`] of an associated constant `def` used at
    /// `node`: the lifetimes its use lists (`lookup-readiness/
    /// bounded-reference-owner`: its impl's `T: P<'a>` proves over `'1`).
    pub(super) fn const_early_regions(&self, node: NodeId, def: u32) -> Option<Vec<Region>> {
        let list = *self
            .cx
            .out
            .const_regions
            .get(&node_key(self.file, node.index()))?;
        let mut given = self
            .cx
            .out
            .types
            .list(list)
            .iter()
            .map(|&r| Region::from_raw(r));
        let params = self.cx.out.generics_of(def).0;
        Some(
            params
                .iter()
                .map(|p| {
                    if p.early {
                        given.next().unwrap_or(Region::STATIC)
                    } else {
                        Region::STATIC
                    }
                })
                .collect(),
        )
    }

    /// Early item `item` ([`Body::early_item`]) at type arguments `targs`.
    pub(super) fn early_use(&mut self, item: TyId, targs: &[T]) -> T {
        let TyKind::FnItem { def, sig, args, .. } = self.cx.out.types.kind(item) else {
            // An associated constant's declared type over its owner's
            // arguments (PA20 `Self`, `Self::Out`).
            return self.inf.instantiate(&mut self.cx.out.types, item, targs);
        };
        // A declared item's marker is no argument list.
        let args = if args == self.cx.out.types.item_marker {
            List::EMPTY
        } else {
            args
        };
        // A signature naming projections is interned whole once they
        // normalize, its aggregates too (`fn mk<'a, T: A<'a>>(x: T::Out)
        // -> W<'a, T>` called as `mk::<u8>(&0)`: the argument's `&'2 u8`,
        // the input's `&'1 u8`, then `W<'1, u8>`).
        self.inf.lazy_aggregates = self.cx.semantics && self.cx.out.types.has_projections(sig);
        self.inf.quiet_result = self.cx.semantics && self.maps_result(def, sig);
        let declared = sig;
        let sig = self.inf.instantiate(&mut self.cx.out.types, sig, targs);
        self.inf.lazy_aggregates = false;
        self.applied_result(def, declared, targs);
        // The item is interned once its type resolves, after the goals
        // its use commits (`qualification-reference-self`,
        // `impl-selection-conditional-outlives`).
        self.inf.fn_item(def, sig, args, targs)
    }

    /// Whether trait member `def`'s signature `sig` has a projection with
    /// lifetime arguments as its whole result, none its binder's
    /// ([`Body::projection_mapped`]).
    fn maps_result(&self, def: u32, sig: TyId) -> bool {
        let types = &self.cx.out.types;
        let TyKind::Function { result, .. } = types.kind(sig) else {
            return false;
        };
        let TyKind::Projection { args, .. } = types.kind(result) else {
            return false;
        };
        let bound = |&r: &u32| Region::from_raw(r).as_bound().is_some();
        let args = types.list(args);
        !args.is_empty()
            && !args.iter().any(bound)
            && self.cx.out.traits.member_of.contains_key(&def)
    }

    /// Interns trait member `def`'s signature `sig` as the semantic view
    /// lists it at a path giving it closed trait arguments, where they
    /// change nothing but a result that is a projection over them (`P::a`
    /// of `fn a(x: u8) -> Self::K` lists `fn(u8) -> <P as C>::K`; a
    /// changed input, a type around the projection, a lifetime of the
    /// application or an assumed value leaves it unlisted).
    fn applied_result(&mut self, def: u32, sig: TyId, targs: &[T]) {
        if !self.cx.semantics || !self.cx.out.traits.member_of.contains_key(&def) {
            return;
        }
        let types = &self.cx.out.types;
        let TyKind::Function {
            binders: 0,
            is_unsafe,
            c_abi,
            params,
            result,
        } = types.kind(sig)
        else {
            return;
        };
        let TyKind::Projection {
            def: member,
            args: List::EMPTY,
            targs: over,
            ..
        } = types.kind(result)
        else {
            return;
        };
        let over = types.list(over).to_vec();
        if over.iter().any(|&t| types.has_projections(t))
            || types.list(params).iter().any(|&t| types.has_params(t))
        {
            return;
        }
        let count = self.cx.trait_param_count(def);
        let Some(args) = (targs.iter().take(count))
            .map(|t| t.as_canon())
            .collect::<Option<Vec<TyId>>>()
        else {
            return;
        };
        if args.iter().any(|&t| types.has_regions(t)) {
            return;
        }
        let env = self.env();
        let types = &mut self.cx.out.types;
        let applied = Subst {
            regions: None,
            types: &args,
        };
        let over: Vec<TyId> = over.iter().map(|&t| types.subst(t, applied)).collect();
        if (env.iter()).any(|a| a.def == member && types.list(a.targs).starts_with(&over)) {
            return;
        }
        let result = types.subst(result, applied);
        types.intern(TyKind::Function {
            binders: 0,
            is_unsafe,
            c_abi,
            params,
            result,
        });
    }

    /// Records the semantic view's equalities of a goal with lifetime
    /// arguments `regions` that assumption `at` proves: goal first, where
    /// they differ under the universal aliases.
    pub(super) fn assumption_regions(&mut self, regions: List, targs: &[T], at: usize) {
        if self.aliases.is_empty() {
            return;
        }
        let env = self.aliased_env();
        let mut pairs: Vec<(Region, Region)> = Vec::new();
        for (&g, &a) in targs.iter().zip(&env[at].1) {
            if let Some(g) = self.resolve(g) {
                region_pairs(&self.cx.out.types, g, a, &mut pairs);
            }
        }
        let goal = self
            .cx
            .out
            .types
            .list(regions)
            .iter()
            .map(|&r| Region::from_raw(r));
        pairs.extend(goal.zip(env[at].2.iter().copied()));
        let body = (self.file, self.root.index());
        for (g, a) in pairs {
            // A value's goal keeps the body's own lifetimes
            // ([`Body::finish_wf`]).
            let g = match self.sem.value_wf {
                true => g,
                false => alias(&self.aliases, g),
            };
            let own = g.as_bound().is_some() && !self.sem.value_wf;
            if g != a && !own && a.as_bound().is_none() {
                if let Some(proof) = &mut self.sem.proofs.goal {
                    proof.relate((g, a));
                    continue;
                }
                self.push_region(super::RegionRecord::Equal {
                    body,
                    left: g.raw(),
                    right: a.raw(),
                });
            }
        }
    }

    /// The selection key of goal `targs` of `trait_def` that
    /// `assumption` decides when the header of its subject's trait
    /// elaborated it (`trait A<'a> where Self::Out: Need`): the reference
    /// tries the impls first, interning the goal's region-erased types
    /// (PA20 loop 102 `l102/q/q2`, `r5`: `<T as A<'static>>::Out`; a
    /// written `where T::Out: Need` interns none, `r4`).
    pub(super) fn elaborated_selection(
        &mut self,
        trait_def: u32,
        targs: &[T],
        assumption: TraitRef,
    ) {
        let Some(&s) = self.cx.out.types.list(assumption.targs).first() else {
            return;
        };
        let TyKind::Projection {
            owner,
            targs: inner,
            ..
        } = self.cx.out.types.kind(s)
        else {
            return;
        };
        self.item_bound_equalities(s, assumption);
        if self.cx.trait_lifetimes(owner) == 0 {
            return;
        }
        // The trait's own `Self` (a default member's body) has the
        // where-clause as written (`captured-result-default`).
        let own = self
            .cx
            .out
            .traits
            .of_def
            .get(&owner)
            .map(|&t| self.cx.out.traits.decls[t as usize].self_term);
        if own.is_some_and(|term| self.cx.out.types.list(inner).first() == Some(&term)) {
            return;
        }
        let wheres = self.cx.assoc_wheres(owner);
        if !wheres
            .iter()
            .any(|&(_, _, b)| matches!(b, Bound::Trait(t) if t.def == trait_def))
        {
            return;
        }
        for &t in targs {
            if let Some(g) = self.complete(t) {
                self.cx.out.types.erase_regions(g);
            }
        }
    }

    /// The semantic view of committing goal `targs` (trait lifetime
    /// arguments `goal_regions`) to impl `imp` under its type arguments
    /// `vars`, at `node`: the goal's region-erased types (the selection's
    /// key), a fresh `inference` region per impl lifetime, the goal's
    /// regions equal to the impl header's (goal first) and the impl's
    /// outlives predicates under them. Returns the impl's regions. A
    /// `quantified` commit (its selection declared the impl's header)
    /// takes `quantified-proof` regions and relates none.
    pub(super) fn impl_commit(
        &mut self,
        node: NodeId,
        imp: u32,
        targs: &[T],
        goal_regions: Option<List>,
        vars: &[T],
        quantified: bool,
    ) -> Vec<Region> {
        let (self_def, tref) = {
            let i = &self.cx.out.traits.impls[imp as usize];
            (i.self_def, i.tref)
        };
        let count = self.cx.impl_lifetime_count(self_def);
        self.deref_key(tref.def, targs);
        let opened = match quantified {
            true => None,
            false => self.open_header(node, (tref.targs, count), targs),
        };
        let mut goal = self.commit_goal_types(node, tref.def, targs);
        self.goal_keys(imp, targs, &goal);
        let subject = goal.first().copied().flatten();
        let mut goal_regions: Option<Vec<Region>> = goal_regions.map(|l| {
            self.cx
                .out
                .types
                .list(l)
                .iter()
                .map(|&r| Region::from_raw(r))
                .collect()
        });
        // A quantified goal's own regions are its proof's openings.
        if let (Some(g), Some(rs)) = (&self.sem.proofs.goal, goal_regions.as_mut()) {
            rs.iter_mut().for_each(|r| *r = g.open(*r, 0));
        }
        if count > 0 && !quantified {
            self.alias_goal(&mut goal, &mut goal_regions);
        }
        let origin = if quantified || self.sem.proofs.goal.is_some() {
            "quantified-proof"
        } else {
            "inference"
        };
        let regions: Vec<Region> = opened.unwrap_or_else(|| {
            (0..count)
                .map(|_| self.fresh_region(node, origin))
                .collect()
        });
        let items: Vec<TyId> = self.cx.out.types.list(tref.targs).to_vec();
        let mut pairs: Vec<(Region, Region)> = Vec::new();
        // Inferred arguments the header's parameters stand for, when all
        // are known types ([`region_pairs_under`]).
        let canon = self.known_args(vars);
        // The selection's other candidates' headers under them ([`Body::probe_headers`]).
        if let Some(known) = (count > 0)
            .then(|| goal.iter().copied().collect::<Option<Vec<TyId>>>())
            .flatten()
        {
            self.probe_headers(
                node,
                (tref.def, &known),
                &mut regions.clone(),
                None,
                (imp, 0),
            );
        }
        for (t, g) in items.into_iter().zip(goal) {
            let s = Subst {
                regions: Some(&regions),
                types: &[],
            };
            let t = self.cx.out.types.subst_in_order(t, s);
            if let (Some(g), Some(args)) = (g, canon.as_deref())
                && !self.cx.out.types.has_projections(t)
            {
                region_pairs_under(&self.cx.out.types, g, t, args, &mut pairs);
                continue;
            }
            let inst = self.inf.instantiate(&mut self.cx.out.types, t, vars);
            if let (Some(g), Some(i)) = (g, self.complete(inst)) {
                region_pairs(&self.cx.out.types, g, i, &mut pairs);
            }
        }
        if let Some(given) = goal_regions {
            pairs.extend(
                given
                    .into_iter()
                    .zip(self.cx.instantiate_regions(tref.args, Some(&regions))),
            );
        }
        self.recursion_key((self_def, tref.def), subject);
        let body = (self.file, self.root.index());
        for (g, i) in pairs {
            if !quantified && g != i && i.as_bound().is_none() {
                if let Some(proof) = &mut self.sem.proofs.goal {
                    proof.relate((g, i));
                    continue;
                }
                self.push_region(super::RegionRecord::Equal {
                    body,
                    left: g.raw(),
                    right: i.raw(),
                });
            }
        }
        self.impl_outlives(node, self_def, &regions, vars);
        self.requirement_keys(self_def, &regions, vars);
        regions
    }

    /// A committed goal's types `goal` and lifetime arguments `regions`
    /// naming the function's own lifetimes, under the universal aliases
    /// (created at `node` when the body has none; their equalities follow
    /// the body's rows): the reference relates the aliased goal to the
    /// impl's header (`field-normalization/lifetime-only`: `let w =
    /// W::<'a, 'b> { .. }` proves `&'b u8: A<'a>` at `w` as `&'14 u8:
    /// A<'13>`, `14 = 16`, `13 = 15`, then `13 = 'a`, `14 = 'b`).
    fn alias_goal(&mut self, goal: &mut [Option<TyId>], regions: &mut Option<Vec<Region>>) {
        if self.aliases.is_empty() || self.sem.value_wf {
            return;
        }
        let aliases = std::mem::take(&mut self.aliases);
        for g in goal.iter_mut().flatten() {
            *g = self.cx.out.types.substitute(*g, &aliases);
        }
        if let Some(rs) = regions {
            for r in rs.iter_mut() {
                *r = alias(&aliases, *r);
            }
        }
        self.aliases = aliases;
    }

    /// The outlives predicates of impl `self_def` under its lifetimes'
    /// `regions` and type arguments `vars`, required at `node`: region
    /// ones recorded, type ones resolved as the body ends.
    pub(super) fn impl_outlives(
        &mut self,
        node: NodeId,
        self_def: u32,
        regions: &[Region],
        vars: &[T],
    ) {
        let body = (self.file, self.root.index());
        let region = |r: Region| match r.as_bound() {
            Some((0, k)) => regions.get(k as usize).copied().unwrap_or(Region::STATIC),
            _ => r,
        };
        for p in self.cx.owner_outlives(self_def) {
            match p.subject {
                super::Subject::Region(r) if self.sem.proofs.goal.is_some() => {
                    let pair = (region(r), region(p.bound));
                    self.sem
                        .proofs
                        .goal
                        .as_mut()
                        .expect("a goal proof")
                        .outlives
                        .push(pair);
                }
                super::Subject::Region(r) => {
                    self.push_region(super::RegionRecord::RegionOutlives {
                        body,
                        source: (self.file, node.index()),
                        longer: region(r).raw(),
                        shorter: region(p.bound).raw(),
                    })
                }
                super::Subject::Type(t) => {
                    let s = Subst {
                        regions: Some(regions),
                        types: &[],
                    };
                    let t = self.cx.out.types.subst(t, s);
                    let t = self.inf.instantiate(&mut self.cx.out.types, t, vars);
                    self.sem.outlives.push((node, t, region(p.bound)));
                }
            }
        }
    }

    /// Records the type outlives predicates of function or associated
    /// constant `def` used at `node` with type arguments `targs` (and the
    /// early item's lifetime arguments `regions`), resolved as the body
    /// ends.
    pub(super) fn use_outlives(
        &mut self,
        node: NodeId,
        def: u32,
        targs: &[T],
        regions: Option<&[Region]>,
    ) {
        for p in self.cx.use_outlives_of(def) {
            let super::Subject::Type(subject) = p.subject else {
                continue;
            };
            let shorter = match (p.bound.as_bound(), regions) {
                (Some((0, k)), Some(rs)) => rs.get(k as usize).copied().unwrap_or(Region::STATIC),
                (Some(_), _) => continue,
                _ => p.bound,
            };
            let t = self.inf.instantiate(&mut self.cx.out.types, subject, targs);
            self.sem.use_outlives.push((node, t, shorter));
        }
    }

    /// The lifetimes written on a value path's last segment as regions of
    /// the body ([`Body::written_regions`]).
    pub(super) fn written_lifetimes(&mut self, node: NodeId) -> Vec<Region> {
        let written = self.cx.path_args(self.file, node);
        self.written_regions(node, &written, "item-argument")
    }

    /// The written lifetimes of value path `node` as the body's own
    /// lifetimes (or `'static`) themselves, when `count` are written and
    /// each names one: a lifetime-only struct expression's closed
    /// instance, which creates no universal aliases (PA20
    /// `field-normalization/lifetime-only`: `W::<'a, 'b> { .. }` is
    /// `W<'a, 'b>`; `loop118/b7`, `b8`). A written `'_` or another
    /// item's lifetime is not closed (`b4`).
    pub(super) fn closed_lifetimes(&mut self, node: NodeId, count: usize) -> Option<Vec<Region>> {
        let written = self.cx.path_args(self.file, node);
        let text = &self.cx.k.files[self.file as usize].text;
        let ast = self.ast;
        let names: Vec<NodeId> = written
            .iter()
            .copied()
            .take_while(|&n| {
                matches!(ast.node(n).kind, Kind::Name)
                    && text[ast.node(n).span.range()].starts_with('\'')
            })
            .collect();
        if names.len() != count {
            return None;
        }
        let own = self.cx.out.generics_of(self.def).0;
        let mut out = Vec::with_capacity(count);
        for n in names {
            let r = match &text[ast.node(n).span.range()] {
                "'static" => Region::STATIC,
                "'_" => return None,
                _ => {
                    let def = self.cx.reference(self.file, n, Ns::Lifetime)?;
                    Region::bound(0, own.iter().position(|p| p.def == def)? as u32)
                }
            };
            out.push(r);
        }
        Some(out)
    }

    /// The leading lifetimes of written arguments `args` of a use at
    /// `node` as regions of the body: its own lifetime parameters under
    /// the universal aliases (created at the first that names one), else
    /// fresh regions of `origin` (a written `'_` at itself,
    /// `shorthand/captured-lifetime`).
    fn written_regions(
        &mut self,
        node: NodeId,
        args: &[NodeId],
        origin: &'static str,
    ) -> Vec<Region> {
        let file = self.file;
        let ast = self.ast;
        let text = &self.cx.k.files[file as usize].text;
        let names: Vec<NodeId> = args
            .iter()
            .copied()
            .take_while(|&n| {
                matches!(ast.node(n).kind, Kind::Name)
                    && text[ast.node(n).span.range()].starts_with('\'')
            })
            .collect();
        let mut out = Vec::with_capacity(names.len());
        for n in names {
            let text = &self.cx.k.files[file as usize].text;
            let r = match &text[ast.node(n).span.range()] {
                "'static" => Region::STATIC,
                "'_" => self.fresh_region(n, origin),
                _ => {
                    let def = self.cx.reference(file, n, Ns::Lifetime);
                    let own = def.and_then(|d| {
                        self.cx
                            .out
                            .generics_of(self.def)
                            .0
                            .iter()
                            .position(|p| p.def == d)
                    });
                    match own {
                        Some(k) => {
                            self.ensure_aliases(n);
                            alias(&self.aliases, Region::bound(0, k as u32))
                        }
                        None => self.fresh_region(node, origin),
                    }
                }
            };
            out.push(r);
        }
        out
    }

    /// Interns the deferred probe steps and adjusted receiver of the
    /// inherent pick at call `node`, as its callee is about to be.
    pub(super) fn intern_deferred_pick(&mut self, node: u32) -> Option<LateCall> {
        let d = self.sem.deferred_picks.remove(&node)?;
        // One literals left open lists no probe step.
        if d.late.is_some_and(|late| late.open) {
            return d.late;
        }
        let first = self.cx.out.types.len() as u32;
        self.list_pick_steps(d.probes, d.adjusted);
        if let Some(fresh) = d.fresh {
            let _ = self.complete(fresh);
        }
        self.note_view_only(first);
        d.late
    }

    /// The semantic view's deferred cast checks: a function item cast to
    /// a function pointer whose signature binds regions records its
    /// `function-pointer` coercion (the item interned then).
    pub(super) fn check_casts(&mut self) {
        for (node, item, sig) in std::mem::take(&mut self.sem.casts) {
            let Some(sig) = self.resolve(sig) else {
                continue;
            };
            if !matches!(
                self.cx.out.types.kind(sig),
                TyKind::Function { binders: 1.., .. }
            ) {
                continue;
            }
            let Some(actual) = self.resolve(item) else {
                continue;
            };
            self.push_region(super::RegionRecord::Coercion {
                body: (self.file, self.root.index()),
                source: (self.file, node.index()),
                actual,
                expected: sig,
                kind: "function-pointer",
            });
        }
    }

    /// Interns a lexical pick's deferred probe steps, callee and late
    /// types at call `node`.
    pub(super) fn intern_lexical_pick(&mut self, node: u32) -> TResult<()> {
        let instances = self.type_instances(node)?;
        let Some(late) = self.intern_deferred_pick(node) else {
            return Ok(());
        };
        if let Some(item) = self.resolve(late.callee) {
            self.list_use_equalities(item);
        }
        self.intern_late_call(late);
        self.second_type_instances(instances);
        Ok(())
    }

    /// Interns a lexical pick's late types after its callee.
    pub(super) fn intern_late_call(&mut self, late: LateCall) {
        let _ = self.resolve(late.receiver);
        let _ = self.resolve(late.signature);
        self.intern_late_receiver(&late);
    }

    /// Interns a lexical pick's formal receiver, then the borrow that
    /// meets it, into their record.
    pub(super) fn intern_late_receiver(&mut self, late: &LateCall) {
        let receiver = self.resolve(late.receiver);
        let borrowed = late.borrowed.and_then(|b| self.resolve(b));
        if let Some(u) = late.unsized_borrow {
            let _ = self.resolve(u);
        }
        if let (Some(at), Some(actual), Some(expected)) = (late.record, borrowed, receiver) {
            self.set_coercion_types(at, actual, expected);
        }
    }

    /// Completes the body's method calls, paths and implementation uses
    /// once its inference ends.
    pub(super) fn finish_semantics(&mut self) -> TResult<()> {
        self.opaque_reinstances();
        self.list_eager_args();
        // A body whose goals never needed its aliased assumptions interns
        // its own predicates under the aliases, not their applications'
        // result contracts (`canonical-queries/result-equality`: no `<T
        // as A<'1>>::Out` for `T: A<'a>`'s `Out: A<'a, Out = u8>`).
        if !self.aliases.is_empty() && self.aliased_env.is_none() {
            let direct = self.cx.direct_assumptions(self.def).len();
            // A quantified one has its instance row ([`Body::quantified_instances`]).
            let env: Vec<TraitRef> = self
                .env()
                .iter()
                .take(direct)
                .filter(|r| !super::quantified::ref_has_local(&self.cx.out.types, r))
                .copied()
                .collect();
            for r in env.iter() {
                let mut items: Vec<TyId> = self.cx.out.types.list(r.targs).to_vec();
                // An equality's projection, then its value (`loop103/e1`:
                // `<T as A<'1>>::Out`, then `&'1 u8`).
                if self.cx.out.traits.is_equality(r.def)
                    && let Some(value) = items.pop()
                {
                    let owner = self.cx.assoc_of_trait(r.def);
                    let targs = self.cx.out.types.intern_list(&items);
                    let projection = self.cx.out.types.intern(TyKind::Projection {
                        def: r.def,
                        owner,
                        args: r.args,
                        targs,
                    });
                    items = vec![projection, value];
                }
                for t in items {
                    self.cx.out.types.substitute(t, &self.aliases);
                }
            }
        }
        self.copy_rows();
        self.finish_hits();
        self.alias_rows();
        self.clause_rows();
        let file = self.file;
        let next = self.cx.next_region;
        self.cx
            .body_regions
            .insert(node_key(file, self.root.index()), next);
        for ty in std::mem::take(&mut self.sem.fields) {
            self.intern_fields(ty);
        }

        let pending = std::mem::take(&mut self.sem);
        for c in pending.calls {
            let callable = self.resolve(c.callee).unwrap_or(NONE);
            let receiver = self.resolve(c.receiver).unwrap_or(NONE);
            let borrow = c.borrowed.map_or(NONE, |b| self.resolve(b).unwrap_or(NONE));
            if let Some(at) = c.borrow_record {
                self.set_coercion_actual(at, borrow);
            }
            self.receiver_tail(borrow);
            self.cx.out.semantic.calls.push(Call {
                source: (file, c.node.index()),
                method: c.method,
                callable,
                derefs: c.derefs as u32,
                borrow,
                receiver,
                origin: c.origin,
            });
        }
        self.cx.out.semantic.paths.extend(pending.paths);
        for (node, t, shorter) in pending.outlives.into_iter().chain(pending.use_outlives) {
            let ty = self.resolve(t).unwrap_or(NONE);
            self.push_region(super::RegionRecord::TypeOutlives {
                body: (file, self.root.index()),
                source: (file, node.index()),
                ty,
                shorter: shorter.raw(),
            });
        }
        let uses = pending.uses.into_iter().chain(pending.pick_uses);
        for (node, owner, vars, regions) in uses {
            let targs: Vec<TyId> = vars
                .iter()
                .map(|&v| self.resolve(v).unwrap_or(NONE))
                .collect();
            let types = &mut self.cx.out.types;
            let raws: Vec<u32> = regions.iter().map(|r| r.raw()).collect();
            let args = types.intern_list(&raws);
            let targs = types.intern_list(&targs);
            self.cx.out.semantic.impl_uses.push(ImplUse {
                source: (file, node.index()),
                owner,
                args,
                targs,
            });
        }
        Ok(())
    }
}

/// An assumption under a body's universal aliases: its trait, type
/// arguments and lifetime arguments.
pub type Aliased = (u32, Vec<TyId>, Vec<Region>);

/// An aggregate use: its definition, type arguments and lifetime
/// arguments.
pub type Use = (u32, Vec<TyId>, Vec<Region>);

/// A declared trait goal: its trait, type arguments and lifetime
/// arguments over the owner's parameters.
pub type Requirement = (u32, Vec<TyId>, Vec<Region>);

/// A declaration's semantic goals ([`Body::declaration_goals`]): its
/// field types, default obligations and requirements.
pub type DeclarationGoals<'g> = (&'g [TyId], &'g [(u32, Vec<TyId>)], &'g [Requirement]);

/// `r` under universal `aliases` (a lifetime parameter of the body's
/// binder becomes its alias).
/// Whether `t` names a region variable (a body region).
pub(super) fn has_region_vars(types: &super::ty::Types, t: TyId) -> bool {
    let mut regions = Vec::new();
    regions_of(types, t, &mut regions);
    regions.iter().any(|r| r.as_var().is_some())
}

pub(super) fn alias(aliases: &[Region], r: Region) -> Region {
    match r.as_bound() {
        Some((0, k)) => aliases.get(k as usize).copied().unwrap_or(r),
        _ => r,
    }
}

/// The `(goal, assumption)` lifetimes of the first assumption in `env`
/// meeting goal `trait_def` over `goal` (and lifetime arguments
/// `regions`) up to lifetimes, where they differ; none when one meets it
/// exactly; `None` when no assumption meets it.
pub(super) fn assumption_equalities(
    types: &super::ty::Types,
    env: &[Aliased],
    trait_def: u32,
    goal: &[TyId],
    regions: &[Region],
) -> Option<Vec<(Region, Region)>> {
    let mut first: Option<Vec<(Region, Region)>> = None;
    for (_, items, args) in env.iter().filter(|a| a.0 == trait_def) {
        if items.len() != goal.len() {
            continue;
        }
        let mut found: Vec<(Region, Region)> = Vec::new();
        if !goal
            .iter()
            .zip(items)
            .all(|(&g, &t)| region_pairs(types, g, t, &mut found))
        {
            continue;
        }
        found.extend(regions.iter().copied().zip(args.iter().copied()));
        found.retain(|&(g, a)| g != a && g.as_bound().is_none() && a.as_bound().is_none());
        if found.is_empty() {
            return Some(found);
        }
        if first.is_none() {
            first = Some(found);
        }
    }
    first
}

/// The aggregate uses `ty` names, outer first, with the function binders
/// enclosing each.
fn signature_uses(types: &super::ty::Types, ty: TyId) -> Vec<(u32, Vec<TyId>, Vec<Region>, u32)> {
    let mut uses = Vec::new();
    let mut stack = vec![(ty, 0u32)];
    while let Some((t, depth)) = stack.pop() {
        match types.kind(t) {
            TyKind::Adt { def, args, targs } => {
                let items: Vec<TyId> = types.list(targs).to_vec();
                let regions: Vec<Region> = types
                    .list(args)
                    .iter()
                    .map(|&r| Region::from_raw(r))
                    .collect();
                stack.extend(items.iter().rev().map(|&t| (t, depth)));
                uses.push((def, items, regions, depth));
            }
            TyKind::Reference { referent: e, .. }
            | TyKind::Pointer { pointee: e, .. }
            | TyKind::Slice(e) => {
                stack.push((e, depth));
            }
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => stack.push((elem, depth)),
            TyKind::Tuple(items) => {
                stack.extend(types.list(items).iter().rev().map(|&t| (t, depth)))
            }
            TyKind::Function { params, result, .. } => {
                stack.push((result, depth + 1));
                stack.extend(types.list(params).iter().rev().map(|&t| (t, depth + 1)));
            }
            _ => {}
        }
    }
    uses
}

/// Whether `a` and `b` are the same type but for regions, appending
/// their region pairs in order.
pub(super) fn region_pairs(
    types: &super::ty::Types,
    a: TyId,
    b: TyId,
    out: &mut Vec<(Region, Region)>,
) -> bool {
    region_pairs_under(types, a, b, &[], out)
}

/// [`region_pairs`] with `b`'s type parameters standing for `args`, `b`
/// never instantiated ([`Body::impl_commit`]: the reference interns no
/// impl header under its inferred arguments; `w: W<&'a [u8; 0]>` against
/// `impl<'x, T> B for &'x T` interns `&'2 T`, not `&'2 [u8; 0]`).
pub(super) fn region_pairs_under(
    types: &super::ty::Types,
    a: TyId,
    b: TyId,
    args: &[TyId],
    out: &mut Vec<(Region, Region)>,
) -> bool {
    let mut stack = vec![(a, b)];
    let pairs = |x: List, y: List| {
        types
            .list(x)
            .iter()
            .zip(types.list(y))
            .rev()
            .map(|(&p, &q)| (p, q))
    };
    while let Some((a, b)) = stack.pop() {
        // An argument's own parameters are the body's, walked as written.
        if let TyKind::Param { index, .. } = types.kind(b)
            && let Some(&arg) = args.get(index as usize)
        {
            if !region_pairs(types, a, arg, out) {
                return false;
            }
            continue;
        }
        if a == b {
            continue;
        }
        match (types.kind(a), types.kind(b)) {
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
            ) if m == n => {
                out.push((r, s));
                stack.push((x, y));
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
                for (&p, &q) in types.list(r).iter().zip(types.list(s)) {
                    out.push((Region::from_raw(p), Region::from_raw(q)));
                }
                stack.extend(pairs(x, y));
            }
            (TyKind::Tuple(x), TyKind::Tuple(y)) if types.list(x).len() == types.list(y).len() => {
                stack.extend(pairs(x, y));
            }
            (
                TyKind::Function {
                    binders: c,
                    is_unsafe: u,
                    c_abi: a,
                    params: x,
                    result: r,
                },
                TyKind::Function {
                    binders: d,
                    is_unsafe: v,
                    c_abi: b,
                    params: y,
                    result: s,
                },
            ) if c == d && u == v && a == b && types.list(x).len() == types.list(y).len() => {
                stack.push((r, s));
                stack.extend(pairs(x, y));
            }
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
                stack.push((x, y));
            }
            (TyKind::Slice(x), TyKind::Slice(y)) => stack.push((x, y)),
            // A header part the walk does not enter (`[T; N]`) is the
            // goal's, as selection unified them.
            _ if !args.is_empty() && types.has_params(b) => {}
            _ => return false,
        }
    }
    true
}

/// The distinct rigid projections in `ty` (over a parameter `Self`),
/// left to right, each with the function-pointer binders around it and
/// its distinct regions other than `'static` (its `Self`'s, then its
/// trait's lifetimes, then its other arguments').
fn signature_projections(
    types: &super::ty::Types,
    ty: TyId,
    all: bool,
) -> Vec<(u32, Vec<Region>, TyId, Vec<u32>)> {
    let mut out: Vec<(u32, Vec<Region>, TyId, Vec<u32>)> = Vec::new();
    let mut seen: Vec<(TyId, u32)> = Vec::new();
    let mut stack = vec![(ty, 0u32)];
    // The binder counts of the function pointers around the walk.
    let mut scopes: Vec<(u32, u32)> = Vec::new();
    while let Some((t, depth)) = stack.pop() {
        scopes.retain(|&(d, _)| d <= depth);
        match types.kind(t) {
            TyKind::Projection { args, targs, .. } => {
                let items = types.list(targs);
                if seen.contains(&(t, depth))
                    || !items.first().is_some_and(|&s| types.has_params(s))
                {
                    continue;
                }
                seen.push((t, depth));
                let mut regions: Vec<Region> = Vec::new();
                let add = |r: Region, regions: &mut Vec<Region>| {
                    if r != Region::STATIC && !regions.contains(&r) {
                        regions.push(r);
                    }
                };
                type_regions(types, items[0], &mut |r| add(r, &mut regions));
                for &raw in types.list(args) {
                    add(Region::from_raw(raw), &mut regions);
                }
                for &item in &items[1..] {
                    type_regions(types, item, &mut |r| add(r, &mut regions));
                }
                if !regions.is_empty() || all {
                    let binders: Vec<u32> = scopes.iter().map(|s| s.1).collect();
                    out.push((depth, regions, t, binders));
                }
            }
            TyKind::Function {
                params,
                result,
                binders,
                ..
            } => {
                scopes.push((depth + 1, u32::from(binders)));
                stack.push((result, depth + 1));
                stack.extend(types.list(params).iter().rev().map(|&p| (p, depth + 1)));
            }
            TyKind::Reference { referent: e, .. }
            | TyKind::Pointer { pointee: e, .. }
            | TyKind::Slice(e) => stack.push((e, depth)),
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => stack.push((elem, depth)),
            TyKind::Tuple(items) | TyKind::Adt { targs: items, .. } => {
                stack.extend(types.list(items).iter().rev().map(|&p| (p, depth)));
            }
            _ => {}
        }
    }
    out
}

/// Pushes the regions `ty` names onto `out`, in [`type_regions`] order.
/// Whether `ty` names a region bound outside it (a bound region deeper
/// than the function binders enclosing it there), projections included.
pub(super) fn names_outer(types: &super::ty::Types, ty: TyId) -> bool {
    let mut stack = vec![(ty, 0u32)];
    while let Some((t, depth)) = stack.pop() {
        if !types.has_regions(t) {
            continue;
        }
        let outer = |r: Region| r.as_bound().is_some_and(|(d, _)| d >= depth);
        match types.kind(t) {
            TyKind::Reference {
                region, referent, ..
            } => {
                if outer(region) {
                    return true;
                }
                stack.push((referent, depth));
            }
            TyKind::Adt { args, targs, .. } | TyKind::Projection { args, targs, .. } => {
                if types
                    .list(args)
                    .iter()
                    .any(|&raw| outer(Region::from_raw(raw)))
                {
                    return true;
                }
                stack.extend(types.list(targs).iter().map(|&t| (t, depth)));
            }
            TyKind::Pointer { pointee: e, .. } | TyKind::Slice(e) => stack.push((e, depth)),
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => stack.push((elem, depth)),
            TyKind::Tuple(items) => stack.extend(types.list(items).iter().map(|&t| (t, depth))),
            TyKind::Function { params, result, .. } => {
                stack.push((result, depth + 1));
                stack.extend(types.list(params).iter().map(|&t| (t, depth + 1)));
            }
            _ => {}
        }
    }
    false
}

pub(super) fn regions_of(types: &super::ty::Types, ty: TyId, out: &mut Vec<Region>) {
    type_regions(types, ty, &mut |r| out.push(r));
}

fn type_regions(types: &super::ty::Types, ty: TyId, f: &mut impl FnMut(Region)) {
    let mut stack = vec![ty];
    while let Some(t) = stack.pop() {
        match types.kind(t) {
            TyKind::Reference {
                region, referent, ..
            } => {
                f(region);
                stack.push(referent);
            }
            TyKind::Adt { args, targs, .. }
            | TyKind::Projection { args, targs, .. }
            | TyKind::Opaque { args, targs, .. } => {
                for &raw in types.list(args) {
                    f(Region::from_raw(raw));
                }
                stack.extend(types.list(targs).iter().rev().copied());
            }
            TyKind::Pointer { pointee: e, .. } | TyKind::Slice(e) => stack.push(e),
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => stack.push(elem),
            TyKind::Tuple(items) => stack.extend(types.list(items).iter().rev().copied()),
            TyKind::Function { params, result, .. } => {
                stack.push(result);
                stack.extend(types.list(params).iter().rev().copied());
            }
            _ => {}
        }
    }
}

/// The distinct projections over type parameters in `ty`, through
/// references, pointers, slices, arrays, tuples and aggregate arguments,
/// in preorder ([`Body::projection_rows_in`]'s walk).
fn rigid_projections(types: &super::ty::Types, ty: TyId) -> Vec<TyId> {
    let mut found: Vec<TyId> = Vec::new();
    if !types.has_projections(ty) {
        return found;
    }
    let mut stack = vec![ty];
    while let Some(t) = stack.pop() {
        match types.kind(t) {
            TyKind::Projection { .. } if types.has_params(t) => {
                if !found.contains(&t) {
                    found.push(t);
                }
            }
            TyKind::Reference { referent: e, .. }
            | TyKind::Pointer { pointee: e, .. }
            | TyKind::Slice(e) => stack.push(e),
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => stack.push(elem),
            TyKind::Tuple(items) | TyKind::Adt { targs: items, .. } => {
                stack.extend(types.list(items).iter().rev().copied())
            }
            _ => {}
        }
    }
    found
}
