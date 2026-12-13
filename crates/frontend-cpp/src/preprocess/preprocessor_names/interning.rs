//! Translation of dev/src/preprocess/preprocessor_names.cpp.

use super::arena_h::ArenaNode;
use super::identifier_table_h::{Identifier, IdentifierTable, InternError};
use super::preprocessor_names_h::{IdentifierRole, PreprocessorNames};
use std::ffi::CStr;

struct NamedRole {
    spelling: &'static CStr,
    role: IdentifierRole,
}

const kNamedRoles: [NamedRole; 25] = [
    NamedRole {
        spelling: c"if",
        role: IdentifierRole::If,
    },
    NamedRole {
        spelling: c"ifdef",
        role: IdentifierRole::Ifdef,
    },
    NamedRole {
        spelling: c"ifndef",
        role: IdentifierRole::Ifndef,
    },
    NamedRole {
        spelling: c"elif",
        role: IdentifierRole::Elif,
    },
    NamedRole {
        spelling: c"else",
        role: IdentifierRole::Else,
    },
    NamedRole {
        spelling: c"endif",
        role: IdentifierRole::Endif,
    },
    NamedRole {
        spelling: c"include",
        role: IdentifierRole::Include,
    },
    NamedRole {
        spelling: c"define",
        role: IdentifierRole::Define,
    },
    NamedRole {
        spelling: c"undef",
        role: IdentifierRole::Undef,
    },
    NamedRole {
        spelling: c"line",
        role: IdentifierRole::Line,
    },
    NamedRole {
        spelling: c"error",
        role: IdentifierRole::Error,
    },
    NamedRole {
        spelling: c"pragma",
        role: IdentifierRole::Pragma,
    },
    NamedRole {
        spelling: c"include_next",
        role: IdentifierRole::IncludeNext,
    },
    NamedRole {
        spelling: c"warning",
        role: IdentifierRole::Warning,
    },
    NamedRole {
        spelling: c"defined",
        role: IdentifierRole::Defined,
    },
    NamedRole {
        spelling: c"__VA_ARGS__",
        role: IdentifierRole::VaArgs,
    },
    NamedRole {
        spelling: c"__VA_OPT__",
        role: IdentifierRole::VaOpt,
    },
    NamedRole {
        spelling: c"_Pragma",
        role: IdentifierRole::PragmaOperator,
    },
    NamedRole {
        spelling: c"once",
        role: IdentifierRole::Once,
    },
    NamedRole {
        spelling: c"__cplusplus",
        role: IdentifierRole::ReservedMacroName,
    },
    NamedRole {
        spelling: c"__DATE__",
        role: IdentifierRole::ReservedMacroName,
    },
    NamedRole {
        spelling: c"__FILE__",
        role: IdentifierRole::ReservedMacroName,
    },
    NamedRole {
        spelling: c"__LINE__",
        role: IdentifierRole::ReservedMacroName,
    },
    NamedRole {
        spelling: c"__STDC_HOSTED__",
        role: IdentifierRole::ReservedMacroName,
    },
    NamedRole {
        spelling: c"__TIME__",
        role: IdentifierRole::ReservedMacroName,
    },
];

fn Intern<'a>(
    identifiers: &IdentifierTable<'a>,
    spelling: &CStr,
) -> Result<ArenaNode<'a, Identifier>, InternError> {
    identifiers.intern_node(spelling.to_bytes())
}

impl<'a> PreprocessorNames<'a> {
    pub fn new(identifiers: &IdentifierTable<'a>, c_source: bool) -> Result<Self, InternError> {
        for named in &kNamedRoles {
            let identifier =
                crate::compat::cpp_try!(identifiers.intern_bytes(named.spelling.to_bytes()));
            // A failure later in construction retains the published roles.
            identifier.role.set(named.role.0);
        }
        // Keep these eight demands sequential, including repeated existing
        // lookups; failure does not reset the table.
        if c_source {
            crate::compat::cpp_try!(Intern(identifiers, c"elifdef"))
                .role
                .set(IdentifierRole::Elifdef.0);
            crate::compat::cpp_try!(Intern(identifiers, c"elifndef"))
                .role
                .set(IdentifierRole::Elifndef.0);
            crate::compat::cpp_try!(Intern(identifiers, c"embed"))
                .role
                .set(IdentifierRole::Embed.0);
        }
        let defined = crate::compat::cpp_try!(Intern(identifiers, c"defined"));
        let va_args = crate::compat::cpp_try!(Intern(identifiers, c"__VA_ARGS__"));
        let pragma_operator = crate::compat::cpp_try!(Intern(identifiers, c"_Pragma"));
        let has_cpp_attribute =
            crate::compat::cpp_try!(Intern(identifiers, c"__has_cpp_attribute"));
        let has_attribute = crate::compat::cpp_try!(Intern(identifiers, c"__has_attribute"));
        let file = crate::compat::cpp_try!(Intern(identifiers, c"__FILE__"));
        let line = crate::compat::cpp_try!(Intern(identifiers, c"__LINE__"));
        let counter = crate::compat::cpp_try!(Intern(identifiers, c"__COUNTER__"));
        Ok(Self {
            defined,
            va_args,
            pragma_operator,
            has_cpp_attribute,
            has_attribute,
            file,
            line,
            counter,
        })
    }
}
