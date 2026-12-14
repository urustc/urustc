//! Translation of dev/src/sema/string_literals.h.
#![forbid(unsafe_code)]

use super::fundamental_type_h::FundamentalType;
use super::target_model_h::Target;

/// `suffix` borrows the spelling storage; it is never owned by these facts.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringLiteralFacts<'a> {
    pub element: FundamentalType,
    pub numeric_escapes: bool,
    pub units: u64,
    pub suffix: &'a [u8],
}

const _: () = assert!(
    std::mem::size_of::<StringLiteralFacts<'_>>() == urc_memory::host_layout(24, 32)
        && std::mem::align_of::<StringLiteralFacts<'_>>() == 8
);

impl StringLiteralFacts<'_> {
    #[inline(always)]
    pub const fn empty() -> Self {
        Self {
            element: FundamentalType::Char,
            numeric_escapes: false,
            units: 0,
            suffix: &[],
        }
    }
}

pub use super::string_literals_cpp::{
    AnalyzeLiteralExprString, AnalyzeStringLiteral, AnalyzeStringLiteralWithMode, BuiltinNan,
    BuiltinNanPayload, BuiltinNanText, BuiltinSignalingNan, IsCharacterArrayElement,
    ReadStringCodeUnits, StringLiteralUnits,
};

pub fn CCharacterType(ty: FundamentalType, target: Target) -> FundamentalType {
    if ty == FundamentalType::WcharT {
        if target == Target::AArch64Linux {
            FundamentalType::UnsignedInt
        } else {
            FundamentalType::Int
        }
    } else if ty == FundamentalType::Char8T {
        FundamentalType::UnsignedChar
    } else if ty == FundamentalType::Char16T {
        FundamentalType::UnsignedShortInt
    } else if ty == FundamentalType::Char32T {
        FundamentalType::UnsignedInt
    } else {
        ty
    }
}

/// Borrows the original little-endian arena bytes or the caller's wide scratch.
pub enum StringCodeUnits<'a> {
    One(&'a [u8]),
    Two(&'a [[u8; 2]]),
    Four(&'a [[u8; 4]]),
    Wide(&'a [u64]),
}

const _: () =
    assert!(std::mem::size_of::<StringCodeUnits<'_>>() == 3 * std::mem::size_of::<usize>());

impl<'a> StringCodeUnits<'a> {
    pub fn empty() -> Self {
        Self::Wide(&[])
    }

    pub(super) fn from_scratch(units: &'a [u64]) -> Self {
        Self::Wide(units)
    }

    pub fn has_units(&self) -> bool {
        self.size() != 0
    }

    pub fn size(&self) -> usize {
        match self {
            Self::One(units) => units.len(),
            Self::Two(units) => units.len(),
            Self::Four(units) => units.len(),
            Self::Wide(units) => units.len(),
        }
    }

    pub fn unit(&self, index: usize) -> u64 {
        match self {
            Self::One(units) => u64::from(units[index]),
            Self::Two(units) => u64::from(u16::from_le_bytes(units[index])),
            Self::Four(units) => u64::from(u32::from_le_bytes(units[index])),
            Self::Wide(units) => units[index],
        }
    }
}
