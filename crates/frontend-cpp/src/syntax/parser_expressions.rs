//! Translation of dev/src/syntax/parser_expressions.cpp.
#![forbid(unsafe_code)]
use super::ast_h::*;
use super::gnu_builtins_h::GnuTrait;
use super::gnu_builtins_h::GnuTraitArity;
use super::gnu_builtins_h::IsGnuTypeTransform;
use super::gnu_builtins_h::ProvidedBuiltinVersion;
use super::gnu_names_h::GnuNames;
use super::identifier_table_h::Identifier;
use super::name_scopes_h::NameBinding;
use super::name_scopes_h::NameCategory;
use super::name_scopes_h::ScopeKind;
use super::parse_token_stream_h::kQuietSystemToken;
use super::parse_token_stream_h::{ParseError, ParseToken, ParseTokenFailure, ParseTokenKind};
use super::parse_token_stream_h::{kFirstShiftHalf, kSecondShiftHalf, kStringLiteral};
use super::parser_constraints::ConstraintDeps;
use super::parser_h::CAlignment;
use super::parser_h::DeclaratorMode;
use super::parser_h::NameInfo;
use super::parser_h::NameMode;
use super::parser_h::Parser;
use super::parser_h::TypeIdContext;
use super::parser_names;
use super::parser_regions_h::{CExtensionScope, NestingGuard};
use super::parser_stage::Kinded;
use super::parser_stage::StagedParser;
use super::parser_stage::{AttributeChain, Ps, Staged};
use super::parser_state_h::FunctionBodySyntaxScope;
use super::parser_state_h::{ParserFailure, ParserThrown};
use super::scratch_list_h::NodeFrame;
use super::source_language_h::CEdition;
use super::token_kind_h::IsAlternativeSpelling;
use super::token_kind_h::IsAssignmentOperator;
use super::token_kind_h::TokenKind;
use crate::compat::arena_slice::ArenaSlice;
use crate::compat::node::DraftNode;
use crate::compat::node::DraftVal;
use crate::compat::node::Must as _;
use crate::compat::node::OptRef;
use crate::compat::node::{Node, RefNode};
use crate::compat::stage::StageList;
use crate::compat::stage::{LiftRefNode, LiftVal, Speculated};
use crate::compat::vector;
use crate::compat::zeroed::Zeroed;
use std::mem::MaybeUninit;
use std::ptr;

/// The grammar functions of other files that this file calls (the callback
/// parameters of the raw form), beyond those of the `ConstraintDeps` chain
/// (`CommitDeps` <- `NameDeps` <- `ConstraintDeps`), which this file
/// reaches as `G::f` (and the staged name and constraint functions as
/// `Self::f`).
pub(super) trait ExpressionDeps<'a, E: ParserThrown>: ConstraintDeps<'a, E> {
    /// Parser::parse_initializer_clause (lane E1).
    fn parse_initializer_clause<'s>(
        this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
    /// Parser::parse_conditional_expression (lane E1).
    fn parse_conditional_expression<'s>(
        this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
    /// Parser::parse_cast_expression (lane E1).
    fn parse_cast_expression<'s>(
        this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
    /// Parser::continue_expression (lane E1).
    fn continue_expression<'s>(
        this: Ps<'_, 's, 'a, E>,
        primary: Node<'s, Expr>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
    /// Parser::parse_typeof_operand (lane E1).
    fn parse_typeof_operand<'s>(
        this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
    /// Parser::parse_left_fold (lane E1).
    fn parse_left_fold<'s>(
        this: Ps<'_, 's, 'a, E>,
        start: u32,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
    /// Parser::parse_fold_rest (lane E1).
    fn parse_fold_rest<'s>(
        this: Ps<'_, 's, 'a, E>,
        start: u32,
        left: Option<Node<'s, Expr>>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
    /// Parser::parse_builtin_trait (lane E2).
    fn parse_builtin_trait<'s>(
        this: Ps<'_, 's, 'a, E>,
        r#trait: GnuTrait,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
    /// Parser::parse_postfix_expression (lane E2).
    fn parse_postfix_expression<'s>(
        this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
    /// Parser::parse_postfix_suffixes (lane E2).
    fn parse_postfix_suffixes<'s>(
        this: Ps<'_, 's, 'a, E>,
        expr: Node<'s, Expr>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
    /// Parser::parse_new (lane E2).
    fn parse_new<'s>(this: Ps<'_, 's, 'a, E>) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
    /// Parser::parse_delete (lane E2).
    fn parse_delete<'s>(
        this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
    /// Parser::parse_type_trait (lane E2).
    fn parse_type_trait<'s>(
        this: Ps<'_, 's, 'a, E>,
        keyword: TokenKind,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
    /// Parser::parse_braced_init_list (lane E2).
    fn parse_braced_init_list<'s>(
        this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, BracedInitList>>, ParserFailure<E>>;
    /// Parser::parse_expression_list (lane E2; the agreed signature: the frame
    /// parameter, contract 5.2).
    fn parse_expression_list<'s>(
        this: Ps<'_, 's, 'a, E>,
        list: &mut NodeFrame<'_, 's, Expr>,
        close: TokenKind,
    ) -> Result<bool, ParserFailure<E>>;
    /// Parser::collect_attribute_specifiers (lane S; the agreed signature: the
    /// accumulator, contract 5.2 and 6.6). C++ `collect_attributes` is
    /// `!this.st().at_attribute(0)? || G::collect_attribute_specifiers(..)?`.
    fn collect_attribute_specifiers<'s>(
        this: Ps<'_, 's, 'a, E>,
        list: &mut AttributeChain<'s>,
        standard: Option<&mut bool>,
        alignment: CAlignment,
    ) -> Result<bool, ParserFailure<E>>;
    /// Parser::parse_compound_statement (lane T).
    fn parse_compound_statement<'s>(
        this: Ps<'_, 's, 'a, E>,
        new_scope: bool,
    ) -> Result<Option<Node<'s, CompoundStmt>>, ParserFailure<E>>;
    /// Parser::parse_initializer (lane D2).
    fn parse_initializer<'s>(
        this: Ps<'_, 's, 'a, E>,
        allow_parenthesized: bool,
    ) -> Result<Option<RefNode<'s, Initializer>>, ParserFailure<E>>;
    /// Parser::parse_template_parameter_clause (lane D2).
    fn parse_template_parameter_clause<'s>(
        this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<RefNode<'s, TemplateParameterList>>, ParserFailure<E>>;
    /// Parser::coroutine_operator (lane T).
    fn coroutine_operator<'s>(
        this: Ps<'_, 's, 'a, E>,
        keyword: Option<&'a Identifier>,
    ) -> Result<bool, ParserFailure<E>>;
    /// Parser::coroutine_operation (lane T).
    fn coroutine_operation<'s>(
        this: Ps<'_, 's, 'a, E>,
        kind: TokenKind,
        operand: Option<Node<'s, Expr>>,
        location: u32,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
    /// Parser::parenthesized_from_name (lane E1).
    fn parenthesized_from_name<'s>(
        this: Ps<'_, 's, 'a, E>,
        start: u32,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
    /// Parser::parse_sizeof_operand (lane E1). The three out-parameters
    /// are the C++'s.
    fn parse_sizeof_operand<'s>(
        this: Ps<'_, 's, 'a, E>,
        r#type: &mut Option<RefNode<'s, TypeId>>,
        operand: &mut Option<Node<'s, Expr>>,
        parenthesized: &mut bool,
        function_types: bool,
    ) -> Result<bool, ParserFailure<E>>;
    /// Parser::parse_lambda (lane E2).
    fn parse_lambda<'s>(
        this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
    /// Parser::parse_generic_selection (lane E2, parser_c_expressions.cpp).
    fn parse_generic_selection<'s>(
        this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
    /// Parser::parse_choose_expression (lane E2, parser_c_expressions.cpp).
    fn parse_choose_expression<'s>(
        this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
    /// Parser::local_label (lane T): the label a name denotes in the
    /// innermost `__label__` scope that declares it, or the name.
    fn local_label<'s>(this: &Ps<'_, 's, 'a, E>, name: &'a Identifier) -> &'a Identifier;
    /// Parser::parse_throw_types (lane D1's staged form).
    fn parse_throw_types<'s>(
        this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<ArenaSlice<'s, OptRef<TypeId>>>, ParserFailure<E>>;
}

// ---- Lane E1: parser_expressions_cpp.rs up to parse_typeof_operand ----

const kLogicalOrPrecedence: i32 = 3;

fn CompoundStorage(token: &ParseToken) -> u8 {
    if token.kind != ParseTokenKind::Simple {
        return 0;
    }
    match token.simple {
        TokenKind::KW_STATIC => FunctionalCastExpr::Static,
        TokenKind::KW_THREAD_LOCAL => FunctionalCastExpr::ThreadLocal,
        TokenKind::KW_REGISTER => FunctionalCastExpr::Register,
        TokenKind::KW_CONSTEXPR => FunctionalCastExpr::Constexpr,
        _ => 0,
    }
}

impl<'a, E: ParserThrown, G: ExpressionDeps<'a, E>> Staged<'a, E, G> {
    pub(super) fn parse_conditional_expression<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let left = Self::parse_binary(this.rb(), kLogicalOrPrecedence)?;
        if let Some(condition) = left
            && this.st().at(TokenKind::OP_QMARK, 0)?
        {
            return Self::conditional_after(this, condition);
        }
        Ok(left)
    }

    pub(super) fn conditional_after<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        condition: Node<'s, Expr>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let mut expr =
            Self::node::<ConditionalExpr>(&this, ExprKind::Conditional, condition.location)?;
        this.st().next();
        expr.set_child(|e| &e.condition, Some(condition));
        if this.st().c_source_ && this.st().at(TokenKind::OP_COLON, 0)? {
            if !this.in_c_extension_.get() {
                let location = this.st().location()?;
                this.require_gnu_c_extension(
                    location,
                    c"omitting the middle operand of ?: is a GNU C extension",
                )?;
            }
            // then_expr stays null.
        } else {
            let Some(then_expr) = Self::parse_expression(this.rb())? else {
                return Ok(None);
            };
            expr.set_child(|e| &e.then_expr, Some(then_expr));
        }
        if !this.st().expect(TokenKind::OP_COLON)? {
            return Ok(None);
        }
        let Some(else_expr) = Self::parse_assignment_expression(this.rb())? else {
            return Ok(None);
        };
        expr.set_child(|e| &e.else_expr, Some(else_expr));
        Ok(Some(expr.publish().upcast()))
    }

    /// The rest of a right or binary fold after its pattern (`left`, never
    /// null: the C++ reads its kind first).
    pub(super) fn parse_fold_rest<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        start: u32,
        left: Option<Node<'s, Expr>>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let left = left.must();
        if matches!(
            left.kind,
            ExprKind::Binary | ExprKind::Assign | ExprKind::Conditional | ExprKind::Throw
        ) {
            this.st().fail()?;
            return Ok(None);
        }
        let mut fold = Self::node::<FoldExpr>(&this, ExprKind::Fold, start)?;
        let mut op = TokenKind::OP_COMMA;
        let mut width = 1;
        if this.binary_precedence(&mut op, &mut width)? == 0 {
            op = this.st().tok(0)?.simple;
        }
        fold.set(|f| &f.op, op);
        fold.set_child(|f| &f.pattern, Some(left));
        fold.set(|f| &f.right, true);
        for _ in 0..width.wrapping_add(1) {
            this.st().next();
        }
        if !this.st().at(TokenKind::OP_RPAREN, 0)? {
            let mut second = TokenKind::OP_COMMA;
            let mut second_width = 1;
            if this.binary_precedence(&mut second, &mut second_width)? == 0 {
                second = this.st().tok(0)?.simple;
            }
            if second != op {
                this.st().fail()?;
                return Ok(None);
            }
            for _ in 0..second_width {
                this.st().next();
            }
            let Some(operand) = Self::parse_cast_expression(this.rb())? else {
                return Ok(None);
            };
            fold.set_child(|f| &f.init, Some(operand));
        }
        if !this.st().expect(TokenKind::OP_RPAREN)? {
            return Ok(None);
        }
        if !this.st().cxx17_ {
            this.require_cxx_extension(start, 17, c"fold expressions are a C++17 extension", true)?;
        }
        Ok(Some(fold.publish().upcast()))
    }

    pub(super) fn parse_left_fold<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        start: u32,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let mut fold = Self::node::<FoldExpr>(&this, ExprKind::Fold, start)?;
        this.st().next();
        this.st().next();
        let mut op = TokenKind::OP_COMMA;
        let mut width = 1;
        if this.binary_precedence(&mut op, &mut width)? == 0 {
            op = this.st().tok(0)?.simple;
        }
        fold.set(|f| &f.op, op);
        fold.set(|f| &f.right, false);
        for _ in 0..width {
            this.st().next();
        }
        let pattern = Self::parse_cast_expression(this.rb())?;
        fold.set_child(|f| &f.pattern, pattern);
        if pattern.is_none() || !this.st().expect(TokenKind::OP_RPAREN)? {
            return Ok(None);
        }
        if !this.st().cxx17_ {
            this.require_cxx_extension(start, 17, c"fold expressions are a C++17 extension", true)?;
        }
        Ok(Some(fold.publish().upcast()))
    }

    /// Parser::at_compound_literal: whether the parenthesized type-id just
    /// parsed starts a compound literal.
    pub(super) fn at_compound_literal<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        r#type: RefNode<'s, TypeId>,
    ) -> Result<bool, ParserFailure<E>> {
        if this.st().c_source_ {
            return this.st().at(TokenKind::OP_LBRACE, 1);
        }
        let declarator = r#type.get().declarator.get();
        Ok(this.st().hosted_
            && this.st().at(TokenKind::OP_LBRACE, 1)?
            && declarator.is_none_or(|declarator| {
                declarator.pointers.is_empty()
                    && declarator.nested.is_null()
                    && declarator.suffixes.is_empty()
            }))
    }

    /// A C23 compound literal with storage-class specifiers, from its `(`.
    pub(super) fn parse_c_compound_literal<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        start: u32,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        this.st().next();
        let token = this.st().tok(0)?;
        this.require_c_extension_token(
            &token,
            CEdition::C23,
            c"compound literal storage-class specifiers require C23",
        )?;
        let mut storage = 0;
        loop {
            let specifier = CompoundStorage(&this.st().tok(0)?);
            if specifier == 0 {
                break;
            }
            if storage & specifier != 0 {
                let location = this.st().location()?;
                return Err(ParseTokenFailure::Parse(ParseError::new(
                    location,
                    c"duplicate compound literal storage-class specifier",
                )?)
                .into());
            }
            storage |= specifier;
            this.st().next();
        }
        let saved_angle = this.st().angle_.get();
        this.st().angle_.set(false);
        let ty = G::parse_type_id(
            this.rb(),
            DeclaratorMode::Abstract,
            true,
            TypeIdContext::General,
        )?;
        this.st().angle_.set(saved_angle);
        let Some(ty) = ty else {
            return Ok(None);
        };
        if !this.st().at(TokenKind::OP_RPAREN, 0)? || !Self::at_compound_literal(this.rb(), ty)? {
            return Err(ParseTokenFailure::Parse(ParseError::new(
                start,
                c"storage-class specifiers require a compound literal",
            )?)
            .into());
        }
        let Some(literal) = Self::compound_literal(this.rb(), ty, start, storage)? else {
            // C++ parse_postfix_suffixes(nullptr): it reads the next token
            // and returns the null expression (a postfix operator there
            // dereferences it: undefined).
            this.st().tok(0)?;
            return Ok(None);
        };
        G::parse_postfix_suffixes(this, literal)
    }

    /// A compound literal (or the GNU C++ one) whose parenthesized type-id
    /// was parsed, from the `)` before its braced list.
    #[inline(never)]
    pub(super) fn compound_literal<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        r#type: RefNode<'s, TypeId>,
        start: u32,
        storage: u8,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        if this.c_before_c99_ {
            let token = this.st().tok(1)?;
            this.require_c_extension_token(
                &token,
                CEdition::C99,
                c"compound literals require C99",
            )?;
        }
        this.st().next();
        let mut literal = Self::node::<FunctionalCastExpr>(&this, ExprKind::FunctionalCast, start)?;
        if this.c_before_c99_ {
            let token = this.st().tok(0)?;
            let quiet = this.quiet_c_extensions(&token);
            literal.set(|l| &l.base_.quiet_c_extensions, quiet);
        }
        literal.set(|l| &l.compound_storage, storage);
        // The type-id's own specifier list (the C++ copies the handle).
        literal.set_list(
            |l| &l.r#type,
            ArenaSlice::from_list_link_cell(&r#type.get().specifiers),
        );
        if this.st().c_source_ {
            literal.set_ref(|l| &l.compound_type, Some(r#type));
        }
        let braced = G::parse_braced_init_list(this.rb())?;
        literal.set_child(|l| &l.braced, braced);
        Ok(braced.map(|_| literal.publish().upcast()))
    }

    #[inline(never)]
    pub(super) fn parse_expression<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let left = Self::parse_assignment_expression(this.rb())?;
        Self::finish_expression(this, left)
    }

    /// The comma operators after the expression `left`.
    pub(super) fn finish_expression<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        mut left: Option<Node<'s, Expr>>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        while let Some(first) = left
            && this.st().at(TokenKind::OP_COMMA, 0)?
            && !this.st().at(TokenKind::OP_DOTS, 1)?
        {
            let mut comma = Self::node::<BinaryExpr>(&this, ExprKind::Binary, first.location)?;
            comma.set(|b| &b.op, TokenKind::OP_COMMA);
            this.st().next();
            comma.set_child(|b| &b.left, Some(first));
            let right = Self::parse_assignment_expression(this.rb())?;
            comma.set_child(|b| &b.right, right);
            if right.is_none() {
                return Ok(None);
            }
            left = Some(comma.publish().upcast());
        }
        Ok(left)
    }

    pub(super) fn parse_initializer_clause<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        if this.st().at(TokenKind::OP_LBRACE, 0)? {
            return Ok(G::parse_braced_init_list(this)?.map(Node::upcast));
        }
        Self::parse_assignment_expression(this)
    }

    /// An expression whose primary expression was parsed.
    #[inline(never)]
    pub(super) fn continue_expression<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        primary: Node<'s, Expr>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let left = Self::continue_assignment_expression(this.rb(), primary)?;
        Self::finish_expression(this, left)
    }

    #[inline(never)]
    pub(super) fn parse_assignment_expression<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let (token, identifier) = this.st().tokens().tok_ident(0)?;
        if token.is(TokenKind::KW_THROW) {
            let allocation_location = this.st().location()?;
            let mut expr = Self::node::<ThrowExpr>(&this, ExprKind::Throw, allocation_location)?;
            this.st().next();
            if this.at_cast_operand_start()? || this.st().at(TokenKind::KW_CO_YIELD, 0)? {
                let Some(operand) = Self::parse_assignment_expression(this.rb())? else {
                    return Ok(None);
                };
                expr.set_child(|e| &e.operand, Some(operand));
            }
            return Ok(Some(expr.publish().upcast()));
        }
        if Self::is_coroutine_keyword(this.rb(), &token, identifier, TokenKind::KW_CO_YIELD, 1)? {
            let start = this.st().location()?;
            this.st().next();
            let operand = if this.st().at(TokenKind::OP_LBRACE, 0)? {
                G::parse_braced_init_list(this.rb())?.map(Node::upcast)
            } else {
                Self::parse_assignment_expression(this.rb())?
            };
            return match operand {
                None => Ok(None),
                Some(operand) => {
                    G::coroutine_operation(this, TokenKind::KW_CO_YIELD, Some(operand), start)
                }
            };
        }
        let left = Self::parse_binary(this.rb(), kLogicalOrPrecedence)?;
        Self::finish_assignment_expression(this, left)
    }

    /// Parser::is_coroutine_keyword: `token`, the copy of the next token, is
    /// `kind`, or (hosted) the identifier `coroutine_keywords_[index]` when
    /// it names the coroutine operator here. `identifier` is the token's
    /// (`tok_ident`), compared by address.
    #[inline(always)]
    fn is_coroutine_keyword<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        token: &ParseToken,
        identifier: Option<&'a Identifier>,
        kind: TokenKind,
        index: usize,
    ) -> Result<bool, ParserFailure<E>> {
        if token.is(kind) {
            return Ok(true);
        }
        if !this.st().hosted_ {
            return Ok(false);
        }
        match identifier {
            Some(identifier)
                if std::ptr::eq(identifier, this.st().coroutine_keyword_idents()[index]) =>
            {
                G::coroutine_operator(this, Some(identifier))
            }
            _ => Ok(false),
        }
    }

    /// The conditional or assignment operator after the expression `left`.
    pub(super) fn finish_assignment_expression<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        left: Option<Node<'s, Expr>>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let Some(left) = left else {
            return Ok(None);
        };
        if this.st().at(TokenKind::OP_QMARK, 0)? {
            return Self::conditional_after(this, left);
        }
        if this.st().tok(0)?.kind == ParseTokenKind::Simple
            && IsAssignmentOperator(this.st().tok(0)?.simple)
            && !this.st().at(TokenKind::OP_DOTS, 1)?
        {
            let mut expr = Self::node::<BinaryExpr>(&this, ExprKind::Assign, left.location)?;
            let op = this.st().tok(0)?.simple;
            expr.set(|b| &b.op, op);
            let alternative = this.st().spelled_alternative_at(0)?;
            expr.set(|b| &b.alternative, alternative);
            this.st().next();
            expr.set_child(|b| &b.left, Some(left));
            let right = Self::parse_initializer_clause(this.rb())?;
            expr.set_child(|b| &b.right, right);
            return Ok(right.map(|_| expr.publish().upcast()));
        }
        Ok(Some(left))
    }

    pub(super) fn parse_binary<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        min_precedence: i32,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let Some(left) = Self::parse_cast_expression(this.rb())? else {
            return Ok(None);
        };
        Self::parse_binary_rest(this, left, min_precedence)
    }

    /// The binary operators of at least `min_precedence` after `left`.
    pub(super) fn parse_binary_rest<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        mut left: Node<'s, Expr>,
        min_precedence: i32,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        loop {
            let mut op = TokenKind::OP_COMMA;
            let mut width = 1;
            let precedence = this.binary_precedence(&mut op, &mut width)?;
            if precedence == 0
                || precedence < min_precedence
                || this.st().at(TokenKind::OP_DOTS, width)?
            {
                return Ok(Some(left));
            }
            let mut expr = Self::node::<BinaryExpr>(&this, ExprKind::Binary, left.location)?;
            expr.set(|b| &b.op, op);
            let alternative = this.st().spelled_alternative_at(0)?;
            expr.set(|b| &b.alternative, alternative);
            for _ in 0..width {
                this.st().next();
            }
            expr.set_child(|b| &b.left, Some(left));
            let right = Self::parse_binary(this.rb(), precedence + 1)?;
            expr.set_child(|b| &b.right, right);
            let Some(_) = right else {
                return Ok(None);
            };
            left = expr.publish().upcast();
        }
    }

    /// An assignment expression whose primary expression was parsed.
    pub(super) fn continue_assignment_expression<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        primary: Node<'s, Expr>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let Some(postfix) = G::parse_postfix_suffixes(this.rb(), primary)? else {
            return Ok(None);
        };
        let left = Self::parse_binary_rest(this.rb(), postfix, kLogicalOrPrecedence)?;
        Self::finish_assignment_expression(this, left)
    }

    pub(super) fn parse_cast_expression<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let _nesting = NestingGuard::new(this.cells())?;
        if this.at_c_extension()? {
            this.consume_c_extensions()?;
            let _extension = CExtensionScope::new(&this.host().in_c_extension_);
            let expr = Self::parse_cast_expression(this.rb())?;
            if let Some(expr) = expr {
                expr.explicit_c_extension.set(true);
            }
            return Ok(expr);
        }
        if this.st().at(TokenKind::OP_LPAREN, 0)? {
            return Self::parse_parenthesized_or_cast(this);
        }
        Self::parse_unary_expression(this)
    }

    /// A `(` that starts a parenthesized expression, a cast or a compound
    /// literal.
    pub(super) fn parse_parenthesized_or_cast<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let start = this.st().location()?;
        if this.st().at_name_identifier(1)?
            || (this.st().at(TokenKind::OP_COLON2, 1)? && this.st().at_identifier(2)?)
        {
            let Some(expr) = Self::parenthesized_from_name(this.rb(), start)? else {
                return Ok(None);
            };
            if expr.kind == ExprKind::Cast {
                return Ok(Some(expr));
            }
            return G::parse_postfix_suffixes(this, expr);
        }
        if this.st().c_source_ && CompoundStorage(&this.st().tok(1)?) != 0 {
            return Self::parse_c_compound_literal(this, start);
        }
        if this.at_type_specifier_start(1)? {
            // Kept with `true` for a compound literal, `false` for a cast;
            // Rewound with abandoning_lists_ as the C++ read it in the
            // guard's scope.
            let reading = Self::tentative::<(LiftRefNode<TypeId>, LiftVal<bool>), bool>(
                this.rb(),
                |mut q, _| {
                    q.st().next();
                    let saved_angle = q.st().angle_.get();
                    q.st().angle_.set(false);
                    let r#type = G::parse_type_id(
                        q.rb(),
                        DeclaratorMode::Abstract,
                        false,
                        TypeIdContext::General,
                    )?;
                    q.st().angle_.set(saved_angle);
                    if let Some(r#type) = r#type
                        && q.st().at(TokenKind::OP_RPAREN, 0)?
                        && Self::at_compound_literal(q.rb(), r#type)?
                    {
                        return Ok(Speculated::Kept((r#type, true)));
                    }
                    if let Some(r#type) = r#type
                        && q.st().accept(TokenKind::OP_RPAREN)?
                        && q.at_cast_operand_start()?
                    {
                        return Ok(Speculated::Kept((r#type, false)));
                    }
                    Ok(Speculated::Rewound(q.st().abandoning_lists_.get()))
                },
            )?;
            match reading {
                Speculated::Kept((r#type, true)) => {
                    let Some(literal) = Self::compound_literal(this.rb(), r#type, start, 0)? else {
                        // C++ parse_postfix_suffixes(nullptr), as in
                        // parse_c_compound_literal.
                        this.st().tok(0)?;
                        return Ok(None);
                    };
                    return G::parse_postfix_suffixes(this, literal);
                }
                Speculated::Kept((r#type, false)) => {
                    let mut cast = Self::node::<CastExpr>(&this, ExprKind::Cast, start)?;
                    cast.set(|c| &c.cast, TokenKind::OP_LPAREN);
                    cast.set_ref(|c| &c.r#type, Some(r#type));
                    let operand = Self::parse_cast_expression(this.rb())?;
                    cast.set_child(|c| &c.operand, operand);
                    return Ok(operand.map(|_| cast.publish().upcast()));
                }
                Speculated::Rewound(true) => return Ok(None),
                Speculated::Rewound(false) => {}
            }
        }
        Self::parse_unary_expression(this)
    }

    pub(super) fn parse_unary_expression<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let (token, identifier) = this.st().tokens().tok_ident(0)?;
        if Self::is_coroutine_keyword(this.rb(), &token, identifier, TokenKind::KW_CO_AWAIT, 0)? {
            this.st().next();
            let Some(operand) = Self::parse_cast_expression(this.rb())? else {
                return Ok(None);
            };
            return G::coroutine_operation(
                this,
                TokenKind::KW_CO_AWAIT,
                Some(operand),
                token.location,
            );
        }
        let part = match identifier {
            Some(identifier) => this.st().gnu_names_.kind(identifier),
            None => 0,
        };
        if part == GnuNames::kRealPart || part == GnuNames::kImagPart {
            let mut expr =
                Self::node::<BuiltinTraitExpr>(&this, ExprKind::BuiltinTrait, token.location)?;
            expr.set(
                |e| &e.r#trait,
                if part == GnuNames::kRealPart {
                    GnuTrait::RealPart
                } else {
                    GnuTrait::ImagPart
                },
            );
            this.st().next();
            let operand = Self::parse_cast_expression(this.rb())?;
            expr.set_child(|e| &e.operand, operand);
            return Ok(operand.map(|_| expr.publish().upcast()));
        }
        if token.kind != ParseTokenKind::Simple {
            return G::parse_postfix_expression(this);
        }
        match token.simple {
            TokenKind::OP_INC
            | TokenKind::OP_DEC
            | TokenKind::OP_STAR
            | TokenKind::OP_AMP
            | TokenKind::OP_PLUS
            | TokenKind::OP_MINUS
            | TokenKind::OP_LNOT
            | TokenKind::OP_COMPL => {
                let mut expr = Self::node::<UnaryExpr>(&this, ExprKind::Unary, token.location)?;
                expr.set(|e| &e.op, token.simple);
                // The spelling of the copied token: the stream has not moved.
                let alternative = this.st().spelled_alternative_at(0)?;
                expr.set(|e| &e.alternative, alternative);
                this.st().next();
                let operand = Self::parse_cast_expression(this.rb())?;
                expr.set_child(|e| &e.operand, operand);
                Ok(operand.map(|_| expr.publish().upcast()))
            }
            TokenKind::KW_SIZEOF => Self::parse_sizeof(this),
            TokenKind::KW_ALIGNOF | TokenKind::KW_NOEXCEPT => {
                G::parse_type_trait(this, token.simple)
            }
            TokenKind::KW_NEW => G::parse_new(this),
            TokenKind::KW_DELETE => G::parse_delete(this),
            TokenKind::OP_COLON2 => {
                if this.st().at(TokenKind::KW_NEW, 1)? {
                    return G::parse_new(this);
                }
                if this.st().at(TokenKind::KW_DELETE, 1)? {
                    return G::parse_delete(this);
                }
                G::parse_postfix_expression(this)
            }
            _ => G::parse_postfix_expression(this),
        }
    }

    pub(super) fn parse_sizeof<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let allocation_location = this.st().location()?;
        let mut expr = Self::node::<SizeofExpr>(&this, ExprKind::Sizeof, allocation_location)?;
        this.st().next();
        if this.st().accept(TokenKind::OP_DOTS)? {
            // At the sizeof's location (the C++ reads the head make wrote).
            let mut pack =
                Self::node::<SizeofPackExpr>(&this, ExprKind::SizeofPack, allocation_location)?;
            if !this.st().expect(TokenKind::OP_LPAREN)? {
                this.st().fail()?;
                return Ok(None);
            }
            let Some(identifier) = this.st().identifier_at(0)? else {
                this.st().fail()?;
                return Ok(None);
            };
            pack.set_ident(|p| &p.pack, Some(identifier));
            this.st().next();
            return Ok(if this.st().expect(TokenKind::OP_RPAREN)? {
                Some(pack.publish().upcast())
            } else {
                None
            });
        }
        let mut r#type = None;
        let mut operand = None;
        let mut parenthesized = false;
        if !Self::parse_sizeof_operand(
            this.rb(),
            &mut r#type,
            &mut operand,
            &mut parenthesized,
            false,
        )? {
            return Ok(None);
        }
        expr.set_ref(|e| &e.r#type, r#type);
        expr.set_child(|e| &e.operand, operand);
        expr.set(|e| &e.parenthesized, parenthesized);
        Ok(Some(expr.publish().upcast()))
    }

    /// The operand of `typeof`/`typeof_unqual` (C23, GNU), as a
    /// BuiltinTraitExpr.
    #[inline(never)]
    pub(super) fn parse_typeof_operand<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let allocation_location = this.st().location()?;
        let mut expr =
            Self::node::<BuiltinTraitExpr>(&this, ExprKind::BuiltinTrait, allocation_location)?;
        let r#trait = if this.st().at(TokenKind::KW_TYPEOF_UNQUAL, 0)? {
            GnuTrait::TypeofUnqualOperand
        } else {
            GnuTrait::TypeofOperand
        };
        expr.set(|e| &e.r#trait, r#trait);
        this.st().next();
        let mut r#type = None;
        let mut operand = None;
        let mut parenthesized = false;
        if !Self::parse_sizeof_operand(
            this.rb(),
            &mut r#type,
            &mut operand,
            &mut parenthesized,
            true,
        )? {
            return Ok(None);
        }
        expr.set_child(|e| &e.operand, operand);
        if let Some(r#type) = r#type {
            // C++ copy_array(&type, 1): one request of one pointer-sized
            // element, as copy_records makes it.
            let mut element = DraftVal::<OptRef<TypeId>>::zeroed();
            element.set_ref(|e| e, Some(r#type));
            let types = this.arena().copy_drafts([element])?;
            expr.set_opt_ref_list(|e| &e.types, types);
        }
        Ok(Some(expr.publish().upcast()))
    }

    /// Parser::parenthesized_from_name: a `(` and a name: a cast or a
    /// compound literal of a named type, a fold, or a parenthesized
    /// expression (the ParenExpr requested before its operand, as the C++
    /// makes it, and linked only with it).
    pub(super) fn parenthesized_from_name<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        start: u32,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        this.st().next();
        let saved_angle = this.st().angle_.get();
        this.st().angle_.set(false);
        let name_start = this.st().location()?;
        let mut info = NameInfo::ZEROED;
        let Some(name) = G::parse_name(this.rb(), NameMode::Expression, &mut info)? else {
            return Ok(None);
        };
        if parser_names::is_type(this.st().lexical_hints_, &name, &info) {
            // Kept with `true` for a compound literal, `false` for a cast.
            let reading = Self::tentative_with::<
                LiftRefNode<Name>,
                (LiftRefNode<TypeId>, LiftVal<bool>),
                (),
            >(this.rb(), name, |mut q, name, _| {
                let r#type = G::parse_type_id_from_name(q.rb(), name, &info, name_start)?;
                if let Some(r#type) = r#type
                    && q.st().at(TokenKind::OP_RPAREN, 0)?
                    && Self::at_compound_literal(q.rb(), r#type)?
                {
                    return Ok(Speculated::Kept((r#type, true)));
                }
                if let Some(r#type) = r#type
                    && q.st().accept(TokenKind::OP_RPAREN)?
                    && q.at_cast_operand_start()?
                {
                    return Ok(Speculated::Kept((r#type, false)));
                }
                Ok(Speculated::Rewound(()))
            })?;
            match reading {
                Speculated::Kept((r#type, true)) => {
                    this.st().angle_.set(saved_angle);
                    return Self::compound_literal(this, r#type, start, 0);
                }
                Speculated::Kept((r#type, false)) => {
                    this.st().angle_.set(saved_angle);
                    let mut cast = Self::node::<CastExpr>(&this, ExprKind::Cast, start)?;
                    cast.set(|c| &c.cast, TokenKind::OP_LPAREN);
                    cast.set_ref(|c| &c.r#type, Some(r#type));
                    let operand = Self::parse_cast_expression(this.rb())?;
                    cast.set_child(|c| &c.operand, operand);
                    return Ok(operand.map(|_| cast.publish().upcast()));
                }
                Speculated::Rewound(()) => {}
            }
        }
        if this.st().abandoning_lists_.get() {
            return Ok(None);
        }
        let primary = G::primary_from_name(this.rb(), name, &mut info, name_start, false)?;
        let paren = Self::reserve_with_child::<ParenExpr, Expr>(&this, ExprKind::Paren, start)?;
        let inner = match primary {
            Some(primary) => Self::continue_expression(this.rb(), primary)?,
            None => None,
        };
        if let Some(inner) = inner
            && this.at_fold_operator()?
        {
            // The reserved paren is left unlinked, as the C++ leaves it.
            let fold = Self::parse_fold_rest(this.rb(), start, Some(inner))?;
            this.st().angle_.set(saved_angle);
            return Ok(fold);
        }
        this.st().angle_.set(saved_angle);
        let Some(inner) = inner else {
            return Ok(None);
        };
        if !this.st().expect(TokenKind::OP_RPAREN)? {
            return Ok(None);
        }
        Ok(Some(paren.complete(|p| &p.inner, inner).upcast()))
    }

    /// Parser::parse_sizeof_operand: a parenthesized type-id (`type`) or an
    /// expression (`operand`; a parenthesized one without its parentheses
    /// and `parenthesized` set). The three out-parameters are the C++'s.
    pub(super) fn parse_sizeof_operand<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        r#type: &mut Option<RefNode<'s, TypeId>>,
        operand: &mut Option<Node<'s, Expr>>,
        parenthesized: &mut bool,
        function_types: bool,
    ) -> Result<bool, ParserFailure<E>> {
        *r#type = None;
        *operand = None;
        *parenthesized = false;
        let delimited = function_types && this.st().c_source_;
        if delimited && !this.st().at(TokenKind::OP_LPAREN, 0)? {
            return this.st().fail();
        }
        if this.st().at(TokenKind::OP_LPAREN, 0)?
            && (this.st().at_name_identifier(1)?
                || this.st().at_gnu_decltype(1)?
                || (this.st().at(TokenKind::OP_COLON2, 1)? && this.st().at_identifier(2)?))
        {
            let start = this.st().location()?;
            this.st().next();
            let saved_angle = this.st().angle_.get();
            this.st().angle_.set(false);
            let name_start = this.st().location()?;
            let mut info = NameInfo::ZEROED;
            let Some(name) = G::parse_name(this.rb(), NameMode::Expression, &mut info)? else {
                return Ok(false);
            };
            if parser_names::is_type(this.st().lexical_hints_, &name, &info) {
                // Kept with `true` for a compound literal, `false` for the
                // type; Rewound with abandoning_lists_ as the C++ read it in
                // the guard's scope.
                let reading = Self::tentative_with::<
                    LiftRefNode<Name>,
                    (LiftRefNode<TypeId>, LiftVal<bool>),
                    bool,
                >(this.rb(), name, |mut q, name, _| {
                    let named = G::parse_type_id_from_name(q.rb(), name, &info, name_start)?;
                    if let Some(named) = named
                        && q.st().at(TokenKind::OP_RPAREN, 0)?
                        && (function_types || !Self::named_function_type(&named))
                    {
                        if q.st().c_source_
                            && !delimited
                            && Self::at_compound_literal(q.rb(), named)?
                        {
                            return Ok(Speculated::Kept((named, true)));
                        }
                        q.st().next();
                        return Ok(Speculated::Kept((named, false)));
                    }
                    Ok(Speculated::Rewound(q.st().abandoning_lists_.get()))
                })?;
                match reading {
                    Speculated::Kept((named, true)) => {
                        this.st().angle_.set(saved_angle);
                        let Some(literal) = Self::compound_literal(this.rb(), named, start, 0)?
                        else {
                            // C++ parse_postfix_suffixes(nullptr), as in
                            // parse_c_compound_literal.
                            this.st().tok(0)?;
                            return Ok(false);
                        };
                        *operand = G::parse_postfix_suffixes(this.rb(), literal)?;
                        return Ok(operand.is_some());
                    }
                    Speculated::Kept((named, false)) => {
                        this.st().angle_.set(saved_angle);
                        *r#type = Some(named);
                        return Ok(true);
                    }
                    Speculated::Rewound(true) => return Ok(false),
                    Speculated::Rewound(false) => {}
                }
            }
            let primary = G::primary_from_name(this.rb(), name, &mut info, name_start, false)?;
            if delimited {
                *operand = match primary {
                    Some(primary) => Self::continue_expression(this.rb(), primary)?,
                    None => None,
                };
                this.st().angle_.set(saved_angle);
                return Ok(operand.is_some() && this.st().expect(TokenKind::OP_RPAREN)?);
            }
            let paren = Self::reserve_with_child::<ParenExpr, Expr>(&this, ExprKind::Paren, start)?;
            let inner = match primary {
                Some(primary) => Self::continue_expression(this.rb(), primary)?,
                None => None,
            };
            this.st().angle_.set(saved_angle);
            let Some(inner) = inner else {
                return Ok(false);
            };
            if !this.st().expect(TokenKind::OP_RPAREN)? {
                return Ok(false);
            }
            let paren = paren.complete(|p| &p.inner, inner).upcast();
            let Some(suffixed) = G::parse_postfix_suffixes(this.rb(), paren)? else {
                return Ok(false);
            };
            if suffixed == paren {
                *operand = Some(inner);
                *parenthesized = true;
            } else {
                *operand = Some(suffixed);
            }
            return Ok(true);
        }
        if this.st().at(TokenKind::OP_LPAREN, 0)? {
            let start = this.st().location()?;
            if this.st().c_source_ && !delimited && CompoundStorage(&this.st().tok(1)?) != 0 {
                *operand = Self::parse_c_compound_literal(this.rb(), start)?;
                return Ok(operand.is_some());
            }
            if this.at_type_specifier_start(1)? {
                // As above, for a type-id that does not start with a name.
                let reading = Self::tentative::<(LiftRefNode<TypeId>, LiftVal<bool>), bool>(
                    this.rb(),
                    |mut q, _| {
                        q.st().next();
                        let saved_angle = q.st().angle_.get();
                        q.st().angle_.set(false);
                        let parsed = G::parse_type_id(
                            q.rb(),
                            DeclaratorMode::Abstract,
                            false,
                            TypeIdContext::General,
                        )?;
                        q.st().angle_.set(saved_angle);
                        if let Some(parsed) = parsed
                            && q.st().at(TokenKind::OP_RPAREN, 0)?
                            && (delimited || !Self::named_function_type(&parsed))
                        {
                            if q.st().c_source_
                                && !delimited
                                && Self::at_compound_literal(q.rb(), parsed)?
                            {
                                return Ok(Speculated::Kept((parsed, true)));
                            }
                            q.st().next();
                            return Ok(Speculated::Kept((parsed, false)));
                        }
                        Ok(Speculated::Rewound(q.st().abandoning_lists_.get()))
                    },
                )?;
                match reading {
                    Speculated::Kept((parsed, true)) => {
                        let Some(literal) = Self::compound_literal(this.rb(), parsed, start, 0)?
                        else {
                            // C++ parse_postfix_suffixes(nullptr), as above.
                            this.st().tok(0)?;
                            return Ok(false);
                        };
                        *operand = G::parse_postfix_suffixes(this.rb(), literal)?;
                        return Ok(operand.is_some());
                    }
                    Speculated::Kept((parsed, false)) => {
                        *r#type = Some(parsed);
                        return Ok(true);
                    }
                    Speculated::Rewound(true) => return Ok(false),
                    Speculated::Rewound(false) => {}
                }
            }
        }
        if delimited {
            this.st().next();
            let saved_angle = this.st().angle_.get();
            this.st().angle_.set(false);
            *operand = Self::parse_expression(this.rb())?;
            this.st().angle_.set(saved_angle);
            return Ok(operand.is_some() && this.st().expect(TokenKind::OP_RPAREN)?);
        }
        *operand = Self::parse_unary_expression(this.rb())?;
        let Some(expr) = *operand else {
            return Ok(false);
        };
        // The C++ tests the kind, then casts.
        if let Some(paren) = expr.downcast::<ParenExpr>() {
            *operand = Some(paren.get().inner.get());
            *parenthesized = true;
        }
        Ok(true)
    }
}

// Lane E2's functions (parser_expressions.cpp from parse_gnu_decltype_operand on).
impl<'a, E: ParserThrown, G: ExpressionDeps<'a, E>> Staged<'a, E, G> {
    pub(super) fn parse_gnu_decltype_operand<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        // The callers test at_gnu_decltype(0) first: the token is an
        // identifier (the C++ reads its identifier unchecked).
        let identifier = this.st().identifier_at(0)?.must();
        let name = this.st().gnu_names_.kind(identifier);
        if name == GnuNames::kTypeof {
            return G::parse_typeof_operand(this);
        }
        Self::parse_builtin_trait(this, GnuTrait(name.wrapping_sub(1)))
    }

    #[inline(never)]
    pub(super) fn parse_type_trait<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        keyword: TokenKind,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        // C11 `_Alignof` (and C23 `alignof`), not GNU `__alignof`: the
        // spelling's second byte (the C++ reads it unchecked).
        let c_alignof = keyword == TokenKind::KW_ALIGNOF
            && this.st().c_source_
            && this.st().tokens().spelling_at(0)?[1] != b'_';
        if c_alignof {
            let token = this.st().tok(0)?;
            this.require_c_extension_token(&token, CEdition::C11, c"_Alignof is a C11 extension")?;
        }
        let location = this.st().location()?;
        let mut expr = Self::node::<TypeTraitExpr>(&this, ExprKind::TypeTrait, location)?;
        expr.set(|e| &e.keyword, keyword);
        expr.set(|e| &e.c_standard_alignof, c_alignof);
        this.st().next();
        if !this.st().expect(TokenKind::OP_LPAREN)? {
            return Ok(None);
        }
        let saved_angle = this.st().angle_.get();
        this.st().angle_.set(false);
        let mut r#type = None;
        let mut operand = None;
        if keyword == TokenKind::KW_ALIGNOF && !this.name_starts_here()? {
            let kept = Self::tentative::<LiftRefNode<TypeId>, ()>(this.rb(), |mut q, _| {
                let parsed = G::parse_type_id(
                    q.rb(),
                    DeclaratorMode::Abstract,
                    false,
                    TypeIdContext::General,
                )?;
                if let Some(parsed) = parsed
                    && q.st().at(TokenKind::OP_RPAREN, 0)?
                {
                    return Ok(Speculated::Kept(parsed));
                }
                Ok(Speculated::Rewound(()))
            })?;
            r#type = kept.kept();
            if this.st().abandoning_lists_.get() {
                return Ok(None);
            }
        } else if (keyword == TokenKind::KW_TYPEID || keyword == TokenKind::KW_ALIGNOF)
            && this.name_starts_here()?
        {
            let start = this.st().location()?;
            let mut info = NameInfo::ZEROED;
            let Some(name) = Self::parse_name_into(this.rb(), NameMode::Expression, &mut info)?
            else {
                return Ok(None);
            };
            if super::parser_names::is_type(this.st().lexical_hints_, name.get(), &info) {
                let kept = Self::tentative_with::<LiftRefNode<Name>, LiftRefNode<TypeId>, ()>(
                    this.rb(),
                    name,
                    |mut q, name, _| {
                        let parsed = G::parse_type_id_from_name(q.rb(), name, &info, start)?;
                        if let Some(parsed) = parsed
                            && q.st().at(TokenKind::OP_RPAREN, 0)?
                            && !Self::named_function_type(parsed.get())
                        {
                            return Ok(Speculated::Kept(parsed));
                        }
                        Ok(Speculated::Rewound(()))
                    },
                )?;
                r#type = kept.kept();
                if this.st().abandoning_lists_.get() {
                    return Ok(None);
                }
            }
            if r#type.is_none() {
                operand = match Self::primary_from_name(this.rb(), name, &mut info, start, false)? {
                    Some(primary) => G::continue_expression(this.rb(), primary)?,
                    None => None,
                };
                if operand.is_none() {
                    return Ok(None);
                }
            }
        } else if keyword == TokenKind::KW_TYPEID && this.at_type_specifier_start(0)? {
            let kept = Self::tentative::<LiftRefNode<TypeId>, ()>(this.rb(), |mut q, _| {
                let parsed = G::parse_type_id(
                    q.rb(),
                    DeclaratorMode::Abstract,
                    false,
                    TypeIdContext::General,
                )?;
                if let Some(parsed) = parsed
                    && q.st().at(TokenKind::OP_RPAREN, 0)?
                    && !Self::named_function_type(parsed.get())
                {
                    return Ok(Speculated::Kept(parsed));
                }
                Ok(Speculated::Rewound(()))
            })?;
            r#type = kept.kept();
            if this.st().abandoning_lists_.get() {
                return Ok(None);
            }
        }
        if r#type.is_none() && operand.is_none() {
            operand = G::parse_expression(this.rb())?;
        }
        this.st().angle_.set(saved_angle);
        if (r#type.is_none() && operand.is_none()) || !this.st().expect(TokenKind::OP_RPAREN)? {
            return Ok(None);
        }
        if c_alignof && r#type.is_none() {
            this.require_gnu_c_extension(
                location,
                c"_Alignof applied to an expression is a GNU extension",
            )?;
        }
        expr.set_ref(|e| &e.r#type, r#type);
        expr.set_opt_child(|e| &e.operand, operand);
        Ok(Some(expr.publish().upcast()))
    }

    /// Whether a type-id names a function type through a name (C++
    /// `IsNamedFunctionType`).
    fn named_function_type(r#type: &TypeId) -> bool {
        let Some(declarator) = r#type.declarator.get() else {
            return false;
        };
        let declarator = declarator.get();
        if !declarator.pointers.is_empty()
            || declarator.nested.get().is_some()
            || declarator.suffixes.is_empty()
            || declarator.suffixes.as_slice()[0].kind != DeclaratorSuffixKind::Function
        {
            return false;
        }
        r#type
            .specifiers
            .iter()
            .any(|specifier| specifier.kind == DeclSpecKind::Name)
    }

    #[inline(never)]
    pub(super) fn parse_builtin_trait<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        r#trait: GnuTrait,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        if r#trait == GnuTrait::AddAtomic && this.st().c_source_ {
            let token = this.st().tok(0)?;
            this.require_c_extension_token(
                &token,
                CEdition::C11,
                c"the _Atomic type specifier is a C11 extension",
            )?;
        }
        if r#trait == GnuTrait::BitInt && this.st().c_source_ {
            let token = this.st().tok(0)?;
            this.require_c_extension_token(
                &token,
                CEdition::C23,
                c"the _BitInt type specifier is a C23 extension",
            )?;
        }
        let location = this.st().location()?;
        let mut expr = Self::node::<BuiltinTraitExpr>(&this, ExprKind::BuiltinTrait, location)?;
        expr.set(|e| &e.r#trait, r#trait);
        this.st().next();
        if !this.st().expect(TokenKind::OP_LPAREN)? {
            return Ok(None);
        }
        let saved_angle = this.st().angle_.get();
        this.st().angle_.set(false);
        if r#trait == GnuTrait::IntegerPack || r#trait == GnuTrait::BitInt {
            let operand = G::parse_assignment_expression(this.rb())?;
            expr.set_opt_child(|e| &e.operand, operand);
            this.st().angle_.set(saved_angle);
            if operand.is_none() || !this.st().expect(TokenKind::OP_RPAREN)? {
                return Ok(None);
            }
            return Ok(Some(expr.publish().upcast()));
        }
        if r#trait == GnuTrait::Offsetof {
            let Some(r#type) = G::parse_type_id(
                this.rb(),
                DeclaratorMode::Abstract,
                true,
                TypeIdContext::General,
            )?
            else {
                return Ok(None);
            };
            if !this.st().expect(TokenKind::OP_COMMA)? {
                return Ok(None);
            }
            let types = Self::single_type(&this, r#type)?;
            expr.set_opt_ref_list(|e| &e.types, types);
            let location = this.st().location()?;
            let mut object =
                Self::node::<BuiltinTraitExpr>(&this, ExprKind::BuiltinTrait, location)?;
            object.set(|o| &o.r#trait, GnuTrait::OffsetofBase);
            // The two nodes share the one-element list (C++
            // `object->types = expr->types`).
            object.set_opt_ref_list(|o| &o.types, types);
            let mut designator: Node<'s, Expr> = object.publish().upcast();
            let mut member = true;
            loop {
                if member {
                    if !this.st().at_identifier(0)? {
                        this.st().fail()?;
                        return Ok(None);
                    }
                    let location = this.st().location()?;
                    let mut access = Self::node::<MemberExpr>(&this, ExprKind::Member, location)?;
                    access.set(|a| &a.op, TokenKind::OP_DOT);
                    access.set_link_node(|a| &a.base, Some(designator));
                    let mut info = MaybeUninit::uninit();
                    let Some(name) = Self::parse_name(this.rb(), NameMode::Member, &mut info)?
                    else {
                        return Ok(None);
                    };
                    access.set_ref(|a| &a.member, Some(name));
                    designator = access.publish().upcast();
                } else {
                    let location = this.st().location()?;
                    let mut subscript =
                        Self::node::<SubscriptExpr>(&this, ExprKind::Subscript, location)?;
                    subscript.set_child(|s| &s.base, Some(designator));
                    this.st().next();
                    let index = G::parse_expression(this.rb())?;
                    subscript.set_opt_child(|s| &s.index, index);
                    if index.is_none() || !this.st().expect(TokenKind::OP_RSQUARE)? {
                        return Ok(None);
                    }
                    designator = subscript.publish().upcast();
                }
                if this.st().accept(TokenKind::OP_DOT)? {
                    member = true;
                } else if this.st().at(TokenKind::OP_LSQUARE, 0)? {
                    member = false;
                } else {
                    break;
                }
            }
            this.st().angle_.set(saved_angle);
            if !this.st().expect(TokenKind::OP_RPAREN)? {
                return Ok(None);
            }
            expr.set_child(|e| &e.operand, Some(designator));
            return Ok(Some(expr.publish().upcast()));
        }
        if r#trait == GnuTrait::BitCast {
            let Some(r#type) = G::parse_type_id(
                this.rb(),
                DeclaratorMode::Abstract,
                true,
                TypeIdContext::General,
            )?
            else {
                return Ok(None);
            };
            if !this.st().expect(TokenKind::OP_COMMA)? {
                return Ok(None);
            }
            let operand = G::parse_assignment_expression(this.rb())?;
            expr.set_opt_child(|e| &e.operand, operand);
            this.st().angle_.set(saved_angle);
            if operand.is_none() || !this.st().expect(TokenKind::OP_RPAREN)? {
                return Ok(None);
            }
            let types = Self::single_type(&this, r#type)?;
            expr.set_opt_ref_list(|e| &e.types, types);
            return Ok(Some(expr.publish().upcast()));
        }
        if r#trait == GnuTrait::VaArg || r#trait == GnuTrait::ConvertVector {
            let operand = G::parse_assignment_expression(this.rb())?;
            expr.set_opt_child(|e| &e.operand, operand);
            if operand.is_none() || !this.st().expect(TokenKind::OP_COMMA)? {
                return Ok(None);
            }
            let r#type = G::parse_type_id(
                this.rb(),
                DeclaratorMode::Abstract,
                true,
                TypeIdContext::General,
            )?;
            this.st().angle_.set(saved_angle);
            let Some(r#type) = r#type else {
                return Ok(None);
            };
            if !this.st().expect(TokenKind::OP_RPAREN)? {
                return Ok(None);
            }
            let types = Self::single_type(&this, r#type)?;
            expr.set_opt_ref_list(|e| &e.types, types);
            return Ok(Some(expr.publish().upcast()));
        }
        this.cells().type_ids_.with_refs(|types| {
            loop {
                let mentions = this.st().pack_mentions_.get();
                let Some(r#type) = G::parse_type_id(
                    this.rb(),
                    DeclaratorMode::Abstract,
                    true,
                    TypeIdContext::General,
                )?
                else {
                    return Ok(None);
                };
                if r#type
                    .declarator
                    .get()
                    .is_some_and(|declarator| declarator.pack.get() != PackPosition::None)
                {
                    this.st().pack_mentions_.set(mentions);
                }
                types.push(Some(r#type))?;
                if !this.st().accept(TokenKind::OP_COMMA)? {
                    break;
                }
            }
            this.st().angle_.set(saved_angle);
            let arity = GnuTraitArity(r#trait);
            if (arity != 0 && types.size() != arity) || !this.st().expect(TokenKind::OP_RPAREN)? {
                return Ok(None);
            }
            let types = types.take_opt_refs(&mut this.arena())?;
            expr.set_opt_ref_list(|e| &e.types, types);
            Ok(Some(expr.publish().upcast()))
        })
    }

    /// C++ `Slice(arena_.copy_array(&type, 1), 1)`: a one-element type list
    /// (one request of one pointer).
    #[inline(always)]
    fn single_type<'s>(
        this: &Ps<'_, 's, 'a, E>,
        r#type: RefNode<'s, TypeId>,
    ) -> Result<crate::compat::arena_slice::ArenaSlice<'s, OptRef<TypeId>>, ParserFailure<E>> {
        let mut element = DraftVal::<OptRef<TypeId>>::zeroed();
        element.set_ref(|e| e, Some(r#type));
        Ok(this.arena().copy_drafts([element])?)
    }

    #[inline(never)]
    pub(super) fn parse_new<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let location = this.st().location()?;
        let mut expr = Self::node::<NewExpr>(&this, ExprKind::New, location)?;
        let global = this.st().accept(TokenKind::OP_COLON2)?;
        expr.set(|e| &e.global, global);
        if !this.st().expect(TokenKind::KW_NEW)? {
            return Ok(None);
        }
        let saved_angle = this.st().angle_.get();
        this.st().angle_.set(false);
        let mut r#type = None;
        if this.st().at(TokenKind::OP_LPAREN, 0)? {
            let kept = Self::tentative::<LiftRefNode<TypeId>, ()>(this.rb(), |mut q, _| {
                q.st().next();
                let parsed = G::parse_type_id(
                    q.rb(),
                    DeclaratorMode::Abstract,
                    false,
                    TypeIdContext::General,
                )?;
                if let Some(parsed) = parsed
                    && q.st().accept(TokenKind::OP_RPAREN)?
                    && !q.at_type_specifier_start(0)?
                {
                    return Ok(Speculated::Kept(parsed));
                }
                Ok(Speculated::Rewound(()))
            })?;
            if let Some(kept) = kept.kept() {
                expr.set_ref(|e| &e.r#type, Some(kept));
                expr.set(|e| &e.parenthesized_type, true);
                r#type = Some(kept);
            }
            if this.st().abandoning_lists_.get() {
                return Ok(None);
            }
            if r#type.is_none() {
                this.st().next();
                expr.set(|e| &e.has_placement, true);
                let placement =
                    this.cells()
                        .exprs_
                        .with_nodes(|placement| -> Result<_, ParserFailure<E>> {
                            if !Self::parse_expression_list(
                                this.rb(),
                                placement,
                                TokenKind::OP_RPAREN,
                            )? {
                                return Ok(None);
                            }
                            Ok(Some(placement.take_opt_children(&mut this.arena())?))
                        })?;
                let Some(placement) = placement else {
                    return Ok(None);
                };
                expr.set_opt_child_list(|e| &e.placement, placement);
                if this.st().accept(TokenKind::OP_LPAREN)? {
                    r#type = G::parse_type_id(
                        this.rb(),
                        DeclaratorMode::Abstract,
                        true,
                        TypeIdContext::General,
                    )?;
                    expr.set_ref(|e| &e.r#type, r#type);
                    expr.set(|e| &e.parenthesized_type, true);
                    if r#type.is_none() || !this.st().expect(TokenKind::OP_RPAREN)? {
                        return Ok(None);
                    }
                }
            }
        }
        if r#type.is_none() {
            let Some(parsed) =
                G::parse_type_id(this.rb(), DeclaratorMode::New, true, TypeIdContext::General)?
            else {
                return Ok(None);
            };
            expr.set_ref(|e| &e.r#type, Some(parsed));
        }
        if this.st().at(TokenKind::OP_LPAREN, 0)? || this.st().at(TokenKind::OP_LBRACE, 0)? {
            let Some(initializer) = G::parse_initializer(this.rb(), true)? else {
                return Ok(None);
            };
            expr.set_ref(|e| &e.initializer, Some(initializer));
        }
        this.st().angle_.set(saved_angle);
        Ok(Some(expr.publish().upcast()))
    }

    #[inline(never)]
    pub(super) fn parse_delete<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let location = this.st().location()?;
        let mut expr = Self::node::<DeleteExpr>(&this, ExprKind::Delete, location)?;
        let global = this.st().accept(TokenKind::OP_COLON2)?;
        expr.set(|e| &e.global, global);
        if !this.st().expect(TokenKind::KW_DELETE)? {
            return Ok(None);
        }
        if this.st().at(TokenKind::OP_LSQUARE, 0)? && this.st().at(TokenKind::OP_RSQUARE, 1)? {
            expr.set(|e| &e.array, true);
            this.st().next();
            this.st().next();
        }
        let Some(operand) = G::parse_cast_expression(this.rb())? else {
            return Ok(None);
        };
        expr.set_child(|e| &e.operand, Some(operand));
        Ok(Some(expr.publish().upcast()))
    }

    /// The list of a call, a functional cast, a `new` placement or a
    /// parenthesized initializer, pushed into the caller's frame (agreed
    /// signature, contract 5.2).
    #[inline(never)]
    pub(super) fn parse_expression_list<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        list: &mut NodeFrame<'_, 's, Expr>,
        close: TokenKind,
    ) -> Result<bool, ParserFailure<E>> {
        let saved_angle = this.st().angle_.get();
        this.st().angle_.set(false);
        let mut parsed = true;
        while !this.st().at(close, 0)? {
            let mentions = this.st().pack_mentions_.get();
            let Some(mut element) = G::parse_initializer_clause(this.rb())? else {
                parsed = false;
                break;
            };
            if this.st().at(TokenKind::OP_DOTS, 0)? {
                let mut pack = Self::node::<PackExpansionExpr>(
                    &this,
                    ExprKind::PackExpansion,
                    element.location,
                )?;
                pack.set_child(|p| &p.pattern, Some(element));
                this.st().next();
                element = pack.publish().upcast();
                this.st().pack_mentions_.set(mentions);
            }
            list.push(Some(element))?;
            if !this.st().accept(TokenKind::OP_COMMA)? {
                break;
            }
        }
        this.st().angle_.set(saved_angle);
        Ok(parsed && this.st().expect(close)?)
    }

    #[inline(never)]
    pub(super) fn primary_from_name<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        name: RefNode<'s, Name>,
        info: &mut NameInfo<'a>,
        start: u32,
        constraint_operand: bool,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let typename_keyword = name.typename_keyword.get();
        let lone_decltype = !name.global
            && name.components.len() == 1
            && name.last_component().kind == NameComponentKind::Decltype;
        let functional_cast = this.st().at(TokenKind::OP_LPAREN, 0)?
            && (typename_keyword
                || lone_decltype
                || ((info.category == NameCategory::Type
                    || info.category == NameCategory::TypeTemplate)
                    && (!info.prefix_dependent
                        || info
                            .prefix_scope
                            .is_some_and(|scope| this.st().current_instantiation(scope)))));
        if functional_cast
            || (this.st().at(TokenKind::OP_LBRACE, 0)?
                && info.category != NameCategory::Concept
                && !constraint_operand)
        {
            let mut cast =
                Self::node::<FunctionalCastExpr>(&this, ExprKind::FunctionalCast, start)?;
            let mut r#type = Self::draft::<DeclSpecifier>(&this)?;
            if lone_decltype {
                r#type.update_tagged_head(
                    |s| &s.head,
                    |h| {
                        h.location = start;
                        h.kind = DeclSpecKind::Decltype;
                    },
                );
                r#type.set_tagged_n2(|s| &s.head, name.get().last_component().decltype_operand());
            } else {
                r#type.update_tagged_head(
                    |s| &s.head,
                    |h| {
                        h.location = start;
                        h.kind = DeclSpecKind::Name;
                    },
                );
                r#type.set_tagged_r1(|s| &s.head, Some(name));
            }
            cast.set_list(|c| &c.r#type, r#type.into_single_slice());
            if this.st().at(TokenKind::OP_LBRACE, 0)? {
                let Some(braced) = G::parse_braced_init_list(this.rb())? else {
                    return Ok(None);
                };
                cast.set_child(|c| &c.braced, Some(braced));
                return Ok(Some(cast.publish().upcast()));
            }
            this.st().next();
            let arguments =
                this.cells()
                    .exprs_
                    .with_nodes(|arguments| -> Result<_, ParserFailure<E>> {
                        if !Self::parse_expression_list(this.rb(), arguments, TokenKind::OP_RPAREN)?
                        {
                            return Ok(None);
                        }
                        Ok(Some(arguments.take_opt_children(&mut this.arena())?))
                    })?;
            let Some(arguments) = arguments else {
                return Ok(None);
            };
            cast.set_opt_child_list(|c| &c.arguments, arguments);
            return Ok(Some(cast.publish().upcast()));
        }
        if lone_decltype || typename_keyword {
            this.st().fail()?;
            return Ok(None);
        }
        let kind = if info.category == NameCategory::Concept {
            ExprKind::Concept
        } else {
            ExprKind::Id
        };
        let mut id = Self::node::<IdExpr>(&this, kind, start)?;
        id.set_ref(|i| &i.name, Some(name));
        Ok(Some(id.publish().upcast()))
    }

    /// The callee a call names when it is a reserved builtin the target does
    /// not provide (C++ `ReservedBuiltinCallee`): its identifier, or null.
    fn reserved_builtin_callee(
        this: &mut Ps<'_, '_, 'a, E>,
        name: &Name,
        cxx20: bool,
        c_source: bool,
        c23: bool,
    ) -> Option<&'a Identifier> {
        let components = name.components.as_slice();
        if components.len() != 1 || components[0].kind != NameComponentKind::Identifier {
            return None;
        }
        // An identifier component names its identifier (the C++ reads it
        // unchecked).
        let identifier = components[0].identifier().must();
        // C++ strncmp(spelling, "__builtin_", 10): the spelling holds no NUL.
        let spelling = identifier.spelling_bytes();
        if !spelling.starts_with(b"__builtin_") {
            return None;
        }
        if ProvidedBuiltinVersion(spelling, identifier.length(), false, cxx20, c_source, c23) == 0 {
            // The table's own reference (E2-10): one probe, on the
            // reservation path only.
            return Some(this.st().table_identifier(identifier));
        }
        None
    }

    #[inline(never)]
    pub(super) fn parse_postfix_expression<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let Some(primary) = Self::parse_primary_expression(this.rb())? else {
            return Ok(None);
        };
        Self::parse_postfix_suffixes(this, primary)
    }

    pub(super) fn parse_postfix_suffixes<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        mut expr: Node<'s, Expr>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        loop {
            let token = this.st().tok(0)?;
            if token.is(TokenKind::OP_LPAREN) {
                let name = if expr.kind == ExprKind::Id {
                    expr.cast::<IdExpr>().get().name.get()
                } else {
                    None
                };
                if this.st().hosted_
                    && this.host().reserved_call_.get().is_none()
                    && let Some(name) = name
                {
                    let (cxx20, c_source) = (this.st().cxx20_, this.st().c_source_);
                    let c23 = !this.c23_va_start_.is_null();
                    let callee =
                        Self::reserved_builtin_callee(&mut this, name.get(), cxx20, c_source, c23);
                    this.host().reserved_call_.set(callee);
                }
                let c23_va_start = !this.c23_va_start_.is_null()
                    && name.is_some_and(|name| {
                        let components = name.get().components.as_slice();
                        components.len() == 1
                            && components[0].kind == NameComponentKind::Identifier
                            && ptr::eq(components[0].identifier_ptr(), this.c23_va_start_)
                    });
                let mut call = Self::node::<CallExpr>(&this, ExprKind::Call, expr.location)?;
                call.set_link_node(|c| &c.callee, Some(expr));
                this.st().next();
                let arguments =
                    this.cells()
                        .exprs_
                        .with_nodes(|arguments| -> Result<_, ParserFailure<E>> {
                            let parsed = if c23_va_start {
                                Self::parse_c23_va_start_arguments(this.rb(), arguments)?
                            } else {
                                Self::parse_expression_list(
                                    this.rb(),
                                    arguments,
                                    TokenKind::OP_RPAREN,
                                )?
                            };
                            if !parsed {
                                return Ok(None);
                            }
                            Ok(Some(arguments.take_opt_children(&mut this.arena())?))
                        })?;
                let Some(arguments) = arguments else {
                    return Ok(None);
                };
                call.set_opt_child_list_cell(|c| &c.arguments, arguments);
                expr = call.publish().upcast();
            } else if token.is(TokenKind::OP_LSQUARE) {
                if this.st().at(TokenKind::OP_LSQUARE, 1)? {
                    this.st().fail()?;
                    return Ok(None);
                }
                let mut subscript =
                    Self::node::<SubscriptExpr>(&this, ExprKind::Subscript, expr.location)?;
                subscript.set_child(|s| &s.base, Some(expr));
                if this.c_before_c99_ {
                    let quiet = this.quiet_c_extensions(&token);
                    subscript.set(|s| &s.base_.quiet_c_extensions, quiet);
                }
                this.st().next();
                let saved_angle = this.st().angle_.get();
                this.st().angle_.set(false);
                let index = if this.st().at(TokenKind::OP_LBRACE, 0)? {
                    G::parse_braced_init_list(this.rb())?.map(Node::upcast)
                } else {
                    G::parse_expression(this.rb())?
                };
                subscript.set_opt_child(|s| &s.index, index);
                this.st().angle_.set(saved_angle);
                if index.is_none() || !this.st().expect(TokenKind::OP_RSQUARE)? {
                    return Ok(None);
                }
                expr = subscript.publish().upcast();
            } else if token.is(TokenKind::OP_DOT) || token.is(TokenKind::OP_ARROW) {
                let mut member = Self::node::<MemberExpr>(&this, ExprKind::Member, expr.location)?;
                member.set(|m| &m.op, token.simple);
                member.set_link_node(|m| &m.base, Some(expr));
                this.st().next();
                let mut info = MaybeUninit::uninit();
                let Some(name) = Self::parse_name(this.rb(), NameMode::Member, &mut info)? else {
                    return Ok(None);
                };
                member.set_ref(|m| &m.member, Some(name));
                expr = member.publish().upcast();
            } else if token.is(TokenKind::OP_INC) || token.is(TokenKind::OP_DEC) {
                let mut postfix = Self::node::<UnaryExpr>(&this, ExprKind::Postfix, expr.location)?;
                postfix.set(|u| &u.op, token.simple);
                postfix.set_child(|u| &u.operand, Some(expr));
                this.st().next();
                expr = postfix.publish().upcast();
            } else {
                return Ok(Some(expr));
            }
        }
    }

    /// The arguments of C23 `va_start`: the first, then arbitrary tokens
    /// with balanced parentheses (C23 7.16.1.4), which make no nodes.
    fn parse_c23_va_start_arguments<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        list: &mut NodeFrame<'_, 's, Expr>,
    ) -> Result<bool, ParserFailure<E>> {
        let Some(operand) = G::parse_assignment_expression(this.rb())? else {
            return Ok(false);
        };
        list.push(Some(operand))?;
        if !this.st().accept(TokenKind::OP_COMMA)? {
            return this.st().expect(TokenKind::OP_RPAREN);
        }
        let mut depth = 0u32;
        loop {
            let token = this.st().tok(0)?;
            if token.is_end() {
                return this.st().fail();
            }
            if token.is(TokenKind::OP_LPAREN) {
                depth = depth.wrapping_add(1);
            } else if token.is(TokenKind::OP_RPAREN) {
                if depth == 0 {
                    return this.st().expect(TokenKind::OP_RPAREN);
                }
                depth -= 1;
            }
            this.st().next();
        }
    }

    #[inline(never)]
    pub(super) fn parse_primary_expression<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let token = this.st().tokens().tok_payload(0)?;
        let start = token.location;
        if token.kind == ParseTokenKind::ImaginaryLiteral {
            if !this.in_c_extension_.get() && token.flags & kQuietSystemToken == 0 {
                this.require_gnu_c_extension(
                    start,
                    c"imaginary numeric literals are a GNU C extension",
                )?;
            }
            let literal = Self::imaginary_literal_expr(&this, start, &token)?;
            this.st().next();
            return Ok(Some(literal.upcast()));
        }
        if token.kind == ParseTokenKind::BitIntLiteral {
            this.require_c_extension_token(
                &token,
                CEdition::C23,
                c"wb and WB literal suffixes require C23",
            )?;
            let literal = if token.bit_int_width() > 64 {
                Self::wide_bit_int_literal_expr(&this, start, &token)?
            } else {
                Self::bit_int_literal_expr(&this, start, &token)?
            };
            this.st().next();
            return Ok(Some(literal.upcast()));
        }
        if token.is_literal() {
            if token.kind == ParseTokenKind::FloatingLiteral {
                let literal = Self::floating_literal_expr(&this, start, &token)?;
                this.st().next();
                return Ok(Some(literal.upcast()));
            }
            let literal = if let Some(value) = token.string_value() {
                Self::string_literal_expr(&this, start, &token, value)?
            } else {
                Self::literal_expr(&this, start, &token)?
            };
            this.st().next();
            return Ok(Some(literal.upcast()));
        }
        if token.is_identifier() {
            if this.st().c_source_ {
                // An identifier token names its identifier (the C++ reads it
                // unchecked), from the same token copy.
                let identifier = token.identifier().must();
                let kind = this.st().gnu_names_.kind(identifier);
                if kind == GnuNames::kCGeneric {
                    return G::parse_generic_selection(this);
                }
                if kind == GnuNames::kChooseExpr {
                    return G::parse_choose_expression(this);
                }
            }
            let mut r#trait = GnuTrait(0);
            if this.st().at_trait(&mut r#trait)? && !IsGnuTypeTransform(r#trait) {
                if r#trait != GnuTrait::ClassifyType {
                    return Self::parse_builtin_trait(this, r#trait);
                }
                let classified = Self::try_parse_classification_type(this.rb())?;
                if classified.is_some() {
                    return Ok(classified);
                }
            }
            return Self::parse_id_expression_or_cast(this);
        }
        if token.kind != ParseTokenKind::Simple {
            this.st().fail()?;
            return Ok(None);
        }
        match token.simple {
            TokenKind::KW_REQUIRES => Self::parse_requires_expression(this),
            TokenKind::OP_LAND => {
                this.st().next();
                if !this.st().at_identifier(0)? {
                    this.st().fail()?;
                    return Ok(None);
                }
                let mut expr =
                    Self::node::<LabelAddressExpr>(&this, ExprKind::LabelAddress, start)?;
                let name = this.st().identifier_at(0)?;
                expr.set_ident(|e| &e.label, name.map(|name| G::local_label(&this, name)));
                this.st().next();
                Ok(Some(expr.publish().upcast()))
            }
            TokenKind::KW_TRUE
            | TokenKind::KW_FALSE
            | TokenKind::KW_NULLPTR
            | TokenKind::KW_THIS => {
                let mut literal =
                    Self::node::<KeywordLiteralExpr>(&this, ExprKind::KeywordLiteral, start)?;
                literal.set(|l| &l.keyword, token.simple);
                this.st().next();
                Ok(Some(literal.publish().upcast()))
            }
            TokenKind::OP_LPAREN => {
                if this.st().at(TokenKind::OP_LBRACE, 1)? {
                    let mut statement =
                        Self::node::<StatementExpr>(&this, ExprKind::Statement, start)?;
                    this.st().next();
                    let saved_angle = this.st().angle_.get();
                    this.st().angle_.set(false);
                    let body = G::parse_compound_statement(this.rb(), true)?;
                    statement.set_opt_child(|s| &s.body, body);
                    this.st().angle_.set(saved_angle);
                    if body.is_none() || !this.st().expect(TokenKind::OP_RPAREN)? {
                        return Ok(None);
                    }
                    return Ok(Some(statement.publish().upcast()));
                }
                let saved_angle = this.st().angle_.get();
                this.st().angle_.set(false);
                if this.st().at(TokenKind::OP_DOTS, 1)? {
                    let fold = G::parse_left_fold(this.rb(), start)?;
                    this.st().angle_.set(saved_angle);
                    return Ok(fold);
                }
                // C++ makes the ParenExpr here, before its operand; a paren
                // whose operand fails is abandoned (the reservation dropped).
                let paren =
                    Self::reserve_with_child::<ParenExpr, Expr>(&this, ExprKind::Paren, start)?;
                this.st().next();
                let inner = G::parse_expression(this.rb())?;
                if inner.is_some() && this.at_fold_operator()? {
                    let fold = G::parse_fold_rest(this.rb(), start, inner)?;
                    this.st().angle_.set(saved_angle);
                    return Ok(fold);
                }
                this.st().angle_.set(saved_angle);
                let Some(inner) = inner else {
                    return Ok(None);
                };
                if !this.st().expect(TokenKind::OP_RPAREN)? {
                    return Ok(None);
                }
                Ok(Some(paren.complete(|e| &e.inner, inner).upcast()))
            }
            TokenKind::OP_LSQUARE => G::parse_lambda(this),
            TokenKind::OP_LBRACE => Ok(G::parse_braced_init_list(this)?.map(Node::upcast)),
            TokenKind::KW_STATIC_CAST
            | TokenKind::KW_DYNAMIC_CAST
            | TokenKind::KW_REINTERPET_CAST
            | TokenKind::KW_CONST_CAST => Self::parse_keyword_cast(this),
            TokenKind::KW_TYPEID => Self::parse_type_trait(this, TokenKind::KW_TYPEID),
            TokenKind::OP_COLON2
            | TokenKind::KW_OPERATOR
            | TokenKind::KW_DECLTYPE
            | TokenKind::KW_TYPENAME => Self::parse_id_expression_or_cast(this),
            _ => {
                if !this.st().c_source_
                    && super::parser_specifiers::is_simple_type_keyword(token.simple)
                {
                    return Self::parse_keyword_functional_cast(this);
                }
                this.st().fail()?;
                Ok(None)
            }
        }
    }

    /// C++ `TryParseClassificationType`: `__builtin_classify_type(type-id)`
    /// tried as a type, the trait expression if it is one.
    fn try_parse_classification_type<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        if !this.at_type_specifier_start(2)? {
            return Ok(None);
        }
        let start = this.st().location()?;
        let kept = Self::tentative::<LiftRefNode<TypeId>, ()>(this.rb(), |mut q, _| {
            q.st().next();
            q.st().next();
            let saved_angle = q.st().angle_.get();
            q.st().angle_.set(false);
            let r#type = G::parse_type_id(
                q.rb(),
                DeclaratorMode::Abstract,
                false,
                TypeIdContext::General,
            )?;
            q.st().angle_.set(saved_angle);
            if let Some(r#type) = r#type
                && q.st().accept(TokenKind::OP_RPAREN)?
            {
                return Ok(Speculated::Kept(r#type));
            }
            Ok(Speculated::Rewound(()))
        })?;
        let Some(r#type) = kept.kept() else {
            return Ok(None);
        };
        let mut expr = Self::node::<BuiltinTraitExpr>(&this, ExprKind::BuiltinTrait, start)?;
        expr.set(|e| &e.r#trait, GnuTrait::ClassifyType);
        let types = Self::single_type(&this, r#type)?;
        expr.set_opt_ref_list(|e| &e.types, types);
        Ok(Some(expr.publish().upcast()))
    }

    pub(super) fn parse_id_expression_or_cast<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let start = this.st().location()?;
        let typename_keyword = this.st().accept(TokenKind::KW_TYPENAME)?;
        let mut info = NameInfo::ZEROED;
        let Some(name) = Self::parse_name_into(this.rb(), NameMode::Expression, &mut info)? else {
            return Ok(None);
        };
        name.typename_keyword.set(typename_keyword);
        Self::primary_from_name(this, name, &mut info, start, false)
    }

    pub(super) fn parse_keyword_functional_cast<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let allocation_location = this.st().location()?;
        let mut cast =
            Self::node::<FunctionalCastExpr>(&this, ExprKind::FunctionalCast, allocation_location)?;
        let keywords =
            this.cells()
                .specs_
                .with_records(|keywords| -> Result<_, ParserFailure<E>> {
                    loop {
                        let token = this.st().tok(0)?;
                        if !(token.kind == ParseTokenKind::Simple
                            && super::parser_specifiers::is_simple_type_keyword(token.simple))
                        {
                            break;
                        }
                        let mut keyword = DraftVal::<DeclSpecifier>::zeroed();
                        let location = this.st().location()?;
                        keyword.update_tagged_head(
                            |s| &s.head,
                            |h| {
                                h.kind = DeclSpecKind::Keyword;
                                h.keyword = token.simple;
                                h.location = location;
                            },
                        );
                        keywords.push(keyword)?;
                        this.st().next();
                    }
                    Ok(keywords.take(&mut this.arena())?)
                })?;
        cast.set_list(|c| &c.r#type, keywords);
        if this.st().at(TokenKind::OP_LBRACE, 0)? {
            let Some(braced) = G::parse_braced_init_list(this.rb())? else {
                return Ok(None);
            };
            cast.set_child(|c| &c.braced, Some(braced));
            return Ok(Some(cast.publish().upcast()));
        }
        if !this.st().expect(TokenKind::OP_LPAREN)? {
            return Ok(None);
        }
        let arguments =
            this.cells()
                .exprs_
                .with_nodes(|arguments| -> Result<_, ParserFailure<E>> {
                    if !Self::parse_expression_list(this.rb(), arguments, TokenKind::OP_RPAREN)? {
                        return Ok(None);
                    }
                    Ok(Some(arguments.take_opt_children(&mut this.arena())?))
                })?;
        let Some(arguments) = arguments else {
            return Ok(None);
        };
        cast.set_opt_child_list(|c| &c.arguments, arguments);
        Ok(Some(cast.publish().upcast()))
    }

    pub(super) fn parse_keyword_cast<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let allocation_location = this.st().location()?;
        let mut cast = Self::node::<CastExpr>(&this, ExprKind::Cast, allocation_location)?;
        cast.set(|c| &c.cast, this.st().tok(0)?.simple);
        this.st().next();
        if !this.st().expect(TokenKind::OP_LT)? {
            return Ok(None);
        }
        let saved_angle = this.st().angle_.get();
        this.st().angle_.set(true);
        let r#type = G::parse_type_id(
            this.rb(),
            DeclaratorMode::Abstract,
            true,
            TypeIdContext::General,
        )?;
        cast.set_ref(|c| &c.r#type, r#type);
        this.st().angle_.set(false);
        let mut parsed = r#type.is_some() && this.st().at_close_angle()?;
        if parsed {
            this.st().next();
            parsed = this.st().expect(TokenKind::OP_LPAREN)?;
        }
        if parsed {
            let operand = G::parse_expression(this.rb())?;
            cast.set_opt_child(|c| &c.operand, operand);
            parsed = operand.is_some() && this.st().expect(TokenKind::OP_RPAREN)?;
        }
        this.st().angle_.set(saved_angle);
        if !parsed {
            this.st().fail()?;
            return Ok(None);
        }
        Ok(Some(cast.publish().upcast()))
    }

    /// Parser::invent_lambda_parameters: a generic lambda's invented
    /// template parameters (C++14 `auto` parameters), into the private
    /// lambda; false if the invention failed.
    fn invent_lambda_parameters<'s>(
        this: &mut Ps<'_, 's, 'a, E>,
        lambda: &mut Kinded<'s, LambdaExpr>,
        location: u32,
        parameters: Option<RefNode<'s, ParameterClause>>,
        template_parameters: &mut Option<RefNode<'s, TemplateParameterList>>,
    ) -> Result<bool, ParserFailure<E>> {
        if (!this.st().hosted_ && !this.st().cxx14_) || parameters.is_none() {
            return Ok(true);
        }
        let invented = Self::invent_function_parameters(
            this,
            parameters,
            *template_parameters,
            lambda.clause_token,
        )?;
        if invented.invalid_location != 0 {
            this.st().fail()?;
            return Ok(false);
        }
        if let Some(head) = invented.head {
            if !this.st().cxx14_ {
                this.require_cxx_extension(location, 14, c"generic lambdas require C++14", false)?;
            }
            lambda.set_ref(|l| &l.template_parameters, Some(head));
            *template_parameters = Some(head);
            lambda.set_ref(|l| &l.generic_parameters, invented.parameters);
        }
        Ok(true)
    }

    /// Parser::parse_lambda: the introducer, the optional template head and
    /// declarator, and the body, parsed now or (under speculation) skipped
    /// and queued for the region's commit.
    pub(super) fn parse_lambda<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let location = this.st().location()?;
        // The record is requested first, as C++ `make<LambdaExpr>`; it stays
        // private (no callback reaches it) until it is published below.
        let mut lambda = Self::node::<LambdaExpr>(&this, ExprKind::Lambda, location)?;
        let Some((mut flags, captures)) = Self::parse_lambda_captures(this.rb(), &mut lambda)?
        else {
            return Ok(None);
        };
        // The live conflict tracker is restored to the enclosing statement's
        // on every exit.
        let _lambda_conflicts = Self::conflict_scope(&this);
        let saved = this.st().scopes().current();
        let mut body_scope = saved;
        let saved_template = this.st().pending_template_.get();
        this.st().pending_template_.set(false);
        let mut template_parameters: Option<RefNode<'s, TemplateParameterList>> = None;
        let mut constraints: Option<DraftNode<'s, LambdaConstraints>> = None;
        if (this.st().hosted_ || this.st().cxx20_) && this.st().at(TokenKind::OP_LT, 0)? {
            body_scope = this.st().scopes().push_unnamed(ScopeKind::Template)?;
            template_parameters = G::parse_template_parameter_clause(this.rb())?;
            lambda.set_ref(|l| &l.template_parameters, template_parameters);
            let Some(explicit) = template_parameters.filter(|t| !t.get().parameters.empty()) else {
                this.st().fail()?;
                this.st().scopes().set_current(saved);
                return Ok(None);
            };
            if !this.st().cxx20_ {
                this.require_cxx_extension(
                    location,
                    20,
                    c"lambda template parameters are a C++20 extension",
                    true,
                )?;
            }
            lambda.set(
                |l| &l.explicit_template_parameter_count,
                explicit.get().parameters.len(),
            );
            if this.st().accept(TokenKind::KW_REQUIRES)? {
                let mut head = Self::draft::<LambdaConstraints>(&this)?;
                let expression = Self::parse_constraint_expression(this.rb(), false)?;
                head.set_opt_child(|c| &c.head, expression);
                if expression.is_none() {
                    return Ok(None);
                }
                constraints = Some(head);
            }
        }
        let mut attributes = AttributeChain::new();
        if this.st().at_attribute(0)? {
            let location = this.st().location()?;
            this.require_cxx_extension(
                location,
                23,
                c"front attributes on a lambda are a C++23 extension",
                true,
            )?;
            if this.st().at_attribute(0)?
                && !G::collect_attribute_specifiers(
                    this.rb(),
                    &mut attributes,
                    None,
                    CAlignment::Declaration,
                )?
            {
                return Ok(None);
            }
        }
        let clause_token = this.st().tokens().unit_position() as u32;
        lambda.set(|l| &l.clause_token, clause_token);
        if this.st().at(TokenKind::OP_LPAREN, 0)? {
            flags |= LAMBDA_HAS_DECLARATOR;
            lambda.set(|l| &l.flags, flags);
            let parameters = G::parse_parameter_clause(this.rb(), None, true)?;
            lambda.set_ref(|l| &l.parameters, parameters);
            if parameters.is_none() {
                return Ok(None);
            }
            body_scope = this.st().parameter_scope_.get().must();
            this.st().scopes().set_current(body_scope);
            if !Self::invent_lambda_parameters(
                &mut this,
                &mut lambda,
                location,
                parameters,
                &mut template_parameters,
            )? {
                return Ok(None);
            }
            if !(!this.st().at_attribute(0)?
                || G::collect_attribute_specifiers(
                    this.rb(),
                    &mut attributes,
                    None,
                    CAlignment::Declaration,
                )?)
            {
                return Ok(None);
            }
            while this.st().at(TokenKind::KW_MUTABLE, 0)?
                || this.st().at(TokenKind::KW_CONSTEXPR, 0)?
                || this.st().at(TokenKind::KW_CONSTEVAL, 0)?
            {
                let mutable_specifier = this.st().at(TokenKind::KW_MUTABLE, 0)?;
                let immediate = this.st().at(TokenKind::KW_CONSTEVAL, 0)?;
                let specifier = if mutable_specifier {
                    flags & LAMBDA_IS_MUTABLE != 0
                } else if immediate {
                    flags & LAMBDA_IS_CONSTEVAL != 0
                } else {
                    flags & LAMBDA_IS_CONSTEXPR != 0
                };
                if specifier
                    || (immediate && flags & LAMBDA_IS_CONSTEXPR != 0)
                    || (this.st().at(TokenKind::KW_CONSTEXPR, 0)?
                        && flags & LAMBDA_IS_CONSTEVAL != 0)
                {
                    this.st().fail()?;
                    return Ok(None);
                }
                flags |= if mutable_specifier {
                    LAMBDA_IS_MUTABLE
                } else if immediate {
                    LAMBDA_IS_CONSTEVAL
                } else {
                    LAMBDA_IS_CONSTEXPR
                };
                lambda.set(|l| &l.flags, flags);
                this.st().next();
            }
            if this.st().accept(TokenKind::KW_NOEXCEPT)? {
                flags |= LAMBDA_HAS_NOEXCEPT;
                lambda.set(|l| &l.flags, flags);
                if this.st().accept(TokenKind::OP_LPAREN)? {
                    let operand = G::parse_expression(this.rb())?;
                    lambda.set_opt_child(|l| &l.noexcept_operand, operand);
                    if operand.is_none() || !this.st().expect(TokenKind::OP_RPAREN)? {
                        return Ok(None);
                    }
                }
            } else if this.st().accept(TokenKind::KW_THROW)? {
                flags |= LAMBDA_HAS_THROW;
                lambda.set(|l| &l.flags, flags);
                let Some(types) = G::parse_throw_types(this.rb())? else {
                    return Ok(None);
                };
                lambda.set_opt_ref_list(|l| &l.throw_types, types);
            }
            if !(!this.st().at_attribute(0)?
                || G::collect_attribute_specifiers(
                    this.rb(),
                    &mut attributes,
                    None,
                    CAlignment::Declaration,
                )?)
            {
                return Ok(None);
            }
            if this.st().accept(TokenKind::OP_ARROW)? {
                let trailing = G::parse_type_id(
                    this.rb(),
                    DeclaratorMode::Abstract,
                    true,
                    TypeIdContext::General,
                )?;
                lambda.set_ref(|l| &l.trailing, trailing);
                if trailing.is_none() {
                    return Ok(None);
                }
            }
        }
        lambda.set_ref(|l| &l.attributes, attributes.head());
        if this.st().accept(TokenKind::KW_REQUIRES)? {
            if flags & LAMBDA_HAS_DECLARATOR == 0 || template_parameters.is_none() {
                this.st().fail()?;
                return Ok(None);
            }
            let mut record = match constraints.take() {
                Some(record) => record,
                None => Self::draft::<LambdaConstraints>(&this)?,
            };
            let expression = Self::parse_constraint_expression(this.rb(), false)?;
            record.set_opt_child(|c| &c.trailing, expression);
            if expression.is_none() {
                return Ok(None);
            }
            constraints = Some(record);
        }
        if let Some(record) = constraints {
            lambda.set_ref(|l| &l.constraints, Some(record.publish_ref()));
        }
        this.st().pending_template_.set(saved_template);
        body_scope = Self::declare_lambda_captures(this.rb(), captures, body_scope)?;
        let body_token = this.st().tokens().unit_position() as u32;
        lambda.set(|l| &l.body_token, body_token);
        if flags & LAMBDA_HAS_DECLARATOR == 0 {
            lambda.set(|l| &l.clause_token, body_token);
        }
        if this.st().speculation_.get() > 0 {
            let start = Self::lambda_start(&this);
            if !this.st().at(TokenKind::OP_LBRACE, 0)? || !this.st().skip_balanced()? {
                this.st().fail()?;
                return Ok(None);
            }
            let (lambda, late) = lambda.publish_late(|l| l);
            Self::defer_lambda(&this, start, late, body_scope)?;
            this.st().scopes().set_current(saved);
            return Ok(Some(lambda.upcast()));
        }
        this.st().scopes().enter(body_scope);
        let saved_angle = this.st().angle_.get();
        this.st().angle_.set(false);
        this.st().pending_template_.set(false);
        let body = Self::parse_lambda_body(this.rb())?;
        this.st().angle_.set(saved_angle);
        this.st().pending_template_.set(saved_template);
        this.st().scopes().set_current(saved);
        let Some(body) = body else {
            return Ok(None);
        };
        let (lambda, late) = lambda.publish_late(|l| l);
        late.fill_child(|l| &l.body, Some(body));
        Ok(Some(lambda.upcast()))
    }

    fn declare_lambda_captures<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        captures: ArenaSlice<'s, LambdaCapture>,
        mut body_scope: super::name_scopes_h::ScopeRef<'a>,
    ) -> Result<super::name_scopes_h::ScopeRef<'a>, ParserFailure<E>> {
        let before_captures = this.st().scopes().current();
        let mut captures_scope = None;
        for capture in captures.as_slice() {
            let Some(name) = capture.name.get() else {
                continue;
            };
            let scope = match captures_scope {
                Some(scope) => scope,
                None => {
                    this.st().scopes().set_current(body_scope);
                    let scope = this.st().scopes().push_unnamed(ScopeKind::Block)?;
                    captures_scope = Some(scope);
                    scope
                }
            };
            this.st().scopes().declare_ident(
                scope,
                name,
                NameBinding::with_category(NameCategory::Value, capture.pack, None, false, false),
            )?;
        }
        if let Some(captures_scope) = captures_scope {
            body_scope = captures_scope;
        }
        this.st().scopes().set_current(before_captures);

        Ok(body_scope)
    }

    fn parse_lambda_captures<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        lambda: &mut Kinded<'s, LambdaExpr>,
    ) -> Result<Option<(u8, ArenaSlice<'s, LambdaCapture>)>, ParserFailure<E>> {
        // C++ reads `location()` again for the head: no token moved.
        this.st().next();
        let mut flags = 0u8;
        if (this.st().at(TokenKind::OP_AMP, 0)?
            && (this.st().at(TokenKind::OP_COMMA, 1)? || this.st().at(TokenKind::OP_RSQUARE, 1)?))
            || this.st().at(TokenKind::OP_ASS, 0)?
        {
            flags |= LAMBDA_HAS_DEFAULT;
            lambda.set(|l| &l.flags, flags);
            let simple = this.st().tok(0)?.simple;
            lambda.set(|l| &l.capture_default, simple);
            this.st().next();
        }
        let captures = this.cells().captures_.with_records(
            |captures| -> Result<Option<ArenaSlice<'s, LambdaCapture>>, ParserFailure<E>> {
                let mut first = flags & LAMBDA_HAS_DEFAULT == 0;
                while !this.st().at(TokenKind::OP_RSQUARE, 0)? {
                    if !first && !this.st().expect(TokenKind::OP_COMMA)? {
                        return Ok(None);
                    }
                    first = false;
                    let mut capture = DraftVal::<LambdaCapture>::zeroed();
                    if this.st().cxx17_ && this.st().accept(TokenKind::OP_STAR)? {
                        if !this.st().expect(TokenKind::KW_THIS)? {
                            return Ok(None);
                        }
                        capture.set(|c| &c.kind, TokenKind::OP_STAR);
                    } else if this.st().accept(TokenKind::KW_THIS)? {
                        capture.set(|c| &c.kind, TokenKind::KW_THIS);
                    } else {
                        let by_reference = this.st().accept(TokenKind::OP_AMP)?;
                        capture.set(|c| &c.by_reference, by_reference);
                        capture.set(
                            |c| &c.kind,
                            if by_reference {
                                TokenKind::OP_AMP
                            } else {
                                TokenKind::OP_ASS
                            },
                        );
                        if !this.st().at_identifier(0)? {
                            this.st().fail()?;
                            return Ok(None);
                        }
                        let name = this.st().identifier_at(0)?;
                        capture.set_ident(|c| &c.name, name);
                        this.st().next();
                        if (this.st().hosted_ || this.st().cxx14_)
                            && (this.st().at(TokenKind::OP_ASS, 0)?
                                || this.st().at(TokenKind::OP_LBRACE, 0)?
                                || this.st().at(TokenKind::OP_LPAREN, 0)?)
                        {
                            if !this.st().cxx14_ {
                                let location = this.st().location()?;
                                this.require_cxx_extension(
                                    location,
                                    14,
                                    c"lambda init-capture is a C++14 extension",
                                    true,
                                )?;
                            }
                            let initializer = G::parse_initializer(this.rb(), true)?;
                            capture.set_ref(|c| &c.initializer, initializer);
                            if initializer.is_none() {
                                return Ok(None);
                            }
                        }
                    }
                    let pack = this.st().accept(TokenKind::OP_DOTS)?;
                    capture.set(|c| &c.pack, pack);
                    captures.push(capture)?;
                }
                this.st().next();
                Ok(Some(captures.take(&mut this.arena())?))
            },
        )?;
        let Some(captures) = captures else {
            return Ok(None);
        };
        lambda.set_list(|l| &l.captures, captures);

        Ok(Some((flags, captures)))
    }

    /// Parser::parse_lambda_body: the compound statement with the function
    /// body syntax byte saved and cleared, recorded on the body.
    pub(super) fn parse_lambda_body<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, CompoundStmt>>, ParserFailure<E>> {
        let _syntax_scope = FunctionBodySyntaxScope::new(&this.cells().function_body_syntax_);
        let body = G::parse_compound_statement(this.rb(), true)?;
        if let Some(body) = body {
            let syntax = this.st().function_body_syntax_.get();
            body.get().base_.function_body_syntax.set(syntax);
        }
        Ok(body)
    }

    /// Parser::parse_braced_init_list: `{` initializer-clauses `}`, with C
    /// designated initializers (C sources) and GNU `.member =` designators
    /// (hosted C++), into the paired element/designator cell.
    #[inline(never)]
    pub(super) fn parse_braced_init_list<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, BracedInitList>>, ParserFailure<E>> {
        let _nesting = NestingGuard::new(this.cells())?;
        let location = this.st().location()?;
        let mut list = Self::node::<BracedInitList>(&this, ExprKind::BracedInit, location)?;
        list.trailing_comma.set(false);
        if !this.st().expect(TokenKind::OP_LBRACE)? {
            return Ok(None);
        }
        let saved_angle = this.st().angle_.get();
        this.st().angle_.set(false);
        let complete =
            this.cells()
                .exprs_
                .with_nodes(|elements| -> Result<bool, ParserFailure<E>> {
                    let mut designators: Vec<Option<&'a Identifier>> = Vec::new();
                    let mut c_designators = StageList::<'s, CDesignatedEntry, 4>::new();
                    let mut parsed = true;
                    while !this.st().at(TokenKind::OP_RBRACE, 0)? {
                        let mentions = this.st().pack_mentions_.get();
                        let mut designator = None;
                        let element;
                        if this.st().c_source_
                            && (this.st().at(TokenKind::OP_DOT, 0)?
                                || this.st().at(TokenKind::OP_LSQUARE, 0)?)
                        {
                            let designated = Self::parse_c_designated_initializer(this.rb())?;
                            element = match designated {
                                Some((element, path)) => {
                                    let mut entry = DraftVal::<CDesignatedEntry>::zeroed();
                                    entry.set_list(|e| &e.path, path);
                                    entry.set(|e| &e.element, elements.size());
                                    c_designators.push(entry)?;
                                    Some(element)
                                }
                                None => None,
                            };
                            list.has_c_designators.set(true);
                        } else {
                            if this.st().hosted_
                                && this.st().at(TokenKind::OP_DOT, 0)?
                                && this.st().at_identifier(1)?
                                && (this.st().at(TokenKind::OP_ASS, 2)?
                                    || this.st().at(TokenKind::OP_LBRACE, 2)?)
                            {
                                designator = this.st().identifier_at(1)?;
                                this.st().next();
                                this.st().next();
                                this.st().accept(TokenKind::OP_ASS)?;
                            }
                            element = G::parse_initializer_clause(this.rb())?;
                        }
                        if designator.is_some() {
                            vector::resize(&mut designators, elements.size() as usize, None)?;
                            vector::push(&mut designators, designator)?;
                        } else if !designators.is_empty() {
                            vector::push(&mut designators, None)?;
                        }
                        let Some(mut element) = element else {
                            parsed = false;
                            break;
                        };
                        if element
                            .downcast::<BracedInitList>()
                            .is_some_and(|nested| nested.has_c_designators.get())
                        {
                            list.has_c_designators.set(true);
                        }
                        if this.st().at(TokenKind::OP_DOTS, 0)? {
                            let mut pack = Self::node::<PackExpansionExpr>(
                                &this,
                                ExprKind::PackExpansion,
                                element.location,
                            )?;
                            pack.set_child(|p| &p.pattern, Some(element));
                            this.st().next();
                            element = pack.publish().upcast();
                            this.st().pack_mentions_.set(mentions);
                        }
                        elements.push(Some(element))?;
                        if !this.st().accept(TokenKind::OP_COMMA)? {
                            break;
                        }
                        if this.st().at(TokenKind::OP_RBRACE, 0)? {
                            list.trailing_comma.set(true);
                        }
                    }
                    this.st().angle_.set(saved_angle);
                    if !parsed || !this.st().expect(TokenKind::OP_RBRACE)? {
                        return Ok(false);
                    }
                    let taken = elements.take_opt_children(&mut this.arena())?;
                    if !designators.is_empty() {
                        let copied = this.arena().copy_ident_slice(&designators)?;
                        list.set_paired(|l| &l.items, taken, Some(copied));
                    } else {
                        list.set_paired(|l| &l.items, taken, None);
                    }
                    if !c_designators.is_empty() {
                        let entries = this.arena().move_list(c_designators)?;
                        list.set_list(|l| &l.c_designators, entries);
                    }
                    Ok(true)
                })?;
        if !complete {
            return Ok(None);
        }
        Ok(Some(list.publish()))
    }

    /// Parser::parse_c_designated_initializer: a designator path and `=`
    /// with its initializer-clause; the path is copied into the arena only
    /// when the value parsed (C++ the `designators` out-parameter, here
    /// returned with the value).
    fn parse_c_designated_initializer<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<DesignatedExpression<'s>>, ParserFailure<E>> {
        let mut path = StageList::<'s, CDesignator, 4>::new();
        loop {
            let location = this.st().location()?;
            let mut step = DraftVal::<CDesignator>::zeroed();
            if this.st().accept(TokenKind::OP_DOT)? {
                if !this.st().at_identifier(0)? {
                    this.st().fail()?;
                    return Ok(None);
                }
                let member = this.st().identifier_at(0)?;
                this.st().next();
                step.set_index_member_member(|d| &d.target, member);
            } else {
                this.st().next();
                let Some(index) = G::parse_assignment_expression(this.rb())? else {
                    return Ok(None);
                };
                let mut range_end = None;
                if this.st().at(TokenKind::OP_DOTS, 0)? {
                    let location = this.st().location()?;
                    this.require_gnu_c_extension(
                        location,
                        c"array range designators are a GNU C extension",
                    )?;
                    this.st().next();
                    range_end = G::parse_assignment_expression(this.rb())?;
                    if range_end.is_none() {
                        return Ok(None);
                    }
                }
                if !this.st().expect(TokenKind::OP_RSQUARE)? {
                    return Ok(None);
                }
                step.set_index_member_index(|d| &d.target, index, range_end);
            }
            step.set(|d| &d.location, location);
            path.push(step)?;
            if !(this.st().at(TokenKind::OP_DOT, 0)? || this.st().at(TokenKind::OP_LSQUARE, 0)?) {
                break;
            }
        }
        if !this.st().expect(TokenKind::OP_ASS)? {
            return Ok(None);
        }
        let Some(value) = G::parse_initializer_clause(this.rb())? else {
            return Ok(None);
        };
        let designators = this.arena().move_list(path)?;
        Ok(Some((value, designators)))
    }
}

// LambdaExpr's seven bool bitfields (ast_expressions_h's accessors), kept in
// a local while the record is a draft.
const LAMBDA_HAS_DEFAULT: u8 = 1 << 0;
const LAMBDA_HAS_DECLARATOR: u8 = 1 << 1;
const LAMBDA_IS_MUTABLE: u8 = 1 << 2;
const LAMBDA_IS_CONSTEXPR: u8 = 1 << 3;
const LAMBDA_IS_CONSTEVAL: u8 = 1 << 4;
const LAMBDA_HAS_NOEXCEPT: u8 = 1 << 5;
const LAMBDA_HAS_THROW: u8 = 1 << 6;

impl<'a, E: ParserThrown> Parser<'a, E> {
    pub(super) fn binary_precedence(
        &self,
        op: &mut TokenKind,
        width: &mut u32,
    ) -> Result<i32, ParserFailure<E>> {
        let token = crate::compat::cpp_try!(self.state.tok(0));
        *width = 1;
        if token.kind != ParseTokenKind::Simple {
            return Ok(0);
        }
        *op = token.simple;
        Ok(match token.simple {
            TokenKind::OP_DOTSTAR | TokenKind::OP_ARROWSTAR => 14,
            TokenKind::OP_STAR | TokenKind::OP_DIV | TokenKind::OP_MOD => 13,
            TokenKind::OP_PLUS | TokenKind::OP_MINUS => 12,
            TokenKind::OP_LSHIFT => 11,
            TokenKind::OP_GT => {
                if self.state.angle_.get() {
                    return Ok(0);
                }
                if token.flags & kFirstShiftHalf != 0
                    && crate::compat::cpp_try!(self.state.tok(1)).flags & kSecondShiftHalf != 0
                {
                    *op = TokenKind::OP_RSHIFT;
                    *width = 2;
                    return Ok(11);
                }
                9
            }
            TokenKind::OP_SPACESHIP => 10,
            TokenKind::OP_LT | TokenKind::OP_LE | TokenKind::OP_GE => 9,
            TokenKind::OP_EQ | TokenKind::OP_NE => 8,
            TokenKind::OP_AMP => 7,
            TokenKind::OP_XOR => 6,
            TokenKind::OP_BOR => 5,
            TokenKind::OP_LAND => 4,
            TokenKind::OP_LOR => 3,
            _ => 0,
        })
    }
    pub(super) fn at_cast_operand_start(&self) -> Result<bool, ParserFailure<E>> {
        let token = crate::compat::cpp_try!(self.state.tok(0));
        if token.is_identifier() || token.is_literal() {
            return Ok(true);
        }
        if token.kind != ParseTokenKind::Simple {
            return Ok(false);
        }
        Ok(match token.simple {
            TokenKind::OP_LAND => self.state.c_source_,
            TokenKind::OP_LPAREN
            | TokenKind::OP_COLON2
            | TokenKind::OP_COMPL
            | TokenKind::OP_LNOT
            | TokenKind::OP_MINUS
            | TokenKind::OP_PLUS
            | TokenKind::OP_STAR
            | TokenKind::OP_AMP
            | TokenKind::OP_INC
            | TokenKind::OP_DEC
            | TokenKind::OP_LSQUARE
            | TokenKind::KW_TRUE
            | TokenKind::KW_FALSE
            | TokenKind::KW_NULLPTR
            | TokenKind::KW_THIS
            | TokenKind::KW_CO_AWAIT
            | TokenKind::KW_SIZEOF
            | TokenKind::KW_ALIGNOF
            | TokenKind::KW_NOEXCEPT
            | TokenKind::KW_NEW
            | TokenKind::KW_DELETE
            | TokenKind::KW_TYPEID
            | TokenKind::KW_STATIC_CAST
            | TokenKind::KW_DYNAMIC_CAST
            | TokenKind::KW_REINTERPET_CAST
            | TokenKind::KW_CONST_CAST
            | TokenKind::KW_TYPENAME
            | TokenKind::KW_DECLTYPE
            | TokenKind::KW_OPERATOR => true,
            _ => super::parser_specifiers::is_simple_type_keyword(token.simple),
        })
    }
    pub(super) fn at_fold_operator(&self) -> Result<bool, ParserFailure<E>> {
        let tokens = self.state.tokens();
        if crate::compat::cpp_try!(tokens.tok(0)).kind != ParseTokenKind::Simple {
            return Ok(false);
        }
        let mut op = TokenKind::OP_COMMA;
        let mut width = 1;
        let saved_angle = self.state.angle_.get();
        self.state.angle_.set(false);
        let binary = crate::compat::cpp_try!(self.binary_precedence(&mut op, &mut width)) != 0;
        self.state.angle_.set(saved_angle);
        Ok((binary
            || crate::compat::cpp_try!(tokens.at(TokenKind::OP_COMMA, 0))
            || IsAssignmentOperator(crate::compat::cpp_try!(tokens.tok(0)).simple))
            && crate::compat::cpp_try!(tokens.at(TokenKind::OP_DOTS, width)))
    }
}

type DesignatedExpression<'s> = (Node<'s, Expr>, ArenaSlice<'s, CDesignator>);
