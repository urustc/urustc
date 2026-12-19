//! Arena records retain typed arena links and packed slices.
//! No reference may span a demand that mutates a reachable record.
use super::ast_declarations_h::{FunctionBody, MemInitializer};
use super::ast_expressions_h::{Expr, LambdaExpr};
use super::ast_types_h::{Initializer, ParameterClause};
use super::entity_records_h::{
    BaseClass, ClassList, DataMember, Entity, FactState, VariableEntity,
};
use super::expression_facts_h::DemandList;
use super::gnu_builtins_h::GnuBuiltin;
use super::semantic_graph_h::Scope;
use super::semantic_types_h::Type;
use super::template_records_h::TemplateHead;
use super::token_kind_h::TokenKind;
use crate::compat::CppDefault;
use crate::compat::arena_link::{CStrLink, IdentityLink, Link, SameArenaLink};
use crate::compat::arena_slice::{PackedCellSlice, PackedRefSlice};
use crate::compat::bit_field::BitFlag;
use crate::compat::derived::EntityRecord;
use crate::compat::zeroed::Zeroed;
use std::cell::Cell;
use std::mem::MaybeUninit;

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct FunctionEffect(pub u8);
impl FunctionEffect {
    pub const Default: Self = Self(0);
    pub const ReadOnly: Self = Self(1);
    pub const ReadNone: Self = Self(2);
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CopyKind(pub u8);
impl CopyKind {
    pub const None: Self = Self(0);
    pub const CopyConstructor: Self = Self(1);
    pub const MoveConstructor: Self = Self(2);
    pub const CopyAssignment: Self = Self(3);
    pub const MoveAssignment: Self = Self(4);
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AllocationRole(pub u8);
impl AllocationRole {
    pub const None: Self = Self(0);
    pub const New: Self = Self(1);
    pub const NewArray: Self = Self(2);
    pub const Delete: Self = Self(3);
    pub const DeleteArray: Self = Self(4);
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct BuiltinFunction(pub u8);
impl BuiltinFunction {
    pub const None: Self = Self(0);
    pub const Abort: Self = Self(1);
    pub const Memcpy: Self = Self(2);
    pub const Memmove: Self = Self(3);
    pub const Strlen: Self = Self(4);
    pub const Unreachable: Self = Self(5);
    pub const Expect: Self = Self(6);
    pub const Trap: Self = Self(7);
    pub const Library: Self = Self(8);
    pub const Intrinsic: Self = Self(9);
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Intrinsic(pub u8);
impl Intrinsic {
    pub const IsFinite: Self = Self(0);
    pub const IsInf: Self = Self(1);
    pub const IsNan: Self = Self(2);
    pub const IsNormal: Self = Self(3);
    pub const FpClassify: Self = Self(4);
    pub const SignBit: Self = Self(5);
    pub const IsInfSign: Self = Self(6);
    pub const IsSignaling: Self = Self(7);
    pub const IsGreater: Self = Self(8);
    pub const IsGreaterEqual: Self = Self(9);
    pub const IsLess: Self = Self(10);
    pub const IsLessEqual: Self = Self(11);
    pub const IsLessGreater: Self = Self(12);
    pub const IsUnordered: Self = Self(13);
    pub const Nan: Self = Self(14);
    pub const NanSignaling: Self = Self(15);
    pub const Inf: Self = Self(16);
    pub const AddressOf: Self = Self(17);
    pub const BitReverse: Self = Self(18);
    pub const ByteSwap: Self = Self(19);
    pub const CountLeadingZeros: Self = Self(20);
    pub const CountTrailingZeros: Self = Self(21);
    pub const PopCount: Self = Self(22);
    pub const FindFirstSet: Self = Self(23);
    pub const GenericCountLeadingZeros: Self = Self(24);
    pub const GenericCountTrailingZeros: Self = Self(25);
    pub const GenericPopCount: Self = Self(26);
    pub const StdcBit: Self = Self(27);
    // Stack allocation. Bits 8 and above record the required byte alignment.
    pub const Alloca: Self = Self(28);
    pub const FrameAddress: Self = Self(29);
    pub const ReturnAddress: Self = Self(30);
    pub const VaStart: Self = Self(31);
    pub const VaEnd: Self = Self(32);
    pub const VaCopy: Self = Self(33);
    pub const Prefetch: Self = Self(34);
    pub const AssumeAligned: Self = Self(35);
    pub const Launder: Self = Self(36);
    pub const FltRounds: Self = Self(37);
    pub const ReadMxcsr: Self = Self(38);
    pub const WriteMxcsr: Self = Self(39);
    pub const ObjectSize: Self = Self(40);
    pub const MakeComplex: Self = Self(41);
    pub const ReduceAnd: Self = Self(42);
    pub const ReduceOr: Self = Self(43);
    pub const ReduceXor: Self = Self(44);
    pub const ReduceAdd: Self = Self(45);
    pub const ReduceMul: Self = Self(46);
    pub const ReduceMax: Self = Self(47);
    pub const ReduceMin: Self = Self(48);
    pub const VectorInit: Self = Self(49);
    pub const VectorExtract: Self = Self(50);
    pub const VectorInsert: Self = Self(51);
    pub const VectorShiftLeftBytes: Self = Self(52);
    pub const VectorShiftRightBytes: Self = Self(53);
    pub const VectorTruncate: Self = Self(54);
    pub const VectorSignMask: Self = Self(55);
    pub const VectorByteMinMax: Self = Self(56);
    pub const VectorAndNot: Self = Self(57);
    pub const VectorPack: Self = Self(58);
    pub const VectorPermute: Self = Self(59);
    pub const VectorLanewise: Self = Self(60);
    pub const VectorImmediate: Self = Self(61);
    pub const VectorUnpack: Self = Self(62);
    pub const VectorShiftLanes: Self = Self(63);
    pub const VectorShuffle: Self = Self(64);
    pub const VectorTernary: Self = Self(65);
    pub const VectorCarrylessMultiply: Self = Self(66);
    pub const VectorPermuteHalves: Self = Self(67);
    pub const AddOverflow: Self = Self(68);
    pub const SubOverflow: Self = Self(69);
    pub const MulOverflow: Self = Self(70);
    pub const AddCarry: Self = Self(71);
    pub const SubBorrow: Self = Self(72);
    pub const IsConstantEvaluated: Self = Self(73);
    pub const SourceFile: Self = Self(74);
    pub const SourceLine: Self = Self(75);
    pub const SourceFunction: Self = Self(76);
    pub const SourceColumn: Self = Self(77);
    pub const SourceLocationRecord: Self = Self(78);
    pub const AtomicLoadN: Self = Self(79);
    pub const AtomicLoad: Self = Self(80);
    pub const AtomicStoreN: Self = Self(81);
    pub const AtomicStore: Self = Self(82);
    pub const AtomicExchangeN: Self = Self(83);
    pub const AtomicExchange: Self = Self(84);
    pub const AtomicCompareExchangeN: Self = Self(85);
    pub const AtomicCompareExchange: Self = Self(86);
    pub const AtomicAddFetch: Self = Self(87);
    pub const AtomicSubFetch: Self = Self(88);
    pub const AtomicAndFetch: Self = Self(89);
    pub const AtomicOrFetch: Self = Self(90);
    pub const AtomicXorFetch: Self = Self(91);
    pub const AtomicNandFetch: Self = Self(92);
    pub const AtomicFetchAdd: Self = Self(93);
    pub const AtomicFetchSub: Self = Self(94);
    pub const AtomicFetchAnd: Self = Self(95);
    pub const AtomicFetchOr: Self = Self(96);
    pub const AtomicFetchXor: Self = Self(97);
    pub const AtomicFetchNand: Self = Self(98);
    pub const AtomicTestAndSet: Self = Self(99);
    pub const AtomicClear: Self = Self(100);
    pub const AtomicThreadFence: Self = Self(101);
    pub const AtomicSignalFence: Self = Self(102);
    pub const SyncBoolCompareSwap: Self = Self(103);
    pub const SyncValCompareSwap: Self = Self(104);
    pub const ElementwiseMinMax: Self = Self(105);
    pub const NondeterministicValue: Self = Self(106);
    pub const WasmMemorySize: Self = Self(107);
    pub const WasmMemoryGrow: Self = Self(108);
    pub const WasmFloatMinMax: Self = Self(109);
    pub const CoroDestroy: Self = Self(110);
    pub const CoroDone: Self = Self(111);
    pub const CoroNoop: Self = Self(112);
    pub const CoroPromise: Self = Self(113);
    pub const CoroResume: Self = Self(114);
    pub const AtomicIsLockFree: Self = Self(115);
    pub const ClassifyType: Self = Self(116);
    pub const ExtractReturnAddress: Self = Self(117);
}

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct DeductionGuideKind(pub u8);
impl DeductionGuideKind {
    pub const None: Self = Self(0);
    pub const Constructor: Self = Self(1);
    pub const TemplateConstructor: Self = Self(2);
    pub const Copy: Self = Self(3);
    pub const Declared: Self = Self(4);
}

#[repr(C)]
pub struct FunctionTemplateFacts {
    pub head: SameArenaLink<TemplateHead>,
    // Template arguments (`len` = argument count) and `aux` = the depth of the
    // instantiation that made the function (its definition's instantiation runs
    // one deeper).
    pub arguments: PackedRefSlice<Type, Cell<u32>>,
    pub pattern: SameArenaLink<FunctionEntity>,
    pub definition_type: Link<Type>,
    pub class_deduction_parameters: Cell<u32>,
    // A function template declared with a trailing return type: its
    // deduction substitutes the parameters before it (14.8.2p7).
    pub trailing_result: Cell<bool>,
    pub deduction_guide: Cell<DeductionGuideKind>,
}
const _: () = assert!(size_of::<FunctionTemplateFacts>() == urc_memory::host_layout(32, 48));
impl FunctionTemplateFacts {
    #[inline(always)]
    pub fn argument_count(&self) -> u32 {
        self.arguments.len()
    }

    #[inline(always)]
    pub fn argument_list(&self) -> &[&Type] {
        self.arguments.as_ref_slice()
    }

    #[inline(always)]
    pub fn depth(&self) -> u32 {
        self.arguments.aux.get()
    }

    #[inline(always)]
    pub fn set_depth(&self, depth: u32) {
        self.arguments.aux.set(depth);
    }
}
impl Zeroed for FunctionTemplateFacts {
    const ZEROED: Self = Self {
        head: SameArenaLink::null(),
        arguments: PackedRefSlice::empty(Cell::new(0)),
        pattern: SameArenaLink::null(),
        definition_type: Link::null(),
        class_deduction_parameters: Cell::new(0),
        trailing_result: Cell::new(false),
        deduction_guide: Cell::new(DeductionGuideKind::None),
    };
}
impl CppDefault for FunctionTemplateFacts {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
pub struct SubobjectInitFlags {
    pub forwards: Cell<bool>,
    pub designated: Cell<bool>,
}
impl Zeroed for SubobjectInitFlags {
    const ZEROED: Self = Self {
        forwards: Cell::new(false),
        designated: Cell::new(false),
    };
}

#[repr(C)]
pub struct SubobjectInit {
    // The direct base, or null for the member.
    pub base: Link<BaseClass>,
    pub member: Link<DataMember>,
    pub mem_initializer: Link<MemInitializer>,
    pub default_initializer: Link<Initializer>,
    pub constructor: crate::compat::arena_link::RefLink<FunctionEntity>,
    // An anonymous union's or struct's member object: the plan of its own
    // members, which are the class's members for initialization (9.5p5,
    // 12.6.2p2), one per member in declaration order. `aux` packs `forwards`
    // and `designated` (exact 64-byte record layout).
    pub inner: PackedCellSlice<SubobjectInit, SubobjectInitFlags>,
    // A defaulted assignment operator's subobject whose selected operator=
    // takes its class by value: the constructor that copy-initializes that
    // parameter from the source's subobject (12.8p28, 8.5p15, 5.2.2p4).
    pub parameter_copy: Link<FunctionEntity>,
}
const _: () = assert!(
    size_of::<SubobjectInit>() == urc_memory::host_layout(36, 64)
        && align_of::<SubobjectInit>() == size_of::<usize>()
);
impl SubobjectInit {
    #[inline(always)]
    pub fn forwards(&self) -> bool {
        self.inner.aux.forwards.get()
    }

    #[inline(always)]
    pub fn set_forwards(&self, value: bool) {
        self.inner.aux.forwards.set(value);
    }

    #[inline(always)]
    pub fn designated(&self) -> bool {
        self.inner.aux.designated.get()
    }

    #[inline(always)]
    pub fn set_designated(&self, value: bool) {
        self.inner.aux.designated.set(value);
    }

    #[inline(always)]
    pub fn inner_count(&self) -> u32 {
        self.inner.len()
    }

    #[inline(always)]
    pub fn inner_slice(&self) -> &[SubobjectInit] {
        self.inner.as_slice()
    }
}
impl Zeroed for SubobjectInit {
    const ZEROED: Self = Self {
        base: Link::null(),
        member: Link::null(),
        mem_initializer: Link::null(),
        default_initializer: Link::null(),
        constructor: Link::null(),
        inner: PackedCellSlice::empty(SubobjectInitFlags::ZEROED),
        parameter_copy: Link::null(),
    };
}
impl CppDefault for SubobjectInit {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
pub struct FunctionFields {
    // The printed name (a constructor's class name, `~C`, `operator+`).
    pub label: CStrLink,
    pub defined: Cell<bool>,
    // A function template: distinct from functions of the same signature
    // (14.5.6.1); PA6 does not merge template redeclarations.
    pub templated: Cell<bool>,
    pub member: Cell<bool>,
    pub is_virtual: Cell<bool>,
    pub constructor: Cell<bool>,
    pub destructor: Cell<bool>,
    // Defined as deleted (8.4.3): any reference but a declaration is
    // ill-formed.
    pub deleted: Cell<bool>,
    // A special member function that is trivial (12.1p5, 12.4p5): it runs
    // no code of its own and is not emitted.
    pub trivial: Cell<bool>,
    // The canonical function type with a void return type (for a conversion
    // function, whose name includes it, with its conversion type; for a
    // function template, whose signature includes it, 1.3.18, with its
    // return type), as declarations compare types (see
    // Analyzer::declared_type): functions of one name in one scope with
    // equal signatures are one function (13.1), and function templates with
    // equal signatures and equivalent template heads one template
    // (14.5.6.1p4), so redeclaration matching is a lookup by this identity.
    pub signature: Link<Type>,
    // The function scope of the definition.
    pub scope: SameArenaLink<Scope>,
    // A static member function (no implicit object parameter, 9.4.1).
    pub is_static: Cell<bool>,
    pub is_constexpr: Cell<bool>,
    // Implicitly declared (a special member function, 12p1).
    pub implicit: Cell<bool>,
    // Defined in its class's member-specification, or constexpr: a
    // definition a unit emits only when odr-used.
    pub inline_member: Cell<bool>,
    // A constructor declared explicit (12.3.1), and a special member
    // function defaulted on its first declaration (8.4.2p4: not
    // user-provided).
    pub is_explicit: Cell<bool>,
    pub defaulted: Cell<bool>,
    // GNU noinline: calls are never expanded inline.
    pub no_inline: Cell<bool>,
    // Declared with an exception-specification (a destructor without one
    // is as non-throwing as its subobjects' destructors, 12.4p3).
    pub exception_spec: Cell<bool>,
    // Semantics mode: the definition's body, the default arguments of the
    // parameters (null entries for none; the array is null when no
    // declaration gave one; `aux` holds `vtable_slot`), and the functions the
    // definition odr-uses. The published body stays stationary, including
    // across republication.
    pub body: IdentityLink<FunctionBody>,
    pub default_arguments: PackedCellSlice<Link<Expr>, Cell<u32>>,
    pub demands: Link<DemandList>,
    pub last_demand: SameArenaLink<DemandList>,
    // The demand list that last recorded this function (by epoch), and its
    // node there; the overload resolution that last took it as a candidate.
    pub demand_mark: Cell<u32>,
    pub candidate_mark: Cell<u32>,
    pub demand_node: Link<DemandList>,
    // Semantics mode: the parameter clause of the latest declaration (its
    // parameter names); a function template's parameter scope; a
    // specialization's template.
    pub parameters: Link<ParameterClause>,
    pub template_parameters: SameArenaLink<Scope>,
    pub primary: SameArenaLink<FunctionEntity>,
    // The classes whose friend declarations name it: through them an
    // otherwise invisible friend is found by argument-dependent lookup
    // (3.4.2p4).
    pub befriending: SameArenaLink<ClassList>,
    // Linkage facts of the first declaration (3.5p3-p4, 7.5); declared
    // inline (7.1.2), constexpr (7.1.5p2) or defined in its class (9.3p2);
    // a non-throwing exception specification (15.4p12: `throw()`,
    // `noexcept`, `noexcept(true)`).
    pub internal_linkage: Cell<bool>,
    pub c_linkage: Cell<bool>,
    pub is_inline: Cell<bool>,
    pub nothrow: Cell<bool>,
    pub builtin: Cell<BuiltinFunction>,
    // The registry entry a builtin was declared from.
    pub gnu_builtin: Cell<GnuBuiltin>,
    pub builtin_variant: Cell<u8>,
    // Its own class declaration has public access. Inherited constructors
    // continue to use the originating declaration.
    pub public_special_access: Cell<bool>,
    // A VectorLanewise builtin's: its shapes, and whether it is a scalar form.
    pub builtin_shapes: CStrLink,
    pub builtin_scalar: Cell<bool>,
    pub builtin_masked: Cell<bool>,
    // An operator function (13.5): its operator and array form. A literal
    // operator (13.5.8) is no operator function: its operator_token is
    // KW_OPERATOR (see IsLiteralOperator).
    pub is_operator: Cell<bool>,
    pub operator_token: Cell<TokenKind>,
    pub operator_array: Cell<bool>,
    // PA29's rare facts, a bit each: GNU always_inline, whose calls in this
    // unit run this unit's body (see ProgramLowering::inline_copy); a hosted
    // GNU inline wrapper of a reserved builtin this compiler lacks
    // (FunctionBody::reserved_call), whose statements holding such a call
    // are only name-checked and whose emission is an error (see
    // Analyzer::define_function); Clang's
    // exclude_from_explicit_instantiation: explicit instantiations of its
    // class do not cover it, each unit using it instantiates and emits it
    // (see Analyzer::InstantiationSuppressed); GNU gnu_inline selects
    // inline-only linkage in C++ and GNU89 semantics in C.
    // bit 0: always_inline
    // bit 1: unanalyzed_body
    // bit 2: excluded_instantiation
    // bit 3: gnu_inline
    // Clang overloadable declarations use a signature-specific symbol.
    // bit 4: overloadable
    // bit 5: unavailable
    // A C file-scope declaration with extern or without inline (6.7.4).
    // bit 6: c_external_definition
    // bit 7: c_extern_inline_definition
    // bit 8: c_definition_required
    // GNU used: an object-emission root.
    // bit 9: used
    // [[noreturn]] or GNU noreturn on any declaration: its calls do not
    // return (LowIR's return=noreturn).
    // bit 10: noreturn
    // A C-linkage function whose first declaration, non-throwing, is in a
    // system header (see Analyzer::check_redeclared_exceptions).
    // bit 11: system_nothrow
    // A function of the unit overrides it.
    // bit 12: has_overrider
    // Optional raw assembly body; the assembly owns its ABI entry and exit.
    // bit 13: naked
    // C++20 immediate function, evaluated during semantics.
    // bit 14: is_consteval
    // The C++ bit-fields above share one unit (see compat::bit_field).
    pub(super) bits: Cell<u16>,
    // A noexcept-specification's constant expression waits for its first
    // need (Analyzer::function_nothrow, which holds it; `nothrow` is false
    // until then).
    pub noexcept_pending: Cell<bool>,
    // Odr-used (3.2p2): its definition is instantiated by the unit's end
    // whether or not a unit emits it (14.7.1p3, 14.6.4.1p8; queued once,
    // see Analyzer::odr_use).
    pub definition_demanded: Cell<bool>,
    // It overrides a function of a base outside the primary chain (whose
    // table it would share).
    pub overrides_other_base: Cell<bool>,
    // A block-scope declaration: the function of the enclosing namespace
    // an earlier declaration there declared, which it denotes (3.5p6).
    pub denotes: SameArenaLink<FunctionEntity>,
    // An inheriting constructor (12.9): the base constructor it inherits.
    pub inherited: crate::compat::arena_link::RefLink<FunctionEntity>,
    // Semantics mode, a constructor: its subobjects' initializations in
    // initialization order, once its definition (or the implicit one's
    // first odr-use) is analyzed. `aux` holds `lookup_mark` (the function set
    // lookup last united it into), preserving the 296-byte
    // record size.
    pub inits: PackedCellSlice<SubobjectInit, Cell<u32>>,
    // Which copy or move special member it is, once its class completes.
    pub copy_kind: Cell<CopyKind>,
    // Explicitly defaulted (8.4.2): its definition is the implicit one's,
    // synthesized where it is defined (out of its class: not inline).
    pub synthesized: Cell<bool>,
    // A conversion function (12.3.2): its result type is its conversion
    // type.
    pub conversion: Cell<bool>,
    pub allocation: Cell<AllocationRole>,
    // Selected position of std::align_val_t, or zero for an unaligned form.
    pub alignment_parameter: Cell<u8>,
    // Declared with a placeholder return type (the course's extension,
    // C++14's 7.1.6.4): every declaration uses it (p13), even once its
    // definition's return statements deduced the type.
    pub placeholder_result: Cell<bool>,
    // Its body (a lambda's or a local class member's) names a block-scope
    // static of an enclosing function, or holds one that does: that
    // function's lowering makes the static's global (see
    // ProgramLowering::demand_entry).
    pub names_enclosing_statics: Cell<bool>,
    // GNU pure and const (pa28): the strongest call effect its declarations
    // state (a function template's specializations take the template's).
    pub effects: Cell<FunctionEffect>,
    pub returns_nonnull: Cell<bool>,
    pub noalias_result: Cell<bool>,
    pub cold: Cell<bool>,
    // An inheriting constructor that is the full form of the constructor
    // it inherits through its bases' inheriting constructors (no trailing
    // default argument omitted: the one the hosts declare, P0136, which
    // Itanium 5.1.4.3 names CI1/CI2 of that constructor's class; see
    // SemanticGraph::inherited_root). Set when sema declares it.
    pub inherits_full: Cell<bool>,
    // An inherited constructor forwards through a virtual base on its path.
    pub inherits_virtual: Cell<bool>,
    // A friend definition supplied a default argument. It must be the only
    // reachable declaration of this function or template.
    pub friend_defaults: Cell<bool>,
    // Its construction plan selects an initializer with a temporary reference.
    pub temporary_reference_initializer: Cell<bool>,
    // The declaration ordinal where its definition is (a template's
    // definition context, 14.6.4.2; see Analyzer::definition_point).
    pub definition_ordinal: Cell<u32>,
    // 1 + where its definition's declaration starts (a unit location; an
    // instantiation's is its definition's; 0 for none, an implicit
    // member's): its debug location (lowir.md "Debug Locations").
    pub definition_location: Cell<u32>,
    // A delegating constructor (12.6.2p6): its mem-initializer and the
    // target constructor it selects (the plan then has no subobjects).
    pub delegation: Link<MemInitializer>,
    pub delegate: Link<FunctionEntity>,
    // Templates: an instantiated function (see `templ`), named by an
    // explicit instantiation definition (14.7.2p8-p9), and the state of its
    // definition's instantiation.
    pub instantiated: Cell<bool>,
    pub explicit_instantiation: Cell<bool>,
    // Named by an explicit instantiation declaration (14.7.2p10): its
    // implicit instantiation is suppressed unless it is inline.
    pub extern_instantiation: Cell<bool>,
    // Declared by `template<>` (14.7.3): a function template's
    // specialization or an instance's member whose definition is its own.
    pub explicit_specialization: Cell<bool>,
    pub instantiation: Cell<FactState>,
    // Semantics mode, a virtual function (10.3): declared pure (10.4p2),
    // with the virt-specifiers override and final (9.2p9, 10.3p4-p5) (its
    // slot is `vtable_slot`).
    pub pure: Cell<bool>,
    pub is_override: Cell<bool>,
    pub is_final: Cell<bool>,
    // The function it overrides in its class's primary base chain, whose
    // slot it takes (10.3p2; null when it introduces its own).
    pub overridden: crate::compat::arena_link::RefLink<FunctionEntity>,
    // Templates: an instantiated function (a function template
    // specialization, `primary` its template, or a member of a class
    // specialization) is emitted where odr-used from its template's
    // definition, whose body is copied and analyzed once on demand
    // (`instantiation`); its template facts (null for none).
    pub templ: SameArenaLink<FunctionTemplateFacts>,
}
// The C++ size: its bit-fields share one unit (`bits`), so every arena
// request for the record, and the reserved-bytes counter, match the C++.
pub type FunctionEntity = EntityRecord<Entity, FunctionFields>;
const _: () = assert!(size_of::<FunctionEntity>() == urc_memory::host_layout(188, 288));
impl FunctionFields {
    #[inline(always)]
    pub fn requires_receiver(&self) -> bool {
        self.member.get() && (!self.is_static.get() || self.explicit_object().get())
    }

    /// The first written parameter supplies the receiver. Such a member
    /// uses the ordinary function ABI and has no implicit this pointer.
    #[inline(always)]
    pub fn explicit_object(&self) -> BitFlag<'_, u16> {
        BitFlag::new(&self.bits, 15)
    }

    #[inline(always)]
    pub fn always_inline(&self) -> BitFlag<'_, u16> {
        BitFlag::new(&self.bits, 0)
    }

    #[inline(always)]
    pub fn unanalyzed_body(&self) -> BitFlag<'_, u16> {
        BitFlag::new(&self.bits, 1)
    }

    #[inline(always)]
    pub fn excluded_instantiation(&self) -> BitFlag<'_, u16> {
        BitFlag::new(&self.bits, 2)
    }

    #[inline(always)]
    pub fn gnu_inline(&self) -> BitFlag<'_, u16> {
        BitFlag::new(&self.bits, 3)
    }

    #[inline(always)]
    pub fn overloadable(&self) -> BitFlag<'_, u16> {
        BitFlag::new(&self.bits, 4)
    }

    #[inline(always)]
    pub fn unavailable(&self) -> BitFlag<'_, u16> {
        BitFlag::new(&self.bits, 5)
    }

    #[inline(always)]
    pub fn c_external_definition(&self) -> BitFlag<'_, u16> {
        BitFlag::new(&self.bits, 6)
    }

    #[inline(always)]
    pub fn c_extern_inline_definition(&self) -> BitFlag<'_, u16> {
        BitFlag::new(&self.bits, 7)
    }

    #[inline(always)]
    pub fn c_definition_required(&self) -> BitFlag<'_, u16> {
        BitFlag::new(&self.bits, 8)
    }

    #[inline(always)]
    pub fn used(&self) -> BitFlag<'_, u16> {
        BitFlag::new(&self.bits, 9)
    }

    #[inline(always)]
    pub fn noreturn(&self) -> BitFlag<'_, u16> {
        BitFlag::new(&self.bits, 10)
    }

    #[inline(always)]
    pub fn system_nothrow(&self) -> BitFlag<'_, u16> {
        BitFlag::new(&self.bits, 11)
    }

    #[inline(always)]
    pub fn has_overrider(&self) -> BitFlag<'_, u16> {
        BitFlag::new(&self.bits, 12)
    }

    #[inline(always)]
    pub fn naked(&self) -> BitFlag<'_, u16> {
        BitFlag::new(&self.bits, 13)
    }

    #[inline(always)]
    pub fn is_consteval(&self) -> BitFlag<'_, u16> {
        BitFlag::new(&self.bits, 14)
    }

    /// Default arguments for each parameter, or `None` when no declaration
    /// supplied a default argument.
    #[inline(always)]
    pub fn default_arguments_slice(&self) -> Option<&[Link<Expr>]> {
        self.default_arguments.as_opt_slice()
    }

    /// Virtual table slot once the class completes (stored inline in
    /// `default_arguments.aux`).
    #[inline(always)]
    pub fn vtable_slot(&self) -> u32 {
        self.default_arguments.aux.get()
    }

    #[inline(always)]
    pub fn set_vtable_slot(&self, slot: u32) {
        self.default_arguments.aux.set(slot);
    }

    /// The function set lookup last united it into (stored inline in `inits.aux`).
    #[inline(always)]
    pub fn lookup_mark(&self) -> u32 {
        self.inits.aux.get()
    }

    #[inline(always)]
    pub fn set_lookup_mark(&self, mark: u32) {
        self.inits.aux.set(mark);
    }

    #[inline(always)]
    pub fn init_count(&self) -> u32 {
        self.inits.len()
    }

    #[inline(always)]
    pub fn init_slice(&self) -> &[SubobjectInit] {
        self.inits.as_slice()
    }

    #[inline(always)]
    pub fn init_opt_slice(&self) -> Option<&[SubobjectInit]> {
        self.inits.as_opt_slice()
    }
}

#[repr(C)]
pub struct Capture {
    pub entity: Link<Entity>,
    pub member: Link<VariableEntity>,
    pub constructor: crate::compat::arena_link::RefLink<FunctionEntity>,
    pub initializer: Link<Initializer>,
}
const _: () = assert!(
    size_of::<Capture>() == 4 * size_of::<usize>() && align_of::<Capture>() == size_of::<usize>()
);
impl Zeroed for Capture {
    const ZEROED: Self = Self {
        entity: Link::null(),
        member: Link::null(),
        constructor: Link::null(),
        initializer: Link::null(),
    };
}
impl CppDefault for Capture {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
pub struct ClosureCaptureFlags {
    pub member_context: Cell<bool>,
    // A captureless lambda's (5.1.2p6): its conversion function and the
    // function it yields are declared where first needed.
    pub convertible: Cell<bool>,
}
impl Zeroed for ClosureCaptureFlags {
    const ZEROED: Self = Self {
        member_context: Cell::new(false),
        convertible: Cell::new(false),
    };
}

#[repr(C)]
pub struct ClosureFacts {
    pub call: SameArenaLink<FunctionEntity>,
    pub conversion: Link<FunctionEntity>,
    pub invoker: Link<FunctionEntity>,
    pub this_member: Link<VariableEntity>,
    pub this_constructor: crate::compat::arena_link::RefLink<FunctionEntity>,
    pub captures: PackedCellSlice<Capture, ClosureCaptureFlags>,
    // A member_context closure's Itanium 5.1.8 context: the data member
    // whose default member initializer holds the lambda, or the member
    // function whose default argument for parameter `default_argument`
    // does; its number among that context's closures of its lambda-sig
    // (null context: the class's member-specification at large).
    pub context: Link<Entity>,
    pub default_argument: Cell<u32>,
    pub context_number: Cell<u16>,
    // Its number among its scope's closures of its lambda-sig as Itanium
    // 5.1.8 counts them, an ellipsis (z) being one of the lambda-sig's
    // types; the class's local_discriminator counts the course's sequence,
    // where `(...)` and `()` share one (see Analyzer::number_closure).
    pub closure_number: Cell<u16>,
    // A templated lambda (C++20's, hosted compilations): its expression,
    // whose call operator `call` is a member function template.
    pub lambda: Link<LambdaExpr>,
    // The function whose body holds the lambda (null outside one) and the
    // expression's token anchors (LambdaExpr::clause_token, body_token).
    pub enclosing: crate::compat::arena_link::RefLink<FunctionEntity>,
    pub clause_token: Cell<u32>,
    pub body_token: Cell<u32>,
}
const _: () = assert!(
    size_of::<ClosureFacts>() == urc_memory::host_layout(60, 96)
        && align_of::<ClosureFacts>() == size_of::<usize>()
);
impl ClosureFacts {
    #[inline(always)]
    pub fn capture_count(&self) -> u32 {
        self.captures.len()
    }

    #[inline(always)]
    pub fn capture_slice(&self) -> &[Capture] {
        self.captures.as_slice()
    }

    #[inline(always)]
    pub fn member_context(&self) -> bool {
        self.captures.aux.member_context.get()
    }

    #[inline(always)]
    pub fn set_member_context(&self, value: bool) {
        self.captures.aux.member_context.set(value);
    }

    #[inline(always)]
    pub fn convertible(&self) -> bool {
        self.captures.aux.convertible.get()
    }

    #[inline(always)]
    pub fn set_convertible(&self, value: bool) {
        self.captures.aux.convertible.set(value);
    }
}
impl Zeroed for ClosureFacts {
    const ZEROED: Self = Self {
        call: SameArenaLink::null(),
        conversion: Link::null(),
        invoker: Link::null(),
        this_member: Link::null(),
        this_constructor: Link::null(),
        captures: PackedCellSlice::empty(ClosureCaptureFlags::ZEROED),
        context: Link::null(),
        default_argument: Cell::new(0),
        context_number: Cell::new(0),
        closure_number: Cell::new(0),
        lambda: Link::null(),
        enclosing: Link::null(),
        clause_token: Cell::new(0),
        body_token: Cell::new(0),
    };
}
impl CppDefault for ClosureFacts {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

pub fn HeadOf(function: &FunctionEntity) -> *mut TemplateHead {
    if let Some(templ) = function.templ.get() {
        templ.head.ptr()
    } else {
        std::ptr::null_mut()
    }
}

#[inline(always)]
pub(super) fn head_ref(function: &FunctionEntity) -> Option<&TemplateHead> {
    function.templ.get().and_then(|templ| templ.head.get())
}

pub fn ArgumentsOf(function: &FunctionEntity) -> *const *const Type {
    if let Some(templ) = function.templ.get() {
        templ.arguments.as_ptr()
    } else {
        std::ptr::null()
    }
}

#[inline(always)]
pub(super) fn arguments_slice(function: &FunctionEntity) -> &[&Type] {
    function
        .templ
        .get()
        .map_or(&[], FunctionTemplateFacts::argument_list)
}

fn pattern_link(function: &FunctionEntity) -> Option<&SameArenaLink<FunctionEntity>> {
    function.templ.get().map(|templ| &templ.pattern)
}

#[inline(always)]
pub(super) fn pattern_node<'id>(
    function: crate::compat::arena_h::ArenaNode<'id, FunctionEntity>,
) -> Option<crate::compat::arena_h::ArenaNode<'id, FunctionEntity>> {
    function
        .get_same_link(|f| &f.templ)
        .and_then(|t| t.get_same_link(|t| &t.pattern))
}

pub fn PatternOf(function: &FunctionEntity) -> *mut FunctionEntity {
    pattern_link(function).map_or(std::ptr::null_mut(), SameArenaLink::ptr)
}

pub(super) fn pattern_view(function: &FunctionEntity) -> Option<&FunctionEntity> {
    pattern_link(function).and_then(SameArenaLink::get)
}

#[inline(always)]
pub(super) fn pattern_ref(function: &FunctionEntity) -> Option<&FunctionEntity> {
    pattern_view(function)
}

pub fn InlineOnlyDefinition(function: &FunctionEntity, c_source: bool) -> bool {
    if c_source {
        return function.is_inline.get()
            && !function.internal_linkage.get()
            && if function.gnu_inline().get() {
                function.c_extern_inline_definition().get()
            } else {
                !function.c_external_definition().get()
            };
    }
    if function.gnu_inline().get()
        || function
            .primary
            .get()
            .is_some_and(|primary| primary.gnu_inline().get())
    {
        return true;
    }
    pattern_link(function)
        .and_then(SameArenaLink::get)
        .is_some_and(|pattern| pattern.gnu_inline().get())
}

pub fn UsesFunctionBody(function: &FunctionEntity) -> bool {
    !function.defaulted.get()
        || (function.is_operator.get()
            && super::token_kind_h::IsComparisonOperatorToken(function.operator_token.get()))
}

pub const kLiteralOperatorPrefix: &[u8; 12] = b"operator\"\" \0";

pub fn IsLiteralOperator(function: &FunctionEntity) -> bool {
    !function.is_operator.get() && function.operator_token.get() == TokenKind::KW_OPERATOR
}

pub fn IgnoredByOverloadResolution(function: &FunctionEntity) -> bool {
    function.deleted.get()
        && function.defaulted.get()
        && (function.copy_kind.get() == CopyKind::MoveConstructor
            || function.copy_kind.get() == CopyKind::MoveAssignment)
}

// ExprFacts::value bit above the intrinsic and implied memory-order bytes.
pub const kAtomicRuntimeCall: u64 = 1u64 << 16;
pub const kAtomicBufferedCall: u64 = 1u64 << 17;
