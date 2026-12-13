//! Translation of dev/src/preprocess/preprocessor_names.h.

use super::arena_h::ArenaNode;
use super::identifier_table_h::Identifier;

/// Every u8 is a valid C++ fixed-underlying role, including unnamed values.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IdentifierRole(pub u8);

impl IdentifierRole {
    pub const None: Self = Self(0);
    pub const If: Self = Self(1);
    pub const Ifdef: Self = Self(2);
    pub const Ifndef: Self = Self(3);
    pub const Elif: Self = Self(4);
    pub const Elifdef: Self = Self(5);
    pub const Elifndef: Self = Self(6);
    pub const Else: Self = Self(7);
    pub const Endif: Self = Self(8);
    pub const Include: Self = Self(9);
    pub const Embed: Self = Self(10);
    pub const Define: Self = Self(11);
    pub const Undef: Self = Self(12);
    pub const Line: Self = Self(13);
    pub const Error: Self = Self(14);
    pub const Pragma: Self = Self(15);
    pub const IncludeNext: Self = Self(16);
    pub const Warning: Self = Self(17);
    pub const Defined: Self = Self(18);
    pub const PragmaOperator: Self = Self(19);
    pub const Once: Self = Self(20);
    pub const ReservedMacroName: Self = Self(21);
    pub const VaArgs: Self = Self(0x80);
    pub const VaOpt: Self = Self(0x81);
}

pub fn RoleOf(identifier: &Identifier) -> IdentifierRole {
    IdentifierRole(identifier.role.get())
}

pub fn VariadicMacroName(identifier: &Identifier) -> bool {
    identifier.role.get() & IdentifierRole::VaArgs.0 != 0
}

pub struct PreprocessorNames<'a> {
    pub defined: ArenaNode<'a, Identifier>,
    pub va_args: ArenaNode<'a, Identifier>,
    pub pragma_operator: ArenaNode<'a, Identifier>,
    pub has_cpp_attribute: ArenaNode<'a, Identifier>,
    pub has_attribute: ArenaNode<'a, Identifier>,
    pub file: ArenaNode<'a, Identifier>,
    pub line: ArenaNode<'a, Identifier>,
    pub counter: ArenaNode<'a, Identifier>,
}
