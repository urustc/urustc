//! Body construction: one pass over each body's typed syntax.
//!
//! Construction is a loop over an explicit task stack. An expression task
//! pushes its continuation and then its operands, so operands complete
//! left to right and leave their values on the result stack for the
//! continuation. Control constructs ([`super::control`]) add continuations
//! between operands for their branches and blocks.
//!
//! The current block is the cursor. A transfer terminates it and leaves no
//! cursor; until a construct switches to a block with an incoming path,
//! syntax is still walked (so frames and scopes stay balanced) but emits
//! nothing: no values, locals, blocks or statements. A block allocated
//! while reachable but never entered by any path is empty and ends in
//! `unreachable` at the construct that allocated it.
//!
//! Storage is a stack of live locals, the extended storage of the
//! completed `let`s and the remainder-scope markers of the open ones
//! ([`super::extended`]). A scope records the stack depth at its entry;
//! leaving it ends the storage above that depth (one `dead`, or one
//! `end-storage` along the locals' storage links, and one record for the
//! extended storage) and pops it. Transfers end the storage they leave
//! without popping, since the code after them is unreachable until the
//! scope closes.
//!
//! Attributed statements, blocks and other expressions whose attributes
//! the lints read open lint scopes ([`crate::lints::Scope`]) for their
//! subtree, reachable or not; each `;` statement's discard records the
//! innermost one. A function body's own inner attributes belong to the
//! function's levels instead.

use super::extended::{Entry, Floors, LetMark};
use super::{
    Block, Bodies, BodyKind, BodyRecord, EndKind, Local, Place, Role, Rvalue, Stmt, StmtKind, Term,
};
use super::{ProjKind, Value, control::Arms};
use crate::expand::Expanded;
use crate::lints::Scope;
use crate::lints::discard::{BodyLints, Discard};
use crate::names::{Crate, DefKind, FxMap, NONE, walk};
use crate::regions::facts::Coercion;
use crate::syntax::config::Configured;
use crate::syntax::{Ast, BinOp, ItemKind, Kind, LetStmt, NodeId, UnOp};
use crate::types::ty::{self, TyId, TyKind};
use crate::types::{AdjustKind, CastKind, Fact, FnRecord, InitRecord, Typed};

/// The flag of a `local_of` entry naming a binding's guard view.
const VIEW: u32 = 1 << 31;

/// A pending step of construction.
#[derive(Clone, Copy, Debug)]
pub(super) enum Task {
    Expr(NodeId),
    /// A closure expression's value.
    Closure(NodeId),
    Stmt(NodeId),
    /// Pushes the unit value of a block or return without an operand.
    Unit(NodeId),
    /// Applies the node's adjustments to the top result.
    Adjust(NodeId),
    /// Drops the top result.
    Discard,
    BlockEnd {
        node: NodeId,
        depth: u32,
    },
    StmtEnd(NodeId),
    LetEnd(NodeId),
    Unary(NodeId),
    Binary(NodeId),
    Assign(NodeId),
    Compound(NodeId),
    /// A destructuring assignment's leaf values, once its right operand's
    /// place is formed.
    DestructureRead {
        node: NodeId,
        left: NodeId,
    },
    /// Its store to leaf `leaf`, once the leaf's place is formed.
    DestructureStore {
        node: NodeId,
        leaf: NodeId,
    },
    /// The place of leaf `.0`, once the values are read.
    DestructurePlace(NodeId),
    /// Its unit value, after what its right operand extended ends.
    DestructureEnd {
        node: NodeId,
        depth: u32,
    },
    /// An inline assembly block's call, once its operands are
    /// evaluated.
    Asm(NodeId),
    /// An inline assembly output's place, formed in operand order after
    /// its input.
    AsmPlace(NodeId),
    Cast(NodeId),
    Call(NodeId),
    /// A method call's callee value.
    MethodCallee(NodeId),
    /// A method call's adjusted receiver from its place.
    MethodReceiver(NodeId),
    /// An overloaded comparison's right operand's autoref.
    OperandBorrow(NodeId),
    /// A callable-bound call's borrowed callee from its place (closure
    /// typing's `Fn`/`FnMut`).
    CallableReceiver(NodeId),
    Return(NodeId),
    Break(NodeId),
    IfCond {
        node: NodeId,
        depth: u32,
        merge: u32,
        arms: Arms,
    },
    IfArm {
        node: NodeId,
        depth: u32,
        merge: u32,
        arms: Arms,
        then: bool,
    },
    LoopEnd(NodeId),
    /// A `for` loop's `into_iter` call once its source is evaluated.
    ForInto(NodeId),
    /// A `?` operator once its `branch` callee and operand are
    /// evaluated.
    Try(NodeId),
    /// An `.await` once its `into_future` callee and operand are
    /// evaluated.
    Await(NodeId),
    /// A `yield` once its value is evaluated.
    Yield(NodeId),
    /// The end of a `for` loop's body: `depth` is the storage below the
    /// hidden iterator.
    ForBody {
        node: NodeId,
        depth: u32,
    },
    WhileCond {
        node: NodeId,
        depth: u32,
        inner: u32,
    },
    WhileBody(NodeId),
    LabeledEnd {
        node: NodeId,
        depth: u32,
    },
    ShortLeft {
        node: NodeId,
        depth: u32,
        merge: u32,
        arms: Arms,
    },
    ShortRight {
        node: NodeId,
        depth: u32,
        merge: u32,
        join: u32,
        /// The short path's block and the left value it stores.
        short: u32,
        left: u32,
    },
    /// The body's root value: ends the outermost storage and returns.
    BodyEnd(NodeId),
    /// Leaves the current lint scope.
    ScopeEnd,
    /// Moves the value result into a temporary place.
    Temporary,
    /// A dereference's projection, from its operand's place.
    Project(NodeId),
    /// The loans view's order of an index and its base's projections:
    /// once the base is a place, and once the index is evaluated.
    IndexBase(NodeId),
    IndexLate,
    /// Reads a dereference's place.
    ReadPlace(NodeId),
    BorrowEnd(NodeId),
    /// A raw address of a raw pointer's own referent: the pointer's value
    /// retyped.
    RawRetype(NodeId),
    Reborrow(NodeId),
    /// The mutable reference place a raw pointer cast reborrows: the cast.
    CastReborrow(NodeId),
    /// A tuple or array from its evaluated elements.
    Aggregate(NodeId),
    Repeat(NodeId),
    /// A struct expression from its initializers and optional base place.
    StructEnd(NodeId),
    /// Ends `let _ = place` once the place is formed.
    LetPlaceEnd(NodeId),
    /// A match's arms, once its scrutinee place is formed.
    MatchArms(NodeId),
    /// The end of the current arm of the innermost match.
    ArmEnd(NodeId),
    /// The end of the innermost guarded arm's guard chain.
    GuardEnd,
    /// The end of a statement's temporaries' scope.
    TempScopeEnd(NodeId),
    /// A `try` block's `from_output` call on its tail.
    TryOutput(NodeId),
    /// A `try` block's end: its value joins its `?`s' breaks.
    TryBlockEnd {
        node: NodeId,
        depth: u32,
    },
    /// A block tail's temporaries' scope opens (with destruction): of
    /// this expression, or of one around it.
    TailStart(Option<NodeId>),
    /// It ends: its unconsumed owning temporaries are destroyed, except
    /// the tail's value.
    TailEnd(NodeId),
    /// The tail of a block entered at this storage depth, without a
    /// scope of its own (before edition 2024), begins.
    PlainTailStart(u32),
    PlainTailEnd,
    /// The end of the innermost `let`-`else` statement's else block.
    LetElseEnd(NodeId),
    /// A rooted `let`, once its initializer's place is formed.
    LetPatternEnd(NodeId),
    /// A condition chain operand continuing to `then` or `els`; the
    /// chain's bindings start at storage `depth`.
    Chain {
        node: NodeId,
        then: u32,
        els: u32,
        depth: u32,
    },
    /// The right operand of a chain's `&&`, starting in `mid`.
    ChainRight {
        node: NodeId,
        then: u32,
        els: u32,
        mid: u32,
        depth: u32,
    },
    /// A boolean chain operand, once evaluated; its temporaries start at
    /// `operand`.
    ChainBool {
        node: NodeId,
        then: u32,
        els: u32,
        depth: u32,
        operand: u32,
    },
    /// A let chain operand, once its input's place is formed.
    ChainLet {
        node: NodeId,
        then: u32,
        els: u32,
        depth: u32,
    },
    /// An `if` whose condition chain is built: its arms.
    IfChain {
        node: NodeId,
        depth: u32,
        merge: u32,
        arms: Arms,
    },
    /// A `while` whose condition chain is built: its body in `inner`.
    WhileChain {
        node: NodeId,
        depth: u32,
        inner: u32,
    },
    /// The end of such a `while`'s body: ends the chain's bindings.
    WhileChainBody {
        node: NodeId,
        depth: u32,
    },
}

/// A transfer target: a loop, `while` or labeled block.
#[derive(Clone, Copy, Debug)]
pub(super) struct Frame {
    /// The target node of type checking's control facts.
    pub node: u32,
    /// The block `continue` enters, or [`NONE`] for a labeled block.
    pub header: u32,
    pub exit: u32,
    /// The result local breaks store, or [`NONE`].
    pub merge: u32,
    /// The storage depth inside the target, which transfers end down to.
    pub depth: u32,
    /// The owning temporaries pending at the target's entry: a transfer
    /// destroys only those evaluated inside it.
    pub owned: u32,
    /// For a labeled block, the open temporaries' scopes at its entry,
    /// else [`NONE`]: its `super let` bindings, and before edition 2024 its
    /// tail's temporaries, belong to the enclosing scope (rustc's tail
    /// expression scope by edition), so a break destroys only those of the
    /// scopes opened since; once a statement ends, its own are gone.
    pub kept: u32,
    /// The temporaries' and `super let` scopes at its entry: a transfer
    /// ends those opened since.
    pub floors: Floors,
}

/// Buffers reused by every body.
#[derive(Default)]
pub(super) struct Scratch {
    /// The body-relative local of each definition, or [`NONE`].
    local_of: Vec<u32>,
    /// The definitions whose `local_of` slot this body set.
    touched: Vec<u32>,
    /// The storage stack, oldest first ([`super::extended::Entry`]).
    pub(super) stack: Vec<u32>,
    /// Per stack entry, the innermost local at or below it, or [`NONE`].
    pub(super) below: Vec<u32>,
    /// Per stack entry, the innermost extended storage link at or below
    /// it, or [`NONE`].
    pub(super) ext_below: Vec<u32>,
    /// Per stack entry, the owning entries at or below it (a scope end
    /// destroys values).
    pub(super) owning: Vec<u32>,
    frames: Vec<Frame>,
    /// Whether each block of the body has an incoming path.
    pub(super) reached: Vec<bool>,
    tasks: Vec<Task>,
    results: Vec<u32>,
    pub(super) places: Vec<Place>,
    /// The current lint scope, or [`NONE`].
    scope: u32,
}

pub(super) struct Builder<'a> {
    pub k: &'a Crate,
    pub typed: &'a Typed,
    /// Per file, the first index in `typed.facts` of each node's facts,
    /// with one final slot.
    starts: Vec<Vec<u32>>,
    pub out: Bodies,
    pub file: u32,
    pub ast: &'a Ast,
    pub configured: &'a Configured,
    pub(super) base_local: u32,
    pub(super) base_value: u32,
    pub(super) base_block: u32,
    pub base_projection: u32,
    /// The current block, or [`NONE`] when no path reaches this point.
    pub cursor: u32,
    pub(super) s: Scratch,
    /// The function body whose inner attributes are the function's, which
    /// opens no lint scope.
    pub(super) fn_body: Option<NodeId>,
    /// The expansion, whose invocations and span editions the builder
    /// reads.
    expansion: Option<&'a crate::expand::State>,
    /// The region check's coercion adjustments by node key, when given.
    pub coercions: Option<&'a FxMap<u64, Coercion>>,
    /// The rvalue operands of the reference casts being built whose
    /// reborrow is a retyping of their value, innermost last.
    pub direct_casts: Vec<u32>,
    /// The node keys of the expanded invocation slots, sorted; built when
    /// an attributed expression first needs them.
    slots: Option<Vec<u64>>,
    /// Lint scopes and the expression of each `;` statement.
    pub lints: BodyLints,
    /// The matches being built, innermost last.
    pub matches: Vec<super::matches::MatchState>,
    /// The `let`-`else` statements being built, innermost last.
    pub lets: Vec<super::matches::LetElse>,
    /// The selector local of each composite or-pattern being decided or
    /// captured.
    pub selectors: Vec<(u32, u32)>,
    /// Whether an irrefutable binding's decision is being built.
    pub prune_alts: bool,
    /// The unguarded match arm pattern being decided, or `NONE`: an
    /// or-pattern nested in it tries its alternatives after one without
    /// tests.
    pub arm_root: u32,
    /// Whether an unguarded match arm whose pattern has no field, element,
    /// variant or dereference step is being captured: its bindings, all
    /// at the input's place, are captured in written order, a chain of
    /// `@` bindings outer first. Every other capture (such an arm's
    /// below a step, a `let`, a guarded arm's views and commit) takes a
    /// subpattern's bindings before its `@` binding's, as rustc does.
    pub arm_capture: bool,
    /// Whether the loans view's capture in progress is past a dereference
    /// pattern (`Builder::capture`).
    pub passed_deref: bool,
    /// Whether a `let`, parameter or `for` pattern is being bound: its
    /// chains of `@` bindings declare in capture order, inner first,
    /// where let-else and condition lets declare outer first (the
    /// reference's slot order).
    pub let_declare: bool,
    /// While declaring a `let`-`else`'s bindings: their locals, whose
    /// storage starts at the success block (the reference's `live`
    /// statements there, after the decision).
    pub deferred_live: Option<Vec<(u32, NodeId)>>,
    /// The loans view's open indexes: the projections of each one's base
    /// that follow its index ([`Self::index_base`]).
    pub late_bases: Vec<Vec<Stmt>>,
    /// Whether the arm being decided has declared its bindings.
    pub declared: bool,
    /// Whether bindings are being viewed for a guard rather than bound.
    pub view_mode: bool,
    /// A plain `let` destructuring declares each binding where it is
    /// captured (rustc's `StorageLive` before each binding's assignment,
    /// `loans/field-disjointness-...-007`).
    pub lazy_locals: bool,
    /// The loans view's bindings of the pattern being captured start their
    /// storage each at its capture ([`Builder::declare_at_capture`]).
    pub late_live: bool,
    /// The match whose patterns are being built binds by reference
    /// (`MatchState::refs`).
    pub ref_arms: bool,
    /// The loans view's views of by-reference bindings, increasing.
    pub ref_views: Vec<u32>,
    /// The guarded arms whose guards are being built, innermost last.
    pub guards: Vec<super::guard::GuardState>,
    /// While a guarded arm's decision is built: each selected path's
    /// steps and its projection, reused by later selections.
    pub(super) selections: Vec<(Vec<super::guard::StepKey>, u32)>,
    /// The open temporaries' scopes with borrow ends (statements, block
    /// tails, branches and let chains), innermost last: each one's first
    /// entry of `temp_borrows`.
    pub(super) temp_scopes: Vec<usize>,
    /// The borrows of temporaries in open temporaries' scopes: the
    /// temporary, the borrowing node and the storage depth of the
    /// innermost open temporary scope at the borrow.
    pub(super) temp_borrows: Vec<(u32, u32, u32)>,
    /// Whether implicit destruction is built (LowIR only).
    pub drops: bool,
    /// Which calls and exits have unwind edges (LowIR only).
    pub edges: super::Edges,
    /// The body's resume block once an edge needs it, or [`NONE`].
    pub(super) resume: u32,
    /// The body's unwind edges and their chains.
    pub(super) chains: super::unwind::Chains,
    /// The result an exit's destruction interrupts: a block's tail value
    /// or an exit's destination local (or [`NONE`]), which the cleanup
    /// point right after the destruction leaves undestroyed.
    pub(super) interrupted: (u32, u32),
    /// The root of the body being built.
    pub(super) body_root: NodeId,
    /// Which inline constants are read as constants of their own
    /// ([`super::InlineBody`]), the assembly `const` operands among them
    /// by node key, and the root of the one whose own body is being
    /// built.
    pub outline: super::Outline,
    pub(super) asm_consts: FxMap<u64, ()>,
    inline_root: u32,
    /// Each outlined constant's index, by node key.
    inline_index: FxMap<u64, u32>,
    /// The region check's extending borrows and extended `super let`
    /// statements by node key.
    pub(super) extended: Option<&'a FxMap<u64, ()>>,
    /// The region check's promoted borrows by node key: their
    /// temporaries move to static storage, never destroyed (rustc's
    /// `promote_consts` removes the promoted temporaries' drops).
    promoted: Option<&'a FxMap<u64, ()>>,
    /// The owning values evaluated in open temporary scopes, in order,
    /// and the owning `super let` locals destroyed with them
    /// ([`super::superlet::SUPER_LOCAL`]).
    pub(super) owned: Vec<super::owned::Owned>,
    /// The open block tails without a scope of their own (before edition
    /// 2024): the open scopes and the storage depth at the block's entry.
    pub(super) plain_tails: Vec<(u32, u32)>,
    /// The open let-chain scopes: owner node, owned floor, or [`NONE`]
    /// without a scope of their own, and the temporaries' and `super
    /// let` scopes at their entry.
    pub(super) chain_floors: Vec<(u32, u32, Floors)>,
    /// The open temporary scopes: statements, condition operands,
    /// branches and block tails.
    pub(super) owned_scopes: Vec<super::owned::OwnedScope>,
    /// Per body value, whether an operand use consumed it.
    pub(super) consumed: Vec<bool>,
    /// Scratch: an exit's pending owning temporaries.
    pub(super) exit_temps: Vec<super::owned::Exit>,
    /// Scratch: an exit's storage ends of the scopes it leaves.
    pub(super) exit_ends_buf: Vec<(u32, EndKind)>,
    /// The body values borrowed in an extending context or bound by
    /// reference: their `let`'s extended storage.
    pub(super) extended_at: FxMap<u32, ()>,
    /// The open `let` statements' remainder scopes, innermost last.
    pub(super) let_marks: Vec<LetMark>,
    /// The extended storage of the open `let`s, in evaluation order: the
    /// stack index of the `let`'s marker and the entry.
    pub(super) pending_ext: Vec<(u32, u32)>,
    /// The closure body being built's upvars.
    pub(super) upvars: Option<Box<super::closure::Upvars>>,
    /// The generated body being built.
    pub(super) generated: Option<super::generated::Own>,
    /// The binding definitions of the body's `super let` statements and
    /// whether each one's storage is extended ([`super::superlet`]).
    pub(super) super_defs: FxMap<u32, bool>,
    /// The other `super let` locals, off the storage stack: the open
    /// temporaries' scopes ([`Self::owned_scopes`]) when each was declared,
    /// the local and the storage depth of the innermost of those scopes.
    pub(super) super_ends: Vec<(u32, u32, u32)>,
}

/// The typed bodies of the crate, and the lint scopes and discarded
/// statement expressions in body order. With the region check's coercion
/// adjustments, where type checking recorded no reborrow, constraint or
/// pointer adjustment at a node, a region-sensitive coercion there reborrows
/// or constrains the value. The region check's extending borrows and `super
/// let` statements place extended storage; with `drops`, implicit
/// destruction is built, and its promoted borrows' temporaries are not
/// destroyed.
pub fn build_crate_with(
    expanded: &Expanded,
    typed: &Typed,
    coercions: Option<&FxMap<u64, Coercion>>,
    (extended, promoted): (Option<&FxMap<u64, ()>>, &FxMap<u64, ()>),
    (drops, outline, edges): (bool, super::Outline, super::Edges),
) -> (Bodies, BodyLints) {
    let mut builder = Builder::new(&expanded.krate, typed);
    builder.expansion = Some(&expanded.state);
    builder.coercions = coercions;
    builder.drops = drops && extended.is_some();
    builder.edges = edges;
    builder.outline = outline;
    builder.extended = extended;
    builder.promoted = Some(promoted);
    // Each body's closures follow it, outermost first.
    let mut closures: FxMap<u32, Vec<u32>> = FxMap::default();
    for (id, r) in typed
        .closures
        .recs
        .iter()
        .enumerate()
        .filter(|(_, r)| !r.is_imported())
    {
        closures.entry(r.def).or_default().push(id as u32);
    }
    for f in &typed.functions {
        builder.function(f);
        for &id in closures.get(&f.def).map_or(&[][..], |v| &v[..]) {
            builder.maker_closure(id);
        }
    }
    for init in &typed.initializers {
        builder.initializer(init);
        for &id in closures.get(&init.def).map_or(&[][..], |v| &v[..]) {
            builder.maker_closure(id);
        }
    }
    builder.inline_bodies();
    // Each anonymous constant (an explicit enum discriminant, an array
    // length, a const argument) is a constant body of its own, checked
    // like any typed body (rustc borrow-checks every one; the loan check
    // "check every typed body") and then dropped
    // ([`Bodies::drop_checked_only`]); its lints are not reported.
    let anons = typed.anon_bodies(&expanded.krate);
    if !anons.is_empty() {
        builder.out.checked_only = Some(super::Marks::of(&builder.out));
        let lints = (builder.lints.scopes.len(), builder.lints.discards.len());
        let k = &expanded.krate;
        let span = |file: u32, node: u32| {
            k.files[file as usize]
                .ast
                .node(NodeId::from_index(node))
                .span
        };
        for d in anons {
            if !d.listed(k, typed) {
                builder.out.unlisted.push((d.file, d.node));
            }
            builder.anon_const(d);
            // An owner's closures follow the constant that holds them.
            let outer = span(d.file, d.node);
            for &id in closures.get(&d.def).map_or(&[][..], |v| &v[..]) {
                let rec = &typed.closures.recs[id as usize];
                let inner = span(rec.file, rec.node);
                if rec.file == d.file && outer.lo <= inner.lo && inner.hi <= outer.hi {
                    builder.closure_body(id);
                }
            }
        }
        builder.lints.scopes.truncate(lints.0);
        builder.lints.discards.truncate(lints.1);
    }
    (builder.out, builder.lints)
}

/// The index of each node's first fact: facts are sorted by node key.
fn fact_starts(typed: &Typed) -> Vec<Vec<u32>> {
    let facts = &typed.facts;
    let mut at = 0usize;
    let mut starts = Vec::with_capacity(typed.node_types.len());
    for (file, types) in typed.node_types.iter().enumerate() {
        let mut file_starts = Vec::with_capacity(types.len() + 1);
        for node in 0..types.len() as u32 {
            file_starts.push(at as u32);
            let key = crate::names::node_key(file as u32, node);
            while at < facts.len() && facts[at].0 == key {
                at += 1;
            }
        }
        file_starts.push(at as u32);
        starts.push(file_starts);
    }
    starts
}

impl<'a> Builder<'a> {
    fn new(k: &'a Crate, typed: &'a Typed) -> Builder<'a> {
        let root = &k.files[0];
        Builder {
            k,
            typed,
            starts: fact_starts(typed),
            out: Bodies::default(),
            file: 0,
            ast: &root.ast,
            configured: &root.configured,
            base_local: 0,
            base_value: 0,
            base_block: 0,
            base_projection: 0,
            cursor: NONE,
            s: Scratch {
                local_of: vec![NONE; k.defs.len()],
                scope: NONE,
                ..Scratch::default()
            },
            fn_body: None,
            expansion: None,
            coercions: None,
            slots: None,
            lints: BodyLints::default(),
            matches: Vec::new(),
            lets: Vec::new(),
            selectors: Vec::new(),
            prune_alts: false,
            arm_root: NONE,
            direct_casts: Vec::new(),
            arm_capture: false,
            passed_deref: false,
            let_declare: false,
            deferred_live: None,
            late_bases: Vec::new(),
            declared: false,
            view_mode: false,
            lazy_locals: false,
            late_live: false,
            ref_arms: false,
            ref_views: Vec::new(),
            guards: Vec::new(),
            selections: Vec::new(),
            temp_scopes: Vec::new(),
            temp_borrows: Vec::new(),
            drops: false,
            edges: super::Edges::None,
            resume: NONE,
            chains: super::unwind::Chains::default(),
            interrupted: (NONE, NONE),
            body_root: NodeId::from_index(0),
            outline: super::Outline::None,
            asm_consts: FxMap::default(),
            inline_root: NONE,
            inline_index: FxMap::default(),
            extended: None,
            promoted: None,
            owned: Vec::new(),
            plain_tails: Vec::new(),
            chain_floors: Vec::new(),
            owned_scopes: Vec::new(),
            consumed: Vec::new(),
            exit_temps: Vec::new(),
            exit_ends_buf: Vec::new(),
            extended_at: FxMap::default(),
            let_marks: Vec::new(),
            pending_ext: Vec::new(),
            upvars: None,
            generated: None,
            super_defs: FxMap::default(),
            super_ends: Vec::new(),
        }
    }

    // ----- body records -----

    pub(super) fn begin(
        &mut self,
        file: u32,
        root: NodeId,
        kind: BodyKind,
        def: u32,
        result: TyId,
    ) {
        let source = &self.k.files[file as usize];
        self.file = file;
        self.ast = &source.ast;
        self.configured = &source.configured;
        let out = &mut self.out;
        out.bodies.push(BodyRecord {
            kind,
            def,
            result,
            source: (file, root.index()),
            locals: out.locals.len() as u32,
            values: out.values.len() as u32,
            stmts: out.stmts.len() as u32,
            blocks: out.blocks.len() as u32,
            projections: out.projections.len() as u32,
            closure: NONE,
            inline: NONE,
        });
        self.base_local = out.locals.len() as u32;
        self.ref_views.clear();
        self.base_value = out.values.len() as u32;
        self.base_block = out.blocks.len() as u32;
        self.base_projection = out.projections.len() as u32;
        self.body_root = root;
        self.resume = NONE;
        let s = &mut self.s;
        for &def in &s.touched {
            s.local_of[def as usize] = NONE;
        }
        s.touched.clear();
        s.stack.clear();
        s.below.clear();
        s.ext_below.clear();
        s.owning.clear();
        s.frames.clear();
        s.reached.clear();
        debug_assert!(s.tasks.is_empty() && s.results.is_empty() && s.places.is_empty());
        debug_assert!(s.scope == NONE && self.matches.is_empty());
        self.cursor = NONE;
        self.fn_body = None;
        self.owned.clear();
        self.plain_tails.clear();
        self.chain_floors.clear();
        self.owned_scopes.clear();
        self.consumed.clear();
        self.extended_at.clear();
        self.let_marks.clear();
        self.pending_ext.clear();
        self.super_defs.clear();
        self.super_ends.clear();
        let entry = self.alloc_block();
        self.reach(entry);
        self.switch_to(entry, root);
    }

    fn function(&mut self, f: &FnRecord) {
        if let Some(future) = self.typed.async_fns.get(&f.def) {
            return self.async_function(f, future.closure);
        }
        let (file, root) = f.body;
        let root = NodeId::from_index(root);
        let TyKind::Function { params, result, .. } = self.typed.types.kind(f.body_signature)
        else {
            unreachable!("a function signature");
        };
        let signature = BodyKind::Function {
            signature: f.body_signature,
        };
        self.begin(file, root, signature, f.def, result);
        let (_, _, item) = self.item(f.def);
        let ItemKind::Function(sig) = item.kind else {
            unreachable!("a function item");
        };
        let ast = self.ast;
        let mut rooted = Vec::new();
        for (index, &raw) in ast.list(sig.params).iter().enumerate() {
            let param = NodeId::from_index(raw);
            let Kind::Parameter { pat, .. } = ast.node(param).kind else {
                continue;
            };
            // A drop method's shorthand receiver binds `self`.
            let pat = crate::types::drops::receiver_binding(ast, param).unwrap_or(pat);
            // A variadic tail is numbered as a parameter past the
            // signature's, which the body's entry starts.
            let ty = (self.typed.types.list(params).get(index).copied())
                .unwrap_or_else(|| self.typed.va_lists[&f.def]);
            let role = Role::Parameter(index as u32);
            match self.typed.patterns.root(file, pat.index()) {
                // With destruction, a parameter's bindings follow it, so
                // they drop before it and after later parameters.
                Some(root) if self.drops => {
                    let local = self.new_local(ty, role, NONE, false, pat);
                    self.bind_root(root, Place::Local(local), pat);
                }
                Some(root) => {
                    let local = self.new_local(ty, role, NONE, false, pat);
                    rooted.push((root, local, pat));
                }
                None => {
                    self.bind(pat, ty, role);
                }
            }
        }
        for (root, local, pat) in rooted {
            self.bind_root(root, Place::Local(local), pat);
        }
        self.fn_body = Some(root);
        self.run(root);
    }

    fn initializer(&mut self, init: &InitRecord) {
        let (file, value) = init.value;
        let value = NodeId::from_index(value);
        self.begin(
            file,
            value,
            BodyKind::Initializer(init.kind),
            init.def,
            init.storage,
        );
        self.run(value);
    }

    /// An anonymous constant's body: a constant initializer of its type.
    fn anon_const(&mut self, d: crate::types::AnonBody) {
        let value = NodeId::from_index(d.node);
        let kind = BodyKind::Initializer(crate::types::InitKind::Const);
        self.begin(d.file, value, kind, d.def, d.ty);
        self.run(value);
    }

    /// The constant inline constant `node` reads as in its holder when
    /// inline constants are outlined: a checked or template one with a
    /// holder ([`super::InlineBody`]).
    fn outlined(&mut self, node: NodeId) -> Option<Rvalue> {
        use crate::types::inlineconst::InlineStatus;
        let key = (self.file, node.index());
        let outlined = match self.outline {
            super::Outline::None => false,
            super::Outline::Assembly => self
                .asm_consts
                .contains_key(&crate::names::node_key(key.0, key.1)),
            super::Outline::All => true,
        };
        if !outlined || node.index() == self.inline_root {
            return None;
        }
        let sites = &self.typed.inline_sites;
        let at = sites
            .binary_search_by_key(&key, |s| (s.file, s.node))
            .ok()?;
        let site = sites[at];
        let suppressed = site.status == InlineStatus::Suppressed;
        // A published template has no form for one: it stays in place.
        if suppressed && self.k.separate() {
            return None;
        }
        if site.holder == NONE
            || !suppressed && !matches!(site.status, InlineStatus::Checked | InlineStatus::Template)
        {
            return None;
        }
        let inlines = &mut self.out.inlines;
        let index = *(self.inline_index)
            .entry(crate::names::node_key(key.0, key.1))
            .or_insert_with(|| {
                inlines.push(super::InlineBody {
                    file: site.file,
                    node: site.node,
                    holder: site.holder,
                    body: NONE,
                    suppressed,
                });
                inlines.len() as u32 - 1
            });
        let def = self.k.defs.len() as u32 + index;
        Some(match site.targs {
            _ if suppressed => Rvalue::Constant(def),
            ty::List::EMPTY => Rvalue::Constant(def),
            args => Rvalue::Assoc { def, args },
        })
    }

    /// Builds the outlined inline constants' bodies, in key order (an
    /// inline constant inside one is outlined as its body is built).
    fn inline_bodies(&mut self) {
        let mut at = 0;
        while let Some(&b) = self.out.inlines.get(at) {
            if b.suppressed {
                at += 1;
                continue;
            }
            let root = NodeId::from_index(b.node);
            let ty = self.typed.node_types[b.file as usize][b.node as usize];
            let kind = BodyKind::Initializer(crate::types::InitKind::Const);
            self.begin(b.file, root, kind, b.holder, ty);
            let body = self.out.bodies.len() - 1;
            self.out.bodies[body].inline = at as u32;
            self.out.inlines[at].body = body as u32;
            self.inline_root = b.node;
            self.run(root);
            self.inline_root = NONE;
            at += 1;
        }
    }

    pub(super) fn item(&self, def: u32) -> (u32, NodeId, crate::syntax::Item) {
        let d = self.k.defs[def as usize];
        let node = NodeId::from_index(d.node);
        let ast = &self.k.files[d.file as usize].ast;
        let Kind::Item(id) = ast.node(node).kind else {
            unreachable!("an item definition's source is its item node");
        };
        (d.file, node, *ast.item(id))
    }

    /// Evaluates the root and returns its value.
    pub(super) fn run(&mut self, root: NodeId) {
        self.push(Task::BodyEnd(root));
        // A closure's body expression is a terminating scope (rustc's
        // body root): its temporaries end before it returns (`|v|
        // v.to_string().len()`); a block's tail has its own from
        // edition 2024, and before it ends in the body's, after the
        // block's locals.
        let block = matches!(self.ast.node(root).kind, Kind::Block { .. });
        let tail_scope = self.at_least_2024(root);
        if self.upvars.is_some() && !block || block && !tail_scope {
            self.push(Task::TailEnd(root));
            self.push(Task::Expr(root));
            self.push(Task::TailStart(Some(root)));
        } else {
            self.push(Task::Expr(root));
        }
        while let Some(task) = self.s.tasks.pop() {
            self.step(task);
        }
        self.finish_chains();
        debug_assert!(self.s.results.is_empty() && self.s.frames.is_empty());
        debug_assert!(
            self.out.blocks[self.base_block as usize..]
                .iter()
                .all(|block| block.term != Term::Open)
        );
    }

    fn step(&mut self, task: Task) {
        match task {
            Task::Expr(node) => self.expr(node),
            Task::Stmt(node) => self.stmt(node),
            Task::Unit(node) => {
                let v = self.unit(node);
                self.push_result(v);
            }
            Task::Adjust(node) => {
                let v = self.pop_result();
                self.finish(node, v);
            }
            Task::Discard => {
                self.pop_result();
            }
            Task::BlockEnd { node, depth } => {
                let mut v = self.pop_result();
                // The region check's adjustments of an async or `gen`
                // block are its closure's value's, type checking's its
                // own value's.
                v = match self.is_own_block(node) {
                    true => self.adjust_typed(node, v),
                    false => self.adjust(node, v),
                };
                self.interrupting((v, NONE), |b| b.close(depth, node));
                self.note_operand(v, node);
                self.push_result(v);
            }
            Task::StmtEnd(node) => {
                self.pop_result();
                self.unit(node);
            }
            Task::LetEnd(node) => self.let_end(node),
            Task::Unary(node) => self.unary(node),
            Task::Binary(node) => self.binary(node),
            Task::Assign(node) => self.assign(node),
            Task::DestructureRead { node, left } => self.destructure_read(node, left),
            Task::DestructureStore { node, leaf } => self.destructure_store(node, leaf),
            Task::DestructurePlace(leaf) => self.destructure_place(leaf),
            Task::DestructureEnd { node, depth } => self.destructure_end(node, depth),
            Task::Asm(node) => self.asm_end(node),
            Task::AsmPlace(node) => self.place(node),
            Task::Compound(node) => self.compound(node),
            Task::Cast(node) => self.cast(node),
            Task::Call(node) => self.call(node),
            Task::Return(node) => self.return_end(node),
            Task::Break(node) => self.break_end(node),
            Task::IfCond {
                node,
                depth,
                merge,
                arms,
            } => self.if_cond(node, depth, merge, arms),
            Task::IfArm {
                node,
                depth,
                merge,
                arms,
                then,
            } => self.if_arm(node, depth, merge, arms, then),
            Task::LoopEnd(node) => self.loop_end(node),
            Task::ForInto(node) => self.for_into(node),
            Task::Try(node) => self.try_end(node),
            Task::Await(node) => self.await_end(node),
            Task::Yield(node) => self.yield_end(node),
            Task::TryOutput(node) => self.try_output(node),
            Task::TryBlockEnd { node, depth } => self.labeled_end(node, depth),
            Task::ForBody { node, depth } => self.for_body(node, depth),
            Task::WhileCond { node, depth, inner } => self.while_cond(node, depth, inner),
            Task::WhileBody(node) => self.while_body(node),
            Task::LabeledEnd { node, depth } => self.labeled_end(node, depth),
            Task::ShortLeft {
                node,
                depth,
                merge,
                arms,
            } => self.short_left(node, depth, merge, arms),
            Task::ShortRight {
                node,
                depth,
                merge,
                join,
                short,
                left,
            } => self.short_right(node, depth, merge, join, (short, left)),
            Task::Temporary => {
                let v = self.pop_result();
                self.push_place(Place::Temporary(v));
            }
            Task::Project(node) => self.project_end(node),
            Task::IndexBase(node) => self.index_base(node),
            Task::IndexLate => self.index_late(),
            Task::MethodCallee(node) => self.method_callee(node),
            Task::MethodReceiver(node) => self.method_receiver(node),
            Task::OperandBorrow(node) => self.operand_borrow(node),
            Task::CallableReceiver(node) => self.callable_receiver(node),
            Task::ReadPlace(node) => self.read_place_end(node),
            Task::BorrowEnd(node) => self.borrow_end(node),
            Task::RawRetype(node) => self.raw_retype_end(node),
            Task::Reborrow(node) => self.reborrow_end(node),
            Task::CastReborrow(node) => self.cast_reborrow_end(node),
            Task::Aggregate(node) => self.aggregate_end(node),
            Task::Closure(node) => self.closure_value(node),
            Task::Repeat(node) => {
                let value = self.pop_result();
                let v = self.value(self.ty(node), Rvalue::Repeat(value), node);
                self.finish(node, v);
            }
            Task::StructEnd(node) => self.struct_end(node),
            Task::LetPlaceEnd(node) => {
                let place = self.pop_place();
                // Only the borrow check (built with the region check's
                // coercions) records the mention; the earlier BodyIR view
                // has none. A projected place's `project` statements
                // already use its base, so only a whole local is mentioned
                // (the reference's loans view: `let _ = *alias;` inside a
                // guard adds no point, `loans/guard-alias-read`).
                if self.coercions.is_some() && matches!(place, Place::Local(_)) {
                    self.emit(StmtKind::Mention(place), node);
                }
                self.unit(node);
            }
            Task::MatchArms(node) => self.match_arms(node),
            Task::ArmEnd(node) => self.arm_end(node),
            Task::GuardEnd => self.guard_end(),
            Task::TempScopeEnd(node) => self.temp_scope_end(node),
            Task::TailStart(root) => {
                self.open_owned(root);
                self.temp_scopes.push(self.temp_borrows.len());
            }
            Task::TailEnd(node) => {
                // The tail's result and extended temporaries pass to the
                // enclosing scope.
                let result = self.s.results.last().copied().unwrap_or(NONE);
                self.end_owned(node, result);
                self.tail_temps_end(result);
            }
            Task::PlainTailStart(depth) => {
                let scopes = self.owned_scopes.len() as u32;
                self.plain_tails.push((scopes, depth));
            }
            Task::PlainTailEnd => {
                self.plain_tails.pop();
            }
            Task::LetElseEnd(node) => self.let_else_end(node),
            Task::LetPatternEnd(node) => self.let_pattern_end(node),
            Task::Chain {
                node,
                then,
                els,
                depth,
            } => self.chain(node, then, els, depth),
            Task::ChainRight {
                node,
                then,
                els,
                mid,
                depth,
            } => {
                self.switch_to(mid, node);
                self.chain(node, then, els, depth);
            }
            Task::ChainBool {
                node,
                then,
                els,
                depth,
                operand,
            } => self.chain_bool(node, (then, els), depth, operand),
            Task::ChainLet {
                node,
                then,
                els,
                depth,
            } => self.chain_let_end(node, then, els, depth),
            Task::IfChain {
                node,
                depth,
                merge,
                arms,
            } => self.if_chain_end(node, depth, merge, arms),
            Task::WhileChain { node, depth, inner } => self.while_chain_end(node, depth, inner),
            Task::WhileChainBody { node, depth } => self.while_chain_body(node, depth),
            Task::BodyEnd(root) => {
                let v = self.pop_result();
                self.body_end(v, root);
            }
            Task::ScopeEnd => {
                let scope = self.s.scope as usize;
                self.s.scope = self.lints.scopes[scope].parent;
            }
        }
    }

    // ----- typed facts -----

    pub fn ty(&self, node: NodeId) -> TyId {
        self.typed.node_types[self.file as usize][node.index() as usize]
    }

    pub fn facts(&self, node: NodeId) -> &'a [(u64, Fact)] {
        let starts = &self.starts[self.file as usize];
        let at = node.index() as usize;
        let typed: &'a Typed = self.typed;
        &typed.facts[starts[at] as usize..starts[at + 1] as usize]
    }

    /// The node's fact selected by `pick`; type checking recorded it.
    pub fn fact<F: Copy>(&self, node: NodeId, pick: impl Fn(Fact) -> Option<F>) -> F {
        self.facts(node)
            .iter()
            .find_map(|&(_, fact)| pick(fact))
            .expect("type checking recorded the node's fact")
    }

    // ----- emission -----

    pub fn live(&self) -> bool {
        self.cursor != NONE
    }

    pub fn push(&mut self, task: Task) {
        self.s.tasks.push(task);
    }

    pub fn pop_result(&mut self) -> u32 {
        self.s.results.pop().expect("an operand result")
    }

    pub fn push_result(&mut self, v: u32) {
        self.s.results.push(v);
    }

    pub fn pop_place(&mut self) -> Place {
        self.s.places.pop().expect("an operand place")
    }

    pub fn push_place(&mut self, place: Place) {
        if let Place::Temporary(v) = place
            && self.drops
        {
            self.place_owned(v);
        }
        self.s.places.push(place);
    }

    /// Applies the node's adjustments to its value and pushes the result.
    pub fn finish(&mut self, node: NodeId, v: u32) {
        let v = self.adjust(node, v);
        self.push_result(v);
    }

    pub fn emit(&mut self, kind: StmtKind, source: NodeId) {
        if self.live() {
            self.out.stmts.push(Stmt {
                kind,
                source: source.index(),
            });
        }
    }

    /// Evaluates a value at the cursor, or nothing without one.
    pub fn value(&mut self, ty: TyId, rvalue: Rvalue, source: NodeId) -> u32 {
        if !self.live() {
            return NONE;
        }
        // A concrete generic aggregate's variants are its instance's.
        let adts = &self.typed.adts;
        let rvalue = match rvalue {
            Rvalue::Aggregate { variant, args } if !adts.inst_of.is_empty() => Rvalue::Aggregate {
                variant: adts.variant_in(ty, variant),
                args,
            },
            Rvalue::IsVariant { variant, place } if !adts.inst_of.is_empty() => Rvalue::IsVariant {
                variant: adts.variant_in(self.place_ty(place), variant),
                place,
            },
            rvalue => rvalue,
        };
        let id = self.out.values.len() as u32 - self.base_value;
        self.out.values.push(Value { ty, rvalue });
        self.emit(StmtKind::Value(id), source);
        if self.drops {
            self.own_value(id, ty, rvalue, source);
        }
        if let Rvalue::Call {
            signature, callee, ..
        } = rvalue
        {
            self.call_edge(id, signature, callee, source);
        } else if self.edges == super::Edges::Unwind && self.checks(rvalue) {
            self.check_edge(source);
        }
        if let Rvalue::Borrow(place) = rvalue {
            self.borrowed_temporary(place, source);
        }
        id
    }

    /// Records the borrow at `source` of a place of a temporary's: a
    /// promoted one owns nothing, an extending borrow's is the open
    /// `let`'s, and the innermost scope ends any other.
    fn borrowed_temporary(&mut self, place: Place, source: NodeId) {
        let key = crate::names::node_key(self.file, source.index());
        // An extending borrow (within a `let` initializer) makes its
        // temporary the `let`'s extended storage, and a box it
        // dereferences: the box owns the place (`&*Box::new(v)`).
        if self.extended.is_some_and(|e| e.contains_key(&key))
            && let Some(t) = self.temp_owner(place)
            && self.extended_at.insert(t, ()).is_none()
        {
            self.extend(t);
        }
        if let Some(t) = self.temp_root(place) {
            if self.promoted_at(source) {
                self.consume(t);
            }
            if !self.temp_scopes.is_empty() && !self.extended_at.contains_key(&t) {
                let depth = self.scope_depth();
                self.temp_borrows.push((t, source.index(), depth));
            }
        }
    }

    /// Whether the region check promoted the borrow at `node`.
    pub(super) fn promoted_at(&self, node: NodeId) -> bool {
        let key = crate::names::node_key(self.file, node.index());
        self.promoted.is_some_and(|p| p.contains_key(&key))
    }

    /// Ends the storage of the temporary that `place`, a guarded match's
    /// input, is of with the innermost scope's: no borrow of its own
    /// records it.
    pub(super) fn viewed_temporary(&mut self, place: Place) {
        if let Some(t) = self.temp_root(place)
            && !self.temp_scopes.is_empty()
            && !self.extended_at.contains_key(&t)
        {
            let depth = self.scope_depth();
            self.temp_borrows.push((t, NONE, depth));
        }
    }

    /// The temporary a place selects fields or elements of, if any.
    fn temp_root(&self, place: Place) -> Option<u32> {
        self.root_temporary(place, false)
    }

    /// The temporary that owns `place`, through the boxes it holds.
    fn temp_owner(&self, place: Place) -> Option<u32> {
        self.root_temporary(place, true)
    }

    /// The temporary `place` is rooted in, reached through no pointer, or
    /// (`owned`) through a box alone.
    fn root_temporary(&self, mut place: Place, owned: bool) -> Option<u32> {
        loop {
            match place {
                Place::Temporary(t) => return Some(t),
                // A closure body's pending upvar place is its capture's,
                // never a temporary ([`super::closure`]).
                Place::Projection(p) if p != NONE && p & super::closure::PENDING != 0 => {
                    return None;
                }
                Place::Projection(p) => {
                    let proj = self.out.projections[(self.base_projection + p) as usize];
                    // (A static's place is no temporary's, and has no
                    // recorded type.)
                    if let ProjKind::Deref { .. } = proj.kind
                        && (!owned
                            || matches!(proj.base, Place::Static(_))
                            || !self.is_box_ty(self.place_ty(proj.base)))
                    {
                        return None;
                    }
                    place = proj.base;
                }
                Place::Local(_) | Place::Static(_) => return None,
            }
        }
    }

    /// Opens a `let` or expression statement's temporaries' scope, which
    /// ends once the statement is built.
    fn temp_scope(&mut self, node: NodeId) {
        self.temp_scopes.push(self.temp_borrows.len());
        self.open_owned(None);
        self.push(Task::TempScopeEnd(node));
    }

    /// Ends the innermost statement's temporaries' scope: each temporary
    /// it borrowed ends before the next point (rustc drops a statement's
    /// temporaries at its end; `loans/storage-ends-...-003`).
    fn temp_scope_end(&mut self, source: NodeId) {
        let first = self.temp_scopes.pop().expect("an open statement scope");
        self.end_owned(source, NONE);
        if matches!(self.ast.node(source).kind, Kind::Let(_)) {
            self.close_let();
        }
        for i in first..self.temp_borrows.len() {
            let (value, borrow, _) = self.temp_borrows[i];
            self.end_record(EndKind::Scoped { value, borrow }, NONE);
        }
        self.temp_borrows.truncate(first);
    }

    /// Ends an edition-2024 block tail's temporaries' scope: each
    /// temporary the tail borrowed ends with the block, but its result
    /// and extended temporaries, which pass to the enclosing scope
    /// (rustc's tail expression scope; `call-argument-context`:
    /// `f({&&a})`).
    pub(super) fn tail_temps_end(&mut self, keep: u32) {
        let first = self.temp_scopes.pop().expect("an open tail scope");
        let mut to = first;
        for i in first..self.temp_borrows.len() {
            let (value, borrow, depth) = self.temp_borrows[i];
            if value == keep {
                self.temp_borrows[to] = (value, borrow, depth);
                to += 1;
            } else {
                self.end_record(EndKind::Scoped { value, borrow }, NONE);
            }
        }
        self.temp_borrows.truncate(to);
    }

    pub fn unit(&mut self, node: NodeId) -> u32 {
        self.value(ty::UNIT, Rvalue::Unit, node)
    }

    pub fn store(&mut self, place: Place, value: u32, source: NodeId) {
        if self.drops && self.live() && value != NONE {
            self.consume(value);
        }
        self.emit(StmtKind::Store { place, value }, source);
    }

    /// Binds guard view `view` to the address of `place`, or of the
    /// by-reference `binding`.
    pub fn bind_view(&mut self, view: u32, place: Place, binding: u32, source: NodeId) {
        let at = self.out.view_binds.len() as u32;
        self.out.view_binds.push(super::ViewBind {
            view,
            place,
            binding,
        });
        self.emit(StmtKind::BindView(at), source);
    }

    pub fn alloc_block(&mut self) -> u32 {
        let id = self.out.blocks.len() as u32 - self.base_block;
        self.out.blocks.push(Block {
            first: 0,
            end: 0,
            term: Term::Open,
            source: 0,
        });
        self.s.reached.push(false);
        self.chains.block();
        id
    }

    /// Ends the current block with `term`.
    pub fn terminate(&mut self, term: Term, source: NodeId) {
        if !self.live() {
            return;
        }
        let block = &mut self.out.blocks[(self.base_block + self.cursor) as usize];
        block.end = self.out.stmts.len() as u32;
        block.term = term;
        block.source = source.index();
        match term {
            Term::Jump(target) => self.reach(target),
            // Ownership checks follow both edges, so the imaginary target
            // is built too; LowIR keeps only its real paths.
            Term::FalseEdge { real, imaginary } => {
                self.reach(real);
                self.reach(imaginary);
            }
            Term::Branch { then, els, .. } => {
                self.reach(then);
                self.reach(els);
            }
            Term::Unwind { next, .. } | Term::Cleanup { next, .. } => self.reach(next),
            Term::Suspend { next, cancel, .. } => {
                self.reach(next);
                self.reach(cancel);
            }
            _ => {}
        }
        self.cursor = NONE;
    }

    pub fn jump(&mut self, target: u32, source: NodeId) {
        self.terminate(Term::Jump(target), source);
    }

    /// Makes `block` current. Without an incoming path it is empty and
    /// ends in `unreachable` at `source`, the construct that allocated it.
    pub fn switch_to(&mut self, block: u32, source: NodeId) {
        debug_assert!(!self.live(), "the previous block is terminated");
        if block == NONE {
            return;
        }
        let first = self.out.stmts.len() as u32;
        let b = &mut self.out.blocks[(self.base_block + block) as usize];
        b.first = first;
        b.end = first;
        if self.s.reached[block as usize] {
            self.cursor = block;
        } else {
            b.term = Term::Unreachable;
            b.source = source.index();
        }
    }

    // ----- storage -----

    pub fn depth(&self) -> u32 {
        self.s.stack.len() as u32
    }

    /// A new live local on top of the storage stack.
    pub fn new_local(
        &mut self,
        ty: TyId,
        role: Role,
        def: u32,
        mutable: bool,
        source: NodeId,
    ) -> u32 {
        let (id, declared) = self.local_storage(ty, role, def, mutable, source);
        if declared && !self.late_live {
            self.emit(StmtKind::Live(id), source);
        }
        id
    }

    /// As [`Self::new_local`], and whether its `live` statement is due
    /// here (a deferred binding's comes with its group's).
    pub(super) fn local_storage(
        &mut self,
        ty: TyId,
        role: Role,
        def: u32,
        mutable: bool,
        source: NodeId,
    ) -> (u32, bool) {
        if !self.live() {
            return (NONE, false);
        }
        let id = self.out.locals.len() as u32 - self.base_local;
        // A `super let` binding's storage is not its block's.
        let held = def != NONE && self.super_defs.contains_key(&def);
        // A deferred binding's storage stacks on the one declared before
        // it, as they join the stack together.
        let deferred = self.deferred_live.as_ref().and_then(|d| d.last());
        let parent = match (held, deferred) {
            (true, _) => NONE,
            (false, Some(&(last, _))) => last,
            (false, None) => self.top_local(),
        };
        self.out.locals.push(Local {
            ty,
            role,
            def,
            parent,
            source: source.index(),
            mutable,
        });
        if held {
            self.hold_super(id, def, ty);
        } else if let Some(deferred) = &mut self.deferred_live {
            deferred.push((id, source));
            return (id, false);
        } else {
            self.push_local(id);
        }
        (id, true)
    }

    /// The merge local of a construct of type `ty`, if its paths carry a
    /// value: unit joins need none and never-typed joins are unreachable.
    pub fn merge_local(&mut self, ty: TyId, node: NodeId) -> u32 {
        if ty == ty::UNIT || ty == ty::NEVER {
            return NONE;
        }
        self.new_local(ty, Role::Merge, NONE, true, node)
    }

    /// Whether destroying a value of type `ty` runs code.
    pub fn needs_drop(&self, ty: TyId) -> bool {
        self.drops && self.typed.layouts.get(ty).needs_drop()
    }

    /// Whether local `local` owns a value its storage end destroys.
    pub(super) fn owning_local(&self, local: u32) -> bool {
        let l = self.out.locals[(self.base_local + local) as usize];
        l.role != Role::View && self.needs_drop(l.ty)
    }

    /// Ends the storage above `depth`: the extended storage's in one
    /// record ([`super::extended`]), then the locals' (the reference's
    /// order: a borrowed extended temporary is reported at the block). With
    /// destruction, storage holding an owning value ends each entry in
    /// reverse order ([`Self::end_owning`]).
    pub fn end_storage(&mut self, depth: u32, source: NodeId) {
        let floor = self.owned.len() as u32;
        self.end_storage_with(depth, floor, &[], &[], source);
    }

    /// [`Self::end_storage`] at an exit, with its pending owning
    /// temporaries `temps` and the storage `ends` of the scopes it leaves
    /// ([`Self::end_owning`]), first without destruction.
    pub(super) fn end_storage_with(
        &mut self,
        depth: u32,
        floor: u32,
        temps: &[super::owned::Exit],
        ends: &[(u32, EndKind)],
        source: NodeId,
    ) {
        if !self.live() {
            return;
        }
        if !temps.is_empty() || self.owning_above(depth) {
            self.end_owning(depth as usize, temps, ends, source);
            // The destruction and then the storage ends are each
            // followed by a cleanup point; the first leaves the
            // interrupted result.
            self.cleanup_point(depth, floor, NONE, source);
            self.interrupted = (NONE, NONE);
            self.cleanup_point(depth, floor, NONE, source);
            return;
        }
        for &(_, kind) in ends {
            self.end_record(kind, NONE);
        }
        if self.depth() <= depth {
            return;
        }
        self.ext_ends(depth, source);
        let last = self.top_local();
        let below = match depth {
            0 => NONE,
            d => self.s.below[d as usize - 1],
        };
        if last == below {
            return;
        }
        let first = (depth as usize..self.s.stack.len())
            .find_map(|i| match self.entry_at(i) {
                Entry::Local(local) => Some(local),
                _ => None,
            })
            .expect("a local above the depth");
        let kind = match first == last {
            true => StmtKind::Dead(first),
            false => StmtKind::EndStorage { first, last },
        };
        self.emit(kind, source);
    }

    /// Ends the storage above `depth` entry by entry in reverse order,
    /// with `temps` (an exit's pending owning temporaries: the storage
    /// depth each was evaluated at, and the value, sorted) destroyed and
    /// then `ends` (the storage ends of the scopes it leaves, by depth)
    /// recorded after the storage stacked after them: an inner local's
    /// destruction may use an outer scope's temporary (`match &mut t() {
    /// r => { let g = G(r); return; } }`). An owning local is destroyed
    /// before its `dead`; extended storage, pending or stacked, ends after
    /// the storage stacked after it, whose destruction may use it (`let d
    /// = D(&mut 0);`), and has no statement but its destruction.
    fn end_owning(
        &mut self,
        depth: usize,
        temps: &[super::owned::Exit],
        ends: &[(u32, EndKind)],
        source: NodeId,
    ) {
        let len = self.s.stack.len();
        let mut pending = temps.len();
        let mut ended = ends.len();
        for at in (depth..=len).rev() {
            while pending > 0 && temps[pending - 1].depth as usize >= at {
                pending -= 1;
                let place = super::superlet::owned_place(temps[pending].value);
                self.emit(
                    StmtKind::Drop {
                        place,
                        replace: false,
                    },
                    source,
                );
            }
            while ended > 0 && (ends[ended - 1].0 as usize >= at || at == depth) {
                ended -= 1;
                self.end_record(ends[ended].1, NONE);
            }
            if at == depth {
                break;
            }
            match self.entry_at(at - 1) {
                Entry::Local(local) => {
                    if self.owning_local(local) {
                        let place = Place::Local(local);
                        self.emit(
                            StmtKind::Drop {
                                place,
                                replace: false,
                            },
                            source,
                        );
                    }
                    self.emit(StmtKind::Dead(local), source);
                }
                Entry::Extended(entry) => self.end_extended(entry, source),
                Entry::Mark => {
                    let at = at as u32 - 1;
                    let first = self.pending_from(at);
                    for i in (first..self.pending_from(at + 1)).rev() {
                        self.end_extended(self.pending_ext[i].1, source);
                    }
                }
            }
        }
    }

    /// Leaves a scope: ends and pops the storage above `depth`.
    pub fn close(&mut self, depth: u32, source: NodeId) {
        self.end_storage(depth, source);
        self.truncate_stack(depth);
        self.clamp_owned(depth);
    }

    pub fn frames(&mut self) -> &mut Vec<Frame> {
        &mut self.s.frames
    }

    /// The innermost frame targeting `node`.
    pub fn frame(&self, node: u32) -> Frame {
        *self
            .s
            .frames
            .iter()
            .rev()
            .find(|frame| frame.node == node)
            .expect("type checking recorded an enclosing target")
    }

    /// The place of a local or parameter: a guard reads a viewed binding
    /// through its view, formed at the use.
    pub fn local_place(&mut self, def: u32, node: NodeId) -> Place {
        if self.upvars.is_some()
            && let Some(place) = self.upvar_root(def)
        {
            return place;
        }
        let local = self.s.local_of[def as usize];
        if local != NONE && local & VIEW != 0 {
            let view = local & !VIEW;
            let ty = self.out.locals[(self.base_local + view) as usize].ty;
            // The reference has a statement at each use of such a view.
            if self.ref_views.binary_search(&view).is_ok() {
                self.emit(StmtKind::GuardStart, node);
            }
            return Place::Projection(self.view_deref(ty, view));
        }
        Place::Local(local)
    }

    /// The local of a binding definition, or [`NONE`] (a viewed one's
    /// binding local is not created yet).
    pub fn local_of(&self, def: u32) -> u32 {
        let local = self.s.local_of[def as usize];
        if local != NONE && local & VIEW != 0 {
            NONE
        } else {
            local
        }
    }

    /// The view local of a viewed binding, or [`NONE`].
    pub fn view_of(&self, def: u32) -> u32 {
        let local = self.s.local_of[def as usize];
        if local != NONE && local & VIEW != 0 {
            local & !VIEW
        } else {
            NONE
        }
    }

    /// Records the view local of a binding a guard reads.
    pub fn set_view_of(&mut self, def: u32, view: u32) {
        if view != NONE {
            self.set_local_of(def, view | VIEW);
        }
    }

    /// Whether a path enters `block` yet.
    pub fn is_reached(&self, block: u32) -> bool {
        block != NONE && self.s.reached[block as usize]
    }

    /// Marks `block` as entered by some path, from the current block if
    /// there is one.
    pub fn reach(&mut self, block: u32) {
        self.reach_from(block, self.cursor);
    }

    fn reach_from(&mut self, block: u32, from: u32) {
        if block != NONE {
            let known = std::mem::replace(&mut self.s.reached[block as usize], true);
            self.chains.enter(block, from, !known);
        }
    }

    /// Records the local of a binding definition.
    pub fn set_local_of(&mut self, def: u32, local: u32) {
        if def != NONE && local != NONE {
            self.s.local_of[def as usize] = local;
            self.s.touched.push(def);
        }
    }

    /// The type of value `v` of the current body.
    /// The type of a place of the current body.
    pub fn place_ty(&self, place: Place) -> TyId {
        match place {
            Place::Local(l) => self.out.locals[(self.base_local + l) as usize].ty,
            Place::Projection(p) => self.out.projections[(self.base_projection + p) as usize].ty,
            Place::Temporary(v) => self.value_ty(v),
            Place::Static(_) => NONE,
        }
    }

    pub fn value_ty(&self, v: u32) -> TyId {
        self.out.values[(self.base_value + v) as usize].ty
    }

    /// A constant scalar value of type `ty`.
    pub fn scalar_value(&mut self, ty: TyId, scalar: crate::types::Scalar, node: NodeId) -> u32 {
        if !self.live() {
            return NONE;
        }
        let at = self.out.scalars.len() as u32;
        self.out.scalars.push(scalar);
        self.value(ty, Rvalue::Scalar(at), node)
    }

    /// Moves the terminator of `block` (already terminated) to the empty
    /// block `fresh`; `block` then reaches `fresh` by a false edge whose
    /// imaginary successor is `imaginary`.
    pub fn move_terminator(&mut self, block: u32, fresh: u32, imaginary: u32) {
        let b = self.out.blocks[(self.base_block + block) as usize];
        let at = self.out.stmts.len() as u32;
        let f = &mut self.out.blocks[(self.base_block + fresh) as usize];
        f.first = at;
        f.end = at;
        f.term = b.term;
        f.source = b.source;
        self.reach_from(fresh, block);
        // The ownership checks follow the imaginary edge (fixture
        // `conditions/reject-irrefutable-or-dead-else`).
        self.reach_from(imaginary, block);
        let entry = &mut self.out.blocks[(self.base_block + block) as usize];
        entry.term = Term::FalseEdge {
            real: fresh,
            imaginary,
        };
    }

    // ----- expressions -----

    fn expr(&mut self, node: NodeId) {
        let ast = self.ast;
        if self.reborrows_place(node) {
            self.push(Task::Reborrow(node));
            self.place(node);
            return;
        }
        match ast.node(node).kind {
            Kind::Literal(_) => {
                let scalar = self.facts(node).iter().find_map(|&(_, fact)| match fact {
                    Fact::Scalar(scalar) => Some(scalar),
                    _ => None,
                });
                // A text literal refers to its static data.
                let Some(scalar) = scalar else {
                    let Kind::Literal(lit) = ast.node(node).kind else {
                        unreachable!("matched above");
                    };
                    let v = self.value(self.ty(node), Rvalue::Text(lit.0), node);
                    self.finish(node, v);
                    return;
                };
                let v = if self.live() {
                    let at = self.out.scalars.len() as u32;
                    self.out.scalars.push(scalar);
                    self.value(self.ty(node), Rvalue::Scalar(at), node)
                } else {
                    NONE
                };
                self.finish(node, v);
            }
            Kind::Name | Kind::Path { .. } | Kind::Qualified { .. } => {
                let v = self.path(node);
                self.finish(node, v);
            }
            Kind::Group(inner) => {
                self.push(Task::Adjust(node));
                self.push(Task::Expr(inner));
            }
            Kind::Match { .. } => self.match_start(node),
            Kind::Attributed { .. } => self.attributed(node),
            Kind::Tuple(items) | Kind::Array(items) if !self.is_unit_tuple(node) => {
                self.push(Task::Aggregate(node));
                for item in self.active_items(items).into_iter().rev() {
                    self.push(Task::Expr(item));
                }
            }
            Kind::Closure { .. } => self.push(Task::Closure(node)),
            // A `const` closure is its closure's value.
            Kind::ConstClosure(inner) => {
                self.push(Task::Adjust(node));
                self.push(Task::Expr(inner));
            }
            Kind::Tuple(_) => {
                let v = self.unit(node);
                self.finish(node, v);
            }
            Kind::Repeat { value, .. } => {
                self.push(Task::Repeat(node));
                self.push(Task::Expr(value));
            }
            // A source client's `start..=end` is the call of its
            // `RangeInclusive::new`: the callee, both values, then the
            // call.
            Kind::Range {
                start: Some(start),
                end: Some(end),
                inclusive: true,
            } => {
                self.push(Task::Call(node));
                self.push(Task::Expr(end));
                self.push(Task::Expr(start));
                self.push(Task::MethodCallee(node));
            }
            // Another range is its language struct's record.
            Kind::Range { start, end, .. } => {
                self.push(Task::Aggregate(node));
                for value in [end, start].into_iter().flatten() {
                    self.push(Task::Expr(value));
                }
            }
            Kind::Struct { fields, base, .. } => {
                self.push(Task::StructEnd(node));
                if let Some(base) = base {
                    self.place(base);
                }
                for init in self.active_items(fields).into_iter().rev() {
                    let Kind::FieldInit { value, .. } = ast.node(init).kind else {
                        unreachable!("type checking reached the initializers");
                    };
                    self.push(Task::Expr(value));
                }
            }
            Kind::Field { .. } | Kind::Index { .. } => self.deref_start(node),
            Kind::Block {
                flavor: crate::syntax::BlockFlavor::Const,
                ..
            } if let Some(rvalue) = self.outlined(node) => {
                let v = self.value(self.ty(node), rvalue, node);
                self.finish(node, v);
            }
            // An async or `gen` block is its closure's value.
            Kind::Block { flavor, .. } if flavor.is_coroutine() && !self.is_own_block(node) => {
                self.push(Task::Closure(node))
            }
            Kind::Block { stmts, tail, .. } => {
                self.push(Task::BlockEnd {
                    node,
                    depth: self.depth(),
                });
                self.sequence(node, stmts, tail);
            }
            Kind::Expansion { items, tail } => {
                self.push(Task::Adjust(node));
                self.sequence(node, items, tail);
            }
            Kind::Unary {
                op: UnOp::Deref, ..
            } => self.deref_start(node),
            Kind::Unary {
                op: UnOp::Borrow | UnOp::BorrowMut,
                operand,
            } => self.borrow_start(node, operand),
            Kind::Unary {
                op: UnOp::RawConst | UnOp::RawMut,
                operand,
            } => self.raw_address_start(node, operand),
            // A `?`: its `branch` callee, the operand by value, then
            // the call and its two paths.
            Kind::Unary {
                op: UnOp::Try,
                operand,
            } => {
                self.push(Task::Try(node));
                self.push(Task::Expr(operand));
                self.push(Task::MethodCallee(node));
            }
            Kind::Unary {
                op: UnOp::Await,
                operand,
            } => {
                self.push(Task::Await(node));
                self.push(Task::Expr(operand));
                self.push(Task::MethodCallee(node));
            }
            Kind::Yield(value) => {
                self.push(Task::Yield(node));
                self.push(match value {
                    Some(value) => Task::Expr(value),
                    None => Task::Unit(node),
                });
            }
            // An overloaded `-` or `!` is the call of its operator
            // method: the callee, the operand by value, then the call.
            Kind::Unary { operand, .. }
                if self
                    .facts(node)
                    .iter()
                    .any(|(_, f)| matches!(f, Fact::Method { .. })) =>
            {
                self.push(Task::Call(node));
                self.push(Task::Expr(operand));
                self.push(Task::MethodCallee(node));
            }
            Kind::Unary { operand, .. } => {
                self.push(Task::Unary(node));
                self.push(Task::Expr(operand));
            }
            Kind::Binary { op, left, right } => self.binary_start(node, op, left, right),
            Kind::Cast { value, .. } => {
                self.push(Task::Cast(node));
                if self.cast_reborrows_place(node).is_some() {
                    self.push(Task::CastReborrow(node));
                    self.place(value);
                } else {
                    if let Some(operand) = self.direct_cast_operand(node, value) {
                        self.direct_casts.push(operand.index());
                    }
                    self.push(Task::Expr(value));
                }
            }
            Kind::Call { callee, args } => {
                self.shuffle_index(callee, args);
                self.push(Task::Call(node));
                for &raw in ast.list(args).iter().rev() {
                    self.push(Task::Expr(NodeId::from_index(raw)));
                }
                // A callable bound's `Fn`/`FnMut` call borrows its callee.
                if self
                    .callable_borrow(node)
                    .is_some_and(|(b, d, _)| b != 0 || d != 0)
                    || self.stepped(node)
                {
                    self.push(Task::CallableReceiver(node));
                    self.operand_place(callee);
                } else {
                    self.push(Task::Expr(callee));
                }
            }
            Kind::MethodCall(id) => {
                let m = *ast.method(id);
                self.method_start(node, m.receiver, m.args);
            }
            Kind::GenericMethodCall { receiver, args, .. } => {
                self.method_start(node, receiver, args)
            }
            Kind::OffsetOf { .. } => self.offset_of(node),
            Kind::InlineAsm { .. } => self.asm_start(node),
            Kind::TryBlock(block) => self.try_block(node, block),
            _ => self.control(node),
        }
    }

    /// A `simd_shuffle` call's index vector is a constant of its own in
    /// LowIR when an inline constant writes it, as an assembly `const`
    /// operand is ([`super::Outline`]): the lanes it names are then known
    /// ([`crate::lower`]'s `simdintrinsic`), where its block run in place
    /// checked and computed each index at every call.
    fn shuffle_index(&mut self, callee: NodeId, args: crate::syntax::ListId) {
        if self.outline != super::Outline::Assembly {
            return;
        }
        let &[_, _, index] = self.ast.list(args) else {
            return;
        };
        let index = NodeId::from_index(index);
        let Kind::Block {
            flavor: crate::syntax::BlockFlavor::Const,
            ..
        } = self.ast.node(index).kind
        else {
            return;
        };
        let shuffles = self
            .typed
            .value_ref(self.file, callee)
            .is_some_and(|def| self.k.names.get(self.k.defs[def as usize].name) == "simd_shuffle");
        if shuffles {
            let key = crate::names::node_key(self.file, index.index());
            self.asm_consts.insert(key, ());
        }
    }

    /// An attributed expression: its owned syntax inside the lint scopes
    /// of its attributes.
    fn attributed(&mut self, node: NodeId) {
        let owned =
            walk::active(self.ast, self.configured, node).expect("type checking reached the owner");
        self.push(Task::Adjust(node));
        if self.fn_body != Some(node) {
            self.open_scopes(node, owned);
        }
        self.push(Task::Expr(owned));
    }

    /// Opens a lint scope for each level of attributes from `node` down to
    /// `owned` that the lints read. Each is left by a [`Task::ScopeEnd`].
    #[inline(never)]
    fn open_scopes(&mut self, mut node: NodeId, owned: NodeId) {
        let invocation =
            matches!(self.ast.node(owned).kind, Kind::Expansion { .. }) || self.is_slot(owned);
        let source = &self.k.files[self.file as usize];
        while let Kind::Attributed { first, end, owned } = self.ast.node(node).kind {
            if crate::lints::is_scope(self.ast, &source.text, first, end, invocation) {
                let def = self.out.bodies.last().expect("the current body").def;
                self.lints.scopes.push(Scope {
                    parent: self.s.scope,
                    def,
                    file: self.file,
                    node,
                    invocation,
                });
                self.s.scope = self.lints.scopes.len() as u32 - 1;
                self.push(Task::ScopeEnd);
            }
            node = owned;
        }
    }

    /// Whether `node` holds the output of an expanded macro invocation (an
    /// expression macro's output replaces its slot).
    fn is_slot(&mut self, node: NodeId) -> bool {
        let invocations = self.expansion.map_or(&[][..], |s| &s.invocations[..]);
        let slots = self.slots.get_or_insert_with(|| {
            let mut slots: Vec<u64> = invocations
                .iter()
                .map(|inv| crate::names::node_key(inv.file, inv.slot))
                .collect();
            slots.sort_unstable();
            slots
        });
        slots
            .binary_search(&crate::names::node_key(self.file, node.index()))
            .is_ok()
    }

    /// Whether `node`'s span edition is 2024 or later, which decides its
    /// temporary scopes (rustc's `blk.span` and `expr.span`): a token a
    /// `macro_rules!` rule wrote has its definition crate's edition
    /// ([`crate::expand::editions`]).
    pub(super) fn at_least_2024(&self, node: NodeId) -> bool {
        let lo = self.ast.node(node).span.lo;
        let edition = match self.expansion {
            Some(state) => state.edition_at(self.k, self.file, lo),
            None => self.k.edition_of(self.file),
        };
        edition.at_least_2024()
    }

    /// Pushes loop body `node`, a terminating scope (rustc's loop bodies, and
    /// a `for` body as its desugared arm): before edition 2024, when a block
    /// tail has no scope of its own, the temporaries it evaluated end with
    /// it, after the block's locals; from 2024 the tail's scope ends them.
    pub(super) fn push_terminating(&mut self, node: NodeId) {
        let scoped = !self.at_least_2024(node);
        self.push_scoped(node, scoped);
    }

    /// Pushes `if` branch or match arm `node`, a terminating scope (rustc's
    /// `if` branches and match arms, in every edition) when the body
    /// destroys values. The scope ends once the branch's value is stored
    /// ([`Builder::leave_arm`]), as rustc's scope exit follows
    /// `expr_into_dest`: before edition 2024 a block branch's tail
    /// temporaries end there, and in every edition an arm expression's
    /// (`D(1) => get(&temp())`).
    pub(super) fn push_branch(&mut self, node: NodeId) {
        self.push(Task::Expr(node));
        self.push(Task::TailStart(None));
    }

    /// Leaves an `if` branch or match arm with `value`: stores it, ends
    /// the branch's terminating scope ([`Builder::push_branch`]) and its
    /// storage, and jumps to `join`.
    pub(super) fn leave_arm(
        &mut self,
        node: NodeId,
        depth: u32,
        merge: u32,
        value: u32,
        join: u32,
    ) {
        if merge != NONE {
            self.store(Place::Local(merge), value, node);
        }
        self.end_owned(node, value);
        self.tail_temps_end(value);
        self.interrupting((NONE, merge), |b| b.close_chain(node, depth, node));
        self.jump(join, node);
    }

    /// Pushes `node`, in a terminating scope of its own when `scoped`
    /// and the body destroys values: the temporaries it evaluated end
    /// with it.
    pub(super) fn push_scoped(&mut self, node: NodeId, scoped: bool) {
        if scoped {
            self.push(Task::TailEnd(node));
            self.push(Task::Expr(node));
            self.push(Task::TailStart(Some(node)));
        } else {
            self.push(Task::Expr(node));
        }
    }

    /// The statements and tail of a block or expansion.
    pub(super) fn sequence(
        &mut self,
        node: NodeId,
        stmts: crate::syntax::ListId,
        tail: Option<NodeId>,
    ) {
        match tail {
            // An edition-2024 tail's temporaries end with the tail; an
            // earlier edition's belong to the enclosing scope (rustc's
            // tail expression scope by the block's edition).
            Some(tail) if self.at_least_2024(node) => {
                self.push(Task::TailEnd(node));
                self.push(Task::Expr(tail));
                self.push(Task::TailStart(Some(tail)));
            }
            Some(tail) if self.drops => {
                self.push(Task::PlainTailEnd);
                self.push(Task::Expr(tail));
                self.push(Task::PlainTailStart(self.depth()));
            }
            Some(tail) => self.push(Task::Expr(tail)),
            None => self.push(Task::Unit(node)),
        }
        for &raw in self.ast.list(stmts).iter().rev() {
            self.push(Task::Stmt(NodeId::from_index(raw)));
        }
    }

    fn path(&mut self, node: NodeId) -> u32 {
        if !self.live() {
            return NONE;
        }
        let def = self
            .typed
            .value_ref(self.file, node)
            .expect("type checking reached the path");
        let rvalue = match self.k.defs[def as usize].kind {
            DefKind::Local | DefKind::Parameter => Rvalue::Read(self.local_place(def, node)),
            DefKind::Function => Rvalue::Function(def),
            // A const parameter reads as a constant of the parameter's
            // definition; an instance substitutes its value.
            DefKind::Const | DefKind::Generic => match self
                .typed
                .const_uses
                .get(&crate::names::node_key(self.file, node.index()))
            {
                Some(&(def, args)) => Rvalue::Assoc { def, args },
                None => Rvalue::Constant(def),
            },
            DefKind::Static => Rvalue::Read(Place::Static(def)),
            DefKind::Constructor | DefKind::Variant => match self.typed.types.kind(self.ty(node)) {
                ty::TyKind::FnItem { .. } => Rvalue::Function(def),
                _ => {
                    let variant = self.typed.adts.variant_of[&def];
                    let args = self.out.args.len() as u32;
                    self.out.args.push(0);
                    Rvalue::Aggregate { variant, args }
                }
            },
            kind => unreachable!("type checking reached a {} path", kind.name()),
        };
        self.value(self.ty(node), rvalue, node)
    }

    /// The active nodes of a list.
    pub(super) fn active_items(&self, list: crate::syntax::ListId) -> Vec<NodeId> {
        self.ast
            .list(list)
            .iter()
            .filter_map(|&raw| walk::active(self.ast, self.configured, NodeId::from_index(raw)))
            .collect()
    }

    fn is_unit_tuple(&self, node: NodeId) -> bool {
        matches!(self.ast.node(node).kind, Kind::Tuple(items) if self.ast.list(items).is_empty())
    }

    /// Records the operands `values` as an aggregate value of `node`.
    pub(super) fn aggregate_value(&mut self, node: NodeId, variant: u32, values: &[u32]) -> u32 {
        if !self.live() {
            return NONE;
        }
        let args = self.out.args.len() as u32;
        self.out.args.push(values.len() as u32);
        self.out.args.extend_from_slice(values);
        self.value(self.ty(node), Rvalue::Aggregate { variant, args }, node)
    }

    fn aggregate_end(&mut self, node: NodeId) {
        // A range is its record: `start`, then `end`, those it has (the
        // source forms).
        let (count, variant) = match self.ast.node(node).kind {
            Kind::Tuple(items) | Kind::Array(items) => (self.active_items(items).len(), NONE),
            Kind::Range { start, end, .. } => {
                let variant = self.fact(node, |fact| match fact {
                    Fact::Aggregate(variant) => Some(variant),
                    _ => None,
                });
                (
                    usize::from(start.is_some()) + usize::from(end.is_some()),
                    variant,
                )
            }
            _ => unreachable!("a tuple, array or range"),
        };
        let first = self.s.results.len() - count;
        let values: Vec<u32> = self.s.results.drain(first..).collect();
        let v = self.aggregate_value(node, variant, &values);
        self.finish(node, v);
    }

    /// A struct expression: the explicit fields in source order, then the
    /// base, whose inherited fields alone are read.
    fn struct_end(&mut self, node: NodeId) {
        let Kind::Struct { fields, base, .. } = self.ast.node(node).kind else {
            unreachable!("a struct expression");
        };
        let variant = self.fact(node, |fact| match fact {
            Fact::Aggregate(variant) => Some(variant),
            _ => None,
        });
        let base_place = base.map(|_| self.pop_place());
        let inits = self.active_items(fields);
        let first = self.s.results.len() - inits.len();
        let explicit: Vec<u32> = self.s.results.drain(first..).collect();
        let adts = &self.typed.adts;
        let v = adts.variants[variant as usize];
        // A union literal's one field is its only operand: every field
        // lies at offset zero and the operand has the field's type.
        if adts.adts[v.adt as usize].is_union {
            let v = self.aggregate_value(node, variant, &explicit);
            self.finish(node, v);
            return;
        }
        let adt_first = adts.variants[adts.adts[v.adt as usize].first as usize].first;
        let mut values = vec![NONE; v.count as usize];
        // Written fields; a field written in unreachable code has no value.
        let mut written = vec![false; v.count as usize];
        for (&init, &value) in inits.iter().zip(&explicit) {
            let field = self.fact(init, |fact| match fact {
                Fact::Field(field) => Some(field),
                _ => None,
            });
            values[(field - v.first) as usize] = value;
            written[(field - v.first) as usize] = true;
        }
        let mut inherited = (self.facts(node).iter())
            .filter_map(|&(_, fact)| match fact {
                Fact::Inherited { field, ty } => Some((field, ty)),
                _ => None,
            })
            .peekable();
        for at in 0..v.count {
            if written[at as usize] {
                continue;
            }
            let Some(base) = base_place else {
                unreachable!("type checking reached the initializers");
            };
            let field = v.first + at;
            let applied = inherited.next_if(|&(f, _)| f == field);
            // A concrete generic aggregate's field has its instance's type,
            // one of a generic body's the declared type under its arguments.
            let adts = &self.typed.adts;
            let instance = adts.variant_in(self.ty(node), variant);
            let ty = match applied {
                Some((_, ty)) if instance == variant => ty,
                _ => adts.fields[(adts.variants[instance as usize].first + at) as usize].ty,
            };
            let p = self.push_projection(ty, base, ProjKind::Field(field - adt_first), node);
            values[at as usize] = if self.live() {
                self.value(ty, Rvalue::Read(Place::Projection(p)), node)
            } else {
                NONE
            };
        }
        let v = self.aggregate_value(node, variant, &values);
        self.finish(node, v);
    }

    /// Applies type checking's adjustments of `node` to its value, then
    /// the region check's.
    pub fn adjust(&mut self, node: NodeId, v: u32) -> u32 {
        let v = self.adjust_typed(node, v);
        self.adjust_regions(node, v)
    }

    /// Applies type checking's adjustments of `node` to its value.
    fn adjust_typed(&mut self, node: NodeId, mut v: u32) -> u32 {
        for &(_, fact) in self.facts(node) {
            if let Fact::Adjust { kind, target } = fact {
                v = match kind {
                    // rustc's `NeverToAny`: a never-typed read that is
                    // not a call (already terminated) ends its block.
                    AdjustKind::Never => {
                        self.terminate(Term::Unreachable, node);
                        NONE
                    }
                    AdjustKind::FunctionPointer => self.value(target, Rvalue::Reify(v), node),
                    // A reference cast's rvalue operand is retyped in
                    // place, never spilled for a reborrow
                    // (`reference-unsizing/grouped`).
                    AdjustKind::Reborrow if self.direct_casts.last() == Some(&node.index()) => {
                        self.direct_casts.pop();
                        self.value(target, Rvalue::Constrain(v), node)
                    }
                    AdjustKind::Reborrow if self.moves_whole(node) => v,
                    AdjustKind::Reborrow => self.reborrow(node, Place::Temporary(v)),
                    AdjustKind::Equality => self.value(target, Rvalue::Constrain(v), node),
                    AdjustKind::Unsize => self.value(
                        target,
                        Rvalue::Cast {
                            kind: CastKind::Unsize,
                            value: v,
                        },
                        node,
                    ),
                    // A mutable reference is reborrowed first, as at a
                    // reference coercion site.
                    // A raw pointer holds no loan: its conversion is a cast,
                    // not a retained constraint.
                    AdjustKind::RawPointer => match self.raw_reborrow(node) {
                        Some(_) => self.raw_borrow(node, Place::Temporary(v), target),
                        None => self.value(
                            target,
                            Rvalue::Cast {
                                kind: CastKind::PointerToPointer,
                                value: v,
                            },
                            node,
                        ),
                    },
                };
            }
        }
        v
    }

    /// Applies the region check's adjustment of `node` to its value.
    pub(super) fn adjust_regions(&mut self, node: NodeId, v: u32) -> u32 {
        match self.extra_adjust(node) {
            Some(AdjustKind::Reborrow) => self.reborrow(node, Place::Temporary(v)),
            Some(AdjustKind::Equality) => self.value(self.ty(node), Rvalue::Constrain(v), node),
            _ => v,
        }
    }

    /// The region check's coercion at `node`, for the views that check
    /// regions.
    fn region_coercion(&self, node: NodeId) -> Option<Coercion> {
        let key = crate::names::node_key(self.file, node.index());
        self.coercions?.get(&key).copied()
    }

    /// Whether the reference type checking reborrows at `node` moves
    /// instead: its region is the target's own, and so is its referent,
    /// which an unsizing or deref coercion changes (`match c { _ => v
    /// }` of `v: &'a mut [u8; 4]` as `&'a mut [u8]`).
    pub(super) fn moves_whole(&self, node: NodeId) -> bool {
        let converts = |&(_, fact): &(u64, Fact)| match fact {
            Fact::Reborrow { derefs, unsize, .. } => derefs != 1 || unsize,
            Fact::CoerceStep { .. } => true,
            _ => false,
        };
        self.region_coercion(node) == Some(Coercion::Move) && !self.facts(node).iter().any(converts)
    }

    /// Whether the bodies are those the loans view lists.
    pub(super) fn loans_view(&self) -> bool {
        self.coercions.is_some() && !self.drops
    }

    /// The region check's adjustment of `node` where type checking
    /// recorded no reborrow, constraint or pointer adjustment.
    pub fn extra_adjust(&self, node: NodeId) -> Option<AdjustKind> {
        let Coercion::Adjust(kind) = self.region_coercion(node)? else {
            return None;
        };
        let recorded = self.facts(node).iter().any(|(_, fact)| {
            matches!(
                fact,
                Fact::Adjust {
                    kind: AdjustKind::Reborrow
                        | AdjustKind::Equality
                        | AdjustKind::FunctionPointer
                        | AdjustKind::RawPointer
                        | AdjustKind::Unsize,
                    ..
                }
            )
        });
        (!recorded).then_some(kind)
    }

    fn binary_start(&mut self, node: NodeId, op: BinOp, left: NodeId, right: NodeId) {
        use BinOp::*;
        let task = match op {
            And | Or => return self.short_start(node, left),
            Assign if crate::types::destructure::destructures(self.ast, node).is_some() => {
                return self.destructure_start(node, left, right);
            }
            Assign => Task::Assign(node),
            AddAssign | SubAssign | MulAssign | DivAssign | RemAssign | BitXorAssign
            | BitAndAssign | BitOrAssign | ShlAssign | ShrAssign
                if self
                    .facts(node)
                    .iter()
                    .any(|(_, f)| matches!(f, Fact::Method { .. })) =>
            {
                // An overloaded compound assignment is the call of its
                // operator method: the callee, the left operand's
                // autoref, the right operand, then the call (rustc's
                // operand order for an overloaded operator).
                self.push(Task::Call(node));
                self.push(Task::Expr(right));
                self.push(Task::MethodReceiver(node));
                self.operand_place(left);
                self.push(Task::MethodCallee(node));
                return;
            }
            AddAssign | SubAssign | MulAssign | DivAssign | RemAssign | BitXorAssign
            | BitAndAssign | BitOrAssign | ShlAssign | ShrAssign => Task::Compound(node),
            // An overloaded comparison is the call of its comparison
            // method: the callee, the left operand's autoref, the right
            // operand's, then the call.
            Eq | Ne | Lt | Le | Gt | Ge
                if self
                    .facts(node)
                    .iter()
                    .any(|(_, f)| matches!(f, Fact::Method { .. })) =>
            {
                self.push(Task::Call(node));
                self.push(Task::OperandBorrow(node));
                self.operand_place(right);
                self.push(Task::MethodReceiver(node));
                self.operand_place(left);
                self.push(Task::MethodCallee(node));
                return;
            }
            // An overloaded operator is the call of its operator
            // method: the callee, the left operand by value, the right
            // operand, then the call.
            _ if self
                .facts(node)
                .iter()
                .any(|(_, f)| matches!(f, Fact::Method { .. })) =>
            {
                self.push(Task::Call(node));
                self.push(Task::Expr(right));
                self.push(Task::Expr(left));
                self.push(Task::MethodCallee(node));
                return;
            }
            _ => {
                self.push(Task::Binary(node));
                self.push(Task::Expr(right));
                self.push(Task::Expr(left));
                return;
            }
        };
        self.push(task);
        // The value is evaluated before a projected destination is formed.
        if !self.is_local_place(left) {
            self.place(left);
        }
        self.push(Task::Expr(right));
    }

    fn unary(&mut self, node: NodeId) {
        let operand = self.pop_result();
        let (negate, literal) = self.fact(node, |fact| match fact {
            Fact::Unary {
                negate, literal, ..
            } => Some((negate, literal)),
            _ => None,
        });
        let rvalue = Rvalue::Unary {
            negate,
            literal,
            operand,
        };
        let v = self.value(self.ty(node), rvalue, node);
        self.finish(node, v);
    }

    fn binary(&mut self, node: NodeId) {
        let right = self.pop_result();
        let left = self.pop_result();
        let op = self.fact(node, |fact| match fact {
            Fact::Binary { op, .. } => Some(op),
            _ => None,
        });
        let v = self.value(self.ty(node), Rvalue::Binary { op, left, right }, node);
        self.finish(node, v);
    }

    /// `place = value`: the value is evaluated before the destination.
    fn assign(&mut self, node: NodeId) {
        let value = self.pop_result();
        let place = self.assigned_place(node);
        // The incoming value is evaluated, then the old one destroyed (a
        // diverging value leaves no value).
        let replaces = value != NONE && self.needs_drop(self.value_ty(value));
        if replaces {
            self.emit(
                StmtKind::Drop {
                    place,
                    replace: true,
                },
                node,
            );
        }
        self.store(place, value, node);
        // What the old value's destructor leaves by unwinding is the store,
        // and nothing the expression around the assignment does after it.
        if replaces && self.shares_chains() {
            self.cleanup_point(self.depth(), self.owned_floor(), NONE, node);
        }
        let v = self.unit(node);
        self.finish(node, v);
    }

    /// `place op= value`: the value is evaluated before the place is read.
    fn compound(&mut self, node: NodeId) {
        let value = self.pop_result();
        let (op, ty) = self.fact(node, |fact| match fact {
            Fact::Assign {
                op: Some(op), left, ..
            } => Some((op, left)),
            _ => None,
        });
        let place = self.assigned_place(node);
        let current = self.value(ty, Rvalue::Read(place), node);
        let rvalue = Rvalue::Binary {
            op,
            left: current,
            right: value,
        };
        let updated = self.value(ty, rvalue, node);
        self.store(place, updated, node);
        let v = self.unit(node);
        self.finish(node, v);
    }

    /// The destination of an assignment: the local, or the projection
    /// formed after the value.
    fn assigned_place(&mut self, node: NodeId) -> Place {
        let Kind::Binary { left, .. } = self.ast.node(node).kind else {
            unreachable!("an assignment");
        };
        if !self.is_local_place(left) {
            return self.pop_place();
        }
        let def = self.fact(node, |fact| match fact {
            Fact::Assign { def, .. } => Some(def),
            _ => None,
        });
        self.local_place(def, node)
    }

    fn cast(&mut self, node: NodeId) {
        let mut value = self.pop_result();
        let (kind, source) = self.fact(node, |fact| match fact {
            Fact::Cast { kind, source, .. } => Some((kind, source)),
            _ => None,
        });
        // A reference cast is its operand's coercion, as is an array's
        // to its own type.
        let array = |ty| matches!(ty, TyKind::Array { .. } | TyKind::ArrayN { .. });
        if kind == CastKind::Coercion
            || kind == CastKind::Identity && array(self.typed.types.kind(source))
        {
            return self.finish(node, value);
        }
        // A mutable reference cast to a raw pointer is reborrowed first,
        // as at a coercion site (`pointer-join`: `&mut a as *mut u8`
        // through a temporary).
        if kind == CastKind::PointerToPointer
            && matches!(
                self.typed.types.kind(source),
                TyKind::Reference { mutable: true, .. }
            )
            && self.cast_reborrows_place(node).is_none()
            && let Kind::Cast { value: operand, .. } = self.ast.node(node).kind
        {
            value = match self.typed.types.kind(self.ty(node)) {
                TyKind::Pointer { mutable: false, .. } => {
                    self.raw_borrow(operand, Place::Temporary(value), self.ty(node))
                }
                _ => self.reborrow(operand, Place::Temporary(value)),
            };
        }
        let v = self.value(self.ty(node), Rvalue::Cast { kind, value }, node);
        self.finish(node, v);
    }

    /// A call: the callee, then the arguments left to right. A call of
    /// type `!` ends its block.
    fn call(&mut self, node: NodeId) {
        let count = match self.ast.node(node).kind {
            Kind::Call { args, .. } => self.ast.list(args).len(),
            // A method call's receiver is its first argument.
            Kind::MethodCall(id) => self.ast.list(self.ast.method(id).args).len() + 1,
            Kind::GenericMethodCall { args, .. } => self.ast.list(args).len() + 1,
            // An overloaded operator's operands.
            Kind::Binary { .. } | Kind::Index { .. } | Kind::Range { .. } => 2,
            Kind::Unary { .. } | Kind::Field { .. } => 1,
            _ => unreachable!("a call"),
        };
        // An overloaded index's call, or an overloaded dereference's, is
        // its place's reference, not the node's value: no adjustment
        // applies to it.
        let index = matches!(
            self.ast.node(node).kind,
            Kind::Index { .. }
                | Kind::Field { .. }
                | Kind::Unary {
                    op: UnOp::Deref,
                    ..
                }
        );
        let first = self.s.results.len() - count;
        let callee = self.s.results[first - 1];
        let signature = self.fact(node, |fact| match fact {
            Fact::Call { signature } => Some(signature),
            _ => None,
        });
        let mut v = NONE;
        if let Some((member, signature)) = self.async_member(node) {
            let inputs = self.s.results[first..].to_vec();
            v = self.async_call((member, signature), callee, &inputs, node);
        } else if self.live() {
            let at = self.out.args.len() as u32;
            self.out.args.push(count as u32);
            self.out.args.extend_from_slice(&self.s.results[first..]);
            let rvalue = Rvalue::Call {
                signature,
                callee,
                args: at,
            };
            let ty = if index {
                self.call_result(node)
            } else {
                self.ty(node)
            };
            v = self.value(ty, rvalue, node);
        }
        self.s.results.truncate(first - 1);
        if index {
            self.push_result(v);
            return;
        }
        if self.ty(node) == ty::NEVER {
            self.terminate(Term::Unreachable, node);
            v = NONE;
        }
        self.finish(node, v);
    }

    // ----- statements -----

    fn stmt(&mut self, node: NodeId) {
        let ast = self.ast;
        match ast.node(node).kind {
            Kind::Let(id) if ast.let_stmt(id).super_let => self.super_let(node, *ast.let_stmt(id)),
            Kind::Let(id) => {
                let stmt = *ast.let_stmt(id);
                self.open_let(stmt.init.is_some());
                self.temp_scope(node);
                self.let_start(node, stmt);
            }
            Kind::Statement { expr, semi } => {
                // Configuration removed the expression and so the statement.
                if walk::active(ast, self.configured, expr).is_none() {
                    return;
                }
                self.temp_scope(node);
                self.push(Task::StmtEnd(node));
                // The parser attaches a statement's attributes to its
                // expression; their scopes hold the statement's discard.
                if matches!(ast.node(expr).kind, Kind::Attributed { .. }) {
                    self.attributed(expr);
                } else {
                    self.push(Task::Expr(expr));
                }
                if semi {
                    let def = self.out.bodies.last().expect("the current body").def;
                    self.lints.discards.push(Discard {
                        def,
                        file: self.file,
                        expr,
                        scope: self.s.scope,
                    });
                }
            }
            Kind::Item(_) | Kind::EmptyStatement => {
                self.unit(node);
            }
            Kind::Attributed { .. } => {
                if let Some(owned) = walk::active(ast, self.configured, node) {
                    // An item's attributes are its own (`lints::attrs`).
                    if !matches!(ast.node(owned).kind, Kind::Item(_)) {
                        self.open_scopes(node, owned);
                    }
                    self.push(Task::Stmt(owned));
                }
            }
            _ => {
                self.push(Task::Discard);
                self.push(Task::Expr(node));
            }
        }
    }

    pub(super) fn let_start(&mut self, node: NodeId, stmt: LetStmt) {
        let root = self.typed.patterns.root(self.file, stmt.pat.index());
        let Some(init) = stmt.init else {
            match root {
                Some(pat) => self.binding_locals(pat, false),
                None => {
                    self.bind(stmt.pat, self.ty(stmt.pat), Role::Binding);
                }
            }
            self.unit(node);
            return;
        };
        if root.is_some() {
            self.push(Task::LetPatternEnd(node));
            // A place initializer binds in place: the region check's fresh
            // relation of an unannotated pattern is no value of its own
            // (`pattern-native/whole-rest`: `let [rest @ ..] = s` selects
            // from `s`).
            if self.equality_place(init).is_some() {
                self.place(init);
            } else {
                self.operand_place(init);
            }
            return;
        }
        // A wildcard does not read a plain local place (`let _ = x;`); a
        // projected place is formed but not read. A wildcard mentions a
        // place without reading it (rustc's `PlaceMention`,
        // `mentions/expired-reference-mention`); a projected place is
        // formed first.
        if self.is_wildcard(stmt.pat) && self.equality_place(init).is_some() {
            // A closure body's wildcard on a place it does not capture
            // is only the enclosing body's fake read
            // (`captures/wildcard-initialized`).
            if self.uncaptured_place(init) {
                self.unit(node);
                return;
            }
            self.push(Task::LetPlaceEnd(node));
            self.place(init);
            return;
        }
        self.push(Task::LetEnd(node));
        self.push(Task::Expr(init));
    }

    /// Ends a rooted `let` once its initializer's place is formed.
    fn let_pattern_end(&mut self, node: NodeId) {
        let place = self.pop_place();
        let Kind::Let(id) = self.ast.node(node).kind else {
            unreachable!("a let statement");
        };
        let stmt = *self.ast.let_stmt(id);
        let pat = self
            .typed
            .patterns
            .root(self.file, stmt.pat.index())
            .expect("type checking selected the pattern");
        // A by-reference binding makes the initializer's temporary the
        // `let`'s extended storage (rustc's `is_binding_pat`); a `super
        // let`'s lives as its bindings do: extended with them, or in the
        // enclosing temporaries' scope.
        if self.typed.patterns.is_binding_pat(pat)
            && let Some(t) = self.temp_owner(place)
            && (!stmt.super_let || self.extended_stmt(node))
            && self.extended_at.insert(t, ()).is_none()
        {
            self.extend(t);
        }
        self.place_input(place, pat);
        if !stmt.super_let {
            self.join_extended();
        }
        match stmt.els {
            Some(els) => self.let_else_start(pat, place, els, node),
            None => {
                self.bind_root(pat, place, node);
                self.unit(node);
            }
        }
    }

    fn let_end(&mut self, node: NodeId) {
        let value = self.pop_result();
        let Kind::Let(id) = self.ast.node(node).kind else {
            unreachable!("a let statement");
        };
        let stmt = *self.ast.let_stmt(id);
        if !stmt.super_let {
            self.join_extended();
        }
        let pat = stmt.pat;
        let local = self.bind(pat, self.ty(pat), Role::Binding);
        if local != NONE {
            self.store(Place::Local(local), value, node);
        }
        self.unit(node);
    }

    /// The binding pattern under groups, or the pattern itself.
    pub(super) fn ungroup_pattern(&self, mut pat: NodeId) -> NodeId {
        while let Kind::Group(inner) = self.ast.node(pat).kind {
            pat = inner;
        }
        pat
    }

    pub(super) fn is_wildcard(&self, pat: NodeId) -> bool {
        matches!(
            self.ast.node(self.ungroup_pattern(pat)).kind,
            Kind::Wildcard
        )
    }

    /// Whether `node` is a local or parameter path under groups, with no
    /// adjustment that would need its value.
    pub(super) fn is_local_place(&self, mut node: NodeId) -> bool {
        loop {
            if self
                .facts(node)
                .iter()
                .any(|(_, fact)| matches!(fact, Fact::Adjust { .. }))
            {
                return false;
            }
            match self.ast.node(node).kind {
                Kind::Group(inner) => node = inner,
                Kind::Name | Kind::Path { .. } => {
                    return self.typed.value_ref(self.file, node).is_some_and(|def| {
                        matches!(
                            self.k.defs[def as usize].kind,
                            DefKind::Local | DefKind::Parameter
                        )
                    });
                }
                _ => return false,
            }
        }
    }

    /// Whether a `let`'s initializer is a local (`Some(false)`) or
    /// projection (`Some(true)`: a field, index or dereference) place
    /// whose only adjustments are region equalities (the same-shape
    /// coercion, the region check's fresh relation): a rooted pattern
    /// binds in place, a wildcard reads nothing (rustc's `PlaceMention`
    /// of `let _ = *r` neither reads nor moves `*r`). So is a static no
    /// read may move; one of a `Copy` type is read.
    pub(super) fn equality_place(&self, init: NodeId) -> Option<bool> {
        let equality = self.facts(init).iter().all(|(_, fact)| match fact {
            Fact::Adjust { kind, .. } => *kind == AdjustKind::Equality,
            _ => true,
        });
        let mut node = init;
        while let Kind::Group(inner) = self.ast.node(node).kind {
            node = inner;
        }
        if !equality || !matches!(self.extra_adjust(init), None | Some(AdjustKind::Equality)) {
            return None;
        }
        match self.ast.node(node).kind {
            Kind::Name | Kind::Path { .. } => {
                let def = self.typed.value_ref(self.file, node)?;
                let stored = match self.k.defs[def as usize].kind {
                    DefKind::Local | DefKind::Parameter => true,
                    DefKind::Static => !(self.typed.adts).is_copy(&self.typed.types, self.ty(node)),
                    _ => false,
                };
                stored.then_some(false)
            }
            Kind::Field { .. }
            | Kind::Index { .. }
            | Kind::Unary {
                op: UnOp::Deref, ..
            } => (node == init || self.is_projection_place(node)).then_some(true),
            _ => None,
        }
    }

    /// Whether `node` is a field, index or dereference place expression
    /// without adjustments.
    fn is_projection_place(&self, mut node: NodeId) -> bool {
        loop {
            if self
                .facts(node)
                .iter()
                .any(|(_, fact)| matches!(fact, Fact::Adjust { .. }))
            {
                return false;
            }
            match self.ast.node(node).kind {
                Kind::Group(inner) => node = inner,
                Kind::Field { .. }
                | Kind::Index { .. }
                | Kind::Unary {
                    op: UnOp::Deref, ..
                } => return true,
                _ => return false,
            }
        }
    }

    /// Makes the local of a parameter or `let` pattern live. A wildcard
    /// binds no local, except a parameter's slot.
    pub(super) fn bind(&mut self, pat: NodeId, ty: TyId, role: Role) -> u32 {
        let pat = self.ungroup_pattern(pat);
        let (def, mutable) = match self.ast.node(pat).kind {
            Kind::Binding { mutable, .. } => {
                let def = self.fact(pat, |fact| match fact {
                    Fact::Binding(def) => Some(def),
                    _ => None,
                });
                (def, mutable)
            }
            Kind::Receiver { .. } => {
                let def = self.fact(pat, |fact| match fact {
                    Fact::Binding(def) => Some(def),
                    _ => None,
                });
                (def, false)
            }
            _ if role == Role::Binding => return NONE,
            _ => (NONE, false),
        };
        let local = self.new_local(ty, role, def, mutable, pat);
        if def != NONE && local != NONE {
            self.s.local_of[def as usize] = local;
            self.s.touched.push(def);
        }
        local
    }
}
