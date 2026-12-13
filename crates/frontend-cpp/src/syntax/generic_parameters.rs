//! Translation of dev/src/syntax/generic_parameters.h.
#![forbid(unsafe_code)]
use super::ast_h::{ParameterClause, TemplateParameterList};
pub use super::parser_declarators::generic_storage::{
    HasInventedFunctionParameterSafe, HasInventedFunctionParametersSafe,
    InventFunctionParametersSafe, OwnFunctionSuffixSafe, WithFunctionParametersSafe,
};
use crate::compat::node::RefNode;
#[derive(Clone, Copy, Default)]
pub struct InventedFunctionParametersSafe<'g> {
    pub head: Option<RefNode<'g, TemplateParameterList>>,
    pub parameters: Option<RefNode<'g, ParameterClause>>,
    pub invalid_location: u32,
}

// C++ bad_alloc/string length and intern LimitError propagation.
#[derive(Debug)]
pub enum GenericParametersFailure {
    Allocation(crate::compat::BadAlloc),
    String(crate::compat::byte_string::StringError),
    Intern(super::identifier_table_h::InternError),
}
impl From<crate::compat::BadAlloc> for GenericParametersFailure {
    fn from(e: crate::compat::BadAlloc) -> Self {
        Self::Allocation(e)
    }
}
impl From<crate::compat::byte_string::StringError> for GenericParametersFailure {
    fn from(e: crate::compat::byte_string::StringError) -> Self {
        Self::String(e)
    }
}
impl From<super::identifier_table_h::InternError> for GenericParametersFailure {
    fn from(e: super::identifier_table_h::InternError) -> Self {
        Self::Intern(e)
    }
}
