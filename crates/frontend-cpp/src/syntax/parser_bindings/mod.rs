//! Bind calls between the mapped parser files and enter the translation unit.
#![forbid(unsafe_code)]
use super::*;
use ast_h::*;
use macro_expander_h::ExpansionFailure;
use name_scopes_h::ScopeRef;
use parser_h::*;
use parser_state_h::ParserFailure;
use token_kind_h::TokenKind;
pub(super) mod staged;

pub fn parse_unit<'a, 'env, 'tu>(
    u: &mut syntax_unit_h::SyntaxUnit<'a, 'env, 'tu>,
) -> Result<bool, syntax_unit_h::SyntaxUnitFailure> {
    u.parse(&mut parser_stage::parse_root)
}
