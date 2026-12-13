//! Translation of dev/src/syntax/parser_c_expressions.cpp.
#![forbid(unsafe_code)]
use super::ast_expressions_h::GenericAssociation;
use super::ast_h::*;
use super::parser_expressions::ExpressionDeps;
use super::parser_h::DeclContext;
use super::parser_h::DeclaratorMode;
use super::parser_h::TypeIdContext;
use super::parser_stage::StagedParser;
use super::parser_stage::{Ps, Staged};
use super::parser_state_h::{ParserFailure, ParserThrown};
use super::source_language_h::CEdition;
use super::token_kind_h::TokenKind;
use crate::compat::node::DraftVal;
use crate::compat::node::{Node, RefNode};
use crate::compat::zeroed::Zeroed;

/// The grammar functions of other files that this file calls (the callback
/// parameters of the raw form), beyond those of the `ExpressionDeps` chain
/// (`CommitDeps` <- `NameDeps` <- `ConstraintDeps` <- `ExpressionDeps`), which this file
/// reaches as `G::f` (and the staged name and constraint functions as
/// `Self::f`).
pub(super) trait CExpressionDeps<'a, E: ParserThrown>: ExpressionDeps<'a, E> {
    /// Parser::parse_declaration (lane D2; the agreed signature: the context and
    /// the leading attributes, contract 5.2).
    fn parse_declaration<'s>(
        this: Ps<'_, 's, 'a, E>,
        context: DeclContext,
        leading: Option<RefNode<'s, Attribute>>,
    ) -> Result<Option<Node<'s, Decl>>, ParserFailure<E>>;
}

impl<'a, E: ParserThrown, G: CExpressionDeps<'a, E>> Staged<'a, E, G> {
    #[inline(never)]
    pub(super) fn parse_generic_selection<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let token = this.st().tok(0)?;
        this.require_c_extension_token(&token, CEdition::C11, c"_Generic is a C11 extension")?;
        let location = this.st().location()?;
        // The record is requested before its children (C++ make, then the
        // parse), as the raw slot was.
        let mut expr = Self::generic_selection(&this, location)?;
        this.st().next();
        if !this.st().expect(TokenKind::OP_LPAREN)? {
            return Ok(None);
        }
        let control = G::parse_assignment_expression(this.rb())?;
        expr.sub_mut(|g| &g.base_)
            .set_opt_child(|s| &s.control, control);
        if control.is_none() || !this.st().expect(TokenKind::OP_COMMA)? {
            return Ok(None);
        }
        let complete = this.cells().generic_associations_.with_records(
            |rows| -> Result<_, ParserFailure<E>> {
                loop {
                    let r#type = if !this.st().accept(TokenKind::KW_DEFAULT)? {
                        let Some(r#type) = G::parse_type_id(
                            this.rb(),
                            DeclaratorMode::Abstract,
                            false,
                            TypeIdContext::CGenericAssociation,
                        )?
                        else {
                            return Ok(false);
                        };
                        Some(r#type)
                    } else {
                        None
                    };
                    if !this.st().expect(TokenKind::OP_COLON)? {
                        return Ok(false);
                    }
                    let Some(value) = G::parse_assignment_expression(this.rb())? else {
                        return Ok(false);
                    };
                    let mut row = DraftVal::<GenericAssociation>::zeroed();
                    row.set_ref(|a| &a.r#type, r#type);
                    row.set_opt_child(|a| &a.expression, Some(value));
                    rows.push(row)?;
                    if !this.st().accept(TokenKind::OP_COMMA)? {
                        break;
                    }
                }
                if !this.st().expect(TokenKind::OP_RPAREN)? {
                    return Ok(false);
                }
                let list = rows.take(&mut this.arena())?;
                expr.set_list(|g| &g.associations, list);
                Ok(true)
            },
        )?;
        if !complete {
            return Ok(None);
        }
        Ok(Some(expr.publish().upcast().upcast()))
    }

    #[inline(never)]
    pub(super) fn parse_choose_expression<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let location = this.st().location()?;
        let mut expr = Self::choose_selection(&this, location)?;
        this.st().next();
        if !this.st().expect(TokenKind::OP_LPAREN)? {
            return Ok(None);
        }
        let control = G::parse_assignment_expression(this.rb())?;
        expr.sub_mut(|c| &c.base_)
            .set_opt_child(|s| &s.control, control);
        if control.is_none() || !this.st().expect(TokenKind::OP_COMMA)? {
            return Ok(None);
        }
        let then_expr = G::parse_assignment_expression(this.rb())?;
        expr.set_opt_child(|c| &c.then_expr, then_expr);
        if then_expr.is_none() || !this.st().expect(TokenKind::OP_COMMA)? {
            return Ok(None);
        }
        let else_expr = G::parse_assignment_expression(this.rb())?;
        expr.set_opt_child(|c| &c.else_expr, else_expr);
        if else_expr.is_none() || !this.st().expect(TokenKind::OP_RPAREN)? {
            return Ok(None);
        }
        Ok(Some(expr.publish().upcast().upcast()))
    }
}
