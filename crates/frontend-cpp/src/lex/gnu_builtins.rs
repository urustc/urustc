//! Translation of dev/src/lex/gnu_builtins.h.

use super::token_kind_h::TokenKind;
pub use crate::compat::byte_string::StaticCStr;
use std::ffi::CStr;

pub const kGnuChooseExpr: &CStr = c"__builtin_choose_expr";
pub const kGnuLibraryStringCompare: u8 = 1;

/// A fixed-underlying C++ enum admits every byte, including unnamed values.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct GnuBuiltin(pub u8);

impl GnuBuiltin {
    pub const None: Self = Self(0);
    pub const Abort: Self = Self(1);
    pub const Memcpy: Self = Self(2);
    pub const Memmove: Self = Self(3);
    pub const Strlen: Self = Self(4);
    pub const Unreachable: Self = Self(5);
    pub const Expect: Self = Self(6);
    pub const Trap: Self = Self(7);
    pub const Library: Self = Self(8);
    pub const FloatClassify: Self = Self(9);
    pub const FloatCompare: Self = Self(10);
    pub const FloatConstant: Self = Self(11);
    pub const AddressOf: Self = Self(12);
    pub const BitCount: Self = Self(13);
    pub const BitReverse: Self = Self(14);
    pub const GenericBitCount: Self = Self(15);
    pub const StdcBit: Self = Self(16);
    pub const Alloca: Self = Self(17);
    pub const FrameAddress: Self = Self(18);
    pub const CoroDestroy: Self = Self(19);
    pub const CoroDone: Self = Self(20);
    pub const CoroNoop: Self = Self(21);
    pub const CoroPromise: Self = Self(22);
    pub const CoroResume: Self = Self(23);
    pub const WasmMemory: Self = Self(24);
    pub const WasmMinMax: Self = Self(25);
    pub const VaList: Self = Self(26);
    pub const Prefetch: Self = Self(27);
    pub const AssumeAligned: Self = Self(28);
    pub const Launder: Self = Self(29);
    pub const FltRounds: Self = Self(30);
    pub const Mxcsr: Self = Self(31);
    pub const Complex: Self = Self(32);
    pub const Reduce: Self = Self(33);
    pub const VectorLanes: Self = Self(34);
    pub const VectorShiftBytes: Self = Self(35);
    pub const VectorTruncate: Self = Self(36);
    pub const VectorSignMask: Self = Self(37);
    pub const VectorByteMinMax: Self = Self(38);
    pub const VectorAndNot: Self = Self(39);
    pub const VectorPack: Self = Self(40);
    pub const VectorPermute: Self = Self(41);
    pub const VectorUnpack: Self = Self(42);
    pub const VectorShiftLanes: Self = Self(43);
    pub const VectorShuffle: Self = Self(44);
    pub const VectorTernary: Self = Self(45);
    pub const VectorBinaryImmediate: Self = Self(46);
    pub const VectorImmediate: Self = Self(47);
    pub const VectorLanewise: Self = Self(48);
    pub const Overflow: Self = Self(49);
    pub const TypedOverflow: Self = Self(50);
    pub const Carry: Self = Self(51);
    pub const OperatorNew: Self = Self(52);
    pub const OperatorDelete: Self = Self(53);
    pub const Atomic: Self = Self(54);
    pub const Sync: Self = Self(55);
    pub const C11Atomic: Self = Self(56);
    pub const ConstantP: Self = Self(57);
    pub const ObjectSize: Self = Self(58);
    pub const Invoke: Self = Self(59);
    pub const IsConstantEvaluated: Self = Self(60);
    pub const SourceLocation: Self = Self(61);
    pub const ElementwiseMinMax: Self = Self(62);
    pub const VectorElementwise: Self = Self(63);
    pub const FloatAbs: Self = Self(64);
    pub const NondeterministicValue: Self = Self(65);
    pub const TypeGenericMath: Self = Self(66);
    pub const ClassifyType: Self = Self(67);
    pub const C23VaStart: Self = Self(68);
    pub const ExtractReturnAddress: Self = Self(69);
}

pub fn IsCoroutineBuiltin(builtin: GnuBuiltin) -> bool {
    builtin >= GnuBuiltin::CoroDestroy && builtin <= GnuBuiltin::CoroResume
}

pub fn IsCOnlyBuiltin(builtin: GnuBuiltin) -> bool {
    builtin == GnuBuiltin::TypeGenericMath || builtin == GnuBuiltin::StdcBit
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StdcBitOp(pub u8);

impl StdcBitOp {
    pub const BitCeil: Self = Self(0);
    pub const BitFloor: Self = Self(1);
    pub const BitWidth: Self = Self(2);
    pub const CountOnes: Self = Self(3);
    pub const CountZeros: Self = Self(4);
    pub const FirstLeadingOne: Self = Self(5);
    pub const FirstLeadingZero: Self = Self(6);
    pub const FirstTrailingOne: Self = Self(7);
    pub const FirstTrailingZero: Self = Self(8);
    pub const HasSingleBit: Self = Self(9);
    pub const LeadingOnes: Self = Self(10);
    pub const LeadingZeros: Self = Self(11);
    pub const TrailingOnes: Self = Self(12);
    pub const TrailingZeros: Self = Self(13);
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VectorLanewiseOp(pub u8);
impl VectorLanewiseOp {
    pub const Add: Self = Self(0);
    pub const Sub: Self = Self(1);
    pub const Mul: Self = Self(2);
    pub const Div: Self = Self(3);
    pub const Min: Self = Self(4);
    pub const Max: Self = Self(5);
    pub const Sqrt: Self = Self(6);
    pub const Reciprocal: Self = Self(7);
    pub const ReciprocalSqrt: Self = Self(8);
    pub const And: Self = Self(9);
    pub const Or: Self = Self(10);
    pub const Xor: Self = Self(11);
    pub const AndNot: Self = Self(12);
    pub const CompareEq: Self = Self(13);
    pub const CompareLt: Self = Self(14);
    pub const CompareLe: Self = Self(15);
    pub const CompareGt: Self = Self(16);
    pub const CompareGe: Self = Self(17);
    pub const CompareNe: Self = Self(18);
    pub const CompareNotLt: Self = Self(19);
    pub const CompareNotLe: Self = Self(20);
    pub const CompareNotGt: Self = Self(21);
    pub const CompareNotGe: Self = Self(22);
    pub const CompareOrdered: Self = Self(23);
    pub const CompareUnordered: Self = Self(24);
    pub const OrderedEq: Self = Self(25);
    pub const OrderedLt: Self = Self(26);
    pub const OrderedLe: Self = Self(27);
    pub const OrderedGt: Self = Self(28);
    pub const OrderedGe: Self = Self(29);
    pub const OrderedNe: Self = Self(30);
    pub const Convert: Self = Self(31);
    pub const ConvertNearest: Self = Self(32);
    pub const ConvertLow: Self = Self(33);
    pub const MoveScalar: Self = Self(34);
    pub const MoveHighToLow: Self = Self(35);
    pub const MoveLowToHigh: Self = Self(36);
    pub const UnpackHigh: Self = Self(37);
    pub const UnpackLow: Self = Self(38);
    pub const DuplicateOdd: Self = Self(39);
    pub const DuplicateEven: Self = Self(40);
    pub const MoveLow: Self = Self(41);
    pub const AddSaturate: Self = Self(42);
    pub const AddSaturateUnsigned: Self = Self(43);
    pub const SubSaturate: Self = Self(44);
    pub const SubSaturateUnsigned: Self = Self(45);
    pub const Average: Self = Self(46);
    pub const MulHigh: Self = Self(47);
    pub const MulHighUnsigned: Self = Self(48);
    pub const MulWideUnsigned: Self = Self(49);
    pub const MulWide: Self = Self(50);
    pub const MulAdd: Self = Self(51);
    pub const SumAbsoluteDifference: Self = Self(52);
    pub const MaxSigned: Self = Self(53);
    pub const MinSigned: Self = Self(54);
    pub const MaxUnsigned: Self = Self(55);
    pub const MinUnsigned: Self = Self(56);
    pub const ShiftLeft: Self = Self(57);
    pub const ShiftRightLogical: Self = Self(58);
    pub const ShiftRightArithmetic: Self = Self(59);
    pub const Abs: Self = Self(60);
    pub const Sign: Self = Self(61);
    pub const ByteShuffle: Self = Self(62);
    pub const ByteAlign: Self = Self(63);
    pub const MulHighRound: Self = Self(64);
    pub const MulAddBytes: Self = Self(65);
    pub const HorizontalAdd: Self = Self(66);
    pub const HorizontalSub: Self = Self(67);
    pub const MinPosition: Self = Self(68);
    pub const HorizontalAddSaturate: Self = Self(69);
    pub const HorizontalSubSaturate: Self = Self(70);
    pub const AddSub: Self = Self(71);
    pub const Extend: Self = Self(72);
    pub const ExtendUnsigned: Self = Self(73);
    pub const Blend: Self = Self(74);
    pub const BlendVariable: Self = Self(75);
    pub const TestZero: Self = Self(76);
    pub const TestCarry: Self = Self(77);
    pub const TestMixed: Self = Self(78);
    pub const Store: Self = Self(79);
    pub const StoreValue: Self = Self(80);
    pub const Load: Self = Self(81);
    pub const LoadHigh: Self = Self(82);
    pub const LoadLow: Self = Self(83);
    pub const StoreHigh: Self = Self(84);
    pub const StoreLow: Self = Self(85);
    pub const Fence: Self = Self(86);
    pub const Hint: Self = Self(87);
    pub const SignMask: Self = Self(88);
    pub const MaskEqual: Self = Self(89);
    pub const MaskGreater: Self = Self(90);
    pub const MaskTest: Self = Self(91);
    pub const MaskCompare: Self = Self(92);
    pub const BlendMask: Self = Self(93);
    pub const SelectMask: Self = Self(94);
    pub const Compress: Self = Self(95);
    pub const CompressStore: Self = Self(96);
    pub const PermuteIndexFirst: Self = Self(97);
    pub const PermuteIndexSecond: Self = Self(98);
    pub const ExtractPiece: Self = Self(99);
    pub const InsertPiece: Self = Self(100);
    pub const Widen: Self = Self(101);
    pub const Narrow: Self = Self(102);
    pub const MaskedLoad: Self = Self(103);
}

/// A fixed-underlying C++ enum admits every byte, including unnamed values.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct GnuTrait(pub u8);

impl GnuTrait {
    pub const IsClass: Self = Self(0);
    pub const IsEnum: Self = Self(1);
    pub const IsUnion: Self = Self(2);
    pub const IsVoid: Self = Self(3);
    pub const IsNullPointer: Self = Self(4);
    pub const IsIntegral: Self = Self(5);
    pub const IsFloatingPoint: Self = Self(6);
    pub const IsArray: Self = Self(7);
    pub const IsBoundedArray: Self = Self(8);
    pub const IsUnboundedArray: Self = Self(9);
    pub const IsPointer: Self = Self(10);
    pub const IsLvalueReference: Self = Self(11);
    pub const IsRvalueReference: Self = Self(12);
    pub const IsReference: Self = Self(13);
    pub const IsMemberObjectPointer: Self = Self(14);
    pub const IsMemberFunctionPointer: Self = Self(15);
    pub const IsMemberPointer: Self = Self(16);
    pub const IsFunction: Self = Self(17);
    pub const IsArithmetic: Self = Self(18);
    pub const IsFundamental: Self = Self(19);
    pub const IsObject: Self = Self(20);
    pub const IsScalar: Self = Self(21);
    pub const IsCompound: Self = Self(22);
    pub const IsConst: Self = Self(23);
    pub const IsVolatile: Self = Self(24);
    pub const IsSigned: Self = Self(25);
    pub const IsUnsigned: Self = Self(26);
    pub const IsReferenceable: Self = Self(27);
    pub const IsScopedEnum: Self = Self(28);
    pub const IsEmpty: Self = Self(29);
    pub const IsPolymorphic: Self = Self(30);
    pub const IsAbstract: Self = Self(31);
    pub const IsFinal: Self = Self(32);
    pub const IsAggregate: Self = Self(33);
    pub const IsTrivial: Self = Self(34);
    pub const IsTriviallyCopyable: Self = Self(35);
    pub const HasUniqueObjectRepresentations: Self = Self(36);
    pub const IsStandardLayout: Self = Self(37);
    pub const IsPod: Self = Self(38);
    pub const IsLiteralType: Self = Self(39);
    pub const HasTrivialDestructor: Self = Self(40);
    pub const HasVirtualDestructor: Self = Self(41);
    pub const IsDestructible: Self = Self(42);
    pub const IsNothrowDestructible: Self = Self(43);
    pub const IsTriviallyDestructible: Self = Self(44);
    pub const HasTrivialConstructor: Self = Self(45);
    pub const HasTrivialCopy: Self = Self(46);
    pub const HasTrivialAssign: Self = Self(47);
    pub const HasNothrowConstructor: Self = Self(48);
    pub const HasNothrowCopy: Self = Self(49);
    pub const HasNothrowAssign: Self = Self(50);
    pub const ArrayRank: Self = Self(51);
    pub const Offsetof: Self = Self(52);
    pub const IsSame: Self = Self(53);
    pub const TypesCompatible: Self = Self(54);
    pub const IsBaseOf: Self = Self(55);
    pub const IsAssignable: Self = Self(56);
    pub const IsNothrowAssignable: Self = Self(57);
    pub const IsTriviallyAssignable: Self = Self(58);
    pub const IsConvertible: Self = Self(59);
    pub const IsConvertibleTo: Self = Self(60);
    pub const IsNothrowConvertible: Self = Self(61);
    pub const ReferenceBindsToTemporary: Self = Self(62);
    pub const ReferenceConstructsFromTemporary: Self = Self(63);
    pub const ReferenceConvertsFromTemporary: Self = Self(64);
    pub const IsConstructible: Self = Self(65);
    pub const IsNothrowConstructible: Self = Self(66);
    pub const IsTriviallyConstructible: Self = Self(67);
    pub const IsInvocable: Self = Self(68);
    pub const IsNothrowInvocable: Self = Self(69);
    pub const UnderlyingType: Self = Self(70);
    pub const AddLvalueReference: Self = Self(71);
    pub const AddPointer: Self = Self(72);
    pub const AddRvalueReference: Self = Self(73);
    pub const Decay: Self = Self(74);
    pub const MakeSigned: Self = Self(75);
    pub const MakeUnsigned: Self = Self(76);
    pub const RemoveAllExtents: Self = Self(77);
    pub const RemoveConst: Self = Self(78);
    pub const RemoveCv: Self = Self(79);
    pub const RemoveCvref: Self = Self(80);
    pub const RemoveExtent: Self = Self(81);
    pub const RemovePointer: Self = Self(82);
    pub const RemoveReference: Self = Self(83);
    pub const RemoveReferenceGnu: Self = Self(84);
    pub const RemoveRestrict: Self = Self(85);
    pub const RemoveVolatile: Self = Self(86);
    pub const AddAtomic: Self = Self(87);
    pub const BitInt: Self = Self(88);
    pub const IntegerPack: Self = Self(89);
    pub const VaArg: Self = Self(90);
    pub const ConvertVector: Self = Self(91);
    pub const BitCast: Self = Self(92);
    pub const ClassifyType: Self = Self(93);
    pub const Declval: Self = Self(94);
    pub const TypeofOperand: Self = Self(95);
    pub const TypeofUnqualOperand: Self = Self(96);
    pub const DeclvalPrvalue: Self = Self(97);
    pub const OffsetofBase: Self = Self(98);
    pub const RealPart: Self = Self(99);
    pub const ImagPart: Self = Self(100);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GnuBuiltinEntry {
    pub builtin: GnuBuiltin,
    pub variant: u8,
    pub signature: Option<StaticCStr>,
    pub floating: i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GnuAtomicOperation {
    pub suffix: StaticCStr,
    pub roles: StaticCStr,
    pub result: i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GnuVectorLaneOperation {
    pub kind: i8,
    pub lanes: u8,
    pub lane: i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GnuSyncOperation {
    pub suffix: StaticCStr,
    pub atomic: u8,
    pub roles: StaticCStr,
    pub result: i8,
    pub order: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GnuC11Operation {
    pub suffix: StaticCStr,
    pub atomic: u8,
    pub roles: StaticCStr,
    pub result: i8,
    pub implied: u8,
    pub weak: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GnuKeyword {
    pub spelling: StaticCStr,
    pub kind: TokenKind,
    pub dropped: bool,
}

pub const kGnuSyncCompareSwap: u8 = 0xff;

pub use super::gnu_builtins_cpp::{
    FindGnuBuiltin, FindGnuTrait, GnuTraitArity, GnuTraitName, IsGnuBuiltinCandidate, IsGnuKeyword,
    ProvidedBuiltinVersion, kGnuAtomicOperationCount, kGnuAtomicOperations, kGnuC11OperationCount,
    kGnuC11Operations, kGnuKeywordCount, kGnuKeywords, kGnuSyncOperationCount, kGnuSyncOperations,
    kGnuVectorLaneOperations,
};

pub fn IsGnuTypeTransform(trait_: GnuTrait) -> bool {
    trait_ >= GnuTrait::UnderlyingType && trait_ <= GnuTrait::BitInt
}

pub fn IsTypeofOperand(trait_: GnuTrait) -> bool {
    trait_ == GnuTrait::TypeofOperand || trait_ == GnuTrait::TypeofUnqualOperand
}

pub fn GnuTraitNeedsComplete(trait_: GnuTrait) -> bool {
    trait_ >= GnuTrait::IsEmpty && trait_ <= GnuTrait::HasNothrowAssign
}
