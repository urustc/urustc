//! Translation of dev/src/native/object/dwarf_format.h.
// Unscoped C++ enumerators retain distinct typed vocabularies in Rust.
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Tag(pub u32);
impl Tag {
    pub const ArrayType: Self = Self(0x01);
    pub const LexicalBlock: Self = Self(0x0b);
    pub const EnumerationType: Self = Self(0x04);
    pub const FormalParameter: Self = Self(0x05);
    pub const Member: Self = Self(0x0d);
    pub const PointerType: Self = Self(0x0f);
    pub const ReferenceType: Self = Self(0x10);
    pub const CompileUnit: Self = Self(0x11);
    pub const StructureType: Self = Self(0x13);
    pub const SubroutineType: Self = Self(0x15);
    pub const Typedef: Self = Self(0x16);
    pub const UnionType: Self = Self(0x17);
    pub const Inheritance: Self = Self(0x1c);
    pub const SubrangeType: Self = Self(0x21);
    pub const BaseType: Self = Self(0x24);
    pub const ConstType: Self = Self(0x26);
    pub const Enumerator: Self = Self(0x28);
    pub const Variable: Self = Self(0x34);
    pub const VolatileType: Self = Self(0x35);
    pub const Namespace: Self = Self(0x39);
    pub const UnspecifiedType: Self = Self(0x3b);
    pub const RvalueReferenceType: Self = Self(0x42);
    pub const Subprogram: Self = Self(0x2e);
}
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Attribute(pub u32);
impl Attribute {
    pub const Location: Self = Self(0x02);
    pub const Name: Self = Self(0x03);
    pub const ByteSize: Self = Self(0x0b);
    pub const BitSize: Self = Self(0x0d);
    pub const ConstantValue: Self = Self(0x1c);
    pub const ContainingType: Self = Self(0x1d);
    pub const Artificial: Self = Self(0x34);
    pub const Count: Self = Self(0x37);
    pub const DataMemberLocation: Self = Self(0x38);
    pub const Declaration: Self = Self(0x3c);
    pub const Encoding: Self = Self(0x3e);
    pub const FrameBase: Self = Self(0x40);
    pub const Virtuality: Self = Self(0x4c);
    pub const ConstExpr: Self = Self(0x6c);
    pub const EnumClass: Self = Self(0x6d);
    pub const TypeReference: Self = Self(0x49);
    pub const DataBitOffset: Self = Self(0x6b);
    pub const StatementList: Self = Self(0x10);
    pub const LowPc: Self = Self(0x11);
    pub const HighPc: Self = Self(0x12);
    pub const Language: Self = Self(0x13);
    pub const Producer: Self = Self(0x25);
    pub const DeclFile: Self = Self(0x3a);
    pub const DeclLine: Self = Self(0x3b);
    pub const External: Self = Self(0x3f);
    pub const Ranges: Self = Self(0x55);
    pub const LinkageName: Self = Self(0x6e);
}
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Form(pub u32);
impl Form {
    pub const Address: Self = Self(0x01);
    pub const Data2: Self = Self(0x05);
    pub const Data8: Self = Self(0x07);
    pub const Data1: Self = Self(0x0b);
    pub const Flag: Self = Self(0x0c);
    pub const StringPointer: Self = Self(0x0e);
    pub const Unsigned: Self = Self(0x0f);
    pub const Reference4: Self = Self(0x13);
    pub const SectionOffset: Self = Self(0x17);
    pub const ExpressionLocation: Self = Self(0x18);
    pub const FlagPresent: Self = Self(0x19);
}
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct LineOpcode(pub u8);
impl LineOpcode {
    pub const Copy: Self = Self(1);
    pub const AdvancePc: Self = Self(2);
    pub const AdvanceLine: Self = Self(3);
    pub const SetFile: Self = Self(4);
    pub const SetColumn: Self = Self(5);
}
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ExtendedLineOpcode(pub u8);
impl ExtendedLineOpcode {
    pub const EndSequence: Self = Self(1);
    pub const SetAddress: Self = Self(2);
}
