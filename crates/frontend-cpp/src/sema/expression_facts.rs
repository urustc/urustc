//! Facts and shared conversions belong to the semantic arena. Typed arena links
//! and tagged cells preserve graph identities and strict pointer provenance
//! without borrowing records across analysis demands.
use super::ast_expressions_h::Expr;
use super::coroutine_records_h::CoroutineAwait;
use super::entity_records_h::Entity;
use super::function_records_h::FunctionEntity;
use super::semantic_graph_h::FunctionList;
use super::semantic_types_h::Type;
use crate::compat::arena_h::{ArenaNode, InArena, MonotonicArena};
use crate::compat::arena_link::{IdentityLink, Link, SameArenaLink, TaggedWordCell, ValueLink};
use crate::compat::derived::GraphRef;
use crate::compat::node::{DraftVal, Node, OptChild};
use crate::compat::zeroed::Zeroed;
use crate::compat::{BadAlloc, CppDefault};
use std::cell::Cell;
use std::mem::MaybeUninit;

// 3.10p1.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ValueCategory(pub u8);
impl ValueCategory {
    pub const PRValue: Self = Self(0);
    pub const LValue: Self = Self(1);
    pub const XValue: Self = Self(2);
}
impl Zeroed for ValueCategory {
    const ZEROED: Self = Self::PRValue;
}

// The first step of a standard conversion sequence (13.3.3.1.1).
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct LvalueTransform(pub u8);
impl LvalueTransform {
    pub const None: Self = Self(0);
    pub const LvalueToRvalue: Self = Self(1);
    pub const ArrayToPointer: Self = Self(2);
    pub const FunctionToPointer: Self = Self(3);
}

// The second step: a promotion or conversion (clause 4).
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ValueConversion(pub u8);
impl ValueConversion {
    pub const None: Self = Self(0);
    // 4.5, 4.6.
    pub const IntegralPromotion: Self = Self(1);
    pub const FixedEnumPromotion: Self = Self(2);
    pub const FloatingPromotion: Self = Self(3);
    // 4.7, 4.8, 4.9.
    pub const IntegralConversion: Self = Self(4);
    pub const FloatingConversion: Self = Self(5);
    pub const FloatingIntegral: Self = Self(6);
    pub const FunctionPointer: Self = Self(7);
    // 4.10: a null pointer constant to a pointer, member pointer or
    // std::nullptr_t; an object pointer to cv void*; a pointer to a derived
    // class to a pointer to its base (also a reference binding to a base
    // subobject, 13.3.3.1.4p1).
    pub const NullPointer: Self = Self(8);
    pub const PointerToVoid: Self = Self(9);
    pub const DerivedToBase: Self = Self(10);
    // 4.11p2: a pointer to member of a base class to a pointer to member
    // of a class derived from it (the null value stays null).
    pub const MemberToDerived: Self = Self(11);
    // 4.12: from an arithmetic or unscoped enumeration type, and from a
    // pointer, pointer to member or std::nullptr_t (which ranks below
    // other conversions, 13.3.3.2p4).
    pub const Boolean: Self = Self(12);
    pub const PointerBoolean: Self = Self(13);
    // GNU complex types: a real value to a complex type (its real part,
    // the imaginary part zero; ComplexReal rank), or a complex value to
    // another complex type part by part (Conversion rank; Promotion when
    // the parts promote, 4.5, 4.6).
    pub const Complex: Self = Self(14);
    pub const CPointer: Self = Self(15);
}

// 13.3.3.1.1 Table 12; a user-defined conversion sequence ranks below a
// standard one, an ellipsis conversion below all (13.3.3.2p2). GNU: a real
// value made complex ranks below every standard conversion (GCC and Clang
// prefer `f(int)` to `f(_Complex double)` for a double argument).
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ConversionRank(pub u8);
impl ConversionRank {
    pub const Exact: Self = Self(0);
    pub const Promotion: Self = Self(1);
    pub const Conversion: Self = Self(2);
    pub const ComplexReal: Self = Self(3);
    pub const CCompatible: Self = Self(4);
    pub const UserDefined: Self = Self(5);
    pub const Ellipsis: Self = Self(6);
    pub const CIncompatiblePointer: Self = Self(7);
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ConversionForm(pub u8);
impl ConversionForm {
    pub const Standard: Self = Self(0);
    // 8.5.3: a reference binds to the operand (directly) or to a temporary
    // initialized from it by the standard conversion recorded.
    pub const Reference: Self = Self(1);
    // An argument matched by `...` (13.3.3.1.3).
    pub const Ellipsis: Self = Self(2);
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CArrayPointerExtension {
    None,
    C23Qualification,
    DiscardedQualifiers,
}

// An implicit conversion sequence (13.3.3.1) from an expression to the type
// its context needs: an initialized object or reference, a parameter, an
// operand. Stored stationary in the semantic arena by `Analyzer::intern_conversion`;
// stack/scratch conversions use `ConversionDraft<'a>`.
#[repr(C)]
pub struct Conversion {
    pub form: ConversionForm,
    pub first: LvalueTransform,
    pub second: ValueConversion,
    // The third step, a qualification adjustment (4.4).
    pub qualification: bool,
    pub rank: ConversionRank,
    // The conversion initializes an object, parameter or result (8.5)
    // rather than preparing an operand of a built-in operator (5p9-p10).
    pub initialization: bool,
    // Reference: binds an rvalue reference; binds to a temporary; the
    // operand is a function lvalue.
    pub rvalue_reference: bool,
    pub temporary: bool,
    pub function_lvalue: bool,
    // The implicit object parameter of a member function declared without
    // a ref-qualifier (13.3.3.2p3: no rvalue-reference preference).
    pub implicit_object: bool,
    // A braced-init-list converted to std::initializer_list<X> (13.3.3.1.5p2:
    // its elements' worst conversion), which 13.3.3.2p3 prefers.
    pub initializer_list: bool,
    pub array_list: bool,
    pub ambiguous: bool,
    pub c_array_extension: CArrayPointerExtension,
    // The type converted to (the reference type for a binding).
    pub target: IdentityLink<Type>,
    // The type the standard conversion yields (for a binding, the referenced
    // type or the temporary's).
    pub result: IdentityLink<Type>,
    // A user-defined conversion (13.3.3.1.2): the converting constructor
    // that makes the class object (the temporary a binding refers to) or
    // the conversion function whose result converts (12.3.2), and the
    // conversion of the operand to its parameter (the implicit object
    // parameter's binding); a conversion function's second standard
    // conversion, from its result to the target (else null).
    pub constructor: IdentityLink<FunctionEntity>,
    pub argument: IdentityLink<Conversion>,
    pub after: IdentityLink<Conversion>,
}

/// Stack/scratch implicit conversion sequence tied to semantic arena lifetime `'a`
/// (exact same 56-byte representation as `Conversion`, `Copy`, zero unsafe).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionDraft<'a> {
    pub form: ConversionForm,
    pub first: LvalueTransform,
    pub second: ValueConversion,
    pub qualification: bool,
    pub rank: ConversionRank,
    pub initialization: bool,
    pub rvalue_reference: bool,
    pub temporary: bool,
    pub function_lvalue: bool,
    pub implicit_object: bool,
    pub initializer_list: bool,
    pub array_list: bool,
    pub ambiguous: bool,
    pub c_array_extension: CArrayPointerExtension,
    pub _pad: [u8; 2],
    pub target: Option<&'a Type>,
    pub result: Option<&'a Type>,
    pub constructor: Option<ArenaNode<'a, FunctionEntity>>,
    pub argument: Option<&'a Conversion>,
    pub after: Option<&'a Conversion>,
}

/// Read-only view of a published `Conversion` for constant evaluation without
/// copying a 56-byte `ConversionDraft` or requiring an `ArenaNode` for `constructor`.
#[derive(Clone, Copy)]
pub struct ConversionView<'a> {
    pub form: ConversionForm,
    pub second: ValueConversion,
    pub result: Option<&'a Type>,
    pub constructor: Option<&'a FunctionEntity>,
    pub after: Option<&'a Conversion>,
}

const _: () = {
    assert!(std::mem::size_of::<Conversion>() == urc_memory::host_layout(36, 56));
    assert!(std::mem::align_of::<Conversion>() == size_of::<usize>());
    assert!(std::mem::size_of::<ConversionDraft<'_>>() == urc_memory::host_layout(36, 56));
    assert!(std::mem::align_of::<ConversionDraft<'_>>() == size_of::<usize>());
};

impl<'a> ConversionDraft<'a> {
    #[inline(always)]
    pub const fn zeroed() -> Self {
        Self {
            form: ConversionForm::Standard,
            first: LvalueTransform::None,
            second: ValueConversion::None,
            qualification: false,
            rank: ConversionRank::Exact,
            initialization: false,
            rvalue_reference: false,
            temporary: false,
            function_lvalue: false,
            implicit_object: false,
            initializer_list: false,
            array_list: false,
            ambiguous: false,
            c_array_extension: CArrayPointerExtension::None,
            _pad: [0; 2],
            target: None,
            result: None,
            constructor: None,
            argument: None,
            after: None,
        }
    }
}

impl Default for ConversionDraft<'_> {
    #[inline(always)]
    fn default() -> Self {
        Self::zeroed()
    }
}

impl CppDefault for ConversionDraft<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl Conversion {
    /// Look through parentheses before consulting the expression's semantic facts.
    pub(crate) fn recorded_on(expr: Node<'_, Expr>) -> Option<&Conversion> {
        crate::ast_expressions_h::WithoutParentheses(expr)
            .get()
            .facts
            .get()
            .and_then(|facts| facts.conversion.borrow())
    }

    #[inline(always)]
    pub fn as_view(&self) -> ConversionView<'_> {
        ConversionView {
            form: self.form,
            second: self.second,
            result: self.result.borrow(),
            constructor: self.constructor.borrow(),
            after: self.after.borrow(),
        }
    }

    #[inline(always)]
    pub fn as_view_before_after(&self) -> ConversionView<'_> {
        ConversionView {
            form: self.form,
            second: self.second,
            result: self.result.borrow(),
            constructor: self.constructor.borrow(),
            after: None,
        }
    }

    #[inline(always)]
    pub fn to_draft(&self) -> ConversionDraft<'_> {
        debug_assert!(self.constructor.is_null());
        ConversionDraft {
            form: self.form,
            first: self.first,
            second: self.second,
            qualification: self.qualification,
            rank: self.rank,
            initialization: self.initialization,
            rvalue_reference: self.rvalue_reference,
            temporary: self.temporary,
            function_lvalue: self.function_lvalue,
            implicit_object: self.implicit_object,
            initializer_list: self.initializer_list,
            array_list: self.array_list,
            ambiguous: self.ambiguous,
            c_array_extension: self.c_array_extension,
            _pad: [0; 2],
            target: self.target.borrow(),
            result: self.result.borrow(),
            constructor: None,
            argument: self.argument.borrow(),
            after: self.after.borrow(),
        }
    }

    pub fn alloc_in<'g>(
        arena: MonotonicArena<'g>,
        draft: &ConversionDraft<'g>,
    ) -> Result<ArenaNode<'g, Self>, BadAlloc> {
        let node = crate::compat::cpp_try!(arena.alloc_node(Self {
            form: draft.form,
            first: draft.first,
            second: draft.second,
            qualification: draft.qualification,
            rank: draft.rank,
            initialization: draft.initialization,
            rvalue_reference: draft.rvalue_reference,
            temporary: draft.temporary,
            function_lvalue: draft.function_lvalue,
            implicit_object: draft.implicit_object,
            initializer_list: draft.initializer_list,
            array_list: draft.array_list,
            ambiguous: draft.ambiguous,
            c_array_extension: draft.c_array_extension,
            target: IdentityLink::null(),
            result: IdentityLink::null(),
            constructor: IdentityLink::null(),
            argument: IdentityLink::null(),
            after: IdentityLink::null(),
        }));
        node.set_identity_link(|c| &c.target, draft.target);
        node.set_identity_link(|c| &c.result, draft.result);
        node.set_identity_link(|c| &c.constructor, draft.constructor.map(ArenaNode::as_ref));
        node.set_identity_link(|c| &c.argument, draft.argument);
        node.set_identity_link(|c| &c.after, draft.after);
        Ok(node)
    }
}

#[repr(C)]
pub struct ThreeWayComparison {
    pub operand: Link<Type>,
    pub values: [Link<Expr>; 4],
}
const _: () = assert!(
    std::mem::size_of::<ThreeWayComparison>() == 5 * size_of::<usize>()
        && std::mem::align_of::<ThreeWayComparison>() == size_of::<usize>()
);
impl Zeroed for ThreeWayComparison {
    const ZEROED: Self = Self {
        operand: Link::null(),
        values: [Link::null(), Link::null(), Link::null(), Link::null()],
    };
}
impl CppDefault for ThreeWayComparison {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
impl ThreeWayComparison {
    #[inline(always)]
    pub fn alloc_in<'a>(
        arena: MonotonicArena<'a>,
        operand: Option<&'a Type>,
        values: [Option<Node<'a, Expr>>; 4],
    ) -> Result<ArenaNode<'a, Self>, BadAlloc> {
        let node = crate::compat::cpp_try!(arena.alloc_zeroed_node::<Self>());
        node.set_link_ref(|c| &c.operand, operand);
        node.set_link_node(|c| &c.values[0], values[0]);
        node.set_link_node(|c| &c.values[1], values[1]);
        node.set_link_node(|c| &c.values[2], values[2]);
        node.set_link_node(|c| &c.values[3], values[3]);
        Ok(node)
    }

    #[inline(always)]
    pub fn value_nodes(&self) -> [Option<Node<'_, Expr>>; 4] {
        [
            self.values[0].node(),
            self.values[1].node(),
            self.values[2].node(),
            self.values[3].node(),
        ]
    }
}

// ExprFacts::flags.

// An integer literal with value zero: a null pointer constant (4.10p1 as
// CWG 903 resolved it).
pub const kNullLiteral: u32 = 1;
// Names a set of overloaded functions, resolved by its context (13.4).
pub const kOverloadSet: u32 = 2;
// Stands for its constant value (a folded builtin query, a
// value-initialized scalar, an enumerator).
pub const kFolded: u32 = 4;
// Designates a bit-field (8.5.3p5 binds no non-const reference to it).
pub const kBitField: u32 = 8;
// A member function call or member access through the implicit `this`
// (9.3.1p3).
pub const kImplicitThis: u32 = 16;
// A direct call of `entity` (its callee designates the function).
pub const kDirectCall: u32 = 32;
// A member of an anonymous union named through the name its enclosing
// scope injected (9.5p5): an access to the union's unnamed object.
pub const kAnonymousMember: u32 = 64;
// A subscript written index first (`1[a]`, 5.2.1p1).
pub const kCommuted: u32 = 128;
// A cast to a reference type (its operand as a glvalue of the target
// type, 5.2.9p2, 5.4) or to a pointer-to-member type (a member pointer
// value): the view shows the operand with the cast's type.
pub const kReferenceCast: u32 = 256;
// A non-static member function named through an object: only callable
// (5.2.5p4).
pub const kBoundMember: u32 = 512;
// A static data member with a constant value (9.4.2p3): read as that
// value (`value`), which is no odr-use (3.2p2).
pub const kStaticConstant: u32 = 1024;
// An operator expression that calls the operator function `entity`
// (13.3.1.2); its operands are the call's arguments (a member's object
// first), their conversions recorded on them.
pub const kOperatorCall: u32 = 2048;
// A type-generic builtin call (sema::Intrinsic in `value`), expanded in
// place.
pub const kIntrinsic: u32 = 4096;
// A pseudo-destructor name or call (5.2.4): of a scalar object, no
// effect but the object expression's evaluation.
pub const kPseudoDestructor: u32 = 8192;
// A user-defined string literal (2.14.8p5): the call of its literal
// operator (`entity`) with the literal and its length.
pub const kUserLiteral: u32 = 16384;
// A class operand of a built-in operator (or a condition) converted by
// the conversion function `entity` (13.3.1.2p7, 13.3.1.5): the call's
// result, the operand's own facts in `original`.
pub const kUserConverted: u32 = 32768;
// A direct call of a virtual function not named by a qualified-id: the
// final overrider in the object's dynamic type is called (5.2.2p1,
// 10.3p15).
pub const kVirtualCall: u32 = 65536;
// A static_cast (or a C-style cast taken as one, 5.4p4) between a class
// and a base of it: its result designates the operand's base class
// subobject (a reference cast, 5.2.9p2, or a C-style pointer cast also
// casting away constness; another pointer's is its recorded derived-
// to-base conversion) or the derived object containing the operand
// (5.2.9p2, p11).
pub const kBaseCast: u32 = 131072;
pub const kDerivedCast: u32 = 262144;
// A sizeof or alignof whose queried type is a class template
// specialization: a literal beside it keeps its widening (the course's
// presentation of such arithmetic).
pub const kSpecializationQuery: u32 = 524288;
// Its analysis named something whose type may depend on template
// parameters (NameLookup::dependent_uses): in an instantiation, it may
// be type-dependent in its template (14.6.2.2).
pub const kDependentUse: u32 = 1048576;
// Value dependence retained after instantiation (14.6.2.3), distinct
// from type dependence: an integral parameter or sizeof(T) has a fixed
// result type, but makes an array bound's declared type dependent.
pub const kValueDependentUse: u32 = 2147483648;
// An operand of an implied construct the analysis made (6.5.4p1's
// equivalent of a range-based for): typed when made, its facts are
// returned as they are when it is typed again.
pub const kImplicit: u32 = 2097152;
// A typeid of a glvalue of polymorphic class type (5.2.8p2): its operand
// is evaluated and the type information of the object's dynamic type
// designated; any other typeid designates that of `target` (p3-p5).
pub const kDynamicType: u32 = 4194304;
// `typeid(a) == typeid(b)` or `!=`: the course's std::type_info
// compares its objects' addresses (each type's object is unique).
pub const kTypeIdentity: u32 = 8388608;
// A dynamic_cast checked at run time (5.2.7p8): to a class derived
// from the operand's, or unrelated to it.
pub const kRuntimeCheck: u32 = 16777216;
// Runtime sizeof keeps the queried array type in the target union field.
pub const kRuntimeSize: u32 = kRuntimeCheck;
pub const kRuntimeSizeOperand: u32 = 33554432;
pub const kRuntimeTypeEvaluation: u32 = kRuntimeSizeOperand;
pub const kRewrittenComparison: u32 = kRuntimeCheck;
// A braced-init-list initializing std::initializer_list<E>: the array
// `const E[N]` (`target`) its elements initialize, and the object
// referring to it (8.5.4p5).
pub const kInitializerList: u32 = 33554432;
pub const kCInitializer: u32 = kRuntimeCheck;
// A conditional operand known never to be evaluated (its temporaries
// made without cleanups). The analysis no longer guesses one from a
// local's literal initializer (the course keeps every emitted arm's
// cleanups), so none is set at present.
pub const kThenUnreachable: u32 = 67108864;
pub const kImmediateValue: u32 = kThenUnreachable;
pub const kElseUnreachable: u32 = 134217728;
// An array new- or delete-expression of class elements whose class's
// usual operator delete[] (its member lookup's, 12.5p4-p5, whatever
// the expression's `::` or placement arguments) takes the size: a host
// object's array then has a cookie (Itanium 2.7).
pub const kSizedArrayDelete: u32 = 268435456;
// The braced list of an object of static storage duration's own
// initializer that gives its class's flexible array member (GNU, hosted
// compilations) elements: the object's data hold them after its other
// members, the object growing by their bytes (GCC's size).
pub const kFlexibleElements: u32 = 536870912;
// A delete-expression whose object's class is incomplete at it
// (5.3.5p5): no destructor runs and the global deallocation function
// frees the storage (undefined if the complete class's destructor is
// non-trivial or it declares one).
pub const kIncompleteDelete: u32 = 1073741824;
// A folded enumerator whose high word lives in its extended entity.
pub const kWideFolded: u32 = kIncompleteDelete;

// The call a user-defined literal makes (2.14.8; ExprFacts::value of a
// kUserLiteral expression): a string literal's (the array and its length,
// p5), a number's value converted to the literal operator's parameter
// (p3-p4: unsigned long long or long double), a literal operator
// template's specialization of the number's characters, without arguments,
// a character literal's value converted to the parameter of the literal
// operator its call selects (p6), or a raw literal operator's (p3-p4: the
// number's characters as a null-terminated string, `operator "" X("n")`).

pub const kLiteralCallString: u64 = 0;
pub const kLiteralCallCooked: u64 = 1;
pub const kLiteralCallTemplate: u64 = 2;
pub const kLiteralCallCharacter: u64 = 3;
pub const kLiteralCallRaw: u64 = 4;

pub const kOverflowPredicate: u64 = 1 << 8;
pub const kOverflowResultWidthShift: u32 = 9;

#[repr(C)]
pub struct OffsetofTerm {
    pub index: OptChild<Expr>,
    pub stride: u64,
    pub next: ValueLink<OffsetofTerm>,
}
const _: () =
    assert!(std::mem::size_of::<OffsetofTerm>() == 24 && std::mem::align_of::<OffsetofTerm>() == 8);

impl Zeroed for OffsetofTerm {
    const ZEROED: Self = Self {
        index: OptChild::null(),
        stride: 0,
        next: ValueLink::null(),
    };
}

impl CppDefault for OffsetofTerm {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl OffsetofTerm {
    #[inline(always)]
    pub fn alloc_in<'a>(
        arena: MonotonicArena<'a>,
        index: Option<Node<'a, Expr>>,
        stride: u64,
        next: Option<&'a OffsetofTerm>,
    ) -> Result<ArenaNode<'a, Self>, BadAlloc> {
        let mut draft = DraftVal::<'a, Self>::zeroed();
        draft.set_child(|t| &t.index, index);
        draft.set(|t| &t.stride, stride);
        draft.set_value_link_ref(|t| &t.next, next);
        arena.alloc_draft(draft)
    }
}

#[repr(C)]
pub struct OffsetofPlan {
    pub base: u64,
    pub terms: ValueLink<OffsetofTerm>,
}
const _: () =
    assert!(std::mem::size_of::<OffsetofPlan>() == 16 && std::mem::align_of::<OffsetofPlan>() == 8);

impl Zeroed for OffsetofPlan {
    const ZEROED: Self = Self {
        base: 0,
        terms: ValueLink::null(),
    };
}

impl CppDefault for OffsetofPlan {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl OffsetofPlan {
    #[inline(always)]
    pub fn alloc_in<'a>(
        arena: MonotonicArena<'a>,
        base: u64,
        terms: Option<&'a OffsetofTerm>,
    ) -> Result<ArenaNode<'a, Self>, BadAlloc> {
        let mut draft = DraftVal::<'a, Self>::zeroed();
        draft.set(|p| &p.base, base);
        draft.set_value_link_ref(|p| &p.terms, terms);
        arena.alloc_draft(draft)
    }
}

pub type ExprFactsCell = TaggedWordCell<
    Cell<ValueCategory>,
    Cell<u8>,
    Cell<u32>,
    Expr,
    FunctionList,
    ThreeWayComparison,
    Type,
    ExprFacts,
    CoroutineAwait,
    (),
    OffsetofPlan,
    super::constant_values_h::ConstValue,
    super::c_initializer_h::CInitializer,
>;

const SMALL_SINGLE_CLASS_ELEMENT: u8 = 1;
const SMALL_POTENTIAL_RESULT: u8 = 2;
const SMALL_NON_ODR_VALUE: u8 = 4;

#[repr(C)]
pub struct ExprFacts {
    // 5p5, 5p6: never a reference type; glvalues keep their cv-qualifiers.
    // Null while an overloaded function name is unresolved.
    pub r#type: Link<Type>,
    // What an id-expression, member access or direct call designates or
    // selected: a variable, parameter, function, enumerator or member.
    pub entity: Link<Entity>,
    // The conversion the expression's context applies to it, if any
    // (records are shared: one per distinct conversion in a unit).
    pub conversion: IdentityLink<Conversion>,
    // Packed `(category, small_flags, tag, flags, payload)` cell (16 bytes,
    // exact 40-byte record layout):
    // - word: `value` (kFolded / literal / sizeof / conditional)
    // - node: `replacement` (`Node<Expr>`)
    // - p0: `functions` (`FunctionList`)
    // - p1: `comparison` (`ThreeWayComparison`)
    // - p2: `target` (`Type`)
    // - p3: `original` (`ExprFacts`)
    // - p4: `coroutine_await` (`CoroutineAwait`)
    // - p5: `c_initializer` (`CInitializer`)
    // - p6: `offsetof_plan` (`OffsetofPlan`)
    // - p7: `immediate` (`ConstValue`)
    pub data: ExprFactsCell,
}
const _: () = {
    assert!(std::mem::size_of::<ExprFacts>() == urc_memory::host_layout(32, 40));
    assert!(std::mem::align_of::<ExprFacts>() == 8);
};
impl Zeroed for ExprFacts {
    const ZEROED: Self = Self {
        r#type: Link::null(),
        entity: Link::null(),
        conversion: IdentityLink::null(),
        data: ExprFactsCell::ZEROED,
    };
}
impl CppDefault for ExprFacts {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl ExprFacts {
    #[inline(always)]
    pub fn category(&self) -> ValueCategory {
        self.data.head0.get()
    }
    #[inline(always)]
    pub fn set_category(&self, value: ValueCategory) {
        self.data.head0.set(value);
    }

    #[inline(always)]
    pub fn flags(&self) -> u32 {
        self.data.tail.get()
    }
    #[inline(always)]
    pub fn set_flags(&self, value: u32) {
        self.data.tail.set(value);
    }
    #[inline(always)]
    pub fn or_flags(&self, bits: u32) {
        self.data.tail.set(self.data.tail.get() | bits);
    }

    #[inline(always)]
    pub fn single_class_element(&self) -> bool {
        self.data.head1.get() & SMALL_SINGLE_CLASS_ELEMENT != 0
    }
    #[inline(always)]
    pub fn set_single_class_element(&self, value: bool) {
        let cur = self.data.head1.get();
        self.data.head1.set(if value {
            cur | SMALL_SINGLE_CLASS_ELEMENT
        } else {
            cur & !SMALL_SINGLE_CLASS_ELEMENT
        });
    }

    #[inline(always)]
    pub fn potential_result(&self) -> bool {
        self.data.head1.get() & SMALL_POTENTIAL_RESULT != 0
    }
    #[inline(always)]
    pub fn set_potential_result(&self, value: bool) {
        let cur = self.data.head1.get();
        self.data.head1.set(if value {
            cur | SMALL_POTENTIAL_RESULT
        } else {
            cur & !SMALL_POTENTIAL_RESULT
        });
    }

    #[inline(always)]
    pub fn non_odr_value(&self) -> bool {
        self.data.head1.get() & SMALL_NON_ODR_VALUE != 0
    }
    #[inline(always)]
    pub fn set_non_odr_value(&self, value: bool) {
        let cur = self.data.head1.get();
        self.data.head1.set(if value {
            cur | SMALL_NON_ODR_VALUE
        } else {
            cur & !SMALL_NON_ODR_VALUE
        });
    }

    #[inline(always)]
    pub fn clear_data(&self) {
        self.data.clear();
    }

    #[inline(always)]
    pub fn value(&self) -> u64 {
        self.data.word()
    }
    #[inline(always)]
    pub fn set_value(&self, bits: u64) {
        self.data.set_word(bits);
    }

    #[inline(always)]
    pub fn replacement(&self) -> Option<Node<'_, Expr>> {
        self.data.node()
    }
    #[inline(always)]
    pub fn replacement_ptr(&self) -> *const Expr {
        self.data.node_ptr()
    }

    #[inline(always)]
    pub fn functions(&self) -> Option<&FunctionList> {
        self.data.p0()
    }
    #[inline(always)]
    pub fn functions_ptr(&self) -> *const FunctionList {
        self.data.p0_ptr()
    }

    #[inline(always)]
    pub fn comparison(&self) -> Option<&ThreeWayComparison> {
        self.data.p1()
    }
    #[inline(always)]
    pub fn comparison_ptr(&self) -> *const ThreeWayComparison {
        self.data.p1_ptr()
    }

    #[inline(always)]
    pub fn target(&self) -> Option<&Type> {
        self.data.p2()
    }
    #[inline(always)]
    pub fn target_ptr(&self) -> *const Type {
        self.data.p2_ptr()
    }

    #[inline(always)]
    pub fn original(&self) -> Option<&ExprFacts> {
        self.data.p3()
    }
    #[inline(always)]
    pub fn original_ptr(&self) -> *const ExprFacts {
        self.data.p3_ptr()
    }

    #[inline(always)]
    pub fn coroutine_await(&self) -> Option<&CoroutineAwait> {
        self.data.p4()
    }
    #[inline(always)]
    pub fn coroutine_await_ptr(&self) -> *const CoroutineAwait {
        self.data.p4_ptr()
    }

    #[inline(always)]
    pub fn c_initializer(&self) -> Option<GraphRef<'_, super::c_initializer_h::CInitializer>> {
        self.data.graph()
    }
    #[inline(always)]
    pub fn c_initializer_ptr(&self) -> *const super::c_initializer_h::CInitializer {
        self.data.graph_ptr()
    }

    #[inline(always)]
    pub fn offsetof_plan(&self) -> Option<&OffsetofPlan> {
        self.data.p6()
    }
    #[inline(always)]
    pub fn offsetof_plan_ptr(&self) -> *const OffsetofPlan {
        self.data.p6_ptr()
    }

    #[inline(always)]
    pub fn immediate(&self) -> Option<&super::constant_values_h::ConstValue> {
        self.data.p7()
    }
    #[inline(always)]
    pub fn immediate_ptr(&self) -> *const super::constant_values_h::ConstValue {
        self.data.p7_ptr()
    }

    /// Snapshot all fields into a lifetime-branded `DraftVal<'_, Self>`.
    #[inline(always)]
    pub fn snapshot(&self) -> DraftVal<'_, Self> {
        DraftVal::copy_of(self)
    }

    /// Restore all fields of `target` from a same-scope `saved` snapshot.
    #[inline(always)]
    pub fn restore_from<'a>(target: InArena<'a, Self>, saved: &mut DraftVal<'a, Self>) {
        target.copy_link_from_draft(|f| &f.r#type, saved, |f| &f.r#type);
        target.copy_link_from_draft(|f| &f.entity, saved, |f| &f.entity);
        target.copy_identity_link_from_draft(|f| &f.conversion, saved, |f| &f.conversion);
        target.copy_tagged_word_cell_from_draft(|f| &f.data, saved, |f| &f.data);
    }
}

// The functions a definition (or the translation unit's namespace-scope
// code) odr-uses, in the order met: the demand edges that decide which
// implicitly defined and inline member functions a unit emits.
#[repr(C)]
pub struct DemandList {
    pub function: crate::compat::arena_link::RefLink<FunctionEntity>,
    // Called, not only named (its address taken): a member declared but
    // not defined in the unit is then emitted as a declaration.
    pub call: Cell<bool>,
    pub next: SameArenaLink<DemandList>,
}
impl CppDefault for DemandList {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

// Link reach (urc_memory::arena_link::LinkTarget): `Whole` targets are read
// back as handles (downcast, extensions), so their links take handles only;
// `Narrow` targets are read as plain references and may be linked from any `&`.
impl crate::compat::arena_link::LinkTarget for OffsetofTerm {
    type Reach = crate::compat::arena_link::reach::Narrow;
}
impl crate::compat::arena_link::LinkTarget for Conversion {
    type Reach = crate::compat::arena_link::reach::Narrow;
}
impl crate::compat::arena_link::LinkTarget for ExprFacts {
    type Reach = crate::compat::arena_link::reach::Narrow;
}

impl crate::compat::node::DraftCopy for ExprFacts {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            r#type: crate::compat::arena_link::Link::null(),
            entity: crate::compat::arena_link::Link::null(),
            conversion: crate::compat::arena_link::IdentityLink::null(),
            data: crate::compat::arena_link::TaggedWordCell::empty(
                std::cell::Cell::new(src.data.head0.get()),
                std::cell::Cell::new(src.data.head1.get()),
                std::cell::Cell::new(src.data.tail.get()),
            ),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.r#type);
        links.link(|r| &r.entity);
        links.link(|r| &r.conversion);
        links.link(|r| &r.data);
    }
}
