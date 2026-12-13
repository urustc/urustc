//! Translation of dev/src/driver/integer_predefines.cpp.
use super::fundamental_type_cpp::{FundamentalTypeName, FundamentalTypeSizeForTarget};
use super::fundamental_type_h::FundamentalType;
use super::integer_predefines_h::IntegerPredefines;
use super::target_model_h::{self as target_model, Target};
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::decimal;
use std::sync::{Mutex, RwLock};

#[derive(Clone, Copy)]
struct Integer {
    r#type: FundamentalType,
    suffix: &'static [u8],
    format_length: &'static [u8],
    is_unsigned: bool,
}

// Narrow unsigned constant macros have type int after integer promotion.
macro_rules! integer {
    ($name:ident, $type:ident, $suffix:literal, $format:literal, $unsigned:literal) => {
        const $name: Integer = Integer {
            r#type: FundamentalType::$type,
            suffix: $suffix,
            format_length: $format,
            is_unsigned: $unsigned,
        };
    };
}
integer!(kSignedChar, SignedChar, b"", b"hh", false);
integer!(kUnsignedChar, UnsignedChar, b"", b"hh", true);
integer!(kShort, ShortInt, b"", b"h", false);
integer!(kUnsignedShort, UnsignedShortInt, b"", b"h", true);
integer!(kInt, Int, b"", b"", false);
integer!(kUnsignedInt, UnsignedInt, b"U", b"", true);
integer!(kLong, LongInt, b"L", b"l", false);
integer!(kUnsignedLong, UnsignedLongInt, b"UL", b"l", true);
integer!(kLongLong, LongLongInt, b"LL", b"ll", false);
integer!(kUnsignedLongLong, UnsignedLongLongInt, b"ULL", b"ll", true);

fn integer_width(integer: Integer, target: Target) -> u32 {
    FundamentalTypeSizeForTarget(integer.r#type, target) * 8
}

fn maximum(integer: Integer, target: Target) -> Result<ByteString, StringError> {
    let value_bits = integer_width(integer, target) - u32::from(!integer.is_unsigned);
    let mut value = decimal::unsigned(u64::MAX >> (64 - value_bits))?;
    value.append(integer.suffix)?;
    Ok(value)
}

fn define(text: &mut ByteString, name: &ByteString, value: &ByteString) -> Result<(), StringError> {
    text.append(b"#define ")?;
    text.append(name.as_bytes())?;
    text.push_back(b' ')?;
    text.append(value.as_bytes())?;
    text.push_back(b'\n')
}

fn integer_role(
    text: &mut ByteString,
    role: &ByteString,
    integer: Integer,
    target: Target,
) -> Result<(), StringError> {
    let prefix = ByteString::concat(b"__", role.as_bytes())?;
    {
        let value = ByteString::from_bytes(FundamentalTypeName(integer.r#type).to_bytes())?;
        define(
            text,
            &ByteString::concat(prefix.as_bytes(), b"_TYPE__")?,
            &value,
        )?;
    }
    {
        let value = decimal::unsigned(u64::from(integer_width(integer, target)))?;
        define(
            text,
            &ByteString::concat(prefix.as_bytes(), b"_WIDTH__")?,
            &value,
        )?;
    }
    let value = maximum(integer, target)?;
    define(
        text,
        &ByteString::concat(prefix.as_bytes(), b"_MAX__")?,
        &value,
    )
}

fn formatted_integer_role(
    text: &mut ByteString,
    role: &ByteString,
    integer: Integer,
    target: Target,
) -> Result<(), StringError> {
    integer_role(text, role, integer, target)?;
    if !target_model::is_wasm(target) {
        return Ok(());
    }
    let mut prefix = ByteString::concat(b"#define __", role.as_bytes())?;
    prefix.append(b"_FMT")?;
    for &specifier in if integer.is_unsigned {
        b"Xoux".as_slice()
    } else {
        b"di"
    } {
        text.append(prefix.as_bytes())?;
        text.push_back(specifier)?;
        text.append(b"__ \"")?;
        text.append(integer.format_length)?;
        text.push_back(specifier)?;
        text.append(b"\"\n")?;
    }
    Ok(())
}

fn integer_constant(
    text: &mut ByteString,
    role: &ByteString,
    integer: Integer,
) -> Result<(), StringError> {
    let prefix = ByteString::concat(b"__", role.as_bytes())?;
    {
        let suffix = ByteString::from_bytes(integer.suffix)?;
        define(
            text,
            &ByteString::concat(prefix.as_bytes(), b"_C_SUFFIX__")?,
            &suffix,
        )?;
    }
    let value = if integer.suffix.is_empty() {
        ByteString::from_bytes(b"c")?
    } else {
        let mut value = ByteString::from_bytes(b"c ## ")?;
        value.append(integer.suffix)?;
        value
    };
    define(
        text,
        &ByteString::concat(prefix.as_bytes(), b"_C(c)")?,
        &value,
    )
}

fn fixed_width(
    text: &mut ByteString,
    width: &[u8],
    signed_type: Integer,
    unsigned_type: Integer,
    target: Target,
) -> Result<(), StringError> {
    let suffix = ByteString::from_bytes(width)?;
    formatted_integer_role(
        text,
        &ByteString::concat(b"INT", suffix.as_bytes())?,
        signed_type,
        target,
    )?;
    formatted_integer_role(
        text,
        &ByteString::concat(b"UINT", suffix.as_bytes())?,
        unsigned_type,
        target,
    )?;
    formatted_integer_role(
        text,
        &ByteString::concat(b"INT_LEAST", suffix.as_bytes())?,
        signed_type,
        target,
    )?;
    formatted_integer_role(
        text,
        &ByteString::concat(b"UINT_LEAST", suffix.as_bytes())?,
        unsigned_type,
        target,
    )?;
    formatted_integer_role(
        text,
        &ByteString::concat(b"INT_FAST", suffix.as_bytes())?,
        signed_type,
        target,
    )?;
    formatted_integer_role(
        text,
        &ByteString::concat(b"UINT_FAST", suffix.as_bytes())?,
        unsigned_type,
        target,
    )?;
    integer_constant(
        text,
        &ByteString::concat(b"INT", suffix.as_bytes())?,
        signed_type,
    )?;
    integer_constant(
        text,
        &ByteString::concat(b"UINT", suffix.as_bytes())?,
        unsigned_type,
    )
}

fn integer_range(
    text: &mut ByteString,
    role: &ByteString,
    integer: Integer,
    target: Target,
) -> Result<(), StringError> {
    integer_role(text, role, integer, target)?;
    let value = if integer.is_unsigned {
        ByteString::from_bytes(b"0U")?
    } else {
        let mut value = maximum(integer, target)?;
        value.insert_prefix(b"(-")?;
        value.append(b" - 1)")?;
        value
    };
    let mut name = ByteString::concat(b"__", role.as_bytes())?;
    name.append(b"_MIN__")?;
    define(text, &name, &value)
}

fn wide_character(
    text: &mut ByteString,
    role: &ByteString,
    integer: Integer,
    target: Target,
) -> Result<(), StringError> {
    integer_range(text, role, integer, target)?;
    if integer.is_unsigned {
        let value = ByteString::from_bytes(b"1")?;
        let mut name = ByteString::concat(b"__", role.as_bytes())?;
        name.append(b"_UNSIGNED__")?;
        define(text, &name, &value)
    } else {
        let mut undef = ByteString::concat(b"#undef __", role.as_bytes())?;
        undef.append(b"_UNSIGNED__\n")?;
        text.append(undef.as_bytes())
    }
}

fn integer_predefines(target: Target) -> Result<ByteString, StringError> {
    let layout = target_model::data_layout(target);
    let wasm = target_model::is_wasm(target);
    let use_long_long = target_model::is_darwin(target) || wasm || layout.long_bytes == 4;
    let intmax_is_long_long = wasm || layout.long_bytes == 4;
    let intmax = if intmax_is_long_long {
        kLongLong
    } else {
        kLong
    };
    let uintmax = if intmax_is_long_long {
        kUnsignedLongLong
    } else {
        kUnsignedLong
    };
    let mut text = ByteString::new();
    text.reserve(if target_model::is_wasm(target) {
        8192
    } else {
        4096
    })?;
    fixed_width(&mut text, b"8", kSignedChar, kUnsignedChar, target)?;
    fixed_width(&mut text, b"16", kShort, kUnsignedShort, target)?;
    fixed_width(&mut text, b"32", kInt, kUnsignedInt, target)?;
    fixed_width(
        &mut text,
        b"64",
        if use_long_long { kLongLong } else { kLong },
        if use_long_long {
            kUnsignedLongLong
        } else {
            kUnsignedLong
        },
        target,
    )?;
    formatted_integer_role(
        &mut text,
        &ByteString::from_bytes(b"INTMAX")?,
        intmax,
        target,
    )?;
    formatted_integer_role(
        &mut text,
        &ByteString::from_bytes(b"UINTMAX")?,
        uintmax,
        target,
    )?;
    integer_constant(&mut text, &ByteString::from_bytes(b"INTMAX")?, intmax)?;
    integer_constant(&mut text, &ByteString::from_bytes(b"UINTMAX")?, uintmax)?;

    let i386 = target_model::is_i386(target);
    formatted_integer_role(
        &mut text,
        &ByteString::from_bytes(b"INTPTR")?,
        if i386 { kInt } else { kLong },
        target,
    )?;
    formatted_integer_role(
        &mut text,
        &ByteString::from_bytes(b"UINTPTR")?,
        if i386 { kUnsignedInt } else { kUnsignedLong },
        target,
    )?;
    formatted_integer_role(
        &mut text,
        &ByteString::from_bytes(b"PTRDIFF")?,
        if i386 { kInt } else { kLong },
        target,
    )?;
    formatted_integer_role(
        &mut text,
        &ByteString::from_bytes(b"SIZE")?,
        if i386 { kUnsignedInt } else { kUnsignedLong },
        target,
    )?;
    let pointer_bytes = decimal::unsigned(u64::from(layout.pointer_bytes))?;
    define(
        &mut text,
        &ByteString::from_bytes(b"__SIZEOF_POINTER__")?,
        &pointer_bytes,
    )?;
    define(
        &mut text,
        &ByteString::from_bytes(b"__SIZEOF_SIZE_T__")?,
        &pointer_bytes,
    )?;
    define(
        &mut text,
        &ByteString::from_bytes(b"__SIZEOF_PTRDIFF_T__")?,
        &pointer_bytes,
    )?;

    wide_character(
        &mut text,
        &ByteString::from_bytes(b"WCHAR")?,
        if target == Target::AArch64Linux {
            kUnsignedInt
        } else {
            kInt
        },
        target,
    )?;
    let linux_target =
        target_model::describe(target).environment == target_model::Environment::Linux;
    wide_character(
        &mut text,
        &ByteString::from_bytes(b"WINT")?,
        if linux_target { kUnsignedInt } else { kInt },
        target,
    )?;

    // g++ constructs the final string argument before the macro name.
    macro_rules! define_value {
        ($name:literal, $value:expr) => {{
            let value = $value?;
            define(&mut text, &ByteString::from_bytes($name)?, &value)?;
        }};
    }
    define_value!(
        b"__CHAR16_TYPE__",
        ByteString::from_bytes(FundamentalTypeName(kUnsignedShort.r#type).to_bytes())
    );
    define_value!(
        b"__CHAR32_TYPE__",
        ByteString::from_bytes(FundamentalTypeName(kUnsignedInt.r#type).to_bytes())
    );
    integer_range(
        &mut text,
        &ByteString::from_bytes(b"SIG_ATOMIC")?,
        if target_model::is_wasm(target) {
            kLong
        } else {
            kInt
        },
        target,
    )?;
    let char_width = decimal::unsigned(u64::from(integer_width(kSignedChar, target)))?;
    define(
        &mut text,
        &ByteString::from_bytes(b"__CHAR_BIT__")?,
        &char_width,
    )?;
    define(
        &mut text,
        &ByteString::from_bytes(b"__SCHAR_WIDTH__")?,
        &char_width,
    )?;
    define_value!(b"__BOOL_WIDTH__", ByteString::from_bytes(b"1"));
    define_value!(b"__SCHAR_MAX__", maximum(kSignedChar, target));
    define_value!(b"__SHRT_MAX__", maximum(kShort, target));
    define_value!(b"__INT_MAX__", maximum(kInt, target));
    define_value!(b"__LONG_MAX__", maximum(kLong, target));
    define_value!(b"__LONG_LONG_MAX__", maximum(kLongLong, target));
    define_value!(
        b"__SHRT_WIDTH__",
        decimal::unsigned(u64::from(integer_width(kShort, target)))
    );
    define_value!(
        b"__INT_WIDTH__",
        decimal::unsigned(u64::from(integer_width(kInt, target)))
    );
    define_value!(
        b"__LONG_WIDTH__",
        decimal::unsigned(u64::from(integer_width(kLong, target)))
    );
    let long_long_width = decimal::unsigned(u64::from(integer_width(kLongLong, target)))?;
    define(
        &mut text,
        &ByteString::from_bytes(b"__LONG_LONG_WIDTH__")?,
        &long_long_width,
    )?;
    define(
        &mut text,
        &ByteString::from_bytes(b"__LLONG_WIDTH__")?,
        &long_long_width,
    )?;
    define_value!(
        b"__SIZEOF_SHORT__",
        decimal::unsigned(u64::from(FundamentalTypeSizeForTarget(
            kShort.r#type,
            target
        )))
    );
    define_value!(
        b"__SIZEOF_INT__",
        decimal::unsigned(u64::from(FundamentalTypeSizeForTarget(kInt.r#type, target)))
    );
    define_value!(
        b"__SIZEOF_LONG__",
        decimal::unsigned(u64::from(layout.long_bytes))
    );
    define_value!(
        b"__SIZEOF_LONG_LONG__",
        decimal::unsigned(u64::from(FundamentalTypeSizeForTarget(
            kLongLong.r#type,
            target
        )))
    );
    Ok(text)
}

// One independent owner per C++ local static, registered at first use.
static PREDEFINES: [RwLock<Option<ByteString>>; 6] = [const { RwLock::new(None) }; 6];
static INITIALIZATION: [Mutex<()>; 6] = [const { Mutex::new(()) }; 6];

/// The host calls this once for a registered cache tag at process teardown.
extern "C" fn drop_predefines(tag: *mut std::ffi::c_void) {
    let mut slot = PREDEFINES[tag as usize]
        .write()
        .unwrap_or_else(|p| p.into_inner());
    drop(slot.take());
}

pub fn target_integer_predefines(target: Target) -> Result<IntegerPredefines, StringError> {
    let (tag, canonical) = if target_model::is_i386(target) {
        (0, Target::I386Linux)
    } else if target_model::is_wasm(target) {
        if target == Target::Wasm64 {
            (5, Target::Wasm64)
        } else {
            (1, Target::Wasm32)
        }
    } else if target_model::is_darwin(target) {
        (2, Target::MacOS)
    } else if target == Target::AArch64Linux {
        (3, Target::AArch64Linux)
    } else {
        (4, Target::Linux)
    };
    let cache = &PREDEFINES[tag];
    let slot = cache.read().unwrap_or_else(|p| p.into_inner());
    if slot.is_some() {
        return Ok(IntegerPredefines(slot));
    }
    drop(slot);
    // Serialize only first demands. Once a value is published, a concurrent
    // first demand takes no write lock and cannot block nested read leases.
    let _initialize = INITIALIZATION[tag]
        .lock()
        .unwrap_or_else(|p| p.into_inner());
    let slot = cache.read().unwrap_or_else(|p| p.into_inner());
    if slot.is_some() {
        return Ok(IntegerPredefines(slot));
    }
    drop(slot);
    {
        let mut slot = cache.write().unwrap_or_else(|p| p.into_inner());
        *slot = Some(integer_predefines(canonical)?);
        crate::compat::static_destructors::register(drop_predefines, tag);
    }
    Ok(IntegerPredefines(
        cache.read().unwrap_or_else(|p| p.into_inner()),
    ))
}
