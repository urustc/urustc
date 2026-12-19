use super::gnu_builtins_h::{FindGnuTrait, GnuTrait, IsGnuTypeTransform};
use super::{feature_probes_h::FeatureModes, source_language_h::CEdition};
use crate::compat::byte_string::{ByteString, StringError};

const kLanguageFeatures: &[&[u8]] = &[
    b"c_atomic",
    b"cxx_access_control_sfinae",
    b"cxx_alias_templates",
    b"cxx_alignas",
    b"cxx_alignof",
    b"cxx_atomic",
    b"cxx_attributes",
    b"cxx_auto_type",
    b"cxx_constexpr",
    b"cxx_decltype",
    b"cxx_decltype_incomplete_return_types",
    b"cxx_default_function_template_args",
    b"cxx_defaulted_functions",
    b"cxx_delegating_constructors",
    b"cxx_deleted_functions",
    b"cxx_explicit_conversions",
    b"cxx_generalized_initializers",
    b"cxx_implicit_moves",
    b"cxx_inheriting_constructors",
    b"cxx_inline_namespaces",
    b"cxx_lambdas",
    b"cxx_local_type_template_args",
    b"cxx_noexcept",
    b"cxx_nonstatic_member_init",
    b"cxx_nullptr",
    b"cxx_override_control",
    b"cxx_range_for",
    b"cxx_raw_string_literals",
    b"cxx_reference_qualified_functions",
    b"cxx_rvalue_references",
    b"cxx_static_assert",
    b"cxx_strong_enums",
    b"cxx_thread_local",
    b"cxx_trailing_return",
    b"cxx_unicode_literals",
    b"cxx_unrestricted_unions",
    b"cxx_user_literals",
    b"cxx_variadic_templates",
];

fn Equals(entry: &[u8], spelling: &[u8], length: u32) -> bool {
    entry.len() == length as usize && entry == &spelling[..length as usize]
}

/// spelling supplies length readable immutable bytes. String exceptions are
/// propagated to the original caller's catch boundary as typed errors.
pub fn IsProvidedFeature(
    mut spelling: &[u8],
    mut length: u32,
    modes: &FeatureModes,
    extension: bool,
) -> Result<bool, StringError> {
    if length > 4
        && &spelling[..2] == b"__"
        && &spelling[length as usize - 2..length as usize] == b"__"
    {
        spelling = &spelling[2..];
        length -= 4;
    }
    if modes.language == 0 && length >= 4 && &spelling[..4] == b"cxx_" {
        return Ok(false);
    }
    if modes.language == 0 && length > 2 && spelling[0] == b'c' && spelling[1] == b'_' {
        const c11: &[&[u8]] = &[
            b"c_alignas",
            b"c_alignof",
            b"c_atomic",
            b"c_generic_selections",
            b"c_static_assert",
            b"c_thread_local",
        ];
        for feature in c11 {
            if Equals(feature, spelling, length) {
                return Ok(
                    modes.c_edition >= CEdition::C11 || (extension && !modes.pedantic_errors)
                );
            }
        }
        return Ok(false);
    }
    if Equals(b"cxx_exceptions", spelling, length) {
        return Ok(modes.exceptions);
    }
    if Equals(b"cxx_rtti", spelling, length) {
        return Ok(modes.rtti);
    }
    if Equals(b"gnu_asm", spelling, length) {
        return Ok(true);
    }
    if Equals(b"overloadable_unmarked", spelling, length) {
        return Ok(extension && !modes.pedantic_errors);
    }
    if Equals(b"cxx_char8_t", spelling, length)
        || Equals(b"cxx_consteval", spelling, length)
        || Equals(b"cxx_constinit", spelling, length)
    {
        return Ok(modes.language >= 20);
    }
    if Equals(b"cxx_binary_literals", spelling, length) {
        return Ok(modes.language >= 14 || (extension && !modes.pedantic_errors));
    }
    if Equals(b"cxx_init_captures", spelling, length)
        || Equals(b"cxx_variable_templates", spelling, length)
    {
        return Ok(modes.language >= 14 || (extension && !modes.pedantic_errors));
    }
    const kCxx14: &[&[u8]] = &[
        b"cxx_aggregate_nsdmi",
        b"cxx_contextual_conversions",
        b"cxx_decltype_auto",
        b"cxx_generic_lambdas",
        b"cxx_relaxed_constexpr",
        b"cxx_return_type_deduction",
    ];
    for feature in kCxx14 {
        if Equals(feature, spelling, length) {
            return Ok(modes.language >= 14);
        }
    }
    for feature in kLanguageFeatures {
        if Equals(feature, spelling, length) {
            return Ok(true);
        }
    }
    if (length > 3 && &spelling[..3] == b"is_")
        || (length > 4 && &spelling[..4] == b"has_")
        || Equals(b"underlying_type", spelling, length)
    {
        let mut trait_ =
            crate::compat::cpp_try!(ByteString::from_bytes(&spelling[..length as usize]));
        crate::compat::cpp_try!(trait_.insert_prefix(b"__"));
        let mut found = GnuTrait(0);
        return Ok(
            FindGnuTrait(trait_.as_bytes(), trait_.len() as u32, &mut found)
                && (!IsGnuTypeTransform(found) || found == GnuTrait::UnderlyingType),
        );
    }
    Ok(false)
}

struct LanguageFeature {
    name: &'static [u8],
    value: &'static [u8],
    language: u32,
}
const kLanguageMacros: &[LanguageFeature] = &[
    LanguageFeature {
        name: b"alias_templates",
        value: b"200704L",
        language: 11,
    },
    LanguageFeature {
        name: b"attributes",
        value: b"200809L",
        language: 11,
    },
    LanguageFeature {
        name: b"constexpr",
        value: b"200704L",
        language: 11,
    },
    LanguageFeature {
        name: b"decltype",
        value: b"200707L",
        language: 11,
    },
    LanguageFeature {
        name: b"delegating_constructors",
        value: b"200604L",
        language: 11,
    },
    LanguageFeature {
        name: b"inheriting_constructors",
        value: b"200802L",
        language: 11,
    },
    LanguageFeature {
        name: b"initializer_lists",
        value: b"200806L",
        language: 11,
    },
    LanguageFeature {
        name: b"lambdas",
        value: b"200907L",
        language: 11,
    },
    LanguageFeature {
        name: b"nsdmi",
        value: b"200809L",
        language: 11,
    },
    LanguageFeature {
        name: b"range_based_for",
        value: b"200907L",
        language: 11,
    },
    LanguageFeature {
        name: b"raw_strings",
        value: b"200710L",
        language: 11,
    },
    LanguageFeature {
        name: b"ref_qualifiers",
        value: b"200710L",
        language: 11,
    },
    LanguageFeature {
        name: b"rvalue_reference",
        value: b"200610L",
        language: 11,
    },
    LanguageFeature {
        name: b"rvalue_references",
        value: b"200610L",
        language: 11,
    },
    LanguageFeature {
        name: b"static_assert",
        value: b"200410L",
        language: 11,
    },
    LanguageFeature {
        name: b"threadsafe_static_init",
        value: b"200806L",
        language: 11,
    },
    LanguageFeature {
        name: b"unicode_characters",
        value: b"200704L",
        language: 11,
    },
    LanguageFeature {
        name: b"unicode_literals",
        value: b"200710L",
        language: 11,
    },
    LanguageFeature {
        name: b"user_defined_literals",
        value: b"200809L",
        language: 11,
    },
    LanguageFeature {
        name: b"variadic_templates",
        value: b"200704L",
        language: 11,
    },
    LanguageFeature {
        name: b"aggregate_nsdmi",
        value: b"201304L",
        language: 14,
    },
    LanguageFeature {
        name: b"binary_literals",
        value: b"201304L",
        language: 14,
    },
    LanguageFeature {
        name: b"constexpr",
        value: b"201304L",
        language: 14,
    },
    LanguageFeature {
        name: b"decltype_auto",
        value: b"201304L",
        language: 14,
    },
    LanguageFeature {
        name: b"digit_separators",
        value: b"201309L",
        language: 14,
    },
    LanguageFeature {
        name: b"generic_lambdas",
        value: b"201304L",
        language: 14,
    },
    LanguageFeature {
        name: b"init_captures",
        value: b"201304L",
        language: 14,
    },
    LanguageFeature {
        name: b"return_type_deduction",
        value: b"201304L",
        language: 14,
    },
    LanguageFeature {
        name: b"sized_deallocation",
        value: b"201309L",
        language: 14,
    },
    LanguageFeature {
        name: b"variable_templates",
        value: b"201304L",
        language: 14,
    },
    LanguageFeature {
        name: b"aggregate_bases",
        value: b"201603L",
        language: 17,
    },
    LanguageFeature {
        name: b"capture_star_this",
        value: b"201603L",
        language: 17,
    },
    LanguageFeature {
        name: b"constexpr",
        value: b"201603L",
        language: 17,
    },
    LanguageFeature {
        name: b"deduction_guides",
        value: b"201703L",
        language: 17,
    },
    LanguageFeature {
        name: b"enumerator_attributes",
        value: b"201411L",
        language: 17,
    },
    LanguageFeature {
        name: b"namespace_attributes",
        value: b"201411L",
        language: 17,
    },
    LanguageFeature {
        name: b"hex_float",
        value: b"201603L",
        language: 17,
    },
    LanguageFeature {
        name: b"fold_expressions",
        value: b"201603L",
        language: 17,
    },
    LanguageFeature {
        name: b"guaranteed_copy_elision",
        value: b"201606L",
        language: 17,
    },
    LanguageFeature {
        name: b"if_constexpr",
        value: b"201606L",
        language: 17,
    },
    LanguageFeature {
        name: b"inline_variables",
        value: b"201606L",
        language: 17,
    },
    LanguageFeature {
        name: b"nested_namespace_definitions",
        value: b"201411L",
        language: 17,
    },
    LanguageFeature {
        name: b"noexcept_function_type",
        value: b"201510L",
        language: 17,
    },
    LanguageFeature {
        name: b"nontype_template_args",
        value: b"201411L",
        language: 17,
    },
    LanguageFeature {
        name: b"nontype_template_parameter_auto",
        value: b"201606L",
        language: 17,
    },
    LanguageFeature {
        name: b"range_based_for",
        value: b"201603L",
        language: 17,
    },
    LanguageFeature {
        name: b"static_assert",
        value: b"201411L",
        language: 17,
    },
    LanguageFeature {
        name: b"structured_bindings",
        value: b"201606L",
        language: 17,
    },
    LanguageFeature {
        name: b"template_auto",
        value: b"201606L",
        language: 17,
    },
    LanguageFeature {
        name: b"template_template_args",
        value: b"201611L",
        language: 17,
    },
    LanguageFeature {
        name: b"variadic_using",
        value: b"201611L",
        language: 17,
    },
    LanguageFeature {
        name: b"char8_t",
        value: b"202207L",
        language: 20,
    },
    LanguageFeature {
        name: b"concepts",
        value: b"201907L",
        language: 20,
    },
    LanguageFeature {
        name: b"consteval",
        value: b"201811L",
        language: 20,
    },
    LanguageFeature {
        name: b"constexpr_dynamic_alloc",
        value: b"201907L",
        language: 20,
    },
    LanguageFeature {
        name: b"constinit",
        value: b"201907L",
        language: 20,
    },
    LanguageFeature {
        name: b"impl_coroutine",
        value: b"201902L",
        language: 20,
    },
    LanguageFeature {
        name: b"impl_three_way_comparison",
        value: b"201907L",
        language: 20,
    },
    LanguageFeature {
        name: b"using_enum",
        value: b"201907L",
        language: 20,
    },
    LanguageFeature {
        name: b"explicit_this_parameter",
        value: b"202110L",
        language: 23,
    },
    LanguageFeature {
        name: b"auto_cast",
        value: b"202110L",
        language: 23,
    },
    LanguageFeature {
        name: b"concepts",
        value: b"202002L",
        language: 23,
    },
];

pub fn LanguageFeatureMacros(modes: &FeatureModes) -> Result<ByteString, StringError> {
    let mut text = ByteString::new();
    if modes.exceptions {
        text.append(b"#define __cpp_exceptions 199711L\n")?;
    }
    if modes.rtti {
        text.append(b"#define __cpp_rtti 199711L\n")?;
    }
    for feature in kLanguageMacros {
        if feature.language > u32::from(modes.language) {
            continue;
        }
        if feature.language > 11 {
            let mut line = ByteString::from_bytes(b"#undef __cpp_")?;
            line.append(feature.name)?;
            line.push_back(b'\n')?;
            text.append(line.as_bytes())?;
        }
        let mut line = ByteString::from_bytes(b"#define __cpp_")?;
        line.append(feature.name)?;
        line.push_back(b' ')?;
        line.append(feature.value)?;
        line.push_back(b'\n')?;
        text.append(line.as_bytes())?;
    }
    Ok(text)
}
pub fn IsLanguageFeatureMacro(spelling: &[u8], length: u32) -> bool {
    if length < 7 || &spelling[..6] != b"__cpp_" {
        return false;
    }
    if Equals(b"exceptions", &spelling[6..], length - 6)
        || Equals(b"rtti", &spelling[6..], length - 6)
    {
        return true;
    }
    for feature in kLanguageMacros {
        if Equals(feature.name, &spelling[6..], length - 6) {
            return true;
        }
    }
    false
}
