//! Translation of dev/src/ir_symbol_model.h.

use std::ffi::CStr;

use crate::compat::byte_string::{ByteString, StringError};

/// Fixed-underlying C++ byte enum; unnamed byte values remain representable.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SymbolRole(pub u8);

pub const SR_NONE: SymbolRole = SymbolRole(0);

pub const SR_ENTRY: SymbolRole = SymbolRole(1);

pub const SR_INIT: SymbolRole = SymbolRole(2);

pub const SR_FINI: SymbolRole = SymbolRole(3);

pub const SR_EH_ALLOCATE_EXCEPTION: SymbolRole = SymbolRole(4);

pub const SR_EH_BEGIN_CATCH: SymbolRole = SymbolRole(5);

pub const SR_EH_END_CATCH: SymbolRole = SymbolRole(6);

pub const SR_EH_RETHROW: SymbolRole = SymbolRole(7);

pub const SR_EH_THROW: SymbolRole = SymbolRole(8);

pub const SR_EH_PERSONALITY: SymbolRole = SymbolRole(9);

pub const SR_EH_RESUME: SymbolRole = SymbolRole(10);

pub const SR_ALLOCATE_MEMORY: SymbolRole = SymbolRole(11);

pub const SR_FREE_MEMORY: SymbolRole = SymbolRole(12);

pub const SR_TERMINATE: SymbolRole = SymbolRole(13);

pub const SR_PURE_VIRTUAL: SymbolRole = SymbolRole(14);

pub const SR_DYNAMIC_CAST: SymbolRole = SymbolRole(15);

pub const SR_BAD_CAST: SymbolRole = SymbolRole(16);

pub const SR_BAD_TYPEID: SymbolRole = SymbolRole(17);

pub const SR_RTTI_CLASS: SymbolRole = SymbolRole(18);

pub const SR_RTTI_SI: SymbolRole = SymbolRole(19);

pub const SR_RTTI_VMI: SymbolRole = SymbolRole(20);

pub const SR_RTTI_DATA: SymbolRole = SymbolRole(21);

pub const SR_BAD_ARRAY_NEW_LENGTH: SymbolRole = SymbolRole(22);

pub const SR_RTTI_POINTER: SymbolRole = SymbolRole(23);

pub const SR_CPU_QUERY: SymbolRole = SymbolRole(24);

/// Fixed-underlying C++ byte enum; unnamed byte values remain representable.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct LanguageLinkageMode(pub u8);

pub const LLM_DEFAULT: LanguageLinkageMode = LanguageLinkageMode(0);

pub const LLM_C: LanguageLinkageMode = LanguageLinkageMode(1);

/// Fixed-underlying C++ byte enum; unnamed byte values remain representable.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SymbolBindingMode(pub u8);

pub const SBM_DEFAULT: SymbolBindingMode = SymbolBindingMode(0);

pub const SBM_INTERNAL: SymbolBindingMode = SymbolBindingMode(1);

pub const SBM_STRONG: SymbolBindingMode = SymbolBindingMode(2);

pub const SBM_WEAK: SymbolBindingMode = SymbolBindingMode(3);

/// ELF st_other visibility, independent of symbol binding.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SymbolVisibility(pub u8);

pub const SV_DEFAULT: SymbolVisibility = SymbolVisibility(0);
pub const SV_INTERNAL: SymbolVisibility = SymbolVisibility(1);
pub const SV_HIDDEN: SymbolVisibility = SymbolVisibility(2);
pub const SV_PROTECTED: SymbolVisibility = SymbolVisibility(3);
pub const kSymbolVisibilityCount: u32 = SV_PROTECTED.0 as u32 + 1;

/// Fixed-underlying C++ byte enum; unnamed byte values remain representable.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct GlobalStorageMode(pub u8);

pub const GSM_DEFAULT: GlobalStorageMode = GlobalStorageMode(0);

pub const GSM_READONLY: GlobalStorageMode = GlobalStorageMode(1);

pub const GSM_THREAD_LOCAL: GlobalStorageMode = GlobalStorageMode(2);

pub const GSM_METADATA: GlobalStorageMode = GlobalStorageMode(3);

pub const GSM_METADATA_STRINGS: GlobalStorageMode = GlobalStorageMode(4);

/// Fixed-underlying C++ byte enum; unnamed byte values remain representable.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SymbolFlag(pub u8);

pub const SF_KEEP_ALIAS: SymbolFlag = SymbolFlag(1);

pub const SF_PREFER_LOCAL: SymbolFlag = SymbolFlag(2);

pub const SF_OBJECT_ROOT: SymbolFlag = SymbolFlag(4);

pub const SF_FORCE_INLINE: SymbolFlag = SymbolFlag(8);

pub const SF_INLINE_HINT: SymbolFlag = SymbolFlag(16);

pub const SF_NO_INLINE: SymbolFlag = SymbolFlag(32);

pub const SF_REPLACEABLE: SymbolFlag = SymbolFlag(64);

/// Fixed-underlying C++ byte enum; unnamed byte values remain representable.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CallArityMode(pub u8);

pub const CAM_FIXED: CallArityMode = CallArityMode(0);

pub const CAM_VARIADIC: CallArityMode = CallArityMode(1);

/// Fixed-underlying C++ byte enum; unnamed byte values remain representable.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CallEffectsMode(pub u8);

pub const CFXM_DEFAULT: CallEffectsMode = CallEffectsMode(0);

pub const CFXM_READNONE: CallEffectsMode = CallEffectsMode(1);

pub const CFXM_READONLY: CallEffectsMode = CallEffectsMode(2);

/// Fixed-underlying C++ byte enum; unnamed byte values remain representable.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CallUnwindMode(pub u8);

pub const CUM_DEFAULT: CallUnwindMode = CallUnwindMode(0);

pub const CUM_NO: CallUnwindMode = CallUnwindMode(1);

/// Fixed-underlying C++ byte enum; unnamed byte values remain representable.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CallReturnMode(pub u8);

pub const CRM_DEFAULT: CallReturnMode = CallReturnMode(0);

pub const CRM_NORETURN: CallReturnMode = CallReturnMode(1);

/// Fixed-underlying C++ byte enum; unnamed byte values remain representable.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ParamPassingMode(pub u8);

pub const PPM_DIRECT: ParamPassingMode = ParamPassingMode(0);

pub const PPM_INDIRECT_RESULT: ParamPassingMode = ParamPassingMode(1);

pub const PPM_BY_ADDRESS: ParamPassingMode = ParamPassingMode(2);

/// Fixed-underlying C++ byte enum; unnamed byte values remain representable.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ParamAliasMode(pub u8);

pub const PALM_DEFAULT: ParamAliasMode = ParamAliasMode(0);

pub const PALM_NOALIAS: ParamAliasMode = ParamAliasMode(1);

/// Fixed-underlying C++ byte enum; unnamed byte values remain representable.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct IndexProjectionKind(pub u8);

pub const IPK_NONE: IndexProjectionKind = IndexProjectionKind(0);

pub const IPK_ARRAY_ELEMENT: IndexProjectionKind = IndexProjectionKind(1);

pub const IPK_FIELD: IndexProjectionKind = IndexProjectionKind(2);

/// Fixed-underlying C++ byte enum; unnamed byte values remain representable.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct EightbyteClass(pub u8);

pub const EB_NONE: EightbyteClass = EightbyteClass(0);

pub const EB_INTEGER: EightbyteClass = EightbyteClass(1);

pub const EB_SSE: EightbyteClass = EightbyteClass(2);

pub const EB_SSEUP: EightbyteClass = EightbyteClass(3);

/// Fixed-underlying C++ byte enum; unnamed byte values remain representable.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ObjectClassBits(pub u8);

pub const OC_MEMORY: ObjectClassBits = ObjectClassBits(16);

pub const OC_X87: ObjectClassBits = ObjectClassBits(32);

pub const OC_COMPLEX_X87: ObjectClassBits = ObjectClassBits(64);

pub const OC_STATED: ObjectClassBits = ObjectClassBits(128);
pub const OC_SSE256: ObjectClassBits = ObjectClassBits(0x83);
pub const OC_SSE512: ObjectClassBits = ObjectClassBits(0x87);

pub fn object_vector_bytes(classes: u8) -> u32 {
    if classes == OC_SSE256.0 {
        32
    } else if classes == OC_SSE512.0 {
        64
    } else {
        0
    }
}

/// Fixed-underlying C++ byte enum; unnamed byte values remain representable.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct MetadataKey(pub u8);

impl MetadataKey {
    pub const Arity: Self = Self(0);
    pub const Effects: Self = Self(1);
    pub const Unwind: Self = Self(2);
    pub const Return: Self = Self(3);
    pub const Repeatable: Self = Self(4);
    pub const NoAliasResult: Self = Self(5);
    pub const ResultClasses: Self = Self(6);
    pub const ResultShape: Self = Self(7);
    pub const Storage: Self = Self(8);
    pub const Section: Self = Self(9);
    pub const Role: Self = Self(10);
    pub const Linkage: Self = Self(11);
    pub const Binding: Self = Self(12);
    pub const Object: Self = Self(13);
    pub const TlsFor: Self = Self(14);
    pub const KeepAlias: Self = Self(15);
    pub const PreferLocal: Self = Self(16);
    pub const ObjectRoot: Self = Self(17);
    pub const ForceInline: Self = Self(18);
    pub const InlineHint: Self = Self(19);
    pub const NoInline: Self = Self(20);
    pub const Replaceable: Self = Self(21);
    pub const Cold: Self = Self(22);
    pub const Pass: Self = Self(23);
    pub const Alias: Self = Self(24);
    pub const ObjectBytes: Self = Self(25);
    pub const Classes: Self = Self(26);
    pub const Shape: Self = Self(27);
    pub const Elision: Self = Self(28);
    pub const Projection: Self = Self(29);
    pub const ArgumentType: Self = Self(30);
    pub const ArgumentShape: Self = Self(31);
    pub const ThisReturn: Self = Self(32);
    pub const Visibility: Self = Self(33);
    pub const NoBuiltin: Self = Self(34);
}

pub const kSymbolRoleCount: u32 = SR_XSTATE_QUERY.0 as u32 + 1;

pub const kLanguageLinkageModeCount: u32 = LLM_C.0 as u32 + 1;

pub const kSymbolBindingModeCount: u32 = SBM_WEAK.0 as u32 + 1;

pub const kGlobalStorageModeCount: u32 = GSM_METADATA_STRINGS.0 as u32 + 1;

pub const kCallArityModeCount: u32 = CAM_VARIADIC.0 as u32 + 1;

pub const kCallEffectsModeCount: u32 = CFXM_READONLY.0 as u32 + 1;

pub const kCallUnwindModeCount: u32 = CUM_NO.0 as u32 + 1;

pub const kCallReturnModeCount: u32 = CRM_NONNULL.0 as u32 + 1;

pub const kParamPassingModeCount: u32 = PPM_BY_ADDRESS.0 as u32 + 1;

pub const kParamAliasModeCount: u32 = PALM_EXCLUSIVE_RESULT.0 as u32 + 1;

pub const kIndexProjectionKindCount: u32 = IPK_FIELD.0 as u32 + 1;

pub const kEightbyteClassCount: u32 = EB_SSEUP.0 as u32 + 1;

pub const kMetadataKeyCount: u32 = MetadataKey::NoBuiltin.0 as u32 + 1;

pub fn spelling_SymbolRole(value: SymbolRole) -> &'static CStr {
    static kRoles: [&CStr; kSymbolRoleCount as usize] = [
        c"",
        c"entry",
        c"init",
        c"fini",
        c"eh_allocate_exception",
        c"eh_begin_catch",
        c"eh_end_catch",
        c"eh_rethrow",
        c"eh_throw",
        c"eh_personality",
        c"eh_resume",
        c"allocate_memory",
        c"free_memory",
        c"terminate",
        c"pure_virtual",
        c"dynamic_cast",
        c"bad_cast",
        c"bad_typeid",
        c"rtti_class",
        c"rtti_si",
        c"rtti_vmi",
        c"rtti_data",
        c"bad_array_new_length",
        c"rtti_pointer",
        c"cpu_query",
        c"xstate_query",
    ];
    kRoles[value.0 as usize]
}

pub fn spelling_LanguageLinkageMode(value: LanguageLinkageMode) -> &'static CStr {
    static kLinkages: [&CStr; kLanguageLinkageModeCount as usize] = [c"", c"c"];
    kLinkages[value.0 as usize]
}

pub fn spelling_SymbolBindingMode(value: SymbolBindingMode) -> &'static CStr {
    static kBindings: [&CStr; kSymbolBindingModeCount as usize] =
        [c"", c"internal", c"strong", c"weak"];
    kBindings[value.0 as usize]
}

pub fn spelling_SymbolVisibility(value: SymbolVisibility) -> &'static CStr {
    static kVisibility: [&CStr; kSymbolVisibilityCount as usize] =
        [c"", c"internal", c"hidden", c"protected"];
    kVisibility[value.0 as usize]
}

pub fn spelling_GlobalStorageMode(value: GlobalStorageMode) -> &'static CStr {
    static kStorages: [&CStr; kGlobalStorageModeCount as usize] = [
        c"",
        c"readonly",
        c"thread_local",
        c"metadata",
        c"metadata_strings",
    ];
    kStorages[value.0 as usize]
}

pub fn spelling_CallArityMode(value: CallArityMode) -> &'static CStr {
    static kArities: [&CStr; kCallArityModeCount as usize] = [c"", c"variadic"];
    kArities[value.0 as usize]
}

pub fn spelling_CallEffectsMode(value: CallEffectsMode) -> &'static CStr {
    static kEffects: [&CStr; kCallEffectsModeCount as usize] = [c"", c"readnone", c"readonly"];
    kEffects[value.0 as usize]
}

pub fn spelling_CallUnwindMode(value: CallUnwindMode) -> &'static CStr {
    static kUnwinds: [&CStr; kCallUnwindModeCount as usize] = [c"", c"no"];
    kUnwinds[value.0 as usize]
}

pub fn spelling_CallReturnMode(value: CallReturnMode) -> &'static CStr {
    static kReturns: [&CStr; kCallReturnModeCount as usize] = [c"", c"noreturn", c"nonnull"];
    kReturns[value.0 as usize]
}

pub fn spelling_ParamPassingMode(value: ParamPassingMode) -> &'static CStr {
    static kPasses: [&CStr; kParamPassingModeCount as usize] =
        [c"", c"indirect_result", c"by_address"];
    kPasses[value.0 as usize]
}

pub fn spelling_ParamAliasMode(value: ParamAliasMode) -> &'static CStr {
    static kAliases: [&CStr; kParamAliasModeCount as usize] =
        [c"", c"noalias", c"exclusive_result"];
    kAliases[value.0 as usize]
}

pub fn spelling_IndexProjectionKind(value: IndexProjectionKind) -> &'static CStr {
    static kProjections: [&CStr; kIndexProjectionKindCount as usize] =
        [c"", c"array_element", c"field"];
    kProjections[value.0 as usize]
}

pub fn spelling_EightbyteClass(value: EightbyteClass) -> &'static CStr {
    static kEightbytes: [&CStr; kEightbyteClassCount as usize] =
        [c"none", c"integer", c"sse", c"sseup"];
    kEightbytes[value.0 as usize]
}

pub fn spelling_MetadataKey(value: MetadataKey) -> &'static CStr {
    static kKeys: [&CStr; kMetadataKeyCount as usize] = [
        c"arity",
        c"effects",
        c"unwind",
        c"return",
        c"repeatable",
        c"noalias_result",
        c"result_classes",
        c"result_shape",
        c"storage",
        c"section",
        c"role",
        c"linkage",
        c"binding",
        c"object",
        c"tls_for",
        c"keep_alias",
        c"prefer_local",
        c"object_root",
        c"force_inline",
        c"inline_hint",
        c"no_inline",
        c"replaceable",
        c"cold",
        c"pass",
        c"alias",
        c"object_bytes",
        c"classes",
        c"shape",
        c"elision",
        c"projection",
        c"argument_type",
        c"argument_shape",
        c"this_return",
        c"visibility",
        c"no_builtin",
    ];
    kKeys[value.0 as usize]
}

pub fn from_spelling_SymbolRole(text: &[u8], length: usize, value: &mut SymbolRole) -> bool {
    detail::find_spelling(
        text,
        length,
        1,
        kSymbolRoleCount,
        value,
        SymbolRole,
        spelling_SymbolRole,
    )
}

pub fn from_spelling_LanguageLinkageMode(
    text: &[u8],
    length: usize,
    value: &mut LanguageLinkageMode,
) -> bool {
    detail::find_spelling(
        text,
        length,
        1,
        kLanguageLinkageModeCount,
        value,
        LanguageLinkageMode,
        spelling_LanguageLinkageMode,
    )
}

pub fn from_spelling_SymbolBindingMode(
    text: &[u8],
    length: usize,
    value: &mut SymbolBindingMode,
) -> bool {
    detail::find_spelling(
        text,
        length,
        1,
        kSymbolBindingModeCount,
        value,
        SymbolBindingMode,
        spelling_SymbolBindingMode,
    )
}

pub fn from_spelling_SymbolVisibility(
    text: &[u8],
    length: usize,
    value: &mut SymbolVisibility,
) -> bool {
    detail::find_spelling(
        text,
        length,
        1,
        kSymbolVisibilityCount,
        value,
        SymbolVisibility,
        spelling_SymbolVisibility,
    )
}

pub fn source_visibility(text: &[u8], length: usize, value: &mut SymbolVisibility) -> bool {
    if detail::same_spelling(c"default", text, length) {
        *value = SV_DEFAULT;
        return true;
    }
    from_spelling_SymbolVisibility(text, length, value)
}

pub fn from_spelling_GlobalStorageMode(
    text: &[u8],
    length: usize,
    value: &mut GlobalStorageMode,
) -> bool {
    detail::find_spelling(
        text,
        length,
        1,
        kGlobalStorageModeCount,
        value,
        GlobalStorageMode,
        spelling_GlobalStorageMode,
    )
}

pub fn from_spelling_CallArityMode(text: &[u8], length: usize, value: &mut CallArityMode) -> bool {
    detail::find_spelling(
        text,
        length,
        1,
        kCallArityModeCount,
        value,
        CallArityMode,
        spelling_CallArityMode,
    )
}

pub fn from_spelling_CallEffectsMode(
    text: &[u8],
    length: usize,
    value: &mut CallEffectsMode,
) -> bool {
    detail::find_spelling(
        text,
        length,
        1,
        kCallEffectsModeCount,
        value,
        CallEffectsMode,
        spelling_CallEffectsMode,
    )
}

pub fn from_spelling_CallUnwindMode(
    text: &[u8],
    length: usize,
    value: &mut CallUnwindMode,
) -> bool {
    detail::find_spelling(
        text,
        length,
        1,
        kCallUnwindModeCount,
        value,
        CallUnwindMode,
        spelling_CallUnwindMode,
    )
}

pub fn from_spelling_CallReturnMode(
    text: &[u8],
    length: usize,
    value: &mut CallReturnMode,
) -> bool {
    detail::find_spelling(
        text,
        length,
        1,
        kCallReturnModeCount,
        value,
        CallReturnMode,
        spelling_CallReturnMode,
    )
}

pub fn from_spelling_ParamPassingMode(
    text: &[u8],
    length: usize,
    value: &mut ParamPassingMode,
) -> bool {
    detail::find_spelling(
        text,
        length,
        1,
        kParamPassingModeCount,
        value,
        ParamPassingMode,
        spelling_ParamPassingMode,
    )
}

pub fn from_spelling_ParamAliasMode(
    text: &[u8],
    length: usize,
    value: &mut ParamAliasMode,
) -> bool {
    detail::find_spelling(
        text,
        length,
        1,
        kParamAliasModeCount,
        value,
        ParamAliasMode,
        spelling_ParamAliasMode,
    )
}

pub fn from_spelling_IndexProjectionKind(
    text: &[u8],
    length: usize,
    value: &mut IndexProjectionKind,
) -> bool {
    detail::find_spelling(
        text,
        length,
        1,
        kIndexProjectionKindCount,
        value,
        IndexProjectionKind,
        spelling_IndexProjectionKind,
    )
}

pub fn from_spelling_MetadataKey(text: &[u8], length: usize, value: &mut MetadataKey) -> bool {
    detail::find_spelling(
        text,
        length,
        0,
        kMetadataKeyCount,
        value,
        MetadataKey,
        spelling_MetadataKey,
    )
}

pub mod detail {
    use std::ffi::CStr;

    pub fn same_spelling(spelling: &CStr, text: &[u8], length: usize) -> bool {
        spelling.to_bytes().len() == length && spelling.to_bytes() == &text[..length]
    }

    // The two function arguments supply C++'s enum cast and ADL spelling lookup.
    pub fn find_spelling<E>(
        text: &[u8],
        length: usize,
        first: u32,
        count: u32,
        value: &mut E,
        cast: fn(u8) -> E,
        spelling: fn(E) -> &'static CStr,
    ) -> bool {
        let mut i = first;
        while i < count {
            if same_spelling(spelling(cast(i as u8)), text, length) {
                *value = cast(i as u8);
                return true;
            }
            i += 1;
        }
        false
    }
}

pub fn eightbyte_class(classes: u8, eightbyte: u32) -> EightbyteClass {
    if eightbyte < 2 {
        EightbyteClass((classes >> (2 * eightbyte)) & 3)
    } else {
        EB_NONE
    }
}

pub fn is_boundary_key(key: MetadataKey) -> bool {
    key <= MetadataKey::ResultShape || key == MetadataKey::ThisReturn
}
pub fn is_symbol_key(key: MetadataKey) -> bool {
    (key >= MetadataKey::Storage && key <= MetadataKey::Cold)
        || key == MetadataKey::Visibility
        || key == MetadataKey::NoBuiltin
}
pub fn is_parameter_key(key: MetadataKey) -> bool {
    key >= MetadataKey::Pass && key <= MetadataKey::Shape
}
pub fn symbol_flag_key(flag: SymbolFlag) -> MetadataKey {
    if flag == SF_REPLACEABLE {
        MetadataKey::Replaceable
    } else if flag == SF_COLD {
        MetadataKey::Cold
    } else if flag == SF_KEEP_ALIAS {
        MetadataKey::KeepAlias
    } else if flag == SF_PREFER_LOCAL {
        MetadataKey::PreferLocal
    } else if flag == SF_OBJECT_ROOT {
        MetadataKey::ObjectRoot
    } else if flag == SF_FORCE_INLINE {
        MetadataKey::ForceInline
    } else if flag == SF_INLINE_HINT {
        MetadataKey::InlineHint
    } else {
        MetadataKey::NoInline
    }
}
pub fn symbol_flag_of(key: MetadataKey) -> u8 {
    if key >= MetadataKey::KeepAlias && key <= MetadataKey::Cold {
        (1u32 << (key.0 as u32 - MetadataKey::KeepAlias.0 as u32)) as u8
    } else {
        0
    }
}
pub fn metadata_yes_spelling() -> &'static CStr {
    c"yes"
}
pub fn elision_copy_spelling() -> &'static CStr {
    c"copy"
}
pub fn is_global_role(role: SymbolRole) -> bool {
    (role >= SR_RTTI_CLASS && role <= SR_RTTI_DATA) || role == SR_RTTI_POINTER
}
pub fn is_singleton_role(role: SymbolRole) -> bool {
    role != SR_NONE && role != SR_RTTI_DATA
}
pub fn legacy_role_symbol(role: SymbolRole) -> Option<&'static CStr> {
    if role == SR_ENTRY {
        Some(c"main")
    } else if role == SR_INIT {
        Some(c"__cppgm_init")
    } else if role == SR_FINI {
        Some(c"__cppgm_fini")
    } else {
        None
    }
}
pub fn append_object_classes(
    out: &mut ByteString,
    classes: u8,
    bytes: u64,
) -> Result<(), StringError> {
    let vector_bytes = object_vector_bytes(classes);
    if vector_bytes != 0 {
        out.append(if vector_bytes == 32 {
            b"sse256"
        } else {
            b"sse512"
        })?;
        return Ok(());
    }
    if classes == (OC_STATED.0 | OC_MEMORY.0) {
        out.append(b"memory")?;
        return Ok(());
    }
    if classes == (OC_STATED.0 | OC_X87.0) {
        out.append(b"x87")?;
        return Ok(());
    }
    if classes == (OC_STATED.0 | OC_COMPLEX_X87.0) {
        out.append(b"complex_x87")?;
        return Ok(());
    }
    if (classes & !(OC_STATED.0 | 15)) != 0 || (classes & OC_STATED.0) == 0 {
        // std::to_string(unsigned(classes)) is at most three digits, hence SSO.
        let mut buffer = [0; 20];
        out.append(crate::compat::host_metrics::decimal_long(
            classes as i64,
            &mut buffer,
        ))?;
        return Ok(());
    }
    out.append(spelling_EightbyteClass(eightbyte_class(classes, 0)).to_bytes())?;
    if bytes > 8 || bytes == 0 {
        out.push_back(b'_')?;
        out.append(spelling_EightbyteClass(eightbyte_class(classes, 1)).to_bytes())?;
    }
    Ok(())
}
pub fn object_classes_from_spelling(
    text: &[u8],
    length: usize,
    bytes: u64,
    extensions: bool,
) -> u8 {
    if extensions && (bytes == 0 || bytes == 32) && detail::same_spelling(c"sse256", text, length) {
        return OC_SSE256.0;
    }
    if extensions && (bytes == 0 || bytes == 64) && detail::same_spelling(c"sse512", text, length) {
        return OC_SSE512.0;
    }
    if detail::same_spelling(c"memory", text, length) {
        return OC_STATED.0 | OC_MEMORY.0;
    }
    if extensions && detail::same_spelling(c"x87", text, length) {
        return OC_STATED.0 | OC_X87.0;
    }
    if extensions && detail::same_spelling(c"complex_x87", text, length) {
        return OC_STATED.0 | OC_COMPLEX_X87.0;
    }
    let eightbytes = if bytes == 0 || bytes > 16 {
        2u32
    } else {
        bytes.div_ceil(8) as u32
    };
    let mut classes = OC_STATED.0;
    let mut at = 0usize;
    let mut k = 0u32;
    while k < eightbytes {
        let mut end = at;
        while end < length && text[end] != b'_' {
            end += 1;
        }
        let mut found = EB_NONE;
        if !detail::find_spelling(
            &text[at..],
            end - at,
            0,
            if extensions {
                kEightbyteClassCount
            } else {
                EB_SSEUP.0 as u32
            },
            &mut found,
            EightbyteClass,
            spelling_EightbyteClass,
        ) || (end == length) != (k + 1 == eightbytes)
        {
            return 0;
        }
        classes = (classes as u32 | (found.0 as u32) << (2 * k)) as u8;
        at = end + 1;
        k += 1;
    }
    if object_vector_bytes(classes) == 0 {
        classes
    } else {
        0
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SymbolFacts {
    pub role: SymbolRole,
    pub linkage: LanguageLinkageMode,
    pub binding: SymbolBindingMode,
    pub storage: GlobalStorageMode,
    pub visibility: SymbolVisibility,
    pub flags: u8,
    pub no_builtin: bool,
}
impl Default for SymbolFacts {
    fn default() -> Self {
        Self {
            role: SR_NONE,
            linkage: LLM_DEFAULT,
            binding: SBM_DEFAULT,
            storage: GSM_DEFAULT,
            visibility: SV_DEFAULT,
            flags: 0,
            no_builtin: false,
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct FunctionBoundaryMetadata {
    pub arity: CallArityMode,
    pub effects: CallEffectsMode,
    pub unwind: CallUnwindMode,
    pub returns: CallReturnMode,
    pub repeatable: bool,
    pub noalias_result: bool,
    pub this_return: bool,
    pub result_classes: u8,
    pub result_shape: AggregateShape,
}
impl Default for FunctionBoundaryMetadata {
    fn default() -> Self {
        Self {
            arity: CAM_FIXED,
            effects: CFXM_DEFAULT,
            unwind: CUM_DEFAULT,
            returns: CRM_DEFAULT,
            repeatable: false,
            noalias_result: false,
            this_return: false,
            result_shape: Default::default(),
            result_classes: 0,
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ParameterMetadata {
    pub pass: ParamPassingMode,
    pub alias: ParamAliasMode,
    pub classes: u8,
    pub shape: AggregateShape,
    pub object_bytes: u64,
}
impl Default for ParameterMetadata {
    fn default() -> Self {
        Self {
            pass: PPM_DIRECT,
            alias: PALM_DEFAULT,
            classes: 0,
            shape: Default::default(),
            object_bytes: 0,
        }
    }
}

pub const SR_XSTATE_QUERY: SymbolRole = SymbolRole(25);

pub const SF_COLD: SymbolFlag = SymbolFlag(128);

pub const CRM_NONNULL: CallReturnMode = CallReturnMode(2);

pub const PALM_EXCLUSIVE_RESULT: ParamAliasMode = ParamAliasMode(2);
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AggregateElement(pub u8);
impl AggregateElement {
    pub const None: Self = Self(0);
    pub const Empty: Self = Self(1);
    pub const Mixed: Self = Self(2);
    pub const I1: Self = Self(3);
    pub const I8: Self = Self(4);
    pub const U8: Self = Self(5);
    pub const I16: Self = Self(6);
    pub const U16: Self = Self(7);
    pub const I32: Self = Self(8);
    pub const U32: Self = Self(9);
    pub const I64: Self = Self(10);
    pub const I128: Self = Self(11);
    pub const F32: Self = Self(12);
    pub const F64: Self = Self(13);
    pub const F128: Self = Self(14);
    pub const Pointer: Self = Self(15);
    pub const Vector128: Self = Self(16);
}

pub const kAggregateElementCount: u32 = AggregateElement::Vector128.0 as u32 + 1;
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AggregateShape {
    pub count: u16,
    pub element: AggregateElement,
    pub reserved: u8,
}
impl Default for AggregateShape {
    fn default() -> Self {
        Self {
            count: 0,
            element: AggregateElement::None,
            reserved: 0,
        }
    }
}
impl PartialEq for AggregateShape {
    fn eq(&self, other: &Self) -> bool {
        self.count == other.count && self.element == other.element
    }
}
impl Eq for AggregateShape {}
pub fn spelling_AggregateElement(element: AggregateElement) -> &'static CStr {
    const NAMES: [&CStr; kAggregateElementCount as usize] = [
        c"", c"empty", c"mixed", c"i1", c"i8", c"u8", c"i16", c"u16", c"i32", c"u32", c"i64",
        c"i128", c"f32", c"f64", c"f128", c"ptr", c"v128",
    ];
    NAMES[element.0 as usize]
}
pub fn from_spelling_AggregateElement(
    text: &[u8],
    length: usize,
    value: &mut AggregateElement,
) -> bool {
    detail::find_spelling(
        text,
        length,
        1,
        kAggregateElementCount,
        value,
        AggregateElement,
        spelling_AggregateElement,
    )
}
pub fn append_aggregate_shape(
    out: &mut ByteString,
    shape: AggregateShape,
) -> Result<(), StringError> {
    out.append(spelling_AggregateElement(shape.element).to_bytes())?;
    if shape.count != 0 {
        out.push_back(b'x')?;
        let mut digits = [0; 5];
        let mut count = shape.count as u32;
        let mut size = 0;
        loop {
            digits[size] = b'0' + (count % 10) as u8;
            size += 1;
            count /= 10;
            if count == 0 {
                break;
            }
        }
        while size != 0 {
            size -= 1;
            out.push_back(digits[size])?;
        }
    }
    Ok(())
}
pub fn aggregate_shape_from_spelling(
    text: &[u8],
    length: usize,
    shape: &mut AggregateShape,
) -> bool {
    let mut split = length;
    while split > 0 && text[split - 1] >= b'0' && text[split - 1] <= b'9' {
        split -= 1;
    }
    let counted = split > 0 && split < length && text[split - 1] == b'x';
    let mut element = AggregateElement::None;
    if !from_spelling_AggregateElement(text, if counted { split - 1 } else { length }, &mut element)
    {
        return false;
    }
    let mut count = 0u32;
    if counted {
        for text_byte in text[..length].iter().skip(split) {
            count = count
                .wrapping_mul(10)
                .wrapping_add((*text_byte - b'0') as u32);
            if count > 65535 {
                return false;
            }
        }
    }
    let scalar = element > AggregateElement::Mixed;
    if scalar != (count != 0) || counted != scalar {
        return false;
    }
    shape.element = element;
    shape.count = count as u16;
    true
}

impl crate::compat::zeroed::Zeroed for SymbolVisibility {
    const ZEROED: Self = Self(0);
}
