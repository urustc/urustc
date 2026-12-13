//! Translation of dev/src/lex/gnu_builtins.cpp.

use super::gnu_builtins_h::*;
use super::token_kind_h::TokenKind;
use std::ffi::CStr;

#[path = "registry.rs"]
mod registry;
use registry::kGnuBuiltins;

static kLibmFunctions: &[(&CStr, &CStr)] = &[
    (c"acos", c"TT"),
    (c"acosh", c"TT"),
    (c"asin", c"TT"),
    (c"asinh", c"TT"),
    (c"atan", c"TT"),
    (c"atan2", c"TTT"),
    (c"atanh", c"TT"),
    (c"cabs", c"TZ"),
    (c"cacos", c"ZZ"),
    (c"cacosh", c"ZZ"),
    (c"carg", c"TZ"),
    (c"casin", c"ZZ"),
    (c"casinh", c"ZZ"),
    (c"catan", c"ZZ"),
    (c"catanh", c"ZZ"),
    (c"cbrt", c"TT"),
    (c"ccos", c"ZZ"),
    (c"ccosh", c"ZZ"),
    (c"ceil", c"TT"),
    (c"cexp", c"ZZ"),
    (c"cimag", c"TZ"),
    (c"clog", c"ZZ"),
    (c"conj", c"ZZ"),
    (c"copysign", c"TTT"),
    (c"cos", c"TT"),
    (c"cosh", c"TT"),
    (c"cpow", c"ZZZ"),
    (c"cproj", c"ZZ"),
    (c"creal", c"TZ"),
    (c"csin", c"ZZ"),
    (c"csinh", c"ZZ"),
    (c"csqrt", c"ZZ"),
    (c"ctan", c"ZZ"),
    (c"ctanh", c"ZZ"),
    (c"erf", c"TT"),
    (c"erfc", c"TT"),
    (c"exp", c"TT"),
    (c"exp2", c"TT"),
    (c"expm1", c"TT"),
    (c"fabs", c"TT"),
    (c"fdim", c"TTT"),
    (c"floor", c"TT"),
    (c"fma", c"TTTT"),
    (c"fmax", c"TTT"),
    (c"fmin", c"TTT"),
    (c"fmod", c"TTT"),
    (c"frexp", c"TTi*"),
    (c"hypot", c"TTT"),
    (c"ilogb", c"iT"),
    (c"ldexp", c"TTi"),
    (c"lgamma", c"TT"),
    (c"llrint", c"xT"),
    (c"llround", c"xT"),
    (c"log", c"TT"),
    (c"log10", c"TT"),
    (c"log1p", c"TT"),
    (c"log2", c"TT"),
    (c"logb", c"TT"),
    (c"lrint", c"lT"),
    (c"lround", c"lT"),
    (c"modf", c"TTT*"),
    (c"nearbyint", c"TT"),
    (c"nextafter", c"TTT"),
    (c"nexttoward", c"TTe"),
    (c"pow", c"TTT"),
    (c"remainder", c"TTT"),
    (c"remquo", c"TTTi*"),
    (c"rint", c"TT"),
    (c"round", c"TT"),
    (c"scalbln", c"TTl"),
    (c"scalbn", c"TTi"),
    (c"sin", c"TT"),
    (c"sinh", c"TT"),
    (c"sqrt", c"TT"),
    (c"tan", c"TT"),
    (c"tanh", c"TT"),
    (c"tgamma", c"TT"),
    (c"trunc", c"TT"),
];

static kTraitNames: &[&CStr] = &[
    c"__is_class",
    c"__is_enum",
    c"__is_union",
    c"__is_void",
    c"__is_nullptr",
    c"__is_integral",
    c"__is_floating_point",
    c"__is_array",
    c"__is_bounded_array",
    c"__is_unbounded_array",
    c"__is_pointer",
    c"__is_lvalue_reference",
    c"__is_rvalue_reference",
    c"__is_reference",
    c"__is_member_object_pointer",
    c"__is_member_function_pointer",
    c"__is_member_pointer",
    c"__is_function",
    c"__is_arithmetic",
    c"__is_fundamental",
    c"__is_object",
    c"__is_scalar",
    c"__is_compound",
    c"__is_const",
    c"__is_volatile",
    c"__is_signed",
    c"__is_unsigned",
    c"__is_referenceable",
    c"__is_scoped_enum",
    c"__is_empty",
    c"__is_polymorphic",
    c"__is_abstract",
    c"__is_final",
    c"__is_aggregate",
    c"__is_trivial",
    c"__is_trivially_copyable",
    c"__has_unique_object_representations",
    c"__is_standard_layout",
    c"__is_pod",
    c"__is_literal_type",
    c"__has_trivial_destructor",
    c"__has_virtual_destructor",
    c"__is_destructible",
    c"__is_nothrow_destructible",
    c"__is_trivially_destructible",
    c"__has_trivial_constructor",
    c"__has_trivial_copy",
    c"__has_trivial_assign",
    c"__has_nothrow_constructor",
    c"__has_nothrow_copy",
    c"__has_nothrow_assign",
    c"__array_rank",
    c"__builtin_offsetof",
    c"__is_same",
    c"__builtin_types_compatible_p",
    c"__is_base_of",
    c"__is_assignable",
    c"__is_nothrow_assignable",
    c"__is_trivially_assignable",
    c"__is_convertible",
    c"__is_convertible_to",
    c"__is_nothrow_convertible",
    c"__reference_binds_to_temporary",
    c"__reference_constructs_from_temporary",
    c"__reference_converts_from_temporary",
    c"__is_constructible",
    c"__is_nothrow_constructible",
    c"__is_trivially_constructible",
    c"__is_invocable",
    c"__is_nothrow_invocable",
    c"__underlying_type",
    c"__add_lvalue_reference",
    c"__add_pointer",
    c"__add_rvalue_reference",
    c"__decay",
    c"__make_signed",
    c"__make_unsigned",
    c"__remove_all_extents",
    c"__remove_const",
    c"__remove_cv",
    c"__remove_cvref",
    c"__remove_extent",
    c"__remove_pointer",
    c"__remove_reference_t",
    c"__remove_reference",
    c"__remove_restrict",
    c"__remove_volatile",
    c"_Atomic",
    c"_BitInt",
    c"__integer_pack",
    c"__builtin_va_arg",
    c"__builtin_convertvector",
    c"__builtin_bit_cast",
    c"__builtin_classify_type",
];

const kSpelledTraits: u32 = kTraitNames.len() as u32;
const _: () = assert!(kSpelledTraits == GnuTrait::Declval.0 as u32);

pub static kGnuKeywords: [GnuKeyword; 17] = [
    GnuKeyword {
        spelling: StaticCStr::new(c"__inline"),
        kind: TokenKind::KW_INLINE,
        dropped: false,
    },
    GnuKeyword {
        spelling: StaticCStr::new(c"__inline__"),
        kind: TokenKind::KW_INLINE,
        dropped: false,
    },
    GnuKeyword {
        spelling: StaticCStr::new(c"__const"),
        kind: TokenKind::KW_CONST,
        dropped: false,
    },
    GnuKeyword {
        spelling: StaticCStr::new(c"__const__"),
        kind: TokenKind::KW_CONST,
        dropped: false,
    },
    GnuKeyword {
        spelling: StaticCStr::new(c"__volatile"),
        kind: TokenKind::KW_VOLATILE,
        dropped: false,
    },
    GnuKeyword {
        spelling: StaticCStr::new(c"__volatile__"),
        kind: TokenKind::KW_VOLATILE,
        dropped: false,
    },
    GnuKeyword {
        spelling: StaticCStr::new(c"__signed"),
        kind: TokenKind::KW_SIGNED,
        dropped: false,
    },
    GnuKeyword {
        spelling: StaticCStr::new(c"__signed__"),
        kind: TokenKind::KW_SIGNED,
        dropped: false,
    },
    GnuKeyword {
        spelling: StaticCStr::new(c"__decltype"),
        kind: TokenKind::KW_DECLTYPE,
        dropped: false,
    },
    GnuKeyword {
        spelling: StaticCStr::new(c"__alignof"),
        kind: TokenKind::KW_ALIGNOF,
        dropped: false,
    },
    GnuKeyword {
        spelling: StaticCStr::new(c"__alignof__"),
        kind: TokenKind::KW_ALIGNOF,
        dropped: false,
    },
    GnuKeyword {
        spelling: StaticCStr::new(c"__asm"),
        kind: TokenKind::KW_ASM,
        dropped: false,
    },
    GnuKeyword {
        spelling: StaticCStr::new(c"__asm__"),
        kind: TokenKind::KW_ASM,
        dropped: false,
    },
    GnuKeyword {
        spelling: StaticCStr::new(c"__thread"),
        kind: TokenKind::KW_THREAD_LOCAL,
        dropped: false,
    },
    GnuKeyword {
        spelling: StaticCStr::new(c"__restrict"),
        kind: TokenKind::KW_RESTRICT,
        dropped: true,
    },
    GnuKeyword {
        spelling: StaticCStr::new(c"__restrict__"),
        kind: TokenKind::KW_RESTRICT,
        dropped: true,
    },
    GnuKeyword {
        spelling: StaticCStr::new(c"__extension__"),
        kind: TokenKind::KW_INLINE,
        dropped: true,
    },
];

pub const kGnuKeywordCount: u32 = kGnuKeywords.len() as u32;

pub static kGnuVectorLaneOperations: [GnuVectorLaneOperation; 16] = [
    GnuVectorLaneOperation {
        kind: b'e' as i8,
        lanes: 16,
        lane: b'c' as i8,
    },
    GnuVectorLaneOperation {
        kind: b'e' as i8,
        lanes: 2,
        lane: b'd' as i8,
    },
    GnuVectorLaneOperation {
        kind: b'e' as i8,
        lanes: 2,
        lane: b'x' as i8,
    },
    GnuVectorLaneOperation {
        kind: b'e' as i8,
        lanes: 2,
        lane: b'i' as i8,
    },
    GnuVectorLaneOperation {
        kind: b'e' as i8,
        lanes: 4,
        lane: b's' as i8,
    },
    GnuVectorLaneOperation {
        kind: b'e' as i8,
        lanes: 4,
        lane: b'f' as i8,
    },
    GnuVectorLaneOperation {
        kind: b'e' as i8,
        lanes: 4,
        lane: b'i' as i8,
    },
    GnuVectorLaneOperation {
        kind: b'e' as i8,
        lanes: 8,
        lane: b's' as i8,
    },
    GnuVectorLaneOperation {
        kind: b'i' as i8,
        lanes: 2,
        lane: b'i' as i8,
    },
    GnuVectorLaneOperation {
        kind: b'i' as i8,
        lanes: 4,
        lane: b's' as i8,
    },
    GnuVectorLaneOperation {
        kind: b'i' as i8,
        lanes: 8,
        lane: b'a' as i8,
    },
    GnuVectorLaneOperation {
        kind: b's' as i8,
        lanes: 4,
        lane: b's' as i8,
    },
    GnuVectorLaneOperation {
        kind: b's' as i8,
        lanes: 8,
        lane: b's' as i8,
    },
    GnuVectorLaneOperation {
        kind: b's' as i8,
        lanes: 16,
        lane: b'c' as i8,
    },
    GnuVectorLaneOperation {
        kind: b's' as i8,
        lanes: 2,
        lane: b'x' as i8,
    },
    GnuVectorLaneOperation {
        kind: b's' as i8,
        lanes: 4,
        lane: b'i' as i8,
    },
];

pub static kGnuAtomicOperations: [GnuAtomicOperation; 26] = [
    GnuAtomicOperation {
        suffix: StaticCStr::new(c"load_n"),
        roles: StaticCStr::new(c"po"),
        result: b'T' as i8,
    },
    GnuAtomicOperation {
        suffix: StaticCStr::new(c"load"),
        roles: StaticCStr::new(c"pro"),
        result: b'-' as i8,
    },
    GnuAtomicOperation {
        suffix: StaticCStr::new(c"store_n"),
        roles: StaticCStr::new(c"pvo"),
        result: b'-' as i8,
    },
    GnuAtomicOperation {
        suffix: StaticCStr::new(c"store"),
        roles: StaticCStr::new(c"pro"),
        result: b'-' as i8,
    },
    GnuAtomicOperation {
        suffix: StaticCStr::new(c"exchange_n"),
        roles: StaticCStr::new(c"pvo"),
        result: b'T' as i8,
    },
    GnuAtomicOperation {
        suffix: StaticCStr::new(c"exchange"),
        roles: StaticCStr::new(c"prro"),
        result: b'-' as i8,
    },
    GnuAtomicOperation {
        suffix: StaticCStr::new(c"compare_exchange_n"),
        roles: StaticCStr::new(c"prvboo"),
        result: b'B' as i8,
    },
    GnuAtomicOperation {
        suffix: StaticCStr::new(c"compare_exchange"),
        roles: StaticCStr::new(c"prrboo"),
        result: b'B' as i8,
    },
    GnuAtomicOperation {
        suffix: StaticCStr::new(c"add_fetch"),
        roles: StaticCStr::new(c"pvo"),
        result: b'T' as i8,
    },
    GnuAtomicOperation {
        suffix: StaticCStr::new(c"sub_fetch"),
        roles: StaticCStr::new(c"pvo"),
        result: b'T' as i8,
    },
    GnuAtomicOperation {
        suffix: StaticCStr::new(c"and_fetch"),
        roles: StaticCStr::new(c"pvo"),
        result: b'T' as i8,
    },
    GnuAtomicOperation {
        suffix: StaticCStr::new(c"or_fetch"),
        roles: StaticCStr::new(c"pvo"),
        result: b'T' as i8,
    },
    GnuAtomicOperation {
        suffix: StaticCStr::new(c"xor_fetch"),
        roles: StaticCStr::new(c"pvo"),
        result: b'T' as i8,
    },
    GnuAtomicOperation {
        suffix: StaticCStr::new(c"nand_fetch"),
        roles: StaticCStr::new(c"pvo"),
        result: b'T' as i8,
    },
    GnuAtomicOperation {
        suffix: StaticCStr::new(c"fetch_add"),
        roles: StaticCStr::new(c"pvo"),
        result: b'T' as i8,
    },
    GnuAtomicOperation {
        suffix: StaticCStr::new(c"fetch_sub"),
        roles: StaticCStr::new(c"pvo"),
        result: b'T' as i8,
    },
    GnuAtomicOperation {
        suffix: StaticCStr::new(c"fetch_and"),
        roles: StaticCStr::new(c"pvo"),
        result: b'T' as i8,
    },
    GnuAtomicOperation {
        suffix: StaticCStr::new(c"fetch_or"),
        roles: StaticCStr::new(c"pvo"),
        result: b'T' as i8,
    },
    GnuAtomicOperation {
        suffix: StaticCStr::new(c"fetch_xor"),
        roles: StaticCStr::new(c"pvo"),
        result: b'T' as i8,
    },
    GnuAtomicOperation {
        suffix: StaticCStr::new(c"fetch_nand"),
        roles: StaticCStr::new(c"pvo"),
        result: b'T' as i8,
    },
    GnuAtomicOperation {
        suffix: StaticCStr::new(c"test_and_set"),
        roles: StaticCStr::new(c"po"),
        result: b'B' as i8,
    },
    GnuAtomicOperation {
        suffix: StaticCStr::new(c"clear"),
        roles: StaticCStr::new(c"po"),
        result: b'-' as i8,
    },
    GnuAtomicOperation {
        suffix: StaticCStr::new(c"thread_fence"),
        roles: StaticCStr::new(c"o"),
        result: b'-' as i8,
    },
    GnuAtomicOperation {
        suffix: StaticCStr::new(c"signal_fence"),
        roles: StaticCStr::new(c"o"),
        result: b'-' as i8,
    },
    GnuAtomicOperation {
        suffix: StaticCStr::new(c"always_lock_free"),
        roles: StaticCStr::new(c"sr"),
        result: b'C' as i8,
    },
    GnuAtomicOperation {
        suffix: StaticCStr::new(c"is_lock_free"),
        roles: StaticCStr::new(c"sr"),
        result: b'L' as i8,
    },
];

pub const kGnuAtomicOperationCount: u32 = kGnuAtomicOperations.len() as u32;

pub static kGnuSyncOperations: [GnuSyncOperation; 17] = [
    GnuSyncOperation {
        suffix: StaticCStr::new(c"fetch_and_add"),
        atomic: 14,
        roles: StaticCStr::new(c"pv"),
        result: b'T' as i8,
        order: 5,
    },
    GnuSyncOperation {
        suffix: StaticCStr::new(c"fetch_and_sub"),
        atomic: 15,
        roles: StaticCStr::new(c"pv"),
        result: b'T' as i8,
        order: 5,
    },
    GnuSyncOperation {
        suffix: StaticCStr::new(c"fetch_and_and"),
        atomic: 16,
        roles: StaticCStr::new(c"pv"),
        result: b'T' as i8,
        order: 5,
    },
    GnuSyncOperation {
        suffix: StaticCStr::new(c"fetch_and_or"),
        atomic: 17,
        roles: StaticCStr::new(c"pv"),
        result: b'T' as i8,
        order: 5,
    },
    GnuSyncOperation {
        suffix: StaticCStr::new(c"fetch_and_xor"),
        atomic: 18,
        roles: StaticCStr::new(c"pv"),
        result: b'T' as i8,
        order: 5,
    },
    GnuSyncOperation {
        suffix: StaticCStr::new(c"fetch_and_nand"),
        atomic: 19,
        roles: StaticCStr::new(c"pv"),
        result: b'T' as i8,
        order: 5,
    },
    GnuSyncOperation {
        suffix: StaticCStr::new(c"add_and_fetch"),
        atomic: 8,
        roles: StaticCStr::new(c"pv"),
        result: b'T' as i8,
        order: 5,
    },
    GnuSyncOperation {
        suffix: StaticCStr::new(c"sub_and_fetch"),
        atomic: 9,
        roles: StaticCStr::new(c"pv"),
        result: b'T' as i8,
        order: 5,
    },
    GnuSyncOperation {
        suffix: StaticCStr::new(c"and_and_fetch"),
        atomic: 10,
        roles: StaticCStr::new(c"pv"),
        result: b'T' as i8,
        order: 5,
    },
    GnuSyncOperation {
        suffix: StaticCStr::new(c"or_and_fetch"),
        atomic: 11,
        roles: StaticCStr::new(c"pv"),
        result: b'T' as i8,
        order: 5,
    },
    GnuSyncOperation {
        suffix: StaticCStr::new(c"xor_and_fetch"),
        atomic: 12,
        roles: StaticCStr::new(c"pv"),
        result: b'T' as i8,
        order: 5,
    },
    GnuSyncOperation {
        suffix: StaticCStr::new(c"nand_and_fetch"),
        atomic: 13,
        roles: StaticCStr::new(c"pv"),
        result: b'T' as i8,
        order: 5,
    },
    GnuSyncOperation {
        suffix: StaticCStr::new(c"bool_compare_and_swap"),
        atomic: kGnuSyncCompareSwap,
        roles: StaticCStr::new(c"pvv"),
        result: b'B' as i8,
        order: 5,
    },
    GnuSyncOperation {
        suffix: StaticCStr::new(c"val_compare_and_swap"),
        atomic: kGnuSyncCompareSwap,
        roles: StaticCStr::new(c"pvv"),
        result: b'T' as i8,
        order: 5,
    },
    GnuSyncOperation {
        suffix: StaticCStr::new(c"lock_test_and_set"),
        atomic: 4,
        roles: StaticCStr::new(c"pv"),
        result: b'T' as i8,
        order: 2,
    },
    GnuSyncOperation {
        suffix: StaticCStr::new(c"lock_release"),
        atomic: 2,
        roles: StaticCStr::new(c"p"),
        result: b'-' as i8,
        order: 3,
    },
    GnuSyncOperation {
        suffix: StaticCStr::new(c"synchronize"),
        atomic: 22,
        roles: StaticCStr::new(c""),
        result: b'-' as i8,
        order: 5,
    },
];

pub const kGnuSyncOperationCount: u32 = kGnuSyncOperations.len() as u32;

pub static kGnuC11Operations: [GnuC11Operation; 15] = [
    GnuC11Operation {
        suffix: StaticCStr::new(c"init"),
        atomic: 2,
        roles: StaticCStr::new(c"pv"),
        result: b'-' as i8,
        implied: 1,
        weak: 0xff,
    },
    GnuC11Operation {
        suffix: StaticCStr::new(c"load"),
        atomic: 0,
        roles: StaticCStr::new(c"po"),
        result: b'T' as i8,
        implied: 0,
        weak: 0xff,
    },
    GnuC11Operation {
        suffix: StaticCStr::new(c"store"),
        atomic: 2,
        roles: StaticCStr::new(c"pvo"),
        result: b'-' as i8,
        implied: 0,
        weak: 0xff,
    },
    GnuC11Operation {
        suffix: StaticCStr::new(c"exchange"),
        atomic: 4,
        roles: StaticCStr::new(c"pvo"),
        result: b'T' as i8,
        implied: 0,
        weak: 0xff,
    },
    GnuC11Operation {
        suffix: StaticCStr::new(c"compare_exchange_strong"),
        atomic: 6,
        roles: StaticCStr::new(c"prvoo"),
        result: b'B' as i8,
        implied: 0,
        weak: 0,
    },
    GnuC11Operation {
        suffix: StaticCStr::new(c"compare_exchange_weak"),
        atomic: 6,
        roles: StaticCStr::new(c"prvoo"),
        result: b'B' as i8,
        implied: 0,
        weak: 1,
    },
    GnuC11Operation {
        suffix: StaticCStr::new(c"fetch_add"),
        atomic: 14,
        roles: StaticCStr::new(c"pvo"),
        result: b'T' as i8,
        implied: 0,
        weak: 0xff,
    },
    GnuC11Operation {
        suffix: StaticCStr::new(c"fetch_sub"),
        atomic: 15,
        roles: StaticCStr::new(c"pvo"),
        result: b'T' as i8,
        implied: 0,
        weak: 0xff,
    },
    GnuC11Operation {
        suffix: StaticCStr::new(c"fetch_and"),
        atomic: 16,
        roles: StaticCStr::new(c"pvo"),
        result: b'T' as i8,
        implied: 0,
        weak: 0xff,
    },
    GnuC11Operation {
        suffix: StaticCStr::new(c"fetch_or"),
        atomic: 17,
        roles: StaticCStr::new(c"pvo"),
        result: b'T' as i8,
        implied: 0,
        weak: 0xff,
    },
    GnuC11Operation {
        suffix: StaticCStr::new(c"fetch_xor"),
        atomic: 18,
        roles: StaticCStr::new(c"pvo"),
        result: b'T' as i8,
        implied: 0,
        weak: 0xff,
    },
    GnuC11Operation {
        suffix: StaticCStr::new(c"fetch_nand"),
        atomic: 19,
        roles: StaticCStr::new(c"pvo"),
        result: b'T' as i8,
        implied: 0,
        weak: 0xff,
    },
    GnuC11Operation {
        suffix: StaticCStr::new(c"thread_fence"),
        atomic: 22,
        roles: StaticCStr::new(c"o"),
        result: b'-' as i8,
        implied: 0,
        weak: 0xff,
    },
    GnuC11Operation {
        suffix: StaticCStr::new(c"signal_fence"),
        atomic: 23,
        roles: StaticCStr::new(c"o"),
        result: b'-' as i8,
        implied: 0,
        weak: 0xff,
    },
    GnuC11Operation {
        suffix: StaticCStr::new(c"is_lock_free"),
        atomic: 25,
        roles: StaticCStr::new(c"s"),
        result: b'L' as i8,
        implied: 0,
        weak: 0xff,
    },
];

pub const kGnuC11OperationCount: u32 = kGnuC11Operations.len() as u32;

// strcmp order between a table entry and a spelling of length bytes.
fn Compare(entry: &CStr, spelling: &[u8], length: u32) -> i32 {
    let entry = entry.to_bytes_with_nul();
    for (i, &byte) in entry.iter().take(length as usize).enumerate() {
        let order = byte as i32 - spelling[i] as i32;
        if order != 0 {
            return order;
        }
        if byte == 0 {
            break;
        }
    }
    if entry[length as usize] == 0 { 0 } else { 1 }
}

/// spelling supplies length readable bytes; no terminator is required.
pub fn IsGnuKeyword(spelling: &[u8], length: u32) -> bool {
    for keyword in &kGnuKeywords {
        let name = keyword.spelling.as_c_str();
        if Compare(name, spelling, length) == 0 {
            return true;
        }
    }
    false
}

/// spelling supplies length readable bytes; no terminator is required.
pub fn ProvidedBuiltinVersion(
    spelling: &[u8],
    length: u32,
    wasm: bool,
    cxx20: bool,
    c_source: bool,
    c23: bool,
) -> u32 {
    static kBuiltinTemplates: &[&CStr] = &[c"__make_integer_seq", c"__type_pack_element"];
    for name in kBuiltinTemplates {
        if Compare(name, spelling, length) == 0 {
            return 1;
        }
    }
    if c_source && Compare(kGnuChooseExpr, spelling, length) == 0 {
        return 1;
    }
    // Lookups never read the initial outputs. Valid dummy values permit Rust
    // output borrows; entry is read only after FindGnuBuiltin succeeds.
    let mut trait_ = GnuTrait(0);
    let mut entry = GnuBuiltinEntry {
        builtin: GnuBuiltin::None,
        variant: 0,
        signature: None,
        floating: 0,
    };
    if FindGnuTrait(spelling, length, &mut trait_) {
        return 1;
    }
    if !FindGnuBuiltin(spelling, length, &mut entry) {
        return 0;
    }
    if (entry.builtin == GnuBuiltin::WasmMemory || entry.builtin == GnuBuiltin::WasmMinMax) && !wasm
    {
        return 0;
    }
    if entry.builtin == GnuBuiltin::FrameAddress && entry.variant == 1 && wasm {
        return 0;
    }
    if !cxx20 && IsCoroutineBuiltin(entry.builtin) {
        return 0;
    }
    if !c_source && IsCOnlyBuiltin(entry.builtin) {
        return 0;
    }
    if !c23 && entry.builtin == GnuBuiltin::C23VaStart {
        return 0;
    }
    if entry.builtin == GnuBuiltin::OperatorNew || entry.builtin == GnuBuiltin::OperatorDelete {
        201802
    } else {
        1
    }
}

pub fn IsGnuBuiltinCandidate(spelling: &[u8], length: u32) -> bool {
    if length < 7 || spelling[0] != b'_' {
        return false;
    }
    spelling[1] == b'_'
        || (length == 10
            && &spelling[..4] == b"_mm_"
            && (&spelling[4..10] == b"getcsr" || &spelling[4..10] == b"setcsr"))
}

/// spelling supplies length readable bytes; entry is written only on success.
pub fn FindGnuBuiltin(spelling: &[u8], length: u32, entry: &mut GnuBuiltinEntry) -> bool {
    if !IsGnuBuiltinCandidate(spelling, length) {
        return false;
    }
    let has_prefix = |prefix: &[u8], size: u32| {
        length > size && spelling[..size as usize] == prefix[..size as usize]
    };
    if has_prefix(b"__c11_atomic_", 13) {
        for i in 0..kGnuC11OperationCount {
            let suffix = kGnuC11Operations[i as usize].suffix.as_c_str();
            if Compare(suffix, &spelling[13..], length - 13) == 0 {
                *entry = GnuBuiltinEntry {
                    builtin: GnuBuiltin::C11Atomic,
                    variant: i as u8,
                    signature: None,
                    floating: 0,
                };
                return true;
            }
        }
        return false;
    }
    if has_prefix(b"__atomic_", 9) || has_prefix(b"__sync_", 7) {
        let atomic = spelling[2] == b'a';
        let size = if atomic { 9 } else { 7 };
        let count = if atomic {
            kGnuAtomicOperationCount
        } else {
            kGnuSyncOperationCount
        };
        for i in 0..count {
            let suffix = if atomic {
                kGnuAtomicOperations[i as usize].suffix
            } else {
                kGnuSyncOperations[i as usize].suffix
            };
            let suffix = suffix.as_c_str();
            if Compare(suffix, &spelling[size as usize..], length - size) == 0 {
                *entry = GnuBuiltinEntry {
                    builtin: if atomic {
                        GnuBuiltin::Atomic
                    } else {
                        GnuBuiltin::Sync
                    },
                    variant: i as u8,
                    signature: None,
                    floating: 0,
                };
                return true;
            }
        }
        return false;
    }
    let end = kGnuBuiltins.len();
    // The pinned libstdc++ __lower_bound loop, with indices for pointers.
    let mut found = 0usize;
    let mut len = end;
    while len > 0 {
        let half = len >> 1;
        let middle = found + half;
        if Compare(kGnuBuiltins[middle].0, spelling, length) < 0 {
            found = middle + 1;
            len -= half + 1;
        } else {
            len = half;
        }
    }
    if found != end && Compare(kGnuBuiltins[found].0, spelling, length) == 0 {
        *entry = kGnuBuiltins[found].1;
        return true;
    }
    // Exact name first: modf, erf and logb are functions themselves.
    if !has_prefix(b"__builtin_", 10) {
        return false;
    }
    let name = &spelling[10..];
    let size = length - 10;
    let mut trim = 0u32;
    while trim < 2 && trim < size {
        let suffix = if trim == 0 {
            b'd'
        } else if name[(size - 1) as usize] == b'f' {
            b'f'
        } else if name[(size - 1) as usize] == b'l' {
            b'e'
        } else {
            0
        };
        if suffix == 0 {
            break;
        }
        for function in kLibmFunctions {
            if Compare(function.0, name, size - trim) == 0 {
                *entry = GnuBuiltinEntry {
                    builtin: if Compare(function.0, b"fabs", 4) == 0 {
                        GnuBuiltin::FloatAbs
                    } else {
                        GnuBuiltin::Library
                    },
                    variant: 0,
                    signature: Some(StaticCStr::new(function.1)),
                    floating: suffix as i8,
                };
                return true;
            }
        }
        trim += 1;
    }
    false
}

/// spelling supplies length readable bytes; trait_ is written only on success.
pub fn FindGnuTrait(spelling: &[u8], length: u32, trait_: &mut GnuTrait) -> bool {
    if length < 6 || spelling[0] != b'_' || spelling[1] != b'_' {
        return false;
    }
    for i in 0..kSpelledTraits {
        if Compare(kTraitNames[i as usize], spelling, length) == 0 {
            *trait_ = GnuTrait(i as u8);
            return true;
        }
    }
    false
}

pub fn GnuTraitArity(trait_: GnuTrait) -> u32 {
    if trait_ >= GnuTrait::IsConstructible && trait_ <= GnuTrait::IsNothrowInvocable {
        return 0;
    }
    if trait_ >= GnuTrait::IsSame && trait_ <= GnuTrait::ReferenceConvertsFromTemporary {
        return 2;
    }
    1
}

/// trait_ must name a declared enumerator, as required by the source array access.
pub fn GnuTraitName(trait_: GnuTrait) -> &'static CStr {
    if trait_ == GnuTrait::RealPart || trait_ == GnuTrait::ImagPart {
        return if trait_ == GnuTrait::RealPart {
            c"__real__"
        } else {
            c"__imag__"
        };
    }
    if trait_ == GnuTrait::Declval || trait_ == GnuTrait::DeclvalPrvalue {
        return c"__declval";
    }
    if trait_ == GnuTrait::OffsetofBase {
        return c"__builtin_offsetof";
    }
    if trait_ == GnuTrait::TypeofOperand {
        return c"__typeof__";
    }
    if trait_ == GnuTrait::TypeofUnqualOperand {
        return c"typeof_unqual";
    }
    kTraitNames[trait_.0 as usize]
}
