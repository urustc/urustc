//! Itanium vocabulary and fact-file words; declarations and table entries retain
//! source order. Fixed-underlying enums use transparent integers so unnamed
//! values, masks and explicit narrowing casts remain valid. Immutable C strings
//! retain static storage; byte inputs keep the source's explicit length and need
//! backing bytes only for reads reached by the original short-circuit branches.
//! FactVocabulary binds the C++ template's cast and overloaded spelling; each
//! macro expansion keeps its original independent lookup function.

use std::ffi::CStr;

pub trait FactVocabulary: Copy {
    fn from_index(index: u32) -> Self;
    fn spelling(self) -> &'static CStr;
}

pub mod detail {
    use super::*;

    pub fn same_word(word: &CStr, text: &[u8], length: usize) -> bool {
        word.to_bytes().len() == length && word.to_bytes() == &text[..length]
    }

    pub fn find_word<E: FactVocabulary>(
        text: &[u8],
        length: usize,
        first: u32,
        count: u32,
        value: &mut E,
    ) -> bool {
        let mut i = first;
        while i < count {
            let word = E::from_index(i).spelling();
            if word.to_bytes_with_nul()[0] != 0 && same_word(word, text, length) {
                *value = E::from_index(i);
                return true;
            }
            i += 1;
        }
        false
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AbiBuiltinTypeKind(pub u8);

pub const ABI_BUILTIN_TYPE_NONE: AbiBuiltinTypeKind = AbiBuiltinTypeKind(0);

pub const ABI_BUILTIN_TYPE_VOID: AbiBuiltinTypeKind = AbiBuiltinTypeKind(1);

pub const ABI_BUILTIN_TYPE_BOOL: AbiBuiltinTypeKind = AbiBuiltinTypeKind(2);

pub const ABI_BUILTIN_TYPE_CHAR: AbiBuiltinTypeKind = AbiBuiltinTypeKind(3);

pub const ABI_BUILTIN_TYPE_SIGNED_CHAR: AbiBuiltinTypeKind = AbiBuiltinTypeKind(4);

pub const ABI_BUILTIN_TYPE_UNSIGNED_CHAR: AbiBuiltinTypeKind = AbiBuiltinTypeKind(5);

pub const ABI_BUILTIN_TYPE_WCHAR: AbiBuiltinTypeKind = AbiBuiltinTypeKind(6);

pub const ABI_BUILTIN_TYPE_CHAR16: AbiBuiltinTypeKind = AbiBuiltinTypeKind(7);

pub const ABI_BUILTIN_TYPE_CHAR32: AbiBuiltinTypeKind = AbiBuiltinTypeKind(8);

pub const ABI_BUILTIN_TYPE_SHORT: AbiBuiltinTypeKind = AbiBuiltinTypeKind(9);

pub const ABI_BUILTIN_TYPE_UNSIGNED_SHORT: AbiBuiltinTypeKind = AbiBuiltinTypeKind(10);

pub const ABI_BUILTIN_TYPE_INT: AbiBuiltinTypeKind = AbiBuiltinTypeKind(11);

pub const ABI_BUILTIN_TYPE_UNSIGNED_INT: AbiBuiltinTypeKind = AbiBuiltinTypeKind(12);

pub const ABI_BUILTIN_TYPE_LONG: AbiBuiltinTypeKind = AbiBuiltinTypeKind(13);

pub const ABI_BUILTIN_TYPE_UNSIGNED_LONG: AbiBuiltinTypeKind = AbiBuiltinTypeKind(14);

pub const ABI_BUILTIN_TYPE_LONG_LONG: AbiBuiltinTypeKind = AbiBuiltinTypeKind(15);

pub const ABI_BUILTIN_TYPE_UNSIGNED_LONG_LONG: AbiBuiltinTypeKind = AbiBuiltinTypeKind(16);

pub const ABI_BUILTIN_TYPE_INT128: AbiBuiltinTypeKind = AbiBuiltinTypeKind(17);

pub const ABI_BUILTIN_TYPE_UINT128: AbiBuiltinTypeKind = AbiBuiltinTypeKind(18);

pub const ABI_BUILTIN_TYPE_FLOAT: AbiBuiltinTypeKind = AbiBuiltinTypeKind(19);

pub const ABI_BUILTIN_TYPE_DOUBLE: AbiBuiltinTypeKind = AbiBuiltinTypeKind(20);

pub const ABI_BUILTIN_TYPE_LONG_DOUBLE: AbiBuiltinTypeKind = AbiBuiltinTypeKind(21);

pub const ABI_BUILTIN_TYPE_FLOAT16: AbiBuiltinTypeKind = AbiBuiltinTypeKind(22);

pub const ABI_BUILTIN_TYPE_FLOAT32: AbiBuiltinTypeKind = AbiBuiltinTypeKind(23);

pub const ABI_BUILTIN_TYPE_FLOAT32X: AbiBuiltinTypeKind = AbiBuiltinTypeKind(24);

pub const ABI_BUILTIN_TYPE_FLOAT64: AbiBuiltinTypeKind = AbiBuiltinTypeKind(25);

pub const ABI_BUILTIN_TYPE_FLOAT64X: AbiBuiltinTypeKind = AbiBuiltinTypeKind(26);

pub const ABI_BUILTIN_TYPE_STDFLOAT128: AbiBuiltinTypeKind = AbiBuiltinTypeKind(27);

pub const ABI_BUILTIN_TYPE_FLOAT128: AbiBuiltinTypeKind = AbiBuiltinTypeKind(28);

pub const ABI_BUILTIN_TYPE_COMPLEX_FLOAT: AbiBuiltinTypeKind = AbiBuiltinTypeKind(29);

pub const ABI_BUILTIN_TYPE_COMPLEX_DOUBLE: AbiBuiltinTypeKind = AbiBuiltinTypeKind(30);

pub const ABI_BUILTIN_TYPE_COMPLEX_LONG_DOUBLE: AbiBuiltinTypeKind = AbiBuiltinTypeKind(31);

pub const ABI_BUILTIN_TYPE_NULLPTR: AbiBuiltinTypeKind = AbiBuiltinTypeKind(32);

pub const ABI_BUILTIN_TYPE_BFLOAT16: AbiBuiltinTypeKind = AbiBuiltinTypeKind(33);

pub const ABI_BUILTIN_TYPE_HALF: AbiBuiltinTypeKind = AbiBuiltinTypeKind(34);

pub const ABI_BUILTIN_TYPE_CHAR8: AbiBuiltinTypeKind = AbiBuiltinTypeKind(35);
pub const ABI_BUILTIN_TYPE_AUTO: AbiBuiltinTypeKind = AbiBuiltinTypeKind(36);
pub const ABI_BUILTIN_TYPE_DECLTYPE_AUTO: AbiBuiltinTypeKind = AbiBuiltinTypeKind(37);
pub const ABI_BUILTIN_TYPE_COUNT: AbiBuiltinTypeKind = AbiBuiltinTypeKind(38);

pub struct AbiBuiltinTypeEntry {
    pub word: &'static CStr,
    pub code: &'static CStr,
    pub integral_bits: u32,
    pub is_unsigned: bool,
}

pub fn abi_builtin_type_entry(kind: AbiBuiltinTypeKind) -> &'static AbiBuiltinTypeEntry {
    static kBuiltins: [AbiBuiltinTypeEntry; ABI_BUILTIN_TYPE_COUNT.0 as usize] = [
        AbiBuiltinTypeEntry {
            word: c"",
            code: c"",
            integral_bits: 0,
            is_unsigned: false,
        },
        AbiBuiltinTypeEntry {
            word: c"void",
            code: c"v",
            integral_bits: 0,
            is_unsigned: false,
        },
        AbiBuiltinTypeEntry {
            word: c"bool",
            code: c"b",
            integral_bits: 1,
            is_unsigned: true,
        },
        AbiBuiltinTypeEntry {
            word: c"char",
            code: c"c",
            integral_bits: 8,
            is_unsigned: false,
        },
        AbiBuiltinTypeEntry {
            word: c"schar",
            code: c"a",
            integral_bits: 8,
            is_unsigned: false,
        },
        AbiBuiltinTypeEntry {
            word: c"uchar",
            code: c"h",
            integral_bits: 8,
            is_unsigned: true,
        },
        AbiBuiltinTypeEntry {
            word: c"wchar",
            code: c"w",
            integral_bits: 32,
            is_unsigned: false,
        },
        AbiBuiltinTypeEntry {
            word: c"char16",
            code: c"Ds",
            integral_bits: 16,
            is_unsigned: true,
        },
        AbiBuiltinTypeEntry {
            word: c"char32",
            code: c"Di",
            integral_bits: 32,
            is_unsigned: true,
        },
        AbiBuiltinTypeEntry {
            word: c"short",
            code: c"s",
            integral_bits: 16,
            is_unsigned: false,
        },
        AbiBuiltinTypeEntry {
            word: c"ushort",
            code: c"t",
            integral_bits: 16,
            is_unsigned: true,
        },
        AbiBuiltinTypeEntry {
            word: c"int",
            code: c"i",
            integral_bits: 32,
            is_unsigned: false,
        },
        AbiBuiltinTypeEntry {
            word: c"uint",
            code: c"j",
            integral_bits: 32,
            is_unsigned: true,
        },
        AbiBuiltinTypeEntry {
            word: c"long",
            code: c"l",
            integral_bits: 64,
            is_unsigned: false,
        },
        AbiBuiltinTypeEntry {
            word: c"ulong",
            code: c"m",
            integral_bits: 64,
            is_unsigned: true,
        },
        AbiBuiltinTypeEntry {
            word: c"longlong",
            code: c"x",
            integral_bits: 64,
            is_unsigned: false,
        },
        AbiBuiltinTypeEntry {
            word: c"ulonglong",
            code: c"y",
            integral_bits: 64,
            is_unsigned: true,
        },
        AbiBuiltinTypeEntry {
            word: c"int128",
            code: c"n",
            integral_bits: 0,
            is_unsigned: false,
        },
        AbiBuiltinTypeEntry {
            word: c"uint128",
            code: c"o",
            integral_bits: 0,
            is_unsigned: true,
        },
        AbiBuiltinTypeEntry {
            word: c"float",
            code: c"f",
            integral_bits: 0,
            is_unsigned: false,
        },
        AbiBuiltinTypeEntry {
            word: c"double",
            code: c"d",
            integral_bits: 0,
            is_unsigned: false,
        },
        AbiBuiltinTypeEntry {
            word: c"longdouble",
            code: c"e",
            integral_bits: 0,
            is_unsigned: false,
        },
        AbiBuiltinTypeEntry {
            word: c"float16",
            code: c"DF16_",
            integral_bits: 0,
            is_unsigned: false,
        },
        AbiBuiltinTypeEntry {
            word: c"float32",
            code: c"DF32_",
            integral_bits: 0,
            is_unsigned: false,
        },
        AbiBuiltinTypeEntry {
            word: c"float32x",
            code: c"DF32x",
            integral_bits: 0,
            is_unsigned: false,
        },
        AbiBuiltinTypeEntry {
            word: c"float64",
            code: c"DF64_",
            integral_bits: 0,
            is_unsigned: false,
        },
        AbiBuiltinTypeEntry {
            word: c"float64x",
            code: c"DF64x",
            integral_bits: 0,
            is_unsigned: false,
        },
        AbiBuiltinTypeEntry {
            word: c"stdfloat128",
            code: c"DF128_",
            integral_bits: 0,
            is_unsigned: false,
        },
        AbiBuiltinTypeEntry {
            word: c"float128",
            code: c"g",
            integral_bits: 0,
            is_unsigned: false,
        },
        AbiBuiltinTypeEntry {
            word: c"complex-float",
            code: c"Cf",
            integral_bits: 0,
            is_unsigned: false,
        },
        AbiBuiltinTypeEntry {
            word: c"complex-double",
            code: c"Cd",
            integral_bits: 0,
            is_unsigned: false,
        },
        AbiBuiltinTypeEntry {
            word: c"complex-longdouble",
            code: c"Ce",
            integral_bits: 0,
            is_unsigned: false,
        },
        AbiBuiltinTypeEntry {
            word: c"nullptr",
            code: c"Dn",
            integral_bits: 0,
            is_unsigned: false,
        },
        AbiBuiltinTypeEntry {
            word: c"bfloat16",
            code: c"DF16b",
            integral_bits: 0,
            is_unsigned: false,
        },
        AbiBuiltinTypeEntry {
            word: c"half",
            code: c"Dh",
            integral_bits: 0,
            is_unsigned: false,
        },
        AbiBuiltinTypeEntry {
            word: c"char8",
            code: c"Du",
            integral_bits: 8,
            is_unsigned: true,
        },
        AbiBuiltinTypeEntry {
            word: c"auto",
            code: c"Da",
            integral_bits: 0,
            is_unsigned: false,
        },
        AbiBuiltinTypeEntry {
            word: c"decltype-auto",
            code: c"Dc",
            integral_bits: 0,
            is_unsigned: false,
        },
    ];
    &kBuiltins[kind.0 as usize]
}

pub fn abi_builtin_type_word(kind: AbiBuiltinTypeKind) -> &'static CStr {
    abi_builtin_type_entry(kind).word
}

pub fn abi_builtin_type_code(kind: AbiBuiltinTypeKind) -> &'static CStr {
    abi_builtin_type_entry(kind).code
}

pub fn abi_builtin_type_is_unsigned(kind: AbiBuiltinTypeKind) -> bool {
    abi_builtin_type_entry(kind).is_unsigned
}

pub fn abi_builtin_type_integral_bits(kind: AbiBuiltinTypeKind) -> u32 {
    abi_builtin_type_entry(kind).integral_bits
}

pub fn abi_builtin_type_kind(word: &[u8], length: usize) -> AbiBuiltinTypeKind {
    let mut kind = ABI_BUILTIN_TYPE_VOID.0 as u32;
    while kind < ABI_BUILTIN_TYPE_COUNT.0 as u32 {
        if detail::same_word(
            abi_builtin_type_entry(AbiBuiltinTypeKind(kind as u8)).word,
            word,
            length,
        ) {
            return AbiBuiltinTypeKind(kind as u8);
        }
        kind += 1;
    }
    ABI_BUILTIN_TYPE_NONE
}

pub fn abi_builtin_type_is_substitutable(kind: AbiBuiltinTypeKind) -> bool {
    kind >= ABI_BUILTIN_TYPE_COMPLEX_FLOAT && kind <= ABI_BUILTIN_TYPE_COMPLEX_LONG_DOUBLE
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AbiStandardSubstitutionKind(pub u8);

pub const ABI_STANDARD_SUBSTITUTION_NONE: AbiStandardSubstitutionKind =
    AbiStandardSubstitutionKind(0);

pub const ABI_STANDARD_SUBSTITUTION_ALLOCATOR: AbiStandardSubstitutionKind =
    AbiStandardSubstitutionKind(1);

pub const ABI_STANDARD_SUBSTITUTION_BASIC_STRING: AbiStandardSubstitutionKind =
    AbiStandardSubstitutionKind(2);

pub const ABI_STANDARD_SUBSTITUTION_STRING: AbiStandardSubstitutionKind =
    AbiStandardSubstitutionKind(3);

pub const ABI_STANDARD_SUBSTITUTION_ISTREAM: AbiStandardSubstitutionKind =
    AbiStandardSubstitutionKind(4);

pub const ABI_STANDARD_SUBSTITUTION_OSTREAM: AbiStandardSubstitutionKind =
    AbiStandardSubstitutionKind(5);

pub const ABI_STANDARD_SUBSTITUTION_IOSTREAM: AbiStandardSubstitutionKind =
    AbiStandardSubstitutionKind(6);

pub const ABI_STANDARD_SUBSTITUTION_COUNT: AbiStandardSubstitutionKind =
    AbiStandardSubstitutionKind(7);

pub fn abi_standard_substitution_code(kind: AbiStandardSubstitutionKind) -> &'static CStr {
    static kCodes: [&CStr; ABI_STANDARD_SUBSTITUTION_COUNT.0 as usize] =
        [c"", c"Sa", c"Sb", c"Ss", c"Si", c"So", c"Sd"];
    kCodes[kind.0 as usize]
}

pub fn abi_standard_substitution_kind(word: &[u8], length: usize) -> AbiStandardSubstitutionKind {
    let mut kind = ABI_STANDARD_SUBSTITUTION_ALLOCATOR.0 as u32;
    while kind < ABI_STANDARD_SUBSTITUTION_COUNT.0 as u32 {
        if detail::same_word(
            abi_standard_substitution_code(AbiStandardSubstitutionKind(kind as u8)),
            word,
            length,
        ) {
            return AbiStandardSubstitutionKind(kind as u8);
        }
        kind += 1;
    }
    ABI_STANDARD_SUBSTITUTION_NONE
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AbiTerminalKind(pub u8);

pub const ABI_TERMINAL_NONE: AbiTerminalKind = AbiTerminalKind(0);

pub const ABI_TERMINAL_CONSTRUCTOR_COMPLETE: AbiTerminalKind = AbiTerminalKind(1);

pub const ABI_TERMINAL_CONSTRUCTOR_BASE: AbiTerminalKind = AbiTerminalKind(2);

pub const ABI_TERMINAL_DESTRUCTOR_DELETING: AbiTerminalKind = AbiTerminalKind(3);

pub const ABI_TERMINAL_DESTRUCTOR_COMPLETE: AbiTerminalKind = AbiTerminalKind(4);

pub const ABI_TERMINAL_DESTRUCTOR_BASE: AbiTerminalKind = AbiTerminalKind(5);

pub const ABI_TERMINAL_PLUS: AbiTerminalKind = AbiTerminalKind(6);

pub const ABI_TERMINAL_MINUS: AbiTerminalKind = AbiTerminalKind(7);

pub const ABI_TERMINAL_UNARY_PLUS: AbiTerminalKind = AbiTerminalKind(8);

pub const ABI_TERMINAL_BINARY_PLUS: AbiTerminalKind = AbiTerminalKind(9);

pub const ABI_TERMINAL_UNARY_MINUS: AbiTerminalKind = AbiTerminalKind(10);

pub const ABI_TERMINAL_BINARY_MINUS: AbiTerminalKind = AbiTerminalKind(11);

pub const ABI_TERMINAL_ADDRESS_OF: AbiTerminalKind = AbiTerminalKind(12);

pub const ABI_TERMINAL_DEREFERENCE: AbiTerminalKind = AbiTerminalKind(13);

pub const ABI_TERMINAL_NEW: AbiTerminalKind = AbiTerminalKind(14);

pub const ABI_TERMINAL_NEW_ARRAY: AbiTerminalKind = AbiTerminalKind(15);

pub const ABI_TERMINAL_DELETE: AbiTerminalKind = AbiTerminalKind(16);

pub const ABI_TERMINAL_DELETE_ARRAY: AbiTerminalKind = AbiTerminalKind(17);

pub const ABI_TERMINAL_MULTIPLY: AbiTerminalKind = AbiTerminalKind(18);

pub const ABI_TERMINAL_DIVIDE: AbiTerminalKind = AbiTerminalKind(19);

pub const ABI_TERMINAL_REMAINDER: AbiTerminalKind = AbiTerminalKind(20);

pub const ABI_TERMINAL_BIT_AND: AbiTerminalKind = AbiTerminalKind(21);

pub const ABI_TERMINAL_BIT_OR: AbiTerminalKind = AbiTerminalKind(22);

pub const ABI_TERMINAL_BIT_XOR: AbiTerminalKind = AbiTerminalKind(23);

pub const ABI_TERMINAL_COMPLEMENT: AbiTerminalKind = AbiTerminalKind(24);

pub const ABI_TERMINAL_ASSIGN: AbiTerminalKind = AbiTerminalKind(25);

pub const ABI_TERMINAL_PLUS_ASSIGN: AbiTerminalKind = AbiTerminalKind(26);

pub const ABI_TERMINAL_MINUS_ASSIGN: AbiTerminalKind = AbiTerminalKind(27);

pub const ABI_TERMINAL_MULTIPLY_ASSIGN: AbiTerminalKind = AbiTerminalKind(28);

pub const ABI_TERMINAL_DIVIDE_ASSIGN: AbiTerminalKind = AbiTerminalKind(29);

pub const ABI_TERMINAL_REMAINDER_ASSIGN: AbiTerminalKind = AbiTerminalKind(30);

pub const ABI_TERMINAL_AND_ASSIGN: AbiTerminalKind = AbiTerminalKind(31);

pub const ABI_TERMINAL_OR_ASSIGN: AbiTerminalKind = AbiTerminalKind(32);

pub const ABI_TERMINAL_XOR_ASSIGN: AbiTerminalKind = AbiTerminalKind(33);

pub const ABI_TERMINAL_LEFT_SHIFT: AbiTerminalKind = AbiTerminalKind(34);

pub const ABI_TERMINAL_RIGHT_SHIFT: AbiTerminalKind = AbiTerminalKind(35);

pub const ABI_TERMINAL_LEFT_SHIFT_ASSIGN: AbiTerminalKind = AbiTerminalKind(36);

pub const ABI_TERMINAL_RIGHT_SHIFT_ASSIGN: AbiTerminalKind = AbiTerminalKind(37);

pub const ABI_TERMINAL_EQUAL: AbiTerminalKind = AbiTerminalKind(38);

pub const ABI_TERMINAL_NOT_EQUAL: AbiTerminalKind = AbiTerminalKind(39);

pub const ABI_TERMINAL_LESS: AbiTerminalKind = AbiTerminalKind(40);

pub const ABI_TERMINAL_GREATER: AbiTerminalKind = AbiTerminalKind(41);

pub const ABI_TERMINAL_LESS_EQUAL: AbiTerminalKind = AbiTerminalKind(42);

pub const ABI_TERMINAL_GREATER_EQUAL: AbiTerminalKind = AbiTerminalKind(43);

pub const ABI_TERMINAL_LOGICAL_NOT: AbiTerminalKind = AbiTerminalKind(44);

pub const ABI_TERMINAL_LOGICAL_AND: AbiTerminalKind = AbiTerminalKind(45);

pub const ABI_TERMINAL_LOGICAL_OR: AbiTerminalKind = AbiTerminalKind(46);

pub const ABI_TERMINAL_INCREMENT: AbiTerminalKind = AbiTerminalKind(47);

pub const ABI_TERMINAL_DECREMENT: AbiTerminalKind = AbiTerminalKind(48);

pub const ABI_TERMINAL_COMMA: AbiTerminalKind = AbiTerminalKind(49);

pub const ABI_TERMINAL_MEMBER_POINTER: AbiTerminalKind = AbiTerminalKind(50);

pub const ABI_TERMINAL_ARROW: AbiTerminalKind = AbiTerminalKind(51);

pub const ABI_TERMINAL_CALL: AbiTerminalKind = AbiTerminalKind(52);

pub const ABI_TERMINAL_INDEX: AbiTerminalKind = AbiTerminalKind(53);

pub const ABI_TERMINAL_THREE_WAY: AbiTerminalKind = AbiTerminalKind(54);
pub const ABI_TERMINAL_CO_AWAIT: AbiTerminalKind = AbiTerminalKind(55);
pub const ABI_TERMINAL_COUNT: AbiTerminalKind = AbiTerminalKind(56);

pub struct AbiTerminalEntry {
    pub word: &'static CStr,
    pub code: &'static CStr,
}

pub fn abi_terminal_entry(kind: AbiTerminalKind) -> &'static AbiTerminalEntry {
    static kTerminals: [AbiTerminalEntry; ABI_TERMINAL_COUNT.0 as usize] = [
        AbiTerminalEntry {
            word: c"",
            code: c"",
        },
        AbiTerminalEntry {
            word: c"constructor-complete",
            code: c"C1",
        },
        AbiTerminalEntry {
            word: c"constructor-base",
            code: c"C2",
        },
        AbiTerminalEntry {
            word: c"destructor-deleting",
            code: c"D0",
        },
        AbiTerminalEntry {
            word: c"destructor-complete",
            code: c"D1",
        },
        AbiTerminalEntry {
            word: c"destructor-base",
            code: c"D2",
        },
        AbiTerminalEntry {
            word: c"plus",
            code: c"",
        },
        AbiTerminalEntry {
            word: c"minus",
            code: c"",
        },
        AbiTerminalEntry {
            word: c"unary-plus",
            code: c"ps",
        },
        AbiTerminalEntry {
            word: c"binary-plus",
            code: c"pl",
        },
        AbiTerminalEntry {
            word: c"unary-minus",
            code: c"ng",
        },
        AbiTerminalEntry {
            word: c"binary-minus",
            code: c"mi",
        },
        AbiTerminalEntry {
            word: c"address-of",
            code: c"ad",
        },
        AbiTerminalEntry {
            word: c"deref",
            code: c"de",
        },
        AbiTerminalEntry {
            word: c"new",
            code: c"nw",
        },
        AbiTerminalEntry {
            word: c"new-array",
            code: c"na",
        },
        AbiTerminalEntry {
            word: c"delete",
            code: c"dl",
        },
        AbiTerminalEntry {
            word: c"delete-array",
            code: c"da",
        },
        AbiTerminalEntry {
            word: c"multiply",
            code: c"ml",
        },
        AbiTerminalEntry {
            word: c"divide",
            code: c"dv",
        },
        AbiTerminalEntry {
            word: c"remainder",
            code: c"rm",
        },
        AbiTerminalEntry {
            word: c"bit-and",
            code: c"an",
        },
        AbiTerminalEntry {
            word: c"bit-or",
            code: c"or",
        },
        AbiTerminalEntry {
            word: c"bit-xor",
            code: c"eo",
        },
        AbiTerminalEntry {
            word: c"complement",
            code: c"co",
        },
        AbiTerminalEntry {
            word: c"assign",
            code: c"aS",
        },
        AbiTerminalEntry {
            word: c"plus-assign",
            code: c"pL",
        },
        AbiTerminalEntry {
            word: c"minus-assign",
            code: c"mI",
        },
        AbiTerminalEntry {
            word: c"multiply-assign",
            code: c"mL",
        },
        AbiTerminalEntry {
            word: c"divide-assign",
            code: c"dV",
        },
        AbiTerminalEntry {
            word: c"remainder-assign",
            code: c"rM",
        },
        AbiTerminalEntry {
            word: c"and-assign",
            code: c"aN",
        },
        AbiTerminalEntry {
            word: c"or-assign",
            code: c"oR",
        },
        AbiTerminalEntry {
            word: c"xor-assign",
            code: c"eO",
        },
        AbiTerminalEntry {
            word: c"left-shift",
            code: c"ls",
        },
        AbiTerminalEntry {
            word: c"right-shift",
            code: c"rs",
        },
        AbiTerminalEntry {
            word: c"left-shift-assign",
            code: c"lS",
        },
        AbiTerminalEntry {
            word: c"right-shift-assign",
            code: c"rS",
        },
        AbiTerminalEntry {
            word: c"equal",
            code: c"eq",
        },
        AbiTerminalEntry {
            word: c"not-equal",
            code: c"ne",
        },
        AbiTerminalEntry {
            word: c"less",
            code: c"lt",
        },
        AbiTerminalEntry {
            word: c"greater",
            code: c"gt",
        },
        AbiTerminalEntry {
            word: c"less-equal",
            code: c"le",
        },
        AbiTerminalEntry {
            word: c"greater-equal",
            code: c"ge",
        },
        AbiTerminalEntry {
            word: c"logical-not",
            code: c"nt",
        },
        AbiTerminalEntry {
            word: c"logical-and",
            code: c"aa",
        },
        AbiTerminalEntry {
            word: c"logical-or",
            code: c"oo",
        },
        AbiTerminalEntry {
            word: c"increment",
            code: c"pp",
        },
        AbiTerminalEntry {
            word: c"decrement",
            code: c"mm",
        },
        AbiTerminalEntry {
            word: c"comma",
            code: c"cm",
        },
        AbiTerminalEntry {
            word: c"member-pointer",
            code: c"pm",
        },
        AbiTerminalEntry {
            word: c"arrow",
            code: c"pt",
        },
        AbiTerminalEntry {
            word: c"call",
            code: c"cl",
        },
        AbiTerminalEntry {
            word: c"index",
            code: c"ix",
        },
        AbiTerminalEntry {
            word: c"three-way",
            code: c"ss",
        },
        AbiTerminalEntry {
            word: c"co-await",
            code: c"aw",
        },
    ];
    &kTerminals[kind.0 as usize]
}

pub fn abi_terminal_word(kind: AbiTerminalKind) -> &'static CStr {
    abi_terminal_entry(kind).word
}

pub fn abi_terminal_code(kind: AbiTerminalKind) -> &'static CStr {
    abi_terminal_entry(kind).code
}

pub fn abi_find_terminal_kind(word: &[u8], length: usize, kind: &mut AbiTerminalKind) -> bool {
    if detail::same_word(c"operator-call", word, length) {
        *kind = ABI_TERMINAL_CALL;
        return true;
    }
    let mut candidate = ABI_TERMINAL_CONSTRUCTOR_COMPLETE.0 as u32;
    while candidate < ABI_TERMINAL_COUNT.0 as u32 {
        if detail::same_word(
            abi_terminal_entry(AbiTerminalKind(candidate as u8)).word,
            word,
            length,
        ) {
            *kind = AbiTerminalKind(candidate as u8);
            return true;
        }
        candidate += 1;
    }
    false
}

pub fn abi_terminal_is_constructor_or_destructor(kind: AbiTerminalKind) -> bool {
    kind >= ABI_TERMINAL_CONSTRUCTOR_COMPLETE && kind <= ABI_TERMINAL_DESTRUCTOR_BASE
}

pub fn abi_terminal_for_operands(kind: AbiTerminalKind, operand_count: usize) -> AbiTerminalKind {
    if kind == ABI_TERMINAL_PLUS {
        return if operand_count == 1 {
            ABI_TERMINAL_UNARY_PLUS
        } else {
            ABI_TERMINAL_BINARY_PLUS
        };
    }
    if kind == ABI_TERMINAL_MINUS {
        return if operand_count == 1 {
            ABI_TERMINAL_UNARY_MINUS
        } else {
            ABI_TERMINAL_BINARY_MINUS
        };
    }
    if kind == ABI_TERMINAL_MULTIPLY && operand_count == 1 {
        return ABI_TERMINAL_DEREFERENCE;
    }
    if kind == ABI_TERMINAL_BIT_AND && operand_count == 1 {
        return ABI_TERMINAL_ADDRESS_OF;
    }
    kind
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AbiExpressionShape(pub u8);

pub const ABI_EXPRESSION_SHAPE_UNARY: AbiExpressionShape = AbiExpressionShape(1);

pub const ABI_EXPRESSION_SHAPE_BINARY: AbiExpressionShape = AbiExpressionShape(2);

pub const ABI_EXPRESSION_SHAPE_TERNARY: AbiExpressionShape = AbiExpressionShape(4);

pub const ABI_EXPRESSION_SHAPE_CAST: AbiExpressionShape = AbiExpressionShape(8);

pub const ABI_EXPRESSION_SHAPE_MEMBER_ACCESS: AbiExpressionShape = AbiExpressionShape(16);

pub fn abi_pack_operation_code(first: i8, second: i8) -> u16 {
    ((first as u8 as u16) << 8) | second as u8 as u16
}

pub struct AbiOperationEntry {
    pub code: [u8; 3],
    pub shapes: u8,
}

static ABI_OPERATIONS: &[AbiOperationEntry] = &[
    AbiOperationEntry {
        code: *b"ps\0",
        shapes: ABI_EXPRESSION_SHAPE_UNARY.0,
    },
    AbiOperationEntry {
        code: *b"ng\0",
        shapes: ABI_EXPRESSION_SHAPE_UNARY.0,
    },
    AbiOperationEntry {
        code: *b"ad\0",
        shapes: ABI_EXPRESSION_SHAPE_UNARY.0,
    },
    AbiOperationEntry {
        code: *b"de\0",
        shapes: ABI_EXPRESSION_SHAPE_UNARY.0,
    },
    AbiOperationEntry {
        code: *b"co\0",
        shapes: ABI_EXPRESSION_SHAPE_UNARY.0,
    },
    AbiOperationEntry {
        code: *b"nt\0",
        shapes: ABI_EXPRESSION_SHAPE_UNARY.0,
    },
    AbiOperationEntry {
        code: *b"pp\0",
        shapes: ABI_EXPRESSION_SHAPE_UNARY.0,
    },
    AbiOperationEntry {
        code: *b"mm\0",
        shapes: ABI_EXPRESSION_SHAPE_UNARY.0,
    },
    AbiOperationEntry {
        code: *b"sz\0",
        shapes: ABI_EXPRESSION_SHAPE_UNARY.0,
    },
    AbiOperationEntry {
        code: *b"az\0",
        shapes: ABI_EXPRESSION_SHAPE_UNARY.0,
    },
    AbiOperationEntry {
        code: *b"te\0",
        shapes: ABI_EXPRESSION_SHAPE_UNARY.0,
    },
    AbiOperationEntry {
        code: *b"nx\0",
        shapes: ABI_EXPRESSION_SHAPE_UNARY.0,
    },
    AbiOperationEntry {
        code: *b"tw\0",
        shapes: ABI_EXPRESSION_SHAPE_UNARY.0,
    },
    AbiOperationEntry {
        code: *b"dl\0",
        shapes: ABI_EXPRESSION_SHAPE_UNARY.0,
    },
    AbiOperationEntry {
        code: *b"da\0",
        shapes: ABI_EXPRESSION_SHAPE_UNARY.0,
    },
    AbiOperationEntry {
        code: *b"sp\0",
        shapes: ABI_EXPRESSION_SHAPE_UNARY.0,
    },
    AbiOperationEntry {
        code: *b"sZ\0",
        shapes: ABI_EXPRESSION_SHAPE_UNARY.0,
    },
    AbiOperationEntry {
        code: *b"pl\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"mi\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"ml\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"dv\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"rm\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"an\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"or\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"eo\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"aS\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"pL\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"mI\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"mL\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"dV\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"rM\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"aN\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"oR\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"eO\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"ls\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"rs\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"lS\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"rS\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"eq\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"ne\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"lt\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"gt\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"le\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"ge\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"ss\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"aa\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"oo\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"cm\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"pm\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"ds\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"ix\0",
        shapes: ABI_EXPRESSION_SHAPE_BINARY.0,
    },
    AbiOperationEntry {
        code: *b"qu\0",
        shapes: ABI_EXPRESSION_SHAPE_TERNARY.0,
    },
    AbiOperationEntry {
        code: *b"sc\0",
        shapes: ABI_EXPRESSION_SHAPE_CAST.0,
    },
    AbiOperationEntry {
        code: *b"dc\0",
        shapes: ABI_EXPRESSION_SHAPE_CAST.0,
    },
    AbiOperationEntry {
        code: *b"cc\0",
        shapes: ABI_EXPRESSION_SHAPE_CAST.0,
    },
    AbiOperationEntry {
        code: *b"rc\0",
        shapes: ABI_EXPRESSION_SHAPE_CAST.0,
    },
    AbiOperationEntry {
        code: *b"cv\0",
        shapes: ABI_EXPRESSION_SHAPE_CAST.0,
    },
    AbiOperationEntry {
        code: *b"dt\0",
        shapes: ABI_EXPRESSION_SHAPE_MEMBER_ACCESS.0,
    },
    AbiOperationEntry {
        code: *b"pt\0",
        shapes: ABI_EXPRESSION_SHAPE_MEMBER_ACCESS.0,
    },
];

pub fn abi_operation_entries(count: &mut usize) -> &'static [AbiOperationEntry] {
    *count = ABI_OPERATIONS.len();
    ABI_OPERATIONS
}

pub fn abi_expression_operation_code(word: &[u8], length: usize, shape: AbiExpressionShape) -> u16 {
    let mut count = 0;
    let entries = abi_operation_entries(&mut count);
    if length != 2 {
        return 0;
    }
    let mut i = 0;
    while i < count {
        if entries[i].code[0] == word[0]
            && entries[i].code[1] == word[1]
            && (entries[i].shapes & shape.0) != 0
        {
            return abi_pack_operation_code(word[0] as i8, word[1] as i8);
        }
        i += 1;
    }
    0
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AbiQualifier(pub u16);

pub const ABI_QUALIFIER_CONST: AbiQualifier = AbiQualifier(1);

pub const ABI_QUALIFIER_VOLATILE: AbiQualifier = AbiQualifier(2);

pub const ABI_QUALIFIER_RESTRICT: AbiQualifier = AbiQualifier(4);

pub const ABI_QUALIFIER_LVALUE_REF: AbiQualifier = AbiQualifier(8);

pub const ABI_QUALIFIER_RVALUE_REF: AbiQualifier = AbiQualifier(16);
pub const ABI_QUALIFIER_EXPLICIT_OBJECT: AbiQualifier = AbiQualifier(32);

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AbiArrayBound(pub u8);

pub const ABI_ARRAY_BOUND_NONE: AbiArrayBound = AbiArrayBound(0);

pub const ABI_ARRAY_BOUND_VALUE: AbiArrayBound = AbiArrayBound(1);

pub const ABI_ARRAY_BOUND_EXPRESSION: AbiArrayBound = AbiArrayBound(2);

pub const ABI_ARRAY_BOUND_VECTOR: AbiArrayBound = AbiArrayBound(3);

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AbiTemplateParamDeclKind(pub u16);

pub const ABI_PARAM_DECL_TYPE: AbiTemplateParamDeclKind = AbiTemplateParamDeclKind(0);

pub const ABI_PARAM_DECL_NON_TYPE: AbiTemplateParamDeclKind = AbiTemplateParamDeclKind(1);

pub const ABI_PARAM_DECL_TEMPLATE: AbiTemplateParamDeclKind = AbiTemplateParamDeclKind(2);

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AbiTargetKind(pub u8);

pub const ABI_TARGET_TYPE: AbiTargetKind = AbiTargetKind(0);

pub const ABI_TARGET_ENTITY: AbiTargetKind = AbiTargetKind(1);

pub const ABI_TARGET_C_NAME: AbiTargetKind = AbiTargetKind(2);

pub const ABI_TARGET_TYPEINFO: AbiTargetKind = AbiTargetKind(3);

pub const ABI_TARGET_TYPEINFO_NAME: AbiTargetKind = AbiTargetKind(4);

pub const ABI_TARGET_VTABLE: AbiTargetKind = AbiTargetKind(5);

pub const ABI_TARGET_VTT: AbiTargetKind = AbiTargetKind(6);

pub const ABI_TARGET_CONSTRUCTION_VTABLE: AbiTargetKind = AbiTargetKind(7);

pub const ABI_TARGET_TLS_WRAPPER: AbiTargetKind = AbiTargetKind(8);

pub const ABI_TARGET_THUNK: AbiTargetKind = AbiTargetKind(9);

pub const ABI_TARGET_TLS_INIT: AbiTargetKind = AbiTargetKind(10);

pub const ABI_TARGET_GUARD_VARIABLE: AbiTargetKind = AbiTargetKind(11);

pub const ABI_TARGET_TEMPLATE_PARAMETER_OBJECT: AbiTargetKind = AbiTargetKind(12);

pub const ABI_TARGET_COUNT: AbiTargetKind = AbiTargetKind(13);

pub fn abi_target_prefix(kind: AbiTargetKind) -> &'static CStr {
    static kPrefixes: [&CStr; ABI_TARGET_COUNT.0 as usize] = [
        c"", c"_Z", c"", c"_ZTI", c"_ZTS", c"_ZTV", c"_ZTT", c"_ZTC", c"_ZTW", c"_ZT", c"_ZTH",
        c"_ZGV", c"_ZTA",
    ];
    kPrefixes[kind.0 as usize]
}

#[derive(Clone, Copy, Debug, Default)]
pub struct AbiCallOffset {
    pub is_virtual: bool,
    pub offset: i64,
    pub vcall_offset: i64,
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AbiFactDefinition(pub u8);

pub const ABI_FACT_DEFINITION_TYPE: AbiFactDefinition = AbiFactDefinition(0);

pub const ABI_FACT_DEFINITION_ARGUMENT: AbiFactDefinition = AbiFactDefinition(1);

pub const ABI_FACT_DEFINITION_EXPRESSION: AbiFactDefinition = AbiFactDefinition(2);

pub const ABI_FACT_DEFINITION_CONTEXT: AbiFactDefinition = AbiFactDefinition(3);

pub const ABI_FACT_DEFINITION_ENTITY: AbiFactDefinition = AbiFactDefinition(4);

pub const ABI_FACT_DEFINITION_COUNT: u32 = ABI_FACT_DEFINITION_ENTITY.0 as u32 + 1;

impl AbiFactDefinition {
    pub fn spelling(self) -> &'static CStr {
        static kWords: [&CStr; ABI_FACT_DEFINITION_COUNT as usize] = [
            c"let-type",
            c"let-arg",
            c"let-expr",
            c"let-context",
            c"let-entity",
        ];
        kWords[self.0 as usize]
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AbiFactTarget(pub u8);

pub const ABI_FACT_TARGET_TYPE: AbiFactTarget = AbiFactTarget(0);

pub const ABI_FACT_TARGET_FUNCTION: AbiFactTarget = AbiFactTarget(1);

pub const ABI_FACT_TARGET_C_FUNCTION: AbiFactTarget = AbiFactTarget(2);

pub const ABI_FACT_TARGET_VARIABLE: AbiFactTarget = AbiFactTarget(3);

pub const ABI_FACT_TARGET_TYPEINFO: AbiFactTarget = AbiFactTarget(4);

pub const ABI_FACT_TARGET_TYPEINFO_NAME: AbiFactTarget = AbiFactTarget(5);

pub const ABI_FACT_TARGET_VTABLE: AbiFactTarget = AbiFactTarget(6);

pub const ABI_FACT_TARGET_VTT: AbiFactTarget = AbiFactTarget(7);

pub const ABI_FACT_TARGET_CONSTRUCTION_VTABLE: AbiFactTarget = AbiFactTarget(8);

pub const ABI_FACT_TARGET_TLS_WRAPPER: AbiFactTarget = AbiFactTarget(9);

pub const ABI_FACT_TARGET_THUNK: AbiFactTarget = AbiFactTarget(10);

pub const ABI_FACT_TARGET_VIRTUAL_BASE_THUNK: AbiFactTarget = AbiFactTarget(11);

pub const ABI_FACT_TARGET_COUNT: u32 = ABI_FACT_TARGET_VIRTUAL_BASE_THUNK.0 as u32 + 1;

impl AbiFactTarget {
    pub fn spelling(self) -> &'static CStr {
        static kWords: [&CStr; ABI_FACT_TARGET_COUNT as usize] = [
            c"type",
            c"function",
            c"c-function",
            c"variable",
            c"typeinfo",
            c"typeinfo-name",
            c"vtable",
            c"vtt",
            c"construction-vtable",
            c"tls-wrapper",
            c"thunk",
            c"virtual-base-thunk",
        ];
        kWords[self.0 as usize]
    }
}

pub fn abi_target_kind(target: AbiFactTarget) -> AbiTargetKind {
    static kKinds: [AbiTargetKind; ABI_FACT_TARGET_COUNT as usize] = [
        ABI_TARGET_TYPE,
        ABI_TARGET_ENTITY,
        ABI_TARGET_C_NAME,
        ABI_TARGET_ENTITY,
        ABI_TARGET_TYPEINFO,
        ABI_TARGET_TYPEINFO_NAME,
        ABI_TARGET_VTABLE,
        ABI_TARGET_VTT,
        ABI_TARGET_CONSTRUCTION_VTABLE,
        ABI_TARGET_TLS_WRAPPER,
        ABI_TARGET_THUNK,
        ABI_TARGET_THUNK,
    ];
    kKinds[target.0 as usize]
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AbiFactFunctionForm(pub u8);

pub const ABI_FACT_FUNCTION_PATH: AbiFactFunctionForm = AbiFactFunctionForm(0);

pub const ABI_FACT_FUNCTION_ENCODING: AbiFactFunctionForm = AbiFactFunctionForm(1);

pub const ABI_FACT_FUNCTION_LOCAL: AbiFactFunctionForm = AbiFactFunctionForm(2);

pub const ABI_FACT_FUNCTION_LAMBDA: AbiFactFunctionForm = AbiFactFunctionForm(3);

pub const ABI_FACT_FUNCTION_NAMESPACE_LAMBDA: AbiFactFunctionForm = AbiFactFunctionForm(4);

pub const ABI_FACT_FUNCTION_COUNT: u32 = ABI_FACT_FUNCTION_NAMESPACE_LAMBDA.0 as u32 + 1;

impl AbiFactFunctionForm {
    pub fn spelling(self) -> &'static CStr {
        static kWords: [&CStr; ABI_FACT_FUNCTION_COUNT as usize] = [
            c"path",
            c"encoding",
            c"local",
            c"lambda",
            c"namespace-lambda",
        ];
        kWords[self.0 as usize]
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AbiFactRecord(pub u8);

pub const ABI_FACT_RECORD_PARAM: AbiFactRecord = AbiFactRecord(0);

pub const ABI_FACT_RECORD_RESULT: AbiFactRecord = AbiFactRecord(1);

pub const ABI_FACT_RECORD_VARIADIC: AbiFactRecord = AbiFactRecord(2);

pub const ABI_FACT_RECORD_ABI_TAG: AbiFactRecord = AbiFactRecord(3);

pub const ABI_FACT_RECORD_QUALIFIER: AbiFactRecord = AbiFactRecord(4);

pub const ABI_FACT_RECORD_FUNCTION_QUALIFIER: AbiFactRecord = AbiFactRecord(5);

pub const ABI_FACT_RECORD_FUNCTION_TEMPLATE_ARG: AbiFactRecord = AbiFactRecord(6);

pub const ABI_FACT_RECORD_FUNCTION_TEMPLATE_PREFIX: AbiFactRecord = AbiFactRecord(7);

pub const ABI_FACT_RECORD_OPERATOR_TERMINAL: AbiFactRecord = AbiFactRecord(8);

pub const ABI_FACT_RECORD_CONVERSION_TERMINAL: AbiFactRecord = AbiFactRecord(9);

pub const ABI_FACT_RECORD_TERMINAL: AbiFactRecord = AbiFactRecord(10);

pub const ABI_FACT_RECORD_TERMINAL_SOURCE: AbiFactRecord = AbiFactRecord(11);

pub const ABI_FACT_RECORD_NAME_SOURCE: AbiFactRecord = AbiFactRecord(12);

pub const ABI_FACT_RECORD_NAME_STD: AbiFactRecord = AbiFactRecord(13);

pub const ABI_FACT_RECORD_NAME_TEMPLATE: AbiFactRecord = AbiFactRecord(14);

pub const ABI_FACT_RECORD_COMPONENT_ABI_TAG: AbiFactRecord = AbiFactRecord(15);

pub const ABI_FACT_RECORD_LOCAL_CONTEXT: AbiFactRecord = AbiFactRecord(16);

pub const ABI_FACT_RECORD_LAMBDA_CONTEXT: AbiFactRecord = AbiFactRecord(17);

pub const ABI_FACT_RECORD_NAMESPACE_LAMBDA_CONTEXT: AbiFactRecord = AbiFactRecord(18);

pub const ABI_FACT_RECORD_COUNT: u32 = ABI_FACT_RECORD_NAMESPACE_LAMBDA_CONTEXT.0 as u32 + 1;

impl AbiFactRecord {
    pub fn spelling(self) -> &'static CStr {
        static kWords: [&CStr; ABI_FACT_RECORD_COUNT as usize] = [
            c"param",
            c"result",
            c"variadic",
            c"abi-tag",
            c"qualifier",
            c"function-qualifier",
            c"function-template-arg",
            c"function-template-prefix",
            c"operator-terminal",
            c"conversion-terminal",
            c"terminal",
            c"terminal-source",
            c"name-source",
            c"name-std",
            c"name-template",
            c"component-abi-tag",
            c"local-context",
            c"lambda-context",
            c"namespace-lambda-context",
        ];
        kWords[self.0 as usize]
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AbiFactQualifier(pub u8);

pub const ABI_FACT_QUALIFIER_CONST: AbiFactQualifier = AbiFactQualifier(0);

pub const ABI_FACT_QUALIFIER_VOLATILE: AbiFactQualifier = AbiFactQualifier(1);

pub const ABI_FACT_QUALIFIER_RESTRICT: AbiFactQualifier = AbiFactQualifier(2);

pub const ABI_FACT_QUALIFIER_LVALUE_REF: AbiFactQualifier = AbiFactQualifier(3);

pub const ABI_FACT_QUALIFIER_RVALUE_REF: AbiFactQualifier = AbiFactQualifier(4);

pub const ABI_FACT_QUALIFIER_COUNT: u32 = ABI_FACT_QUALIFIER_RVALUE_REF.0 as u32 + 1;

impl AbiFactQualifier {
    pub fn spelling(self) -> &'static CStr {
        static kWords: [&CStr; ABI_FACT_QUALIFIER_COUNT as usize] = [
            c"const",
            c"volatile",
            c"restrict",
            c"lvalue-ref",
            c"rvalue-ref",
        ];
        kWords[self.0 as usize]
    }
}

pub fn abi_qualifier(value: AbiFactQualifier) -> AbiQualifier {
    if value == ABI_FACT_QUALIFIER_CONST {
        ABI_QUALIFIER_CONST
    } else if value == ABI_FACT_QUALIFIER_VOLATILE {
        ABI_QUALIFIER_VOLATILE
    } else if value == ABI_FACT_QUALIFIER_RESTRICT {
        ABI_QUALIFIER_RESTRICT
    } else if value == ABI_FACT_QUALIFIER_LVALUE_REF {
        ABI_QUALIFIER_LVALUE_REF
    } else {
        ABI_QUALIFIER_RVALUE_REF
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AbiFactSpecialTerminal(pub u8);

pub const ABI_FACT_TERMINAL_INHERITED_COMPLETE: AbiFactSpecialTerminal = AbiFactSpecialTerminal(0);

pub const ABI_FACT_TERMINAL_INHERITED_BASE: AbiFactSpecialTerminal = AbiFactSpecialTerminal(1);

pub const ABI_FACT_TERMINAL_LITERAL: AbiFactSpecialTerminal = AbiFactSpecialTerminal(2);

pub const ABI_FACT_TERMINAL_COUNT: u32 = ABI_FACT_TERMINAL_LITERAL.0 as u32 + 1;

impl AbiFactSpecialTerminal {
    pub fn spelling(self) -> &'static CStr {
        static kWords: [&CStr; ABI_FACT_TERMINAL_COUNT as usize] = [
            c"constructor-inherited-complete",
            c"constructor-inherited-base",
            c"literal",
        ];
        kWords[self.0 as usize]
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AbiFactTypeForm(pub u8);

pub const ABI_FACT_TYPE_PTR: AbiFactTypeForm = AbiFactTypeForm(0);

pub const ABI_FACT_TYPE_REF: AbiFactTypeForm = AbiFactTypeForm(1);

pub const ABI_FACT_TYPE_RREF: AbiFactTypeForm = AbiFactTypeForm(2);

pub const ABI_FACT_TYPE_PACK: AbiFactTypeForm = AbiFactTypeForm(3);

pub const ABI_FACT_TYPE_CONST: AbiFactTypeForm = AbiFactTypeForm(4);

pub const ABI_FACT_TYPE_VOLATILE: AbiFactTypeForm = AbiFactTypeForm(5);

pub const ABI_FACT_TYPE_VENDOR: AbiFactTypeForm = AbiFactTypeForm(6);

pub const ABI_FACT_TYPE_BUILTIN_TRANSFORM: AbiFactTypeForm = AbiFactTypeForm(7);

pub const ABI_FACT_TYPE_NAMED: AbiFactTypeForm = AbiFactTypeForm(8);

pub const ABI_FACT_TYPE_NAME: AbiFactTypeForm = AbiFactTypeForm(9);

pub const ABI_FACT_TYPE_TEMPLATE: AbiFactTypeForm = AbiFactTypeForm(10);

pub const ABI_FACT_TYPE_STD_TEMPLATE: AbiFactTypeForm = AbiFactTypeForm(11);

pub const ABI_FACT_TYPE_TEMPLATE_PARAM: AbiFactTypeForm = AbiFactTypeForm(12);

pub const ABI_FACT_TYPE_TEMPLATE_PARAM_SUBST: AbiFactTypeForm = AbiFactTypeForm(13);

pub const ABI_FACT_TYPE_TEMPLATE_PARAM_TEMPLATE: AbiFactTypeForm = AbiFactTypeForm(14);

pub const ABI_FACT_TYPE_MEMBER: AbiFactTypeForm = AbiFactTypeForm(15);

pub const ABI_FACT_TYPE_MEMBER_TEMPLATE: AbiFactTypeForm = AbiFactTypeForm(16);

pub const ABI_FACT_TYPE_DECLTYPE: AbiFactTypeForm = AbiFactTypeForm(17);

pub const ABI_FACT_TYPE_DECLTYPE_ID: AbiFactTypeForm = AbiFactTypeForm(18);

pub const ABI_FACT_TYPE_LAMBDA_CLOSURE: AbiFactTypeForm = AbiFactTypeForm(19);

pub const ABI_FACT_TYPE_LOCAL_TYPE: AbiFactTypeForm = AbiFactTypeForm(20);

pub const ABI_FACT_TYPE_NAMESPACE_LAMBDA: AbiFactTypeForm = AbiFactTypeForm(21);

pub const ABI_FACT_TYPE_TAGGED: AbiFactTypeForm = AbiFactTypeForm(22);

pub const ABI_FACT_TYPE_FUNCTION_TYPE: AbiFactTypeForm = AbiFactTypeForm(23);

pub const ABI_FACT_TYPE_FUNCTION_TYPE_VARIADIC: AbiFactTypeForm = AbiFactTypeForm(24);

pub const ABI_FACT_TYPE_FUNCTION_TYPE_NOEXCEPT: AbiFactTypeForm = AbiFactTypeForm(25);
pub const ABI_FACT_TYPE_MEMBER_POINTER: AbiFactTypeForm = AbiFactTypeForm(26);

pub const ABI_FACT_TYPE_COUNT: u32 = ABI_FACT_TYPE_MEMBER_POINTER.0 as u32 + 1;

impl AbiFactTypeForm {
    pub fn spelling(self) -> &'static CStr {
        static kWords: [&CStr; ABI_FACT_TYPE_COUNT as usize] = [
            c"ptr",
            c"ref",
            c"rref",
            c"pack",
            c"const",
            c"volatile",
            c"vendor",
            c"builtin-transform",
            c"named",
            c"name",
            c"template",
            c"std-template",
            c"template-param",
            c"template-param-subst",
            c"template-param-template",
            c"member",
            c"member-template",
            c"decltype",
            c"decltype-id",
            c"lambda-closure",
            c"local-type",
            c"namespace-lambda",
            c"tagged",
            c"function-type",
            c"function-type-variadic",
            c"function-type-noexcept",
            c"member-pointer",
        ];
        kWords[self.0 as usize]
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AbiFactTypePrefix(pub u8);

pub const ABI_FACT_PREFIX_PTR: AbiFactTypePrefix = AbiFactTypePrefix(0);

pub const ABI_FACT_PREFIX_REF: AbiFactTypePrefix = AbiFactTypePrefix(1);

pub const ABI_FACT_PREFIX_RREF: AbiFactTypePrefix = AbiFactTypePrefix(2);

pub const ABI_FACT_PREFIX_CONST: AbiFactTypePrefix = AbiFactTypePrefix(3);

pub const ABI_FACT_PREFIX_VOLATILE: AbiFactTypePrefix = AbiFactTypePrefix(4);

pub const ABI_FACT_PREFIX_PACK: AbiFactTypePrefix = AbiFactTypePrefix(5);

pub const ABI_FACT_PREFIX_ARRAY: AbiFactTypePrefix = AbiFactTypePrefix(6);

pub const ABI_FACT_PREFIX_NAMED: AbiFactTypePrefix = AbiFactTypePrefix(7);

pub const ABI_FACT_PREFIX_MEMBERPTR: AbiFactTypePrefix = AbiFactTypePrefix(8);

pub const ABI_FACT_PREFIX_COUNT: u32 = ABI_FACT_PREFIX_MEMBERPTR.0 as u32 + 1;

impl AbiFactTypePrefix {
    pub fn spelling(self) -> &'static CStr {
        static kWords: [&CStr; ABI_FACT_PREFIX_COUNT as usize] = [
            c"ptr:",
            c"ref:",
            c"rref:",
            c"const:",
            c"volatile:",
            c"pack:",
            c"array:",
            c"named:",
            c"memberptr:",
        ];
        kWords[self.0 as usize]
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AbiFactArgumentForm(pub u8);

pub const ABI_FACT_ARGUMENT_TYPE: AbiFactArgumentForm = AbiFactArgumentForm(0);

pub const ABI_FACT_ARGUMENT_VALUE: AbiFactArgumentForm = AbiFactArgumentForm(1);

pub const ABI_FACT_ARGUMENT_DEPENDENT_VALUE: AbiFactArgumentForm = AbiFactArgumentForm(2);

pub const ABI_FACT_ARGUMENT_EXPRESSION: AbiFactArgumentForm = AbiFactArgumentForm(3);

pub const ABI_FACT_ARGUMENT_TEMPLATE_ENTITY: AbiFactArgumentForm = AbiFactArgumentForm(4);

pub const ABI_FACT_ARGUMENT_MEMBER_TEMPLATE_ENTITY: AbiFactArgumentForm = AbiFactArgumentForm(5);

pub const ABI_FACT_ARGUMENT_TEMPLATE_PARAM_TEMPLATE: AbiFactArgumentForm = AbiFactArgumentForm(6);

pub const ABI_FACT_ARGUMENT_ENTITY_ADDRESS: AbiFactArgumentForm = AbiFactArgumentForm(7);

pub const ABI_FACT_ARGUMENT_ENTITY_REFERENCE: AbiFactArgumentForm = AbiFactArgumentForm(8);

pub const ABI_FACT_ARGUMENT_MEMBER_EXTERNAL_ADDRESS: AbiFactArgumentForm = AbiFactArgumentForm(9);

pub const ABI_FACT_ARGUMENT_PACK: AbiFactArgumentForm = AbiFactArgumentForm(10);

pub const ABI_FACT_ARGUMENT_COUNT: u32 = ABI_FACT_ARGUMENT_PACK.0 as u32 + 1;

impl AbiFactArgumentForm {
    pub fn spelling(self) -> &'static CStr {
        static kWords: [&CStr; ABI_FACT_ARGUMENT_COUNT as usize] = [
            c"type",
            c"value",
            c"dependent-value",
            c"expression",
            c"template-entity",
            c"member-template-entity",
            c"template-param-template",
            c"entity-address",
            c"entity-reference",
            c"member-external-address",
            c"pack",
        ];
        kWords[self.0 as usize]
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AbiFactExpressionForm(pub u8);

pub const ABI_FACT_EXPRESSION_TEMPLATE_PARAM: AbiFactExpressionForm = AbiFactExpressionForm(0);

pub const ABI_FACT_EXPRESSION_FUNCTION_PARAM: AbiFactExpressionForm = AbiFactExpressionForm(1);

pub const ABI_FACT_EXPRESSION_LITERAL: AbiFactExpressionForm = AbiFactExpressionForm(2);

pub const ABI_FACT_EXPRESSION_SIZEOF_TYPE: AbiFactExpressionForm = AbiFactExpressionForm(3);

pub const ABI_FACT_EXPRESSION_PACK: AbiFactExpressionForm = AbiFactExpressionForm(4);

pub const ABI_FACT_EXPRESSION_ENTITY_REFERENCE: AbiFactExpressionForm = AbiFactExpressionForm(5);

pub const ABI_FACT_EXPRESSION_MEMBER: AbiFactExpressionForm = AbiFactExpressionForm(6);

pub const ABI_FACT_EXPRESSION_SOURCE_NAME: AbiFactExpressionForm = AbiFactExpressionForm(7);

pub const ABI_FACT_EXPRESSION_TEMPLATE_ID: AbiFactExpressionForm = AbiFactExpressionForm(8);

pub const ABI_FACT_EXPRESSION_TYPE_TRAIT: AbiFactExpressionForm = AbiFactExpressionForm(9);

pub const ABI_FACT_EXPRESSION_CAST: AbiFactExpressionForm = AbiFactExpressionForm(10);

pub const ABI_FACT_EXPRESSION_OBJECT_MEMBER: AbiFactExpressionForm = AbiFactExpressionForm(11);

pub const ABI_FACT_EXPRESSION_UNARY: AbiFactExpressionForm = AbiFactExpressionForm(12);

pub const ABI_FACT_EXPRESSION_BINARY: AbiFactExpressionForm = AbiFactExpressionForm(13);

pub const ABI_FACT_EXPRESSION_CONDITIONAL: AbiFactExpressionForm = AbiFactExpressionForm(14);

pub const ABI_FACT_EXPRESSION_CALL: AbiFactExpressionForm = AbiFactExpressionForm(15);

pub const ABI_FACT_EXPRESSION_CAPTURED_PACK_SIZE: AbiFactExpressionForm = AbiFactExpressionForm(16);
pub const ABI_FACT_EXPRESSION_COUNT: u32 = ABI_FACT_EXPRESSION_CAPTURED_PACK_SIZE.0 as u32 + 1;

impl AbiFactExpressionForm {
    pub fn spelling(self) -> &'static CStr {
        static kWords: [&CStr; ABI_FACT_EXPRESSION_COUNT as usize] = [
            c"template-param",
            c"function-param",
            c"literal",
            c"sizeof-type",
            c"pack",
            c"entity-reference",
            c"member",
            c"source-name",
            c"template-id",
            c"type-trait",
            c"cast",
            c"object-member",
            c"unary",
            c"binary",
            c"conditional",
            c"call",
            c"sizeof-captured-pack",
        ];
        kWords[self.0 as usize]
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AbiFactContextForm(pub u8);

pub const ABI_FACT_CONTEXT_RAW: AbiFactContextForm = AbiFactContextForm(0);

pub const ABI_FACT_CONTEXT_FUNCTION: AbiFactContextForm = AbiFactContextForm(1);

pub const ABI_FACT_CONTEXT_COUNT: u32 = ABI_FACT_CONTEXT_FUNCTION.0 as u32 + 1;

impl AbiFactContextForm {
    pub fn spelling(self) -> &'static CStr {
        static kWords: [&CStr; ABI_FACT_CONTEXT_COUNT as usize] = [c"raw", c"function"];
        kWords[self.0 as usize]
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AbiFactEntityForm(pub u8);

pub const ABI_FACT_ENTITY_VARIABLE: AbiFactEntityForm = AbiFactEntityForm(0);

pub const ABI_FACT_ENTITY_INTERNAL_VARIABLE: AbiFactEntityForm = AbiFactEntityForm(1);

pub const ABI_FACT_ENTITY_SYMBOL: AbiFactEntityForm = AbiFactEntityForm(2);

pub const ABI_FACT_ENTITY_FUNCTION: AbiFactEntityForm = AbiFactEntityForm(3);

pub const ABI_FACT_ENTITY_COUNT: u32 = ABI_FACT_ENTITY_FUNCTION.0 as u32 + 1;

impl AbiFactEntityForm {
    pub fn spelling(self) -> &'static CStr {
        static kWords: [&CStr; ABI_FACT_ENTITY_COUNT as usize] =
            [c"variable", c"internal-variable", c"symbol", c"function"];
        kWords[self.0 as usize]
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AbiFactWord(pub u8);

pub const ABI_FACT_WORD_CASE: AbiFactWord = AbiFactWord(0);

pub const ABI_FACT_WORD_VIRTUAL_RESULT: AbiFactWord = AbiFactWord(1);

pub const ABI_FACT_WORD_PLACEHOLDER: AbiFactWord = AbiFactWord(2);

pub const ABI_FACT_WORD_OPERATOR: AbiFactWord = AbiFactWord(3);

pub const ABI_FACT_WORD_STD: AbiFactWord = AbiFactWord(4);

pub const ABI_FACT_WORD_COUNT: u32 = ABI_FACT_WORD_STD.0 as u32 + 1;

impl AbiFactWord {
    pub fn spelling(self) -> &'static CStr {
        static kWords: [&CStr; ABI_FACT_WORD_COUNT as usize] =
            [c"case", c"virtual-result", c"-", c"operator", c"std"];
        kWords[self.0 as usize]
    }
}

pub fn abi_fact_flag_from_spelling(text: &[u8], length: usize, value: &mut bool) -> bool {
    if detail::same_word(c"yes", text, length)
        || detail::same_word(c"true", text, length)
        || detail::same_word(c"1", text, length)
    {
        *value = true;
        return true;
    }
    if detail::same_word(c"no", text, length)
        || detail::same_word(c"false", text, length)
        || detail::same_word(c"0", text, length)
    {
        *value = false;
        return true;
    }
    false
}

macro_rules! vocabulary_cast {
    ($ty:ty) => {
        impl FactVocabulary for $ty {
            fn from_index(index: u32) -> Self {
                Self(index as u8)
            }
            fn spelling(self) -> &'static CStr {
                Self::spelling(self)
            }
        }
    };
}

macro_rules! ABI_MANGLE_FROM_SPELLING {
    ($ty:ty, $count:ident) => {
        vocabulary_cast!($ty);
        impl $ty {
            pub fn from_spelling(text: &[u8], length: usize, value: &mut Self) -> bool {
                detail::find_word(text, length, 0, $count, value)
            }
        }
    };
}

// The fact reader instantiates spelling/casts for compact prefixes too. There
// is no from-spelling query for this family in C++; retain only that binding.
vocabulary_cast!(AbiFactTypePrefix);

ABI_MANGLE_FROM_SPELLING!(AbiFactDefinition, ABI_FACT_DEFINITION_COUNT);

ABI_MANGLE_FROM_SPELLING!(AbiFactTarget, ABI_FACT_TARGET_COUNT);

ABI_MANGLE_FROM_SPELLING!(AbiFactFunctionForm, ABI_FACT_FUNCTION_COUNT);

ABI_MANGLE_FROM_SPELLING!(AbiFactRecord, ABI_FACT_RECORD_COUNT);

ABI_MANGLE_FROM_SPELLING!(AbiFactQualifier, ABI_FACT_QUALIFIER_COUNT);

ABI_MANGLE_FROM_SPELLING!(AbiFactSpecialTerminal, ABI_FACT_TERMINAL_COUNT);

ABI_MANGLE_FROM_SPELLING!(AbiFactTypeForm, ABI_FACT_TYPE_COUNT);

ABI_MANGLE_FROM_SPELLING!(AbiFactArgumentForm, ABI_FACT_ARGUMENT_COUNT);

ABI_MANGLE_FROM_SPELLING!(AbiFactExpressionForm, ABI_FACT_EXPRESSION_COUNT);

ABI_MANGLE_FROM_SPELLING!(AbiFactContextForm, ABI_FACT_CONTEXT_COUNT);

ABI_MANGLE_FROM_SPELLING!(AbiFactEntityForm, ABI_FACT_ENTITY_COUNT);

ABI_MANGLE_FROM_SPELLING!(AbiFactWord, ABI_FACT_WORD_COUNT);

pub fn prefix_from_spelling(text: &[u8], length: usize, value: &mut AbiFactTypePrefix) -> bool {
    let mut i = 0;
    while i < ABI_FACT_PREFIX_COUNT {
        let word = AbiFactTypePrefix(i as u8).spelling();
        let n = word.to_bytes().len();
        if n <= length && word.to_bytes() == &text[..n] {
            *value = AbiFactTypePrefix(i as u8);
            return true;
        }
        i += 1;
    }
    false
}
