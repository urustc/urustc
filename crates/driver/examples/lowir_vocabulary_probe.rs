//! Validation-only observer of the production LowIR vocabulary modules.
#![allow(non_snake_case, non_upper_case_globals)]
use std::alloc::Layout;
use std::ffi::CStr;
use std::io::{self, Read, Write};
use std::sync::atomic::{AtomicIsize, AtomicUsize, Ordering};
use urc_driver::compat::byte_string::ByteString;
use urc_driver::compat::probe_allocator::{AllocationPolicy, ProbeAllocator};
use urc_driver::lowir_types_h::*;
static FAIL_AFTER: AtomicIsize = AtomicIsize::new(-2);
static ALLOC_COUNT: AtomicUsize = AtomicUsize::new(0);
static ALLOC_SIZES: [AtomicUsize; 8] = [const { AtomicUsize::new(0) }; 8];
struct ProbePolicy;
impl AllocationPolicy for ProbePolicy {
    fn allocate(layout: Layout) -> bool {
        let n = FAIL_AFTER.load(Ordering::SeqCst);
        if n != -2 {
            let at = ALLOC_COUNT.fetch_add(1, Ordering::SeqCst);
            if at < 8 {
                ALLOC_SIZES[at].store(layout.size(), Ordering::SeqCst);
            }
            if n == 0 {
                FAIL_AFTER.store(-2, Ordering::SeqCst);
                return false;
            }
            if n > 0 {
                FAIL_AFTER.fetch_sub(1, Ordering::SeqCst);
            }
        }
        true
    }
}
#[global_allocator]
static ALLOCATOR: ProbeAllocator<ProbePolicy> = ProbeAllocator::new();
fn show(p: Option<&CStr>) -> &str {
    p.map_or("<null>", |p| p.to_str().unwrap())
}

#[path = "support/enum_layout.rs"]
mod enum_layout;
use enum_layout::enum_layout;
fn symbol_layouts(out: &mut impl Write) {
    enum_layout!(out, SymbolRole, constants [
        SR_NONE,
        SR_ENTRY,
        SR_INIT,
        SR_FINI,
        SR_EH_ALLOCATE_EXCEPTION,
        SR_EH_BEGIN_CATCH,
        SR_EH_END_CATCH,
        SR_EH_RETHROW,
        SR_EH_THROW,
        SR_EH_PERSONALITY,
        SR_EH_RESUME,
        SR_ALLOCATE_MEMORY,
        SR_FREE_MEMORY,
        SR_TERMINATE,
        SR_PURE_VIRTUAL,
        SR_DYNAMIC_CAST,
        SR_BAD_CAST,
        SR_BAD_TYPEID,
        SR_RTTI_CLASS,
        SR_RTTI_SI,
        SR_RTTI_VMI,
        SR_RTTI_DATA,
        SR_BAD_ARRAY_NEW_LENGTH,
        SR_RTTI_POINTER,
    ]);
    enum_layout!(out, LanguageLinkageMode, constants [
        LLM_DEFAULT,
        LLM_C,
    ]);
    enum_layout!(out, SymbolBindingMode, constants [
        SBM_DEFAULT,
        SBM_INTERNAL,
        SBM_STRONG,
        SBM_WEAK,
    ]);
    enum_layout!(out, GlobalStorageMode, constants [
        GSM_DEFAULT,
        GSM_READONLY,
        GSM_THREAD_LOCAL,
    ]);
    enum_layout!(out, SymbolFlag, constants [
        SF_KEEP_ALIAS,
        SF_PREFER_LOCAL,
        SF_OBJECT_ROOT,
        SF_FORCE_INLINE,
        SF_INLINE_HINT,
        SF_NO_INLINE,
        SF_REPLACEABLE,
    ]);
    enum_layout!(out, CallArityMode, constants [
        CAM_FIXED,
        CAM_VARIADIC,
    ]);
    enum_layout!(out, CallEffectsMode, constants [
        CFXM_DEFAULT,
        CFXM_READNONE,
        CFXM_READONLY,
    ]);
    enum_layout!(out, CallUnwindMode, constants [
        CUM_DEFAULT,
        CUM_NO,
    ]);
    enum_layout!(out, CallReturnMode, constants [
        CRM_DEFAULT,
        CRM_NORETURN,
    ]);
    enum_layout!(out, ParamPassingMode, constants [
        PPM_DIRECT,
        PPM_INDIRECT_RESULT,
        PPM_BY_ADDRESS,
    ]);
    enum_layout!(out, ParamAliasMode, constants [
        PALM_DEFAULT,
        PALM_NOALIAS,
    ]);
    enum_layout!(out, IndexProjectionKind, constants [
        IPK_NONE,
        IPK_ARRAY_ELEMENT,
        IPK_FIELD,
    ]);
    enum_layout!(out, EightbyteClass, constants [
        EB_NONE,
        EB_INTEGER,
        EB_SSE,
        EB_SSEUP,
    ]);
    enum_layout!(out, ObjectClassBits, constants [
        OC_MEMORY,
        OC_X87,
        OC_COMPLEX_X87,
        OC_STATED,
    ]);
    enum_layout!(out, MetadataKey, variants [
        Arity,
        Effects,
        Unwind,
        Return,
        ResultClasses,
        Storage,
        Section,
        Role,
        Linkage,
        Binding,
        Object,
        TlsFor,
        KeepAlias,
        PreferLocal,
        ObjectRoot,
        ForceInline,
        InlineHint,
        NoInline,
        Replaceable,
        Pass,
        Alias,
        ObjectBytes,
        Classes,
        Elision,
        Projection,
    ]);
}

fn symbol_spellings(out: &mut impl Write) {
    writeln!(out, "count SymbolRole {}", kSymbolRoleCount).unwrap();
    writeln!(
        out,
        "count LanguageLinkageMode {}",
        kLanguageLinkageModeCount
    )
    .unwrap();
    writeln!(out, "count SymbolBindingMode {}", kSymbolBindingModeCount).unwrap();
    writeln!(out, "count GlobalStorageMode {}", kGlobalStorageModeCount).unwrap();
    writeln!(out, "count CallArityMode {}", kCallArityModeCount).unwrap();
    writeln!(out, "count CallEffectsMode {}", kCallEffectsModeCount).unwrap();
    writeln!(out, "count CallUnwindMode {}", kCallUnwindModeCount).unwrap();
    writeln!(out, "count CallReturnMode {}", kCallReturnModeCount).unwrap();
    writeln!(out, "count ParamPassingMode {}", kParamPassingModeCount).unwrap();
    writeln!(out, "count ParamAliasMode {}", kParamAliasModeCount).unwrap();
    writeln!(
        out,
        "count IndexProjectionKind {}",
        kIndexProjectionKindCount
    )
    .unwrap();
    writeln!(out, "count EightbyteClass {}", kEightbyteClassCount).unwrap();
    writeln!(out, "count MetadataKey {}", kMetadataKeyCount).unwrap();
    for i in 0..kSymbolRoleCount {
        writeln!(
            out,
            "spelling SymbolRole {} {}",
            i,
            spelling_SymbolRole(SymbolRole(i as u8)).to_str().unwrap()
        )
        .unwrap();
    }
    for i in 0..kLanguageLinkageModeCount {
        writeln!(
            out,
            "spelling LanguageLinkageMode {} {}",
            i,
            spelling_LanguageLinkageMode(LanguageLinkageMode(i as u8))
                .to_str()
                .unwrap()
        )
        .unwrap();
    }
    for i in 0..kSymbolBindingModeCount {
        writeln!(
            out,
            "spelling SymbolBindingMode {} {}",
            i,
            spelling_SymbolBindingMode(SymbolBindingMode(i as u8))
                .to_str()
                .unwrap()
        )
        .unwrap();
    }
    for i in 0..kGlobalStorageModeCount {
        writeln!(
            out,
            "spelling GlobalStorageMode {} {}",
            i,
            spelling_GlobalStorageMode(GlobalStorageMode(i as u8))
                .to_str()
                .unwrap()
        )
        .unwrap();
    }
    for i in 0..kCallArityModeCount {
        writeln!(
            out,
            "spelling CallArityMode {} {}",
            i,
            spelling_CallArityMode(CallArityMode(i as u8))
                .to_str()
                .unwrap()
        )
        .unwrap();
    }
    for i in 0..kCallEffectsModeCount {
        writeln!(
            out,
            "spelling CallEffectsMode {} {}",
            i,
            spelling_CallEffectsMode(CallEffectsMode(i as u8))
                .to_str()
                .unwrap()
        )
        .unwrap();
    }
    for i in 0..kCallUnwindModeCount {
        writeln!(
            out,
            "spelling CallUnwindMode {} {}",
            i,
            spelling_CallUnwindMode(CallUnwindMode(i as u8))
                .to_str()
                .unwrap()
        )
        .unwrap();
    }
    for i in 0..kCallReturnModeCount {
        writeln!(
            out,
            "spelling CallReturnMode {} {}",
            i,
            spelling_CallReturnMode(CallReturnMode(i as u8))
                .to_str()
                .unwrap()
        )
        .unwrap();
    }
    for i in 0..kParamPassingModeCount {
        writeln!(
            out,
            "spelling ParamPassingMode {} {}",
            i,
            spelling_ParamPassingMode(ParamPassingMode(i as u8))
                .to_str()
                .unwrap()
        )
        .unwrap();
    }
    for i in 0..kParamAliasModeCount {
        writeln!(
            out,
            "spelling ParamAliasMode {} {}",
            i,
            spelling_ParamAliasMode(ParamAliasMode(i as u8))
                .to_str()
                .unwrap()
        )
        .unwrap();
    }
    for i in 0..kIndexProjectionKindCount {
        writeln!(
            out,
            "spelling IndexProjectionKind {} {}",
            i,
            spelling_IndexProjectionKind(IndexProjectionKind(i as u8))
                .to_str()
                .unwrap()
        )
        .unwrap();
    }
    for i in 0..kEightbyteClassCount {
        writeln!(
            out,
            "spelling EightbyteClass {} {}",
            i,
            spelling_EightbyteClass(EightbyteClass(i as u8))
                .to_str()
                .unwrap()
        )
        .unwrap();
    }
    for i in 0..kMetadataKeyCount {
        writeln!(
            out,
            "spelling MetadataKey {} {}",
            i,
            spelling_MetadataKey(MetadataKey(i as u8)).to_str().unwrap()
        )
        .unwrap();
    }
}

fn instruction_layouts(out: &mut impl Write) {
    enum_layout!(out, TypeKind, variants [
        Void,
        I1,
        I8,
        U8,
        I16,
        U16,
        I32,
        U32,
        I64,
        I128,
        F32,
        F64,
        F80,
        Ptr,
        Obj,
    ]);
    enum_layout!(out, Opcode, variants [
        Const,
        Copy,
        Phi,
        Addr,
        Load,
        AtomicLoad,
        Index,
        Unary,
        Binary,
        Compare,
        Select,
        Convert,
        AtomicAddFetch,
        AtomicExchange,
        AtomicCompareExchange,
        VaArg,
        StackAlloc,
        Call,
        Exception,
        ExceptionSelector,
        Store,
        AtomicStore,
        AtomicThreadFence,
        AtomicSignalFence,
        VaStart,
        CopyObject,
        ZeroInit,
        EhTry,
        EhCleanup,
        EhCatch,
        EhFilter,
        EhCatchAll,
        EhEnd,
        Throw,
        Resume,
        Jump,
        Branch,
        Switch,
        Return,
        Unreachable,
    ]);
    enum_layout!(out, UnaryOp, variants [
        Neg,
        Not,
        BitNot,
        ByteSwap,
        CountTrailingZeros,
        CountLeadingZeros,
    ]);
    enum_layout!(out, BinaryOp, variants [
        Add,
        Sub,
        Mul,
        Div,
        Mod,
        UDiv,
        UMod,
        And,
        Or,
        Xor,
        Shl,
        Shr,
        UShr,
    ]);
    enum_layout!(out, ComparePredicate, variants [
        Eq,
        Ne,
        Lt,
        Le,
        Gt,
        Ge,
        Ult,
        Ule,
        Ugt,
        Uge,
    ]);
    enum_layout!(out, ConvertOp, variants [
        SExt,
        ZExt,
        Trunc,
        SIToFP,
        UIToFP,
        FPToSI,
        FPToUI,
        FPExt,
        FPTrunc,
    ]);
    enum_layout!(out, MemoryOrder, variants [
        Relaxed,
        Consume,
        Acquire,
        Release,
        AcqRel,
        SeqCst,
    ]);
    enum_layout!(out, InstructionFlag, constants [
        IF_VOLATILE,
        IF_SIGNATURE,
        IF_COPY_ELISION,
        IF_SELECTOR,
        IF_EXACT,
        IF_NO_WRAP,
        IF_TYPED,
    ]);
    enum_layout!(out, ValueKind, variants [
        None,
        Temp,
        Slot,
        Symbol,
        Block,
        Integer,
        Float,
    ]);
    enum_layout!(out, NamedLiteral, variants [
        Nullptr,
        Infinity,
        QuietNaN,
        SignalingNaN,
    ]);
    enum_layout!(out, Keyword, variants [
        Declare,
        Global,
        Function,
        Alias,
        Object,
        Slot,
        Block,
        Zero,
        As,
    ]);
    enum_layout!(out, GlobalInit, variants [
        None,
        Zero,
        Constant,
        Address,
        Data,
    ]);
    enum_layout!(out, DataItemKind, variants [
        Scalar,
        Address,
        Zero,
    ]);
}

fn instruction_spellings(out: &mut impl Write) {
    writeln!(out, "count TypeKind {}", kTypeKindCount).unwrap();
    writeln!(out, "count Opcode {}", kOpcodeCount).unwrap();
    writeln!(out, "count UnaryOp {}", kUnaryOpCount).unwrap();
    writeln!(out, "count BinaryOp {}", kBinaryOpCount).unwrap();
    writeln!(out, "count ComparePredicate {}", kComparePredicateCount).unwrap();
    writeln!(out, "count ConvertOp {}", kConvertOpCount).unwrap();
    writeln!(out, "count MemoryOrder {}", kMemoryOrderCount).unwrap();
    writeln!(out, "count ValueKind {}", kValueKindCount).unwrap();
    writeln!(out, "count NamedLiteral {}", kNamedLiteralCount).unwrap();
    writeln!(out, "count Keyword {}", kKeywordCount).unwrap();
    for i in 0..kTypeKindCount {
        writeln!(
            out,
            "spelling TypeKind {} {}",
            i,
            spelling_TypeKind(TypeKind(i as u8)).to_str().unwrap()
        )
        .unwrap();
    }
    for i in 0..kOpcodeCount {
        writeln!(
            out,
            "spelling Opcode {} {}",
            i,
            spelling_Opcode(Opcode(i as u8)).to_str().unwrap()
        )
        .unwrap();
    }
    for i in 0..kUnaryOpCount {
        writeln!(
            out,
            "spelling UnaryOp {} {}",
            i,
            spelling_UnaryOp(UnaryOp(i as u8)).to_str().unwrap()
        )
        .unwrap();
    }
    for i in 0..kBinaryOpCount {
        writeln!(
            out,
            "spelling BinaryOp {} {}",
            i,
            spelling_BinaryOp(BinaryOp(i as u8)).to_str().unwrap()
        )
        .unwrap();
    }
    for i in 0..kComparePredicateCount {
        writeln!(
            out,
            "spelling ComparePredicate {} {}",
            i,
            spelling_ComparePredicate(ComparePredicate(i as u8))
                .to_str()
                .unwrap()
        )
        .unwrap();
    }
    for i in 0..kConvertOpCount {
        writeln!(
            out,
            "spelling ConvertOp {} {}",
            i,
            spelling_ConvertOp(ConvertOp(i as u8)).to_str().unwrap()
        )
        .unwrap();
    }
    for i in 0..kNamedLiteralCount {
        writeln!(
            out,
            "spelling NamedLiteral {} {}",
            i,
            spelling_NamedLiteral(NamedLiteral(i as u8))
                .to_str()
                .unwrap()
        )
        .unwrap();
    }
    for i in 0..kKeywordCount {
        writeln!(
            out,
            "spelling Keyword {} {}",
            i,
            spelling_Keyword(Keyword(i as u8)).to_str().unwrap()
        )
        .unwrap();
    }
}

fn metadata_lookups(out: &mut impl Write) {
    {
        let v = SymbolFacts::default();
        writeln!(
            out,
            "record SymbolFacts {} {}",
            std::mem::size_of_val(&v),
            std::mem::align_of::<SymbolFacts>()
        )
        .unwrap();
        writeln!(
            out,
            "field SymbolFacts role {} {}",
            std::mem::offset_of!(SymbolFacts, role),
            v.role.0
        )
        .unwrap();
        writeln!(
            out,
            "field SymbolFacts linkage {} {}",
            std::mem::offset_of!(SymbolFacts, linkage),
            v.linkage.0
        )
        .unwrap();
        writeln!(
            out,
            "field SymbolFacts binding {} {}",
            std::mem::offset_of!(SymbolFacts, binding),
            v.binding.0
        )
        .unwrap();
        writeln!(
            out,
            "field SymbolFacts storage {} {}",
            std::mem::offset_of!(SymbolFacts, storage),
            v.storage.0
        )
        .unwrap();
        writeln!(
            out,
            "field SymbolFacts flags {} {}",
            std::mem::offset_of!(SymbolFacts, flags),
            v.flags
        )
        .unwrap();
    }
    {
        let v = FunctionBoundaryMetadata::default();
        writeln!(
            out,
            "record FunctionBoundaryMetadata {} {}",
            std::mem::size_of_val(&v),
            std::mem::align_of::<FunctionBoundaryMetadata>()
        )
        .unwrap();
        writeln!(
            out,
            "field FunctionBoundaryMetadata arity {} {}",
            std::mem::offset_of!(FunctionBoundaryMetadata, arity),
            v.arity.0
        )
        .unwrap();
        writeln!(
            out,
            "field FunctionBoundaryMetadata effects {} {}",
            std::mem::offset_of!(FunctionBoundaryMetadata, effects),
            v.effects.0
        )
        .unwrap();
        writeln!(
            out,
            "field FunctionBoundaryMetadata unwind {} {}",
            std::mem::offset_of!(FunctionBoundaryMetadata, unwind),
            v.unwind.0
        )
        .unwrap();
        writeln!(
            out,
            "field FunctionBoundaryMetadata returns {} {}",
            std::mem::offset_of!(FunctionBoundaryMetadata, returns),
            v.returns.0
        )
        .unwrap();
        writeln!(
            out,
            "field FunctionBoundaryMetadata result_classes {} {}",
            std::mem::offset_of!(FunctionBoundaryMetadata, result_classes),
            v.result_classes
        )
        .unwrap();
    }
    {
        let v = ParameterMetadata::default();
        writeln!(
            out,
            "record ParameterMetadata {} {}",
            std::mem::size_of_val(&v),
            std::mem::align_of::<ParameterMetadata>()
        )
        .unwrap();
        writeln!(
            out,
            "field ParameterMetadata pass {} {}",
            std::mem::offset_of!(ParameterMetadata, pass),
            v.pass.0
        )
        .unwrap();
        writeln!(
            out,
            "field ParameterMetadata alias {} {}",
            std::mem::offset_of!(ParameterMetadata, alias),
            v.alias.0
        )
        .unwrap();
        writeln!(
            out,
            "field ParameterMetadata classes {} {}",
            std::mem::offset_of!(ParameterMetadata, classes),
            v.classes
        )
        .unwrap();
        writeln!(
            out,
            "field ParameterMetadata object_bytes {} {}",
            std::mem::offset_of!(ParameterMetadata, object_bytes),
            v.object_bytes
        )
        .unwrap();
    }
    writeln!(
        out,
        "Type layout {} {}",
        std::mem::size_of::<Type>(),
        std::mem::align_of::<Type>()
    )
    .unwrap();
    writeln!(
        out,
        "words {} {}",
        metadata_yes_spelling().to_str().unwrap(),
        elision_copy_spelling().to_str().unwrap()
    )
    .unwrap();
}

fn value_spellings(out: &mut impl Write) {
    for i in 0..256u16 {
        let op = VectorOp(i as u8);
        let t = vector_result_type(op);
        writeln!(
            out,
            "vector {} {} {} {} {} {} {}",
            i,
            vector_commutes(op) as u8,
            shape_of(op).0,
            vector_scalar_kind(op).0,
            t.kind().0,
            t.align_log2(),
            t.bytes()
        )
        .unwrap();
    }
    for i in 0..kVectorOpCount {
        writeln!(
            out,
            "vector-spelling {} {}",
            i,
            spelling_VectorOp(VectorOp(i as u8)).to_str().unwrap()
        )
        .unwrap();
    }
    for i in 0..256u32 {
        let role = SymbolRole(i as u8);
        let key = MetadataKey(i as u8);
        let flag = SymbolFlag(i as u8);
        let op = Opcode(i as u8);
        let kind = TypeKind(i as u8);
        let t = Type::scalar(kind);
        writeln!(
            out,
            "facts {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}",
            i,
            is_global_role(role) as u8,
            is_singleton_role(role) as u8,
            show(legacy_role_symbol(role)),
            is_boundary_key(key) as u8,
            is_symbol_key(key) as u8,
            is_parameter_key(key) as u8,
            symbol_flag_key(flag).0,
            symbol_flag_of(key),
            is_terminator(op) as u8,
            defines_value(op) as u8,
            is_eh_marker(op) as u8,
            integer_bits(kind),
            is_unsigned(kind) as u8,
            float_rank(kind),
            data_alignment(t),
            float_suffix(kind).to_str().unwrap(),
            show(spelling_InstructionFlag(InstructionFlag(i as u8))),
            value_kind_of_sigil(i as i8).0
        )
        .unwrap();
        writeln!(
            out,
            "scalar {} {} {} {} {} {} {} {} {} {} {}",
            i,
            t.kind_bits(),
            t.align_log2(),
            t.bytes(),
            t.kind().0,
            t.is_void() as u8,
            t.is_integer() as u8,
            t.is_float() as u8,
            t.is_pointer() as u8,
            t.is_vector() as u8,
            t.is_object() as u8
        )
        .unwrap();
        for k in [0u32, 1, 2, 3, 31, 32, u32::MAX] {
            writeln!(
                out,
                "eightbyte {} {} {}",
                i,
                k,
                eightbyte_class(i as u8, k).0
            )
            .unwrap();
        }
    }
    for i in 0..kComparePredicateCount {
        writeln!(
            out,
            "predicate {} {} {}",
            i,
            swapped(ComparePredicate(i as u8)).0,
            inverted(ComparePredicate(i as u8)).0
        )
        .unwrap();
    }
    for i in 0..kValueKindCount {
        writeln!(out, "sigil {} {}", i, sigil(ValueKind(i as u8))).unwrap();
    }
    for i in 0..kNamedLiteralCount {
        writeln!(
            out,
            "alternate {} {}",
            i,
            show(alternate_spelling(NamedLiteral(i as u8)))
        )
        .unwrap();
    }
    for bytes in [
        0u64,
        1,
        7,
        8,
        9,
        15,
        16,
        17,
        255,
        256,
        65535,
        65536,
        0xffffffffffff,
        0x1000000000000,
        0xffffffffffffffff,
    ] {
        for a in [0u32, 1, 4, 31, 32, 255, 256, 257, u32::MAX] {
            let t = Type::object(bytes, a);
            let mut u = t;
            u.set_bytes(bytes.wrapping_add(1));
            let mut v = t;
            v.set_kind_bits(271);
            let mut w = t;
            w.set_align_log2(a.wrapping_add(1) as u64);
            writeln!(
                out,
                "object {} {} {} {} {} {} {} {} {} {} {}",
                t.0,
                bytes,
                a,
                t.kind_bits(),
                t.align_log2(),
                t.bytes(),
                (t == Type::object(bytes, a)) as u8,
                (t != u) as u8,
                (t == v) as u8,
                (t == w) as u8,
                if t.align_log2() < 32 {
                    data_alignment(t)
                } else {
                    0
                }
            )
            .unwrap();
        }
    }
    for cls in 0..256u32 {
        for bytes in [0u64, 1, 8, 9, 16, 17, u64::MAX] {
            for n in [0usize, 8, 14, 15, 16, 29, 30, 31] {
                for fail in [-1isize, 0, 1, 2] {
                    let mut text = ByteString::from_bytes(&vec![b'x'; n]).unwrap();
                    ALLOC_COUNT.store(0, Ordering::SeqCst);
                    FAIL_AFTER.store(fail, Ordering::SeqCst);
                    let error = append_object_classes(&mut text, cls as u8, bytes).is_err() as u8;
                    FAIL_AFTER.store(-2, Ordering::SeqCst);
                    writeln!(
                        out,
                        "append {} {} {} {} {} {} {} {}",
                        cls,
                        bytes,
                        n,
                        fail,
                        error,
                        std::str::from_utf8(text.as_bytes()).unwrap(),
                        text.capacity(),
                        ALLOC_COUNT.load(Ordering::SeqCst)
                    )
                    .unwrap();
                    for allocation_size in
                        ALLOC_SIZES[..ALLOC_COUNT.load(Ordering::SeqCst).min(8)].iter()
                    {
                        writeln!(out, "allocation {}", allocation_size.load(Ordering::SeqCst))
                            .unwrap();
                    }
                }
            }
        }
    }
    {
        let mut role = SymbolRole(255);
        let found = detail::find_spelling(
            &[],
            usize::MAX,
            1,
            kSymbolRoleCount,
            &mut role,
            SymbolRole,
            spelling_SymbolRole,
        );
        writeln!(
            out,
            "no-read {} {} {} {}",
            found as u8,
            role.0,
            detail::same_spelling(c"entry", &[], usize::MAX) as u8,
            float_suffix_kind(&[], usize::MAX).0
        )
        .unwrap();
        let found = detail::find_spelling(&[], 0, 2, 1, &mut role, SymbolRole, spelling_SymbolRole);
        writeln!(out, "empty-range {} {}", found as u8, role.0).unwrap();
    }
}
fn main() {
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    symbol_layouts(&mut out);
    symbol_spellings(&mut out);
    instruction_layouts(&mut out);
    instruction_spellings(&mut out);
    metadata_lookups(&mut out);
    value_spellings(&mut out);
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    for line in input.lines() {
        let mut parts = line.split_whitespace();
        let length: usize = parts.next().unwrap().parse().unwrap();
        let hex = parts.next().unwrap();
        let text: Vec<u8> = if hex == "-" {
            vec![]
        } else {
            hex.as_bytes()
                .as_chunks::<2>()
                .0
                .iter()
                .map(|s| u8::from_str_radix(std::str::from_utf8(s).unwrap(), 16).unwrap())
                .collect()
        };
        let data = &text[..];
        {
            let mut value = SymbolRole(255);
            let ok = from_spelling_SymbolRole(data, length, &mut value);
            writeln!(out, "parse SymbolRole {} {}", ok as u8, value.0).unwrap();
        }
        {
            let mut value = LanguageLinkageMode(255);
            let ok = from_spelling_LanguageLinkageMode(data, length, &mut value);
            writeln!(out, "parse LanguageLinkageMode {} {}", ok as u8, value.0).unwrap();
        }
        {
            let mut value = SymbolBindingMode(255);
            let ok = from_spelling_SymbolBindingMode(data, length, &mut value);
            writeln!(out, "parse SymbolBindingMode {} {}", ok as u8, value.0).unwrap();
        }
        {
            let mut value = GlobalStorageMode(255);
            let ok = from_spelling_GlobalStorageMode(data, length, &mut value);
            writeln!(out, "parse GlobalStorageMode {} {}", ok as u8, value.0).unwrap();
        }
        {
            let mut value = CallArityMode(255);
            let ok = from_spelling_CallArityMode(data, length, &mut value);
            writeln!(out, "parse CallArityMode {} {}", ok as u8, value.0).unwrap();
        }
        {
            let mut value = CallEffectsMode(255);
            let ok = from_spelling_CallEffectsMode(data, length, &mut value);
            writeln!(out, "parse CallEffectsMode {} {}", ok as u8, value.0).unwrap();
        }
        {
            let mut value = CallUnwindMode(255);
            let ok = from_spelling_CallUnwindMode(data, length, &mut value);
            writeln!(out, "parse CallUnwindMode {} {}", ok as u8, value.0).unwrap();
        }
        {
            let mut value = CallReturnMode(255);
            let ok = from_spelling_CallReturnMode(data, length, &mut value);
            writeln!(out, "parse CallReturnMode {} {}", ok as u8, value.0).unwrap();
        }
        {
            let mut value = ParamPassingMode(255);
            let ok = from_spelling_ParamPassingMode(data, length, &mut value);
            writeln!(out, "parse ParamPassingMode {} {}", ok as u8, value.0).unwrap();
        }
        {
            let mut value = ParamAliasMode(255);
            let ok = from_spelling_ParamAliasMode(data, length, &mut value);
            writeln!(out, "parse ParamAliasMode {} {}", ok as u8, value.0).unwrap();
        }
        {
            let mut value = IndexProjectionKind(255);
            let ok = from_spelling_IndexProjectionKind(data, length, &mut value);
            writeln!(out, "parse IndexProjectionKind {} {}", ok as u8, value.0).unwrap();
        }
        {
            let mut value = MetadataKey(255);
            let ok = from_spelling_MetadataKey(data, length, &mut value);
            writeln!(out, "parse MetadataKey {} {}", ok as u8, value.0).unwrap();
        }
        {
            let mut value = TypeKind(255);
            let ok = from_spelling_TypeKind(data, length, &mut value);
            writeln!(out, "parse TypeKind {} {}", ok as u8, value.0).unwrap();
        }
        {
            let mut value = VectorOp(255);
            let ok = from_spelling_VectorOp(data, length, &mut value);
            writeln!(out, "parse VectorOp {} {}", ok as u8, value.0).unwrap();
        }
        {
            let mut value = Opcode(255);
            let ok = from_spelling_Opcode(data, length, &mut value);
            writeln!(out, "parse Opcode {} {}", ok as u8, value.0).unwrap();
        }
        {
            let mut value = UnaryOp(255);
            let ok = from_spelling_UnaryOp(data, length, &mut value);
            writeln!(out, "parse UnaryOp {} {}", ok as u8, value.0).unwrap();
        }
        {
            let mut value = BinaryOp(255);
            let ok = from_spelling_BinaryOp(data, length, &mut value);
            writeln!(out, "parse BinaryOp {} {}", ok as u8, value.0).unwrap();
        }
        {
            let mut value = ComparePredicate(255);
            let ok = from_spelling_ComparePredicate(data, length, &mut value);
            writeln!(out, "parse ComparePredicate {} {}", ok as u8, value.0).unwrap();
        }
        {
            let mut value = ConvertOp(255);
            let ok = from_spelling_ConvertOp(data, length, &mut value);
            writeln!(out, "parse ConvertOp {} {}", ok as u8, value.0).unwrap();
        }
        {
            let mut value = InstructionFlag(255);
            let ok = from_spelling_InstructionFlag(data, length, &mut value);
            writeln!(out, "parse InstructionFlag {} {}", ok as u8, value.0).unwrap();
        }
        {
            let mut value = NamedLiteral(255);
            let ok = from_spelling_NamedLiteral(data, length, &mut value);
            writeln!(out, "parse NamedLiteral {} {}", ok as u8, value.0).unwrap();
        }
        {
            let mut value = Keyword(255);
            let ok = from_spelling_Keyword(data, length, &mut value);
            writeln!(out, "parse Keyword {} {}", ok as u8, value.0).unwrap();
        }
        writeln!(out, "suffix {}", float_suffix_kind(data, length).0).unwrap();
        for bytes in [0u64, 1, 7, 8, 9, 15, 16, 17, u64::MAX] {
            for ext in [false, true] {
                writeln!(
                    out,
                    "parseclasses {} {} {}",
                    bytes,
                    ext as u8,
                    object_classes_from_spelling(data, length, bytes, ext)
                )
                .unwrap();
            }
        }
    }
}
