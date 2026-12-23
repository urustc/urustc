//! Typed bodies: executable control-flow bodies built from type
//! checking's resolved and typed syntax.
//!
//! Construction consumes type checking's facts and repeats no lookup,
//! inference or literal conversion: node types, binding and
//! control-target facts, literal bits, operator and cast selections,
//! call signatures and adjustments. Expansion's resolved value
//! references name the definitions of paths. The result is a flat body
//! model per function and initializer: locals, evaluated values,
//! argument lists, statements and blocks, each numbered from zero within
//! its body and stored in crate-wide arenas ([`Bodies`]).
//!
//! [`build`] walks a body with an explicit task stack, so neither nesting
//! nor long operator chains cost host stack. Per-body scratch (the local of
//! each definition, the storage stack, transfer frames, block reachability)
//! is reused across bodies, and only touched definition slots are cleared.
//! [`text`] renders the `--emit-body-ir` view.

mod asm;
mod build;
mod closure;
mod control;
mod derefstep;
mod destructure;
mod extended;
mod generated;
mod guard;
mod matches;
mod offsetof;
mod owned;
mod place;
mod superlet;
mod text;
mod tryop;
mod unwind;

pub use build::build_crate_with;
pub use text::write_view;
pub use unwind::Edges;

/// Which inline constants a build reads as constants of their own
/// ([`InlineBody`]): none (a checked view), assembly `const` operands
/// and vector shuffles' indices only (a LowIR source core's without
/// guests, whose other inline constants stay in place), or all (a LowIR
/// program's).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Outline {
    #[default]
    None,
    Assembly,
    All,
}

use crate::names::NONE;
use crate::syntax::BinOp;
use crate::types::ty::TyId;
use crate::types::{CastKind, InitKind, Scalar};

/// A local's role: a parameter at its signature index, a pattern binding,
/// or the result slot that joins the paths of a control construct.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Parameter(u32),
    Binding,
    Merge,
    /// A guard's read-only view of a binding: it holds the address of the
    /// binding's matched place; its type is the binding's.
    View,
}

/// A local: 28 bytes (unit test `records_are_compact`).
#[derive(Clone, Copy, Debug)]
pub struct Local {
    pub ty: TyId,
    pub role: Role,
    /// The binding's definition, or [`crate::names::NONE`].
    pub def: u32,
    /// The local below this one on the storage stack when it became live.
    pub parent: u32,
    pub source: u32,
    pub mutable: bool,
}

/// A place a body reads, stores or borrows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    Local(u32),
    Static(u32),
    /// A body projection `pN`.
    Projection(u32),
    /// The value `vN` held in an unnamed temporary.
    Temporary(u32),
}

/// A place projected from `base`: 24 bytes. A projection is evaluated by
/// its `project` statement before the place is used (an index projection
/// checks its bound there).
#[derive(Clone, Copy, Debug)]
pub struct Projection {
    pub ty: TyId,
    pub base: Place,
    pub kind: ProjKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ProjKind {
    /// The referent of the reference held in `base`, with the reference's
    /// region ([`crate::types::ty::Region::raw`]).
    Deref { region: u32, mutable: bool },
    /// The field at this ordinal of the base's tuple or aggregate fields
    /// (all variants, in declaration order).
    Field(u32),
    /// The array element whose index is this value.
    Index(u32),
    /// The array element, or the subarray, starting at this constant
    /// in-bounds index (a selected pattern's place).
    Element(u32),
    /// The slice element `offset` (one-based) from the end, selected
    /// after a length test of at least `minimum`.
    FromEnd { offset: u32, minimum: u32 },
    /// The subslice without `prefix` leading and `suffix` trailing
    /// elements, selected after a length test.
    Subslice { prefix: u32, suffix: u32 },
    /// The subslice of an array or slice between the values `start` and
    /// `end`, checked against the length where it is projected. Without
    /// an `end` ([`NONE`]), `start` is the `Range<usize>` value that
    /// holds both bounds.
    Range { start: u32, end: u32 },
}

impl ProjKind {
    /// The values the projection is formed from beside its base: the
    /// index, or the range or its bounds.
    pub fn operands(self) -> impl Iterator<Item = u32> {
        let (first, second) = match self {
            ProjKind::Index(v) => (v, NONE),
            ProjKind::Range { start, end } => (start, end),
            _ => (NONE, NONE),
        };
        [first, second].into_iter().filter(|&v| v != NONE)
    }
}

/// How a value is computed. Operands name earlier values of the body.
#[derive(Clone, Copy, Debug)]
pub enum Rvalue {
    Unit,
    /// An index into [`Bodies::scalars`].
    Scalar(u32),
    Read(Place),
    /// A reference to a place.
    Borrow(Place),
    Function(u32),
    Constant(u32),
    /// A generic associated constant `def` over its complete arguments;
    /// concrete instances select their value ([`crate::monomorphization`]), which
    /// then reads as a [`Rvalue::Constant`].
    Assoc {
        def: u32,
        args: crate::types::ty::List,
    },
    /// A function item converted to its function pointer.
    Reify(u32),
    /// Inline assembly block [`crate::types::Typed::asms`]`[N]`, as the
    /// callee of the call that runs it.
    Asm(u32),
    /// A retained type or region conversion obligation.
    Constrain(u32),
    Unary {
        negate: bool,
        literal: bool,
        operand: u32,
    },
    Binary {
        op: BinOp,
        left: u32,
        right: u32,
    },
    Cast {
        kind: CastKind,
        value: u32,
    },
    /// A tuple, array or struct/variant value; `args` indexes
    /// [`Bodies::args`]: the count, then one operand per field in
    /// declaration order. `variant` is [`crate::names::NONE`] for tuples
    /// and arrays.
    Aggregate {
        variant: u32,
        args: u32,
    },
    /// An array of the type's length, every element the operand.
    Repeat(u32),
    /// Whether the enum value at `place` is `variant`: a read of its tag
    /// alone (pattern checking's `is-variant VARIANT PLACE`).
    IsVariant {
        variant: u32,
        place: Place,
    },
    /// Whether the `str` place holds exactly the bytes of pattern
    /// checking's text value `text` (a string literal pattern): a
    /// length check, then a byte comparison.
    TextEq {
        place: Place,
        text: u32,
    },
    /// The `usize` length of the slice or `str` place: a read of its
    /// reference's metadata alone (slice and text patterns).
    Len(Place),
    /// The validity check an empty match makes of its input (pattern
    /// checking's `validate PLACE`): it executes nothing.
    Validate(Place),
    /// A string or byte string literal: the [`crate::syntax::LitId`] of the
    /// literal in the body's file. Its value is a reference to static text
    /// data.
    Text(u32),
    /// The input of the activation that resumed a generated body at the
    /// suspension before this block: a poll's context or a coroutine's
    /// resume value.
    Resumed,
    /// `args` indexes [`Bodies::args`]: the count, then the arguments.
    Call {
        signature: TyId,
        callee: u32,
        args: u32,
    },
}

/// An evaluated value: 20 bytes. Its statement records its source.
#[derive(Clone, Copy, Debug)]
pub struct Value {
    pub ty: TyId,
    pub rvalue: Rvalue,
}

#[derive(Clone, Copy, Debug)]
pub enum StmtKind {
    /// `let _ = place` (rustc's `PlaceMention`): a use of the place's
    /// regions at this point that neither reads nor checks it.
    Mention(Place),
    /// A closure's fake read of a place it only inspects (a wildcard's;
    /// rustc's `FakeRead` of the closure's captures): where the closure
    /// is formed, the place must be initialized and its regions are
    /// used. It lowers to nothing.
    FakeRead(Place),
    Live(u32),
    Dead(u32),
    /// The locals from `last` back through `first` along their storage
    /// links, in reverse live order.
    EndStorage {
        first: u32,
        last: u32,
    },
    Store {
        place: Place,
        value: u32,
    },
    /// The evaluation of a value.
    Value(u32),
    /// The evaluation of a projection's base reference.
    Project(u32),
    /// A static retry path's selection of projection `proj` from its
    /// anchor (pattern checking's `select pN anchor=PLACE`): the `steps`
    /// projections ending at `proj` ([`Bodies::select_chain`]) form
    /// their addresses afresh in this block, with no `project` statement
    /// per step.
    Select {
        proj: u32,
        steps: u32,
    },
    /// A guard's read-only view of a binding (pattern checking's
    /// `bind-view`): the [`Bodies::view_binds`] entry at this index. It
    /// evaluates no value.
    BindView(u32),
    /// The start of a guard whose match tests places (rustc's fake
    /// shallow borrows): the protection of the tested places begins. The
    /// loans view's decisions also list one where the reference has a
    /// statement without effect.
    GuardStart,
    /// The start of a guard's success block (rustc's guard fake reads):
    /// the guard's protections end; its views are the
    /// [`Bodies::view_binds`] entries `first..end`.
    GuardSuccess {
        first: u32,
        end: u32,
    },
    /// The implicit destruction of the value at a place, if any of it is
    /// initialized: a scope's local before its storage ends, a
    /// statement's temporary, or an assignment's old value. Only a body
    /// built for LowIR has these; the drop plan ([`crate::drops`])
    /// elaborates each one. `replace` marks an assignment's destruction
    /// of the old value, which the store then reinitializes.
    Drop {
        place: Place,
        replace: bool,
    },
}

/// A block statement: 20 bytes (a drop's place and flag).
#[derive(Clone, Copy, Debug)]
pub struct Stmt {
    pub kind: StmtKind,
    pub source: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Term {
    /// Not terminated yet (only during construction).
    Open,
    Jump(u32),
    Branch {
        cond: u32,
        then: u32,
        els: u32,
    },
    Return(u32),
    Unreachable,
    /// An edge ordinary decisions cannot take to `imaginary` (an
    /// irrefutable pattern's failure): execution follows `real`, and
    /// ownership checks traverse both.
    FalseEdge {
        real: u32,
        imaginary: u32,
    },
    /// The end of a call that may unwind (a LowIR body's): it returns
    /// to `next`; an unwind runs `cleanup` (the edge's cleanup chain,
    /// or `resume` itself without one) and then the body's `resume`
    /// block.
    Unwind {
        next: u32,
        cleanup: u32,
        resume: u32,
    },
    /// An unwinding body's point after destruction that may unwind: the
    /// destruction before it unwinds through `cleanup` to `resume`;
    /// execution continues at `next`.
    Cleanup {
        next: u32,
        cleanup: u32,
        resume: u32,
    },
    /// The body's resume block: an unwind leaves the body, or aborts in
    /// a body that cannot unwind.
    Resume,
    /// A generated body's suspension: its resumer gets `value`
    /// ([`crate::names::NONE`] for an await's) and the next resumption
    /// continues at `next`. Destroying the suspended body instead runs
    /// `cancel`, which a body built without destruction has none of
    /// ([`crate::names::NONE`]).
    Suspend {
        value: u32,
        next: u32,
        cancel: u32,
    },
    /// The end of a suspended body's destruction.
    Cancelled,
}

/// A block: its statements `first..end` in [`Bodies::stmts`] and its
/// terminator. A block is filled while it is current, so its statements
/// are contiguous.
#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub first: u32,
    pub end: u32,
    pub term: Term,
    pub source: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyKind {
    Function { signature: TyId },
    Initializer(InitKind),
}

/// One body and the first index of each of its arenas; the next body's
/// indices (or the arena lengths) end them.
#[derive(Clone, Copy, Debug)]
pub struct BodyRecord {
    pub kind: BodyKind,
    pub def: u32,
    pub result: TyId,
    /// The body's root node.
    pub source: (u32, u32),
    pub locals: u32,
    pub values: u32,
    pub stmts: u32,
    pub blocks: u32,
    pub projections: u32,
    /// A closure body's closure ([`crate::types::closure`]), or
    /// [`crate::names::NONE`].
    pub closure: u32,
    /// An inline constant's body: its index in [`Bodies::inlines`], or
    /// [`crate::names::NONE`].
    pub inline: u32,
}

/// An inline constant a LowIR program reads as a constant of its own
/// (the reference's anonymous constant): its holder's value reads
/// constant `defs + index` ([`Rvalue::Constant`], or [`Rvalue::Assoc`]
/// over the holder's identity arguments in a generic holder), whose
/// initializer is its block's own body.
#[derive(Clone, Copy, Debug)]
pub struct InlineBody {
    pub file: u32,
    pub node: u32,
    /// The definition whose typed body holds it.
    pub holder: u32,
    /// Its body's index ([`crate::names::NONE`] until built, and for a
    /// suppressed one).
    pub body: u32,
    /// A known zero-length repeat's operand: never evaluated, it has no
    /// body (the reference counts it as a concrete body).
    pub suppressed: bool,
}

/// A guard's protected region: the guard block, the blocks of its
/// success and failure, and its protected places: shallow ones (places
/// any arm of the match tests) and deep ones (the places its bindings'
/// views address).
#[derive(Clone, Copy, Debug)]
pub struct GuardRec {
    pub body: u32,
    pub start: u32,
    pub then: u32,
    pub els: u32,
    /// Ranges of `protects`.
    pub shallow: (u32, u32),
    pub deep: (u32, u32),
    /// The first guard of its [`TagRun`], or itself.
    pub run: u32,
    /// The values (in the crate's arena) making the bindings and their
    /// views: the protection starts after them (rustc's fake borrows).
    pub bound: (u32, u32),
    /// The statements committing the bindings at guard completion.
    pub commit: (u32, u32),
}

/// An arm in a run of arms that all test the tag of one place first, after
/// or at a guarded one: the values (in the crate's arena) of its decision
/// and captures, and the run's first guard. rustc's decision tree reads that
/// tag once for the run, so the test here is no access that a binding made
/// before the run's guards conflicts with.
#[derive(Clone, Copy, Debug)]
pub struct TagRun {
    pub values: (u32, u32),
    pub guard: u32,
}

/// A storage end without a statement of its own, before global statement
/// index `at` of body-relative block `block` (a point of that block): a
/// live loan of the ended storage is an error at that point, reported at
/// `source` or, without one ([`crate::names::NONE`]), at the point's
/// node. Scope ends and exits record them ([`EndKind`]).
#[derive(Clone, Copy, Debug)]
pub struct TempEnd {
    pub body: u32,
    pub at: u32,
    pub block: u32,
    pub kind: EndKind,
    pub source: u32,
}

/// What a [`TempEnd`] ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndKind {
    /// Temporary `value` that node `borrow` borrowed in a statement,
    /// block tail, branch or let chain scope; the loan check ignores an
    /// extended or promoted borrow's end here, and that of a guarded
    /// match's input, whose node is [`crate::names::NONE`].
    Scoped { value: u32, borrow: u32 },
    /// A `super let` local whose storage ends with its scope's
    /// temporaries (it has no `dead` statement).
    Local(u32),
    /// Extended storage entry `entry` ([`ExtLink::entry`]).
    Extended(u32),
    /// The extended storage of [`Bodies::ext_links`] from `top` down its
    /// links to `floor`, exclusive.
    Linked { top: u32, floor: u32 },
}

/// A storage stack's extended storage entry (extended temporaries and
/// `super let` bindings): `entry` is a temporary, or a local with
/// [`EXT_LOCAL`], and `below` the link of the extended storage beneath
/// it on the stack, or [`crate::names::NONE`].
#[derive(Clone, Copy, Debug)]
pub struct ExtLink {
    pub entry: u32,
    pub below: u32,
}

/// Marks an extended storage or owning-temporary entry that is a
/// `super let` local rather than a temporary.
pub const EXT_LOCAL: u32 = 1 << 31;

impl ExtLink {
    /// The local or temporary root that extended storage `entry` is.
    pub fn root(entry: u32) -> Place {
        match entry & EXT_LOCAL {
            0 => Place::Temporary(entry),
            _ => Place::Local(entry & !EXT_LOCAL),
        }
    }
}

/// A guard view's binding: view local `view` holds the address of the
/// matched `place`.
#[derive(Clone, Copy, Debug)]
pub struct ViewBind {
    pub view: u32,
    pub place: Place,
    /// The local of a by-reference binding, bound before the guard and the
    /// arm's own once it succeeds, or [`crate::names::NONE`]. `place` is
    /// that local, or in the loans view an exclusive one's referent: the
    /// view is then a read-only form of the reference itself.
    pub binding: u32,
}

impl ViewBind {
    /// What the view's dereference names.
    pub fn named(&self) -> Place {
        if self.binding == crate::names::NONE || self.place == Place::Local(self.binding) {
            return self.place;
        }
        Place::Local(self.view)
    }
}

/// A protected place: `base`, then the selections `first..end` of
/// `protect_steps` (each with its selected type).
#[derive(Clone, Copy, Debug)]
pub struct Protect {
    pub base: Place,
    pub first: u32,
    pub end: u32,
    /// A view's binding node, or [`crate::names::NONE`].
    pub source: u32,
}

/// The typed bodies of a crate.
#[derive(Default)]
pub struct Bodies {
    /// The storage ends without statements, in emission order.
    pub temp_ends: Vec<TempEnd>,
    /// The extended storage entries' links, in stacking order.
    pub ext_links: Vec<ExtLink>,
    /// Guard regions in body order.
    pub guards: Vec<GuardRec>,
    /// By value.
    pub tag_runs: Vec<TagRun>,
    pub protects: Vec<Protect>,
    pub protect_steps: Vec<(ProjKind, TyId)>,
    /// The guard views' bindings, in statement order.
    pub view_binds: Vec<ViewBind>,
    /// The scalar temporaries that pattern inputs read through their
    /// place because a by-reference capture borrows them, by value index,
    /// ascending: lowering stores each at its definition.
    pub placed: Vec<u32>,
    pub bodies: Vec<BodyRecord>,
    /// The inline constants read as constants, in key order.
    pub inlines: Vec<InlineBody>,
    pub locals: Vec<Local>,
    pub values: Vec<Value>,
    pub scalars: Vec<Scalar>,
    pub args: Vec<u32>,
    pub stmts: Vec<Stmt>,
    pub blocks: Vec<Block>,
    pub projections: Vec<Projection>,
    /// The arenas' lengths before the bodies that are only checked:
    /// anonymous constants (explicit enum discriminants, array lengths,
    /// const arguments) and their closures, which no phase after the
    /// loan check reads ([`Bodies::drop_checked_only`]).
    pub checked_only: Option<Marks>,
    /// The checked-only bodies the checking views do not list, by source
    /// ([`crate::types::AnonBody::listed`]).
    pub unlisted: Vec<(u32, u32)>,
}

/// [`Bodies`]' arena lengths at one body boundary.
#[derive(Clone, Copy, Debug)]
pub struct Marks {
    temp_ends: usize,
    ext_links: usize,
    guards: usize,
    tag_runs: usize,
    protects: usize,
    protect_steps: usize,
    view_binds: usize,
    placed: usize,
    bodies: usize,
    locals: usize,
    values: usize,
    scalars: usize,
    args: usize,
    stmts: usize,
    blocks: usize,
    projections: usize,
}

impl Marks {
    pub fn of(b: &Bodies) -> Marks {
        Marks {
            temp_ends: b.temp_ends.len(),
            ext_links: b.ext_links.len(),
            guards: b.guards.len(),
            tag_runs: b.tag_runs.len(),
            protects: b.protects.len(),
            protect_steps: b.protect_steps.len(),
            view_binds: b.view_binds.len(),
            placed: b.placed.len(),
            bodies: b.bodies.len(),
            locals: b.locals.len(),
            values: b.values.len(),
            scalars: b.scalars.len(),
            args: b.args.len(),
            stmts: b.stmts.len(),
            blocks: b.blocks.len(),
            projections: b.projections.len(),
        }
    }

    fn truncate(self, b: &mut Bodies) {
        b.temp_ends.truncate(self.temp_ends);
        b.ext_links.truncate(self.ext_links);
        b.guards.truncate(self.guards);
        b.tag_runs.truncate(self.tag_runs);
        b.protects.truncate(self.protects);
        b.protect_steps.truncate(self.protect_steps);
        b.view_binds.truncate(self.view_binds);
        b.placed.truncate(self.placed);
        b.bodies.truncate(self.bodies);
        b.locals.truncate(self.locals);
        b.values.truncate(self.values);
        b.scalars.truncate(self.scalars);
        b.args.truncate(self.args);
        b.stmts.truncate(self.stmts);
        b.blocks.truncate(self.blocks);
        b.projections.truncate(self.projections);
    }
}

/// An imported body template: one function body a source core published,
/// decoded into the client's types and definitions. Its arena indices
/// are relative to the body: a value's scalar to `scalars`, an argument
/// list to `args`, a block's statements to `stmts`.
#[derive(Clone, Debug, Default)]
pub struct Template {
    pub def: u32,
    /// Its provider's graph crate and body number: a fault in it is
    /// reported as `crate NAME[DIS] body N site 0`.
    pub origin: (u32, u32),
    pub signature: TyId,
    pub result: TyId,
    pub locals: Vec<Local>,
    pub values: Vec<Value>,
    pub scalars: Vec<Scalar>,
    pub args: Vec<u32>,
    pub stmts: Vec<Stmt>,
    pub blocks: Vec<Block>,
    pub projections: Vec<Projection>,
    /// The statement nodes of its promoted borrows, keyed in the client
    /// by the body's source file.
    pub promoted: Vec<u32>,
    /// Its call sites that may pass a caller location and its checks, by
    /// node.
    pub sites: Vec<Site>,
    /// A closure body's closure in the client (metadata version 26), or
    /// [`crate::names::NONE`].
    pub closure: u32,
    /// Its guards' binding views, which its statements index (version
    /// 27).
    pub view_binds: Vec<ViewBind>,
}

/// An imported template's site that passes a location (a call that may
/// pass a caller's, a check that may fail): its statement node, its path's index in its provider's files
/// section, its 1-based line and column.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Site {
    pub node: u32,
    pub file: u32,
    pub line: u32,
    pub column: u32,
}

/// The first source file number of an imported body: each has its own,
/// which names no client file (its nodes are its provider's).
pub const IMPORTED_FILE: u32 = 1 << 30;

/// The node of an imported body itself, which is no statement's: a node
/// is numbered after its parts.
pub const IMPORTED_NODE: u32 = 0;

impl Bodies {
    /// The bodies later phases plan and lower: those before the
    /// checked-only bodies.
    pub fn planned(&self) -> usize {
        self.checked_only.map_or(self.bodies.len(), |m| m.bodies)
    }

    /// Whether body `at` is listed in the checking views.
    pub fn listed(&self, at: usize) -> bool {
        at < self.planned() || !self.unlisted.contains(&self.bodies[at].source)
    }

    /// Drops the checked-only bodies once the loan check has run.
    pub fn drop_checked_only(&mut self) {
        if let Some(marks) = self.checked_only.take() {
            marks.truncate(self);
            self.unlisted = Vec::new();
        }
    }

    /// The projections a [`StmtKind::Select`] of `proj` with `steps`
    /// steps forms, anchor first, as body-relative indices (`projections`
    /// is the body's first projection).
    pub fn select_chain(&self, projections: usize, proj: u32, steps: u32, out: &mut Vec<u32>) {
        out.clear();
        let mut p = proj;
        for _ in 0..steps {
            out.push(p);
            match self.projections[projections + p as usize].base {
                Place::Projection(q) => p = q,
                _ => break,
            }
        }
        out.reverse();
    }

    /// Whether projection `p` of the body whose locals and projections
    /// start at `locals` and `projections` is a guard view's dereference:
    /// the viewed place, formed with no `project` statement of its own
    /// (the reference reads a view as its local,
    /// `loans/guard-field-pass`), so its consumers form it at each use.
    pub fn is_view_deref(&self, locals: usize, projections: usize, p: u32) -> bool {
        let proj = self.projections[projections + p as usize];
        matches!(
            (proj.kind, proj.base),
            (ProjKind::Deref { .. }, Place::Local(l))
                if self.locals[locals + l as usize].role == Role::View
        )
    }

    /// Appends imported template `t` as a body whose source file is
    /// `file` ([`IMPORTED_FILE`] and up); returns its index.
    pub fn append(&mut self, t: &Template, file: u32) -> usize {
        let at = self.bodies.len();
        let (scalars, args, stmts) = (
            self.scalars.len() as u32,
            self.args.len() as u32,
            self.stmts.len() as u32,
        );
        // A constant's initializer has no signature (version 24).
        let kind = match t.signature {
            crate::names::NONE => BodyKind::Initializer(crate::types::InitKind::Const),
            signature => BodyKind::Function { signature },
        };
        self.bodies.push(BodyRecord {
            kind,
            def: t.def,
            result: t.result,
            source: (file, IMPORTED_NODE),
            locals: self.locals.len() as u32,
            values: self.values.len() as u32,
            stmts,
            blocks: self.blocks.len() as u32,
            projections: self.projections.len() as u32,
            closure: t.closure,
            inline: crate::names::NONE,
        });
        self.locals.extend_from_slice(&t.locals);
        self.values.extend(t.values.iter().map(|&v| Value {
            ty: v.ty,
            rvalue: match v.rvalue {
                Rvalue::Scalar(s) => Rvalue::Scalar(s + scalars),
                Rvalue::Aggregate {
                    variant,
                    args: list,
                } => Rvalue::Aggregate {
                    variant,
                    args: list + args,
                },
                Rvalue::Call {
                    signature,
                    callee,
                    args: list,
                } => Rvalue::Call {
                    signature,
                    callee,
                    args: list + args,
                },
                rvalue => rvalue,
            },
        }));
        self.scalars.extend_from_slice(&t.scalars);
        self.args.extend_from_slice(&t.args);
        let views = self.view_binds.len() as u32;
        self.view_binds.extend_from_slice(&t.view_binds);
        self.stmts.extend(t.stmts.iter().map(|&s| Stmt {
            kind: match s.kind {
                StmtKind::BindView(at) => StmtKind::BindView(at + views),
                StmtKind::GuardSuccess { first, end } => StmtKind::GuardSuccess {
                    first: first + views,
                    end: end + views,
                },
                kind => kind,
            },
            ..s
        }));
        self.blocks.extend(t.blocks.iter().map(|&b| Block {
            first: b.first + stmts,
            end: b.end + stmts,
            ..b
        }));
        self.projections.extend_from_slice(&t.projections);
        at
    }

    /// Whether body `at` reports its loan errors at its root: a free
    /// constant's or static's initializer; an associated constant's or a
    /// closure's are at their sites, and every body's initialization
    /// errors.
    pub fn errors_at_root(&self, k: &crate::names::Crate, at: usize) -> bool {
        let body = &self.bodies[at];
        let Some(def) = k.defs.get(body.def as usize) else {
            return false;
        };
        matches!(body.kind, BodyKind::Initializer(_))
            && body.closure == crate::names::NONE
            && !matches!(
                k.scopes.get(def.scope as usize).map(|s| s.kind),
                Some(crate::names::ScopeKind::Impl | crate::names::ScopeKind::Trait)
            )
    }

    /// The arena range of body `at`'s values ([`Bodies::ranges`]' second).
    pub fn values_of(&self, at: usize) -> std::ops::Range<usize> {
        let end = match self.bodies.get(at + 1) {
            Some(next) => next.values as usize,
            None => self.values.len(),
        };
        self.bodies[at].values as usize..end
    }

    /// The arena ranges of body `at`: locals, values, statements, blocks,
    /// projections.
    pub fn ranges(&self, at: usize) -> [std::ops::Range<usize>; 5] {
        let body = &self.bodies[at];
        let next = self.bodies.get(at + 1);
        let end = |field: fn(&BodyRecord) -> u32, len: usize| {
            next.map_or(len, |next| field(next) as usize)
        };
        [
            body.locals as usize..end(|b| b.locals, self.locals.len()),
            body.values as usize..end(|b| b.values, self.values.len()),
            body.stmts as usize..end(|b| b.stmts, self.stmts.len()),
            body.blocks as usize..end(|b| b.blocks, self.blocks.len()),
            body.projections as usize..end(|b| b.projections, self.projections.len()),
        ]
    }
}

/// The blocks reachable from a procedure's entry blocks `roots` (a body's
/// first block; a generated body's destruction begins at any of its
/// cancellations), in reverse postorder of an iterative depth-first walk
/// that visits a branch's `then` successor first (so an `else` arm
/// precedes its `then` arm, as in rustc's MIR traversal) and a false
/// edge's real successor only. `visited` is left marking the reachable
/// blocks; `stack` is scratch.
pub fn reverse_postorder(
    blocks: &[Block],
    roots: &[u32],
    visited: &mut Vec<bool>,
    stack: &mut Vec<(u32, u8)>,
    order: &mut Vec<u32>,
) {
    walk_postorder(blocks, (false, roots), visited, stack, order);
}

/// The blocks reachable from the entry along real and imaginary edges
/// (an imaginary successor after the real one), in reverse postorder:
/// the order ownership checks replay.
pub fn reverse_postorder_all(
    blocks: &[Block],
    visited: &mut Vec<bool>,
    stack: &mut Vec<(u32, u8)>,
    order: &mut Vec<u32>,
) {
    walk_postorder(blocks, (true, &[0]), visited, stack, order);
}

fn walk_postorder(
    blocks: &[Block],
    (imaginary, roots): (bool, &[u32]),
    visited: &mut Vec<bool>,
    stack: &mut Vec<(u32, u8)>,
    order: &mut Vec<u32>,
) {
    visited.clear();
    visited.resize(blocks.len(), false);
    order.clear();
    stack.clear();
    if blocks.is_empty() {
        return;
    }
    // (The last root's walk ends last, so the first is ordered first.)
    for &root in roots.iter().rev() {
        if std::mem::replace(&mut visited[root as usize], true) {
            continue;
        }
        stack.push((root, 0));
        while let Some(&mut (block, ref mut next)) = stack.last_mut() {
            let succ = match blocks[block as usize].term {
                Term::Jump(target) | Term::FalseEdge { real: target, .. } if *next == 0 => {
                    Some(target)
                }
                Term::FalseEdge {
                    imaginary: target, ..
                } if imaginary && *next == 1 => Some(target),
                // Execution leaves an unwind edge's cleanup chain for the
                // resume block; the chains are lowered after the others.
                Term::Unwind { next: target, .. } | Term::Cleanup { next: target, .. }
                    if *next == 0 =>
                {
                    Some(target)
                }
                Term::Unwind {
                    cleanup, resume, ..
                }
                | Term::Cleanup {
                    cleanup, resume, ..
                } if *next == 1 => Some(if imaginary { cleanup } else { resume }),
                Term::Suspend { next: target, .. } if *next == 0 => Some(target),
                // Only destroying the suspended body runs its cancellation
                // ([`reverse_postorder`]).
                Term::Suspend { cancel, .. }
                    if imaginary && *next == 1 && cancel != crate::names::NONE =>
                {
                    Some(cancel)
                }
                Term::Branch { then, .. } if *next == 0 => Some(then),
                Term::Branch { els, .. } if *next == 1 => Some(els),
                _ => None,
            };
            match succ {
                Some(target) => {
                    *next += 1;
                    if !visited[target as usize] {
                        visited[target as usize] = true;
                        stack.push((target, 0));
                    }
                }
                None => {
                    order.push(block);
                    stack.pop();
                }
            }
        }
    }
    order.reverse();
}

#[cfg(test)]
mod tests {
    use super::{Block, Local, Projection, Stmt, Term, Value};

    #[test]
    fn reverse_postorder_visits_else_before_then() {
        let block = |term| Block {
            first: 0,
            end: 0,
            term,
            source: 0,
        };
        // b0 branches to b1 (then) and b2 (else), both join at b3; b4 is
        // unreachable.
        let blocks = [
            block(Term::Branch {
                cond: 0,
                then: 1,
                els: 2,
            }),
            block(Term::Jump(3)),
            block(Term::Jump(3)),
            block(Term::Return(0)),
            block(Term::Unreachable),
        ];
        let (mut visited, mut stack, mut order) = (Vec::new(), Vec::new(), Vec::new());
        super::reverse_postorder(&blocks, &[0], &mut visited, &mut stack, &mut order);
        assert_eq!(order, [0, 2, 1, 3]);
        assert_eq!(visited, [true, true, true, true, false]);
        // A generated body is entered again at its suspended blocks.
        super::reverse_postorder(&blocks, &[0, 4], &mut visited, &mut stack, &mut order);
        assert_eq!(order.len(), 5);
        assert!(visited.iter().all(|&v| v));
    }

    #[test]
    fn records_are_compact() {
        assert_eq!(std::mem::size_of::<Local>(), 28);
        assert_eq!(std::mem::size_of::<Value>(), 20);
        assert_eq!(std::mem::size_of::<Stmt>(), 20);
        assert_eq!(std::mem::size_of::<Block>(), 28);
        assert_eq!(std::mem::size_of::<Projection>(), 24);
    }
}
