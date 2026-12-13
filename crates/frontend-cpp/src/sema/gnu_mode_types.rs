#![forbid(unsafe_code)]
//! Translation of dev/src/sema/gnu_mode_types.cpp.
use super::analyzer_h::AnalyzerFailure;
use super::ast_types_h::{Attribute, AttributeKind, DeclSpecKind, DeclSpecifier};
use super::fundamental_type_h::{FundamentalType, FundamentalTypeSize, IsFloatingFundamental};
use super::identifier_table_h::Identifier;
use super::integral_arithmetic_h::{IntegralKind, IntegralKindOf};
use super::semantic_types_h::{Type, TypeKind};
use super::token_kind_h::TokenKind;
use crate::compat::arena_slice::ArenaSlice;
use crate::compat::node::Must as _;
use crate::compat::node::RefNode;

#[inline(never)]
pub(super) fn declaration_modes<'a>(
    mut ty: Option<&'a Type>,
    written: Option<ArenaSlice<'_, DeclSpecifier>>,
    mut attributes: Option<RefNode<'_, Attribute>>,
    mut apply: impl FnMut(
        Option<&'a Type>,
        Option<&Identifier>,
        u32,
    ) -> Result<Option<&'a Type>, AnalyzerFailure>,
) -> Result<Option<&'a Type>, AnalyzerFailure> {
    if let Some(written) = written {
        for specifier in written.as_slice() {
            if specifier.kind == DeclSpecKind::Mode {
                ty = crate::compat::cpp_try!(apply(ty, specifier.mode(), specifier.location));
            }
        }
    }
    while let Some(attribute) = attributes {
        let attribute = attribute.get();
        if attribute.kind == AttributeKind::Mode {
            ty = crate::compat::cpp_try!(apply(ty, attribute.mode(), attribute.location));
        }
        attributes = attribute.next.get();
    }
    Ok(ty)
}

#[inline(never)]
pub(super) fn select_machine_mode(
    mode: &Identifier,
    long_bytes: impl FnOnce() -> u8,
) -> Option<(FundamentalType, bool)> {
    struct Mode {
        name: &'static [u8],
        signed_type: FundamentalType,
        // Retain the source table's field even though apply_mode chooses
        // the unsigned representation from the original type's signedness.
        unsigned_type: FundamentalType,
        complex: bool,
    }
    use FundamentalType as F;
    static MODES: [Mode; 19] = [
        Mode {
            name: b"QI",
            signed_type: F::SignedChar,
            unsigned_type: F::UnsignedChar,
            complex: false,
        },
        Mode {
            name: b"HI",
            signed_type: F::ShortInt,
            unsigned_type: F::UnsignedShortInt,
            complex: false,
        },
        Mode {
            name: b"SI",
            signed_type: F::Int,
            unsigned_type: F::UnsignedInt,
            complex: false,
        },
        Mode {
            name: b"DI",
            signed_type: F::LongInt,
            unsigned_type: F::UnsignedLongInt,
            complex: false,
        },
        Mode {
            name: b"TI",
            signed_type: F::Int128,
            unsigned_type: F::UnsignedInt128,
            complex: false,
        },
        Mode {
            name: b"byte",
            signed_type: F::SignedChar,
            unsigned_type: F::UnsignedChar,
            complex: false,
        },
        Mode {
            name: b"word",
            signed_type: F::LongInt,
            unsigned_type: F::UnsignedLongInt,
            complex: false,
        },
        Mode {
            name: b"pointer",
            signed_type: F::LongInt,
            unsigned_type: F::UnsignedLongInt,
            complex: false,
        },
        Mode {
            name: b"unwind_word",
            signed_type: F::LongInt,
            unsigned_type: F::UnsignedLongInt,
            complex: false,
        },
        Mode {
            name: b"libgcc_cmp_return",
            signed_type: F::LongInt,
            unsigned_type: F::LongInt,
            complex: false,
        },
        Mode {
            name: b"HF",
            signed_type: F::Float16,
            unsigned_type: F::Float16,
            complex: false,
        },
        Mode {
            name: b"SF",
            signed_type: F::Float,
            unsigned_type: F::Float,
            complex: false,
        },
        Mode {
            name: b"DF",
            signed_type: F::Double,
            unsigned_type: F::Double,
            complex: false,
        },
        Mode {
            name: b"XF",
            signed_type: F::LongDouble,
            unsigned_type: F::LongDouble,
            complex: false,
        },
        Mode {
            name: b"TF",
            signed_type: F::Float128,
            unsigned_type: F::Float128,
            complex: false,
        },
        Mode {
            name: b"SC",
            signed_type: F::Float,
            unsigned_type: F::Float,
            complex: true,
        },
        Mode {
            name: b"DC",
            signed_type: F::Double,
            unsigned_type: F::Double,
            complex: true,
        },
        Mode {
            name: b"XC",
            signed_type: F::LongDouble,
            unsigned_type: F::LongDouble,
            complex: true,
        },
        Mode {
            name: b"TC",
            signed_type: F::Float128,
            unsigned_type: F::Float128,
            complex: true,
        },
    ];
    let mut spelling = mode.spelling_bytes();
    let length = spelling.len();
    if length > 4
        && spelling[0] == b'_'
        && spelling[1] == b'_'
        && spelling[length - 2] == b'_'
        && spelling[length - 1] == b'_'
    {
        spelling = &spelling[2..length - 2];
    }
    let mut selected = None;
    for candidate in &MODES {
        if candidate.name.len() == spelling.len() && candidate.name == spelling {
            selected = Some(candidate);
            break;
        }
    }
    let selected = selected?;
    let mut representation = selected.signed_type;
    if long_bytes() == 4 {
        if spelling.len() == 2 && spelling == b"DI" {
            representation = F::LongLongInt;
        } else if spelling.len() == 17 && spelling == b"libgcc_cmp_return" {
            representation = F::Int;
        }
    }
    Some((representation, selected.complex))
}

#[inline(never)]
pub(super) fn dependent_mode_suffix<'a>(
    written: ArenaSlice<'a, DeclSpecifier>,
) -> ArenaSlice<'a, DeclSpecifier> {
    for (i, specifier) in written.as_slice().iter().enumerate() {
        if specifier.kind == DeclSpecKind::Mode && specifier.keyword == TokenKind::KW_USING {
            return written.suffix(i as u32).must();
        }
    }
    ArenaSlice::empty()
}

pub(super) enum ModePrefix {
    Unchanged,
    AskDependence,
    Finish,
}

#[inline(never)]
pub(super) fn machine_mode_prefix(base: &Type, target: FundamentalType) -> (bool, ModePrefix) {
    let integer_mode = !IsFloatingFundamental(target);
    let prefix =
        if base.kind == TypeKind::Pointer && integer_mode && FundamentalTypeSize(target) == 8 {
            ModePrefix::Unchanged
        } else if base.kind == TypeKind::TemplateParameter {
            ModePrefix::AskDependence
        } else {
            ModePrefix::Finish
        };
    (integer_mode, prefix)
}

pub(super) enum ModeApplication {
    Concrete(FundamentalType),
    Invalid(&'static std::ffi::CStr),
}

/// Resolve a mode only after the caller has performed any required
/// dependence query. The original borrowed header does not span that query.
#[inline(never)]
pub(super) fn machine_mode_application(
    mut base: &Type,
    target: FundamentalType,
    complex_mode: bool,
    integer_mode: bool,
) -> ModeApplication {
    if complex_mode {
        if base.kind != TypeKind::Complex {
            return ModeApplication::Invalid(
                c"a complex machine mode applied to an inappropriate type",
            );
        }
        base = base.element_type().must().unqualified_type();
    }
    let mut integer = IntegralKind::new(0, false, false, false);
    let integral = base.kind == TypeKind::Fundamental
        && base.fundamental != FundamentalType::Bool
        && IntegralKindOf(base, &mut integer);
    let floating = base.kind == TypeKind::Fundamental && IsFloatingFundamental(base.fundamental);
    if if integer_mode { !integral } else { !floating } {
        return ModeApplication::Invalid(c"a scalar machine mode applied to an inappropriate type");
    }
    let mut result = target;
    if integer_mode && !integer.is_signed {
        result = match target {
            FundamentalType::SignedChar => FundamentalType::UnsignedChar,
            FundamentalType::ShortInt => FundamentalType::UnsignedShortInt,
            FundamentalType::Int => FundamentalType::UnsignedInt,
            FundamentalType::LongInt => FundamentalType::UnsignedLongInt,
            FundamentalType::Int128 => FundamentalType::UnsignedInt128,
            _ => result,
        };
    }
    ModeApplication::Concrete(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CStr;

    fn mode(s: &'static CStr) -> Identifier {
        Identifier::from_static(s, s.to_bytes().len() as u32, 0, 0, 0)
    }

    #[test]
    fn machine_mode_trims_only_paired_delimiters_and_defers_layout() {
        use FundamentalType as F;
        assert_eq!(
            select_machine_mode(&mode(c"__QI__"), || 8),
            Some((F::SignedChar, false))
        );
        assert_eq!(
            select_machine_mode(&mode(c"DI"), || 4),
            Some((F::LongLongInt, false))
        );
        assert_eq!(
            select_machine_mode(&mode(c"__libgcc_cmp_return__"), || 4),
            Some((F::Int, false))
        );
        for rejected in [c"____", c"__QI_", c"QI__", c"__unknown__"] {
            assert_eq!(
                select_machine_mode(&mode(rejected), || panic!("rejected mode queried ABI")),
                None
            );
        }
    }
}
