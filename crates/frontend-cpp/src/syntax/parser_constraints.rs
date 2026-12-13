//! Translation of dev/src/syntax/parser_constraints.cpp.
#![forbid(unsafe_code)]
use super::ast_h::*;
use super::gnu_builtins_h::{GnuTrait, IsGnuTypeTransform};
use super::name_scopes_h::{NameBinding, NameCategory, ScopeRef};
use super::parser_h::{NameInfo, NameMode};
use super::parser_names::NameDeps;
use super::parser_regions_h::NestingGuard;
use super::parser_stage::{Ps, Staged, StagedParser};
use super::parser_state_h::{ParserFailure, ParserThrown};
use super::token_kind_h::TokenKind;
use crate::compat::node::{DraftVal, Node, RefNode};
use crate::compat::stage::{LiftRefNode, Speculated, StageList};
use crate::compat::zeroed::Zeroed;

/// The grammar functions of other files that this file calls (the callback
/// parameters of the raw form). Those the name grammar calls too come with
/// `NameDeps` (`primary_from_name`, `parse_expression`): each callee is
/// declared once along the chain `CommitDeps` <- `NameDeps` <-
/// `ConstraintDeps` <- a lane's `…Deps` (step K item D), so a lane's trait
/// reaches the staged name and constraint functions directly and never
/// meets two declarations of one callee.
pub(super) trait ConstraintDeps<'a, E: ParserThrown>: NameDeps<'a, E> {
    /// Parser::parse_name. `info` is the C++ out-parameter: the caller
    /// declares it, parse_name fills it.
    fn parse_name<'s>(
        this: Ps<'_, 's, 'a, E>,
        mode: NameMode,
        info: &mut NameInfo<'a>,
    ) -> Result<Option<RefNode<'s, Name>>, ParserFailure<E>>;
    /// Parser::parse_primary_expression.
    fn parse_primary_expression<'s>(
        this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
    /// Parser::parse_binary.
    fn parse_binary<'s>(
        this: Ps<'_, 's, 'a, E>,
        precedence: i32,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
    /// Parser::parse_parameter_clause.
    fn parse_parameter_clause<'s>(
        this: Ps<'_, 's, 'a, E>,
        declarator_scope: Option<ScopeRef<'a>>,
        requires_parameters: bool,
    ) -> Result<Option<RefNode<'s, ParameterClause>>, ParserFailure<E>>;
}

impl<'a, E: ParserThrown, G: ConstraintDeps<'a, E>> Staged<'a, E, G> {
    #[inline(never)]
    pub(super) fn parse_type_constraint<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<RefNode<'s, Name>>, ParserFailure<E>> {
        if !this.st().cxx20_
            || (!this.st().at_identifier(0)? && !this.st().at(TokenKind::OP_COLON2, 0)?)
        {
            return Ok(None);
        }
        if let Some(identifier) = this.st().identifier_at(0)?
            && !this.st().at(TokenKind::OP_COLON2, 1)?
            && this
                .st()
                .scopes()
                .lookup_ident(identifier, false, false)?
                .category
                != NameCategory::Concept
        {
            return Ok(None);
        }
        let name = Self::tentative::<LiftRefNode<Name>, ()>(this, |q, _| {
            let mut info = NameInfo::ZEROED;
            match G::parse_name(q, NameMode::Expression, &mut info)? {
                Some(name) if info.category == NameCategory::Concept => Ok(Speculated::Kept(name)),
                _ => Ok(Speculated::Rewound(())),
            }
        })?;
        Ok(name.kept())
    }

    #[inline(never)]
    pub(super) fn parse_concept_definition<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Decl>>, ParserFailure<E>> {
        let location = this.st().location()?;
        let mut decl = Self::node::<ConceptDecl>(&this, DeclKind::Concept, location)?;
        this.st().next();
        let Some(name) = this.st().identifier_at(0)? else {
            this.st().fail()?;
            return Ok(None);
        };
        decl.set_ident(|d| &d.name, Some(name));
        this.st().next();
        if !this.st().expect(TokenKind::OP_ASS)? {
            return Ok(None);
        }
        let constraint = G::parse_binary(this.rb(), 3)?;
        decl.set_opt_child(|d| &d.constraint, constraint);
        if constraint.is_none() || !this.st().expect(TokenKind::OP_SEMICOLON)? {
            return Ok(None);
        }
        let scope = this.st().declaration_scope();
        this.st().scopes().declare_ident(
            scope,
            name,
            NameBinding::with_category(NameCategory::Concept, false, None, false, false),
        )?;
        this.st().pending_template_.set(false);
        Ok(Some(decl.publish().upcast()))
    }

    pub(super) fn parse_constraint_operand<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let mut trait_ = GnuTrait(0);
        if !this.st().at(TokenKind::OP_COLON2, 0)?
            && (!this.st().at_identifier(0)?
                || (this.st().at_trait(&mut trait_)? && !IsGnuTypeTransform(trait_)))
        {
            return G::parse_primary_expression(this);
        }
        let start = this.st().location()?;
        let mut info = NameInfo::ZEROED;
        match G::parse_name(this.rb(), NameMode::Expression, &mut info)? {
            None => Ok(None),
            Some(name) => G::primary_from_name(this, name, &mut info, start, true),
        }
    }

    #[inline(never)]
    pub(super) fn parse_constraint_expression<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        conjunction: bool,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let Some(mut left) = (if conjunction {
            Self::parse_constraint_operand(this.rb())?
        } else {
            Self::parse_constraint_expression(this.rb(), true)?
        }) else {
            return Ok(None);
        };
        let op = if conjunction {
            TokenKind::OP_LAND
        } else {
            TokenKind::OP_LOR
        };
        while this.st().at(op, 0)? {
            let alternative = this.st().spelled_lower_at(0)?;
            this.st().next();
            let Some(right) = (if conjunction {
                Self::parse_constraint_operand(this.rb())?
            } else {
                Self::parse_constraint_expression(this.rb(), true)?
            }) else {
                return Ok(None);
            };
            let mut binary = Self::node::<BinaryExpr>(&this, ExprKind::Binary, left.location)?;
            binary.set(|b| &b.op, op);
            binary.set(|b| &b.alternative, alternative);
            binary.set_child(|b| &b.left, Some(left));
            binary.set_child(|b| &b.right, Some(right));
            left = binary.publish().upcast();
        }
        Ok(Some(left))
    }

    #[inline(never)]
    pub(super) fn parse_requires_expression<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let _nesting = NestingGuard::new(this.cells())?;
        let location = this.st().location()?;
        let mut expr = Self::node::<RequiresExpr>(&this, ExprKind::Requires, location)?;
        this.st().next();
        let outer = this.st().scopes().current();
        let saved_parameters = this.st().parameter_scope_.get();
        let saved_angle = this.st().angle_.get();
        this.st().angle_.set(false);
        let result = 'body: {
            if this.st().at(TokenKind::OP_LPAREN, 0)? {
                let Some(parameters) = G::parse_parameter_clause(this.rb(), None, true)? else {
                    break 'body None;
                };
                expr.set_ref(|e| &e.parameters, Some(parameters));
                if parameters.ellipsis || parameters.has_defaults {
                    this.st().fail()?;
                    break 'body None;
                }
                let parameter_scope = this.st().parameter_scope_.get().expect("parameter scope");
                this.st().scopes().set_current(parameter_scope);
            }
            if !this.st().expect(TokenKind::OP_LBRACE)? {
                break 'body None;
            }
            let mut requirements = StageList::<Requirement, 4>::new();
            loop {
                let mut requirement = DraftVal::<Requirement>::zeroed();
                if !Self::parse_requirement(this.rb(), &mut requirement)? {
                    break 'body None;
                }
                requirements.push(requirement)?;
                if this.st().at(TokenKind::OP_RBRACE, 0)? {
                    break;
                }
            }
            this.st().next();
            let requirements = this.arena().move_list(requirements)?;
            expr.set_list(|e| &e.requirements, requirements);
            Some(expr.publish().upcast())
        };
        this.st().angle_.set(saved_angle);
        this.st().parameter_scope_.set(saved_parameters);
        this.st().scopes().set_current(outer);
        Ok(result)
    }

    /// One requirement of a requires-expression, into the caller's record
    /// (the C++ out-parameter).
    pub(super) fn parse_requirement<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        requirement: &mut DraftVal<'s, Requirement>,
    ) -> Result<bool, ParserFailure<E>> {
        let location = this.st().location()?;
        requirement.set(|r| &r.location, location);
        if this.st().accept(TokenKind::KW_TYPENAME)? {
            requirement.set(|r| &r.kind, RequirementKind::Type);
            let mut info = NameInfo::ZEROED;
            let Some(name) = G::parse_name(this.rb(), NameMode::Type, &mut info)? else {
                return Ok(false);
            };
            name.typename_keyword.set(name.qualified());
            let mut specifier = DraftVal::<DeclSpecifier>::zeroed();
            specifier.update_tagged_head(
                |s| &s.head,
                |h| {
                    h.kind = DeclSpecKind::Name;
                    h.location = location;
                },
            );
            specifier.set_tagged_r1(|s| &s.head, Some(name));
            let mut ty = Self::draft::<TypeId>(&this)?;
            ty.set(|t| &t.location, location);
            let specifiers = this.arena().copy_drafts([specifier])?;
            ty.set_list_cell(|t| &t.specifiers, specifiers);
            requirement.set_ref(|r| &r.r#type, Some(ty.publish_ref()));
        } else if this.st().accept(TokenKind::KW_REQUIRES)? {
            requirement.set(|r| &r.kind, RequirementKind::Nested);
            let Some(expression) = G::parse_binary(this.rb(), 3)? else {
                return Ok(false);
            };
            requirement.set_child(|r| &r.expression, Some(expression));
        } else {
            let compound = this.st().accept(TokenKind::OP_LBRACE)?;
            requirement.set(
                |r| &r.kind,
                if compound {
                    RequirementKind::Compound
                } else {
                    RequirementKind::Simple
                },
            );
            let Some(expression) = G::parse_expression(this.rb())? else {
                return Ok(false);
            };
            requirement.set_child(|r| &r.expression, Some(expression));
            if compound {
                if !this.st().expect(TokenKind::OP_RBRACE)? {
                    return Ok(false);
                }
                let is_noexcept = this.st().accept(TokenKind::KW_NOEXCEPT)?;
                requirement.set(|r| &r.is_noexcept, is_noexcept);
                if this.st().accept(TokenKind::OP_ARROW)? {
                    let mut info = NameInfo::ZEROED;
                    let Some(constraint) =
                        G::parse_name(this.rb(), NameMode::Expression, &mut info)?
                    else {
                        return Ok(false);
                    };
                    requirement.set_ref(|r| &r.return_constraint, Some(constraint));
                }
            }
        }
        if !this.st().expect(TokenKind::OP_SEMICOLON)? {
            return Ok(false);
        }
        Ok(true)
    }
}
