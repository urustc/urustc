//! Types and inference.
//!
//! The phase consumes expansion's expanded, resolved crate and publishes
//! canonical types and body facts. It parses nothing: declarations are
//! found through their resolved definitions and syntax nodes, literals are
//! literal decoding's decoded values, and names are name resolution
//! references.
//!
//! 1. Signatures, in definition order: function signatures and items,
//!    alias targets (on first use, with cycle detection), constant and
//!    static types ([`elab`]).
//! 2. Bodies, in definition order: function bodies and constant/static
//!    initializers ([`body`]). Each body has its own inference storage
//!    ([`infer`]); its facts are resolved to canonical types when it
//!    completes, so only canonical facts outlive a body.
//! 3. [`text`] renders the typed records.
//!
//! Node facts are dense per file (one type slot per syntax node) with the
//! uncommon facts (bindings, control targets, scalars, operations and
//! adjustments) in one sparse list keyed by node.

pub mod adt;
mod aggcallable;
mod aggr;
mod annotnorm;
mod annotproof;
mod anon;
pub mod argtarget;
pub mod asm;
mod assoc;
pub mod assoc_view;
mod assocconst;
mod assocpath;
pub mod assocrows;
mod assume;
pub mod asyncclosure;
pub mod asyncfn;
mod autoproof;
mod autotraits;
mod body;
mod boundinput;
mod builtinwf;
mod callable;
pub mod callee;
mod calleeplace;
pub mod callobj;
mod callsource;
mod callsugar;
mod callvalue;
mod callview;
mod callwf;
pub mod capture;
pub mod closure;
mod closurekinds;
mod cmptraits;
mod coerceunsized;
mod coercion;
pub mod compactlayout;
mod conform;
mod constcall;
mod constdestroy;
pub(crate) mod constdrop;
mod constfn;
mod constframe;
pub(crate) mod constintrinsic;
mod constlayout;
mod constmatch;
mod constmem;
mod constpat;
mod constraints;
mod consttemplate;
mod consttype;
mod constuse;
mod constval;
pub mod constview;
mod contracts;
mod control;
pub mod conv;
mod copycond;
pub mod coverage;
mod cstr;
mod ctoritem;
mod decided;
mod declbindings;
mod declpreds;
mod declproof;
mod declregions;
mod declwf;
pub mod destructure;
pub mod discr;
mod dispatch;
mod envbounds;
mod evalproof;
mod family;
mod familycond;
mod familydiffers;
mod familyuse;
mod familywf;
mod features;
mod fieldnorm;
mod gatreq;
mod generalize;
pub mod generated;
mod generic_view;
mod indexsource;
mod lanelimits;
mod leftover;
mod littype;
mod maydrop;
pub mod niche;
mod nodrop;
mod rangesource;
mod receiver;
mod rpitit;
mod selkeys;
mod semgeneral;
mod settled;
mod sizecheck;
mod storage;
mod subjectproof;
mod tailpremise;
mod tails;
mod tait;
mod targetfeatures;
pub mod typeid;
mod valuewf;
pub use cstr::check_late;
mod cmplib;
mod drop_params;
pub mod drops;
mod elab;
mod eqconflict;
mod eqproof;
mod eqshape;
mod expected;
pub mod facts;
pub mod finals;
pub mod foreign;
pub mod generics;
mod headerpreds;
mod headers;
mod hiddenneeds;
mod implied;
mod implselect;
mod importclosure;
pub mod imported;
mod importlate;
mod importresults;
mod importtraits;
mod infer;
mod inherent;
mod inherentpath;
mod inlinebody;
pub mod inlineconst;
pub mod instances;
mod intrinsics;
mod itembounds;
mod itemview;
mod knownpick;
pub mod layout;
mod negevidence;
pub use cmplib::CmpBody;
mod clonelib;
mod derefsource;
mod forsource;
mod fulfill;
mod itertraits;
pub mod length;
pub mod library;
mod libtraits;
mod method;
mod objbounds;
pub mod objcoerce;
pub mod object;
pub mod objpending;
mod offsetof;
mod opaqueproof;
mod opcall;
mod opengoal;
mod openpick;
mod openself;
mod pathlifetimes;
mod pattern;
mod pattern_text;
mod patterntype;
mod pointee;
mod pointerproof;
mod prepass;
mod projnorm;
mod proofrows;
mod provided;
mod provisional;
pub mod ptrcast;
pub mod quantified;
mod quantwf;
pub mod rangeindex;
mod rawaddr;
mod rawcoerce;
mod readiness;
mod refcast;
mod refusal;
pub mod regionfold;
mod regionnorm;
mod regionrows;
pub mod repr;
pub mod select;
mod sliceiters;
mod sourcedrops;
mod specialize;
mod structural;
pub use inherent::{PRIMITIVE_OWNERS, primitive_owner};
pub use method::declares_receiver;
pub mod opaque;
mod opaquecall;
mod overlap;
mod paramenv;
mod semantic;
pub(crate) use semantic::Arg as ParamArg;
mod semantic_decls;
mod semantic_text;
mod shape;
mod sharedproof;
mod sigprobe;
mod simdabi;
mod siteproof;
mod solve;
mod storagefields;
mod text;
mod traitalias;
mod traitimpls;
pub mod traits;
pub mod tryop;
pub mod ty;
pub mod unimplemented;
mod unsize;
mod unstable;
mod unvalidated;
mod useneeds;
mod usesig;
mod valuepath;
pub mod variance;
mod viewcall;
mod views;
pub mod witness;
mod writeback;
mod writtennode;
mod writtenuse;

use std::cell::RefCell;
use std::rc::Rc;

use crate::configuration::Platform;
use crate::expand::Expanded;
use crate::literal::FloatTy;
use crate::names::{Crate, DefKind, FxMap, NONE, Ns, Target, node_key};
use crate::syntax::{BinOp, Kind, ListId, NodeId};
use features::Feature;

pub use annotnorm::{AnnotationNorm, NeedRegion};
pub use anon::AnonBody;
pub use assoc::LIFETIME as ASSOCIATED_LIFETIME;
pub use constcall::{const_destruct_params, pred_constness};
pub use constdestroy::Destruct;
pub use constfn::{check_const_fns, const_fn_or_assoc_const, is_const_fn};
pub use declbindings::{dedup_from, holds_reference as binding_holds_reference};
pub use declregions::{
    ALIAS_EQUATIONS, ARGUMENT_LIFETIME, CLOSED_DISPATCH, NEED_ALIAS, NEED_AUTO, NEED_CLOSED,
    NEED_DISPATCH, NEED_IMPL, NEED_PLAIN, NEED_PREMISE, NEED_QUANTIFIED, NEED_USE, NEED_WRITTEN,
    RNode,
};
pub use features::runs_destructors;
pub use method::NO_METHOD;

pub use fieldnorm::FieldNorm;
pub use infer::binders_differ;
pub use pattern_text::write_patterns;
pub use refcast::cast_operand;
pub use semantic_text::{SemanticLevel, write_semantics};
pub(crate) use specialize::is_default;
pub use text::{op_name, write_layouts, write_region, write_region_mapped, write_view};
use ty::{Region, TyId, Types};
pub use useneeds::{
    ObjectNeeds, STEP_AWAIT, STEP_COERCE, STEP_RESIDUAL, UseCallables, UseSig, fresh_statics,
    inferred_args, infers_path_args, step_key, writes_argument,
};

/// Object types' published bounds, each in an environment form or not.
pub type ObjectRefs = FxMap<(TyId, bool), std::rc::Rc<[traits::TraitRef]>>;

/// Auto trait proofs' frontiers: the component goals and their nesting.
pub type AutoFrontiers = FxMap<(u32, TyId), (Box<[TyId]>, u32)>;

/// An aggregate's use: file, node, aggregate and arguments.
pub(crate) type DeferredNominal = (u32, NodeId, u32, Vec<TyId>);

/// A bound's trait, file and node.
pub type ParamBound = (u32, u32, u32);

/// A method's span, and its clause's bound: trait, file and node.
pub type MethodBound = (u32, u32, u32, u32, u32);

/// Whether type `ty` names type parameter `term`.
pub fn names_param(types: &ty::Types, ty: ty::TyId, term: ty::TyId) -> bool {
    match types.kind(term) {
        ty::TyKind::Param { index, .. } => adt::mentions_param(types, ty, index),
        _ => false,
    }
}

/// A type error: `ERROR: file FILE: OFFSET: MESSAGE` at a unit offset,
/// mapped to its physical location when reported.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeError {
    pub file: u32,
    pub offset: u32,
    pub message: &'static str,
}

impl TypeError {
    #[cold]
    #[inline(never)]
    pub fn new(file: u32, offset: u32, message: &'static str) -> TypeError {
        TypeError {
            file,
            offset,
            message,
        }
    }
}

pub type TResult<V> = Result<V, TypeError>;

/// The quiet `f32` NaN's bits, spelled as a literal (the pinned
/// backend's `-O1` miscompiles `f32::NAN.to_bits()`).
pub const F32_QUIET_NAN: u32 = 0x7fc0_0000;
pub const INCOMPATIBLE: &str = "incompatible types";
pub const SHARED_TO_MUTABLE: &str = "cannot coerce a shared reference to a mutable reference";
pub const ANNOTATIONS_NEEDED: &str = "type annotations needed";
pub const UNSUPPORTED: &str = "construct is outside the type profile";

/// A materialized scalar literal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scalar {
    Integer(Bits),
    Float(FloatTy, Bits),
    Bool(bool),
    Char(char),
}

/// A 128-bit scalar payload at 4-byte alignment, so a sparse fact entry is
/// 32 bytes rather than the 48 a `u128` field's alignment forces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bits([u32; 4]);

impl Bits {
    pub fn new(value: u128) -> Bits {
        Bits([0, 1, 2, 3].map(|word| (value >> (32 * word)) as u32))
    }

    pub fn get(self) -> u128 {
        self.0
            .iter()
            .rev()
            .fold(0, |value, &word| (value << 32) | u128::from(word))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CastKind {
    IntegerToInteger,
    IntegerToFloat,
    FloatToInteger,
    FloatToFloat,
    BoolToInteger,
    CharToInteger,
    U8ToChar,
    FunctionPointer,
    /// An eligible field-less enum's discriminant.
    EnumToInteger,
    /// A reference, raw pointer or function as a raw pointer with the
    /// same metadata: the same address, or the same wide pointer (the
    /// pointer casts).
    PointerToPointer,
    /// A reference as a reference: the operand's coercion, which type
    /// checking selected and recorded as the operand's adjustments (the
    /// reference unsizing casts).
    Coercion,
    /// A wide raw pointer as a thin one: its address.
    PointerToThin,
    /// A thin raw pointer or function as an integer.
    PointerToInteger,
    /// An integer as a thin raw pointer.
    IntegerToPointer,
    /// A struct value as another application of the struct whose changed
    /// argument unsizes ([`AdjustKind::Unsize`]): rebuilt field by
    /// field, the changed pointer's metadata added.
    Unsize,
    /// A `bool` as `bool` or a `char` as `char`: rustc's trivial coercion
    /// cast, the operand's own value (`casts/bool-char-identity`; the
    /// reference prints `Identity`, and an integer or float keeps its
    /// numeric kind); or an array as its own type, its operand's coercion.
    Identity,
}

impl CastKind {
    pub fn name(self) -> &'static str {
        match self {
            CastKind::IntegerToInteger => "IntegerToInteger",
            CastKind::IntegerToFloat => "IntegerToFloat",
            CastKind::FloatToInteger => "FloatToInteger",
            CastKind::FloatToFloat => "FloatToFloat",
            CastKind::BoolToInteger => "BoolToInteger",
            CastKind::CharToInteger => "CharToInteger",
            CastKind::U8ToChar => "U8ToChar",
            CastKind::FunctionPointer => "FunctionPointer",
            CastKind::EnumToInteger => "EnumToInteger",
            CastKind::PointerToPointer => "PointerToPointer",
            CastKind::Coercion => "Coercion",
            CastKind::PointerToThin => "PointerToThin",
            CastKind::PointerToInteger => "PointerToInteger",
            CastKind::IntegerToPointer => "IntegerToPointer",
            CastKind::Unsize => "Unsize",
            CastKind::Identity => "Identity",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdjustKind {
    Never,
    FunctionPointer,
    Reborrow,
    /// The destination type of a value whose equality with it depends on
    /// pending region obligations.
    Equality,
    /// A reference as a raw pointer to its referent, or a mutable raw
    /// pointer as a const one: the same address (the safe pointer
    /// coercions).
    RawPointer,
    /// A struct value as another application of the struct whose one
    /// changed argument unsizes: rebuilt field by field
    /// ([`coerceunsized`]).
    Unsize,
}

impl AdjustKind {
    pub fn name(self) -> &'static str {
        match self {
            AdjustKind::Never => "never",
            AdjustKind::FunctionPointer => "function-pointer",
            AdjustKind::Reborrow => "reborrow",
            AdjustKind::Equality => "equality",
            AdjustKind::RawPointer => "raw-pointer",
            AdjustKind::Unsize => "unsize",
        }
    }
}

/// A sparse node fact. The derived order is the record order of facts
/// on one node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fact {
    Binding(u32),
    /// The control target node, in the same file.
    Control(u32),
    Scalar(Scalar),
    Unary {
        negate: bool,
        operand: TyId,
        literal: bool,
    },
    Binary {
        op: BinOp,
        left: TyId,
        right: TyId,
    },
    Cast {
        kind: CastKind,
        source: TyId,
        target: TyId,
    },
    Call {
        signature: TyId,
    },
    Assign {
        def: u32,
        /// The underlying operator, or `None` for `=`.
        op: Option<BinOp>,
        left: TyId,
        right: TyId,
    },
    Adjust {
        kind: AdjustKind,
        target: TyId,
    },
    /// The reborrow of a reference coercion; `unsize` when it unsizes an
    /// array referent to a slice. `derefs` counts the dereferences of
    /// the source reference: one, or more for a deref coercion (rustc's
    /// autoderef in `coerce_borrowed_pointer`: `&&&str` as `&&str`
    /// borrows `**source`).
    Reborrow {
        borrow: TyId,
        unsize: bool,
        derefs: u8,
    },
    /// The field a field expression or initializer selects: an aggregate
    /// field index ([`adt::Adts::fields`]) or a tuple element.
    Field(u32),
    /// The variant a struct expression constructs.
    Aggregate(u32),
    /// The type a struct update gives a field that it takes from its base
    /// and whose declared type names a parameter, in field order.
    Inherited {
        field: u32,
        ty: TyId,
    },
    /// The references a field or index expression dereferences
    /// automatically before selecting.
    AutoDeref(u32),
    /// A tuple expression whose expectation was an unresolved variable
    /// before the pending goals progressed, or an array expression whose
    /// expectation they left open: the aggregate meets its target as a
    /// whole (`impl-lifetimes/tuple-rhs`), each element taking only the
    /// reborrow type checking recorded for it (rustc's `check_expr_tuple`
    /// and `check_expr_array` without element expectations coerce none).
    Uncoerced,
    /// An argument whose expected input was a shared reference to a type
    /// still open when it coerced (`W(V(&n))` for `W<A>(V<&A>)`): it
    /// reborrows into that input, where one of a known type moves.
    OpenReferent,
    /// A zero-length repeat whose element type was still open (an
    /// unresolved numeric variable: `[&x; 0]` for `let x = 0`) when it was
    /// typed: the reference interns the repeat's type again once known,
    /// with one more fresh copy of the element's regions
    /// ([`crate::regions`]' `repeat`; `loans/storage-ends-...-010`).
    OpenElement,
    /// A tuple element typed without an expected type: it generalizes
    /// where it meets the tuple, its references by type checking's
    /// `equality` adjustment, an aggregate's region arguments by the
    /// region check's.
    FreeElement,
    /// A value path whose type arguments named regions when it was formed,
    /// before inference: written (`W::<&'static str>::new`), an alias's
    /// (`P::S` for `type P = O<&'static str>`) or `Self`'s. The region check
    /// keeps their `'static` ones ([`infers_path_args`]).
    WrittenArgs(u32),
    /// A method call's selected callee (a function item) and receiver
    /// adjustment: dereferences, then no borrow (0), a shared (1) or
    /// mutable (2) borrow, and an array-to-slice unsizing.
    Method {
        callee: TyId,
        derefs: u8,
        borrow: u8,
        unsize: bool,
    },
    /// The `from_residual` call of a `?` operator's `Break` path
    /// ([`tryop`]): its callee (a function item) and signature; the `?`
    /// node's `Method` and `Call` facts are its `branch` call.
    Residual {
        callee: TyId,
        signature: TyId,
    },
    /// The `Future::poll` call of an `.await` ([`generated`]): its
    /// callee (a function item) and signature; the node's `Method` and
    /// `Call` facts are its `into_future` call.
    Poll {
        callee: TyId,
        signature: TyId,
    },
    /// A call of a value whose type parameter a callable bound of the
    /// body's function makes callable (closure typing's `Fn` family):
    /// the callee expression, dereferenced `derefs` times (a reference
    /// callee is dereferenced once, rustc's skipped first autoderef
    /// step), is borrowed shared (`Fn`, 1) or mutably (`FnMut`, 2), or
    /// moved (`FnOnce`, 0) as the call's callee value of type
    /// `receiver`, and the call's signature is the bound's.
    Callable {
        borrow: u8,
        derefs: u8,
        receiver: TyId,
    },
    /// The async callable member ([`asyncclosure`]) a [`Fact::Callable`]
    /// call is of: its item and signature, whose second input is the tuple
    /// of the call's arguments.
    AsyncCall {
        callee: TyId,
        signature: TyId,
    },
    /// A step of a `builtin # offset_of` path ([`offsetof`]): the
    /// `offset_of` language intrinsic's instance over the step's
    /// container (a function item) and the field's variant and ordinal
    /// there; a node's steps, in path order, are summed.
    OffsetStep {
        callee: TyId,
        variant: u32,
        field: u32,
    },
    /// An overloaded autoderef step of a method call's receiver
    /// ([`derefsource`]): `Deref::deref(&place)`
    /// (`DerefMut::deref_mut(&mut place)`) of the place `derefs` more
    /// references below the receiver or the previous step's referent, its
    /// callee (a function item) and signature. A call's steps are in
    /// order; its `Method` fact's dereferences start at the last step's
    /// referent.
    DerefStep {
        callee: TyId,
        signature: TyId,
        derefs: u8,
    },
    /// An overloaded autoderef step of a reference coercion
    /// ([`derefsource`]; rustc's `coerce_borrowed_pointer`): the `deref`
    /// (`deref_mut`) call of the place `derefs` dereferences of the source
    /// reference or the previous step's result reach. A node's steps are
    /// in order; its `Reborrow` fact's dereferences start at the last
    /// step's result.
    CoerceStep {
        callee: TyId,
        signature: TyId,
        derefs: u8,
    },
    /// An inline assembly block ([`asm`]): its [`Typed::asms`] record
    /// and the signature its inputs and outputs form (`unsafe
    /// fn(inputs) -> (outputs)`), which body IR calls.
    Asm {
        signature: TyId,
        record: u32,
    },
}

impl Fact {
    /// The position of the fact among the records of its node.
    pub fn rank(&self) -> u8 {
        match self {
            Fact::Binding(_) => 0,
            Fact::Control(_) => 1,
            Fact::Scalar(_) => 2,
            Fact::Unary { .. }
            | Fact::Binary { .. }
            | Fact::Cast { .. }
            | Fact::Call { .. }
            | Fact::Assign { .. }
            | Fact::Field(_)
            | Fact::Aggregate(_)
            | Fact::Inherited { .. }
            | Fact::Uncoerced
            | Fact::OpenReferent
            | Fact::OpenElement
            | Fact::FreeElement
            | Fact::WrittenArgs(_)
            | Fact::Method { .. }
            | Fact::Residual { .. }
            | Fact::Poll { .. }
            | Fact::Callable { .. }
            | Fact::AsyncCall { .. }
            | Fact::OffsetStep { .. }
            | Fact::Asm { .. }
            | Fact::DerefStep { .. } => 3,
            Fact::Adjust { .. } => 4,
            Fact::CoerceStep { .. } | Fact::Reborrow { .. } => 5,
            Fact::AutoDeref(_) => 6,
        }
    }
}

/// The lifetime parameters and outlives predicates of a generic item:
/// ranges of [`Typed::lifetimes`] and [`Typed::predicates`].
#[derive(Clone, Copy, Debug, Default)]
pub struct Generics {
    pub lifetimes: (u32, u32),
    /// How many of a member function's lifetimes are its impl's or
    /// trait's. They come first.
    pub outer: u32,
    pub predicates: (u32, u32),
    /// An aggregate's parameter variances: a range of
    /// [`Typed::variances`].
    pub variances: (u32, u32),
    /// The type and const parameters: a range of [`Typed::params`].
    pub params: (u32, u32),
}

/// One lifetime parameter in index order: a function's signature
/// binder indices (first appearance, elided inputs included), then its
/// lifetimes no signature type names in declaration order; an
/// aggregate's or alias's in declaration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LifetimeParam {
    /// The definition, or [`NONE`] for an elided input lifetime.
    pub def: u32,
    /// Early bound: named by a bound or where-clause, or by the output
    /// but by no input. Aggregate and alias parameters are early.
    pub early: bool,
}

/// An outlives predicate written on an item: `subject: bound`. Its
/// regions are the item's parameters as `bound(0, INDEX)` outside any
/// function pointer, or `'static`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Predicate {
    pub subject: Subject,
    pub bound: Region,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subject {
    Region(Region),
    Type(TyId),
}

/// A checked function body.
#[derive(Clone, Copy, Debug)]
pub struct FnRecord {
    pub def: u32,
    pub source: (u32, u32),
    pub signature: TyId,
    /// The signature the body sees: `signature` normalized, what
    /// lowering and region checking type its parameters with.
    pub body_signature: TyId,
    pub body: (u32, u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InitKind {
    Const,
    Static,
    StaticMut,
}

impl InitKind {
    pub fn name(self) -> &'static str {
        match self {
            InitKind::Const => "const",
            InitKind::Static => "static",
            InitKind::StaticMut => "static-mut",
        }
    }
}

/// A checked constant or static initializer.
#[derive(Clone, Copy, Debug)]
pub struct InitRecord {
    pub kind: InitKind,
    pub def: u32,
    pub ty: TyId,
    /// `ty` normalized: the type the item's storage and value have.
    pub storage: TyId,
    pub source: (u32, u32),
    pub value: (u32, u32),
}

/// A pending region obligation of a body.
#[derive(Clone, Copy, Debug)]
pub enum RegionRecord {
    Var {
        id: u32,
        body: (u32, u32),
        source: (u32, u32),
        origin: &'static str,
    },
    Coercion {
        body: (u32, u32),
        source: (u32, u32),
        actual: TyId,
        expected: TyId,
        kind: &'static str,
    },
    /// Two pattern regions that must be equal (a shared or-binding).
    Equal {
        body: (u32, u32),
        left: u32,
        right: u32,
    },
    /// A type that must outlive a region (an item use's outlives
    /// predicate).
    TypeOutlives {
        body: (u32, u32),
        source: (u32, u32),
        ty: TyId,
        shorter: u32,
    },
    /// A region that must outlive another (a selected impl's lifetime
    /// outlives predicate).
    RegionOutlives {
        body: (u32, u32),
        source: (u32, u32),
        longer: u32,
        shorter: u32,
    },
}

impl RegionRecord {
    /// The record group: variables, then equalities, then coercions,
    /// then region and type outlives predicates
    /// (`specialization/explicit-type-bound`).
    pub fn rank(&self) -> u8 {
        match self {
            RegionRecord::Var { .. } => 0,
            RegionRecord::Equal { .. } => 1,
            RegionRecord::Coercion { .. } => 2,
            RegionRecord::RegionOutlives { .. } => 3,
            RegionRecord::TypeOutlives { .. } => 4,
        }
    }

    /// Whether the record is a method receiver's coercion, which the
    /// semantic view lists first among its body's coercions.
    pub fn receiver(&self) -> bool {
        matches!(self, RegionRecord::Coercion { kind, .. } if kind.starts_with("receiver:"))
    }

    /// The record's printed kind, without the receiver tag.
    pub fn strip_receiver(&mut self) {
        if let RegionRecord::Coercion { kind, .. } = self
            && let Some(rest) = kind.strip_prefix("receiver:")
        {
            *kind = rest;
        }
    }
}

impl Typed {
    /// The region records grouped crate-wide by kind, each group in body
    /// order (fixture `references/accept-reborrow`).
    pub fn region_records(&self) -> impl Iterator<Item = &RegionRecord> {
        (0..5).flat_map(move |rank| self.regions.iter().filter(move |r| r.rank() == rank))
    }
}

/// The typed facts of a crate.
pub struct Typed {
    pub types: Types,
    /// The crate's inline assembly blocks ([`Fact::Asm`]), and each
    /// block's record by node key.
    pub asms: Vec<asm::AsmRecord>,
    pub asm_of: FxMap<u64, u32>,
    /// The crate's closures.
    pub closures: closure::Closures,
    /// The published library operator traits, by trait definition: the
    /// primitives' implementations are rules
    /// ([`libtraits::primitive_op_output`]).
    pub library_traits: FxMap<u32, crate::names::library::LibTrait>,
    /// The library iteration impls' methods: the blanket
    /// `IntoIterator::into_iter` and `&mut I`'s `Iterator::next`, or
    /// [`NONE`].
    pub iter_methods: [u32; 2],
    /// The `Self` definition of the first stated `impl Iterator for
    /// Range<int>` (`Self`, `Item`, `next` each, in
    /// [`crate::names::library::RANGE_INTS`] order), or [`NONE`].
    pub range_impls: u32,
    /// The slice iterator impls' methods (in
    /// [`crate::names::library::Library::slice_impls`] order:
    /// `into_iter` for `&[T]` and `&[T; N]`, `Iter::next`, `iter`, then
    /// `IterMut`'s four), or [`NONE`].
    pub slice_methods: [u32; 8],
    /// `impl<'a, T> Clone for slice::Iter<'a, T>`'s `clone`, then
    /// `Clone::clone` itself, whose instance for a `Copy` type is a
    /// library procedure, each [`NONE`] until typed.
    pub clone_methods: [u32; 2],
    /// The type ids layout's erased aggregate instances took, which the
    /// semantic view does not print.
    pub layout_only: std::ops::Range<u32>,
    /// The types the semantic view's typing first interned for itself: a
    /// method pick's probe steps and adjusted receiver (`&'static S`) and
    /// a call's expectation under the universal aliases. A generic
    /// instance's typing does not repeat them
    /// ([`crate::lower::canonical`]).
    pub view_only: Vec<std::ops::Range<u32>>,
    /// Where the semantic view prints the lazily stated slice `len`.
    pub library_types: library::LibraryTypes,
    /// The semantic view's environment-form types of quantified
    /// predicates that name their own lifetimes, each with the canonical
    /// type it prints as ([`quantified`]).
    pub quantified_alias: FxMap<TyId, TyId>,
    /// Per object principal trait, its supertrait closure
    /// ([`Cx::object_closure`]).
    pub object_closures: FxMap<u32, std::rc::Rc<objcoerce::ObjectClosure>>,
    /// Per object type (and environment form), its published bounds
    /// ([`Typed::object_refs_in`]), valid for the type table's rollback
    /// generation `.1`: each use reads them instead of instantiating the
    /// principal's closure again.
    pub object_refs: (ObjectRefs, u32),
    /// The trait methods an object's vtable omits: those `where Self:
    /// Sized` opts out of dispatch (lowering).
    pub object_optouts: FxMap<u32, ()>,
    /// A source core's traits' dyn compatibility verdicts (for its
    /// metadata): the violating item and the violation's code, or `None`.
    pub dyn_verdicts: FxMap<u32, Option<(u32, u8)>>,
    /// The semantic view's canonical quantified predicates by source: the
    /// subject and bound their `quantifier` rows list.
    pub quantified_canon: FxMap<u64, (TyId, semantic::Bound)>,
    /// The semantic view's quantified assumptions as bodies instantiate
    /// their lifetimes (environment form), with their binder counts.
    pub quantified_instances: Vec<(u32, TyId, semantic::Bound)>,
    /// The instances of trait impls' quantified supertraits, listed after
    /// the bodies' ([`Cx::impl_super_instances`]).
    pub super_instances: Vec<(u32, TyId, semantic::Bound)>,
    /// The semantic view's hidden quantified predicates `(owner, listed
    /// before, predicate)`: unlisted, each still numbers its quantifier
    /// in elaboration order (`result-header-result`).
    pub hidden_quantified: Vec<(u32, u32, semantic::Pred)>,
    /// The semantic views' table extent before their impl method
    /// contracts ([`Typed::release_contracts`]).
    contract_mark: Option<ty::Mark>,
    /// `(definition, type)` for every typed definition.
    pub def_types: Vec<(u32, TyId)>,
    /// Each definition's type: [`NONE`] until elaborated, [`ALIAS_OPEN`]
    /// while an alias target is being elaborated.
    pub def_ty: Vec<TyId>,
    /// The imported declarations' decoding state.
    pub(crate) decoding: Box<imported::Decoding>,
    /// The crate being typed and its views, for the importing contexts
    /// ([`Typed::with_host`]); none for a placeholder.
    origin: Option<Origin>,
    /// The idle importing contexts.
    hosts: Vec<Box<Cx<'static>>>,
    /// Whether the aggregate records under construction sit in
    /// [`Typed::adts`]: lent ([`Cx::with_records`]) or released
    /// ([`witness::release`]).
    lent: bool,
    /// Trait objects awaiting their dyn compatibility check.
    pub(crate) objects: object::Objects,
    /// The inherent impls whose members value paths name.
    pub inherent: inherent::InherentImpls,
    /// Each type or const parameter definition's term.
    pub param_terms: FxMap<u32, TyId>,
    /// Each imported function's decoded body template, by definition:
    /// its index in [`Typed::imported_templates`] (the constant
    /// machine's imported `const fn` calls, [`consttemplate`]).
    pub template_of: FxMap<u32, u32>,
    /// The normal forms of closed signatures that write projections
    /// ([`Typed::settle_signatures`]).
    settled_signatures: FxMap<TyId, TyId>,
    /// The `--emit-types` view's `Self` rows ([`itemview`]).
    pub self_rows: Vec<(u32, TyId)>,
    /// The `--emit-types` view's destructor rows ([`itemview`]).
    pub destructor_rows: Vec<itemview::DestructorRow>,
    pub functions: Vec<FnRecord>,
    pub initializers: Vec<InitRecord>,
    /// The anonymous constants typed as bodies of their own (const
    /// arguments, array lengths and repeat counts), `(file, node, type)`
    /// in typing order; the loan check checks them
    /// ([`Typed::anon_bodies`]).
    pub anon_typed: Vec<(u32, u32, TyId)>,
    /// The type table's length as each such body's typing ended, by
    /// `(file, node)`: its constant uses' argument lists precede the
    /// types interned later ([`crate::constants::argids`]).
    pub anon_marks: FxMap<(u32, u32), u32>,
    /// The imported `static mut` declarations the crate names and the
    /// foreign ones, sorted: mutable statics without a local
    /// initializer.
    pub imported_mut_statics: Vec<u32>,
    /// The body templates of the source-core functions the crate calls,
    /// which instance discovery instantiates.
    pub imported_templates: Vec<crate::bodies::Template>,
    /// The crate's `#[rustc_promotable]` `const fn`s; an imported one's
    /// flag is its metadata's ([`Typed::is_promotable`]).
    pub promotable: FxMap<u32, ()>,
    /// Per free or inherent constant, whether its value is qualified
    /// `NeedsDrop` (rustc's `mir_const_qualif`: [`constdrop`]); a use
    /// of another constant has its type's need.
    pub const_drops: FxMap<u32, bool>,
    /// The crate's caller tracking.
    pub callers: Callers,
    /// Each sourced function's target features ([`targetfeatures`]),
    /// which metadata publishes.
    pub fn_features: FxMap<u32, crate::isa::features::FnFeatures>,
    /// Each crate's feature requests, the root's first ([`unstable`]).
    pub requests: features::Requests,
    /// The naked functions (`#[unsafe(naked)]`): a body of one
    /// `naked_asm!` block, lowered as an assembly function.
    pub naked: FxMap<u32, ()>,
    /// The bodies' unsafety diagnostics, which the body lints report.
    pub unsafety: foreign::UnsafeReport,
    /// A source core's input error after the loan checks (an inexact
    /// `BikeshedGuaranteedNoDrop` or the async drop helper's sized
    /// parameter).
    pub late_input: Option<&'static str>,
    /// Core's `#[lang = "drop_glue"]` function, the crate's or its source
    /// core's (`ptr::drop_in_place` calls it), else [`NONE`]: a call destroys
    /// its referent ([`crate::monomorphization::Mono::drop_glue`]).
    pub drop_glue: u32,
    /// The source runtime's panic functions an unwinding session's failed
    /// checks and cleanup handlers call, the crate's or its source
    /// core's, in [`crate::lower::RUNTIME_PANICS`] order; [`NONE`] where
    /// absent.
    pub runtime_panics: Vec<u32>,
    /// A source core's identity word in type identities
    /// ([`typeid::Scope`]); zero in any other crate.
    pub identity_word: u32,
    /// The declarations that a providing crate's clients know it by.
    pub declarations: Option<std::sync::Arc<crate::metadata::numbers::Declarations>>,
    /// The libraries that shared instances were looked up in, and the lookups
    /// ([`crate::metadata::asked`]).
    pub asked: (Vec<u32>, Vec<crate::metadata::asked::Walk>),
    /// The `?` protocol of a crate whose bodies use the operator
    /// ([`tryop`]).
    pub try_protocol: Option<tryop::TryProtocol>,
    /// The declarations the crate's generated bodies use
    /// ([`generated`]).
    pub suspension: generated::Suspension,
    /// The regions generated bodies give their resumers that uses'
    /// lifetime requirements name ([`generated::VALUE_REGION`]), and
    /// whether a normalization marks them.
    pub value_regions: generated::ValueRegions,
    pub(crate) marks_values: bool,
    /// The callable bounds assumed by the body whose uses' selections are
    /// replayed ([`useneeds`]), which give a parameter's signature.
    pub(crate) use_callables: Vec<callable::Callable>,
    /// The `async fn`s with a body ([`asyncfn`]).
    pub async_fns: FxMap<u32, asyncfn::AsyncFn>,
    /// The type of each variadic definition's tail in its body
    /// ([`foreign`]).
    pub va_lists: FxMap<u32, TyId>,
    /// Core's asynchronous destruction, if declared.
    pub async_drop: Option<asyncfn::AsyncDrop>,
    /// Per typed use of a generic associated constant (its path node's
    /// key), the constant and its complete arguments.
    pub const_uses: FxMap<u64, (u32, ty::List)>,
    /// The semantic view's lifetime arguments (raw regions) of an
    /// associated constant use with lifetimes, by the same key.
    pub const_regions: FxMap<u64, ty::List>,
    /// The const arguments whose lifetimes the reference proves in a
    /// body of their own: mono numbers them as ordinary bodies.
    pub lifetime_anons: u32,
    pub regions: Vec<RegionRecord>,
    /// The semantic view's retained proofs in insertion order.
    pub proofs: Vec<proofrows::Proof>,
    /// Per file, the type of each syntax node or [`NONE`].
    pub node_types: Vec<Vec<TyId>>,
    /// Sparse node facts keyed by `node_key(file, node)`.
    pub facts: Vec<(u64, Fact)>,
    /// Expansion's resolved references: `(file, node, namespace)` to
    /// the definition, for the body phases that follow.
    pub refs: FxMap<u64, u32>,
    /// The struct and enum declarations.
    pub adts: adt::Adts,
    /// The struct and enum declarations under construction: typing's
    /// own, which [`Typed::adts`] receives once typing ends
    /// ([`witness::release`]; [`Cx::with_records`] lends them before).
    pub records: adt::Adts,
    /// Every canonical type's layout.
    pub layouts: layout::Layouts,
    /// The selected patterns, matches and their coverage.
    pub patterns: select::Patterns,
    /// The lifetime generics of each function, aggregate and alias with
    /// lifetime parameters or predicates, by definition.
    pub generics: FxMap<u32, Generics>,
    /// The functions whose own early lifetimes are not declared in index
    /// order, with the indices in declaration order
    /// ([`Typed::own_early`]).
    pub early_order: FxMap<u32, Vec<u32>>,
    pub lifetimes: Vec<LifetimeParam>,
    pub predicates: Vec<Predicate>,
    pub variances: Vec<variance::Variance>,
    /// Per aggregate with type or const parameters, their variances in
    /// argument order (a const parameter's bivariant): a range of
    /// [`Typed::variances`] (relates type arguments by them).
    pub type_variances: FxMap<u32, (u32, u32)>,
    /// The type and const parameters of every item, by item in
    /// definition order.
    pub params: Vec<generics::ParamDecl>,
    /// Per parameter, its elaborated default template or [`NONE`].
    pub param_defaults: Vec<TyId>,
    /// The parameter owners and generic aggregate identities the type
    /// records print.
    pub param_names: ty::ParamNames,
    /// The source traits and trait impls.
    pub traits: traits::Traits,
    /// Each impl's callable bounds by its `Self` definition: its
    /// selection binds the output parameters they fix.
    pub impl_callables: FxMap<u32, Vec<callable::Callable>>,
    /// Each function's own callable bounds: the region phase relates a
    /// use's callable subject to their signatures.
    pub fn_callables: FxMap<u32, Vec<callable::Callable>>,
    /// Each inherent impl member whose impl has callable bounds, to that
    /// impl's `Self` definition (a use of the member proves them).
    pub callable_members: FxMap<u32, u32>,
    /// The opaque result declarations.
    pub opaques: opaque::Opaques,
    /// An opaque-holding type to its reveal ([`Typed::reveal`]).
    pub revealed: FxMap<TyId, TyId>,
    /// The item bounds of the projections no scope assumes any of.
    item_bounds: itembounds::ItemBounds,
    /// The semantic view's inventories and selections.
    pub semantic: semantic::Semantic,
    /// The trait view's result contracts and retained normalizations.
    pub assoc: assoc_view::AssocView,
    /// The values of the integer constant items named as a division's
    /// operand or as an index, by definition (the promotion test,
    /// rustc's `try_eval_scalar_int` of a constant operand).
    pub operand_ints: FxMap<u32, i128>,
    /// The typed inline constants by file and node, with their parents
    /// and statuses ([`inlineconst`]).
    pub inline_sites: Vec<inlineconst::InlineSite>,
    /// Each inline constant's resolved expected type, by node key: its
    /// type in the constants view (`inline/direct-reference`).
    pub inline_types: FxMap<u64, TyId>,
    /// Per function, the lifetime requirements between its own lifetime
    /// parameters (and `'static`) its body's annotation types carry
    /// through trait selection, `(long, short, written)`, a long side a
    /// region or a type without other regions (an impl's `T: 'a`), at
    /// the aggregate or projection written that requires it itself, else
    /// [`NONE`]; the region check requires them of the body.
    pub body_needs: FxMap<u32, Vec<(RNode, ty::Region, u32)>>,
    /// Per function body, the outlives bounds its trait assumptions imply
    /// of their subjects (`T: A` with `trait A: 'static` gives `T:
    /// 'static`, closed under supertraits; [`Cx::implied_outlives`]), and
    /// what its signature's types imply of a projection that an impl or an
    /// equality decides ([`Cx::normal_implied_bounds`]). The
    /// region check assumes them; absent when none (and in the semantic
    /// views, which check no regions).
    pub implied_outlives: FxMap<u32, Vec<Predicate>>,
    /// The outlives predicates of the crate's trait and impl headers, for
    /// its metadata ([`Cx::record_header_outlives`]).
    pub header_outlives: FxMap<u32, Vec<Predicate>>,
    /// Each trait's `on_unimplemented` attributes, for its metadata: the
    /// internal form or the stable one, and its options' text.
    pub directives: FxMap<u32, Vec<(bool, String)>>,
    /// Per body use (a path or method call, by `node_key`), what the
    /// proofs of its trait predicates require of its regions
    /// ([`useneeds`]), `(long, short, kind)`; the region check requires
    /// them at the body. `kind` marks an impl header's lifetime alias
    /// equation ([`declregions::ALIAS_EQUATIONS`]) or a closed dispatch
    /// condition ([`declregions::CLOSED_DISPATCH`]).
    pub use_needs: FxMap<u64, Vec<(RNode, RNode, u8)>>,
    /// Per unsizing to an object (by its coercion's `node_key`, lowir
    /// only), what the object's traits require of the source's and the
    /// object's regions ([`useneeds`]).
    pub object_needs: FxMap<u64, ObjectNeeds>,
    /// Per place a body copies the value of (its `node_key`, lowir only),
    /// what the value's `Copy` requires of its regions, where an impl has
    /// conditions on them ([`copycond`]); the region check requires them
    /// at the read.
    pub copy_needs: FxMap<u64, std::rc::Rc<ObjectNeeds>>,
    /// Per `let` (its pattern's `node_key`) or generic function path,
    /// the pairs the quantified predicates of the aggregates its local
    /// type (its type arguments) names require of their own
    /// (placeholder) regions, each with its site ([`useneeds`]); the
    /// region check requires them at the site before the initializer
    /// (the call's arguments).
    pub local_needs: FxMap<u64, Vec<(u32, RNode, RNode)>>,
    /// Per opaque declaration, what its unquantified trait bounds'
    /// proofs on its hidden type require of that type's regions
    /// ([`hiddenneeds`]): the slot count (its hidden type's, then those of
    /// each of its [`Typed::nested_opaques`]), then the pairs; the region
    /// check requires them in the defining body.
    pub hidden_needs: FxMap<u32, (u32, Vec<(RNode, RNode)>)>,
    /// Per call use whose callee's signature names projections (by
    /// `node_key` of its path or method call), that signature instantiated
    /// and normalized keeping regions ([`useneeds`]): its inputs, result
    /// and unsafety, its regions the use's slots (`1 + i` item region `i`,
    /// then `count` slots of its type arguments' regions in the region
    /// check's fold order) or the caller's lifetimes (`bound(0, j)`).
    pub use_sigs: FxMap<u64, UseSig>,
    /// Per use of an item with callable bounds whose signatures name
    /// projections, those signatures so normalized, each with the bound's
    /// position (the item's own, then its impl's) and all of one use's
    /// slots ([`UseCallables`]).
    pub use_callable_sigs: FxMap<u64, UseCallables>,
    /// Per aggregate use whose fields' declared types hold projections
    /// (by `node_key` of a struct expression, field expression or
    /// destructuring pattern, lowir only), its instance's index in
    /// [`Typed::field_norm_sets`] ([`fieldnorm`]): the region check
    /// reads its fields there through their normal forms.
    pub field_norms: FxMap<u64, u32>,
    /// The normalized projection fields of aggregate instances, slots as
    /// [`Typed::use_sigs`]'.
    pub field_norm_sets: Vec<FieldNorm>,
    /// Per item use, the offsets among its function's predicates of the
    /// outlives predicates type checking normalized at the use, their
    /// needs among [`Typed::use_needs`] ([`useneeds`]): the region
    /// check leaves them.
    pub use_outlives: FxMap<u64, Vec<u32>>,
    /// The call arguments (by `node_key`) that decided an open type
    /// parameter, and what they gave it ([`argtarget`]): only a failed
    /// region check reads them.
    pub openings: Vec<(u64, argtarget::Opening)>,
    /// Per `let` annotation whose lowering met projections (by
    /// `node_key` of its type node, lowir only), its written type
    /// normalized keeping regions and what its selections require of
    /// them ([`annotnorm`]): the region check reads it for the
    /// annotation.
    pub annotation_norms: FxMap<u64, AnnotationNorm>,
    /// Per inherent impl member, its impl's `Self` template over the
    /// member's parameters (the impl's come first): implied well formed
    /// in the member's body.
    pub inherent_headers: FxMap<u32, TyId>,
    /// Per inherent impl member, its impl's definition (metadata).
    pub inherent_impls: FxMap<u32, u32>,
    /// Per trait member path `Trait::<A>::f` (node key), its trait
    /// segment, whose written arguments the region check keeps.
    pub trait_segments: FxMap<u64, u32>,
    /// Each aggregate's `#[diagnostic::on_move]` directive, when the
    /// crate requests `diagnostic_on_move` (the ownership checks render
    /// a moved local's read with it).
    pub on_move: FxMap<u32, crate::lints::unimplemented::Directive>,
    /// The plain types view's library callable trait rows
    /// ([`Cx::declare_callable_view`]) and, by the signature of a
    /// callable object, its arguments tuple and output, which it prints
    /// as the reference's `Output` binding (an early view's copy of the
    /// object under other regions too).
    pub callable_rows: Vec<(u32, TyId)>,
    pub callable_objects: FxMap<TyId, (TyId, TyId)>,
    /// Visible inhabitedness of physically uninhabited types, keyed by the
    /// observing module: each type's fact is computed once per module, so
    /// shared uninhabited field types stay linear.
    inhabited_memo: RefCell<FxMap<(u32, TyId), bool>>,
    /// Set when a normalization stopped at the projection depth limit or
    /// its work budget (a cyclic or ever-growing associated type
    /// definition, rustc's E0275 overflow).
    pub(crate) normalize_overflow: bool,
    /// Set while [`Typed::equality_may_hold`] normalizes a where-clause
    /// equality's projection: nested selections skip the probe.
    equality_probe: bool,
    /// While `Some`, the trait impls canonical normalization selects
    /// (early header readiness).
    pub(crate) selections: Option<Vec<u32>>,
    /// The semantic view is printed: region-keeping definitions intern
    /// their impl values under fresh regions first
    /// ([`Typed::region_definition`]).
    pub(crate) semantic_values: bool,
    /// The constants view's values, collected when that view is
    /// printed.
    pub constants: Option<Box<constview::ConstData>>,
    /// While `Some`, the region equations the region-keeping definitions
    /// select ([`Typed::region_definition`]): a header region the goal
    /// fills with another (`impl A<'static>` for `A<'a>`), or one impl
    /// lifetime two goal regions bind (annotation normal forms,
    /// [`annotnorm`]).
    pub(crate) region_eqs: Option<Vec<(ty::Region, ty::Region)>>,
    /// While [`Typed::region_eqs`] collects, the impls those definitions
    /// select, with their lifetimes (`None` where the header names none)
    /// and types bound by the goal.
    pub(crate) region_impls: Vec<(u32, Vec<Option<ty::Region>>, Vec<ty::TyId>)>,
    /// While `Some`, a signature's fresh regions used so far: a selected
    /// impl's value takes the next ones ([`sigprobe`]).
    pub(crate) fresh_base: Option<u32>,
    /// While a signature probe normalizes, its node's regions and their
    /// placeholders: a family definition's own lifetimes open with the
    /// node's ([`Typed::fresh_value`]).
    pub(crate) fresh_family: Vec<(ty::Region, ty::Region)>,
    /// The function whose bounds lower ([`Cx::alias_family_equality`];
    /// [`crate::names::NONE`] otherwise).
    pub(crate) bound_owner: u32,
    /// While set, selected impl values intern no fresh instance (a
    /// signature's probes interned them, [`sigprobe`]).
    pub(crate) fresh_quiet: bool,
    /// While set (a declaration probe's query, [`sigprobe`]), a goal
    /// naming type parameters opens every candidate header of its head
    /// before matching ([`Typed::open_header`], projection).
    pub(crate) open_candidates: bool,
    /// While set (a type alias's declaration probe), the goal's type
    /// parameters have no assumptions: an impl whose where-clause names
    /// them is not selected ([`Typed::where_closed`], projection).
    pub(crate) unassumed: bool,
    /// While set (a normalization of a proof recording lifetime needs,
    /// [`Cx::normalize_keeping`]), a kept equality a closure's output
    /// fixes takes the closure's signature, its regions free
    /// ([`Typed::closure_regions`]).
    pub(crate) closure_outputs: bool,
    /// While set (monomorphization, and a body's goal proved again once
    /// its closures are settled, [`Cx::holds_settled`]), a closure's
    /// output is its signature's, regions erased
    /// ([`callsource::closure_output`]): a callable member's own signature
    /// names it.
    pub(crate) concrete_outputs: bool,
    /// The semantic view's built-in Copy/Clone bounds of item type
    /// parameters, by parameter definition, as they are declared (the
    /// checker's [`adt::Adts::param_bounds`] join [`Typed::adts`] only
    /// after checking).
    pub(crate) param_caps: FxMap<u32, u8>,
    /// While `Some` (a type alias's declaration probe, its impls ready
    /// with their definitions deferred), the `(impl, definition)` pairs a
    /// selection found unelaborated; the probe elaborates them and
    /// normalizes again ([`sigprobe`], projection).
    pub(crate) wanted: Option<Vec<(u32, u32)>>,
    /// While `Some` (with [`Typed::wanted`]), the traits of the
    /// where-clauses [`Typed::where_may_hold`] consulted: the probe
    /// readies those not ready and normalizes again (`impl<X: B> A for
    /// X` selects for `<u8 as A>::Out` once `impl B for u8`, even a
    /// later one, is ready).
    pub(crate) wanted_traits: Option<Vec<u32>>,
    /// The impls of a trait for a `Self` head (and its blanket impls)
    /// whose header names a lifetime, the ones
    /// [`Typed::open_candidates`] opens, by `(trait, head)`, with the
    /// impl count they were listed at ([`Typed::region_headers`]).
    pub(crate) region_heads: FxMap<(u32, u64), (usize, Vec<u32>)>,
    /// The headers [`Typed::open_header`] interned, by `(impl, first
    /// fresh region)`, with the rollback generation they were interned at:
    /// opening one again interns nothing new.
    pub(crate) opened_headers: FxMap<(u32, u32), u32>,
}

/// The functions that track their callers and the type of the locations
/// they take.
pub struct Callers {
    /// The `#[track_caller]` functions, the impl members of a tracked
    /// trait member (rustc's inherited `TRACK_CALLER`) and the imported
    /// ones their metadata flags. A call of one passes its caller
    /// location.
    pub tracked: FxMap<u32, ()>,
    /// The `panic_location` language struct's type, once the crate
    /// tracks callers; else [`NONE`].
    pub location: TyId,
}

impl Default for Callers {
    fn default() -> Callers {
        Callers {
            tracked: FxMap::default(),
            location: NONE,
        }
    }
}

impl Typed {
    /// Settles the functions tracking their callers: the crate's
    /// `#[track_caller]` functions `attributed` join the imported ones,
    /// then each local impl member of a tracked trait member; `location`
    /// is the `panic_location` language struct, whose type locations
    /// take (a `caller_location` call in an untracked body needs it
    /// too).
    pub fn settle_tracked(
        &mut self,
        k: &Crate,
        attributed: &FxMap<u32, ()>,
        location: Option<u32>,
    ) {
        self.callers
            .tracked
            .extend(attributed.iter().map(|(&def, &())| (def, ())));
        let imported = |def: u32| {
            matches!(
                k.imported.decl(def),
                Some((_, crate::metadata::Decl::Function { tracked: true, .. }))
            )
        };
        let mut inherited = Vec::new();
        for imp in &self.traits.impls {
            for &(member, own) in &imp.members {
                // An imported impl's members carry their own flags.
                if own == NONE || k.imported.contains(own) {
                    continue;
                }
                if self.callers.tracked.contains_key(&member)
                    || k.imported.contains(member) && imported(member)
                {
                    inherited.push(own);
                }
            }
        }
        self.callers
            .tracked
            .extend(inherited.into_iter().map(|def| (def, ())));
        // Only a declared struct has a layout.
        if let Some(def) = location.filter(|def| self.adts.of_def.contains_key(def)) {
            self.state_location(def);
        }
    }

    /// States that locations are values of declared struct `def`.
    fn state_location(&mut self, def: u32) {
        self.callers.location = self.types.intern(ty::TyKind::Adt {
            def,
            args: ty::List::EMPTY,
            targs: ty::List::EMPTY,
        });
    }

    /// Whether function `def` is a `#[rustc_promotable]` `const fn`:
    /// the crate's own or an imported one's metadata flag.
    pub fn is_promotable(&self, k: &Crate, def: u32) -> bool {
        self.promotable.contains_key(&def)
            || matches!(
                k.imported.decl(def),
                Some((
                    _,
                    crate::metadata::Decl::Function {
                        promotable: true,
                        ..
                    }
                ))
            )
    }

    /// Whether `def` is an associated constant: a trait's, a trait
    /// impl's or an inherent impl's.
    pub fn is_assoc_const(&self, k: &Crate, def: u32) -> bool {
        k.defs
            .get(def as usize)
            .is_some_and(|d| d.kind == crate::names::DefKind::Const)
            && (self.traits.member_of.contains_key(&def)
                || self.traits.impl_member.contains_key(&def)
                || self.inherent_headers.contains_key(&def))
    }

    /// The constants whose (normalized) type is a function pointer.
    pub fn function_constants(&self) -> crate::names::FxMap<u32, ()> {
        self.initializers
            .iter()
            .filter(|i| matches!(self.types.kind(i.storage), ty::TyKind::Function { .. }))
            .map(|i| (i.def, ()))
            .collect()
    }

    /// Whether static `def` is a `static mut` (its initializer record's
    /// kind; the records are in definition order).
    pub fn is_static_mut(&self, def: u32) -> bool {
        self.initializers
            .binary_search_by_key(&def, |i| i.def)
            .is_ok_and(|at| self.initializers[at].kind == InitKind::StaticMut)
            || self.imported_mut_statics.binary_search(&def).is_ok()
    }

    /// Whether a borrow of static `def` is one of the running thread's own
    /// storage, which may end once the borrowing body has: a
    /// `#[thread_local]` static. A `static mut` or a foreign one is reached
    /// through a raw pointer, whose borrows nothing bounds.
    pub fn is_threads_own(&self, k: &Crate, def: u32) -> bool {
        k.is_thread_local(def)
            && !self.is_static_mut(def)
            && !k.foreign.contains_key(&def)
            && !k.imported.foreign_static(def)
    }

    /// The definition a path node names in the value namespace.
    pub fn value_ref(&self, file: u32, node: NodeId) -> Option<u32> {
        self.refs
            .get(&ref_key(file, node.index(), Ns::Value))
            .copied()
    }

    /// The function a dot call at `node` selected: a trait's member for
    /// a trait method, not its impl's override.
    pub fn method_callee(&self, file: u32, node: NodeId) -> Option<u32> {
        let key = node_key(file, node.index());
        let lo = self.facts.partition_point(|&(k, _)| k < key);
        self.facts[lo..]
            .iter()
            .take_while(|&&(k, _)| k == key)
            .find_map(|&(_, fact)| match fact {
                Fact::Method { callee, .. } => match self.types.kind(callee) {
                    ty::TyKind::FnItem { def, .. } => Some(def),
                    _ => None,
                },
                _ => None,
            })
    }

    /// The definition a node references in `ns`.
    pub fn ref_of(&self, file: u32, node: NodeId, ns: Ns) -> Option<u32> {
        self.refs.get(&ref_key(file, node.index(), ns)).copied()
    }

    /// The lifetime parameters and predicates of `def`; empty when it
    /// has neither.
    pub fn generics_of(&self, def: u32) -> (&[LifetimeParam], &[Predicate]) {
        let g = self.generics.get(&def).copied().unwrap_or_default();
        (
            &self.lifetimes[g.lifetimes.0 as usize..g.lifetimes.1 as usize],
            &self.predicates[g.predicates.0 as usize..g.predicates.1 as usize],
        )
    }

    /// The type and const parameters of `def` in declaration order.
    pub fn params_of(&self, def: u32) -> &[generics::ParamDecl] {
        let g = self.generics.get(&def).copied().unwrap_or_default();
        &self.params[g.params.0 as usize..g.params.1 as usize]
    }

    /// An aggregate's parameter variances in index order.
    pub fn variances_of(&self, def: u32) -> &[variance::Variance] {
        let g = self.generics.get(&def).copied().unwrap_or_default();
        &self.variances[g.variances.0 as usize..g.variances.1 as usize]
    }

    /// An aggregate's type and const parameter variances in argument
    /// order (empty when it has none).
    pub fn type_variances_of(&self, def: u32) -> &[variance::Variance] {
        match self.type_variances.get(&def) {
            Some(&(a, b)) => &self.variances[a as usize..b as usize],
            None => &[],
        }
    }

    /// Whether some value of `ty` is visible as inhabited from `module`:
    /// a private field's uninhabitedness is invisible outside its module.
    pub fn inhabited_from(&self, k: &Crate, module: u32, ty: TyId) -> bool {
        // Visibility only hides uninhabitedness.
        if self.layouts.get(ty).is_inhabited() {
            return true;
        }
        if let Some(&known) = self.inhabited_memo.borrow().get(&(module, ty)) {
            return known;
        }
        let inhabited = self.visible_inhabited(k, module, ty);
        self.inhabited_memo
            .borrow_mut()
            .insert((module, ty), inhabited);
        inhabited
    }

    /// [`Self::inhabited_from`] for a physically uninhabited `ty`.
    fn visible_inhabited(&self, k: &Crate, module: u32, ty: TyId) -> bool {
        let adts = &self.adts;
        match self.types.kind(ty) {
            ty::TyKind::Never => false,
            ty::TyKind::Tuple(list) => self
                .types
                .list(list)
                .iter()
                .all(|&elem| self.inhabited_from(k, module, elem)),
            ty::TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => (len_lo == 0 && len_hi == 0) || self.inhabited_from(k, module, elem),
            ty::TyKind::Adt { .. } => {
                let Some(adt) = adts.of_ty(&self.types, ty) else {
                    return true;
                };
                let a = &adts.adts[adt as usize];
                a.may_grow(k, module)
                    || (a.first..a.first + a.count).any(|v| {
                        adts.variant_fields(v).iter().all(|f| {
                            (!a.is_enum && !k.accessible(f.access, module))
                                || self.inhabited_from(k, module, f.ty)
                        })
                    })
            }
            _ => true,
        }
    }

    /// Forgets the semantic views' impl method contracts and the types
    /// they interned (once checked, before the view prints).
    pub fn release_contracts(&mut self) {
        if let Some(mark) = self.contract_mark.take() {
            self.types.rollback(mark);
            self.traits.contracts.clear();
        }
    }

    /// Drops the per-node facts once their last consumer is done.
    pub fn release_node_facts(&mut self) {
        self.node_types = Vec::new();
        self.facts = Vec::new();
        self.refs = FxMap::default();
    }
}

/// An aggregate use `(declaration, file, nodes, aggregate, arguments)` of a
/// declaration ([`Cx::deferred_uses`]): an argument without a size is
/// reported at the first node, one that is not `Copy` or `Clone` at the
/// second.
type DeferredUse = (u32, u32, (NodeId, NodeId), u32, Vec<TyId>);

/// A union field `(union, file, node, type)` whose `Copy` its union's
/// environment may give ([`Cx::deferred_unions`]).
type DeferredUnion = (u32, u32, NodeId, TyId);

/// The crate-wide checking context.
pub(crate) struct Cx<'a> {
    pub k: &'a Crate,
    /// Expansion's expansion facts: the macro allowances of generated
    /// syntax.
    expansion: &'a crate::expand::State,
    pub out: Typed,
    /// Where [`Cx::facts_at`] last found a node's facts.
    fact_hint: std::cell::Cell<usize>,
    /// `(file, node, namespace)` to the referenced definition.
    refs: FxMap<u64, u32>,
    /// The definition whose source is `(file, node)`.
    pub def_at: FxMap<u64, u32>,
    /// Each crate's requested features ([`features`]).
    features: features::Features,
    /// The guest items' stability policies read so far ([`unstable`]).
    policies: FxMap<u32, Rc<crate::sysroot::stability::Policies>>,
    /// Whether each asked local function is `#[rustc_comptime]`.
    comptime: FxMap<u32, bool>,
    /// The crate's own `range_inclusive_new`, once looked up
    /// ([`rangesource`]).
    range_new: Option<Option<u32>>,
    /// The crate's `?` protocol, once looked up ([`tryop`]).
    try_known: Option<Option<tryop::TryProtocol>>,
    suspension_known: Option<generated::Suspension>,
    /// The crate's `for` protocol, once looked up ([`forsource`]).
    iter_known: Option<Option<forsource::IterProtocol>>,
    /// The `offset_of` language intrinsic, once looked up ([`offsetof`]).
    offset_known: Option<Option<u32>>,
    /// The specialization order's pending work ([`specialize::Pending`]).
    spec: specialize::Pending,
    /// The const parameter type checks awaiting every trait use: each
    /// parameter's definition, file, node and type.
    const_param_checks: Vec<(u32, u32, NodeId, TyId)>,
    /// The member functions a `no_core` crate's language items declared
    /// before the signature loop ([`Cx::declare_lang_members`],
    /// [`Cx::complete_copied_clone`]).
    lang_declared: FxMap<u32, ()>,
    /// The frontier of each `(auto trait, type)` structural proof: the
    /// component goals it selected an implementation or assumption for,
    /// none when the components alone prove it, and the nesting its
    /// non-global components reach. With no projection normalized, the
    /// type meets the trait wherever its frontier does.
    pub auto_frontiers: AutoFrontiers,
    /// Auto trait leakage through opaque types.
    pub(super) leaks: autotraits::Leaks,
    /// The sweeps for the storage of the applications named, in a view
    /// that lists it ([`storagefields`]).
    application_sweep: Option<storagefields::Sweep>,
    /// The applications whose fields' values it listed.
    valued_storage: crate::names::FxSet<ty::TyId>,
    /// Obligations waiting on closure environments.
    pub(super) closure_owed: capture::Owed,
    /// Closed projected where-clause subjects `(file, bound, subject,
    /// bits)` judged once impls are indexed (`concrete-header`).
    deferred_wheres: Vec<(u32, NodeId, TyId, u8)>,
    /// A `no_core` crate's impl headers' aggregate uses failing built-in
    /// Copy or Clone `(file, node, aggregate, arguments)`, judged once
    /// every source `Copy` and `Clone` impl gave its bits (alloc's
    /// `ExtractIf<'_, K, V, R, F>` defaults `A: Clone` to `Global`,
    /// whose derived impl follows); `None` after.
    pub(super) deferred_nominals: Option<Vec<DeferredNominal>>,
    /// Declarations' aggregate uses failing built-in Copy or Clone where
    /// it or its owner has a where-clause on a composite subject, or an
    /// argument names a projection, which may also fail to be Sized until
    /// then: judged once those clauses are assumptions and the impls are
    /// indexed ([`Cx::judge_deferred_uses`]); `None` after.
    pub(super) deferred_uses: Option<Vec<DeferredUse>>,
    /// Union fields not known to be free of destruction, judged with
    /// those, and the crate's NoDrop declarations that decide them.
    deferred_unions: (Vec<DeferredUnion>, nodrop::SourceNoDrop),
    /// While a body's annotation or written arguments are checked, the
    /// built-in Copy and Clone failures of their aggregate uses (the
    /// use's type node, or `NONE`, and the message), which the body
    /// reports late ([`builtinwf`]); `None` elsewhere.
    pub(super) body_builtins: Option<Vec<(u32, &'static str)>>,
    /// The functions with a closure whose written types hold aggregates
    /// that require something of the body's lifetimes: a function's use
    /// under such a type requires it ([`Cx::argument_needs`]).
    pub(super) closure_bounds: FxMap<u32, ()>,
    /// Struct instances' completed last fields ([`tails`]).
    tail_memo: tails::TailMemo,
    /// With that feature, the module of each type-namespace use of an
    /// aggregate by node key (a qualified `<S>::A`'s privacy).
    type_modules: FxMap<u64, u32>,
    pub next_region: u32,
    /// The semantic view's annotation pass regions ([`prepass`]).
    annotation_regions: prepass::AnnotationRegions,
    /// The associated type declarations whose bounds' equalities were
    /// interned ([`Cx::member_equalities`]).
    member_equalities_done: FxMap<u32, ()>,
    assoc_lookups: assocpath::AssocLookups,
    /// Each body owner's count of written assumptions (and their
    /// supertraits) leading its environment ([`Body::env`]).
    pub env_direct: FxMap<u32, usize>,
    /// Whether each ADT a receiver step met is a receiver struct (`pin`,
    /// alloc's `Box`, `Rc`, `Arc`; [`Body::pinned_referents`]).
    pub pin_memo: FxMap<u32, bool>,
    pub aliases: elab::Aliases,
    /// `node_key(file, item)` to the attributed node wrapping an aggregate
    /// item, for its representation and derive hints.
    pub wrappers: FxMap<u64, NodeId>,
    /// `(type, module)` to whether the type names a definition that is
    /// private from the module.
    privacy: FxMap<u64, bool>,
    /// The selected ranges with constant endpoints, in selection order.
    pub pattern_ranges: Vec<constpat::DeferredRange>,
    /// The product, reference and text constant patterns, in selection
    /// order.
    pub pattern_consts: Vec<constpat::DeferredConst>,
    /// The constant items named as division operands or indices, whose
    /// integer values [`Typed::operand_ints`] keeps.
    pub operand_consts: Vec<u32>,
    /// The inline constants typed after their holder diverged, by node
    /// key ([`inlineconst`]).
    pub inline_dead: FxMap<u64, ()>,
    /// Body roots (`node_key(file, root)`) that typed at least one inline
    /// constant (`const { .. }`), so [`Cx::inline_sites`] walks only those.
    pub inline_roots: FxMap<u64, ()>,
    /// Each borrow that may address packed storage, checked against
    /// packed alignment after layout.
    pub place_borrows: Vec<layout::PlaceBorrow>,
    /// Each declared aggregate's variant field lists, elaborated after
    /// the other item types.
    pub pending_fields: FxMap<u32, (u32, Vec<ListId>)>,
    /// The C-ABI functions, which do not coerce to function pointers.
    pub c_abi: FxMap<u32, ()>,
    /// The unsafe operations found while typing.
    pub unsafety: foreign::Unsafety,
    /// Reports a use of a possibly deprecated declaration as typing
    /// reaches it, each node once ([`Cx::deprecated_use`]).
    pub(crate) deprecated: Option<(&'a mut DeprecatedUses<'a>, FxMap<u64, ()>)>,
    /// The language `Drop` impls.
    pub drops: drops::DropImpls,
    /// The evaluated const argument expressions.
    pub anon: anon::AnonState,
    /// The associated constants' resolved uses and instances.
    pub(super) consts: assocconst::ConstEnv,
    /// Trait impls made ready for early evaluations.
    pub(super) ready: readiness::Readiness,
    /// Incremental per-trait/head impl index for const-eval before
    /// `ready.indexed` seals [`traits::Traits`].
    early_const_impls: RefCell<consttype::EarlyConstImpls>,
    /// Each trait's member-use goals ([`Cx::member_trait_preds`]).
    pub(super) member_preds: FxMap<u32, Option<std::rc::Rc<[traits::TraitRef]>>>,
    /// Per-owner cached assumptions and supertrait-closure scratch ([`paramenv::EnvCache`]).
    env_cache: paramenv::EnvCache,
    /// Each trait's where-clauses on its associated types, for the
    /// semantic view's elaboration.
    pub(super) assoc_wheres: implied::AssocWheres,
    /// Aggregate uses `(file, node, aggregate, arguments)` in field
    /// types, checked against the aggregates' bounds once derives are
    /// known.
    pub field_uses: Vec<(u32, u32, u32, elab::NominalUse)>,
    /// Field types whose sizes are checked with the field uses, once
    /// every aggregate's fields are elaborated.
    field_sizes: Vec<sizecheck::FieldSize>,
    /// Function signatures whose types' sizes are checked after the
    /// fields' ([`Cx::check_signature_sizes`]).
    signature_sizes: Vec<sizecheck::SignatureSizes>,
    /// Those of both that a clause or bound of their declaration may still
    /// size ([`Cx::judge_late_sizes`]).
    late_sizes: Vec<sizecheck::LateSize>,
    /// Definitions of associated types, after their impls, with a lifetime
    /// that only the impl's predicates may constrain
    /// ([`Cx::check_definition_lifetimes`]).
    open_definitions: Vec<(u32, u32)>,
    /// Field uses waiting for their aggregate's late where-clauses (the
    /// semantic view, [`Cx::check_field_uses`]).
    pub late_field_uses: FxMap<u32, Vec<(u32, u32, u32, elab::NominalUse)>>,
    /// Nominal uses waiting for user-trait predicates.
    pub proofs: declproof::DeclProofs,
    /// Whether the semantic view is emitted (its type table interns
    /// trait selection's signature views).
    pub semantics: bool,
    /// Whether an impl's `Self::Member` lowers to its projection in every
    /// view ([`Cx::keeps_own_projections`]).
    pub(super) own_projections: bool,
    /// The typed receivers naming projections that differ from `Self` as
    /// written: the parameter, the method, the receiver's referent and
    /// the impl's `Self` ([`Cx::check_late_receivers`]).
    pub(super) late_receivers: Vec<(NodeId, u32, TyId, TyId)>,
    /// Whether that view is the constants view, which runs every check
    /// LowIR runs: its constant uses record their region needs.
    pub constants_view: bool,
    /// Whether the plain types view is emitted: a closure's signature
    /// interns before it, a closure call borrows its callee with an
    /// `expression-borrow` region, and the closures' call signatures
    /// follow every listed type ([`ty::Types::listed`]).
    pub types_view: bool,
    /// Whether the patterns view is emitted, which lists the types a
    /// literal's inference completes after the known ones.
    pub patterns_view: bool,
    /// The compound assignment traits a typed builtin assignment by
    /// reference has demanded so far (`x += &y`): their methods then
    /// exist for a failed method lookup's message.
    pub(super) assign_typed: u16,
    /// The aggregates whose struct expressions have projected fields
    /// ([`Cx::keeps_projected_fields`], the semantic view), known once the
    /// declarations are formed.
    pub projected_fields: Option<FxMap<u32, ()>>,
    /// Per aggregate, whether its storage names a projection
    /// ([`body::Body::storage_projected`], memoized).
    pub storage_projected: FxMap<u32, bool>,
    /// How each aggregate's fields place the type of its struct literals
    /// ([`body::Body::projected_literal`], memoized).
    projected_literals: FxMap<u32, Option<storagefields::LiteralListing>>,
    /// Whether a field type of an aggregate names a projection
    /// ([`storagefields`], memoized).
    names_projection: FxMap<u32, bool>,
    /// Whether an aggregate's own fields are declared with a projection
    /// ([`body::Body::stores_projection`], memoized).
    pub fields_projected: FxMap<u32, bool>,
    /// The constant and static value types laid out
    /// ([`Body::value_layouts`]).
    pub laid_out: FxMap<TyId, ()>,
    /// The source traits visible from each scope, once asked.
    pub scope_traits: solve::ScopeTraits,
    /// Each impl's whole-graph crate, once asked ([`NONE`] before):
    /// which bodies see it ([`body::Body::goal_candidates`]).
    pub impl_crates: Vec<u32>,
    /// The `_` imports of each scope, once asked.
    pub underscore_traits: Option<FxMap<u32, Vec<u32>>>,
    /// Each trait's and impl's member frame, by `Self` definition.
    pub impl_frames: FxMap<u32, drops::ImplFrame>,
    /// The semantic view's next region of each typed body, by its root's
    /// key (a constant use's evaluation continues its numbering).
    pub body_regions: FxMap<u64, u32>,
    /// The semantic view's evaluation proofs made so far.
    pub eval_proofs: evalproof::EvalProofs,
    /// The semantic view's universal aliases of the body of each
    /// associated constant use that has them, by its key.
    pub use_aliases: FxMap<u64, Vec<ty::Region>>,
    /// The names of the value members the crate's traits declare, once
    /// asked.
    pub trait_value_names: Option<FxMap<u32, ()>>,
    /// The functions whose trait predicates precede their signatures, and
    /// the aggregates and impls an early evaluation needed the predicates
    /// of ([`Cx::early_adt_bounds`]).
    pub early_bounds: FxMap<u32, ()>,
    /// The aggregates whose predicates an early evaluation recorded
    /// ([`Cx::early_adt_bounds`]), in order: the semantic view's
    /// declaration dry run undoes those it caused.
    pub early_adts: Vec<u32>,
    /// While the semantic view's declaration dry run
    /// ([`Cx::declaration_wf`]) is active: its types may be rolled back,
    /// so an early evaluation there checks no trait
    /// ([`Cx::early_trait_preds`]).
    pub declaration_dry: bool,
    /// The semantic view's contract instantiations per trait
    /// ([`contracts::ContractMemo`]).
    pub contract_memo: contracts::ContractMemo,
    /// The functions whose signature's normalization was probed as it
    /// lowered ([`sigprobe`], semantic view).
    pub probed: FxMap<u32, ()>,
    /// The normalization environment a signature's probes computed: its
    /// written bounds' equalities before a function with lifetimes
    /// records them ([`sigprobe`]).
    pub probe_envs: FxMap<u32, Vec<traits::TraitRef>>,
    /// The function whose signature result is lowering, or `NONE`: the
    /// owner of the opaque types it declares ([`opaque`]).
    pub opaque_owner: u32,
    /// The defining functions of type-alias `impl Trait`s ([`tait`]).
    pub taits: tait::Taits,
    /// The member segment of the associated type path being lowered
    /// (`Out<'a, u8>` of `T::Out<'a, u8>`): the first projection it
    /// builds takes its family arguments from it ([`family`]).
    pub member_args: Option<NodeId>,
    /// The families whose parameters are declared ([`family`]: a trait's
    /// after every trait's parameters, an impl's after every header).
    pub family_params: FxMap<u32, ()>,
    /// Each declared family's parent parameter count.
    pub family_parents: FxMap<u32, u32>,
    /// While the semantic view lowers the item signatures: the impl
    /// family definitions whose contracts lower after them (`Some`), as
    /// the reference interns their types ([`family`]).
    pub deferred_contracts: Option<Vec<u32>>,
    /// The lifetimes of the `for<..>` binder whose predicates are being
    /// lowered ([`quantified`]).
    pub quantifier: Option<Vec<u32>>,
    /// The output elision an opaque result's bound constraints lower
    /// under ([`elab::Lower::carried_elision`]).
    pub carried_elision: Option<elab::CarriedElision>,
    /// Whether quantified predicates are represented: trait selection's
    /// semantic crate view has no quantified clauses and rejects their
    /// binders.
    pub quantifiers: bool,
    /// Whether the semantic view is bound checking's generic one, whose
    /// `let`s also generalize tuples ([`body::Body::let_keeps_regions`]).
    pub generic_semantics: bool,
    /// Whether the active quantifier lowers canonically (the semantic
    /// views, [`quantified`]): its predicates convert to their
    /// environment form as they are recorded.
    pub canonical_quantifier: bool,
    /// The semantic view's functions whose signature names late-bound
    /// lifetimes only inside projections: their binder indices as a
    /// mask (the views read them as `'static`).
    pub unconstrained_late: FxMap<u32, u64>,
    /// The semantic view's functions whose family equality constraints
    /// interned their projection and value under the body's aliases: the
    /// aliases used (a signature probe's regions follow them).
    pub family_aliases: FxMap<u32, u32>,
    /// The crate's first unmet family lifetime contract at a use,
    /// reported after every owner's other needs.
    family_lifetime: Option<TypeError>,
    /// The semantic view's header elaborations of functions whose bounds
    /// lowered after their signature types, run once each signature's
    /// function type is interned ([`Cx::run_bound_step`]).
    pub deferred_elaboration: FxMap<u32, Vec<(u32, u32)>>,
    /// Whether [`Cx::collect_fn_bounds`] has recorded every item's
    /// predicates.
    pub bounds_collected: bool,
    /// Whether some source trait states an equality of its `Self` in its
    /// header, once known ([`Cx::check_equality_conflicts`]).
    pub super_equalities: Option<bool>,
    /// The equality conflicts of functions and aggregates waiting for the
    /// projection uses that precede them, by owner
    /// ([`Cx::check_equality_conflicts`]).
    pub deferred_conflicts: Vec<(u32, TypeError)>,
    /// The trait-qualified paths to members of `provided-contracts-v1`
    /// traits, by node key: their trait ([`Body::defer_callable`]).
    pub contract_paths: FxMap<u64, u32>,
    /// The first body whose such path no implementation meets, reported
    /// once every body is typed (the reference's late callable check).
    pub deferred_callable: Option<TypeError>,
    /// Aggregates whose built-in where-clauses on path subjects the
    /// semantic view lowers with their bounds
    /// (`independent-assumptions`, [`Cx::collect_fn_bounds`]).
    pub late_wheres: FxMap<u32, ()>,
    /// Trait associated type declarations whose bounds a header's
    /// normalization lowered on demand ([`Cx::demand_assoc_decls`]).
    pub assoc_bounds_done: FxMap<u32, ()>,
    /// Each function's callable bounds (closure typing's `Fn` family).
    pub callables: callable::Callables,
    /// The traits with a supertrait of the library's callable kinds, and
    /// the callable bounds they give a function's assumptions
    /// ([`Cx::callable_env`]).
    callable_supers: callable::CallableSupers,
    /// Value paths `Self` by node key: the impl's or trait's `Self`
    /// definition name resolution resolved.
    pub self_ctors: FxMap<u64, u32>,
    /// Type-namespace paths `Self::V` (struct expressions and patterns)
    /// by node key: the `Self` definition they are relative to.
    pub self_paths: FxMap<u64, u32>,
    /// Type-namespace paths `Alias::V` by node key: the type alias they
    /// are relative to.
    pub alias_paths: FxMap<u64, u32>,
    /// Type-namespace paths `T::Item` by node key: the type parameter
    /// they are relative to.
    pub param_paths: FxMap<u64, u32>,
    /// Type-namespace paths `S::A` relative to an aggregate by node key:
    /// the aggregate and the module of the use (inherent associated
    /// types).
    pub type_paths: FxMap<u64, (u32, u32)>,
    /// Each type parameter's written user-trait bounds `(trait, file,
    /// bound node)`, indexed at the first shorthand projection.
    pub param_bounds: Option<FxMap<u32, Vec<ParamBound>>>,
    /// The bounds of where-clauses with a `for<..>` binder among
    /// [`Cx::param_bounds`] (a shorthand through one needs explicit
    /// qualification in a signature), each to its where-clause node.
    pub binder_bounds: FxMap<u64, u32>,
    /// Each `Self` definition's method where-clause bounds `Self: Tr`
    /// as `(method span lo, hi, trait, file, bound node)` ordered by
    /// method, indexed with [`Cx::param_bounds`].
    pub method_self_bounds: FxMap<u32, Vec<MethodBound>>,
    /// Functions' where-clause bounds of user traits on other types than
    /// `Self` and parameters: `(file, lo, hi, trait, subject)`, the
    /// function's span, sorted.
    pub method_type_bounds: Vec<(u32, u32, u32, u32, u32)>,
    /// The subject of one is being lowered.
    pub own_subject: bool,
}

/// The mark of an alias whose target is being elaborated.
pub const ALIAS_OPEN: TyId = NONE - 1;

fn ref_key(file: u32, node: u32, ns: Ns) -> u64 {
    debug_assert!(file < 1 << 29);
    (u64::from(file) << 35) | (u64::from(node) << 3) | ns as u64
}

/// Each sourced definition by its node: the first definition at a node
/// (a synthetic `impl` parameter's is at its `impl` type, which its
/// generic node finds too, `crate::names::apit`).
fn def_positions(k: &Crate) -> FxMap<u64, u32> {
    let mut def_at = FxMap::default();
    for id in k.own_defs() {
        let def = &k.defs[id as usize];
        if def.file != NONE {
            def_at.entry(node_key(def.file, def.node)).or_insert(id);
        }
    }
    for (file, source) in k.files.iter().enumerate() {
        for (node, generic) in source.ast.impl_param_pairs() {
            if let Some(&def) = def_at.get(&node_key(file as u32, node)) {
                def_at.insert(node_key(file as u32, generic), def);
            }
        }
    }
    def_at
}

/// The crate's resolved paths by node key, as typing reads them
/// ([`index_refs`]).
#[derive(Default)]
struct RefIndex {
    refs: FxMap<u64, u32>,
    associated: FxMap<u64, u32>,
    self_ctors: FxMap<u64, u32>,
    self_paths: FxMap<u64, u32>,
    alias_paths: FxMap<u64, u32>,
    param_paths: FxMap<u64, u32>,
    type_paths: FxMap<u64, (u32, u32)>,
    type_modules: FxMap<u64, u32>,
}

/// Indexes name resolution's resolved paths: definitions by reference
/// key, the relative associated paths by node key (`inherent_types`:
/// also a qualified aggregate prefix's use module).
fn index_refs(k: &Crate, inherent_types: bool) -> RefIndex {
    let mut x = RefIndex::default();
    x.refs.reserve(k.refs.len());
    for r in &k.refs {
        match r.target {
            Target::Def(def) => {
                x.refs.entry(ref_key(r.file, r.node, r.ns)).or_insert(def);
                // A qualified `<S>::A`'s prefix use module (privacy of
                // inherent associated types).
                if inherent_types
                    && r.ns == Ns::Type
                    && matches!(k.defs[def as usize].kind, DefKind::Struct | DefKind::Enum)
                {
                    x.type_modules
                        .insert(node_key(r.file, r.node), k.scopes[r.scope as usize].module);
                }
            }
            Target::Associated(def) if r.ns == Ns::Value => {
                x.associated.insert(node_key(r.file, r.node), def);
            }
            Target::Associated(def)
                if r.ns == Ns::Type && k.defs[def as usize].kind == DefKind::SelfType =>
            {
                x.self_paths.insert(node_key(r.file, r.node), def);
            }
            Target::Associated(def)
                if r.ns == Ns::Type && k.defs[def as usize].kind == DefKind::Alias =>
            {
                x.alias_paths.insert(node_key(r.file, r.node), def);
            }
            Target::Associated(def)
                if r.ns == Ns::Type && k.defs[def as usize].kind == DefKind::Generic =>
            {
                x.param_paths.insert(node_key(r.file, r.node), def);
            }
            Target::Associated(def)
                if r.ns == Ns::Type
                    && matches!(k.defs[def as usize].kind, DefKind::Struct | DefKind::Enum) =>
            {
                x.type_paths.insert(
                    node_key(r.file, r.node),
                    (def, k.scopes[r.scope as usize].module),
                );
            }
            Target::SelfCtor(def) if r.ns == Ns::Value => {
                x.self_ctors.insert(node_key(r.file, r.node), def);
            }
            _ => {}
        }
    }
    x
}

impl Typed {
    /// The empty typed facts of crate `k`: no type of any syntax node yet.
    fn new(k: &Crate, platform: Platform) -> Typed {
        let node_types = k
            .files
            .iter()
            .map(|file| vec![NONE; file.ast.nodes().len()])
            .collect();
        Typed::over(k, platform, node_types)
    }

    /// The placeholder a context holds while its typed crate is
    /// elsewhere: no node has a type.
    fn hollow(k: &Crate, platform: Platform) -> Typed {
        Typed::over(k, platform, Vec::new())
    }

    fn over(k: &Crate, platform: Platform, node_types: Vec<Vec<TyId>>) -> Typed {
        let mut types = Types::new();
        types.platform = platform;
        types.fn_traits = k.library.fn_traits;
        Typed {
            types,
            asms: Vec::new(),
            asm_of: FxMap::default(),
            closures: Default::default(),
            library_traits: Default::default(),
            iter_methods: [NONE; 2],
            range_impls: NONE,
            slice_methods: [NONE; 8],
            clone_methods: [NONE; 2],
            def_types: Vec::new(),
            def_ty: Vec::new(),
            decoding: Default::default(),
            origin: None,
            hosts: Vec::new(),
            lent: false,
            objects: object::Objects::default(),
            inherent: inherent::InherentImpls::default(),
            param_terms: FxMap::default(),
            template_of: FxMap::default(),
            settled_signatures: FxMap::default(),
            self_rows: Vec::new(),
            destructor_rows: Vec::new(),
            functions: Vec::new(),
            initializers: Vec::new(),
            anon_typed: Vec::new(),
            anon_marks: FxMap::default(),
            imported_mut_statics: Vec::new(),
            imported_templates: Vec::new(),
            promotable: FxMap::default(),
            const_drops: FxMap::default(),
            try_protocol: None,
            suspension: generated::Suspension::default(),
            value_regions: generated::ValueRegions::default(),
            marks_values: false,
            use_callables: Vec::new(),
            async_fns: FxMap::default(),
            va_lists: FxMap::default(),
            async_drop: None,
            callers: Callers::default(),
            fn_features: FxMap::default(),
            requests: Vec::new(),
            naked: FxMap::default(),
            unsafety: Default::default(),
            late_input: None,
            drop_glue: NONE,
            runtime_panics: Vec::new(),
            identity_word: 0,
            declarations: None,
            asked: Default::default(),
            const_uses: FxMap::default(),
            const_regions: FxMap::default(),
            lifetime_anons: 0,
            regions: Vec::new(),
            proofs: Vec::new(),
            node_types,
            facts: Vec::new(),
            refs: FxMap::default(),
            adts: adt::Adts::new(k),
            records: adt::Adts::new(k),
            layouts: layout::Layouts::new(),
            patterns: select::Patterns::default(),
            generics: FxMap::default(),
            early_order: FxMap::default(),
            lifetimes: Vec::new(),
            predicates: Vec::new(),
            variances: Vec::new(),
            type_variances: FxMap::default(),
            params: Vec::new(),
            param_defaults: Vec::new(),
            param_names: ty::ParamNames::default(),
            traits: traits::Traits::default(),
            impl_callables: FxMap::default(),
            fn_callables: FxMap::default(),
            callable_members: FxMap::default(),
            opaques: opaque::Opaques::default(),
            revealed: FxMap::default(),
            item_bounds: itembounds::ItemBounds::default(),
            semantic: semantic::Semantic::default(),
            assoc: assoc_view::AssocView::default(),
            layout_only: 0..0,
            view_only: Vec::new(),
            library_types: library::LibraryTypes::default(),
            quantified_alias: FxMap::default(),
            object_closures: FxMap::default(),
            object_refs: (FxMap::default(), 0),
            object_optouts: FxMap::default(),
            dyn_verdicts: FxMap::default(),
            quantified_canon: FxMap::default(),
            quantified_instances: Vec::new(),
            super_instances: Vec::new(),
            hidden_quantified: Vec::new(),
            contract_mark: None,
            operand_ints: FxMap::default(),
            inline_sites: Vec::new(),
            inline_types: FxMap::default(),
            body_needs: FxMap::default(),
            implied_outlives: FxMap::default(),
            header_outlives: FxMap::default(),
            directives: FxMap::default(),
            use_needs: FxMap::default(),
            object_needs: FxMap::default(),
            copy_needs: FxMap::default(),
            local_needs: FxMap::default(),
            hidden_needs: FxMap::default(),
            use_sigs: FxMap::default(),
            use_callable_sigs: FxMap::default(),
            field_norms: FxMap::default(),
            field_norm_sets: Vec::new(),
            use_outlives: FxMap::default(),
            openings: Vec::new(),
            annotation_norms: FxMap::default(),
            inherent_headers: FxMap::default(),
            inherent_impls: FxMap::default(),
            trait_segments: FxMap::default(),
            on_move: FxMap::default(),
            callable_rows: Vec::new(),
            callable_objects: FxMap::default(),
            inhabited_memo: RefCell::default(),
            normalize_overflow: false,
            equality_probe: false,
            selections: None,
            semantic_values: false,
            constants: None,
            region_eqs: None,
            region_impls: Vec::new(),
            fresh_base: None,
            fresh_family: Vec::new(),
            bound_owner: crate::names::NONE,
            fresh_quiet: false,
            open_candidates: false,
            unassumed: false,
            closure_outputs: false,
            concrete_outputs: false,
            param_caps: FxMap::default(),
            wanted: None,
            wanted_traits: None,
            region_heads: FxMap::default(),
            opened_headers: FxMap::default(),
        }
    }
}

impl<'a> Cx<'a> {
    fn new(k: &'a Crate, expansion: &'a crate::expand::State) -> Cx<'a> {
        let (features, requests) = features::Features::of(k, expansion);
        let index = index_refs(k, features.any(Feature::InherentAssociatedTypes));
        let mut out = Typed::new(k, expansion.config.platform);
        out.requests = requests;
        out.def_ty = vec![NONE; k.defs.len()];
        Cx::over(k, expansion, features, (index, def_positions(k)), out)
    }

    /// A context over typed crate `out`, the crate's resolved paths
    /// indexed in `index`.
    fn over(
        k: &'a Crate,
        expansion: &'a crate::expand::State,
        features: features::Features,
        (index, def_at): (RefIndex, FxMap<u64, u32>),
        out: Typed,
    ) -> Cx<'a> {
        let RefIndex {
            refs,
            associated,
            self_ctors,
            self_paths,
            alias_paths,
            param_paths,
            type_paths,
            type_modules,
        } = index;
        Cx {
            k,
            expansion,
            out,
            fact_hint: Default::default(),
            refs,
            def_at,
            features,
            policies: FxMap::default(),
            spec: specialize::Pending::default(),
            comptime: FxMap::default(),
            range_new: None,
            try_known: None,
            suspension_known: None,
            iter_known: None,
            offset_known: None,
            const_param_checks: Vec::new(),
            lang_declared: FxMap::default(),
            auto_frontiers: FxMap::default(),
            leaks: autotraits::Leaks::default(),
            application_sweep: None,
            valued_storage: Default::default(),
            closure_owed: capture::Owed::default(),
            type_modules,
            deferred_wheres: Vec::new(),
            deferred_nominals: k.no_core.then(Vec::new),
            deferred_uses: Some(Vec::new()),
            deferred_unions: Default::default(),
            body_builtins: None,
            closure_bounds: FxMap::default(),
            tail_memo: tails::TailMemo::default(),
            next_region: 1,
            annotation_regions: prepass::AnnotationRegions::default(),
            member_equalities_done: FxMap::default(),
            assoc_lookups: Default::default(),
            env_direct: FxMap::default(),
            pin_memo: FxMap::default(),
            aliases: elab::Aliases::new(),
            wrappers: FxMap::default(),
            pattern_ranges: Vec::new(),
            pattern_consts: Vec::new(),
            operand_consts: Vec::new(),
            inline_dead: FxMap::default(),
            inline_roots: FxMap::default(),
            place_borrows: Vec::new(),
            pending_fields: FxMap::default(),
            c_abi: FxMap::default(),
            unsafety: foreign::Unsafety::new(),
            deprecated: None,
            drops: drops::DropImpls {
                associated,
                source_trait: NONE,
                ..drops::DropImpls::default()
            },
            privacy: FxMap::default(),
            anon: anon::AnonState::default(),
            consts: assocconst::ConstEnv::default(),
            ready: readiness::Readiness::default(),
            early_const_impls: RefCell::default(),
            member_preds: FxMap::default(),
            env_cache: paramenv::EnvCache::default(),
            assoc_wheres: implied::AssocWheres::default(),
            field_uses: Vec::new(),
            field_sizes: Vec::new(),
            signature_sizes: Vec::new(),
            open_definitions: Vec::new(),
            late_sizes: Vec::new(),
            late_field_uses: FxMap::default(),
            proofs: declproof::DeclProofs::default(),
            semantics: false,
            own_projections: false,
            late_receivers: Vec::new(),
            constants_view: false,
            types_view: false,
            patterns_view: false,
            assign_typed: 0,
            projected_fields: None,
            storage_projected: FxMap::default(),
            projected_literals: FxMap::default(),
            names_projection: FxMap::default(),
            fields_projected: FxMap::default(),
            laid_out: FxMap::default(),
            scope_traits: FxMap::default(),
            impl_crates: Vec::new(),
            underscore_traits: None,
            impl_frames: FxMap::default(),
            body_regions: FxMap::default(),
            eval_proofs: evalproof::EvalProofs::default(),
            use_aliases: FxMap::default(),
            trait_value_names: None,
            early_bounds: FxMap::default(),
            early_adts: Vec::new(),
            declaration_dry: false,
            contract_memo: Default::default(),
            probed: FxMap::default(),
            probe_envs: FxMap::default(),
            opaque_owner: NONE,
            taits: Default::default(),
            member_args: None,
            family_params: FxMap::default(),
            family_parents: FxMap::default(),
            deferred_contracts: None,
            quantifier: None,
            carried_elision: None,
            quantifiers: true,
            generic_semantics: false,
            canonical_quantifier: false,
            unconstrained_late: FxMap::default(),
            family_aliases: FxMap::default(),
            family_lifetime: None,
            deferred_elaboration: FxMap::default(),
            bounds_collected: false,
            super_equalities: None,
            deferred_conflicts: Vec::new(),
            contract_paths: FxMap::default(),
            deferred_callable: None,
            late_wheres: FxMap::default(),
            assoc_bounds_done: FxMap::default(),
            callables: FxMap::default(),
            callable_supers: callable::CallableSupers::default(),
            self_ctors,
            self_paths,
            alias_paths,
            param_paths,
            type_paths,
            param_bounds: None,
            binder_bounds: FxMap::default(),
            method_self_bounds: FxMap::default(),
            method_type_bounds: Vec::new(),
            own_subject: false,
        }
    }

    /// The expansion context of the def-site span a procedural macro
    /// spelled the token at `offset` of unit `file` with, or [`NONE`];
    /// [`NONE`] at once while no member or field has a def-site name.
    pub(super) fn use_context(&self, file: u32, offset: u32) -> u32 {
        if self.k.def_site_members.is_empty() && self.out.records.def_site_fields.is_empty() {
            return NONE;
        }
        (self.expansion.procedural_def_site(file, offset)).map_or(NONE, |(_, context)| context)
    }

    /// Whether member `def` (a method, an associated item or a variant),
    /// named at a procedural macro's def site, is hidden from the use at
    /// `offset` of unit `file`: rustc matches member names hygienically.
    pub(super) fn hides_member(&self, def: u32, file: u32, offset: u32) -> bool {
        self.k.def_site_members.contains_key(&def)
            && self.k.hides_member(def, self.use_context(file, offset))
    }

    /// [`Cx::hides_member`] for record field `field`.
    pub(super) fn hides_field(&self, field: u32, file: u32, offset: u32) -> bool {
        (self.out.records.def_site_fields.get(&field))
            .is_some_and(|&context| context != self.use_context(file, offset))
    }

    /// Whether a literal of `float` type at `node` may be written: f16 and
    /// f128 need their crate feature or an `#[allow_internal_unstable]`
    /// of the macro expansion that produced the literal.
    pub fn allows_float(&self, file: u32, node: NodeId, float: FloatTy) -> bool {
        use crate::expand::Allowance;
        let (feature, allowance) = match float {
            FloatTy::F16 => (Feature::F16, Allowance::F16),
            FloatTy::F128 => (Feature::F128, Allowance::F128),
            FloatTy::F32 | FloatTy::F64 => return true,
        };
        self.feature(file, feature)
            || self
                .expansion
                .allows(file, self.span(file, node).lo, allowance)
    }

    /// Whether an inherent associated type may be defined at `node`:
    /// with the `inherent_associated_types` crate feature or an
    /// `#[allow_internal_unstable]` of the expansion that produced it.
    pub(super) fn allows_inherent_types(&self, file: u32, node: NodeId) -> bool {
        self.feature(file, Feature::InherentAssociatedTypes)
            || self.expansion.allows(
                file,
                self.span(file, node).lo,
                crate::expand::Allowance::INHERENT_TYPES,
            )
    }

    /// Whether the never type may be written at `node` outside a function
    /// result: with the `never_type` crate feature or an
    /// `#[allow_internal_unstable]` of the expansion that produced it.
    pub fn allows_never(&self, file: u32, node: NodeId) -> bool {
        self.feature(file, Feature::NeverType)
            || self.expansion.allows(
                file,
                self.span(file, node).lo,
                crate::expand::Allowance::NEVER,
            )
    }

    /// Whether a `super let` statement may be written at `node`: with
    /// the `super_let` crate feature or an `#[allow_internal_unstable]`
    /// of the expansion that produced its keyword.
    pub(super) fn allows_super_let(&self, file: u32, node: NodeId) -> bool {
        self.expansion.allows(
            file,
            self.span(file, node).lo,
            crate::expand::Allowance::SUPER_LET,
        ) || self.feature(file, Feature::SuperLet)
    }

    /// The definition a node references in `ns`.
    pub fn reference(&self, file: u32, node: NodeId, ns: Ns) -> Option<u32> {
        self.refs.get(&ref_key(file, node.index(), ns)).copied()
    }

    /// Whether type-relative value path `node` has more than one segment
    /// after its base (`Self::Out::MAX`): its member is not the base's.
    pub fn multi_associated(&self, file: u32, node: NodeId) -> bool {
        self.k
            .associated_rest
            .contains_key(&node_key(file, node.index()))
    }

    /// Whether `node` is a [`Cx::multi_associated`] path whose base is
    /// neither a parameter nor `Self` (rustc E0223: `u8::Nothing::MAX`,
    /// `S::Out::f`): no member of the base, nothing to select.
    pub fn ambiguous_associated(&self, file: u32, node: NodeId) -> bool {
        self.multi_associated(file, node)
            && self
                .drops
                .associated
                .get(&node_key(file, node.index()))
                .is_some_and(|&base| {
                    !matches!(
                        self.k.defs[base as usize].kind,
                        DefKind::Generic | DefKind::SelfType
                    )
                })
    }

    pub fn set_node_type(&mut self, file: u32, node: NodeId, ty: TyId) {
        self.out.node_types[file as usize][node.index() as usize] = ty;
    }

    pub fn fact(&mut self, file: u32, node: NodeId, fact: Fact) {
        self.out.facts.push((node_key(file, node.index()), fact));
    }

    pub fn span(&self, file: u32, node: NodeId) -> crate::lexer::Span {
        self.k.files[file as usize].ast.node(node).span
    }

    /// Whether `--cap-lints=allow` caps every lint (providers, an
    /// upstream graph's whole graph).
    pub fn caps_lints(&self) -> bool {
        self.expansion.config.cap_lints
    }

    pub fn error(&self, file: u32, node: NodeId, message: &'static str) -> TypeError {
        TypeError::new(file, self.span(file, node).lo, message)
    }

    /// Whether `root` names a nominal type or function item that is not
    /// accessible from `module`, through its structure and an item's
    /// signature (a function pointer hides the function it holds).
    pub fn names_private(&mut self, root: TyId, module: u32) -> bool {
        let mut fast = root;
        loop {
            match self.out.types.kind(fast) {
                ty::TyKind::Prim(_)
                | ty::TyKind::Never
                | ty::TyKind::Param { .. }
                | ty::TyKind::ConstParam { .. }
                | ty::TyKind::ConstValue { .. }
                | ty::TyKind::Foreign { .. } => return false,
                ty::TyKind::Reference { referent: e, .. }
                | ty::TyKind::Pointer { pointee: e, .. }
                | ty::TyKind::Slice(e)
                | ty::TyKind::Array { elem: e, .. }
                | ty::TyKind::ArrayN { elem: e, .. }
                | ty::TyKind::Pattern { base: e, .. } => fast = e,
                _ => break,
            }
        }
        let key = u64::from(fast) << 32 | u64::from(module);
        if let Some(&found) = self.privacy.get(&key) {
            return found;
        }
        let types = &self.out.types;
        let k = self.k;
        let private = |def: u32| !k.accessible(k.defs[def as usize].access, module);
        let mut stack = crate::short::Short::<TyId, 8>::of(&[fast], 0);
        let mut found = false;
        while let Some(t) = stack.pop() {
            match types.kind(t) {
                ty::TyKind::Adt { def, targs, .. } => {
                    found = private(def);
                    stack.extend(types.list(targs).iter().copied());
                }
                ty::TyKind::FnItem { def, sig, .. } => {
                    found = private(def);
                    stack.push(sig);
                }
                ty::TyKind::ArrayN { elem, .. } => stack.push(elem),
                ty::TyKind::Projection { targs, .. }
                | ty::TyKind::Opaque { targs, .. }
                | ty::TyKind::Closure { targs, .. }
                | ty::TyKind::Dynamic { targs, .. } => {
                    stack.extend(types.list(targs).iter().copied())
                }
                ty::TyKind::Param { .. }
                | ty::TyKind::ConstParam { .. }
                | ty::TyKind::ConstValue { .. } => {}
                ty::TyKind::Tuple(list) => stack.extend(types.list(list).iter().copied()),
                ty::TyKind::Function { params, result, .. } => {
                    stack.extend(types.list(params).iter().copied());
                    stack.push(result);
                }
                ty::TyKind::Array { elem, .. }
                | ty::TyKind::Slice(elem)
                | ty::TyKind::Pattern { base: elem, .. } => stack.push(elem),
                ty::TyKind::Pointer { pointee, .. } => stack.push(pointee),
                ty::TyKind::Reference { referent, .. } => stack.push(referent),
                ty::TyKind::Never | ty::TyKind::Foreign { .. } | ty::TyKind::Prim(_) => {}
            }
            if found {
                break;
            }
        }
        self.privacy.insert(key, found);
        found
    }

    /// The module whose privacy applies to a definition's body.
    pub fn def_module(&self, def: u32) -> u32 {
        self.k.scopes[self.k.defs[def as usize].scope as usize].module
    }

    /// The item syntax of a definition.
    pub fn item_of(&self, def: u32) -> (u32, NodeId, crate::syntax::Item) {
        let d = self.k.defs[def as usize];
        let node = NodeId::from_index(d.node);
        let ast = &self.k.files[d.file as usize].ast;
        let Kind::Item(id) = ast.node(node).kind else {
            unreachable!("an item definition's source is its item node");
        };
        (d.file, node, *ast.item(id))
    }

    /// Whether trait declaration `at` has a source header: not a builtin
    /// auto trait and not a library trait stated without syntax, whose
    /// headers the semantic paths do not read.
    pub(super) fn source_trait(&self, at: u32) -> bool {
        let t = &self.out.traits.decls[at as usize];
        t.self_def != NONE && self.k.defs[t.def as usize].file != NONE
    }

    /// Whether `def`'s source is an item node ([`Cx::item_of`] applies).
    pub fn is_item_def(&self, def: u32) -> bool {
        let Some(d) = self.k.defs.get(def as usize).filter(|d| d.file != NONE) else {
            return false;
        };
        let ast = &self.k.files[d.file as usize].ast;
        def != self.k.root_def && matches!(ast.node(NodeId::from_index(d.node)).kind, Kind::Item(_))
    }
}

/// The type ids the semantic views print (const terms are not types of
/// the views): the constants view prints the same.
pub fn printed_type_ids(t: &Typed) -> Vec<u32> {
    semantic_text::printed_ids(t)
}

/// A lint typing reports as it reaches its site.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SiteLint {
    /// A value path or a method call naming a possibly deprecated
    /// declaration.
    Deprecated(u32),
    /// An inclusive range pattern written with `...` before edition 2021
    /// (`ellipsis_inclusive_range_patterns`).
    EllipsisRange,
    /// A literal beyond its type's range in the crate a rustc command
    /// line compiles (`overflowing_literals`), by its message.
    OverflowingLiteral(&'static str),
    /// Lifetime arguments for a function that also has late-bound
    /// lifetimes (`late_bound_lifetime_arguments`).
    LifetimesBesideLate,
    /// The statement (`true`) or tail expression after control has left
    /// its block (`unreachable_code`).
    Unreachable(bool),
}

/// The reporter of the lints typing finds at their sites: a site
/// ([`foreign::UnsafeLint`]'s body, node and offset) and its lint.
pub type DeprecatedUses<'a> = dyn FnMut(&foreign::UnsafeLint, SiteLint) -> TResult<()> + 'a;

impl Cx<'_> {
    /// Reports the value path or method call at `site` naming `target`,
    /// once per node.
    pub(crate) fn deprecated_use(&mut self, site: foreign::UnsafeLint, target: u32) -> TResult<()> {
        self.site_lint(site, SiteLint::Deprecated(target))
    }

    /// Reports `lint` at `site`, once per node.
    pub(crate) fn site_lint(&mut self, site: foreign::UnsafeLint, lint: SiteLint) -> TResult<()> {
        let Some((report, seen)) = &mut self.deprecated else {
            return Ok(());
        };
        if seen.insert(node_key(site.file, site.node), ()).is_some() {
            return Ok(());
        }
        report(&site, lint)
    }
}

/// The crate a [`Typed`] types, with the views its typing serves: what an
/// importing context is made of ([`Typed::with_host`]).
#[derive(Clone, Copy)]
struct Origin {
    expanded: &'static Expanded,
    semantics: bool,
    constants: bool,
    types_view: bool,
    quantifiers: bool,
    generic_semantics: bool,
}

impl Typed {
    /// Runs `f` in an importing context holding this typed crate: typing's
    /// tables are the typed crate's own, so a declaration of the crate
    /// graph can be stated by whoever holds it, whenever it is demanded (a
    /// body's goal, an instance, a constant's evaluation) and by the code
    /// that states the eagerly named ones ([`Cx::declare_imported`]). The
    /// context is typing's, without a body: its own memos serve its
    /// imports alone, and it is kept for the next demand. A demand met
    /// inside one takes another.
    pub(crate) fn with_host<R>(&mut self, f: impl FnOnce(&mut Cx<'static>) -> R) -> R {
        let origin = self.origin.expect("a typed crate with its origin");
        let mut host = match self.hosts.pop() {
            Some(host) => host,
            None => Box::new(Cx::host(origin)),
        };
        // An import states records under construction.
        let lent = self.lent;
        if lent {
            self.swap_records();
        }
        std::mem::swap(&mut host.out, self);
        let result = f(&mut host);
        std::mem::swap(&mut host.out, self);
        if lent {
            self.swap_records();
        }
        self.hosts.push(host);
        result
    }

    /// Whether `def` is a declaration of the crate graph.
    pub(crate) fn imports(&self, def: u32) -> bool {
        (self.origin).is_some_and(|origin| origin.expanded.krate.imported.contains(def))
    }

    /// Lends the aggregate records under construction to
    /// [`Typed::adts`], or takes them back.
    pub(crate) fn swap_records(&mut self) {
        std::mem::swap(&mut self.records, &mut self.adts);
        self.lent = !self.lent;
    }
}

impl Cx<'static> {
    /// An importing context of `origin`'s crate ([`Typed::with_host`]):
    /// typing's context without the crate's resolved paths, which no
    /// import reads.
    fn host(origin: Origin) -> Cx<'static> {
        let k = &origin.expanded.krate;
        let expansion = &origin.expanded.state;
        let (features, _) = features::Features::of(k, expansion);
        let index = (RefIndex::default(), FxMap::default());
        let out = Typed::hollow(k, expansion.config.platform);
        let mut cx = Cx::over(k, expansion, features, index, out);
        cx.semantics = origin.semantics;
        cx.constants_view = origin.constants;
        cx.types_view = origin.types_view;
        cx.quantifiers = origin.quantifiers;
        cx.generic_semantics = origin.generic_semantics;
        cx
    }
}

/// Elaborates the signatures and checks the bodies of the expanded crate.
/// `signatures` checks the item signatures once all are elaborated and
/// before any body is checked (rustc's `check_for_entry_fn` in
/// `check_type_wf`, ahead of `typeck`). It sees the type table, each
/// definition's type (a function's item type) or [`NONE`], a resolver and
/// whether a function enables `#[target_feature]`s. Without `quantifiers`
/// (the semantic crate view) a `for<..>` binder is rejected. The flags
/// select the constants view, the plain types view ([`Cx::types_view`]),
/// the patterns view and bound checking's generic one among the semantic
/// views. The second result proves the auto trait goals that wait for
/// BodyIR ([`witness`]).
pub fn check_crate(
    expanded: &'static Expanded,
    semantics: bool,
    quantifiers: bool,
    (constants, types_view, patterns_view, generic): (bool, bool, bool, bool),
    signatures: impl FnOnce(
        &Types,
        &[TyId],
        &dyn Fn(u32, NodeId, Ns) -> Option<u32>,
        &dyn Fn(u32) -> bool,
        &dyn Fn(u32) -> Option<TyId>,
    ) -> TResult<()>,
    unsafe_lints: &mut dyn FnMut(foreign::BodyLint, &foreign::UnsafeLint) -> TResult<()>,
    deprecated: Option<&mut DeprecatedUses<'_>>,
) -> TResult<(Typed, Option<witness::Held<'static>>)> {
    let k = &expanded.krate;
    // Inline assembly's static checks precede typing.
    if !k.asms.is_empty() {
        asm::check_static(k, expanded.state.config.platform)?;
    }
    let mut cx = Cx::new(k, &expanded.state);
    if let Some(report) = deprecated {
        cx.deprecated = Some((report, FxMap::default()));
    }
    cx.semantics = semantics;
    cx.constants_view = constants;
    cx.types_view = types_view && !semantics;
    cx.patterns_view = patterns_view && !semantics;
    cx.quantifiers = quantifiers;
    cx.generic_semantics = generic;
    cx.out.semantic_values = semantics;
    cx.out.origin = Some(Origin {
        expanded,
        semantics,
        constants,
        types_view: cx.types_view,
        quantifiers,
        generic_semantics: generic,
    });
    for (index, &def) in k.primitives.iter().enumerate() {
        if def != NONE {
            cx.out.def_ty[def as usize] = ty::prim(index as u32);
        }
    }
    // Library definitions (the built-in prelude) have no source and no
    // type in this profile.
    let sourced = |def: u32| k.defs[def as usize].file != NONE;
    cx.declare_fn_records();
    cx.note_foreign_statics();
    // The types view's library callable traits precede the crate's
    // aggregate identities (`struct K; type F = dyn Fn(u8) -> u8` lists
    // `K` after them).
    cx.declare_callable_view();
    let crate_start = cx.out.types.len() as u32;
    let nominals = cx.nominal_order();
    cx.reserve_adts(&nominals);
    cx.collect_fn_features();
    cx.find_drop_impls();
    cx.find_inherent_impls();
    cx.check_inherent_types()?;
    cx.declare_library();
    cx.find_traits();
    cx.find_const_attrs();
    cx.declare_params()?;
    let library_start = cx.out.types.len() as u32;
    cx.declare_library_adts()?;
    // The imported declarations the crate names.
    cx.state_imported()?;
    cx.declare_intrinsics();
    cx.declare_cmp_results();
    cx.declare_iter_impls();
    cx.declare_clone_impl();
    // The reference declares the library before the crate's own items.
    cx.out.library_types.declared = Some((crate_start, library_start, cx.out.types.len() as u32));
    // A course crate's procedural derive an attribute macro then
    // replaced with its item (a kept one is its aggregate's).
    if let Some(&(file, at)) = cx.expansion.course_consumed.first() {
        return Err(TypeError::new(file, at, adt::COURSE_DERIVE));
    }
    // Impl headers name aggregates declared anywhere in the crate.
    for &def in &nominals {
        cx.declare_adt(def)?;
    }
    cx.drop_headers()?;
    cx.declare_lang_members()?;
    if cx.lists_source_constants() {
        cx.trait_members_first()?;
    }
    // Impl headers, then signatures, follow definition order, each item's
    // parameters first (the declaration order).
    for def in k.own_defs().filter(|&def| sourced(def)) {
        match k.defs[def as usize].kind {
            DefKind::Trait | DefKind::TraitAlias if cx.out.traits.of_def.contains_key(&def) => {
                match cx.is_trait_alias(def) {
                    true => cx.check_trait_alias(def)?,
                    false => cx.check_alias_supertraits(def)?,
                }
                let at = cx.out.traits.of_def[&def] as usize;
                // An early evaluation may have declared it.
                let self_def = cx.out.traits.decls[at].self_def;
                if !cx.impl_frames.contains_key(&self_def) {
                    cx.trait_header(at);
                }
                if cx.semantics {
                    let lifetimes = cx.impl_frames[&self_def].lifetimes.clone();
                    cx.header_super_equalities(def);
                    cx.header_elaboration(def, &lifetimes);
                }
            }
            DefKind::SelfType if cx.out.traits.impl_of.contains_key(&def) => {
                cx.declare_impl_header(def)?;
                if cx.semantics {
                    let lifetimes = cx.impl_frames[&def].lifetimes.clone();
                    let header = cx.lower_header_predicates(def, &lifetimes);
                    cx.header_elaboration(def, &lifetimes);
                    cx.normalize_impl_predicates(def, header);
                }
            }
            DefKind::SelfType => cx.check_foreign_impl(def)?,
            _ => {}
        }
    }
    cx.complete_copied_clones()?;
    cx.source_copy_impls();
    cx.judge_deferred_nominals()?;
    for def in cx.out.inherent.impls.clone() {
        cx.declare_inherent_header(def)?;
        // The semantic view interns an inherent impl's predicates' types
        // with its header, as a trait impl's (bound checking: `impl<F:
        // FO<Output = u8>> S<F>` interns `<F as FO>::Output` after
        // `S<F>`).
        if cx.semantics && cx.impl_frames.contains_key(&def) {
            let lifetimes = cx.impl_frames[&def].lifetimes.clone();
            let _ = cx.lower_header_predicates(def, &lifetimes);
        }
    }
    // Impl family definitions' parameters follow every header.
    cx.declare_impl_family_params()?;
    // A trait's associated type declarations' formal projections follow
    // every header (the type order), unless a header named one first.
    for def in k.own_defs().filter(|&def| sourced(def)) {
        if k.defs[def as usize].kind == DefKind::Alias
            && cx.out.traits.assoc_of.contains_key(&def)
            && cx.out.def_ty[def as usize] == NONE
        {
            cx.trait_assoc_decl(def)?;
        }
    }
    for def in k.own_defs().filter(|&def| sourced(def)) {
        if k.defs[def as usize].kind == DefKind::Alias
            && cx.out.traits.assoc_of.contains_key(&def)
            && !cx.assoc_bounds_done.contains_key(&def)
        {
            cx.trait_assoc_bounds(def)?;
        }
    }
    if cx.semantics {
        cx.anon.headers_done = true;
        for def in k.own_defs().filter(|&def| sourced(def)) {
            if matches!(k.defs[def as usize].kind, DefKind::Struct | DefKind::Enum) {
                cx.check_defaults(def)?;
            }
        }
    }
    cx.check_header_conflicts()?;
    let declared = check_declarations(&mut cx);
    cx.conflict_first(declared)?;
    cx.collect_on_move();
    cx.check_const_param_types()?;
    signatures(
        &cx.out.types,
        &cx.out.def_ty,
        &|file, node, ns| cx.reference(file, node, ns),
        &|def| cx.out.fn_features.contains_key(&def),
        &|self_def| cx.self_info(self_def).map(|info| info.template),
    )?;
    cx.normalize_selfs();
    if !cx.semantics {
        cx.assume_decided_wheres();
    }
    let mut scratch = body::Scratch::default();
    // The semantic views lower some written types before every body
    // ([`prepass`]).
    if cx.semantics {
        cx.projected_fields = Some(cx.keeps_projected_fields());
        let bodies = prepass::annotated_bodies(&cx);
        prepass::annotation_pass(&mut cx, &mut scratch, &bodies);
        cx.end_annotation_pass();
    }
    // The printed views intern the by-value storage's field types
    // ([`storagefields`]): the aggregates' before the bodies, each
    // function's after its body.
    let mut storage = (types_view || (semantics && !constants)).then(|| cx.begin_storage_walk());
    // A source core's plain types view lists its bodies' proofs and
    // generalized regions as the semantic view does
    // (`actual-constructor-bound`); the region checks still read their
    // uses ([`Cx::records_uses`]).
    let proved = cx.types_view && cx.source_core();
    cx.semantics |= proved;
    // Item initializers are typed after the function bodies (the
    // semantic view's type order), but the reference reports its bodies'
    // errors in definition order: a body's error yields to an earlier
    // initializer's.
    let initializers = |cx: &mut Cx<'_>, scratch: &mut body::Scratch, end: u32| -> TResult<()> {
        for def in (k.own_defs().take_while(|&def| def < end)).filter(|&def| sourced(def)) {
            // A required trait constant has no initializer.
            if matches!(k.defs[def as usize].kind, DefKind::Const | DefKind::Static)
                && !cx.anon.checked.contains_key(&def)
                && !(cx.out.traits.member_of.contains_key(&def) && !cx.const_has_value(def))
            {
                cx.out.library_types.body = cx.out.types.len() as u32;
                body::check_initializer(cx, scratch, def)?;
                cx.anon.checked.insert(def, ());
            }
        }
        Ok(())
    };
    for def in k.own_defs().filter(|&def| sourced(def)) {
        cx.out.library_types.body = cx.out.types.len() as u32;
        cx.leaks.next = def;
        let typed = (cx.out.functions.len(), cx.out.closures.recs.len());
        let checked = match k.defs[def as usize].kind {
            // A foreign function has no body.
            DefKind::Function if k.foreign.contains_key(&def) => Ok(()),
            // A required trait method has no body.
            DefKind::Function
                if cx.out.traits.member_of.contains_key(&def) && !cx.has_body(def) =>
            {
                Ok(())
            }
            // Nor does a declared intrinsic.
            DefKind::Function if cx.bodiless_intrinsic(def) => Ok(()),
            // An auto trait proof may have checked one.
            DefKind::Function if cx.leaks.early.contains_key(&def) => Ok(()),
            DefKind::Function => cx.check_leaking(&mut scratch, def),
            // A const argument's evaluation may have checked one.
            DefKind::Const | DefKind::Static | DefKind::Enum
                if cx.anon.checked.contains_key(&def) =>
            {
                Ok(())
            }
            DefKind::Enum => {
                let checked = body::check_discriminants(&mut cx, &mut scratch, def);
                cx.anon.checked.insert(def, ());
                checked
            }
            _ => Ok(()),
        };
        if checked.is_ok()
            && k.defs[def as usize].kind == DefKind::Function
            && let Some(walk) = storage.as_mut()
        {
            cx.walk_body_storage(def, typed, walk);
        }
        if let Err(error) = checked {
            initializers(&mut cx, &mut scratch, def)?;
            return Err(error);
        }
    }
    initializers(&mut cx, &mut scratch, k.defs.len() as u32)?;
    cx.semantics = semantics;
    cx.out.library_types.body = NONE;
    cx.check_waiting_results()?;
    if let Some(error) = cx.deferred_callable.take() {
        return Err(error);
    }
    if !cx.leaks.early.is_empty() {
        // Functions keep their definition order.
        cx.out.functions.sort_by_key(|f| f.def);
        cx.out.opaques.body_results.sort_by_key(|r| r.0);
    }
    // The largest body's scratch is not live during the fact sort.
    drop(scratch);
    if cx.semantics {
        cx.final_eval_proofs();
    }
    if cx.anon.early.take().is_some() {
        // Initializers keep their definition order.
        cx.out.initializers.sort_by_key(|init| init.def);
    }
    cx.out
        .facts
        .sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.rank().cmp(&b.1.rank())));
    cx.anon.facts_sorted = true;
    // Closures' captures and kinds follow every body's typing.
    cx.analyze_captures()?;
    cx.resolve_const_uses()?;
    let mut solved = cx.discriminants()?;
    cx.check_inline_constants()?;
    cx.evaluate_const_uses(&mut solved)?;
    cx.finish_pattern_ranges(&mut solved)?;
    cx.expand_pattern_constants(&mut solved)?;
    cx.operand_values(&mut solved);
    // The eager pass leaves a method call to the demand that reads it,
    // which the constants view is.
    cx.anon.facts_sorted = constants;
    cx.evaluate_initializers(&mut solved)?;
    // The semantic views const-check inline constants but never run
    // them (the reference: `pub fn f() -> u8 { const { 1u8 / 0 } }`
    // prints its tables; LowIR and the constants view reject it).
    if !semantics || constants {
        cx.evaluate_inline_constants(&mut solved)?;
    }
    if constants {
        cx.out.constants = Some(Box::new(cx.collect_constants(&mut solved)));
    }
    drop(solved);
    if !semantics {
        let functions = cx.out.functions.len();
        for at in 0..functions + cx.out.initializers.len() {
            let def = match at.checked_sub(functions) {
                None => cx.out.functions[at].def,
                Some(at) => cx.out.initializers[at].def,
            };
            // Of the initializers, only an associated constant's has an
            // owner whose bounds imply any.
            if at >= functions && !cx.has_owner(def) {
                continue;
            }
            let mut implied = cx.implied_outlives(def);
            cx.normal_implied_bounds(def, &mut implied);
            if !implied.is_empty() {
                cx.out.implied_outlives.insert(def, implied);
            }
        }
    }
    // The body lints report the bodies' unsafety, which precedes the
    // errors of the checks that remain ([`foreign::UnsafeReport`]).
    let unsafety = std::mem::take(&mut cx.unsafety.report);
    let mut queue = unsafety.queue(&cx.out.functions, &cx.out.initializers);
    match finish_crate(&mut cx, semantics) {
        Ok(mut out) => {
            drop(queue);
            out.unsafety = unsafety;
            Ok((out, witness::Held::of(cx, expanded)))
        }
        Err(error) => {
            queue.through(u32::MAX, unsafe_lints, |e| {
                TypeError::new(e.file, e.offset, e.message)
            })?;
            Err(error)
        }
    }
}

/// [`check_crate`]'s declarations from the signatures through the
/// trait uses. An equality conflict a function or aggregate defers
/// ([`Cx::check_equality_conflicts`]) waits for the projection uses that
/// precede it; any other error before them reports it instead
/// ([`Cx::conflict_first`]).
fn check_declarations(cx: &mut Cx<'_>) -> TResult<()> {
    let k = cx.k;
    let sourced = |def: u32| k.defs[def as usize].file != NONE;
    if cx.semantics {
        cx.deferred_contracts = Some(Vec::new());
    }
    cx.check_contract_declarations()?;
    if cx.lists_source_constants() {
        cx.impl_members_first()?;
    }
    for def in k.own_defs().filter(|&def| sourced(def)) {
        match k.defs[def as usize].kind {
            DefKind::Function if cx.drops.members.contains_key(&def) => {
                cx.drop_method_signature(def)?;
            }
            DefKind::Function
                if cx.out.inherent.members.contains_key(&def)
                    && cx.out.def_ty[def as usize] == NONE =>
            {
                cx.inherent_member(def)?
            }
            // A language item's member may be declared already.
            DefKind::Function if cx.lang_declared.contains_key(&def) => {}
            DefKind::Function if cx.out.traits.member_of.contains_key(&def) => {
                cx.trait_member(def)?
            }
            DefKind::Function if cx.out.traits.impl_member.contains_key(&def) => {
                cx.trait_impl_member(def)?;
            }
            // An early evaluation may have elaborated it ([`Cx::ready_function`]).
            DefKind::Function if cx.out.def_ty[def as usize] != NONE => {}
            DefKind::Function => {
                cx.declare_item_params(def)?;
                cx.early_fn_bounds(def)?;
                cx.function_signature(def)?;
            }
            DefKind::Alias if cx.out.traits.assoc_of.contains_key(&def) => {}
            DefKind::Alias if cx.out.traits.impl_assoc.contains_key(&def) => {
                cx.impl_assoc_def(def)?;
            }
            DefKind::Alias => {
                cx.alias_definition(def)?;
                if cx.out.inherent.types.contains_key(&def) {
                    cx.out.assoc.inherent_types.push(def);
                }
            }
            DefKind::Const | DefKind::Static => cx.ensure_item_type(def)?,
            _ => {}
        }
        cx.check_signature_conflicts(def)?;
    }
    cx.lower_deferred_contracts()?;
    // An alias's defaults follow every alias target: a default naming an
    // alias whose target uses it is that alias's recursion
    // (`default-queries/default-body-cycle`).
    for def in k.own_defs().filter(|&def| sourced(def)) {
        if k.defs[def as usize].kind == DefKind::Alias
            && !cx.out.traits.assoc_of.contains_key(&def)
            && !cx.out.traits.impl_assoc.contains_key(&def)
        {
            cx.check_defaults(def)?;
        }
    }
    // The aggregates' field types and constructors' function types follow
    // every other item type.
    if cx.semantics {
        let mut declared = Vec::new();
        for def in k.own_defs().filter(|&def| sourced(def)) {
            if matches!(k.defs[def as usize].kind, DefKind::Struct | DefKind::Enum) {
                // An aggregate an early evaluation read is elaborated.
                let fields = match cx.ready.early_fields.remove(&def) {
                    Some(fields) => fields,
                    None => cx.intern_fields_reversed(def),
                };
                declared.push((def, fields));
            }
        }
        cx.declaration_wf(&declared);
    } else if cx.types_view {
        // The types view interns them in the same order.
        for def in k.own_defs().filter(|&def| sourced(def)) {
            if matches!(k.defs[def as usize].kind, DefKind::Struct | DefKind::Enum)
                && !cx.ready.early_fields.contains_key(&def)
            {
                cx.intern_fields_reversed(def);
            }
        }
    }
    for def in k.own_defs().filter(|&def| sourced(def)) {
        match k.defs[def as usize].kind {
            DefKind::Struct | DefKind::Enum => cx.adt_fields(def)?,
            DefKind::Constructor | DefKind::Variant => cx.constructor_type(def)?,
            _ => {}
        }
    }
    cx.check_lane_limits()?;
    if cx.semantics {
        cx.callable_instances();
        if !cx.constants_view {
            cx.application_fields();
        }
        cx.elaborate_opaque_bounds();
    }
    cx.settle_tails();
    cx.check_const_wf()?;
    cx.check_early_uses()?;
    cx.infer_nominal()?;
    // The reference reports a field's trait obligations and a `Drop`
    // impl's before its lifetimes.
    if let Err(lifetimes) = cx.check_field_lifetimes(false) {
        cx.check_field_uses()?;
        cx.check_drop_impls()?;
        return Err(lifetimes);
    }
    let (nodrop, inexact) = cx.source_no_drop();
    cx.out.late_input = inexact.or_else(|| cx.discriminant_kind_inexact());
    cx.check_derives(nodrop)?;
    cx.check_field_uses()?;
    cx.check_signature_sizes()?;
    cx.check_drop_impls()?;
    cx.check_traits()?;
    cx.check_static_sync(false)?;
    cx.check_objects()?;
    cx.publish_verdicts();
    cx.check_headers()?;
    cx.trait_probes();
    // An impl's callable bounds constrain its parameters and condition
    // its selection, so they precede the impl checks.
    cx.collect_callable_bounds()?;
    cx.check_inherent_constrained()?;
    let declared = cx.out.types.len() as u32;
    cx.check_trait_impls()?;
    cx.declared_field_values(declared);
    cx.intern_family_definition_wf();
    cx.check_late_receivers()?;
    cx.check_static_sync(true)?;
    cx.register_source_drops();
    cx.check_async_drops()?;
    cx.check_deferred_wheres()?;
    cx.collect_fn_bounds()?;
    cx.check_const_lifetimes()?;
    cx.check_field_lifetimes(true)?;
    cx.check_owner_conflicts()?;
    cx.check_gat_requirements()?;
    cx.function_contracts();
    cx.record_header_outlives();
    cx.record_directives();
    cx.check_trait_uses()?;
    Ok(())
}

/// The crate checks after the bodies' typing and constant evaluation:
/// aggregate recursion, layouts, packed references, constant drops,
/// the semantic records and pattern coverage.
fn finish_crate(cx: &mut Cx<'_>, semantics: bool) -> TResult<Typed> {
    let k = cx.k;
    let generic = |def: u32| !cx.out.params_of(def).is_empty();
    if let Err(adt) = cx
        .out
        .records
        .check_generic_recursion(&cx.out.types, generic)
    {
        let a = cx.out.records.adts[adt as usize];
        let ast = &k.files[a.file as usize].ast;
        let offset = ast.node(NodeId::from_index(a.node)).span.lo;
        return Err(TypeError::new(a.file, offset, instances::RECURSIVE));
    }
    let mark = cx.out.types.listing_mark();
    if semantics {
        cx.place_let_rows();
        cx.out.erase_hidden();
    }
    // A defining body's signature names its opaque results' hidden
    // types, outside the semantic view's types.
    for at in 0..cx.out.functions.len() {
        let f = cx.out.functions[at];
        // The types view lists no signature naming a future's body
        // ([`capture::intern_late_calls`]).
        let future = cx.out.async_fns.get(&f.def).copied();
        if cx.types_view && future.is_some() {
            continue;
        }
        cx.out.functions[at].body_signature = cx.defining_signature(f.def, f.body_signature);
        if let Some(mut future) = future {
            future.body_value = cx.defining_signature(f.def, future.value);
            cx.out.async_fns.insert(f.def, future);
        }
    }
    // Declared projection fields read as their definitions from here on
    // (layouts, cleanup, lowering), like their instances'.
    cx.normalize_records(0);
    cx.with_records(|out| out.instantiate_own_records())?;
    cx.out.layout_only = mark.0 as u32..cx.out.types.len() as u32;
    if semantics {
        cx.out.types.unlist(mark);
    }
    let mut layouts = layout::compute(&cx.out.types, &cx.out.records, k)?;
    cx.prepare_imported_interior(&mut layouts, semantics)?;
    cx.check_packed_borrows(&layouts)?;
    let const_drops = cx.check_constant_drops(&layouts)?;
    // The semantic view's records serve only that view.
    if semantics {
        cx.collect_semantics()?;
        // The view's impl method contracts follow its records, which do
        // not print their types (the reference checks them).
        cx.out.contract_mark = Some(cx.out.types.mark());
        cx.record_view_contracts();
    }
    // The async drop helper's checks follow coverage.
    let helper = cx.check_async_helper();
    if cx.types_view {
        let rows = itemview::self_rows(k, &cx.out, [&cx.out.inherent.selfs, &cx.drops.selfs]);
        let mut nodes = itemview::self_segments(cx, &rows);
        nodes.extend(itemview::declared_nodes(cx));
        for (file, node, ty) in nodes {
            cx.set_node_type(file, node, ty);
        }
        cx.out.self_rows = rows;
    }
    let mut out = witness::release(cx);
    let inherent = std::mem::take(&mut out.inherent);
    for (&member, &self_def) in &inherent.members {
        if let Some(info) = inherent.selfs.get(&self_def) {
            out.inherent_headers.insert(member, info.template);
            out.inherent_impls.insert(member, self_def);
        }
    }
    out.inherent = inherent;
    out.param_names = generics::param_names(k, &out);
    callview::name_fn_params(out.semantic.fn_records, &mut out.param_names);
    out.layouts = layouts;
    out.const_drops = const_drops;
    coverage::check_crate(k, &mut out)?;
    out.late_input = out.late_input.or(helper?);
    capture::intern_late_calls(&mut out);
    if cx.types_view {
        out.destructor_rows = itemview::destructor_rows(k, &out, &cx.drops);
        out.param_names.written_fns = std::mem::take(&mut out.assoc.declared_fns);
        out.param_names.futures = out.future_numbers();
    }
    let mut visit_def_ty = |def: usize, ty: TyId| {
        // The published primitive constants have no record (the
        // reference's views print none).
        if ty != NONE && ty != ALIAS_OPEN && k.primitive_const_index(def as u32).is_none() {
            out.def_types.push((def as u32, ty));
            if let ty::TyKind::FnItem { targs, .. } = out.types.kind(ty)
                && targs != ty::List::EMPTY
            {
                out.param_names.fns.insert(def as u32, ty);
            }
        }
    };
    let (chunks, rem) = out.def_ty.as_chunks::<8>();
    for (ci, chunk) in chunks.iter().enumerate() {
        if (chunk[0] & chunk[1] & chunk[2] & chunk[3] & chunk[4] & chunk[5] & chunk[6] & chunk[7])
            == NONE
        {
            continue;
        }
        let base = ci * 8;
        for (j, &ty) in chunk.iter().enumerate() {
            visit_def_ty(base + j, ty);
        }
    }
    let rem_base = chunks.len() * 8;
    for (j, &ty) in rem.iter().enumerate() {
        visit_def_ty(rem_base + j, ty);
    }
    if !cx.types_view && !cx.semantics {
        out.settle_signatures();
    }
    out.close_imports();
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::{Bits, Fact, body::PFact};

    #[test]
    fn facts_are_compact() {
        assert_eq!(std::mem::size_of::<(u64, Fact)>(), 32);
        assert_eq!(std::mem::size_of::<(u32, PFact)>(), 20);
        // A pending trait goal: its commit group replaced the `top` flag.
        assert_eq!(std::mem::size_of::<super::solve::Goal>(), 48);
    }

    #[test]
    fn bits_round_trip() {
        for value in [0, 1, u128::MAX, 0x0123_4567_89ab_cdef_fedc_ba98_7654_3210] {
            assert_eq!(Bits::new(value).get(), value);
        }
    }
}
