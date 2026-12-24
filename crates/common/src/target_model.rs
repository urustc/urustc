use std::ffi::CStr;

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Architecture(pub u8);
impl Architecture {
    pub const X86_64: Self = Self(0);
    pub const Wasm32: Self = Self(1);
    pub const AArch64: Self = Self(2);
    pub const I386: Self = Self(3);
    pub const Wasm64: Self = Self(4);
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Environment(pub u8);
impl Environment {
    pub const Linux: Self = Self(0);
    pub const Darwin: Self = Self(1);
    pub const Freestanding: Self = Self(2);
    pub const WasiPreview1: Self = Self(3);
    pub const Emscripten: Self = Self(4);
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObjectFormat(pub u8);
impl ObjectFormat {
    pub const Elf: Self = Self(0);
    pub const MachO: Self = Self(1);
    pub const WebAssembly: Self = Self(2);
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CallingConvention(pub u8);
impl CallingConvention {
    pub const SysVAmd64: Self = Self(0);
    pub const DarwinAmd64: Self = Self(1);
    pub const WasmBasicC: Self = Self(2);
    pub const Aapcs64: Self = Self(3);
    pub const DarwinAarch64: Self = Self(4);
    pub const SysVI386: Self = Self(5);
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemberFunctionTag(pub u8);
impl MemberFunctionTag {
    pub const Function: Self = Self(0);
    pub const Adjustment: Self = Self(1);
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CxxAbi {
    pub word_bytes: u8,
    pub member_function_tag: MemberFunctionTag,
    pub indirect_member_function: bool,
    pub structor_returns_this: bool,
    pub guard_bytes: u8,
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ByteOrder(pub u8);
impl ByteOrder {
    pub const Little: Self = Self(0);
    pub const Big: Self = Self(1);
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExtendedFloat(pub u8);
impl ExtendedFloat {
    pub const X87: Self = Self(0);
    pub const Binary64: Self = Self(1);
    pub const Binary128: Self = Self(2);
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target(pub u8);
impl Target {
    pub const Linux: Self = Self(0);
    pub const MacOS: Self = Self(1);
    pub const Wasm32: Self = Self(2);
    pub const Wasi: Self = Self(3);
    pub const Emscripten: Self = Self(4);
    pub const AArch64Linux: Self = Self(5);
    pub const AArch64MacOS: Self = Self(6);
    pub const I386Linux: Self = Self(7);
    pub const Wasm64: Self = Self(8);
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WasmFunctionAttribute(pub u8);
impl WasmFunctionAttribute {
    pub const None: Self = Self(0);
    pub const ImportModule: Self = Self(1);
    pub const ImportName: Self = Self(2);
    pub const ExportName: Self = Self(3);
}

pub fn wasm_function_attribute(mut text: &[u8], mut length: usize) -> WasmFunctionAttribute {
    if length > 4 && &text[..2] == b"__" && &text[length - 2..length] == b"__" {
        text = &text[2..];
        length -= 4;
    }
    static NAMES: [&[u8]; 3] = [b"import_module", b"import_name", b"export_name"];
    for (i, name_entry) in NAMES.iter().enumerate() {
        if name_entry.len() == length && *name_entry == &text[..length] {
            return WasmFunctionAttribute(i as u8 + 1);
        }
    }
    WasmFunctionAttribute::None
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataLayout {
    pub pointer_bytes: u8,
    pub long_bytes: u8,
    pub long_double_bytes: u8,
    pub long_double_alignment: u8,
    pub long_double_format: ExtendedFloat,
    pub byte_order: ByteOrder,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Description {
    pub architecture: Architecture,
    pub environment: Environment,
    pub object_format: ObjectFormat,
    pub calling_convention: CallingConvention,
    pub layout: DataLayout,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizationModel {
    pub scaled_memory_operands: bool,
    pub locals_survive_calls: bool,
    pub floating_literal_loads: bool,
    pub packed_i32_multiply: bool,
    pub floating_registers: u8,
    pub pairs_float_stores: bool,
}

pub const fn is_wasm(target: Target) -> bool {
    target.0 == Target::Wasm32.0
        || target.0 == Target::Wasm64.0
        || target.0 == Target::Wasi.0
        || target.0 == Target::Emscripten.0
}
pub const fn is_bare_wasm(target: Target) -> bool {
    target.0 == Target::Wasm32.0 || target.0 == Target::Wasm64.0
}
pub const fn is_aarch64(target: Target) -> bool {
    target.0 == Target::AArch64Linux.0 || target.0 == Target::AArch64MacOS.0
}
pub const fn is_x86_64(target: Target) -> bool {
    matches!(describe(target).architecture, Architecture::X86_64)
}
pub const fn is_i386(target: Target) -> bool {
    target.0 == Target::I386Linux.0
}
pub const bit_int_max_width: u32 = 128;

pub const fn bit_int_bytes(width: u32) -> u32 {
    if width <= 8 {
        1
    } else if width <= 16 {
        2
    } else if width <= 32 {
        4
    } else if width <= 64 {
        8
    } else {
        16
    }
}
pub const fn bit_int_alignment(target: Target, width: u32) -> u32 {
    if width > 64 && !is_aarch64(target) {
        8
    } else {
        bit_int_bytes(width)
    }
}
pub const fn is_darwin(target: Target) -> bool {
    target.0 == Target::MacOS.0 || target.0 == Target::AArch64MacOS.0
}
pub const inline_atomic_max_bytes: u32 = 8;

pub const fn is_inline_atomic_size(bytes: u64) -> bool {
    bytes != 0 && bytes <= inline_atomic_max_bytes as u64 && (bytes & (bytes - 1)) == 0
}
pub const fn pointer_va_list(target: Target) -> bool {
    is_wasm(target) || is_i386(target) || target.0 == Target::AArch64MacOS.0
}
pub const fn data_layout(target: Target) -> DataLayout {
    if target.0 == Target::AArch64MacOS.0 {
        DataLayout {
            pointer_bytes: 8,
            long_bytes: 8,
            long_double_bytes: 8,
            long_double_alignment: 8,
            long_double_format: ExtendedFloat::Binary64,
            byte_order: ByteOrder::Little,
        }
    } else if is_i386(target) {
        DataLayout {
            pointer_bytes: 4,
            long_bytes: 4,
            long_double_bytes: 12,
            long_double_alignment: 4,
            long_double_format: ExtendedFloat::X87,
            byte_order: ByteOrder::Little,
        }
    } else if target.0 == Target::Wasm64.0 {
        DataLayout {
            pointer_bytes: 8,
            long_bytes: 8,
            long_double_bytes: 16,
            long_double_alignment: 16,
            long_double_format: ExtendedFloat::Binary128,
            byte_order: ByteOrder::Little,
        }
    } else if is_wasm(target) {
        DataLayout {
            pointer_bytes: 4,
            long_bytes: 4,
            long_double_bytes: 16,
            long_double_alignment: if target.0 == Target::Emscripten.0 {
                8
            } else {
                16
            },
            long_double_format: ExtendedFloat::Binary128,
            byte_order: ByteOrder::Little,
        }
    } else {
        DataLayout {
            pointer_bytes: 8,
            long_bytes: 8,
            long_double_bytes: 16,
            long_double_alignment: 16,
            long_double_format: if target.0 == Target::AArch64Linux.0 {
                ExtendedFloat::Binary128
            } else {
                ExtendedFloat::X87
            },
            byte_order: ByteOrder::Little,
        }
    }
}
pub const fn default_new_alignment(target: Target) -> u32 {
    if target.0 == Target::Emscripten.0 {
        8
    } else {
        16
    }
}
pub const fn describe(target: Target) -> Description {
    Description {
        architecture: if is_aarch64(target) {
            Architecture::AArch64
        } else if target.0 == Target::Wasm64.0 {
            Architecture::Wasm64
        } else if is_wasm(target) {
            Architecture::Wasm32
        } else if is_i386(target) {
            Architecture::I386
        } else {
            Architecture::X86_64
        },
        environment: if is_darwin(target) {
            Environment::Darwin
        } else if target.0 == Target::Wasi.0 {
            Environment::WasiPreview1
        } else if target.0 == Target::Emscripten.0 {
            Environment::Emscripten
        } else if is_bare_wasm(target) {
            Environment::Freestanding
        } else {
            Environment::Linux
        },
        object_format: if is_darwin(target) {
            ObjectFormat::MachO
        } else if is_wasm(target) {
            ObjectFormat::WebAssembly
        } else {
            ObjectFormat::Elf
        },
        calling_convention: if target.0 == Target::AArch64MacOS.0 {
            CallingConvention::DarwinAarch64
        } else if target.0 == Target::AArch64Linux.0 {
            CallingConvention::Aapcs64
        } else if target.0 == Target::MacOS.0 {
            CallingConvention::DarwinAmd64
        } else if is_wasm(target) {
            CallingConvention::WasmBasicC
        } else if is_i386(target) {
            CallingConvention::SysVI386
        } else {
            CallingConvention::SysVAmd64
        },
        layout: data_layout(target),
    }
}
pub const fn needs_aggregate_shape(target: Target) -> bool {
    is_wasm(target) || is_aarch64(target)
}
pub const fn optimization_model(target: Target) -> OptimizationModel {
    if is_aarch64(target) {
        OptimizationModel {
            scaled_memory_operands: true,
            locals_survive_calls: false,
            floating_literal_loads: false,
            packed_i32_multiply: true,
            floating_registers: 32,
            pairs_float_stores: false,
        }
    } else if is_wasm(target) {
        OptimizationModel {
            scaled_memory_operands: false,
            locals_survive_calls: true,
            floating_literal_loads: false,
            packed_i32_multiply: true,
            floating_registers: 16,
            pairs_float_stores: false,
        }
    } else {
        OptimizationModel {
            scaled_memory_operands: true,
            locals_survive_calls: false,
            floating_literal_loads: true,
            packed_i32_multiply: false,
            floating_registers: 16,
            pairs_float_stores: true,
        }
    }
}
pub const fn has_gnu_sincos(target: Target) -> bool {
    describe(target).environment.0 == Environment::Linux.0
}
/// Whether vector code has a register to spare for a second running sum.
pub const fn splits_integer_reductions(target: Target) -> bool {
    matches!(describe(target).architecture, Architecture::X86_64)
}
pub const fn cxx_abi(target: Target) -> CxxAbi {
    CxxAbi {
        word_bytes: data_layout(target).pointer_bytes,
        member_function_tag: if is_wasm(target) || is_aarch64(target) {
            MemberFunctionTag::Adjustment
        } else {
            MemberFunctionTag::Function
        },
        indirect_member_function: is_wasm(target),
        structor_returns_this: is_wasm(target) || target.0 == Target::AArch64MacOS.0,
        guard_bytes: if is_wasm(target) { 4 } else { 8 },
    }
}
pub const fn aggregate_integer_carriers(target: Target) -> bool {
    describe(target).calling_convention.0 == CallingConvention::SysVAmd64.0
        || describe(target).calling_convention.0 == CallingConvention::DarwinAmd64.0
}
pub fn spelling(target: Target) -> &'static CStr {
    match target {
        Target::Linux => c"linux",
        Target::MacOS => c"macos",
        Target::Wasm32 => c"wasm32-unknown-unknown",
        Target::Wasm64 => c"wasm64-unknown-unknown",
        Target::Wasi => c"wasm32-wasip1",
        Target::Emscripten => c"wasm32-unknown-emscripten",
        Target::AArch64MacOS => c"arm64-apple-macos11",
        Target::AArch64Linux => c"aarch64-linux-gnu",
        Target::I386Linux => c"i386-linux-gnu",
        _ => c"",
    }
}
pub fn lowir_spelling(target: Target) -> &'static CStr {
    static NAMES: [&CStr; 9] = [
        c"linux",
        c"macos",
        c"wasm32",
        c"wasi",
        c"emscripten",
        c"aarch64",
        c"arm64_macos",
        c"i386",
        c"wasm64",
    ];
    NAMES[target.0 as usize]
}
pub const kTargetCount: u32 = Target::Wasm64.0 as u32 + 1;
