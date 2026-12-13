//! Translation of dev/src/wasm_model.h.

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ValueType(pub u8);
impl ValueType {
    pub const I32: Self = Self(0x7f);
    pub const I64: Self = Self(0x7e);
    pub const F32: Self = Self(0x7d);
    pub const F64: Self = Self(0x7c);
    pub const V128: Self = Self(0x7b);
    pub const FuncRef: Self = Self(0x70);
    pub const ExternRef: Self = Self(0x6f);
    pub const ExnRef: Self = Self(0x69);
    pub const Void: Self = Self(0x40);
}

pub const fn is_reference(ty: ValueType) -> bool {
    ty.0 == ValueType::FuncRef.0 || ty.0 == ValueType::ExternRef.0 || ty.0 == ValueType::ExnRef.0
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Immediate(pub u8);
impl Immediate {
    pub const None: Self = Self(0);
    pub const Index: Self = Self(1);
    pub const Byte: Self = Self(2);
    pub const Signed: Self = Self(3);
    pub const Float32: Self = Self(4);
    pub const Float64: Self = Self(5);
    pub const BlockType: Self = Self(6);
    pub const Memory: Self = Self(7);
    pub const Indices: Self = Self(8);
    pub const Table: Self = Self(9);
    pub const Types: Self = Self(10);
    pub const TryTable: Self = Self(11);
    pub const Bytes16: Self = Self(12);
    pub const Shuffle: Self = Self(13);
    pub const Lane: Self = Self(14);
    pub const MemoryLane: Self = Self(15);
    pub const Invalid: Self = Self(16);
}

// A negative block type carries a seven-bit ValueType byte.
pub const fn block_type(ty: ValueType) -> u64 {
    (ty.0 as i64 - 128) as u64
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CatchKind(pub u8);
impl CatchKind {
    pub const Tag: Self = Self(0);
    pub const TagRef: Self = Self(1);
    pub const All: Self = Self(2);
    pub const AllRef: Self = Self(3);
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RelocationKind(pub u8);
impl RelocationKind {
    pub const FunctionIndex: Self = Self(0);
    pub const TableIndex: Self = Self(1);
    pub const TableIndexI32: Self = Self(2);
    pub const MemoryAddress: Self = Self(3);
    pub const MemoryAddressSigned: Self = Self(4);
    pub const MemoryAddressI32: Self = Self(5);
    pub const TypeIndex: Self = Self(6);
    pub const GlobalIndex: Self = Self(7);
    pub const TagIndex: Self = Self(10);
    pub const MemoryAddressRelative: Self = Self(11);
    pub const TableIndexRelative: Self = Self(12);
    pub const GlobalIndexI32: Self = Self(13);
    pub const MemoryAddress64: Self = Self(14);
    pub const MemoryAddressSigned64: Self = Self(15);
    pub const MemoryAddressI64: Self = Self(16);
    pub const TableIndex64: Self = Self(18);
    pub const TableIndexI64: Self = Self(19);
    pub const TableNumber: Self = Self(20);
    pub const FunctionIndexI32: Self = Self(26);
}

pub const fn wide_relocation(kind: RelocationKind) -> bool {
    matches!(
        kind,
        RelocationKind::MemoryAddress64
            | RelocationKind::MemoryAddressSigned64
            | RelocationKind::MemoryAddressI64
            | RelocationKind::TableIndex64
            | RelocationKind::TableIndexI64
    )
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SimdForm(pub u8);
impl SimdForm {
    pub const None: Self = Self(0);
    pub const Binary: Self = Self(1);
    pub const Constant: Self = Self(2);
    pub const ExtractF32: Self = Self(3);
    pub const ExtractF64: Self = Self(4);
    pub const ExtractI32: Self = Self(5);
    pub const ExtractI64: Self = Self(6);
    pub const Load: Self = Self(7);
    pub const LoadLane: Self = Self(8);
    pub const ReplaceF32: Self = Self(9);
    pub const ReplaceF64: Self = Self(10);
    pub const ReplaceI32: Self = Self(11);
    pub const ReplaceI64: Self = Self(12);
    pub const Shift: Self = Self(13);
    pub const SplatF32: Self = Self(14);
    pub const SplatF64: Self = Self(15);
    pub const SplatI32: Self = Self(16);
    pub const SplatI64: Self = Self(17);
    pub const Store: Self = Self(18);
    pub const Ternary: Self = Self(19);
    pub const ToI32: Self = Self(20);
    pub const Unary: Self = Self(21);
}

#[derive(Clone, Copy)]
pub struct SimdInfo {
    pub form: SimdForm,
    pub lanes: u8,
    pub alignment: u8,
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AtomicForm(pub u8);
impl AtomicForm {
    pub const None: Self = Self(0);
    pub const Fence: Self = Self(1);
    pub const Load: Self = Self(2);
    pub const Store: Self = Self(3);
    pub const Rmw: Self = Self(4);
    pub const CmpXchg: Self = Self(5);
}

#[derive(Clone, Copy)]
pub struct AtomicInfo {
    pub form: AtomicForm,
    pub r#type: ValueType,
    pub alignment: u8,
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Op(pub u16);

// The text reader accepts core opcodes only. All three families participate in
// spelling and immediate lookup, with form metadata for atomics and SIMD.
macro_rules! define_operations {
    (
        core { $( ($name:ident, $code:literal, $form:ident, $text:literal) )* }
        atomic { $( ($aname:ident, $acode:literal, $aform:ident, $atext:literal,
                      $atomic:ident, $ty:ident, $aalign:literal) )* }
        simd { $( ($sname:ident, $scode:literal, $sform:ident, $stext:literal,
                    $simd:ident, $lanes:literal, $salign:literal) )* }
    ) => {
        impl Op {
            $(pub const $name: Self = Self($code);)*
            $(pub const $aname: Self = Self($acode);)*
            $(pub const $sname: Self = Self($scode);)*
        }

        const CORE_OPERATIONS: &[(&[u8], Op)] = &[$(($text, Op::$name),)*];

        pub fn immediate_form(op: Op) -> Immediate {
            match op {
                $(Op::$name => Immediate::$form,)*
                $(Op::$aname => Immediate::$aform,)*
                $(Op::$sname => Immediate::$sform,)*
                _ => Immediate::Invalid,
            }
        }

        pub fn spelling(op: Op) -> &'static [u8] {
            match op {
                $(Op::$name => $text,)*
                $(Op::$aname => $atext,)*
                $(Op::$sname => $stext,)*
                _ => b"",
            }
        }

        pub fn simd_info(op: Op) -> SimdInfo {
            match op {
                $(Op::$sname => SimdInfo {
                    form: SimdForm::$simd,
                    lanes: $lanes,
                    alignment: $salign,
                },)*
                _ => SimdInfo { form: SimdForm::None, lanes: 0, alignment: 0 },
            }
        }

        pub fn atomic_info(op: Op) -> AtomicInfo {
            match op {
                $(Op::$aname => AtomicInfo {
                    form: AtomicForm::$atomic,
                    r#type: ValueType::$ty,
                    alignment: $aalign,
                },)*
                _ => AtomicInfo { form: AtomicForm::None, r#type: ValueType::Void, alignment: 0 },
            }
        }
    };
}

define_operations! {
    core {
        (Unreachable, 0x00, None, b"unreachable")
        (Nop, 0x01, None, b"nop")
        (Block, 0x02, BlockType, b"block")
        (Loop, 0x03, BlockType, b"loop")
        (If, 0x04, BlockType, b"if")
        (Else, 0x05, None, b"else")
        (Throw, 0x08, Index, b"throw")
        (ThrowRef, 0x0a, None, b"throw_ref")
        (End, 0x0b, None, b"end")
        (Br, 0x0c, Index, b"br")
        (BrIf, 0x0d, Index, b"br_if")
        (BrTable, 0x0e, Table, b"br_table")
        (Return, 0x0f, None, b"return")
        (Call, 0x10, Index, b"call")
        (CallIndirect, 0x11, Indices, b"call_indirect")
        (ReturnCallIndirect, 0x13, Indices, b"return_call_indirect")
        (Drop, 0x1a, None, b"drop")
        (Select, 0x1b, None, b"select")
        (SelectTyped, 0x1c, Types, b"select_t")
        (TryTable, 0x1f, TryTable, b"try_table")
        (LocalGet, 0x20, Index, b"local.get")
        (LocalSet, 0x21, Index, b"local.set")
        (LocalTee, 0x22, Index, b"local.tee")
        (GlobalGet, 0x23, Index, b"global.get")
        (GlobalSet, 0x24, Index, b"global.set")
        (TableGet, 0x25, Index, b"table.get")
        (TableSet, 0x26, Index, b"table.set")
        (I32Load, 0x28, Memory, b"i32.load")
        (I64Load, 0x29, Memory, b"i64.load")
        (F32Load, 0x2a, Memory, b"f32.load")
        (F64Load, 0x2b, Memory, b"f64.load")
        (I32Load8S, 0x2c, Memory, b"i32.load8_s")
        (I32Load8U, 0x2d, Memory, b"i32.load8_u")
        (I32Load16S, 0x2e, Memory, b"i32.load16_s")
        (I32Load16U, 0x2f, Memory, b"i32.load16_u")
        (I64Load8S, 0x30, Memory, b"i64.load8_s")
        (I64Load8U, 0x31, Memory, b"i64.load8_u")
        (I64Load16S, 0x32, Memory, b"i64.load16_s")
        (I64Load16U, 0x33, Memory, b"i64.load16_u")
        (I64Load32S, 0x34, Memory, b"i64.load32_s")
        (I64Load32U, 0x35, Memory, b"i64.load32_u")
        (I32Store, 0x36, Memory, b"i32.store")
        (I64Store, 0x37, Memory, b"i64.store")
        (F32Store, 0x38, Memory, b"f32.store")
        (F64Store, 0x39, Memory, b"f64.store")
        (I32Store8, 0x3a, Memory, b"i32.store8")
        (I32Store16, 0x3b, Memory, b"i32.store16")
        (I64Store8, 0x3c, Memory, b"i64.store8")
        (I64Store16, 0x3d, Memory, b"i64.store16")
        (I64Store32, 0x3e, Memory, b"i64.store32")
        (MemorySize, 0x3f, Index, b"memory.size")
        (MemoryGrow, 0x40, Index, b"memory.grow")
        (I32Const, 0x41, Signed, b"i32.const")
        (I64Const, 0x42, Signed, b"i64.const")
        (F32Const, 0x43, Float32, b"f32.const")
        (F64Const, 0x44, Float64, b"f64.const")
        (I32Eqz, 0x45, None, b"i32.eqz")
        (I32Eq, 0x46, None, b"i32.eq")
        (I32Ne, 0x47, None, b"i32.ne")
        (I32LtS, 0x48, None, b"i32.lt_s")
        (I32LtU, 0x49, None, b"i32.lt_u")
        (I32GtS, 0x4a, None, b"i32.gt_s")
        (I32GtU, 0x4b, None, b"i32.gt_u")
        (I32LeS, 0x4c, None, b"i32.le_s")
        (I32LeU, 0x4d, None, b"i32.le_u")
        (I32GeS, 0x4e, None, b"i32.ge_s")
        (I32GeU, 0x4f, None, b"i32.ge_u")
        (I64Eqz, 0x50, None, b"i64.eqz")
        (I64Eq, 0x51, None, b"i64.eq")
        (I64Ne, 0x52, None, b"i64.ne")
        (I64LtS, 0x53, None, b"i64.lt_s")
        (I64LtU, 0x54, None, b"i64.lt_u")
        (I64GtS, 0x55, None, b"i64.gt_s")
        (I64GtU, 0x56, None, b"i64.gt_u")
        (I64LeS, 0x57, None, b"i64.le_s")
        (I64LeU, 0x58, None, b"i64.le_u")
        (I64GeS, 0x59, None, b"i64.ge_s")
        (I64GeU, 0x5a, None, b"i64.ge_u")
        (F32Eq, 0x5b, None, b"f32.eq")
        (F32Ne, 0x5c, None, b"f32.ne")
        (F32Lt, 0x5d, None, b"f32.lt")
        (F32Gt, 0x5e, None, b"f32.gt")
        (F32Le, 0x5f, None, b"f32.le")
        (F32Ge, 0x60, None, b"f32.ge")
        (F64Eq, 0x61, None, b"f64.eq")
        (F64Ne, 0x62, None, b"f64.ne")
        (F64Lt, 0x63, None, b"f64.lt")
        (F64Gt, 0x64, None, b"f64.gt")
        (F64Le, 0x65, None, b"f64.le")
        (F64Ge, 0x66, None, b"f64.ge")
        (I32Clz, 0x67, None, b"i32.clz")
        (I32Ctz, 0x68, None, b"i32.ctz")
        (I32Popcnt, 0x69, None, b"i32.popcnt")
        (I32Add, 0x6a, None, b"i32.add")
        (I32Sub, 0x6b, None, b"i32.sub")
        (I32Mul, 0x6c, None, b"i32.mul")
        (I32DivS, 0x6d, None, b"i32.div_s")
        (I32DivU, 0x6e, None, b"i32.div_u")
        (I32RemS, 0x6f, None, b"i32.rem_s")
        (I32RemU, 0x70, None, b"i32.rem_u")
        (I32And, 0x71, None, b"i32.and")
        (I32Or, 0x72, None, b"i32.or")
        (I32Xor, 0x73, None, b"i32.xor")
        (I32Shl, 0x74, None, b"i32.shl")
        (I32ShrS, 0x75, None, b"i32.shr_s")
        (I32ShrU, 0x76, None, b"i32.shr_u")
        (I32Rotl, 0x77, None, b"i32.rotl")
        (I32Rotr, 0x78, None, b"i32.rotr")
        (I64Clz, 0x79, None, b"i64.clz")
        (I64Ctz, 0x7a, None, b"i64.ctz")
        (I64Popcnt, 0x7b, None, b"i64.popcnt")
        (I64Add, 0x7c, None, b"i64.add")
        (I64Sub, 0x7d, None, b"i64.sub")
        (I64Mul, 0x7e, None, b"i64.mul")
        (I64DivS, 0x7f, None, b"i64.div_s")
        (I64DivU, 0x80, None, b"i64.div_u")
        (I64RemS, 0x81, None, b"i64.rem_s")
        (I64RemU, 0x82, None, b"i64.rem_u")
        (I64And, 0x83, None, b"i64.and")
        (I64Or, 0x84, None, b"i64.or")
        (I64Xor, 0x85, None, b"i64.xor")
        (I64Shl, 0x86, None, b"i64.shl")
        (I64ShrS, 0x87, None, b"i64.shr_s")
        (I64ShrU, 0x88, None, b"i64.shr_u")
        (I64Rotl, 0x89, None, b"i64.rotl")
        (I64Rotr, 0x8a, None, b"i64.rotr")
        (F32Abs, 0x8b, None, b"f32.abs")
        (F32Neg, 0x8c, None, b"f32.neg")
        (F32Ceil, 0x8d, None, b"f32.ceil")
        (F32Floor, 0x8e, None, b"f32.floor")
        (F32Trunc, 0x8f, None, b"f32.trunc")
        (F32Nearest, 0x90, None, b"f32.nearest")
        (F32Sqrt, 0x91, None, b"f32.sqrt")
        (F32Add, 0x92, None, b"f32.add")
        (F32Sub, 0x93, None, b"f32.sub")
        (F32Mul, 0x94, None, b"f32.mul")
        (F32Div, 0x95, None, b"f32.div")
        (F32Min, 0x96, None, b"f32.min")
        (F32Max, 0x97, None, b"f32.max")
        (F32Copysign, 0x98, None, b"f32.copysign")
        (F64Abs, 0x99, None, b"f64.abs")
        (F64Neg, 0x9a, None, b"f64.neg")
        (F64Ceil, 0x9b, None, b"f64.ceil")
        (F64Floor, 0x9c, None, b"f64.floor")
        (F64Trunc, 0x9d, None, b"f64.trunc")
        (F64Nearest, 0x9e, None, b"f64.nearest")
        (F64Sqrt, 0x9f, None, b"f64.sqrt")
        (F64Add, 0xa0, None, b"f64.add")
        (F64Sub, 0xa1, None, b"f64.sub")
        (F64Mul, 0xa2, None, b"f64.mul")
        (F64Div, 0xa3, None, b"f64.div")
        (F64Min, 0xa4, None, b"f64.min")
        (F64Max, 0xa5, None, b"f64.max")
        (F64Copysign, 0xa6, None, b"f64.copysign")
        (I32WrapI64, 0xa7, None, b"i32.wrap_i64")
        (I32TruncF32S, 0xa8, None, b"i32.trunc_f32_s")
        (I32TruncF32U, 0xa9, None, b"i32.trunc_f32_u")
        (I32TruncF64S, 0xaa, None, b"i32.trunc_f64_s")
        (I32TruncF64U, 0xab, None, b"i32.trunc_f64_u")
        (I64ExtendI32S, 0xac, None, b"i64.extend_i32_s")
        (I64ExtendI32U, 0xad, None, b"i64.extend_i32_u")
        (I64TruncF32S, 0xae, None, b"i64.trunc_f32_s")
        (I64TruncF32U, 0xaf, None, b"i64.trunc_f32_u")
        (I64TruncF64S, 0xb0, None, b"i64.trunc_f64_s")
        (I64TruncF64U, 0xb1, None, b"i64.trunc_f64_u")
        (F32ConvertI32S, 0xb2, None, b"f32.convert_i32_s")
        (F32ConvertI32U, 0xb3, None, b"f32.convert_i32_u")
        (F32ConvertI64S, 0xb4, None, b"f32.convert_i64_s")
        (F32ConvertI64U, 0xb5, None, b"f32.convert_i64_u")
        (F32DemoteF64, 0xb6, None, b"f32.demote_f64")
        (F64ConvertI32S, 0xb7, None, b"f64.convert_i32_s")
        (F64ConvertI32U, 0xb8, None, b"f64.convert_i32_u")
        (F64ConvertI64S, 0xb9, None, b"f64.convert_i64_s")
        (F64ConvertI64U, 0xba, None, b"f64.convert_i64_u")
        (F64PromoteF32, 0xbb, None, b"f64.promote_f32")
        (I32ReinterpretF32, 0xbc, None, b"i32.reinterpret_f32")
        (I64ReinterpretF64, 0xbd, None, b"i64.reinterpret_f64")
        (F32ReinterpretI32, 0xbe, None, b"f32.reinterpret_i32")
        (F64ReinterpretI64, 0xbf, None, b"f64.reinterpret_i64")
        (I32Extend8S, 0xc0, None, b"i32.extend8_s")
        (I32Extend16S, 0xc1, None, b"i32.extend16_s")
        (I64Extend8S, 0xc2, None, b"i64.extend8_s")
        (I64Extend16S, 0xc3, None, b"i64.extend16_s")
        (I64Extend32S, 0xc4, None, b"i64.extend32_s")
        (RefNull, 0xd0, Signed, b"ref.null")
        (RefIsNull, 0xd1, None, b"ref.is_null")
        (RefFunc, 0xd2, Index, b"ref.func")
        (I32TruncSatF32S, 0xfc00, None, b"i32.trunc_sat_f32_s")
        (I32TruncSatF32U, 0xfc01, None, b"i32.trunc_sat_f32_u")
        (I32TruncSatF64S, 0xfc02, None, b"i32.trunc_sat_f64_s")
        (I32TruncSatF64U, 0xfc03, None, b"i32.trunc_sat_f64_u")
        (I64TruncSatF32S, 0xfc04, None, b"i64.trunc_sat_f32_s")
        (I64TruncSatF32U, 0xfc05, None, b"i64.trunc_sat_f32_u")
        (I64TruncSatF64S, 0xfc06, None, b"i64.trunc_sat_f64_s")
        (I64TruncSatF64U, 0xfc07, None, b"i64.trunc_sat_f64_u")
        (MemoryCopy, 0xfc0a, Indices, b"memory.copy")
        (MemoryFill, 0xfc0b, Index, b"memory.fill")
        (TableCopy, 0xfc0e, Indices, b"table.copy")
        (TableGrow, 0xfc0f, Index, b"table.grow")
        (TableSize, 0xfc10, Index, b"table.size")
        (TableFill, 0xfc11, Index, b"table.fill")
    }
    atomic {
        (AtomicFence, 0xfe03, Byte, b"atomic.fence", Fence, Void, 0)
        (I32AtomicLoad, 0xfe10, Memory, b"i32.atomic.load", Load, I32, 2)
        (I64AtomicLoad, 0xfe11, Memory, b"i64.atomic.load", Load, I64, 3)
        (I32AtomicLoad8U, 0xfe12, Memory, b"i32.atomic.load8_u", Load, I32, 0)
        (I32AtomicLoad16U, 0xfe13, Memory, b"i32.atomic.load16_u", Load, I32, 1)
        (I64AtomicLoad8U, 0xfe14, Memory, b"i64.atomic.load8_u", Load, I64, 0)
        (I64AtomicLoad16U, 0xfe15, Memory, b"i64.atomic.load16_u", Load, I64, 1)
        (I64AtomicLoad32U, 0xfe16, Memory, b"i64.atomic.load32_u", Load, I64, 2)
        (I32AtomicStore, 0xfe17, Memory, b"i32.atomic.store", Store, I32, 2)
        (I64AtomicStore, 0xfe18, Memory, b"i64.atomic.store", Store, I64, 3)
        (I32AtomicStore8, 0xfe19, Memory, b"i32.atomic.store8", Store, I32, 0)
        (I32AtomicStore16, 0xfe1a, Memory, b"i32.atomic.store16", Store, I32, 1)
        (I64AtomicStore8, 0xfe1b, Memory, b"i64.atomic.store8", Store, I64, 0)
        (I64AtomicStore16, 0xfe1c, Memory, b"i64.atomic.store16", Store, I64, 1)
        (I64AtomicStore32, 0xfe1d, Memory, b"i64.atomic.store32", Store, I64, 2)
        (I32AtomicRmwAdd, 0xfe1e, Memory, b"i32.atomic.rmw.add", Rmw, I32, 2)
        (I64AtomicRmwAdd, 0xfe1f, Memory, b"i64.atomic.rmw.add", Rmw, I64, 3)
        (I32AtomicRmw8AddU, 0xfe20, Memory, b"i32.atomic.rmw8.add_u", Rmw, I32, 0)
        (I32AtomicRmw16AddU, 0xfe21, Memory, b"i32.atomic.rmw16.add_u", Rmw, I32, 1)
        (I64AtomicRmw8AddU, 0xfe22, Memory, b"i64.atomic.rmw8.add_u", Rmw, I64, 0)
        (I64AtomicRmw16AddU, 0xfe23, Memory, b"i64.atomic.rmw16.add_u", Rmw, I64, 1)
        (I64AtomicRmw32AddU, 0xfe24, Memory, b"i64.atomic.rmw32.add_u", Rmw, I64, 2)
        (I32AtomicRmwSub, 0xfe25, Memory, b"i32.atomic.rmw.sub", Rmw, I32, 2)
        (I64AtomicRmwSub, 0xfe26, Memory, b"i64.atomic.rmw.sub", Rmw, I64, 3)
        (I32AtomicRmw8SubU, 0xfe27, Memory, b"i32.atomic.rmw8.sub_u", Rmw, I32, 0)
        (I32AtomicRmw16SubU, 0xfe28, Memory, b"i32.atomic.rmw16.sub_u", Rmw, I32, 1)
        (I64AtomicRmw8SubU, 0xfe29, Memory, b"i64.atomic.rmw8.sub_u", Rmw, I64, 0)
        (I64AtomicRmw16SubU, 0xfe2a, Memory, b"i64.atomic.rmw16.sub_u", Rmw, I64, 1)
        (I64AtomicRmw32SubU, 0xfe2b, Memory, b"i64.atomic.rmw32.sub_u", Rmw, I64, 2)
        (I32AtomicRmwAnd, 0xfe2c, Memory, b"i32.atomic.rmw.and", Rmw, I32, 2)
        (I64AtomicRmwAnd, 0xfe2d, Memory, b"i64.atomic.rmw.and", Rmw, I64, 3)
        (I32AtomicRmw8AndU, 0xfe2e, Memory, b"i32.atomic.rmw8.and_u", Rmw, I32, 0)
        (I32AtomicRmw16AndU, 0xfe2f, Memory, b"i32.atomic.rmw16.and_u", Rmw, I32, 1)
        (I64AtomicRmw8AndU, 0xfe30, Memory, b"i64.atomic.rmw8.and_u", Rmw, I64, 0)
        (I64AtomicRmw16AndU, 0xfe31, Memory, b"i64.atomic.rmw16.and_u", Rmw, I64, 1)
        (I64AtomicRmw32AndU, 0xfe32, Memory, b"i64.atomic.rmw32.and_u", Rmw, I64, 2)
        (I32AtomicRmwOr, 0xfe33, Memory, b"i32.atomic.rmw.or", Rmw, I32, 2)
        (I64AtomicRmwOr, 0xfe34, Memory, b"i64.atomic.rmw.or", Rmw, I64, 3)
        (I32AtomicRmw8OrU, 0xfe35, Memory, b"i32.atomic.rmw8.or_u", Rmw, I32, 0)
        (I32AtomicRmw16OrU, 0xfe36, Memory, b"i32.atomic.rmw16.or_u", Rmw, I32, 1)
        (I64AtomicRmw8OrU, 0xfe37, Memory, b"i64.atomic.rmw8.or_u", Rmw, I64, 0)
        (I64AtomicRmw16OrU, 0xfe38, Memory, b"i64.atomic.rmw16.or_u", Rmw, I64, 1)
        (I64AtomicRmw32OrU, 0xfe39, Memory, b"i64.atomic.rmw32.or_u", Rmw, I64, 2)
        (I32AtomicRmwXor, 0xfe3a, Memory, b"i32.atomic.rmw.xor", Rmw, I32, 2)
        (I64AtomicRmwXor, 0xfe3b, Memory, b"i64.atomic.rmw.xor", Rmw, I64, 3)
        (I32AtomicRmw8XorU, 0xfe3c, Memory, b"i32.atomic.rmw8.xor_u", Rmw, I32, 0)
        (I32AtomicRmw16XorU, 0xfe3d, Memory, b"i32.atomic.rmw16.xor_u", Rmw, I32, 1)
        (I64AtomicRmw8XorU, 0xfe3e, Memory, b"i64.atomic.rmw8.xor_u", Rmw, I64, 0)
        (I64AtomicRmw16XorU, 0xfe3f, Memory, b"i64.atomic.rmw16.xor_u", Rmw, I64, 1)
        (I64AtomicRmw32XorU, 0xfe40, Memory, b"i64.atomic.rmw32.xor_u", Rmw, I64, 2)
        (I32AtomicRmwXchg, 0xfe41, Memory, b"i32.atomic.rmw.xchg", Rmw, I32, 2)
        (I64AtomicRmwXchg, 0xfe42, Memory, b"i64.atomic.rmw.xchg", Rmw, I64, 3)
        (I32AtomicRmw8XchgU, 0xfe43, Memory, b"i32.atomic.rmw8.xchg_u", Rmw, I32, 0)
        (I32AtomicRmw16XchgU, 0xfe44, Memory, b"i32.atomic.rmw16.xchg_u", Rmw, I32, 1)
        (I64AtomicRmw8XchgU, 0xfe45, Memory, b"i64.atomic.rmw8.xchg_u", Rmw, I64, 0)
        (I64AtomicRmw16XchgU, 0xfe46, Memory, b"i64.atomic.rmw16.xchg_u", Rmw, I64, 1)
        (I64AtomicRmw32XchgU, 0xfe47, Memory, b"i64.atomic.rmw32.xchg_u", Rmw, I64, 2)
        (I32AtomicRmwCmpxchg, 0xfe48, Memory, b"i32.atomic.rmw.cmpxchg", CmpXchg, I32, 2)
        (I64AtomicRmwCmpxchg, 0xfe49, Memory, b"i64.atomic.rmw.cmpxchg", CmpXchg, I64, 3)
        (I32AtomicRmw8CmpxchgU, 0xfe4a, Memory, b"i32.atomic.rmw8.cmpxchg_u", CmpXchg, I32, 0)
        (I32AtomicRmw16CmpxchgU, 0xfe4b, Memory, b"i32.atomic.rmw16.cmpxchg_u", CmpXchg, I32, 1)
        (I64AtomicRmw8CmpxchgU, 0xfe4c, Memory, b"i64.atomic.rmw8.cmpxchg_u", CmpXchg, I64, 0)
        (I64AtomicRmw16CmpxchgU, 0xfe4d, Memory, b"i64.atomic.rmw16.cmpxchg_u", CmpXchg, I64, 1)
        (I64AtomicRmw32CmpxchgU, 0xfe4e, Memory, b"i64.atomic.rmw32.cmpxchg_u", CmpXchg, I64, 2)
    }
    simd {
        (V128Load, 0xfd00, Memory, b"v128.load", Load, 0, 4)
        (V128Load8x8S, 0xfd01, Memory, b"v128.load8x8_s", Load, 0, 3)
        (V128Load8x8U, 0xfd02, Memory, b"v128.load8x8_u", Load, 0, 3)
        (V128Load16x4S, 0xfd03, Memory, b"v128.load16x4_s", Load, 0, 3)
        (V128Load16x4U, 0xfd04, Memory, b"v128.load16x4_u", Load, 0, 3)
        (V128Load32x2S, 0xfd05, Memory, b"v128.load32x2_s", Load, 0, 3)
        (V128Load32x2U, 0xfd06, Memory, b"v128.load32x2_u", Load, 0, 3)
        (V128Load8Splat, 0xfd07, Memory, b"v128.load8_splat", Load, 0, 0)
        (V128Load16Splat, 0xfd08, Memory, b"v128.load16_splat", Load, 0, 1)
        (V128Load32Splat, 0xfd09, Memory, b"v128.load32_splat", Load, 0, 2)
        (V128Load64Splat, 0xfd0a, Memory, b"v128.load64_splat", Load, 0, 3)
        (V128Store, 0xfd0b, Memory, b"v128.store", Store, 0, 4)
        (V128Const, 0xfd0c, Bytes16, b"v128.const", Constant, 0, 0)
        (I8x16Shuffle, 0xfd0d, Shuffle, b"i8x16.shuffle", Binary, 0, 0)
        (I8x16Swizzle, 0xfd0e, None, b"i8x16.swizzle", Binary, 0, 0)
        (I8x16Splat, 0xfd0f, None, b"i8x16.splat", SplatI32, 0, 0)
        (I16x8Splat, 0xfd10, None, b"i16x8.splat", SplatI32, 0, 0)
        (I32x4Splat, 0xfd11, None, b"i32x4.splat", SplatI32, 0, 0)
        (I64x2Splat, 0xfd12, None, b"i64x2.splat", SplatI64, 0, 0)
        (F32x4Splat, 0xfd13, None, b"f32x4.splat", SplatF32, 0, 0)
        (F64x2Splat, 0xfd14, None, b"f64x2.splat", SplatF64, 0, 0)
        (I8x16ExtractLaneS, 0xfd15, Lane, b"i8x16.extract_lane_s", ExtractI32, 16, 0)
        (I8x16ExtractLaneU, 0xfd16, Lane, b"i8x16.extract_lane_u", ExtractI32, 16, 0)
        (I8x16ReplaceLane, 0xfd17, Lane, b"i8x16.replace_lane", ReplaceI32, 16, 0)
        (I16x8ExtractLaneS, 0xfd18, Lane, b"i16x8.extract_lane_s", ExtractI32, 8, 0)
        (I16x8ExtractLaneU, 0xfd19, Lane, b"i16x8.extract_lane_u", ExtractI32, 8, 0)
        (I16x8ReplaceLane, 0xfd1a, Lane, b"i16x8.replace_lane", ReplaceI32, 8, 0)
        (I32x4ExtractLane, 0xfd1b, Lane, b"i32x4.extract_lane", ExtractI32, 4, 0)
        (I32x4ReplaceLane, 0xfd1c, Lane, b"i32x4.replace_lane", ReplaceI32, 4, 0)
        (I64x2ExtractLane, 0xfd1d, Lane, b"i64x2.extract_lane", ExtractI64, 2, 0)
        (I64x2ReplaceLane, 0xfd1e, Lane, b"i64x2.replace_lane", ReplaceI64, 2, 0)
        (F32x4ExtractLane, 0xfd1f, Lane, b"f32x4.extract_lane", ExtractF32, 4, 0)
        (F32x4ReplaceLane, 0xfd20, Lane, b"f32x4.replace_lane", ReplaceF32, 4, 0)
        (F64x2ExtractLane, 0xfd21, Lane, b"f64x2.extract_lane", ExtractF64, 2, 0)
        (F64x2ReplaceLane, 0xfd22, Lane, b"f64x2.replace_lane", ReplaceF64, 2, 0)
        (I8x16Eq, 0xfd23, None, b"i8x16.eq", Binary, 0, 0)
        (I8x16Ne, 0xfd24, None, b"i8x16.ne", Binary, 0, 0)
        (I8x16LtS, 0xfd25, None, b"i8x16.lt_s", Binary, 0, 0)
        (I8x16LtU, 0xfd26, None, b"i8x16.lt_u", Binary, 0, 0)
        (I8x16GtS, 0xfd27, None, b"i8x16.gt_s", Binary, 0, 0)
        (I8x16GtU, 0xfd28, None, b"i8x16.gt_u", Binary, 0, 0)
        (I8x16LeS, 0xfd29, None, b"i8x16.le_s", Binary, 0, 0)
        (I8x16LeU, 0xfd2a, None, b"i8x16.le_u", Binary, 0, 0)
        (I8x16GeS, 0xfd2b, None, b"i8x16.ge_s", Binary, 0, 0)
        (I8x16GeU, 0xfd2c, None, b"i8x16.ge_u", Binary, 0, 0)
        (I16x8Eq, 0xfd2d, None, b"i16x8.eq", Binary, 0, 0)
        (I16x8Ne, 0xfd2e, None, b"i16x8.ne", Binary, 0, 0)
        (I16x8LtS, 0xfd2f, None, b"i16x8.lt_s", Binary, 0, 0)
        (I16x8LtU, 0xfd30, None, b"i16x8.lt_u", Binary, 0, 0)
        (I16x8GtS, 0xfd31, None, b"i16x8.gt_s", Binary, 0, 0)
        (I16x8GtU, 0xfd32, None, b"i16x8.gt_u", Binary, 0, 0)
        (I16x8LeS, 0xfd33, None, b"i16x8.le_s", Binary, 0, 0)
        (I16x8LeU, 0xfd34, None, b"i16x8.le_u", Binary, 0, 0)
        (I16x8GeS, 0xfd35, None, b"i16x8.ge_s", Binary, 0, 0)
        (I16x8GeU, 0xfd36, None, b"i16x8.ge_u", Binary, 0, 0)
        (I32x4Eq, 0xfd37, None, b"i32x4.eq", Binary, 0, 0)
        (I32x4Ne, 0xfd38, None, b"i32x4.ne", Binary, 0, 0)
        (I32x4LtS, 0xfd39, None, b"i32x4.lt_s", Binary, 0, 0)
        (I32x4LtU, 0xfd3a, None, b"i32x4.lt_u", Binary, 0, 0)
        (I32x4GtS, 0xfd3b, None, b"i32x4.gt_s", Binary, 0, 0)
        (I32x4GtU, 0xfd3c, None, b"i32x4.gt_u", Binary, 0, 0)
        (I32x4LeS, 0xfd3d, None, b"i32x4.le_s", Binary, 0, 0)
        (I32x4LeU, 0xfd3e, None, b"i32x4.le_u", Binary, 0, 0)
        (I32x4GeS, 0xfd3f, None, b"i32x4.ge_s", Binary, 0, 0)
        (I32x4GeU, 0xfd40, None, b"i32x4.ge_u", Binary, 0, 0)
        (F32x4Eq, 0xfd41, None, b"f32x4.eq", Binary, 0, 0)
        (F32x4Ne, 0xfd42, None, b"f32x4.ne", Binary, 0, 0)
        (F32x4Lt, 0xfd43, None, b"f32x4.lt", Binary, 0, 0)
        (F32x4Gt, 0xfd44, None, b"f32x4.gt", Binary, 0, 0)
        (F32x4Le, 0xfd45, None, b"f32x4.le", Binary, 0, 0)
        (F32x4Ge, 0xfd46, None, b"f32x4.ge", Binary, 0, 0)
        (F64x2Eq, 0xfd47, None, b"f64x2.eq", Binary, 0, 0)
        (F64x2Ne, 0xfd48, None, b"f64x2.ne", Binary, 0, 0)
        (F64x2Lt, 0xfd49, None, b"f64x2.lt", Binary, 0, 0)
        (F64x2Gt, 0xfd4a, None, b"f64x2.gt", Binary, 0, 0)
        (F64x2Le, 0xfd4b, None, b"f64x2.le", Binary, 0, 0)
        (F64x2Ge, 0xfd4c, None, b"f64x2.ge", Binary, 0, 0)
        (V128Not, 0xfd4d, None, b"v128.not", Unary, 0, 0)
        (V128And, 0xfd4e, None, b"v128.and", Binary, 0, 0)
        (V128Andnot, 0xfd4f, None, b"v128.andnot", Binary, 0, 0)
        (V128Or, 0xfd50, None, b"v128.or", Binary, 0, 0)
        (V128Xor, 0xfd51, None, b"v128.xor", Binary, 0, 0)
        (V128Bitselect, 0xfd52, None, b"v128.bitselect", Ternary, 0, 0)
        (V128AnyTrue, 0xfd53, None, b"v128.any_true", ToI32, 0, 0)
        (V128Load8Lane, 0xfd54, MemoryLane, b"v128.load8_lane", LoadLane, 16, 0)
        (V128Load16Lane, 0xfd55, MemoryLane, b"v128.load16_lane", LoadLane, 8, 1)
        (V128Load32Lane, 0xfd56, MemoryLane, b"v128.load32_lane", LoadLane, 4, 2)
        (V128Load64Lane, 0xfd57, MemoryLane, b"v128.load64_lane", LoadLane, 2, 3)
        (V128Store8Lane, 0xfd58, MemoryLane, b"v128.store8_lane", Store, 16, 0)
        (V128Store16Lane, 0xfd59, MemoryLane, b"v128.store16_lane", Store, 8, 1)
        (V128Store32Lane, 0xfd5a, MemoryLane, b"v128.store32_lane", Store, 4, 2)
        (V128Store64Lane, 0xfd5b, MemoryLane, b"v128.store64_lane", Store, 2, 3)
        (V128Load32Zero, 0xfd5c, Memory, b"v128.load32_zero", Load, 0, 2)
        (V128Load64Zero, 0xfd5d, Memory, b"v128.load64_zero", Load, 0, 3)
        (F32x4DemoteF64x2Zero, 0xfd5e, None, b"f32x4.demote_f64x2_zero", Unary, 0, 0)
        (F64x2PromoteLowF32x4, 0xfd5f, None, b"f64x2.promote_low_f32x4", Unary, 0, 0)
        (I8x16Abs, 0xfd60, None, b"i8x16.abs", Unary, 0, 0)
        (I8x16Neg, 0xfd61, None, b"i8x16.neg", Unary, 0, 0)
        (I8x16Popcnt, 0xfd62, None, b"i8x16.popcnt", Unary, 0, 0)
        (I8x16AllTrue, 0xfd63, None, b"i8x16.all_true", ToI32, 0, 0)
        (I8x16Bitmask, 0xfd64, None, b"i8x16.bitmask", ToI32, 0, 0)
        (I8x16NarrowI16x8S, 0xfd65, None, b"i8x16.narrow_i16x8_s", Binary, 0, 0)
        (I8x16NarrowI16x8U, 0xfd66, None, b"i8x16.narrow_i16x8_u", Binary, 0, 0)
        (F32x4Ceil, 0xfd67, None, b"f32x4.ceil", Unary, 0, 0)
        (F32x4Floor, 0xfd68, None, b"f32x4.floor", Unary, 0, 0)
        (F32x4Trunc, 0xfd69, None, b"f32x4.trunc", Unary, 0, 0)
        (F32x4Nearest, 0xfd6a, None, b"f32x4.nearest", Unary, 0, 0)
        (I8x16Shl, 0xfd6b, None, b"i8x16.shl", Shift, 0, 0)
        (I8x16ShrS, 0xfd6c, None, b"i8x16.shr_s", Shift, 0, 0)
        (I8x16ShrU, 0xfd6d, None, b"i8x16.shr_u", Shift, 0, 0)
        (I8x16Add, 0xfd6e, None, b"i8x16.add", Binary, 0, 0)
        (I8x16AddSatS, 0xfd6f, None, b"i8x16.add_sat_s", Binary, 0, 0)
        (I8x16AddSatU, 0xfd70, None, b"i8x16.add_sat_u", Binary, 0, 0)
        (I8x16Sub, 0xfd71, None, b"i8x16.sub", Binary, 0, 0)
        (I8x16SubSatS, 0xfd72, None, b"i8x16.sub_sat_s", Binary, 0, 0)
        (I8x16SubSatU, 0xfd73, None, b"i8x16.sub_sat_u", Binary, 0, 0)
        (F64x2Ceil, 0xfd74, None, b"f64x2.ceil", Unary, 0, 0)
        (F64x2Floor, 0xfd75, None, b"f64x2.floor", Unary, 0, 0)
        (I8x16MinS, 0xfd76, None, b"i8x16.min_s", Binary, 0, 0)
        (I8x16MinU, 0xfd77, None, b"i8x16.min_u", Binary, 0, 0)
        (I8x16MaxS, 0xfd78, None, b"i8x16.max_s", Binary, 0, 0)
        (I8x16MaxU, 0xfd79, None, b"i8x16.max_u", Binary, 0, 0)
        (F64x2Trunc, 0xfd7a, None, b"f64x2.trunc", Unary, 0, 0)
        (I8x16AvgrU, 0xfd7b, None, b"i8x16.avgr_u", Binary, 0, 0)
        (I16x8ExtaddPairwiseI8x16S, 0xfd7c, None, b"i16x8.extadd_pairwise_i8x16_s", Unary, 0, 0)
        (I16x8ExtaddPairwiseI8x16U, 0xfd7d, None, b"i16x8.extadd_pairwise_i8x16_u", Unary, 0, 0)
        (I32x4ExtaddPairwiseI16x8S, 0xfd7e, None, b"i32x4.extadd_pairwise_i16x8_s", Unary, 0, 0)
        (I32x4ExtaddPairwiseI16x8U, 0xfd7f, None, b"i32x4.extadd_pairwise_i16x8_u", Unary, 0, 0)
        (I16x8Abs, 0xfd80, None, b"i16x8.abs", Unary, 0, 0)
        (I16x8Neg, 0xfd81, None, b"i16x8.neg", Unary, 0, 0)
        (I16x8Q15mulrSatS, 0xfd82, None, b"i16x8.q15mulr_sat_s", Binary, 0, 0)
        (I16x8AllTrue, 0xfd83, None, b"i16x8.all_true", ToI32, 0, 0)
        (I16x8Bitmask, 0xfd84, None, b"i16x8.bitmask", ToI32, 0, 0)
        (I16x8NarrowI32x4S, 0xfd85, None, b"i16x8.narrow_i32x4_s", Binary, 0, 0)
        (I16x8NarrowI32x4U, 0xfd86, None, b"i16x8.narrow_i32x4_u", Binary, 0, 0)
        (I16x8ExtendLowI8x16S, 0xfd87, None, b"i16x8.extend_low_i8x16_s", Unary, 0, 0)
        (I16x8ExtendHighI8x16S, 0xfd88, None, b"i16x8.extend_high_i8x16_s", Unary, 0, 0)
        (I16x8ExtendLowI8x16U, 0xfd89, None, b"i16x8.extend_low_i8x16_u", Unary, 0, 0)
        (I16x8ExtendHighI8x16U, 0xfd8a, None, b"i16x8.extend_high_i8x16_u", Unary, 0, 0)
        (I16x8Shl, 0xfd8b, None, b"i16x8.shl", Shift, 0, 0)
        (I16x8ShrS, 0xfd8c, None, b"i16x8.shr_s", Shift, 0, 0)
        (I16x8ShrU, 0xfd8d, None, b"i16x8.shr_u", Shift, 0, 0)
        (I16x8Add, 0xfd8e, None, b"i16x8.add", Binary, 0, 0)
        (I16x8AddSatS, 0xfd8f, None, b"i16x8.add_sat_s", Binary, 0, 0)
        (I16x8AddSatU, 0xfd90, None, b"i16x8.add_sat_u", Binary, 0, 0)
        (I16x8Sub, 0xfd91, None, b"i16x8.sub", Binary, 0, 0)
        (I16x8SubSatS, 0xfd92, None, b"i16x8.sub_sat_s", Binary, 0, 0)
        (I16x8SubSatU, 0xfd93, None, b"i16x8.sub_sat_u", Binary, 0, 0)
        (F64x2Nearest, 0xfd94, None, b"f64x2.nearest", Unary, 0, 0)
        (I16x8Mul, 0xfd95, None, b"i16x8.mul", Binary, 0, 0)
        (I16x8MinS, 0xfd96, None, b"i16x8.min_s", Binary, 0, 0)
        (I16x8MinU, 0xfd97, None, b"i16x8.min_u", Binary, 0, 0)
        (I16x8MaxS, 0xfd98, None, b"i16x8.max_s", Binary, 0, 0)
        (I16x8MaxU, 0xfd99, None, b"i16x8.max_u", Binary, 0, 0)
        (I16x8AvgrU, 0xfd9b, None, b"i16x8.avgr_u", Binary, 0, 0)
        (I16x8ExtmulLowI8x16S, 0xfd9c, None, b"i16x8.extmul_low_i8x16_s", Binary, 0, 0)
        (I16x8ExtmulHighI8x16S, 0xfd9d, None, b"i16x8.extmul_high_i8x16_s", Binary, 0, 0)
        (I16x8ExtmulLowI8x16U, 0xfd9e, None, b"i16x8.extmul_low_i8x16_u", Binary, 0, 0)
        (I16x8ExtmulHighI8x16U, 0xfd9f, None, b"i16x8.extmul_high_i8x16_u", Binary, 0, 0)
        (I32x4Abs, 0xfda0, None, b"i32x4.abs", Unary, 0, 0)
        (I32x4Neg, 0xfda1, None, b"i32x4.neg", Unary, 0, 0)
        (I32x4AllTrue, 0xfda3, None, b"i32x4.all_true", ToI32, 0, 0)
        (I32x4Bitmask, 0xfda4, None, b"i32x4.bitmask", ToI32, 0, 0)
        (I32x4ExtendLowI16x8S, 0xfda7, None, b"i32x4.extend_low_i16x8_s", Unary, 0, 0)
        (I32x4ExtendHighI16x8S, 0xfda8, None, b"i32x4.extend_high_i16x8_s", Unary, 0, 0)
        (I32x4ExtendLowI16x8U, 0xfda9, None, b"i32x4.extend_low_i16x8_u", Unary, 0, 0)
        (I32x4ExtendHighI16x8U, 0xfdaa, None, b"i32x4.extend_high_i16x8_u", Unary, 0, 0)
        (I32x4Shl, 0xfdab, None, b"i32x4.shl", Shift, 0, 0)
        (I32x4ShrS, 0xfdac, None, b"i32x4.shr_s", Shift, 0, 0)
        (I32x4ShrU, 0xfdad, None, b"i32x4.shr_u", Shift, 0, 0)
        (I32x4Add, 0xfdae, None, b"i32x4.add", Binary, 0, 0)
        (I32x4Sub, 0xfdb1, None, b"i32x4.sub", Binary, 0, 0)
        (I32x4Mul, 0xfdb5, None, b"i32x4.mul", Binary, 0, 0)
        (I32x4MinS, 0xfdb6, None, b"i32x4.min_s", Binary, 0, 0)
        (I32x4MinU, 0xfdb7, None, b"i32x4.min_u", Binary, 0, 0)
        (I32x4MaxS, 0xfdb8, None, b"i32x4.max_s", Binary, 0, 0)
        (I32x4MaxU, 0xfdb9, None, b"i32x4.max_u", Binary, 0, 0)
        (I32x4DotI16x8S, 0xfdba, None, b"i32x4.dot_i16x8_s", Binary, 0, 0)
        (I32x4ExtmulLowI16x8S, 0xfdbc, None, b"i32x4.extmul_low_i16x8_s", Binary, 0, 0)
        (I32x4ExtmulHighI16x8S, 0xfdbd, None, b"i32x4.extmul_high_i16x8_s", Binary, 0, 0)
        (I32x4ExtmulLowI16x8U, 0xfdbe, None, b"i32x4.extmul_low_i16x8_u", Binary, 0, 0)
        (I32x4ExtmulHighI16x8U, 0xfdbf, None, b"i32x4.extmul_high_i16x8_u", Binary, 0, 0)
        (I64x2Abs, 0xfdc0, None, b"i64x2.abs", Unary, 0, 0)
        (I64x2Neg, 0xfdc1, None, b"i64x2.neg", Unary, 0, 0)
        (I64x2AllTrue, 0xfdc3, None, b"i64x2.all_true", ToI32, 0, 0)
        (I64x2Bitmask, 0xfdc4, None, b"i64x2.bitmask", ToI32, 0, 0)
        (I64x2ExtendLowI32x4S, 0xfdc7, None, b"i64x2.extend_low_i32x4_s", Unary, 0, 0)
        (I64x2ExtendHighI32x4S, 0xfdc8, None, b"i64x2.extend_high_i32x4_s", Unary, 0, 0)
        (I64x2ExtendLowI32x4U, 0xfdc9, None, b"i64x2.extend_low_i32x4_u", Unary, 0, 0)
        (I64x2ExtendHighI32x4U, 0xfdca, None, b"i64x2.extend_high_i32x4_u", Unary, 0, 0)
        (I64x2Shl, 0xfdcb, None, b"i64x2.shl", Shift, 0, 0)
        (I64x2ShrS, 0xfdcc, None, b"i64x2.shr_s", Shift, 0, 0)
        (I64x2ShrU, 0xfdcd, None, b"i64x2.shr_u", Shift, 0, 0)
        (I64x2Add, 0xfdce, None, b"i64x2.add", Binary, 0, 0)
        (I64x2Sub, 0xfdd1, None, b"i64x2.sub", Binary, 0, 0)
        (I64x2Mul, 0xfdd5, None, b"i64x2.mul", Binary, 0, 0)
        (I64x2Eq, 0xfdd6, None, b"i64x2.eq", Binary, 0, 0)
        (I64x2Ne, 0xfdd7, None, b"i64x2.ne", Binary, 0, 0)
        (I64x2LtS, 0xfdd8, None, b"i64x2.lt_s", Binary, 0, 0)
        (I64x2GtS, 0xfdd9, None, b"i64x2.gt_s", Binary, 0, 0)
        (I64x2LeS, 0xfdda, None, b"i64x2.le_s", Binary, 0, 0)
        (I64x2GeS, 0xfddb, None, b"i64x2.ge_s", Binary, 0, 0)
        (I64x2ExtmulLowI32x4S, 0xfddc, None, b"i64x2.extmul_low_i32x4_s", Binary, 0, 0)
        (I64x2ExtmulHighI32x4S, 0xfddd, None, b"i64x2.extmul_high_i32x4_s", Binary, 0, 0)
        (I64x2ExtmulLowI32x4U, 0xfdde, None, b"i64x2.extmul_low_i32x4_u", Binary, 0, 0)
        (I64x2ExtmulHighI32x4U, 0xfddf, None, b"i64x2.extmul_high_i32x4_u", Binary, 0, 0)
        (F32x4Abs, 0xfde0, None, b"f32x4.abs", Unary, 0, 0)
        (F32x4Neg, 0xfde1, None, b"f32x4.neg", Unary, 0, 0)
        (F32x4Sqrt, 0xfde3, None, b"f32x4.sqrt", Unary, 0, 0)
        (F32x4Add, 0xfde4, None, b"f32x4.add", Binary, 0, 0)
        (F32x4Sub, 0xfde5, None, b"f32x4.sub", Binary, 0, 0)
        (F32x4Mul, 0xfde6, None, b"f32x4.mul", Binary, 0, 0)
        (F32x4Div, 0xfde7, None, b"f32x4.div", Binary, 0, 0)
        (F32x4Min, 0xfde8, None, b"f32x4.min", Binary, 0, 0)
        (F32x4Max, 0xfde9, None, b"f32x4.max", Binary, 0, 0)
        (F32x4Pmin, 0xfdea, None, b"f32x4.pmin", Binary, 0, 0)
        (F32x4Pmax, 0xfdeb, None, b"f32x4.pmax", Binary, 0, 0)
        (F64x2Abs, 0xfdec, None, b"f64x2.abs", Unary, 0, 0)
        (F64x2Neg, 0xfded, None, b"f64x2.neg", Unary, 0, 0)
        (F64x2Sqrt, 0xfdef, None, b"f64x2.sqrt", Unary, 0, 0)
        (F64x2Add, 0xfdf0, None, b"f64x2.add", Binary, 0, 0)
        (F64x2Sub, 0xfdf1, None, b"f64x2.sub", Binary, 0, 0)
        (F64x2Mul, 0xfdf2, None, b"f64x2.mul", Binary, 0, 0)
        (F64x2Div, 0xfdf3, None, b"f64x2.div", Binary, 0, 0)
        (F64x2Min, 0xfdf4, None, b"f64x2.min", Binary, 0, 0)
        (F64x2Max, 0xfdf5, None, b"f64x2.max", Binary, 0, 0)
        (F64x2Pmin, 0xfdf6, None, b"f64x2.pmin", Binary, 0, 0)
        (F64x2Pmax, 0xfdf7, None, b"f64x2.pmax", Binary, 0, 0)
        (I32x4TruncSatF32x4S, 0xfdf8, None, b"i32x4.trunc_sat_f32x4_s", Unary, 0, 0)
        (I32x4TruncSatF32x4U, 0xfdf9, None, b"i32x4.trunc_sat_f32x4_u", Unary, 0, 0)
        (F32x4ConvertI32x4S, 0xfdfa, None, b"f32x4.convert_i32x4_s", Unary, 0, 0)
        (F32x4ConvertI32x4U, 0xfdfb, None, b"f32x4.convert_i32x4_u", Unary, 0, 0)
        (I32x4TruncSatF64x2SZero, 0xfdfc, None, b"i32x4.trunc_sat_f64x2_s_zero", Unary, 0, 0)
        (I32x4TruncSatF64x2UZero, 0xfdfd, None, b"i32x4.trunc_sat_f64x2_u_zero", Unary, 0, 0)
        (F64x2ConvertLowI32x4S, 0xfdfe, None, b"f64x2.convert_low_i32x4_s", Unary, 0, 0)
        (F64x2ConvertLowI32x4U, 0xfdff, None, b"f64x2.convert_low_i32x4_u", Unary, 0, 0)
    }
}

pub fn read_operation(text: &[u8], operation: &mut Op) -> bool {
    for &(name, op) in CORE_OPERATIONS {
        let mut i = 0;
        while i < text.len() && i < name.len() && text[i] == name[i] {
            i += 1;
        }
        if i == text.len() && i == name.len() {
            *operation = op;
            return true;
        }
    }
    false
}

pub fn spelling_value_type(ty: ValueType) -> &'static [u8] {
    match ty {
        ValueType::I32 => b"i32",
        ValueType::I64 => b"i64",
        ValueType::F32 => b"f32",
        ValueType::F64 => b"f64",
        ValueType::V128 => b"v128",
        ValueType::ExnRef => b"exnref",
        ValueType::FuncRef => b"funcref",
        ValueType::ExternRef => b"externref",
        ValueType::Void => b"void",
        _ => b"",
    }
}
