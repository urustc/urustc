//! Body checking: expressions, statements and local bindings.
//!
//! Checking is bidirectional. An expectation flows into an expression;
//! the expression's own type is recorded on its node; a coercion site
//! then coerces that type to the site's target and records the
//! adjustment on the coerced node (never-to-any, function-item
//! reification, reborrow). Unification is separate from coercion.
//! Definite control transfer is a transient flag (`div`) that the
//! checker threads through evaluation order: it decides a block's
//! type when the block has no tail, and never enlarges node facts.
//!
//! Each body keeps its facts with inference types until it completes;
//! then numeric defaults and never fallback apply, and every fact is
//! resolved to canonical types, materializing literal bits and the
//! checks that need final types.

use super::control::Frame;
use super::elab::NO_DEFINITION;
use super::features::Feature;
use super::infer::{Infer, Mismatch, T, VarKind, View};
use super::leftover::Left;
use super::ty::{self, Region, TyId, TyKind};
use super::writeback::DeferredBorrow;
use super::{
    ANNOTATIONS_NEEDED, AdjustKind, Cx, Fact, FnRecord, INCOMPATIBLE, InitKind, InitRecord,
    RegionRecord, TResult, TypeError, UNSUPPORTED,
};
use crate::literal::IntTy;
use crate::names::{DefKind, FxMap, NONE, Ns, walk};
use crate::syntax::config::Configured;
use crate::syntax::{Ast, BinOp, BlockFlavor, ItemKind, Kind, LitId, NodeId, UnOp};

/// Proved parent applications: the trait and its arguments.
type ProvedParents = FxMap<(u32, Box<[TyId]>), ()>;

const OCCURS: &str = "type variable occurs in its own type";
pub(super) const PROJECTION_EQUALITY: &str =
    "body types require a provable associated-result equality";
/// Equal types whose function pointer binders bind different positions
/// (`for<'b> fn(&'b u8, &'a u8)` against `for<'b> fn(&'a u8, &'b u8)` as a
/// projection's argument).
pub(super) const BINDER_IDENTITY: &str = "invalid lifetime constraint identity";
pub(super) const SELF_ARGS: &str = "Self cannot take lifetime arguments";
const PRIVATE_TYPE: &str = "semantic type or associated item is private";
const UNSIZED_LOCAL: &str = "local bindings must be sized";
const SUPER_LET: &str = "super let requires super_let";
pub(super) const ILL_FORMED_BODY: &str = "body uses an ill-formed type";
pub(super) const UNARY: &str = "unary operator is not defined for this scalar type";
const BINARY: &str = "binary operator is not defined for these scalar types";
const COMPOUND: &str = "compound assignment is not defined for these types";
pub const CAST: &str = "invalid scalar cast";

/// What an expression's context expects of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expect {
    None,
    /// A coercion target.
    Has(T),
    /// The target of an `as` cast: a hint for a literal, or for the
    /// elements of an array.
    Cast(T),
}

/// A body fact whose types are still inference types.
#[derive(Clone, Copy, Debug)]
pub enum PFact {
    Binding(u32),
    Control(u32),
    Literal {
        lit: LitId,
        ty: T,
        negated: bool,
    },
    Unary {
        negate: bool,
        operand: T,
        literal: bool,
    },
    Binary {
        op: BinOp,
        left: T,
        right: T,
    },
    Cast {
        source: T,
        target: T,
    },
    Call {
        signature: T,
    },
    Assign {
        def: u32,
        op: Option<BinOp>,
        left: T,
        right: T,
    },
    Adjust {
        kind: AdjustKind,
        target: T,
    },
    Reborrow {
        borrow: TyId,
        unsize: bool,
        derefs: u8,
    },
    /// The field a field expression or initializer selects.
    Field(u32),
    /// The variant a struct expression constructs.
    Aggregate(u32),
    /// The type of a field a struct update takes from its base.
    Inherited {
        field: u32,
        ty: T,
    },
    /// The references a field or index expression dereferences first.
    AutoDeref(u32),
    /// A tuple or array expression the region walk meets as a whole.
    Uncoerced,
    /// An argument expected as a reference to a type still open.
    OpenReferent,
    /// A zero-length repeat whose element was still open when typed.
    OpenElement,
    /// A tuple element typed without an expected type.
    FreeElement,
    /// A value path formed with type arguments that name regions: a bit
    /// for each, the last one for those beyond it too.
    WrittenArgs(u32),
    /// An operator whose operand types decide validity once resolved.
    Check {
        ty: T,
        class: OpClass,
        op: Operator,
    },
    /// A repeated array element that must be Copy once resolved.
    Copy(T),
    /// A generic function item's call obligations.
    Bounds(T),
    /// A generic associated constant's use: `def` over `count` arguments
    /// from `first` of [`Body::const_args`].
    Constant {
        def: u32,
        first: u32,
        count: u32,
    },
    /// A method call's selected callee and receiver adjustment.
    Method {
        callee: T,
        derefs: u8,
        borrow: u8,
        unsize: bool,
    },
    /// A join branch's reborrow into the join, withdrawn because the
    /// branch's type is the join's determined target (value rules).
    Retracted,
    /// A `?` operator's `from_residual` call ([`Fact::Residual`]).
    Residual {
        callee: T,
        signature: T,
    },
    /// An `.await`'s `poll` call ([`Fact::Poll`]).
    Poll {
        callee: T,
        signature: T,
    },
    /// A call through a callable bound: the callee's borrow and its
    /// value's type ([`Fact::Callable`]).
    Callable {
        borrow: u8,
        derefs: u8,
        receiver: T,
    },
    /// The async callable member that call is of ([`Fact::AsyncCall`]).
    AsyncCall {
        callee: T,
        signature: T,
    },
    /// A `builtin # offset_of` step ([`Fact::OffsetStep`]): the
    /// intrinsic and the step's field in [`Body::offset_fields`].
    OffsetStep {
        callee: T,
        step: u32,
    },
    /// An inline assembly block ([`Fact::Asm`]).
    Asm {
        signature: T,
        record: u32,
    },
    /// A method receiver's overloaded autoderef step
    /// ([`Fact::DerefStep`]) and the type it dereferences.
    DerefStep {
        callee: T,
        signature: T,
        derefs: u8,
        base: T,
    },
    /// A reference coercion's overloaded autoderef step
    /// ([`Fact::CoerceStep`]).
    CoerceStep {
        callee: T,
        signature: T,
        derefs: u8,
    },
}

/// The operator form of an operand class check, which names its error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operator {
    Unary,
    Binary,
    Compound,
}

impl Operator {
    pub fn message(self) -> &'static str {
        match self {
            Operator::Unary => UNARY,
            Operator::Binary => BINARY,
            Operator::Compound => COMPOUND,
        }
    }
}

/// The scalar operand classes of built-in operators.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpClass {
    /// Signed integers and floats (`-`).
    Signed,
    /// Integers and floats.
    Numeric,
    /// Integers and `bool`.
    Logical,
    /// Every scalar.
    Comparable,
}

/// Buffers reused by every body.
#[derive(Default)]
pub struct Scratch {
    infer: Infer,
    pats: super::pattern::Pending,
    nodes: Vec<(u32, T)>,
    facts: Vec<(u32, PFact)>,
    bindings: Vec<(u32, T)>,
    locals: FxMap<u32, T>,
}

/// The state of one body.
pub struct Body<'c, 'a> {
    pub cx: &'c mut Cx<'a>,
    pub file: u32,
    pub ast: &'a Ast,
    pub configured: &'a Configured,
    pub inf: &'c mut Infer,
    pub nodes: &'c mut Vec<(u32, T)>,
    pub facts: &'c mut Vec<(u32, PFact)>,
    pub(super) bindings: &'c mut Vec<(u32, T)>,
    /// The leading [`Body::bindings`] that are parameters an
    /// `unsized_fn_params` crate may leave unsized.
    unsized_params: usize,
    pub(super) locals: &'c mut FxMap<u32, T>,
    /// The body's pattern selections.
    pub(super) pp: &'c mut super::pattern::Pending,
    /// The return type, or `None` outside a function.
    pub ret: Option<T>,
    /// What suspends the generated body around the node being typed;
    /// none outside one.
    pub(super) generated: Option<super::generated::Suspends>,
    /// The body's root node.
    pub root: NodeId,
    /// Enclosing loops and labeled blocks, innermost last.
    pub frames: Vec<Frame>,
    /// Whether evaluation so far definitely transfers control.
    pub div: bool,
    /// Whether what control left unreachable is reported.
    pub(super) div_reported: bool,
    /// Whether an enclosing expression of the body diverged before the
    /// current one: it is unreachable (an inline constant's status).
    pub dead: bool,
    /// A constant pattern's path typed before its input was peeled, and
    /// its type (`pattern::select`).
    pub typed_path: Option<(NodeId, T)>,
    /// Each inline constant's expected type, resolved as the body ends.
    pub inline_expect: Vec<(NodeId, T)>,
    /// The label of the loop or block about to be checked.
    pub pending_label: Option<u32>,
    pub(super) regions: Vec<RegionRecord>,
    /// Each region-var row's region and the crate's row count as it was
    /// made ([`Body::publish_regions`]).
    pub(super) var_marks: Vec<(u32, u32)>,
    /// The ranges of the crate's rows other bodies added during this
    /// body's trait constant path proofs ([`Body::publish_regions`]).
    pub(super) proof_rows: Vec<(u32, u32)>,
    /// The branches of each `if` (or every arm of a match) joined through
    /// fresh reference regions, with the facts their coercions into the
    /// join recorded: a coercion of the construct coerces each branch
    /// instead ([`Joined`]).
    pub(super) joins: FxMap<u32, Joined>,
    /// Per match joined toward no expectation, the fresh type its first
    /// arm met, which each later arm reborrows into ([`Body::open_join`]).
    pub(super) open_joins: FxMap<u32, TyId>,
    /// Reborrows whose referent was still inferred (`f(&[1, 2])` for `fn
    /// f<T>(_: &[T])`), completed once numeric defaults apply.
    pub(super) deferred_reborrows: Vec<super::coercion::OpenReborrow>,
    /// Coercions to objects whose arguments the body's goals decide
    /// ([`Body::pending_object`]), completed as it ends.
    pub(super) pending_objects: Vec<super::objpending::PendingObject>,
    /// The struct values coerced to ones over an object whose arguments
    /// are pending: node, pointee and object ([`Body::pending_pointee`]).
    pub(super) pending_pointees: Vec<(NodeId, T, T)>,
    /// Coercions to callable objects whose output a callable source
    /// decided ([`Body::pending_object`]): `(node, from, to)`, ordinary
    /// object coercions once numeric defaults apply.
    pub(super) callable_objects: Vec<(NodeId, T, T)>,
    /// The types view's inherent calls whose autoref types wait for the
    /// writeback, by receiver node ([`super::viewcall`]).
    pub(super) view_calls: Vec<(u32, super::viewcall::ViewCall)>,
    /// The types view's builtin operations of a source core, whose items
    /// wait for the writeback ([`super::viewcall`]).
    pub(super) view_operators: Vec<super::viewcall::ViewOperator>,
    /// The plain types view's universal aliases ([`super::receiver`]).
    pub(super) view_aliases: super::receiver::ViewAliases,
    /// The arguments of the body's associated constant uses
    /// ([`PFact::Constant`]).
    pub(super) const_args: Vec<T>,
    /// The fields [`PFact::OffsetStep`]s select: the variant and ordinal
    /// in the step's container, and the type.
    pub(super) offset_fields: Vec<(u32, u32, T)>,
    /// The semantic view's reborrows whose types are interned as the body
    /// ends.
    pub(super) deferred_borrows: Vec<DeferredBorrow>,
    /// The semantic view's expression borrows of known referents, whose
    /// types are interned as the body ends (`dispatch-late-lifetimes`).
    pub(super) lazy_borrows: FxMap<T, ()>,
    /// The types view's unannotated `let` initializer being typed, or the
    /// operand of its borrow chain: a borrow there stays lazy until the
    /// local's type interns before it ([`Body::inferred_reference`]).
    pub(super) let_borrow: u32,
    /// The closures typed in this body.
    pub(super) closures: Vec<super::closure::Pending>,
    /// Each pending closure's first entry in `closures`, by id.
    pub(super) closure_at: FxMap<u32, u32>,
    /// The plain types view's closure call borrows, each its region and
    /// the closure, interned as the body's writeback types them
    /// ([`Body::closure_borrow`]).
    pub(super) closure_borrows: Vec<(super::ty::Region, TyId)>,
    /// The inline assembly blocks typed in this body, checked as typing
    /// ends ([`super::asm`]).
    pub(super) asms: Vec<super::asm::Pending>,
    /// The module the body's privacy is checked from.
    pub module: u32,
    /// The definition owning the body, whose lint levels it starts from.
    pub def: u32,
    /// The enclosing explicit `unsafe` blocks.
    pub unsafe_depth: u32,
    /// The inline `const` blocks around the node being typed (a
    /// comptime function may be called in one).
    pub const_depth: u32,
    /// The const-closure context.
    pub closure_context: super::callsource::ClosureContext,
    /// The body's first runtime call of a comptime function.
    pub comptime_call: Option<NodeId>,
    /// The body's unsafe operation contexts.
    pub places: super::foreign::UnsafePlaces,
    /// The pending trait goals.
    pub goals: Vec<super::solve::Goal>,
    /// The serial of the first goal the innermost call or statement being
    /// typed added: an open argument or aggregate expectation progresses
    /// the goals from it on ([`Body::progress_goals_for`]).
    pub arg_mark: u32,
    /// The pending projections' count when the head of the innermost
    /// call being typed began: those its callee brought are checked
    /// well formed once its arguments are ([`Body::reject_unnormalizable`]).
    pub head_projections: usize,
    /// The casts whose operand was a pending projection's own value, with
    /// the projection's index: one still pending as typing ends requires
    /// normalization ([`Body::projection_casts`]).
    pub(super) projection_casts: Vec<(NodeId, u32, T)>,
    /// Casts to a raw pointer of an inferred pointee: node, source and
    /// target pointees ([`Body::coercion_casts`]).
    pub(super) coercion_casts: Vec<(NodeId, T, T)>,
    /// The casts whose form later typing decides, checked as the body ends
    /// ([`Body::is_open_cast`]): node, operand and types.
    pub(super) open_casts: Vec<(NodeId, NodeId, T, T)>,
    /// The overloaded compound assignments whose operands meet as typing
    /// ends (rustc's pending `L: AddAssign<?R>`, which two impls keep
    /// ambiguous while `?R` is unknown): node, operator, operand types
    /// ([`Body::settle_compounds`]).
    pub(super) compounds: Vec<(NodeId, crate::syntax::BinOp, T, T)>,
    /// The overloaded binary operators with an operand of unknown type.
    pub(super) open_operators: Vec<super::opcall::OpenOperator>,
    /// The `?` operators' `FromResidual` goals (node, trait, return and
    /// residual types), owed as typing ends (the reference reports them
    /// after the body's other errors; [`super::tryop`]).
    pub(super) try_goals: Vec<(NodeId, u32, T, T)>,
    /// Each overloaded index by node: its base and index types, its
    /// base's dereference count and the positions of its `Call` fact
    /// (`Method` follows) and region use, which a mutable use rewrites
    /// to `IndexMut`'s ([`Body::index_mutably`]).
    pub(super) index_calls: FxMap<u32, (T, T, u8, (usize, usize))>,
    /// The fact positions of the method call being probed's overloaded
    /// receiver steps, in order ([`Body::receiver_deref`]).
    pub(super) receiver_derefs: Vec<usize>,
    /// Each index expression's overloaded base steps' fact positions,
    /// which a mutable use makes `deref_mut` calls
    /// ([`Body::index_mutably`]).
    pub(super) index_steps: FxMap<u32, Vec<usize>>,
    /// The first associated equality whose projection's normal form is
    /// not its value, reported as the body ends.
    pub(super) unmet_equality: Option<TypeError>,
    pub(super) refusal: Option<super::refusal::Refusal>,
    /// The uses whose arguments left their result a variable, with it
    /// ([`Body::note_open_result`]).
    pub(super) open_results_at: FxMap<u32, T>,
    /// The pending projections that are calls' own results
    /// ([`Body::failed_projection`]).
    pub(super) result_projections: Vec<u32>,
    /// The use whose bound the coercion being made leaves unmet when it
    /// fails ([`Body::open_result`]).
    pub(super) open_source: Option<NodeId>,
    /// The patterns that shaped a pending projection's variable
    /// ([`Body::pattern_mismatch`]).
    pub(super) pattern_shapes: Vec<(T, super::pattern::PatShape)>,
    /// The impl definition under elaboration a normalization reached
    /// (its early evaluation's cycle), for [`Body::unnormalized`].
    pub open_definition: Option<u32>,
    /// The goals committed to a unique impl while their arguments, or a
    /// closure a use's subject names, were incomplete: other goals must
    /// complete them.
    pub partial: Vec<super::leftover::Partial>,
    /// The goals (serial and node) an opaque type's published bounds met
    /// while its own arguments were open, and that subject: still pending
    /// if they stay open ([`Body::open_opaque_bound`]).
    pub open_opaque_picks: Vec<(u32, NodeId, T)>,
    /// The impls written projections settled through, with their
    /// arguments, by projection node: their where-clauses are goals at
    /// that node ([`Body::parent_nodes`]) and their built-in bounds are
    /// checked once inference stops (`inferred-parents`).
    pub parent_picks: Vec<(NodeId, u32, Vec<T>)>,
    /// The impls goals committed to over arguments still open, with
    /// built-in bounds ([`Body::builtin_goals`]): checked once inference
    /// stops.
    pub(super) open_picks: Vec<(NodeId, u32, Vec<T>)>,
    pub parent_nodes: FxMap<u32, ()>,
    /// The uses' associated equalities (projections) that settled through
    /// an impl while their `Self` was open: the use's own goal of that
    /// trait on that subject fails as the impl's parent requirements when
    /// the value or the definition had a shape or the impl leaves the
    /// definition to its where-clauses (the flag,
    /// [`Body::equality_parent`]), else as the trait obligation.
    pub equality_parents: Vec<(u32, bool)>,
    /// The use's own goal (trait, `Self`) whose committed selection
    /// pushed each condition group, through nested commits.
    pub condition_roots: FxMap<u32, (u32, T)>,
    /// The call each fn item argument path's own goals fail at, by path
    /// node ([`Body::site_item_argument`]).
    pub goal_sites: FxMap<u32, NodeId>,
    /// The `impl` type nodes whose opaque declarations' bounds the body
    /// owes: a failure there is a user trait obligation's.
    pub opaque_nodes: FxMap<u32, ()>,
    /// A defining body's calls of its own item: each call's result, the
    /// hidden variable it uses, the call, and the opaque application it
    /// is until something decides it ([`Body::settle_defining_uses`]).
    pub defining_uses: Vec<(T, T, NodeId, T)>,
    /// Such calls over pending arguments: their result variables and
    /// calls, until the arguments show the body's identity.
    pub pending_uses: Vec<(T, NodeId)>,
    /// The built-in bounds of the inherent impls type-relative paths
    /// named, under their arguments: checked once inference stops.
    pub member_needs: Vec<(NodeId, T, u8)>,
    /// The built-in aggregate bounds the body proves as it ends
    /// ([`super::builtinwf`]).
    pub(super) late_wf: super::builtinwf::LateWf,
    /// The impl and arguments the last [`Body::normalize_one`] selected.
    pub projection_pick: Option<(u32, Vec<T>)>,
    /// The complete goals whose impl candidates are being evaluated: a
    /// goal that recurs inside its own evaluation is no proof.
    pub active: Vec<(u32, Vec<TyId>)>,
    /// The open goals among them ([`super::opengoal`]).
    pub(super) open_goals: super::opengoal::OpenGoals,
    /// The lowest [`Body::active`] index a coinductive cycle reached
    /// since an auto trait proof began (one leaning on it caches nothing).
    pub(super) cycles: Option<usize>,
    /// The coinductive proof state of committed auto trait conditions.
    pub(super) autos: super::autotraits::AutoCommits,
    /// The trait arguments of where-clause picks, each to equal its
    /// assumption's once the call's arguments are checked.
    pub pinned: Vec<(NodeId, Vec<T>, u32)>,
    /// Item uses whose selections the region check replays
    /// ([`super::useneeds`]): the use's node and its item.
    pub region_uses: Vec<(NodeId, super::useneeds::RegionUse)>,
    /// Whether an inherent candidate was rejected by its quantified
    /// conditions alone ([`Body::quantified_fails`]): the path then has
    /// no inherent member that "does not apply".
    pub leak_rejected: bool,
    /// The refusal of the unstable inherent item a value path names, left
    /// while stable trait members are looked up ([`super::unstable`]).
    pub(super) unready_path: Option<(NodeId, &'static str)>,
    /// `let` annotations whose lowering pushed projections, `(node,
    /// type, first, end)` of their pending range (lowir only,
    /// [`super::annotnorm`]).
    pub user_types: Vec<(u32, T, u32, u32)>,
    /// The expectation of the dot call about to be checked (its result's
    /// expected type), taken by [`Body::method_call`].
    pub call_expect: Option<T>,
    /// Per input of the call whose expected inputs were last computed,
    /// the object its expected result gives a closure argument's
    /// signature from ([`Body::expected_inputs`]).
    pub(super) object_hints: Vec<Option<T>>,
    /// The formal result of the call whose arguments are being checked and
    /// the type expected of it, while the formal is open
    /// ([`Body::states_result`]).
    pub(super) expected_result: Option<(T, T)>,
    /// A mismatch with the result of a closure that the type expected of
    /// its call states: where it was found, the closure expression and
    /// the stated type ([`Body::stated_error`]).
    pub(super) unmet_closure: Option<(NodeId, u32, T)>,
    /// The last lowered type-relative value path prefix (`A::<_>::f`):
    /// its path node and type, so each resolution step of one path
    /// shares its holes and annotation regions.
    pub prefix: Option<(NodeId, T)>,
    /// The body's trait assumptions, once needed.
    pub env: Option<std::rc::Rc<Vec<super::traits::TraitRef>>>,
    /// [`Cx::auto_frontiers`] of the structural proofs that normalized a
    /// projection, which hold under this body's assumptions only.
    pub(super) auto_local: super::AutoFrontiers,
    /// The semantic view's universal aliases, per lifetime parameter.
    pub aliases: Vec<Region>,
    /// Whether the aliases were created at a first use rather than at
    /// the body's start (their equalities then follow the body's).
    pub lazy_aliases: bool,
    /// Whether the body's normalized signature keeps projections: its
    /// assumptions' contracts are then instantiated under their `Self`
    /// too ([`super::contracts`]).
    pub rigid_signature: bool,
    /// The normalized signature's parameter and result types when it
    /// keeps projections ([`super::contracts`]' nested projections).
    pub signature_types: Vec<TyId>,
    /// The assumptions under [`Body::aliases`], once a goal needs them.
    pub aliased_env: Option<std::rc::Rc<Vec<super::semantic::Aliased>>>,
    /// The block scopes name resolution opened around the expression
    /// being checked, innermost last (trait method lookup sees their
    /// traits).
    pub scopes: Vec<u32>,
    /// Candidate evaluations so far.
    pub trait_work: u64,
    /// The use whose goal is being selected, where an exhausted search is
    /// reported.
    pub search_site: NodeId,
    /// An impl's associated equality reached the projection depth limit
    /// while binding its parameters (a cyclic or growing `where
    /// Flat<Flat<I>>: It<Item = U>`): normalization stops and the next
    /// selection or settlement reports the overflow (rustc E0275).
    pub equality_overflow: bool,
    /// Two assumed equalities gave the projection being settled different
    /// values ([`super::Cx::conflicting_equality`]): its settlement
    /// reports the ambiguity.
    pub ambiguous_equality: bool,
    /// The canonical parent applications (trait, arguments)
    /// [`Body::alias_bound_holds`] proved, while the type table counts
    /// the first number of rollbacks: N nested projections re-proved
    /// each one's chain, N^2 steps.
    pub alias_proved: (u32, ProvedParents),
    /// The candidate signatures of each call whose callable bounds the
    /// arguments select ([`Body::ambiguous_callee`]): its fact records
    /// the selected bound's ([`Body::selected_callable`]).
    pub ambiguous_calls: FxMap<u32, Vec<TyId>>,
    /// The traits a member was picked of on a rigid type, whose own bound
    /// proves it, and once `env_traits` those the body assumes
    /// ([`Body::trait_input`]).
    pub bound_traits: FxMap<u32, ()>,
    /// The trait's method whose argument is about to be checked, called by
    /// its path, and the callee ([`Body::arg_coerce`]).
    pub called_member: Option<(u32, T)>,
    pub env_traits: bool,
    /// The semantic view's selections (only for that view).
    pub sem: super::semantic::Pending,
    /// The lifetime arguments of the goals of quantified bounds outside the
    /// semantic view, by [`super::solve::Goal::serial`]: what a closure
    /// expects from such a bound's callable supertrait names them
    /// ([`Body::closure_expectation`]).
    pub(super) quantified_args: FxMap<u32, super::ty::List>,
}

pub fn check_function(cx: &mut Cx<'_>, scratch: &mut Scratch, def: u32) -> TResult<()> {
    let (file, item_node, item) = cx.item_of(def);
    let ItemKind::Function(sig) = item.kind else {
        unreachable!("a function item");
    };
    let Some(root) = sig.body else {
        return Err(TypeError::new(
            file,
            cx.span(file, item_node).hi,
            NO_DEFINITION,
        ));
    };
    let item_ty = cx.out.def_ty[def as usize];
    let signature = super::elab::signature_of(&cx.out.types, item_ty);
    // The body sees its signature normalized (rustc's typeck normalizes
    // the `fn_sig`): `<S as T>::A` is its impl's definition, a projection
    // on a parameter stays rigid.
    let body_signature = if cx.out.types.has_projections(signature) {
        let env = cx.assumptions(def);
        cx.normalize_keeping(signature, &env)
    } else {
        signature
    };
    let TyKind::Function {
        params,
        result,
        is_unsafe,
        c_abi,
        ..
    } = cx.out.types.kind(body_signature)
    else {
        unreachable!("a function signature");
    };
    let mut param_types: Vec<TyId> = cx.out.types.list(params).to_vec();
    // A variadic tail is the last parameter's, in the body alone.
    let ast = &cx.k.files[file as usize].ast;
    if c_abi.is_variadic()
        && let Some(&tail) = ast.list(sig.params).last()
    {
        param_types.push(cx.va_list(def, file, NodeId::from_index(tail))?);
    }
    if cx.out.naked.contains_key(&def) {
        super::asm::check_naked(&cx.k.files[file as usize].ast, file, sig.params, root)?;
    }
    let module = cx.def_module(def);
    let mut body = Body::new(cx, scratch, file, root, Some(T::canon(result)));
    body.cx.install_annotation_regions(def);
    body.def = def;
    body.module = module;
    // A safe function with target features is no unsafe context.
    body.places.unsafe_fn = is_unsafe && !body.cx.safe_target_fn(def);
    body.places.unwinds = body.cx.expansion.config.unwind && (c_abi.is_rust() || c_abi.unwinds());
    body.adopt_annotation_pass();
    let ast = body.ast;
    // The declared signature's projections are proved at the parameters
    // and the body (the semantic view).
    let mut sites: Vec<(NodeId, TyId)> = Vec::new();
    if let TyKind::Function { params, result, .. } = body.cx.out.types.kind(signature) {
        let declared = body.cx.out.types.list(params);
        sites.extend(
            ast.list(sig.params)
                .iter()
                .zip(declared)
                .map(|(&raw, &t)| (NodeId::from_index(raw), t)),
        );
        sites.push((root, result));
    }
    body.rigid_signature = body.cx.out.types.has_projections(body_signature);
    if body.rigid_signature && body.cx.semantics {
        body.signature_types = param_types.iter().copied().chain([result]).collect();
    }
    body.universal_aliases(&sites);
    body.opaque_aliases(def);
    // The return place's and the parameters' storage, walked after
    // typing (the reference's local order).
    if body.cx.semantics {
        body.sem.output = Some((result, param_types.clone()));
    }
    for (at, &raw) in ast.list(sig.params).iter().enumerate() {
        let param = NodeId::from_index(raw);
        let t = T::canon(param_types[at]);
        // (A tail without a name is no one's.)
        let Kind::Parameter { pat, .. } = ast.node(param).kind else {
            continue;
        };
        // The semantic view proves the parameter's type well formed at
        // its binding.
        let binding = super::drops::receiver_binding(ast, param);
        body.param_goals(binding.unwrap_or(pat), param_types[at], true);
        body.family_wf_rows(param, param_types[at]);
        match binding {
            // A drop method's shorthand receiver binds `self`.
            Some(binding) => body.pattern(binding, t)?,
            None => {
                body.bind_pattern(pat, t, true, None)?;
            }
        }
        body.record(param, t);
    }
    if body.cx.feature(body.file, Feature::UnsizedFnParams) {
        body.unsized_params = body.bindings.len();
    }
    if body.cx.semantics
        && let Some(written) = sig.result
    {
        body.param_goals(written, result, true);
    }
    body.family_wf_rows(root, result);
    body.signature_equalities(&[result]);
    // An `async fn`'s body checks against its written result.
    let future = body.cx.out.async_fns.get(&def).copied();
    let value = future.map_or(result, |f| body.body_output(f.output));
    // A defining body checks against its opaque results' hidden types.
    let opened = body.open_opaques(def, value)?;
    let expected = opened.as_ref().map_or(T::canon(value), |o| o.0);
    if opened.is_some() {
        body.ret = Some(expected);
    }
    let closure = match future {
        Some(_) => body.async_fn_body(root, expected)?,
        None => {
            let checked = body.expr(root, Expect::Has(expected));
            checked
                .and_then(|t| body.coerce(root, t, expected))
                .map_err(|e| body.stated_error(e))?;
            NONE
        }
    };
    if let Some((_, vars)) = &opened {
        body.settle_compounds()?;
        body.settle_defining_uses(vars)?;
        // The hidden types still open meet their bounds before the numeric
        // defaults, the others after.
        body.process_goals()?;
        let met = body.meet_opaque_bounds(vars)?;
        body.inf.apply_defaults();
        body.owe_opaque_bounds(vars, &met)?;
    }
    body.finish()?;
    if let Some(node) = body.comptime_call {
        return Err(body.error(node, super::constfn::COMPTIME_CALL));
    }
    if let Some((_, vars)) = &opened {
        let hidden = body.record_hidden(vars, expected)?;
        body.quantified_opaque_bounds(vars, &hidden)?;
    }
    if future.is_some() {
        cx.finish_future(def, closure, &param_types, value);
    }
    cx.end_annotation_regions();
    // Its opaque results' hidden types replace them in `body_signature`
    // once every body is checked ([`Cx::defining_signature`]).
    cx.out.functions.push(FnRecord {
        def,
        source: (file, item_node.index()),
        signature,
        body_signature,
        body: (file, root.index()),
    });
    Ok(())
}

pub fn check_initializer(cx: &mut Cx<'_>, scratch: &mut Scratch, def: u32) -> TResult<()> {
    // A foreign static has no initializer.
    if cx.k.foreign.contains_key(&def) {
        return Ok(());
    }
    let (file, item_node, item) = cx.item_of(def);
    let (kind, value) = match item.kind {
        ItemKind::Const { value, .. } => (InitKind::Const, value),
        ItemKind::Static { mutable, value, .. } => (
            if mutable {
                InitKind::StaticMut
            } else {
                InitKind::Static
            },
            value,
        ),
        _ => unreachable!("a constant or static item"),
    };
    let Some(value) = value else {
        return Err(TypeError::new(
            file,
            cx.span(file, item_node).hi,
            NO_DEFINITION,
        ));
    };
    let ty = cx.out.def_ty[def as usize];
    let normalized = cx.normalize_in(ty, None);
    let module = cx.def_module(def);
    let facts_from = cx.out.facts.len();
    let mut body = Body::new(cx, scratch, file, value, None);
    body.cx.install_annotation_regions(def);
    body.module = module;
    body.def = def;
    body.adopt_annotation_pass();
    // A trait constant's assumptions name its trait's lifetimes.
    body.universal_aliases(&[]);
    body.sem.declared_value = Some(value);
    let t = body.expr(value, Expect::Has(T::canon(normalized)))?;
    body.coerce(value, t, T::canon(normalized))?;
    body.declared_value_wf(normalized);
    body.finish()?;
    cx.end_annotation_regions();
    // A constant's or static's initializer may call only constructors
    // and `const fn`s, used or not (rustc's const checking of every
    // constant item; a static's too, E0015 "in statics":
    // `static/static-vec-repeat-not-constant`). A deferred trait
    // callable precedes it ([`Body::defer_callable`]).
    if kind == InitKind::Const
        && let Some(error) = cx.deferred_callable.take()
    {
        return Err(error);
    }
    cx.scan_calls(file, value, facts_from)?;
    cx.out.initializers.push(InitRecord {
        kind,
        def,
        ty,
        storage: normalized,
        source: (file, item_node.index()),
        value: (file, value.index()),
    });
    Ok(())
}

/// Types an enum's explicit discriminants against its discriminant type,
/// like constant initializers.
pub fn check_discriminants(cx: &mut Cx<'_>, scratch: &mut Scratch, def: u32) -> TResult<()> {
    let Some(&adt) = cx.out.records.of_def.get(&def) else {
        return Ok(());
    };
    let a = cx.out.records.adts[adt as usize];
    let ty = ty::int_ty(cx.out.records.discr_ty(adt));
    for v in a.first..a.first + a.count {
        let node = cx.out.records.variants[v as usize].discr_node;
        if node == NONE {
            continue;
        }
        let value = NodeId::from_index(node);
        let mut body = Body::new(cx, scratch, a.file, value, None);
        body.module = a.module;
        body.def = def;
        let t = body.expr(value, Expect::Has(T::canon(ty)))?;
        body.coerce(value, t, T::canon(ty))?;
        body.finish()?;
    }
    Ok(())
}

/// The semantic view's declaration well-formedness of aggregate `def`
/// ([`Body::declaration_goals`]) in a body of its own that is never
/// finished: its regions, selections and nested goals are dropped, and
/// only the types its goals intern remain.
pub fn declaration_goals(
    cx: &mut Cx<'_>,
    scratch: &mut Scratch,
    def: u32,
    goals: super::semantic::DeclarationGoals<'_>,
) {
    let mut body = declaration_body(cx, scratch, def);
    let node = body.root;
    body.declaration_goals(node, goals);
}

/// A body of declaration `def` at its item that is never finished
/// ([`declaration_goals`]).
pub(super) fn declaration_body<'c, 'a>(
    cx: &'c mut Cx<'a>,
    scratch: &'c mut Scratch,
    def: u32,
) -> Body<'c, 'a> {
    let (file, node, _) = cx.item_of(def);
    let module = cx.def_module(def);
    let mut body = Body::new(cx, scratch, file, node, None);
    body.def = def;
    body.module = module;
    body
}

impl<'c, 'a> Body<'c, 'a> {
    pub(super) fn new(
        cx: &'c mut Cx<'a>,
        scratch: &'c mut Scratch,
        file: u32,
        root: NodeId,
        ret: Option<T>,
    ) -> Body<'c, 'a> {
        let k = cx.k;
        let source = &k.files[file as usize];
        // Region variables are numbered per body (fixture
        // `references/accept-reborrow`).
        cx.next_region = 1;
        scratch.infer.clear();
        scratch.infer.defer_projections = cx.semantics;
        scratch.infer.keeps_outer = cx.semantics;
        scratch.infer.unit_fallback = !k.edition_of(file).at_least_2024();
        scratch.nodes.clear();
        scratch.facts.clear();
        scratch.bindings.clear();
        scratch.locals.clear();
        scratch.pats.clear();
        Body {
            cx,
            file,
            ast: &source.ast,
            configured: &source.configured,
            inf: &mut scratch.infer,
            nodes: &mut scratch.nodes,
            facts: &mut scratch.facts,
            bindings: &mut scratch.bindings,
            unsized_params: 0,
            locals: &mut scratch.locals,
            pp: &mut scratch.pats,
            ret,
            generated: None,
            root,
            frames: Vec::new(),
            div: false,
            div_reported: false,
            dead: false,
            typed_path: None,
            inline_expect: Vec::new(),
            pending_label: None,
            regions: Vec::new(),
            var_marks: Vec::new(),
            proof_rows: Vec::new(),
            joins: FxMap::default(),
            open_joins: FxMap::default(),
            deferred_reborrows: Vec::new(),
            pending_objects: Vec::new(),
            pending_pointees: Vec::new(),
            callable_objects: Vec::new(),
            view_calls: Vec::new(),
            view_operators: Vec::new(),
            view_aliases: Default::default(),
            const_args: Vec::new(),
            offset_fields: Vec::new(),
            closures: Vec::new(),
            closure_at: FxMap::default(),
            closure_borrows: Vec::new(),
            asms: Vec::new(),
            deferred_borrows: Vec::new(),
            lazy_borrows: FxMap::default(),
            let_borrow: NONE,
            module: 0,
            def: NONE,
            unsafe_depth: 0,
            const_depth: 0,
            closure_context: Default::default(),
            comptime_call: None,
            places: super::foreign::UnsafePlaces::new(),
            goals: Vec::new(),
            arg_mark: 0,
            head_projections: 0,
            projection_casts: Vec::new(),
            coercion_casts: Vec::new(),
            open_casts: Vec::new(),
            compounds: Vec::new(),
            open_operators: Vec::new(),
            try_goals: Vec::new(),
            index_calls: FxMap::default(),
            receiver_derefs: Vec::new(),
            index_steps: FxMap::default(),
            unmet_equality: None,
            refusal: None,
            open_results_at: FxMap::default(),
            result_projections: Vec::new(),
            open_source: None,
            pattern_shapes: Vec::new(),
            open_definition: None,
            partial: Vec::new(),
            open_opaque_picks: Vec::new(),
            parent_picks: Vec::new(),
            open_picks: Vec::new(),
            parent_nodes: FxMap::default(),
            equality_parents: Vec::new(),
            condition_roots: FxMap::default(),
            goal_sites: FxMap::default(),
            opaque_nodes: FxMap::default(),
            defining_uses: Vec::new(),
            pending_uses: Vec::new(),
            member_needs: Vec::new(),
            late_wf: Default::default(),
            projection_pick: None,
            active: Vec::new(),
            open_goals: Default::default(),
            cycles: None,
            autos: Default::default(),
            pinned: Vec::new(),
            region_uses: Vec::new(),
            leak_rejected: false,
            unready_path: None,
            user_types: Vec::new(),
            call_expect: None,
            object_hints: Vec::new(),
            expected_result: None,
            unmet_closure: None,
            prefix: None,
            env: None,
            auto_local: FxMap::default(),
            aliases: Vec::new(),
            lazy_aliases: false,
            rigid_signature: true,
            signature_types: Vec::new(),
            aliased_env: None,
            scopes: Vec::new(),
            trait_work: 0,
            search_site: root,
            equality_overflow: false,
            ambiguous_equality: false,
            alias_proved: (0, FxMap::default()),
            ambiguous_calls: FxMap::default(),
            bound_traits: FxMap::default(),
            called_member: None,
            env_traits: false,
            sem: Default::default(),
            quantified_args: FxMap::default(),
        }
    }

    pub fn error(&self, node: NodeId, message: &'static str) -> TypeError {
        TypeError::new(self.file, self.ast.node(node).span.lo, message)
    }

    pub fn record(&mut self, node: NodeId, t: T) {
        self.nodes.push((node.index(), t));
    }

    /// Replaces recorded node `node`'s type (its newest record: a
    /// construct is coerced right after it is typed).
    pub(super) fn retype(&mut self, node: NodeId, t: T) {
        let key = node.index();
        if let Some(entry) = self.nodes.iter_mut().rev().find(|(n, _)| *n == key) {
            entry.1 = t;
        }
    }

    pub fn fact(&mut self, node: NodeId, fact: PFact) {
        self.facts.push((node.index(), fact));
    }

    pub fn is_never(&mut self, t: T) -> bool {
        self.inf.shallow(t) == T::canon(ty::NEVER)
    }

    /// Whether `node`, typed since the body recorded `mark` node types,
    /// has type `!`.
    pub(super) fn diverged(&mut self, mark: usize, node: NodeId) -> bool {
        let found = self.nodes[mark..]
            .iter()
            .rev()
            .find(|&&(n, _)| n == node.index())
            .map(|&(_, t)| t);
        found.is_some_and(|t| self.is_never(t))
    }

    pub fn view(&mut self, t: T) -> View {
        self.inf.view(t, &self.cx.out.types)
    }

    pub fn unify(&mut self, node: NodeId, a: T, b: T) -> TResult<()> {
        self.unify_parts(node, a, b)
            .or_else(|e| self.decided_error(node, e, a, b))
    }

    /// [`Body::unify`] for parts of a coercion's types, whose failure the
    /// coercion judges.
    pub(super) fn unify_parts(&mut self, node: NodeId, a: T, b: T) -> TResult<()> {
        let outer = self.enter_site(node);
        let unified = self.inf.unify(a, b, &self.cx.out.types);
        self.inf.site = outer;
        match unified {
            Ok(()) => Ok(()),
            Err(Mismatch::Types) if self.distinct_aliases(a, b) => {
                Err(self.mismatch(node, Mismatch::Projection))
            }
            Err(mismatch) => Err(self.mismatch(node, mismatch)),
        }
    }

    /// Whether `a` and `b` are both rigid projections, in a crate that
    /// equates some associated type: assumptions could prove them equal
    /// (`family-receiver-alias-mismatch`).
    #[cold]
    fn distinct_aliases(&mut self, a: T, b: T) -> bool {
        let mut rigid = |t: T| {
            let c = self.inf.shallow(t).as_canon();
            c.is_some_and(|c| matches!(self.cx.out.types.kind(c), TyKind::Projection { .. }))
        };
        rigid(a) && rigid(b) && self.cx.out.traits.equated.values().any(|&n| n > 0)
    }

    /// Makes `node` the binding site of pending projection variables
    /// ([`super::infer::Projection::bound`]) unless an enclosing
    /// coercion is one; returns the previous site to restore.
    pub(super) fn enter_site(&mut self, node: NodeId) -> u32 {
        let outer = self.inf.site;
        if outer == 0 {
            self.inf.site = node.index() + 1;
        }
        outer
    }

    pub fn mismatch(&self, node: NodeId, mismatch: Mismatch) -> TypeError {
        match mismatch {
            Mismatch::Types => self.error(node, INCOMPATIBLE),
            Mismatch::Occurs => self.error(node, OCCURS),
            Mismatch::Projection => self.error(node, PROJECTION_EQUALITY),
            Mismatch::TraitResult => self.error(node, super::solve::NEEDS_NORMALIZATION),
            Mismatch::Binders => self.error(node, BINDER_IDENTITY),
        }
    }

    /// Records that `node`'s value of type `from` is adjusted to `target`.
    pub fn adjust(&mut self, node: NodeId, kind: AdjustKind, target: T) {
        self.fact(node, PFact::Adjust { kind, target });
    }

    /// A call's signature with its late-bound regions as fresh
    /// `call-argument` regions at call `node`, which the semantic view
    /// records; other views keep the binder.
    pub(super) fn instantiate_call(&mut self, node: NodeId, sig: T) -> T {
        if let Some(opened) = self.open_pointer(node, sig) {
            return opened;
        }
        let vars = self.call_regions(node, sig);
        self.instantiate_late(sig, &vars)
    }

    /// The semantic view opens a function pointer value's signature with
    /// the lifetimes it names from outside its binder (the function's,
    /// one binder up) as the body's universal aliases, created at the
    /// call (`callable-projections/concrete-outlives`: `f(x)` for `f:
    /// fn(&'a u8) -> &'a u8` expects `&'1 u8`). Input by input, then the
    /// result, the pointer's own late-bound lifetimes take the call's
    /// regions, the type moves out of its binder (`&'a T::Out` as `&'0
    /// <T as A<'0>>::Out`) and takes the aliases (projection). Its
    /// result's projections are proved here, its inputs' at their
    /// arguments ([`Body::call`]).
    fn open_pointer(&mut self, node: NodeId, sig: T) -> Option<T> {
        if !self.cx.semantics {
            return None;
        }
        // (A local's annotation with an inferred projection completes
        // here, `captured-outer-input`.)
        let ty = match sig.as_canon() {
            Some(ty) => ty,
            None => self.complete(sig)?,
        };
        if !super::semantic::names_outer(&self.cx.out.types, ty) {
            return None;
        }
        let TyKind::Function {
            is_unsafe,
            c_abi,
            params,
            result,
            ..
        } = self.cx.out.types.kind(ty)
        else {
            return None;
        };
        // The call's regions come before the aliases it creates
        // (`call-argument`, then `universal-alias`).
        let vars = self.call_regions(node, sig);
        self.ensure_aliases(node);
        if self.aliases.is_empty() {
            return Some(self.instantiate_late(sig, &vars));
        }
        let aliases = std::mem::take(&mut self.aliases);
        let items: Vec<TyId> = self.cx.out.types.list(params).to_vec();
        let types = &mut self.cx.out.types;
        let mut open = |p: TyId| {
            let opened = if vars.is_empty() {
                types.unshift(p, 1)
            } else {
                types.open_binder(p, &vars)
            };
            types.substitute(opened, &aliases)
        };
        let items: Vec<TyId> = items.into_iter().map(&mut open).collect();
        let result = open(result);
        let opened = self
            .cx
            .out
            .types
            .function_abi(0, &items, result, is_unsafe, c_abi);
        self.aliases = aliases;
        self.projection_rows(result);
        self.note_normal_forms(result);
        Some(T::canon(opened))
    }

    /// The fresh `call-argument` regions of a call `node` of signature
    /// `sig`, one per late-bound lifetime (the semantic view's).
    pub(super) fn call_regions(&mut self, node: NodeId, sig: T) -> Vec<Region> {
        if !self.cx.semantics {
            return Vec::new();
        }
        let binders = self.inf.binders(sig, &self.cx.out.types);
        (0..binders)
            .map(|_| self.fresh_region(node, "call-argument"))
            .collect()
    }

    /// Signature `sig` with its late-bound lifetimes the call's regions
    /// `vars`, interning nothing it does not already hold but the family
    /// applications call `node` normalizes ([`Body::late_child`]).
    pub(super) fn instantiate_late_lazy(&mut self, node: NodeId, sig: T, vars: &[Region]) -> T {
        if vars.is_empty() {
            return sig;
        }
        let View::Function {
            params,
            result,
            is_unsafe,
            c_abi,
        } = self.view(sig)
        else {
            return sig;
        };
        let types = &self.cx.out.types;
        let items: Vec<T> = (0..self.inf.child_count(params, types))
            .map(|at| self.inf.child(params, types, at))
            .collect();
        let items: Vec<T> = items
            .into_iter()
            .map(|p| self.late_child(node, p, vars))
            .collect();
        let result = self.late_child(node, result, vars);
        self.inf.function_abi(0, &items, result, is_unsafe, c_abi)
    }

    /// Signature `sig` with its late-bound lifetimes the call's regions
    /// `vars`.
    pub(super) fn instantiate_late(&mut self, sig: T, vars: &[Region]) -> T {
        if vars.is_empty() {
            return sig;
        }
        let sig = self.complete(sig).map_or(sig, T::canon);
        let View::Function {
            params,
            result,
            is_unsafe,
            c_abi,
        } = self.view(sig)
        else {
            return sig;
        };
        let types = &self.cx.out.types;
        let items: Vec<T> = (0..self.inf.child_count(params, types))
            .map(|at| self.inf.child(params, types, at))
            .collect();
        let items: Vec<T> = items
            .into_iter()
            .map(|p| {
                self.inf
                    .instantiate_bound(&mut self.cx.out.types, p, vars, 0)
            })
            .collect();
        let result = self
            .inf
            .instantiate_bound(&mut self.cx.out.types, result, vars, 0);
        let canon: Option<Vec<TyId>> = items.iter().map(|t| t.as_canon()).collect();
        match (canon, result.as_canon()) {
            (Some(params), Some(result)) => T::canon(
                self.cx
                    .out
                    .types
                    .function_abi(0, &params, result, is_unsafe, c_abi),
            ),
            _ => self.inf.function_abi(0, &items, result, is_unsafe, c_abi),
        }
    }

    pub fn push_region(&mut self, record: RegionRecord) {
        self.regions.push(record);
    }

    /// Pushes `record` and returns its index, for a coercion whose actual
    /// type is patched in later ([`Body::set_coercion_actual`]).
    pub(super) fn push_region_at(&mut self, record: RegionRecord) -> u32 {
        self.regions.push(record);
        (self.regions.len() - 1) as u32
    }

    /// Sets the actual type of the coercion record at `at`.
    pub(super) fn set_coercion_actual(&mut self, at: u32, ty: TyId) {
        if let RegionRecord::Coercion { actual, .. } = &mut self.regions[at as usize] {
            *actual = ty;
        }
    }

    /// Sets the actual and expected types of the coercion record at `at`.
    pub(super) fn set_coercion_types(&mut self, at: u32, ty: TyId, formal: TyId) {
        if let RegionRecord::Coercion {
            actual, expected, ..
        } = &mut self.regions[at as usize]
        {
            *actual = ty;
            *expected = formal;
        }
    }

    /// Whether `t` is a lazy expression borrow (the semantic view's).
    pub(super) fn is_lazy(&mut self, t: T) -> bool {
        !self.lazy_borrows.is_empty() && self.lazy_borrows.contains_key(&self.inf.shallow(t))
    }

    /// A lazy expression borrow's mutability and known referent.
    pub(super) fn lazy_parts(&mut self, t: T) -> Option<(bool, TyId)> {
        if !self.is_lazy(t) {
            return None;
        }
        match self.view(t) {
            View::Reference(mutable, _, x) => Some((mutable, self.resolve(x)?)),
            _ => None,
        }
    }

    /// Whether function item `item` has region arguments, or type
    /// arguments naming regions, `'static` included (`g::<&'static u8>`,
    /// `f1`, `f2`).
    pub(super) fn item_regions(&self, item: TyId) -> bool {
        let types = &self.cx.out.types;
        let TyKind::FnItem { args, targs, .. } = types.kind(item) else {
            return false;
        };
        (args != ty::List::EMPTY && args != types.item_marker)
            || types
                .list(targs)
                .iter()
                .any(|&t| types.has_regions(t) || types.names_lifetime(t))
    }

    /// Records a coercion at `node` of lazy borrow `from` to `expected`,
    /// whose actual type is interned as the body ends.
    pub(super) fn lazy_coercion(
        &mut self,
        node: NodeId,
        from: T,
        expected: TyId,
        kind: &'static str,
    ) {
        self.deferred_borrows.push(DeferredBorrow {
            lazy: Some((self.regions.len(), from)),
            late: None,
            record: 0,
            fact: 0,
            under: None,
            borrow: None,
            target: None,
            open: None,
            pointer: None,
        });
        self.regions.push(RegionRecord::Coercion {
            body: (self.file, self.root.index()),
            source: (self.file, node.index()),
            actual: NONE,
            expected,
            kind,
        });
    }

    /// Interns the borrows of the local initializers deferred so far
    /// (their records stay at the body's end): the reference resolves a
    /// let's pending coercion as a later goal commits
    /// (`reference-self-reborrows-mutable-reference`). Each is visited once.
    pub(super) fn resolve_let_borrows(&mut self) {
        for at in self.sem.lets_resolved..self.deferred_borrows.len() {
            if let (Some((_, t)), Some(_)) = (
                self.deferred_borrows[at].lazy,
                &self.deferred_borrows[at].late,
            ) {
                if let Some(open) = self.deferred_borrows[at].open {
                    let _ = self.resolve(open);
                }
                let _ = self.resolve(t);
            }
        }
        self.sem.lets_resolved = self.deferred_borrows.len();
    }

    /// The number of region records so far.
    pub(super) fn region_count(&self) -> usize {
        self.regions.len()
    }

    /// Sets the expected type of coercion record `at`.
    pub(super) fn set_coerced(&mut self, at: usize, ty: TyId) {
        if let RegionRecord::Coercion { expected, .. } = &mut self.regions[at] {
            *expected = ty;
        }
    }

    /// A new pending region of the body, created at `node`.
    pub fn fresh_region(&mut self, node: NodeId, origin: &'static str) -> Region {
        let id = self.cx.next_region;
        self.cx.next_region += 1;
        self.push_var(RegionRecord::Var {
            id,
            body: (self.file, self.root.index()),
            source: (self.file, node.index()),
            origin,
        });
        Region::var(id)
    }

    /// The type of an unannotated local whose initializer's type holds
    /// references: that type with a fresh inference region for each
    /// reference, allocated in preorder, which the initializer reaches by
    /// a same-shape coercion and an `equality` adjustment. An inferred
    /// reference local has its own region identities.
    pub(super) fn inferred_reference(&mut self, pat: NodeId, init: NodeId, value: T) -> Option<T> {
        if let Some((mutable, x)) = self.lazy_referent(value) {
            let region = self.fresh_region(init, "inference");
            let referent = self.fresh_open(init, x);
            // The types view interns the local's type, then the
            // initializer's borrows, after the calls before it.
            if !self.cx.semantics {
                if !self.view_calls.is_empty() {
                    self.flush_view_calls(NONE, false);
                }
                let target = self
                    .inf
                    .shape(super::infer::Shape::Reference(mutable, region, referent));
                let expected = self.inf.resolve(target, &mut self.cx.out.types)?;
                let actual = self.inf.resolve(value, &mut self.cx.out.types)?;
                self.regions.push(RegionRecord::Coercion {
                    body: (self.file, self.root.index()),
                    source: (self.file, init.index()),
                    actual,
                    expected,
                    kind: "same-shape",
                });
                let target = T::canon(expected);
                self.adjust(init, AdjustKind::Equality, target);
                return Some(target);
            }
            // The local's type is interned with its initializer's borrow,
            // just before it, as a goal commits or the body ends
            // (`reference-self-borrowed-reborrows-outer-reference`); a
            // selection whose `Self` it is interns it first. Writeback
            // interns it at its pattern, before the initializer's types
            // (`owned-memory-native/direct-reference-cell`: `let q =
            // read(&raw const r)`: `let r = &id(5u8)`).
            let target = self
                .inf
                .shape(super::infer::Shape::Reference(mutable, region, referent));
            self.lazy_borrows.insert(target, ());
            self.sem.pattern_opens.push((pat.index(), target));
            self.sem
                .let_borrows
                .insert(target, self.deferred_borrows.len() as u32);
            // Recorded here, its types patched in as they intern: the
            // reference lists a body's coercions in typing order after its
            // method receivers'
            // (`borrowed-receiver-reborrows-mutable-reference`).
            let at = self.push_region_at(RegionRecord::Coercion {
                body: (self.file, self.root.index()),
                source: (self.file, init.index()),
                actual: NONE,
                expected: NONE,
                kind: "same-shape",
            });
            self.deferred_borrows.push(DeferredBorrow {
                lazy: Some((0, value)),
                late: Some(at as usize),
                record: 0,
                fact: 0,
                under: None,
                borrow: None,
                target: None,
                open: Some(target),
                pointer: None,
            });
            self.adjust(init, AdjustKind::Equality, target);
            return Some(target);
        }
        // A tuple holding a deferred general type, references or not.
        if let Some(target) = self
            .deferred_let(init, value)
            .or_else(|| self.lazy_pointer_let(init, value))
        {
            return Some(target);
        }
        // The semantic view interns another local's type with the body's
        // node types (`field-normalization/different-instances`).
        if self.cx.semantics
            && (!self.inf.holds_reference(value, &self.cx.out.types)
                || self.let_keeps_regions(init, value))
        {
            return None;
        }
        // A late call's result interns after its callee's item and
        // signature ([`Body::write_nodes`]), the local's at its pattern
        // before them (`let p = f(&v);` for `fn f<'x, T>(x: &'x T) ->
        // &'x T` interns `&'4 u8`, `f::<u8>`, then `&'1 u8`).
        if self.cx.semantics && self.sem.late_calls.contains_key(&init.index()) {
            let target = self.fresh_deferred(init, value);
            self.deferred_record(init, value, target);
            self.adjust(init, AdjustKind::Equality, target);
            return Some(target);
        }
        if let Some(target) = self.uninterned_reference_let(init, value) {
            return Some(target);
        }
        let actual = self.inf.resolve(value, &mut self.cx.out.types)?;
        // The semantic view interns a generalized local's outer reference
        // with the body's node types (`dispatch-late-more-general-
        // override`: after a cast's function item).
        if self.cx.semantics
            && let TyKind::Reference {
                mutable, referent, ..
            } = self.cx.out.types.kind(actual)
        {
            let region = self.fresh_region(init, "inference");
            let referent = self.fresh_shape(init, referent).unwrap_or(referent);
            let target = self.inf.shape(super::infer::Shape::Reference(
                mutable,
                region,
                T::canon(referent),
            ));
            self.sem.lazy_lets.push((self.regions.len() as u32, target));
            self.sem.let_shapes.insert(target, ());
            self.regions.push(RegionRecord::Coercion {
                body: (self.file, self.root.index()),
                source: (self.file, init.index()),
                actual,
                expected: NONE,
                kind: "same-shape",
            });
            self.adjust(init, AdjustKind::Equality, target);
            return Some(target);
        }
        if let Some(target) = self.lazy_tuple_let(init, actual) {
            return Some(target);
        }
        let expected = self.fresh_shape(init, actual)?;
        self.regions.push(RegionRecord::Coercion {
            body: (self.file, self.root.index()),
            source: (self.file, init.index()),
            actual,
            expected,
            kind: "same-shape",
        });
        let target = T::canon(expected);
        self.adjust(init, AdjustKind::Equality, target);
        Some(target)
    }

    /// Whether `a` and `b` are canonical rigid projections (over a
    /// parameter) of the same associated type.
    pub(super) fn projection_pair(&self, a: T, b: T) -> bool {
        let types = &self.cx.out.types;
        match (
            a.as_canon().map(|a| types.kind(a)),
            b.as_canon().map(|b| types.kind(b)),
        ) {
            (Some(TyKind::Projection { def: d, .. }), Some(TyKind::Projection { def: e, .. })) => {
                d == e && types.has_params(a.0) && types.has_params(b.0)
            }
            _ => false,
        }
    }

    /// `actual` with a fresh inference region at `node` for each of its
    /// references, allocated in preorder, unless it holds none.
    pub(super) fn fresh_shape(&mut self, node: NodeId, actual: TyId) -> Option<TyId> {
        let mut count = 0usize;
        let mut stack = vec![actual];
        while let Some(ty) = stack.pop() {
            match self.cx.out.types.kind(ty) {
                TyKind::Reference { referent, .. } => {
                    count += 1;
                    stack.push(referent);
                }
                TyKind::Array { elem, .. }
                | TyKind::Slice(elem)
                | TyKind::Pattern { base: elem, .. } => stack.push(elem),
                TyKind::Tuple(items) => stack.extend(self.cx.out.types.list(items).iter().copied()),
                _ => {}
            }
        }
        if count == 0 {
            return None;
        }
        let regions: Vec<Region> = (0..count)
            .map(|_| self.fresh_region(node, "inference"))
            .collect();
        let mut next = 0;
        Some(self.with_regions(actual, &regions, &mut next))
    }

    /// `ty` with its references' regions replaced, in preorder, by
    /// `regions[*next..]`; types intern bottom-up.
    fn with_regions(&mut self, ty: TyId, regions: &[Region], next: &mut usize) -> TyId {
        let types = &mut self.cx.out.types;
        match types.kind(ty) {
            TyKind::Reference {
                mutable, referent, ..
            } => {
                let region = regions[*next];
                *next += 1;
                let referent = self.with_regions(referent, regions, next);
                self.cx.out.types.intern(TyKind::Reference {
                    mutable,
                    region,
                    referent,
                })
            }
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => {
                let elem = self.with_regions(elem, regions, next);
                self.cx.out.types.intern(TyKind::Array {
                    elem,
                    len_lo,
                    len_hi,
                })
            }
            TyKind::Slice(elem) => {
                let elem = self.with_regions(elem, regions, next);
                self.cx.out.types.intern(TyKind::Slice(elem))
            }
            TyKind::Tuple(items) => {
                let items = types.list(items).to_vec();
                let items: Vec<TyId> = items
                    .into_iter()
                    .map(|item| self.with_regions(item, regions, next))
                    .collect();
                self.cx.out.types.tuple(&items)
            }
            _ => ty,
        }
    }

    /// Checks `node` against a coercion target and coerces it.
    pub fn expr_coerce(&mut self, node: NodeId, target: T) -> TResult<()> {
        let t = self.expr(node, Expect::Has(target))?;
        self.coerce(node, t, target)
    }

    /// [`Body::expr_coerce`] for a call argument: a function item's target
    /// first takes what the pending goals determine (rustc's
    /// `resolve_vars_with_obligations`; the fixtures keep any other
    /// argument's coercion to an open target a unification,
    /// `impl-lifetimes/both-elided`, `trait-bounds/trait-call-wrong-type`),
    /// as does a `formal` reference target with an open referent (not an
    /// input the call's expected result gave) and a bare variable one that
    /// its bound gives another type ([`Body::bare_target`]) or that is an
    /// input of the trait's method called ([`Body::trait_input`]). `formal`
    /// is the call whose formal input `target` is (`None` for an input the
    /// call's expectation gives).
    pub fn arg_coerce(&mut self, node: NodeId, target: T, formal: Option<NodeId>) -> TResult<T> {
        if let View::Var(var) = self.view(target)
            && self.cx.semantics
        {
            self.sem.bare_vars.insert(var, ());
        }
        let waiting =
            self.inf.has_projection_work() || !self.goals.is_empty() || !self.pinned.is_empty();
        let decided = match formal {
            Some(call) if waiting => self.deciding(call, target),
            _ => None,
        };
        // An input that is a projection the earlier arguments decided is
        // its normal form for this one (`k(1i32, S { v: &x })` and `k(1i32,
        // if c { &x } else { &y })` for `fn k<T: A>(t: T, s: T::Out)`).
        if matches!(self.view(target), View::Var(_))
            && self.inf.has_projection_work()
            && self.pending_projection(target)
        {
            self.normalize_projections()?;
        }
        let arguments = self.sem.arguments;
        let member = self.called_member.take();
        let own = self.inf.goal_serial;
        let mut site = match formal.is_some() && self.closure_argument(node) {
            true => self.bare_target(None, target)?,
            false => None,
        };
        self.sem.argument_of = self.cx.semantics.then(|| (self.ungrouped(node), arguments));
        let t = self.expr(node, Expect::Has(target))?;
        let mut own_input = match member {
            Some((method, callee)) => self.open_trait_input(method, callee, target),
            None => None,
        }
        .is_some_and(|(_, on)| !matches!(self.view(on), View::Var(_)));
        if formal.is_some() {
            self.early_pins(target);
            if site.is_none() {
                site = self.bare_target(Some(t), target)?;
            }
            if own_input && self.open(target) {
                self.trait_input(member.map_or(NONE, |m| m.0), target)?;
            }
            own_input &= site.is_none() && !matches!(self.view(target), View::Var(_));
        }
        if matches!(self.view(t), View::FnItem(..))
            || self.open_referent(t, target)
            || formal.is_some() && self.open_reference_target(target)
        {
            self.argument_target(target)?;
        } else if self.goals.last().is_some_and(|g| g.serial >= own)
            && self.open_opaque(t)
            && self.opaque_argument_first(t, target, own)
        {
            self.progress_goals_window(own, vec![t])?;
        }
        self.sem.formal_proved = false;
        if self.cx.records_uses() {
            self.note_opening(node, t, target);
        }
        self.sem.argument = Some(arguments);
        let coerced = self.coerce(node, t, target);
        self.sem.argument = None;
        match (coerced, site) {
            // The bound that decided the target fails over the argument.
            (Err(_), Some(site)) => Err(self.error(site, super::solve::UNPROVED)),
            // (One an equality decided leaves that unmet.)
            (Err(_), None) if self.decided_by_equality(t, decided)? => Ok(t),
            // (One the callee's trait was selected for is the argument's.)
            (Err(e), None) if own_input && e.message == super::solve::UNPROVED => {
                Err(self.error(node, INCOMPATIBLE))
            }
            (Err(e), None) => Err(decided
                .and_then(|d| self.decided_failure(t, d))
                .unwrap_or(e)),
            (Ok(()), _) => Ok(t),
        }
    }

    /// Whether `t` is a local opaque application over pending arguments.
    pub(super) fn open_opaque(&mut self, t: T) -> bool {
        match self.inf.local_opaque(t) {
            Some((_, _, targs)) => targs.into_iter().any(|t| self.has_vars(t)),
            None => false,
        }
    }

    /// Checks an expression, records its type and threads divergence.
    pub fn expr(&mut self, node: NodeId, expect: Expect) -> TResult<T> {
        if walk::chain_head(self.ast, node).is_some() {
            return self.chain(node, expect);
        }
        let old = std::mem::replace(&mut self.div, false);
        let outer_dead = self.dead;
        self.dead |= old;
        let t = self.expr_kind(node, expect);
        self.dead = outer_dead;
        let t = t?;
        self.record(node, t);
        if self.is_never(t) {
            self.div = true;
        }
        self.div |= old;
        Ok(t)
    }

    fn expr_kind(&mut self, node: NodeId, expect: Expect) -> TResult<T> {
        let ast = self.ast;
        match ast.node(node).kind {
            Kind::Literal(lit) => self.literal(node, lit, expect),
            Kind::Name | Kind::Path { .. } | Kind::Qualified { .. } => self.path(node),
            Kind::Group(inner) => self.expr(inner, expect),
            Kind::Attributed { .. } => match walk::active(ast, self.configured, node) {
                Some(owned) if owned != node => self.expr(owned, expect),
                _ => Err(self.error(node, UNSUPPORTED)),
            },
            Kind::Tuple(items) if ast.list(items).is_empty() => {
                self.head_mismatch(node, super::aggr::Head::Tuple(0), expect)?;
                Ok(T::canon(ty::UNIT))
            }
            Kind::Tuple(items) => self.tuple_expr(node, items, expect),
            Kind::Array(items) => self.array_expr(node, items, expect),
            Kind::Repeat { value, count } => self.repeat_expr(node, value, count, expect),
            Kind::Struct { path, fields, base } => {
                self.struct_expr(node, path, fields, base, expect)
            }
            Kind::Range {
                start,
                end,
                inclusive,
            } => self.range_expr(node, (start, end, inclusive), expect),
            // An inline constant is typed with its body (rustc's typeck
            // root): its block, whose names the resolver kept from the
            // body's locals.
            Kind::Block {
                flavor: BlockFlavor::Label,
                stmts,
                tail,
            } => self.asm_label(node, stmts, tail),
            Kind::Block {
                flavor: flavor @ (BlockFlavor::Plain | BlockFlavor::Unsafe | BlockFlavor::Const),
                stmts,
                tail,
            } => {
                let context = u32::from(flavor == BlockFlavor::Unsafe);
                let constant = u32::from(flavor == BlockFlavor::Const);
                self.unsafe_depth += context;
                self.const_depth += constant;
                // An inline constant is a body of its own: no `return`
                // or loop of its holder reaches into it.
                let outer = (constant == 1).then(|| self.enter_inline_const(node));
                let known = match (outer.is_some(), expect) {
                    (true, Expect::Has(t)) => self.inline_expected(node, t),
                    _ => false,
                };
                let scope = self.block_scope(node);
                if let Some(s) = scope {
                    self.scopes.push(s);
                }
                let t = match self.pending_label.take() {
                    Some(label) => self.labeled_block(node, label, stmts, tail, expect),
                    None => self.block(stmts, tail, expect),
                };
                if scope.is_some() {
                    self.scopes.pop();
                }
                if let Some(outer) = outer {
                    self.leave_inline_const(outer);
                }
                self.unsafe_depth -= context;
                self.const_depth -= constant;
                match constant == 1 && !known {
                    true => t.map(|t| self.inline_result(node, t)),
                    false => t,
                }
            }
            Kind::Block { flavor, .. } => self.generated_block(node, flavor),
            Kind::Yield(value) => self.yield_expr(node, value),
            Kind::Expansion { items, tail } => self.block(items, tail, expect),
            Kind::If { .. } => self.if_chain(node, expect),
            Kind::Loop(inner) => self.loop_expr(node, inner, expect),
            Kind::While { cond, body } => self.while_expr(node, cond, body),
            Kind::For { pat, iter, body } => self.for_expr(node, pat, iter, body),
            Kind::Label { body, .. } => self.label(node, body, expect),
            Kind::Return(value) => self.return_expr(node, value),
            Kind::Break { value, .. } => self.break_expr(node, value),
            Kind::Continue(_) => self.continue_expr(node),
            Kind::Unary { op, operand } => self.unary(node, op, operand, expect),
            Kind::Match { scrutinee, arms } => self.match_expr(node, scrutinee, arms, expect),
            Kind::Closure { .. } => self.closure_expr(node, expect),
            Kind::ConstClosure(inner) => self.const_closure(node, inner, expect),
            Kind::OffsetOf { ty, fields } => self.offset_of(node, ty, fields),
            Kind::InlineAsm { options, .. } => self.inline_asm(node, options),
            Kind::TryBlock(block) => self.try_block(node, block, expect),
            _ => Err(self.error(node, UNSUPPORTED)),
        }
    }

    /// The scope name resolution opened for block `node`, keyed by its
    /// module's file inclusion.
    pub(super) fn block_scope(&self, node: NodeId) -> Option<u32> {
        let k = self.cx.k;
        // An anonymous constant's owner is the crate root; its blocks are
        // in its own module's unit (a whole graph's guest).
        let module = match self.def == k.root_def {
            true => self.module,
            false => k.scopes[k.defs[self.def as usize].scope as usize].module,
        };
        let unit = k.modules.get(module as usize).map_or(self.file, |m| m.unit);
        k.scope_of
            .get(&crate::names::node_key(unit, node.index()))
            .copied()
    }

    /// A block's statements and tail. Without a tail, a block whose
    /// statements definitely transfer control is `!`.
    pub fn block(
        &mut self,
        stmts: crate::syntax::ListId,
        tail: Option<NodeId>,
        expect: Expect,
    ) -> TResult<T> {
        let ast = self.ast;
        for &raw in ast.list(stmts) {
            // A statement's open aggregate expectations progress only the
            // goals the statement added.
            let outer = std::mem::replace(&mut self.arg_mark, self.inf.goal_serial);
            let reported = self.unreachable(NodeId::from_index(raw), true)?;
            let done = self.stmt(NodeId::from_index(raw));
            self.div_reported |= reported;
            self.arg_mark = outer;
            done?;
        }
        match tail {
            Some(tail) => {
                let reported = self.unreachable(tail, false)?;
                let t = self.expr(tail, expect);
                self.div_reported |= reported;
                t
            }
            None if self.div => Ok(T::canon(ty::NEVER)),
            None => Ok(T::canon(ty::UNIT)),
        }
    }

    /// Reports `node`, a block's next statement or its tail, when control
    /// has left the block before it, once: whether it has been.
    fn unreachable(&mut self, node: NodeId, statement: bool) -> TResult<bool> {
        if !self.div {
            self.div_reported = false;
            return Ok(false);
        }
        if self.div_reported || self.cx.deprecated.is_none() {
            return Ok(true);
        }
        let Some((node, statement)) = self.first_active(node, statement) else {
            return Ok(false);
        };
        let site = super::foreign::UnsafeLint {
            file: self.file,
            def: self.def,
            root: self.root.index(),
            node: node.index(),
            offset: self.ast.node(node).span.lo,
        };
        let lint = super::SiteLint::Unreachable(statement);
        self.cx.site_lint(site, lint)?;
        Ok(true)
    }

    /// The first statement or tail expression configuration keeps of
    /// statement (or tail) `node`, inside its attributes, and whether it
    /// is a statement: a macro's expansion has its own. An item is none.
    fn first_active(&self, mut node: NodeId, mut statement: bool) -> Option<(NodeId, bool)> {
        loop {
            node = walk::active(self.ast, self.configured, node)?;
            match self.ast.node(node).kind {
                Kind::Item(_) | Kind::EmptyStatement => return None,
                Kind::Statement { expr, .. } => {
                    let expr = walk::active(self.ast, self.configured, expr)?;
                    match self.ast.node(expr).kind {
                        Kind::Expansion { .. } => node = expr,
                        _ => return Some((expr, statement)),
                    }
                }
                Kind::Expansion { items, tail } => {
                    let first = self.ast.list(items).iter().find_map(|&raw| {
                        let item = NodeId::from_index(raw);
                        self.first_active(item, true).map(|_| item)
                    });
                    match (first, tail) {
                        (Some(item), _) => (node, statement) = (item, true),
                        (None, Some(tail)) => node = tail,
                        (None, None) => return None,
                    }
                }
                _ => return Some((node, statement)),
            }
        }
    }

    fn stmt(&mut self, node: NodeId) -> TResult<()> {
        let ast = self.ast;
        let t = match ast.node(node).kind {
            Kind::Let(id) => self.let_stmt(node, *ast.let_stmt(id))?,
            Kind::Statement { expr: inner, semi } => {
                // Configuration removed the statement's expression and so
                // the statement, as it removes a disabled `let`.
                if walk::active(ast, self.configured, inner).is_none() {
                    return Ok(());
                }
                if semi {
                    self.expr(inner, Expect::None)?
                } else {
                    let unit = T::canon(ty::UNIT);
                    let t = self.expr(inner, Expect::Has(unit))?;
                    self.coerce(inner, t, unit)?;
                    t
                }
            }
            Kind::Item(_) | Kind::EmptyStatement => T::canon(ty::UNIT),
            Kind::Attributed { owned, .. } => {
                if walk::is_disabled(self.configured, node) {
                    return Ok(());
                }
                self.stmt(owned)?;
                match self.nodes.last() {
                    Some(&(last, t)) if last == owned.index() => t,
                    _ => T::canon(ty::UNIT),
                }
            }
            Kind::Expansion { items, tail } => {
                let old = std::mem::replace(&mut self.div, false);
                let t = self.block(items, tail, Expect::None)?;
                self.div |= old;
                t
            }
            _ => return self.expr(node, Expect::None).map(|_| ()),
        };
        self.record(node, t);
        Ok(())
    }

    /// Progresses the goals a stored value added, those pushed since serial
    /// `goals`, before the value's type is generalized or read.
    fn progress_added(&mut self, goals: u32) -> TResult<()> {
        if self.inf.goal_serial == goals {
            return Ok(());
        }
        let start = self.goals_since(goals);
        if start == self.goals.len() {
            return Ok(());
        }
        self.sem.hold_bare = self.cx.semantics;
        self.sem.hold_failed = !self.cx.semantics;
        let progressed = self.progress_goals_from(start);
        (self.sem.hold_bare, self.sem.hold_failed) = (false, false);
        progressed
    }

    /// Lets the goals a value added since serial `goals` decide what the
    /// type `stored` of its place leaves open (`let parts: Vec<_> =
    /// text.split('-').collect();`): a later coercion of a part reads its
    /// type and tries no goal of an earlier statement
    /// ([`Body::progress_source_goals`]).
    pub(super) fn decide_stored(&mut self, stored: T, goals: u32) -> TResult<()> {
        match self.inf.goal_serial > goals && self.has_vars(stored) {
            true => self.progress_added(goals),
            false => Ok(()),
        }
    }

    fn let_stmt(&mut self, node: NodeId, stmt: crate::syntax::LetStmt) -> TResult<T> {
        // rustc gates `super let` at its keyword, where the statement
        // starts.
        if stmt.super_let && !self.cx.allows_super_let(self.file, node) {
            return Err(self.error(node, SUPER_LET));
        }
        let written = self.nodes.len();
        let target = match stmt.ty {
            Some(ty_node) => {
                let opened = match self.cx.semantics {
                    true => self.let_annotation(ty_node),
                    false => Vec::new(),
                };
                let target = self.annotation(ty_node)?;
                for ty in opened {
                    self.cx.out.types.reveal(ty);
                }
                self.annotation_queries(ty_node);
                target
            }
            None => self.inf.new_var(VarKind::General),
        };
        let written = written..self.nodes.len();
        self.let_needs(stmt.pat, stmt.init, stmt.ty, target);
        let autos = (self.inf.goal_serial, self.cx.leaks.records.len());
        let mut t = T::canon(ty::UNIT);
        if let Some(init) = stmt.init {
            let outer = self.sem.consumer.take();
            let goals = self.inf.goal_serial;
            let expected = match stmt.ty {
                Some(_) => self.aliased_expectation(target),
                None => target,
            };
            // The types view's local interns before its initializer's
            // borrows.
            let borrowing = match self.cx.types_view && stmt.ty.is_none() {
                true => self.ungrouped(init).index(),
                false => NONE,
            };
            let saved = std::mem::replace(&mut self.let_borrow, borrowing);
            let bound = (stmt.ty.is_none() && (self.cx.semantics || self.cx.types_view))
                .then(|| (self.ungrouped(init), self.ungrouped(stmt.pat)));
            let literal = std::mem::replace(&mut self.sem.let_init, bound);
            let value = self.expr(init, Expect::Has(expected));
            self.sem.let_init = literal;
            self.let_borrow = saved;
            self.sem.consumer = outer;
            let value = value?;
            self.ref_mut_scrutinee(init, &[stmt.pat])?;
            if self.is_never(value) {
                t = T::canon(ty::NEVER);
            }
            if stmt.ty.is_none() {
                self.root_text_type(stmt.pat);
            }
            // The goals its initializer added progress before an
            // unannotated local takes the initializer's type (the semantic
            // view's impl commits precede the local's generalization,
            // `dispatch-captured-lifetimes`), but a semantic goal on a known
            // `Self` or a bare variable formal ([`Body::unknown_self`]).
            if stmt.ty.is_none() && !self.is_never(value) {
                self.progress_added(goals)?;
            }
            match stmt.ty {
                // An inline constant's holder meets its own instance
                // ([`Body::inline_result`]).
                None if self.inline_initializer(init, value) => self.unify(init, target, value)?,
                None if !self.is_never(value)
                    && (!self.built_aggregate(init) || self.known_literal(init, value)) =>
                {
                    match self.inferred_reference(stmt.pat, init, value) {
                        Some(local) => {
                            self.unify(init, target, local)?;
                            // What decided the value decided the local.
                            let by = self.inf.decided_by(value);
                            self.inf.decide(target, by);
                        }
                        None => {
                            let outer =
                                std::mem::replace(&mut self.sem.let_coercion, self.cx.semantics);
                            let coerced = self.coerce(init, value, target);
                            self.sem.let_coercion = outer;
                            coerced?
                        }
                    }
                }
                _ => self.coerce(init, value, target)?,
            }
            match stmt.ty {
                None => self.let_wf(stmt.pat, init, target),
                Some(_) => self.decide_stored(target, goals)?,
            }
        }
        let bound = self.bindings.len();
        self.pp.local = stmt.els.is_none();
        let root = self.bind_pattern(stmt.pat, target, stmt.els.is_none(), stmt.init)?;
        self.pp.local = false;
        let bindings = bound..self.bindings.len();
        if let Some(init) = stmt.init {
            self.note_built_local(init, stmt.pat);
            self.let_autos(stmt.ty.unwrap_or(stmt.pat), target, autos);
        }
        self.local_builtin_wf((stmt.pat, stmt.init, stmt.ty), (target, written), bindings);
        if let (Some(els), Some(init)) = (stmt.els, stmt.init) {
            self.pp
                .conds
                .push((node.index(), init.index(), root, els.index()));
        }
        if let Some(els) = stmt.els {
            // The failure block is checked in the surrounding scope and
            // must diverge.
            let old = std::mem::replace(&mut self.div, false);
            let never = T::canon(ty::NEVER);
            let e = self.expr(els, Expect::Has(never))?;
            self.coerce(els, e, never)?;
            self.div = old;
        }
        Ok(t)
    }

    /// The semantic view types an annotated `let`'s initializer under the
    /// body's universal aliases once an open alias annotation created
    /// them ([`Pending::aliased_lets`](super::semantic::Pending)): the
    /// annotation, then itself under the aliases, the expectation its
    /// parts coerce to; the whole coerces to the annotation (projection:
    /// `let p: (fn(&'b u8), u8) = (g, 1)` coerces `g` to `fn(&'1 u8)`,
    /// then `(fn(&'1 u8), u8)` to the annotation.. `c11`, `n9`; a fn
    /// pointer's `for<'a> fn(&'1 u8, &'a u8)` follows its annotation,
    /// `captured-outer-input`, `c8`, `c15`).
    fn aliased_expectation(&mut self, target: T) -> T {
        if !self.cx.semantics || !self.sem.aliased_lets || self.aliases.is_empty() {
            return target;
        }
        let Some(ty) = self.complete(target) else {
            return target;
        };
        let aliased = self.cx.out.types.substitute(ty, &self.aliases);
        match aliased == ty {
            true => target,
            false => T::canon(aliased),
        }
    }

    /// A root text literal pattern types its `&'static` literal before it
    /// inspects the initializer's inferred reference type (fixture
    /// `text/accept-byte-empty-array`).
    fn root_text_type(&mut self, mut pat: NodeId) {
        let ast = self.ast;
        loop {
            match ast.node(pat).kind {
                Kind::Group(inner) => pat = inner,
                Kind::Pattern {
                    flavor: crate::syntax::PatFlavor::Or,
                    children,
                    ..
                } => match ast.list(children).first() {
                    Some(&first) => pat = NodeId::from_index(first),
                    None => return,
                },
                Kind::Literal(lit) => {
                    let referent = match *ast.literal(lit) {
                        crate::syntax::LitValue::Str(_) => super::ty::STR,
                        crate::syntax::LitValue::ByteStr(text) => {
                            let file = &self.cx.k.files[self.file as usize];
                            let len = file.ast.text(&file.text, text).len() as u64;
                            self.cx.out.types.intern(TyKind::array(super::ty::U8, len))
                        }
                        _ => return,
                    };
                    self.static_ref(referent);
                    return;
                }
                _ => return,
            }
        }
    }

    /// `template` with its type and const parameters replaced by the
    /// arguments `targs` of a viewed generic type.
    pub fn instantiate_with(&mut self, template: TyId, targs: super::infer::Children) -> T {
        // A projection without parameters still normalizes.
        if !self.cx.out.types.has_params(template) && !self.cx.out.types.has_projections(template) {
            return T::canon(template);
        }
        let types = &self.cx.out.types;
        let count = self.inf.child_count(targs, types);
        let args: Vec<T> = (0..count)
            .map(|at| self.inf.child(targs, types, at))
            .collect();
        self.inf
            .instantiate(&mut self.cx.out.types, template, &args)
    }

    /// Binds a simple identifier, wildcard or grouped pattern to `t`.
    pub fn pattern(&mut self, pat: NodeId, t: T) -> TResult<()> {
        let ast = self.ast;
        match ast.node(pat).kind {
            Kind::Binding {
                by_ref: false,
                sub: None,
                ..
            }
            | Kind::Receiver { .. } => {
                let key = crate::names::node_key(self.file, pat.index());
                let Some(&def) = self.cx.def_at.get(&key) else {
                    return Err(self.error(pat, UNSUPPORTED));
                };
                self.locals.insert(def, t);
                self.bindings.push((def, t));
                self.fact(pat, PFact::Binding(def));
            }
            Kind::Wildcard => {}
            Kind::Group(inner) => self.pattern(inner, t)?,
            _ => return Err(self.error(pat, UNSUPPORTED)),
        }
        self.record(pat, t);
        Ok(())
    }

    /// The root local definition of an assignment place: a local, or a
    /// field, index or dereference projection of one. A projection of
    /// another value (`f().0`, `*g()`) is a place without a local root
    /// ([`NONE`]), as rustc's place expressions.
    pub fn local_place(&mut self, place: NodeId) -> TResult<u32> {
        let ast = self.ast;
        let mut node = place;
        let mut projected = false;
        loop {
            match ast.node(node).kind {
                Kind::Group(inner) => node = inner,
                Kind::Field { value, .. }
                | Kind::Index { value, .. }
                | Kind::Unary {
                    op: UnOp::Deref,
                    operand: value,
                } => {
                    node = value;
                    projected = true;
                }
                _ => break,
            }
        }
        if !matches!(
            ast.node(node).kind,
            Kind::Name | Kind::Path { .. } | Kind::Qualified { .. }
        ) {
            let literal = matches!(
                ast.node(node).kind,
                Kind::Literal(_) | Kind::DeferredLiteral(_)
            );
            if projected && !literal {
                return Ok(NONE);
            }
            return Err(self.error(place, "assignment requires a place"));
        }
        match self.cx.reference(self.file, node, Ns::Value) {
            Some(def)
                if matches!(
                    self.cx.k.defs[def as usize].kind,
                    DefKind::Local | DefKind::Parameter
                ) =>
            {
                Ok(def)
            }
            // A primitive constant (`u32::MAX`) is a value, as a literal
            // is (the reference's message).
            Some(def) if self.cx.primitive_const(def).is_some() => {
                Err(self.error(place, "assignment requires a place"))
            }
            // A projection of a constant is a place of its temporary
            // (`S::C.0 = 3`, rustc's `const_item_mutation` lint).
            Some(def) if projected && self.cx.k.defs[def as usize].kind == DefKind::Const => {
                Ok(NONE)
            }
            // A static is a place of its own
            // (`generic-captures/cleanup`: `unsafe { COUNT += 1 }` in a
            // destructor).
            Some(def) if self.cx.k.defs[def as usize].kind == DefKind::Static => Ok(NONE),
            _ => Err(self.error(place, "assignment requires a local place")),
        }
    }

    /// `&'static referent`.
    pub(super) fn static_ref(&mut self, referent: TyId) -> TyId {
        self.cx.out.types.intern(TyKind::Reference {
            mutable: false,
            region: super::ty::Region::STATIC,
            referent,
        })
    }

    /// Checks a built-in operator's operand class now when the type is
    /// known, or once the body's types are resolved.
    pub fn check_class(&mut self, node: NodeId, t: T, class: OpClass, op: Operator) -> TResult<()> {
        let t = self.inf.shallow(t);
        match self.view(t) {
            View::Var(var) => {
                let ok = match (self.inf.var_kind(var), class) {
                    (VarKind::General, _) => {
                        self.fact(node, PFact::Check { ty: t, class, op });
                        true
                    }
                    (VarKind::Int, OpClass::Signed) => {
                        self.fact(node, PFact::Check { ty: t, class, op });
                        true
                    }
                    (VarKind::Float, OpClass::Logical) => false,
                    _ => true,
                };
                if ok {
                    Ok(())
                } else {
                    Err(self.error(node, op.message()))
                }
            }
            _ => {
                let ty = t.as_canon();
                match ty {
                    Some(ty) if class_admits(class, ty) => Ok(()),
                    // An opaque operand owes the operator's trait, which
                    // its bounds never publish (`hidden-equality`).
                    Some(ty) if matches!(self.cx.out.types.kind(ty), TyKind::Opaque { .. }) => {
                        Err(self.error(node, super::solve::UNPROVED))
                    }
                    // A value no builtin operator takes (a reference,
                    // aggregate, parameter, ...: not a primitive or raw
                    // pointer) is not a scalar, a unary operator's at its
                    // operand (the reference's).
                    Some(ty)
                        if !matches!(
                            self.cx.out.types.kind(ty),
                            TyKind::Prim(_) | TyKind::Never | TyKind::Pointer { .. }
                        ) =>
                    {
                        let at = match (op, self.ast.node(node).kind) {
                            (Operator::Unary, Kind::Unary { operand, .. }) => operand,
                            _ => node,
                        };
                        Err(self.error(at, super::refcast::NOT_SCALAR))
                    }
                    _ => Err(self.error(node, op.message())),
                }
            }
        }
    }

    /// Applies defaults and resolves the body's facts to canonical types.
    pub(super) fn finish(&mut self) -> TResult<()> {
        for (node, residual, ret, r) in std::mem::take(&mut self.try_goals) {
            self.push_member_goal(node, residual, vec![ret, r], None);
        }
        self.settle_compounds()?;
        for t in std::mem::take(&mut self.sem.settled) {
            self.cx.out.types.reveal(t);
        }
        // Trait goals progress before and after numeric defaults. One that
        // fails only now is reported after a projection inference left
        // open (`array-header-arguments/wrong-length`).
        if let Err(e) = self.process_goals() {
            return Err(match self.first_unresolved() {
                Some((node, left @ (Left::Projection | Left::Constant)))
                    if e.message == super::solve::UNPROVED && !self.waits_for_opaque(node) =>
                {
                    self.unresolved(node, left)
                }
                _ => e,
            });
        }
        if self.cx.semantics {
            self.open_wf_hints()?;
        }
        self.refused_projection()?;
        self.numeric_casts();
        self.inf.apply_defaults();
        // A default decides the operator of a cast's operand (`(&42u8 >>
        // 4) as usize`), as rustc selects before its cast checks.
        if !self.projection_casts.is_empty() {
            self.normalize_projections()?;
        }
        self.finish_casts()?;
        self.check_casts();
        self.projection_casts(false)?;
        self.finish_goals()?;
        if !self.cx.semantics {
            self.end_view_aliases();
        }
        self.projection_casts(true)?;
        if !self.asms.is_empty() {
            self.finish_asms()?;
        }
        self.assumed_self_proofs();
        if !self.sem.proofs.callables.is_empty() {
            self.callable_deferred_proofs();
        }
        let root_error = TypeError::new(
            self.file,
            self.ast.node(self.root).span.lo,
            ANNOTATIONS_NEEDED,
        );
        if !self.const_args.is_empty() {
            self.closed_constants(&root_error)?;
        }
        self.finish_unsizings(&root_error)?;
        self.open_applications();
        if !self.sem.proofs.callable_hits.is_empty() {
            self.callable_first_instances();
        }
        for t in std::mem::take(&mut self.sem.literals) {
            self.resolve(t);
        }
        self.proved_storage();
        // (Types it left open are its failure too.)
        let nodes = self.write_nodes(&root_error);
        if let Some(error) = self.unmet_equality.take() {
            return Err(error);
        }
        let lazy_nodes = nodes?;
        self.list_equality_steps();
        self.settle_copies()?;
        self.finish_closures()?;
        self.prefix_checks_before(u32::MAX);
        for (at, t) in std::mem::take(&mut self.sem.lazy_lets) {
            if let Some(ty) = self.resolve(t) {
                self.set_coerced(at as usize, ty);
            }
        }
        self.settle_open_operators();
        self.use_needs()?;
        self.annotation_norms()?;
        // Lexical picks' deferred types, in pick order, before the lazy
        // borrows (`region-obligation-pending`, `receiver-trait-capture`).
        for node in std::mem::take(&mut self.sem.lexical_picks) {
            self.intern_lexical_pick(node)?;
        }
        self.intern_borrows();
        for (at, to) in std::mem::take(&mut self.sem.reified) {
            let item = match self.regions[at] {
                RegionRecord::Coercion { actual, .. } => actual,
                _ => NONE,
            };
            let keep = item != NONE && self.item_regions(item);
            let target = self.resolve(to);
            if let RegionRecord::Coercion { kind, expected, .. } = &mut self.regions[at] {
                match target {
                    Some(t) if keep => *expected = t,
                    _ => *kind = "",
                }
            }
        }
        for (at, to) in std::mem::take(&mut self.sem.retarget) {
            if let Some(t) = self.resolve(to)
                && let RegionRecord::Coercion { expected, .. } = &mut self.regions[at]
            {
                *expected = t;
            }
        }
        for at in lazy_nodes {
            let (node, t) = self.nodes[at];
            let ty = self.resolve(t).ok_or_else(|| root_error.clone())?;
            // A block whose tail was coerced has a later record.
            if self.nodes.get(at + 1).is_none_or(|next| next.0 != node) {
                self.cx
                    .set_node_type(self.file, NodeId::from_index(node), ty);
            }
        }
        for (node, t) in std::mem::take(&mut self.inline_expect) {
            if let Some(ty) = self.resolve(t) {
                let key = crate::names::node_key(self.file, node.index());
                self.cx.out.inline_types.insert(key, ty);
            }
        }
        self.prove_opaque_goals()?;
        self.defining_rows();
        // The locals' and temporaries' normalized storage, before the value
        // goals (`field-normalization/conditional-lifetimes`).
        if self.cx.semantics {
            self.alias_instances();
            self.end_view_aliases();
            self.locals_storage();
        }
        if self.cx.semantics {
            self.finish_wf()?;
        }
        // The types a body uses are checked from its physical module.
        for at in 0..self.nodes.len() {
            let (node, _) = self.nodes[at];
            let node = NodeId::from_index(node);
            let ty = self.cx.out.node_types[self.file as usize][node.index() as usize];
            if self.cx.names_private(ty, self.module) {
                return Err(self.error(node, PRIVATE_TYPE));
            }
        }
        for at in 0..self.facts.len() {
            let (node, fact) = self.facts[at];
            if matches!(fact, PFact::Method { .. }) && !self.sem.deferred_picks.is_empty() {
                self.intern_deferred_pick(node);
            }
            let node = NodeId::from_index(node);
            self.late_wf.fact = at as u32;
            if let Some(fact) = self.materialize(node, fact)? {
                self.cx.fact(self.file, node, fact);
            }
        }
        self.finish_late_wf()?;
        self.finish_patterns()?;
        let reads = std::mem::take(&mut self.sem.early_reads);
        let values = std::mem::take(&mut self.sem.value_reads);
        if self.cx.semantics {
            self.finish_semantics()?;
        }
        // The parameters the owner's where clauses size (`where Self:
        // Copy`), found at the first unsized-looking binding.
        let mut sized: Option<Vec<u32>> = None;
        for at in 0..self.bindings.len() {
            let (def, t) = self.bindings[at];
            let ty = self.resolve(t).ok_or_else(|| root_error.clone())?;
            if at >= self.unsized_params && !self.storage_sized(ty, &mut sized) {
                return Err(self.unsized_local());
            }
            self.cx.out.def_ty[def as usize] = ty;
        }
        // A body lists its pending regions before their coercions.
        self.regions
            .retain(|r| !matches!(r, RegionRecord::Coercion { kind: "", .. }));
        let semantics = self.cx.semantics;
        self.regions
            .sort_by_key(|r| (r.rank(), !(semantics && r.receiver())));
        for r in &mut self.regions {
            r.strip_receiver();
        }
        if self.cx.semantics {
            self.cx
                .note_recorded_regions(self.file, self.root.index(), &self.regions);
        }
        self.publish_regions();
        self.early_read_storage(reads)?;
        self.value_layouts(values);
        Ok(())
    }

    /// Whether storage of type `ty` is sized, by its bit, the owner's
    /// assumptions or the parameters its where clauses size (`sized`, found
    /// once), and so is its completed tail (`let value: S<u16>`).
    pub(super) fn storage_sized(&mut self, ty: TyId, sized: &mut Option<Vec<u32>>) -> bool {
        if !self.cx.out.types.is_sized(ty) && sized.is_none() {
            *sized = Some(self.cx.sized_params(self.def));
        }
        let types = &self.cx.out.types;
        (types.is_sized(ty)
            || self.cx.out.records.sized_assumed(types, ty)
            || types.sized_given(ty, sized.as_deref().unwrap_or(&[])))
            && self.cx.tail_sized_here(ty)
    }

    /// The body's error for storage without a size.
    pub(super) fn unsized_local(&self) -> TypeError {
        let root = self.ast.node(self.root).span.lo;
        TypeError::new(self.file, root, UNSIZED_LOCAL)
    }

    /// Whether each associated constant use's arguments are known: an open
    /// const argument is reported at its path, an open type argument as
    /// the body's (`omitted-owner-arguments/generic-undetermined`).
    fn closed_constants(&mut self, root_error: &TypeError) -> TResult<()> {
        for at in 0..self.facts.len() {
            let (node, PFact::Constant { def, first, count }) = self.facts[at] else {
                continue;
            };
            for i in 0..count {
                let t = self.const_args[(first + i) as usize];
                if self.known_canon(t).is_some() || self.resolve(t).is_some() {
                    continue;
                }
                let term = self.cx.params_of(def)[i as usize].term;
                return match self.cx.out.types.kind(term) {
                    TyKind::ConstParam { .. } => {
                        Err(self.error(NodeId::from_index(node), ANNOTATIONS_NEEDED))
                    }
                    _ => Err(root_error.clone()),
                };
            }
        }
        Ok(())
    }

    pub(super) fn resolve(&mut self, t: T) -> Option<TyId> {
        self.inf.resolve(t, &mut self.cx.out.types)
    }

    pub(super) fn resolved(&mut self, t: T) -> TResult<TyId> {
        self.resolve(t).ok_or_else(|| {
            TypeError::new(
                self.file,
                self.ast.node(self.root).span.lo,
                ANNOTATIONS_NEEDED,
            )
        })
    }

    /// The obligation a use of generic `item` in this body fails, if any;
    /// a parameter the body's where clauses size (`where Self: Sized` on
    /// a trait member) meets a Sized requirement.
    /// A Copy or Clone need a closure's unstated environment decides
    /// waits for capture analysis ([`super::capture::Owed`]).
    pub(super) fn body_obligation(&mut self, node: NodeId, item: TyId) -> Option<&'static str> {
        self.cx.closure_owed.owing = true;
        let message = self.body_obligation_now(item);
        self.cx.closure_owed.owing = false;
        if !self.cx.closure_owed.scratch.is_empty() {
            self.cx
                .closure_owed
                .stamp(self.def, self.file, node, &self.aliases);
        }
        // The reference tells a call that passes or returns the unsized
        // value from others, and an inferred argument from a written.
        if message != Some(super::assume::ARGUMENT_SIZED) {
            return message;
        }
        match (self.calls_unsized(node, item), self.use_writes_args(node)) {
            (true, _) => Some(super::sizecheck::UNSIZED_CALL),
            (false, true) => message,
            (false, false) => Some(super::objcoerce::UNSIZED_SOURCE),
        }
    }

    fn body_obligation_now(&mut self, item: TyId) -> Option<&'static str> {
        let given = super::envbounds::Given {
            aliases: &self.aliases,
            ..Default::default()
        };
        let message = self.cx.call_obligation_given(item, given)?;
        let (sized, env) = (self.cx.sized_params(self.def), self.env());
        if sized.is_empty() && env.is_empty() {
            return Some(message);
        }
        let given = super::envbounds::Given {
            sized: &sized,
            aliases: &self.aliases,
            env: &env,
        };
        self.cx.call_obligation_given(item, given)
    }

    fn materialize(&mut self, node: NodeId, fact: PFact) -> TResult<Option<Fact>> {
        Ok(Some(match fact {
            PFact::Binding(def) => Fact::Binding(def),
            PFact::Control(target) => Fact::Control(target),
            PFact::Literal { lit, ty, negated } => {
                let ty = self.resolved(ty)?;
                Fact::Scalar(self.scalar(node, lit, ty, negated)?)
            }
            PFact::Unary {
                negate,
                operand,
                literal,
            } => Fact::Unary {
                negate,
                operand: self.resolved(operand)?,
                literal,
            },
            PFact::Binary { op, left, right } => Fact::Binary {
                op,
                left: self.resolved(left)?,
                right: self.resolved(right)?,
            },
            PFact::Cast { source, target } => {
                let source = self.resolved(source)?;
                let target = self.resolved(target)?;
                let kind = match self.classify_cast(source, target) {
                    Ok(kind) => kind,
                    Err(message) => return Err(self.cast_error(node, source, message)),
                };
                Fact::Cast {
                    kind,
                    source,
                    target,
                }
            }
            PFact::Call { signature } => {
                self.site_result_at(node);
                let signature = self.resolved(signature)?;
                let signature = self.selected_callable(node, signature);
                // The types view lists a call's signature: a callable
                // object's is hidden where the object is lowered
                // ([`Types::seal`](super::ty::Types::seal)).
                if self.cx.types_view {
                    self.cx.out.types.reveal(signature);
                }
                Fact::Call { signature }
            }
            PFact::Assign {
                def,
                op,
                left,
                right,
            } => Fact::Assign {
                def,
                op,
                left: self.resolved(left)?,
                right: self.resolved(right)?,
            },
            PFact::Adjust { kind, target } => Fact::Adjust {
                kind,
                target: self.resolved(target)?,
            },
            PFact::Reborrow {
                borrow,
                unsize,
                derefs,
            } => Fact::Reborrow {
                borrow,
                unsize,
                derefs,
            },
            PFact::Field(field) => Fact::Field(field),
            PFact::Aggregate(variant) => Fact::Aggregate(variant),
            PFact::Inherited { field, ty } => Fact::Inherited {
                field,
                ty: self.resolved(ty)?,
            },
            PFact::AutoDeref(count) => Fact::AutoDeref(count),
            PFact::Uncoerced => Fact::Uncoerced,
            PFact::OpenReferent => Fact::OpenReferent,
            PFact::OpenElement => Fact::OpenElement,
            PFact::FreeElement => Fact::FreeElement,
            PFact::WrittenArgs(written) => Fact::WrittenArgs(written),
            PFact::Callable {
                borrow,
                derefs,
                receiver,
            } => Fact::Callable {
                borrow,
                derefs,
                receiver: self.resolved(receiver)?,
            },
            PFact::AsyncCall { callee, signature } => Fact::AsyncCall {
                callee: self.resolved(callee)?,
                signature: self.resolved(signature)?,
            },
            PFact::OffsetStep { callee, step } => {
                let (variant, field, ty) = self.offset_fields[step as usize];
                self.offset_field(node, ty)?;
                Fact::OffsetStep {
                    callee: self.resolved(callee)?,
                    variant,
                    field,
                }
            }
            PFact::Asm { signature, record } => Fact::Asm {
                signature: self.resolved(signature)?,
                record,
            },
            PFact::DerefStep {
                callee,
                signature,
                derefs,
                ..
            } => {
                let callee = self.resolved(callee)?;
                if let Some(message) = self.body_obligation(node, callee) {
                    return Err(self.error(node, message));
                }
                Fact::DerefStep {
                    callee,
                    signature: self.resolved(signature)?,
                    derefs,
                }
            }
            PFact::CoerceStep {
                callee,
                signature,
                derefs,
            } => {
                let callee = self.resolved(callee)?;
                if let Some(message) = self.body_obligation(node, callee) {
                    return Err(self.error(node, message));
                }
                Fact::CoerceStep {
                    callee,
                    signature: self.resolved(signature)?,
                    derefs,
                }
            }
            PFact::Residual { callee, signature } => {
                let callee = self.resolved(callee)?;
                if let Some(message) = self.body_obligation(node, callee) {
                    return Err(self.error(node, message));
                }
                Fact::Residual {
                    callee,
                    signature: self.resolved(signature)?,
                }
            }
            PFact::Poll { callee, signature } => {
                let callee = self.resolved(callee)?;
                if let Some(message) = self.body_obligation(node, callee) {
                    return Err(self.error(node, message));
                }
                Fact::Poll {
                    callee,
                    signature: self.resolved(signature)?,
                }
            }
            PFact::Method {
                callee,
                derefs,
                borrow,
                unsize,
            } => {
                let callee = self.resolved(callee)?;
                if let Some(message) = self.body_obligation(node, callee) {
                    return Err(self.error(node, message));
                }
                Fact::Method {
                    callee,
                    derefs,
                    borrow,
                    unsize,
                }
            }
            PFact::Check { ty, class, op } => {
                let ty = self.resolved(ty)?;
                if !class_admits(class, ty) {
                    return Err(self.error(node, op.message()));
                }
                return Ok(None);
            }
            PFact::Bounds(item) => {
                let ty = self.resolved(item)?;
                if let Some(message) = self.body_obligation(node, ty) {
                    let e = self.error(node, message);
                    // An aggregate's built-in bounds are proved late; a
                    // closure body's failures precede its holder's.
                    if !self.late_bounds(ty, message) {
                        return Err(self.closures_first(e));
                    }
                    self.defer_fact(e);
                }
                return Ok(None);
            }
            PFact::Copy(elem) => {
                let ty = self.resolved(elem)?;
                self.repeat_copy(node, ty)?;
                return Ok(None);
            }
            PFact::Retracted => return Ok(None),
            PFact::Constant { def, first, count } => {
                let mut args = Vec::with_capacity(count as usize);
                for at in first..first + count {
                    let t = self.const_args[at as usize];
                    args.push(self.resolved(t)?);
                }
                let args = self.cx.out.types.intern_list(&args);
                let key = crate::names::node_key(self.file, node.index());
                self.cx.out.const_uses.insert(key, (def, args));
                if self.cx.semantics && !self.aliases.is_empty() {
                    self.cx.use_aliases.insert(key, self.aliases.clone());
                }
                let root = self.root.index();
                self.cx.consts.record(key, self.def, self.file, root);
                return Ok(None);
            }
        }))
    }
}

/// Whether a resolved operand type is in an operator class.
pub fn class_admits(class: OpClass, ty: TyId) -> bool {
    let int = ty::as_int(ty);
    let float = ty::as_float(ty).is_some();
    match class {
        OpClass::Signed => int.is_some_and(IntTy::is_signed) || float,
        OpClass::Numeric => int.is_some() || float,
        OpClass::Logical => int.is_some() || ty == ty::BOOL,
        OpClass::Comparable => int.is_some() || float || ty == ty::BOOL || ty == ty::CHAR,
    }
}

/// The branches a join met through fresh reference regions, each with its
/// own type, and the facts their coercions into the join recorded
/// ([`Body::join`]): a match's every arm once a reference join records
/// one ([`Body::join_arms`]), so `let e: &[u8] = match b { 0 => b"ab", 1
/// => b"cd", _ => b"ef" }` unsizes each arm (stage 1's `quoted`).
pub(super) struct Joined {
    pub branches: Vec<(NodeId, T)>,
    pub facts: Vec<std::ops::Range<usize>>,
}

impl Joined {
    /// Branches `a` and `b` whose coercions recorded facts `start..middle`
    /// and `middle..end`.
    pub fn pair(
        a: (NodeId, T),
        b: (NodeId, T),
        (start, middle, end): (usize, usize, usize),
    ) -> Joined {
        Joined {
            branches: vec![a, b],
            facts: vec![start..middle, middle..end],
        }
    }
}
