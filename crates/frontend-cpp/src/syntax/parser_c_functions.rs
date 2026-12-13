//! Translation of dev/src/syntax/parser_c_functions.cpp.
use super::ast_h::*;
use super::parse_token_stream_h::{ParseError, ParseTokenFailure};
use super::parser_h::Parser;
use super::parser_state_h::{ParserFailure, ParserThrown};
use super::pointer_map_h::PointerMap;
use super::token_kind_h::TokenKind;
use crate::compat::node::RefNode;

fn declarator_name(mut part: Option<RefNode<'_, Declarator>>) -> Option<RefNode<'_, Name>> {
    while let Some(declarator) = part {
        if let Some(name) = declarator.get().name.get() {
            return Some(name);
        }
        part = declarator.get().nested.get();
    }
    None
}

impl<E: ParserThrown> Parser<'_, E> {
    #[inline(never)]
    pub(super) fn start_c_identifier_parameter(this: &Self) -> Result<bool, ParserFailure<E>> {
        if !this.state.at_identifier(0)?
            || !(this.state.at(TokenKind::OP_COMMA, 1)?
                || this.state.at(TokenKind::OP_RPAREN, 1)?)
        {
            this.state.fail()?;
            return Ok(false);
        }
        Ok(true)
    }
}

impl<'a, E: ParserThrown, G: super::parser_declarations::DeclarationDeps<'a, E>>
    super::parser_stage::Staged<'a, E, G>
{
    /// The declaration list of a C function definition. Each declaration
    /// and its identifier-list clause are in the same parser region.
    #[inline(never)]
    pub(super) fn parse_c_parameter_declarations_with<'s>(
        mut this: super::parser_stage::Ps<'_, 's, 'a, E>,
        slots: Option<super::parser_declarations::CIdentifierSlots<'s>>,
    ) -> Result<bool, ParserFailure<E>> {
        use super::parser_stage::StagedParser as _;
        use crate::compat::node::Must as _;
        let Some(mut slots) = slots else {
            return Ok(true);
        };
        if this.st().at(TokenKind::OP_SEMICOLON, 0)? {
            return Ok(true);
        }
        let missing_declaration =
            c"a C identifier-list definition requires a declaration for each parameter";
        if this.st().at(TokenKind::OP_LBRACE, 0)? {
            if !this.c_before_c99_ {
                this.require_gnu_c_extension(
                    slots.view()[0].get().must().location,
                    missing_declaration,
                )?;
            }
            return Ok(true);
        }
        let mut positions = PointerMap::new();
        for (index, parameter) in slots.view().iter().enumerate() {
            let parameter = parameter.get().must();
            let name = declarator_name(parameter.declarator.get()).must();
            let identifier = name.last_component().identifier_ptr();
            if positions.find(identifier.cast()) != PointerMap::kMissing {
                return Err(ParseTokenFailure::Parse(ParseError::new(
                    name.location,
                    c"duplicate name in a C identifier list",
                )?)
                .into());
            }
            positions.set(identifier.cast(), index as u32)?;
        }
        let function = this.st().function_scope_.get();
        let outer = this.st().scopes().enter(function.must());
        let mut declared = crate::compat::bit_vector::BitVector::new();
        declared.resize(slots.view().len(), false)?;
        let mut parsed = true;
        while !this.st().at(TokenKind::OP_LBRACE, 0)? {
            let declaration =
                Self::parse_declaration(this.rb(), super::parser_h::DeclContext::CParameter, None)?;
            this.st().function_scope_.set(function);
            let Some(source) = declaration else {
                parsed = false;
                break;
            };
            let Some(simple) = source.downcast::<SimpleDecl>() else {
                parsed = false;
                break;
            };
            let mut attribute = simple.get().attributes.get();
            while let Some(current) = attribute {
                if current.kind == AttributeKind::Alignas && !current.gnu {
                    return Err(ParseTokenFailure::Parse(ParseError::new(
                        current.location,
                        c"an alignment specifier on a parameter",
                    )?)
                    .into());
                }
                attribute = Self::attribute_next(&this, current);
            }
            if simple.declarators.is_empty() {
                parsed = false;
            }
            for (declarator_index, init) in simple.declarators.iter().enumerate() {
                let declarator = init.declarator.get().must();
                if declarator.c_prototype_star {
                    return Err(ParseTokenFailure::Parse(ParseError::new(
                        declarator.location,
                        c"[*] is allowed only in C function prototype scope",
                    )?)
                    .into());
                }
                let index = match declarator_name(Some(declarator)) {
                    Some(name) => positions.find(name.last_component().identifier_ptr().cast()),
                    None => PointerMap::kMissing,
                };
                if index == PointerMap::kMissing
                    || declared.get(index as usize)
                    || !init.initializer.is_null()
                {
                    parsed = false;
                    break;
                }
                declared.set(index as usize, true);
                slots.install(index as usize, simple, declarator_index);
            }
            if !parsed {
                break;
            }
        }
        this.st().scopes().set_current(outer);
        this.st().function_scope_.set(function);
        if !parsed {
            this.st().fail()?;
        } else if !this.c_before_c99_ {
            for (index, parameter) in slots.view().iter().enumerate() {
                if !declared.get(index) {
                    this.require_gnu_c_extension(
                        parameter.get().must().location,
                        missing_declaration,
                    )?;
                }
            }
        }
        Ok(parsed)
    }
}
