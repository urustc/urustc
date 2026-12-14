//! Translation of dev/src/syntax/parser_statements.cpp.
#![forbid(unsafe_code)]
use super::ast_h::*;
use super::c_float_pragmas_h::CPragmaSetting;
use super::gnu_builtins_h::GnuTrait;
use super::gnu_names_h::GnuNames;
use super::identifier_table_h::Identifier;
use super::name_conflicts_h::ReadingOf;
use super::name_scopes_h::{CategoryBit, NameCategory, ScopeKind};
use super::parse_token_stream_h::{
    ParseError, ParseToken, ParseTokenFailure, ParseTokenKind, kStringLiteral,
};
use super::parser_constraints::ConstraintDeps;
use super::parser_h::{
    CAlignment, DeclContext, DeclaratorMode, Linked, LocalLabelBinding, LocalLabelScope, NameInfo,
    NameMode, Parser, SpecifierInfo,
};
use super::parser_names::is_type;
use super::parser_regions_h::NestingGuard;
use super::parser_stage::{AttributeChain, Ps, Staged, StagedParser};
use super::parser_state_h::{ParserFailure, ParserThrown};
use super::pointer_map_h::PointerMap;
use super::scratch_list_h::RecordFrame;
use super::source_language_h::CEdition;
use super::token_kind_h::TokenKind;
use crate::compat::arena_slice::ArenaSlice;
use crate::compat::node::Must as _;
use crate::compat::node::{DraftVal, Node, RefNode, SpellingLink};
use crate::compat::stage::{LiftNode, LiftRefNode, LiftVal, LiftVec, Speculated};
use crate::compat::zeroed::Zeroed;
use crate::compat::{BadAlloc, byte_string::ByteString, decimal, vector};
use std::ptr;

/// The grammar functions of other files that this file calls (the callback
/// parameters of the raw form), beyond those of the `ConstraintDeps` chain
/// (`CommitDeps` <- `NameDeps` <- `ConstraintDeps`), which this file
/// reaches as `G::f` (and the staged name and constraint functions as
/// `Self::f`).
pub(super) trait StatementDeps<'a, E: ParserThrown>: ConstraintDeps<'a, E> {
    /// Parser::collect_attribute_specifiers (lane S; the agreed signature: the
    /// accumulator, contract 5.2 and 6.6). C++ `collect_attributes` is
    /// `!this.st().at_attribute(0)? || G::collect_attribute_specifiers(..)?`.
    fn collect_attribute_specifiers<'s>(
        this: Ps<'_, 's, 'a, E>,
        list: &mut AttributeChain<'s>,
        standard: Option<&mut bool>,
        alignment: CAlignment,
    ) -> Result<bool, ParserFailure<E>>;
    /// Parser::parse_braced_init_list (lane E2).
    fn parse_braced_init_list<'s>(
        this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, BracedInitList>>, ParserFailure<E>>;
    /// Parser::parse_decl_specifier_seq (lane S; the agreed signature: the
    /// frame and the staged `SpecifierInfo`, contract 5.2 and 6.7).
    fn parse_decl_specifier_seq<'s>(
        this: Ps<'_, 's, 'a, E>,
        list: &mut RecordFrame<'_, 's, DeclSpecifier>,
        info: &mut SpecifierInfo<'a, Linked<'s>>,
        definite: bool,
        type_only: bool,
        alignment: CAlignment,
    ) -> Result<bool, ParserFailure<E>>;
    /// Parser::parse_declaration (lane D2; the agreed signature: the context and
    /// the leading attributes, contract 5.2).
    fn parse_declaration<'s>(
        this: Ps<'_, 's, 'a, E>,
        context: DeclContext,
        leading: Option<RefNode<'s, Attribute>>,
    ) -> Result<Option<Node<'s, Decl>>, ParserFailure<E>>;
    /// Parser::parse_declarator (lane D1; the agreed signature, contract 5.2).
    fn parse_declarator<'s>(
        this: Ps<'_, 's, 'a, E>,
        mode: DeclaratorMode,
    ) -> Result<Option<RefNode<'s, Declarator>>, ParserFailure<E>>;
    /// Parser::parse_initializer (lane D2).
    fn parse_initializer<'s>(
        this: Ps<'_, 's, 'a, E>,
        allow_parenthesized: bool,
    ) -> Result<Option<RefNode<'s, Initializer>>, ParserFailure<E>>;
    /// Parser::parse_using (lane D2).
    fn parse_using<'s>(this: Ps<'_, 's, 'a, E>)
    -> Result<Option<Node<'s, Decl>>, ParserFailure<E>>;
    /// Parser::parse_handlers (item E's file).
    fn parse_handlers<'s>(
        this: Ps<'_, 's, 'a, E>,
        handlers: &mut RecordFrame<'_, 's, Handler>,
    ) -> Result<bool, ParserFailure<E>>;
    fn declare_declarator<'s>(
        this: Ps<'_, 's, 'a, E>,
        declarator: RefNode<'s, Declarator>,
        info: &SpecifierInfo<'a, Linked<'s>>,
    ) -> Result<(), ParserFailure<E>>;
    fn declarator_is_empty(declarator: RefNode<'_, Declarator>) -> bool;
    fn at_constinit_specifier(this: Ps<'_, '_, 'a, E>) -> Result<bool, ParserFailure<E>>;
    fn parse_binding_names<'s>(
        this: Ps<'_, 's, 'a, E>,
        rf: &mut TokenKind,
        hidden: &mut Option<&'a Identifier>,
        names: &mut Vec<RefNode<'s, Declarator>>,
    ) -> Result<bool, ParserFailure<E>>;
    fn binding_declarator<'s>(
        this: Ps<'_, 's, 'a, E>,
        hidden: &'a Identifier,
        rf: TokenKind,
        location: u32,
    ) -> Result<Option<RefNode<'s, Declarator>>, ParserFailure<E>>;
    /// The object first, then one declared InitDeclarator per name.
    fn binding_declarators<'s>(
        this: Ps<'_, 's, 'a, E>,
        names: &[RefNode<'s, Declarator>],
        info: &SpecifierInfo<'a, Linked<'s>>,
        object: DraftVal<'s, InitDeclarator>,
    ) -> Result<ArenaSlice<'s, InitDeclarator>, ParserFailure<E>>;
}

/// C++ `StatementReader` (a pointer to a member function of the parser):
/// one reading of a statement, given the statement's attributes. The
/// readers are parse_control_reading, parse_value_statement and
/// parse_statement_reading; read_statement calls one per reading (an
/// indirect call, as the raw function pointer).
type StatementReader<'a, E> = for<'p, 's> fn(
    Ps<'p, 's, 'a, E>,
    Option<RefNode<'s, Attribute>>,
) -> Result<Option<Node<'s, Stmt>>, ParserFailure<E>>;

/// A kept reading of read_statement as it leaves its region: the reading,
/// its conflict's name, and (the conflict's component, the reading's
/// category, `seen`).
type KeptReading<'i> = (
    Node<'i, Stmt>,
    Option<RefNode<'i, Name>>,
    (u32, ReadingCategory, u8),
);

/// C++ `kSelectionScan`: how far parse_selection_head looks for the `;` of
/// an init-statement.
const SELECTION_SCAN: u32 = 1024;

impl<'a, E: ParserThrown, G: StatementDeps<'a, E>> Staged<'a, E, G> {
    /// C++ `collect_attributes(list, nullptr, alignment)` (parser.h):
    /// `!at_attribute(0) || collect_attribute_specifiers(..)`.
    #[inline(always)]
    fn collect_attributes<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        list: &mut AttributeChain<'s>,
        alignment: CAlignment,
    ) -> Result<bool, ParserFailure<E>> {
        Ok(!this.st().at_attribute(0)?
            || G::collect_attribute_specifiers(this, list, None, alignment)?)
    }

    /// Parser::statement_starts_declaration. Both probes are never kept:
    /// each region returns its answer through `Rewound`.
    pub(super) fn statement_starts_declaration(
        mut this: Ps<'_, '_, 'a, E>,
        tentative: &mut bool,
    ) -> Result<bool, ParserFailure<E>> {
        if this.at_c_extension()? {
            let probe = Self::tentative::<LiftVal<bool>, bool>(this.rb(), |q, _| {
                q.consume_c_extensions()?;
                Ok(Speculated::Rewound(Self::statement_starts_declaration(
                    q, tentative,
                )?))
            })?;
            return Ok(match probe {
                Speculated::Kept(starts) | Speculated::Rewound(starts) => starts,
            });
        }
        *tentative = false;
        let token = this.st().tok(0)?;
        if token.kind == ParseTokenKind::Simple {
            match token.simple {
                TokenKind::KW_ALIGNAS => return Ok(this.st().c_source_),
                TokenKind::KW_TYPEDEF
                | TokenKind::KW_STATIC
                | TokenKind::KW_EXTERN
                | TokenKind::KW_REGISTER
                | TokenKind::KW_THREAD_LOCAL
                | TokenKind::KW_CONSTEXPR
                | TokenKind::KW_CONSTEVAL
                | TokenKind::KW_CONSTINIT
                | TokenKind::KW_MUTABLE
                | TokenKind::KW_INLINE
                | TokenKind::KW_VIRTUAL
                | TokenKind::KW_EXPLICIT
                | TokenKind::KW_FRIEND
                | TokenKind::KW_CLASS
                | TokenKind::KW_STRUCT
                | TokenKind::KW_UNION
                | TokenKind::KW_ENUM
                | TokenKind::KW_NAMESPACE
                | TokenKind::KW_USING
                | TokenKind::KW_STATIC_ASSERT
                | TokenKind::KW_TYPEOF
                | TokenKind::KW_TYPEOF_UNQUAL
                | TokenKind::KW_TEMPLATE
                | TokenKind::KW_CONST
                | TokenKind::KW_VOLATILE
                | TokenKind::KW_RESTRICT
                | TokenKind::KW_AUTO => return Ok(true),
                TokenKind::KW_BOOL
                | TokenKind::KW_CHAR
                | TokenKind::KW_CHAR8_T
                | TokenKind::KW_CHAR16_T
                | TokenKind::KW_CHAR32_T
                | TokenKind::KW_DOUBLE
                | TokenKind::KW_FLOAT
                | TokenKind::KW_INT
                | TokenKind::KW_LONG
                | TokenKind::KW_SHORT
                | TokenKind::KW_SIGNED
                | TokenKind::KW_UNSIGNED
                | TokenKind::KW_VOID
                | TokenKind::KW_WCHAR_T => {
                    if this.st().at(TokenKind::OP_LBRACE, 1)? {
                        return Ok(false);
                    }
                    *tentative = this.st().at(TokenKind::OP_LPAREN, 1)?;
                    return Ok(true);
                }
                TokenKind::KW_TYPENAME | TokenKind::KW_DECLTYPE => {
                    *tentative = true;
                    return Ok(true);
                }
                TokenKind::OP_COLON2 => (),
                _ => return Ok(false),
            }
        } else {
            // C++ `token.is_identifier()`, then `gnu_names_.kind(token.identifier)`:
            // the identifier of the token just read (a demand of a token in the
            // window, as every `at` is).
            let Some(identifier) = this.st().identifier_at(0)? else {
                return Ok(false);
            };
            let gnu = this.st().gnu_names_.kind(identifier);
            if gnu == GnuNames::kCAutoType
                || (this.st().c_source_ && gnu == GnuTrait::AddAtomic.0 + 1)
                || (gnu == GnuNames::kConstinit && G::at_constinit_specifier(this.rb())?)
            {
                return Ok(true);
            }
            if this.st().at_gnu_decltype(0)? {
                *tentative = true;
                return Ok(true);
            }
        }
        let probe = Self::tentative::<LiftVal<bool>, bool>(this.rb(), |mut q, _| {
            let mut info: NameInfo<'a> = <NameInfo<'_> as Zeroed>::ZEROED;
            let Some(name) = Self::parse_name_into(q.rb(), NameMode::Type, &mut info)? else {
                return Ok(Speculated::Rewound(false));
            };
            let mut type_name = is_type(q.st().lexical_hints_, name.get(), &info);
            if !type_name && info.category == NameCategory::None && q.st().at_identifier(0)? {
                let final_ident = q.st().final_ident();
                if !q.st().at_identifier_named(final_ident)? {
                    let override_ident = q.st().override_ident();
                    if !q.st().at_identifier_named(override_ident)? {
                        type_name = true;
                    }
                }
            }
            if info.category == NameCategory::Concept
                && q.st().cxx20_
                && (q.st().at(TokenKind::KW_AUTO, 0)?
                    || (q.st().at(TokenKind::KW_DECLTYPE, 0)?
                        && q.st().at(TokenKind::OP_LPAREN, 1)?
                        && q.st().at(TokenKind::KW_AUTO, 2)?
                        && q.st().at(TokenKind::OP_RPAREN, 3)?))
            {
                return Ok(Speculated::Rewound(true));
            }
            if !type_name || q.st().at(TokenKind::OP_LBRACE, 0)? {
                return Ok(Speculated::Rewound(false));
            }
            *tentative = q.st().at(TokenKind::OP_LPAREN, 0)?;
            Ok(Speculated::Rewound(true))
        })?;
        Ok(match probe {
            Speculated::Kept(starts) | Speculated::Rewound(starts) => starts,
        })
    }

    /// Parser::parse_condition. `condition` is the C++ out-record (a member
    /// of the caller's statement draft, or the ForStmt's own Condition
    /// draft). The ConditionDeclaration made in the region is stored into it
    /// after the region is kept (the C++ stores it just before `commit()`,
    /// which runs only deferred lambda bodies: unobservable).
    pub(super) fn parse_condition<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        condition: &mut DraftVal<'s, Condition>,
    ) -> Result<bool, ParserFailure<E>> {
        condition.set_child(|c| &c.expression, None);
        condition.set_opt_ref(|c| &c.declaration, None);
        let mut attributes = AttributeChain::new();
        let attributed = this.st().at_attribute(0)?;
        if attributed
            && !Self::collect_attributes(this.rb(), &mut attributes, CAlignment::Forbidden)?
        {
            return Ok(false);
        }
        let mut tentative = false;
        if attributed || Self::statement_starts_declaration(this.rb(), &mut tentative)? {
            let kept =
                Self::tentative::<LiftRefNode<ConditionDeclaration>, ()>(this.rb(), |mut q, _| {
                    q.cells().specs_.with_records(|specifiers| {
                        let mut info = SpecifierInfo::<'a, Linked<'_>>::ZEROED;
                        if G::parse_decl_specifier_seq(
                            q.rb(),
                            specifiers,
                            &mut info,
                            false,
                            false,
                            CAlignment::Declaration,
                        )? && info.has_type
                            && !info.c_auto_type
                            && let Some(declarator) =
                                G::parse_declarator(q.rb(), DeclaratorMode::Named)?
                            && (q.st().at(TokenKind::OP_ASS, 0)?
                                || q.st().at(TokenKind::OP_LBRACE, 0)?)
                        {
                            G::declare_declarator(q.rb(), declarator, &info)?;
                            if let Some(initializer) = G::parse_initializer(q.rb(), false)? {
                                let mut declaration = Self::draft::<ConditionDeclaration>(&q)?;
                                let taken = specifiers.take(&mut q.arena())?;
                                declaration.set_list(|d| &d.specifiers, taken);
                                declaration.set_opt_ref(|d| &d.declarator, Some(declarator));
                                declaration.set_opt_ref(|d| &d.initializer, Some(initializer));
                                return Ok(Speculated::Kept(declaration.publish_ref()));
                            }
                        }
                        Ok(Speculated::Rewound(()))
                    })
                })?;
            if let Some(declaration) = kept.kept() {
                condition.set_opt_ref(|c| &c.declaration, Some(declaration));
                return Ok(true);
            }
        }
        let expression = G::parse_expression(this.rb())?;
        condition.set_child(|c| &c.expression, expression);
        Ok(expression.is_some())
    }
    /// Parser::parse_value_statement (`return` and `throw`; a statement
    /// reader of read_statement, whose `attributes` it does not use).
    pub(super) fn parse_value_statement<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        _attributes: Option<RefNode<'s, Attribute>>,
    ) -> Result<Option<Node<'s, Stmt>>, ParserFailure<E>> {
        let start = this.st().location()?;
        let is_return = this.st().at(TokenKind::KW_RETURN, 0)?;
        if this.st().cxx20_ && is_return {
            let syntax = this.st().function_body_syntax_.get();
            this.st()
                .function_body_syntax_
                .set(syntax | kOrdinaryReturn);
        }
        let kind = if is_return {
            StmtKind::Return
        } else {
            StmtKind::Throw
        };
        let mut jump = Self::node::<ValueStmt>(&this, kind, start)?;
        this.st().next();
        if !this.st().at(TokenKind::OP_SEMICOLON, 0)? {
            let value = if is_return {
                if this.st().at(TokenKind::OP_LBRACE, 0)? {
                    G::parse_braced_init_list(this.rb())?.map(Node::upcast)
                } else {
                    G::parse_expression(this.rb())?
                }
            } else {
                G::parse_assignment_expression(this.rb())?
            };
            jump.set_child(|j| &j.value, value);
            if value.is_none() {
                return Ok(None);
            }
        }
        Ok(if this.st().expect(TokenKind::OP_SEMICOLON)? {
            Some(jump.publish().upcast())
        } else {
            None
        })
    }

    /// Parser::parse_expression_statement.
    pub(super) fn parse_expression_statement<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Stmt>>, ParserFailure<E>> {
        let location = this.st().location()?;
        let mut stmt = Self::node::<ExpressionStmt>(&this, StmtKind::Expression, location)?;
        if this.st().accept(TokenKind::OP_SEMICOLON)? {
            return Ok(Some(stmt.publish().upcast()));
        }
        let expression = G::parse_expression(this.rb())?;
        stmt.set_child(|s| &s.expression, expression);
        if expression.is_none() || !this.st().expect(TokenKind::OP_SEMICOLON)? {
            return Ok(None);
        }
        Ok(Some(stmt.publish().upcast()))
    }

    /// Parser::coroutine_operator: whether `keyword` (an identifier spelled
    /// co_await, co_yield or co_return, in a hosted unit) is the operator
    /// here rather than a name. The agreed signature (lane E) takes an
    /// `Option`; the C++ dereferences the keyword, so it is never null.
    pub(super) fn coroutine_operator(
        mut this: Ps<'_, '_, 'a, E>,
        keyword: Option<&'a Identifier>,
    ) -> Result<bool, ParserFailure<E>> {
        let keyword = keyword.must();
        if this
            .st()
            .scopes()
            .lookup_ident(keyword, false, false)?
            .category
            != NameCategory::None
        {
            return Ok(false);
        }
        let following = this.st().tok(1)?;
        Ok(!following.is(TokenKind::OP_RPAREN)
            && !following.is(TokenKind::OP_COMMA)
            && !following.is(TokenKind::OP_ASS)
            && !following.is(TokenKind::OP_RSQUARE)
            && (ptr::eq(keyword, this.st().coroutine_keyword_idents()[2])
                || !following.is(TokenKind::OP_SEMICOLON)))
    }

    /// Parser::coroutine_operation.
    #[inline(never)]
    pub(super) fn coroutine_operation<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        kind: TokenKind,
        operand: Option<Node<'s, Expr>>,
        location: u32,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        if this.st().cxx20_ {
            let syntax = this.st().function_body_syntax_.get();
            this.st()
                .function_body_syntax_
                .set(syntax | kCoroutineOperation);
        }
        let mut expr = Self::node::<CoroutineExpr>(&this, ExprKind::Coroutine, location)?;
        expr.set(|e| &e.operation, kind);
        expr.set_child(|e| &e.operand, operand);
        Ok(Some(expr.publish().upcast()))
    }

    /// Parser::with_selection_init: a selection statement with an
    /// init-statement becomes a block of the two. The C++ fills a
    /// two-element array (`allocate_array<Stmt*>(2)`); here the two nodes go
    /// through a frame of `stmts_` whose take makes the same single request
    /// (16 bytes, pointer-aligned: `Arena::copy_records` and
    /// `allocate_array` both call `allocate(size, align)`). The frame opens
    /// and closes between two operations of an enclosing compound
    /// statement's frame on the same stack.
    #[inline(never)]
    pub(super) fn with_selection_init<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        init: Option<Node<'s, Stmt>>,
        stmt: Option<Node<'s, Stmt>>,
        start: u32,
    ) -> Result<Option<Node<'s, Stmt>>, ParserFailure<E>> {
        let (Some(init), Some(body)) = (init, stmt) else {
            return Ok(stmt);
        };
        if !this.st().cxx17_ && !this.st().c_source_ {
            this.require_cxx_extension(
                init.location,
                17,
                c"a selection initializer is a C++17 extension",
                true,
            )?;
        }
        let mut block = Self::node::<CompoundStmt>(&this, StmtKind::Compound, start)?;
        block.set(|b| &b.base_.selection_init, true);
        let items = this.cells().stmts_.with_children(|items| {
            items.push(init)?;
            items.push(body)?;
            items.take_children(&mut this.arena())
        })?;
        block.set_located_child_list(|b| &b.items, items);
        Ok(Some(block.publish().upcast()))
    }

    /// Parser::parse_try.
    pub(super) fn parse_try<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Stmt>>, ParserFailure<E>> {
        let location = this.st().location()?;
        let mut stmt = Self::node::<TryStmt>(&this, StmtKind::Try, location)?;
        this.st().next();
        let body = Self::parse_compound_statement(this.rb(), true)?;
        stmt.set_child(|s| &s.body, body);
        if body.is_none() {
            return Ok(None);
        }
        this.cells().handlers_.with_records(|handlers| {
            if !G::parse_handlers(this.rb(), handlers)? {
                return Ok(None);
            }
            stmt.set_list(|s| &s.handlers, handlers.take(&mut this.arena())?);
            Ok(Some(stmt.publish().upcast()))
        })
    }

    /// Parser::parse_handler. `handler` is the C++ out-record (the caller's
    /// `DraftVal::zeroed()`), assigned whole on entry as the C++ does. The
    /// specifiers' frame closes right after its take (the C++ frame lives to
    /// the end of the block, empty after the take, or holding the records of
    /// a failed parse that the block's end drops: `fail()` does not read
    /// `specs_`, and the frames of the declarator parses open and close
    /// above it either way).
    #[inline(never)]
    pub(super) fn parse_handler<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        handler: &mut DraftVal<'s, Handler>,
    ) -> Result<bool, ParserFailure<E>> {
        *handler = DraftVal::zeroed();
        if !this.st().expect(TokenKind::KW_CATCH)? || !this.st().expect(TokenKind::OP_LPAREN)? {
            return Ok(false);
        }
        let saved = this.st().scopes().current();
        this.st().scopes().push_unnamed(ScopeKind::Block)?;
        let mut parsed = true;
        if this.st().accept(TokenKind::OP_DOTS)? {
            handler.set(|h| &h.exception.ellipsis, true);
        } else {
            let mut info = SpecifierInfo::<'a, Linked<'s>>::ZEROED;
            parsed = this.cells().specs_.with_records(|specifiers| {
                let parsed = G::parse_decl_specifier_seq(
                    this.rb(),
                    specifiers,
                    &mut info,
                    false,
                    false,
                    CAlignment::Declaration,
                )? && info.has_type;
                if parsed {
                    let taken = specifiers.take(&mut this.arena())?;
                    handler.set_list(|h| &h.exception.specifiers, taken);
                }
                Ok::<bool, ParserFailure<E>>(parsed)
            })?;
            if parsed {
                let mut declarator =
                    Self::tentative::<LiftRefNode<Declarator>, ()>(this.rb(), |q, _| {
                        Ok(match G::parse_declarator(q, DeclaratorMode::Parameter)? {
                            Some(declarator) => Speculated::Kept(declarator),
                            None => Speculated::Rewound(()),
                        })
                    })?
                    .kept();
                if declarator.is_none() {
                    declarator = G::parse_declarator(this.rb(), DeclaratorMode::Abstract)?;
                }
                parsed = declarator.is_some();
                if let Some(declarator) = declarator
                    && !G::declarator_is_empty(declarator)
                {
                    handler.set_opt_ref(|h| &h.exception.declarator, Some(declarator));
                    G::declare_declarator(this.rb(), declarator, &info)?;
                }
            } else {
                this.st().fail()?;
            }
        }
        parsed = parsed && this.st().expect(TokenKind::OP_RPAREN)?;
        if parsed {
            let body = Self::parse_compound_statement(this.rb(), false)?;
            handler.set_child(|h| &h.body, body);
            parsed = body.is_some();
        }
        this.st().scopes().set_current(saved);
        Ok(parsed)
    }

    /// C++ `is_coroutine_keyword(token, kind, keyword)` (parser.h): the
    /// keyword token, or (hosted) an identifier spelled like it that is the
    /// operator here. `token` is `tok(0)`; its identifier is read with
    /// `identifier_at(0)`, a demand of the token in the window.
    #[inline(always)]
    fn is_statement_coroutine_keyword(
        mut this: Ps<'_, '_, 'a, E>,
        token: &ParseToken,
        kind: TokenKind,
        index: usize,
    ) -> Result<bool, ParserFailure<E>> {
        if token.is(kind) {
            return Ok(true);
        }
        if !(this.st().hosted_ && token.is_identifier()) {
            return Ok(false);
        }
        let keyword = this.st().coroutine_keyword_idents()[index];
        match this.st().identifier_at(0)? {
            Some(identifier) if ptr::eq(identifier, keyword) => {
                Self::coroutine_operator(this, Some(identifier))
            }
            _ => Ok(false),
        }
    }

    /// C++ `std::lower_bound(failed_selection_inits_, position)`: the
    /// halving of `compat::algorithm::lower_bound`, over checked reads of
    /// the slot (parse_selection_head is not on the hot list).
    fn failed_selection_lower_bound(this: &Ps<'_, '_, 'a, E>, position: u64) -> usize {
        let inits = &this.failed_selection_inits_;
        let mut first = 0;
        let mut len = inits.len();
        while len > 0 {
            let half = len / 2;
            let mid = first + half;
            if inits.at(mid) < position {
                first = mid + 1;
                len -= half + 1;
            } else {
                len = half;
            }
        }
        first
    }

    /// Parser::parse_control_body (every caller's statement callback is
    /// `parse_statement(p, nullptr)`).
    fn parse_control_body<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Stmt>>, ParserFailure<E>> {
        if !this.st().c_source_ || this.c_before_c99_ || this.st().at(TokenKind::OP_LBRACE, 0)? {
            return Self::parse_statement(this, None);
        }
        let saved = this.st().scopes().current();
        this.st().scopes().push_unnamed(ScopeKind::Block)?;
        let body = Self::parse_statement(this.rb(), None)?;
        this.st().scopes().set_current(saved);
        Ok(body)
    }

    /// Parser::parse_if.
    pub(super) fn parse_if<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Stmt>>, ParserFailure<E>> {
        let start = this.st().location()?;
        let mut stmt = Self::node::<IfStmt>(&this, StmtKind::If, start)?;
        this.st().next();
        let is_constexpr = !this.st().c_source_ && this.st().at(TokenKind::KW_CONSTEXPR, 0)?;
        stmt.set(|s| &s.is_constexpr, is_constexpr);
        if is_constexpr {
            if !this.st().cxx17_ {
                let location = this.st().location()?;
                this.require_cxx_extension(
                    location,
                    17,
                    c"if constexpr is a C++17 extension",
                    true,
                )?;
            }
            this.st().next();
        }
        let saved = this.st().scopes().current();
        if !this.c_before_c99_ {
            this.st().scopes().push_unnamed(ScopeKind::Block)?;
        }
        let mut init = None;
        let mut parsed = this.st().expect(TokenKind::OP_LPAREN)?
            && Self::parse_selection_head(this.rb(), &mut init, stmt.sub_mut(|s| &s.condition))?
            && this.st().expect(TokenKind::OP_RPAREN)?;
        if parsed {
            let then_branch = Self::parse_control_body(this.rb())?;
            stmt.set_child(|s| &s.then_branch, then_branch);
            parsed = then_branch.is_some();
        }
        if parsed && this.st().accept(TokenKind::KW_ELSE)? {
            let else_branch = Self::parse_control_body(this.rb())?;
            stmt.set_child(|s| &s.else_branch, else_branch);
            parsed = else_branch.is_some();
        }
        this.st().scopes().set_current(saved);
        if parsed {
            Self::with_selection_init(this, init, Some(stmt.publish().upcast()), start)
        } else {
            Ok(None)
        }
    }

    /// Parser::parse_loop_or_switch (`kind` is Switch or While).
    pub(super) fn parse_loop_or_switch<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        kind: StmtKind,
    ) -> Result<Option<Node<'s, Stmt>>, ParserFailure<E>> {
        let start = this.st().location()?;
        let mut stmt = Self::node::<ConditionalLoopStmt>(&this, kind, start)?;
        this.st().next();
        let saved = this.st().scopes().current();
        if !this.c_before_c99_ {
            this.st().scopes().push_unnamed(ScopeKind::Block)?;
        }
        let mut init = None;
        let mut parsed = this.st().expect(TokenKind::OP_LPAREN)?
            && (if kind == StmtKind::Switch {
                Self::parse_selection_head(this.rb(), &mut init, stmt.sub_mut(|s| &s.condition))?
            } else {
                Self::parse_condition(this.rb(), stmt.sub_mut(|s| &s.condition))?
            })
            && this.st().expect(TokenKind::OP_RPAREN)?;
        if parsed {
            let body = Self::parse_control_body(this.rb())?;
            stmt.set_child(|s| &s.body, body);
            parsed = body.is_some();
        }
        this.st().scopes().set_current(saved);
        if parsed {
            Self::with_selection_init(this, init, Some(stmt.publish().upcast()), start)
        } else {
            Ok(None)
        }
    }

    /// Parser::parse_do.
    pub(super) fn parse_do<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Stmt>>, ParserFailure<E>> {
        let location = this.st().location()?;
        let mut stmt = Self::node::<DoStmt>(&this, StmtKind::Do, location)?;
        this.st().next();
        let saved = this.st().scopes().current();
        if this.st().c_source_ && !this.c_before_c99_ {
            this.st().scopes().push_unnamed(ScopeKind::Block)?;
        }
        let body = Self::parse_control_body(this.rb())?;
        stmt.set_child(|s| &s.body, body);
        let parsed = body.is_some()
            && this.st().expect(TokenKind::KW_WHILE)?
            && this.st().expect(TokenKind::OP_LPAREN)?
            && {
                let condition = G::parse_expression(this.rb())?;
                stmt.set_child(|s| &s.condition, condition);
                condition.is_some()
            }
            && this.st().expect(TokenKind::OP_RPAREN)?
            && this.st().expect(TokenKind::OP_SEMICOLON)?;
        this.st().scopes().set_current(saved);
        Ok(if parsed {
            Some(stmt.publish().upcast())
        } else {
            None
        })
    }

    /// Parser::parse_control_reading (a statement reader: if, switch,
    /// while, for; the attributes are not used).
    pub(super) fn parse_control_reading<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        _attributes: Option<RefNode<'s, Attribute>>,
    ) -> Result<Option<Node<'s, Stmt>>, ParserFailure<E>> {
        match this.st().tok(0)?.simple {
            TokenKind::KW_IF => Self::parse_if(this),
            TokenKind::KW_SWITCH => Self::parse_loop_or_switch(this, StmtKind::Switch),
            TokenKind::KW_WHILE => Self::parse_loop_or_switch(this, StmtKind::While),
            _ => Self::parse_for(this),
        }
    }

    /// Parser::parse_statement_reading (a statement reader).
    pub(super) fn parse_statement_reading<'s>(
        this: Ps<'_, 's, 'a, E>,
        attributes: Option<RefNode<'s, Attribute>>,
    ) -> Result<Option<Node<'s, Stmt>>, ParserFailure<E>> {
        Self::parse_statement_reading_scoped(this, attributes, false)
    }

    /// Parser::parse_statement_reading_scoped.
    fn parse_statement_reading_scoped<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        attributes: Option<RefNode<'s, Attribute>>,
        scoped_declaration: bool,
    ) -> Result<Option<Node<'s, Stmt>>, ParserFailure<E>> {
        let start = this.st().location()?;
        let mut tentative = false;
        if Self::statement_starts_declaration(this.rb(), &mut tentative)? {
            if !tentative {
                if scoped_declaration {
                    this.st().scopes().push_unnamed(ScopeKind::Block)?;
                }
                let mut stmt = Self::node::<DeclarationStmt>(&this, StmtKind::Declaration, start)?;
                let declaration = G::parse_declaration(this.rb(), DeclContext::Block, attributes)?;
                stmt.set_child(|s| &s.declaration, declaration);
                return Ok(declaration.map(|_| stmt.publish().upcast()));
            }
            let kept = Self::tentative_with::<Option<LiftRefNode<Attribute>>, LiftNode<Stmt>, ()>(
                this.rb(),
                attributes,
                |mut q, attributes, _| {
                    if scoped_declaration {
                        q.st().scopes().push_unnamed(ScopeKind::Block)?;
                    }
                    let mut stmt = Self::node::<DeclarationStmt>(&q, StmtKind::Declaration, start)?;
                    let declaration = G::parse_declaration(q.rb(), DeclContext::Block, attributes)?;
                    stmt.set_child(|s| &s.declaration, declaration);
                    Ok(match declaration {
                        Some(_) => Speculated::Kept(stmt.publish().upcast()),
                        None => Speculated::Rewound(()),
                    })
                },
            )?;
            if let Some(stmt) = kept.kept() {
                return Ok(Some(stmt));
            }
        }
        Self::parse_expression_statement(this)
    }

    /// Parser::parse_declaration_or_expression_statement.
    pub(super) fn parse_declaration_or_expression_statement<'s>(
        this: Ps<'_, 's, 'a, E>,
        attributes: Option<RefNode<'s, Attribute>>,
    ) -> Result<Option<Node<'s, Stmt>>, ParserFailure<E>> {
        Self::read_statement(this, Self::parse_statement_reading, attributes)
    }

    /// Parser::read_statement: the statement read once per category the
    /// names in it may have (`take`), each reading a region; the kept
    /// readings become an AmbiguousStmt. One `Staged::reading_with` per attempt
    /// (C 5.3 R4(f)): what the C++ reads inside the guard after the reading
    /// (the conflict, `seen`) comes out through `Kept`/`Rewound`, and the
    /// C++ `continue` is `Rewound`. The shared-bodies list is
    /// `with_shared_bodies` (B.5).
    pub(super) fn read_statement<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        reader: StatementReader<'a, E>,
        attributes: Option<RefNode<'s, Attribute>>,
    ) -> Result<Option<Node<'s, Stmt>>, ParserFailure<E>> {
        if !this.st().reads_alternatives() {
            return reader(this, attributes);
        }
        let outer_active = this.st().alternatives_active_.get();
        this.st().alternatives_active_.set(true);
        let start_location = this.st().location()?;
        this.st().tokens().retain();
        let start = this.st().tokens().position();
        let _outer = Self::conflict_scope(&this);
        const READINGS: usize = AmbiguousStmt::kMaxReadings as usize;
        let (readings, categories, count, end, kept) =
            Self::with_shared_bodies(&mut this, |mut this, shared| {
                let mut readings: [Option<Node<'s, Stmt>>; READINGS] = [None; READINGS];
                let mut categories = [ReadingCategory::Unknown; READINGS];
                let mut count = 0usize;
                let mut end = start;
                // The first kept reading's conflict: its name and component.
                let mut kept: (Option<RefNode<'s, Name>>, u32) = (None, 0);
                let mut seen = 0u8;
                for take in 0..=NameCategory::Namespace.0 {
                    if take != 0 && (seen & CategoryBit(NameCategory(take))) == 0 {
                        continue;
                    }
                    this.st().tokens().rewind(start);
                    this.st().conflicts().take.set(NameCategory(take));
                    this.st().conflicts().clear_statement_name();
                    this.st().conflicts().seen.set(0);
                    let before = if take == 0 { None } else { Some(seen) };
                    let gate = if count == 0 {
                        None
                    } else {
                        Some((end, kept.0.is_some()))
                    };
                    let prior = &categories[..count];
                    let attempt = Self::reading_with::<
                        Option<LiftRefNode<Attribute>>,
                        (
                            LiftNode<Stmt>,
                            Option<LiftRefNode<Name>>,
                            LiftVal<(u32, ReadingCategory, u8)>,
                        ),
                        u8,
                    >(
                        this.rb(),
                        shared,
                        attributes,
                        |q, attributes, _| {
                            Self::read_once(q, reader, attributes, before, gate, prior)
                        },
                    )?;
                    match attempt {
                        Speculated::Rewound(now) => seen = now,
                        Speculated::Kept((reading, name, (component, category, now))) => {
                            seen = now;
                            if count == 0 {
                                kept = (name, component);
                            }
                            readings[count] = Some(reading);
                            categories[count] = category;
                            count += 1;
                            end = this.st().tokens().position();
                        }
                    }
                }
                Ok::<_, ParserFailure<E>>((readings, categories, count, end, kept))
            })?;
        this.st().alternatives_active_.set(outer_active);
        this.st().tokens().rewind(end);
        this.st().tokens().release();
        if count <= 1 {
            return Ok(readings[0]);
        }
        let mut ambiguous =
            Self::node::<AmbiguousStmt>(&this, StmtKind::Ambiguous, start_location)?;
        for (reading, category) in readings.iter().zip(categories).take(count) {
            ambiguous.push_prefix_reading(|a| &a.prefix, reading.must(), category);
        }
        ambiguous.set_opt_ref(|a| &a.name, kept.0);
        ambiguous.set(|a| &a.component, kept.1);
        Ok(Some(ambiguous.publish().upcast()))
    }

    /// One reading of read_statement (the body of its `Tentative`; the
    /// statement's attributes carried in at the region's brand): the
    /// reading, then what the C++ reads before it decides to `continue` or
    /// to commit. `before` is `seen` when the take is not the first (None:
    /// read it from the conflicts); `gate` is the first kept reading's end
    /// and whether its conflict has a name (None before any is kept);
    /// `prior` the kept readings' categories. `seen` comes out on both arms.
    #[inline(always)]
    fn read_once<'i>(
        mut q: Ps<'_, 'i, 'a, E>,
        reader: StatementReader<'a, E>,
        attributes: Option<RefNode<'i, Attribute>>,
        before: Option<u8>,
        gate: Option<(u32, bool)>,
        prior: &[ReadingCategory],
    ) -> Result<Speculated<KeptReading<'i>, u8>, ParserFailure<E>> {
        let reading = reader(q.rb(), attributes)?;
        let conflict = q.st().conflicts().statement();
        let category = ReadingOf(conflict.category);
        let seen = match before {
            None => q.st().conflicts().seen.get(),
            Some(seen) => seen,
        };
        let repeated = prior.contains(&category);
        let Some(reading) = reading else {
            return Ok(Speculated::Rewound(seen));
        };
        if let Some((end, kept_has_name)) = gate
            && (q.st().tokens().position() != end
                || !kept_has_name
                || !conflict.has_name()
                || repeated)
        {
            return Ok(Speculated::Rewound(seen));
        }
        let name = Self::statement_conflict_name(&q);
        q.st().conflicts().take.set(NameCategory::None);
        Ok(Speculated::Kept((
            reading,
            name,
            (conflict.component, category, seen),
        )))
    }

    /// Parser::parse_selection_head: the optional init-statement and the
    /// condition of an if or switch. `init` is the C++ out-parameter;
    /// `condition` the statement's Condition member.
    pub(super) fn parse_selection_head<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        init: &mut Option<Node<'s, Stmt>>,
        condition: &mut DraftVal<'s, Condition>,
    ) -> Result<bool, ParserFailure<E>> {
        *init = None;
        let mut declaration = false;
        let may_declare = this.st().at_attribute(0)?
            || this.st().at(TokenKind::KW_USING, 0)?
            || Self::statement_starts_declaration(this.rb(), &mut declaration)?;
        if !may_declare && !this.st().at(TokenKind::OP_SEMICOLON, 0)? {
            let start = this.st().location()?;
            condition.set_opt_ref(|c| &c.declaration, None);
            let expression = G::parse_expression(this.rb())?;
            condition.set_child(|c| &c.expression, expression);
            let Some(expression) = expression else {
                return Ok(false);
            };
            if !this.st().accept(TokenKind::OP_SEMICOLON)? {
                return Ok(true);
            }
            let mut statement = Self::node::<ExpressionStmt>(&this, StmtKind::Expression, start)?;
            statement.set_child(|s| &s.expression, Some(expression));
            *init = Some(statement.publish().upcast());
            return Self::parse_condition(this, condition);
        }
        let mut depth = 0i32;
        let mut found = false;
        let mut stopped = false;
        let mut ahead = 0u32;
        loop {
            let token = this.st().tok(ahead)?;
            if token.is_end()
                || (depth == 0
                    && (token.is(TokenKind::OP_RPAREN) || token.is(TokenKind::OP_RBRACE)))
            {
                break;
            }
            if depth == 0 && token.is(TokenKind::OP_SEMICOLON) {
                found = true;
                break;
            }
            if ahead == SELECTION_SCAN {
                stopped = true;
                break;
            }
            if token.is(TokenKind::OP_LPAREN)
                || token.is(TokenKind::OP_LSQUARE)
                || token.is(TokenKind::OP_LBRACE)
            {
                depth = depth.wrapping_add(1);
            } else if token.is(TokenKind::OP_RPAREN)
                || token.is(TokenKind::OP_RSQUARE)
                || token.is(TokenKind::OP_RBRACE)
            {
                depth = depth.wrapping_sub(1);
            }
            ahead = ahead.wrapping_add(1);
        }
        let position = this.st().stream_absolute_position();
        let failed = Self::failed_selection_lower_bound(&this, position);
        let tried = failed != this.failed_selection_inits_.len()
            && this.failed_selection_inits_.at(failed) == position;
        if !found && stopped && !tried && may_declare {
            let kept = Self::tentative::<LiftNode<Stmt>, ()>(this.rb(), |mut q, _| {
                let start = q.st().location()?;
                let mut attributes = AttributeChain::new();
                if !q.st().at_attribute(0)?
                    || Self::collect_attributes(q.rb(), &mut attributes, CAlignment::Forbidden)?
                {
                    let mut statement =
                        Self::node::<DeclarationStmt>(&q, StmtKind::Declaration, start)?;
                    let declaration =
                        G::parse_declaration(q.rb(), DeclContext::Block, attributes.head())?;
                    statement.set_child(|s| &s.declaration, declaration);
                    if declaration.is_some() {
                        return Ok(Speculated::Kept(statement.publish().upcast()));
                    }
                }
                Ok(Speculated::Rewound(()))
            })?;
            if let Some(statement) = kept.kept() {
                *init = Some(statement);
                return Self::parse_condition(this, condition);
            }
            let index = Self::failed_selection_lower_bound(&this, position);
            this.failed_selection_inits_.reserve_one()?;
            this.failed_selection_inits_.insert(index, position);
        }
        if !found {
            let start = this.st().location()?;
            if !Self::parse_condition(this.rb(), condition)? {
                return Ok(false);
            }
            if !stopped || !this.st().at(TokenKind::OP_SEMICOLON, 0)? {
                return Ok(true);
            }
            if let Some(expression) = condition.as_view().opt_child(|c| &c.expression) {
                let mut statement =
                    Self::node::<ExpressionStmt>(&this, StmtKind::Expression, start)?;
                statement.set_child(|s| &s.expression, Some(expression));
                *init = Some(statement.publish().upcast());
            } else {
                let mut decl = Self::node::<SimpleDecl>(&this, DeclKind::Simple, start)?;
                let parsed = condition.as_view().opt_ref(|c| &c.declaration).must().get();
                decl.set_list(
                    |d| &d.specifiers,
                    ArenaSlice::from_list_link(&parsed.specifiers),
                );
                let mut declarator = DraftVal::<InitDeclarator>::zeroed();
                declarator.set_opt_ref(|d| &d.declarator, parsed.declarator.get());
                declarator.set_opt_ref(|d| &d.initializer, parsed.initializer.get());
                let declarators = this.arena().copy_drafts([declarator])?;
                decl.set_list(|d| &d.declarators, declarators);
                let mut statement =
                    Self::node::<DeclarationStmt>(&this, StmtKind::Declaration, start)?;
                statement.set_child(|s| &s.declaration, Some(decl.publish().upcast()));
                *init = Some(statement.publish().upcast());
            }
            this.st().next();
            return Self::parse_condition(this, condition);
        }
        if this.st().at(TokenKind::KW_USING, 0)? {
            let start = this.st().location()?;
            let alias = G::parse_using(this.rb())?;
            let Some(alias) = alias.filter(|alias| alias.kind == DeclKind::Alias) else {
                return Ok(false);
            };
            this.require_cxx_extension(
                start,
                23,
                c"a selection alias initializer is a C++23 extension",
                true,
            )?;
            let mut declaration =
                Self::node::<DeclarationStmt>(&this, StmtKind::Declaration, start)?;
            declaration.set_child(|s| &s.declaration, Some(alias));
            *init = Some(declaration.publish().upcast());
            return Self::parse_condition(this, condition);
        }
        let mut attributes = AttributeChain::new();
        if this.st().at_attribute(0)?
            && !Self::collect_attributes(this.rb(), &mut attributes, CAlignment::Forbidden)?
        {
            return Ok(false);
        }
        *init = if this.st().at(TokenKind::OP_SEMICOLON, 0)? {
            Self::parse_expression_statement(this.rb())?
        } else {
            Self::parse_declaration_or_expression_statement(this.rb(), attributes.head())?
        };
        Ok(init.is_some() && Self::parse_condition(this, condition)?)
    }

    /// Parser::local_label: the identity a GNU `__label__` declaration of an
    /// enclosing block gave `name`, else `name` itself.
    pub(super) fn local_label_ident(
        this: &Ps<'_, '_, 'a, E>,
        name: &'a Identifier,
    ) -> &'a Identifier {
        if this.local_label_bindings_.is_empty() {
            return name;
        }
        let index = this.local_label_indices_.find(ptr::from_ref(name).cast());
        if index == PointerMap::kMissing {
            name
        } else {
            this.local_label_bindings_.at(index as usize).identity
        }
    }

    /// Parser::at_local_label: an identifier spelled `__label__`.
    fn at_local_label(mut this: Ps<'_, '_, 'a, E>) -> Result<bool, ParserFailure<E>> {
        if !this.st().at_identifier(0)? {
            return Ok(false);
        }
        let identifier = this.st().identifier_at(0)?.must();
        Ok(identifier.spelling_bytes() == b"__label__")
    }

    /// Parser::parse_local_labels: GNU `__label__ a, b;` declarations at the
    /// start of a compound statement; `first` is the enclosing
    /// LocalLabelScope's first binding.
    fn parse_local_labels(
        mut this: Ps<'_, '_, 'a, E>,
        first: usize,
    ) -> Result<bool, ParserFailure<E>> {
        loop {
            let location = this.st().location()?;
            this.require_gnu_c_extension(
                location,
                c"local label declarations are a GNU C extension",
            )?;
            this.st().next();
            loop {
                if !this.st().at_identifier(0)? {
                    return this.st().fail();
                }
                let name = this.st().identifier_at(0)?.must();
                let previous = this.local_label_indices_.find(ptr::from_ref(name).cast());
                if previous != PointerMap::kMissing && previous as usize >= first {
                    let location = this.st().location()?;
                    return Err(ParseTokenFailure::Parse(ParseError::new(
                        location,
                        c"duplicate local label declaration",
                    )?)
                    .into());
                }
                let mut spelling = ByteString::from_bytes(name.spelling_bytes())?;
                let count = this.local_label_count_.get();
                this.local_label_count_.set(count.wrapping_add(1));
                {
                    let mut suffix = decimal::unsigned(u64::from(count))?;
                    suffix.insert_prefix(b".local.")?;
                    spelling.append(suffix.as_bytes())?;
                }
                let identity = this.st().intern_bytes(spelling.as_bytes())?;
                let index = this.local_label_bindings_.len() as u32;
                this.local_label_indices_
                    .set(ptr::from_ref(name).cast(), index)?;
                this.local_label_bindings_.push(LocalLabelBinding {
                    name,
                    identity,
                    previous,
                })?;
                this.st().next();
                if !this.st().accept(TokenKind::OP_COMMA)? {
                    break;
                }
            }
            if !this.st().expect(TokenKind::OP_SEMICOLON)? {
                return Ok(false);
            }
            if !Self::at_local_label(this.rb())? {
                return Ok(true);
            }
        }
    }

    /// Parser::parse_compound_statement. The items' frame is open from the
    /// C++ ListFrame to the end, with the LocalLabelScope inside it (both
    /// drop at the end, the labels first, as in the C++).
    #[inline(never)]
    pub(super) fn parse_compound_statement<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        new_scope: bool,
    ) -> Result<Option<Node<'s, CompoundStmt>>, ParserFailure<E>> {
        let location = this.st().location()?;
        let mut stmt = Self::node::<CompoundStmt>(&this, StmtKind::Compound, location)?;
        if !this.st().expect(TokenKind::OP_LBRACE)? {
            return Ok(None);
        }
        let _conflicts = Self::conflict_scope(&this);
        let saved_pragmas = this.c_float_pragmas_.get();
        if this.st().c_source_ {
            // The C++ applies the pragmas to the member in place; the staged
            // call takes a copy, stored back on success (the demand, the only
            // fallible step, comes before any write).
            let mut pragmas = saved_pragmas;
            this.st().tokens().apply_c_float_pragmas(&mut pragmas)?;
            this.c_float_pragmas_.set(pragmas);
            let pragmas = this.c_float_pragmas_.get();
            let contract = pragmas.contract;
            let mut settings = 0;
            if pragmas.fenv == CPragmaSetting::On {
                settings |= Stmt::FenvAccess;
            }
            if contract == CPragmaSetting::On
                || (contract != CPragmaSetting::Off && this.c_contract_by_default_)
            {
                settings |= Stmt::FloatContract;
            }
            if pragmas.complex_range == CPragmaSetting::On {
                settings |= Stmt::ComplexLimitedRange;
            }
            stmt.set(|s| &s.base_.c_float_settings, settings);
        }
        let saved = this.st().scopes().current();
        if new_scope {
            this.st().scopes().push_unnamed(ScopeKind::Block)?;
        }
        this.cells().stmts_.with_children(|items| {
            let local_labels = LocalLabelScope::new(this.host(), Parser::restore_local_labels);
            let mut parsed = !this.st().c_source_
                || !Self::at_local_label(this.rb())?
                || Self::parse_local_labels(this.rb(), local_labels.first)?;
            let mut statements = false;
            while parsed && !this.st().at(TokenKind::OP_RBRACE, 0)? {
                if this.st().tentative_depth() == 0 {
                    this.st().failed_template_lists_.clear();
                    this.st().angle_fences_.clear();
                }
                if this.st().tok(0)?.is_end() {
                    parsed = this.st().fail()?;
                    break;
                }
                let mut declaration_after_label = None;
                let Some(item) =
                    Self::parse_statement(this.rb(), Some(&mut declaration_after_label))?
                else {
                    parsed = false;
                    break;
                };
                if this.c_before_c99_ {
                    if item.kind != StmtKind::Declaration {
                        statements = true;
                    } else if statements {
                        this.require_c_extension(
                            item.location,
                            CEdition::C99,
                            c"a declaration after a statement requires C99",
                        )?;
                    }
                }
                items.push(item)?;
                if let Some(declaration) = declaration_after_label {
                    items.push(declaration)?;
                }
            }
            this.c_float_pragmas_.set(saved_pragmas);
            this.st().scopes().set_current(saved);
            if !parsed {
                return Ok(None);
            }
            let closing_location = this.st().location()?;
            stmt.set(|s| &s.items.closing_location, closing_location);
            if !this.st().expect(TokenKind::OP_RBRACE)? {
                return Ok(None);
            }
            let taken = items.take_children(&mut this.arena())?;
            stmt.set_located_child_list(|s| &s.items, taken);
            Ok(Some(stmt.publish()))
        })
    }

    /// Parser::parse_asm_declaration (D2's caller: `asm ( string-literal ) ;`
    /// at declaration level).
    #[inline(never)]
    pub(super) fn parse_asm_declaration<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Decl>>, ParserFailure<E>> {
        let location = this.st().location()?;
        let mut decl = Self::node::<AsmDecl>(&this, DeclKind::Asm, location)?;
        this.st().next();
        if !this.st().expect(TokenKind::OP_LPAREN)? || !Self::at_string_literal(this.rb())? {
            this.st().fail()?;
            return Ok(None);
        }
        let text = this.st().tokens().spelling_at(0)?;
        decl.set_spelling(|d| &d.text, text);
        this.st().next();
        if !this.st().expect(TokenKind::OP_RPAREN)? || !this.st().expect(TokenKind::OP_SEMICOLON)? {
            return Ok(None);
        }
        let environment = this.st().assembly_environment_.get();
        if environment == u32::MAX {
            this.st().fail()?;
            return Ok(None);
        }
        this.st().assembly_environment_.set(environment + 1);
        Ok(Some(decl.publish().upcast()))
    }

    /// The C++ test `tok(0).is_literal() && (tok(0).flags & kStringLiteral)`
    /// (two demands of the token, as the C++).
    #[inline(always)]
    fn at_string_literal(mut this: Ps<'_, '_, 'a, E>) -> Result<bool, ParserFailure<E>> {
        Ok(this.st().tok(0)?.is_literal() && (this.st().tok(0)?.flags & kStringLiteral) != 0)
    }

    /// Parser::parse_asm (a GNU asm statement). The operand and clobber
    /// lists are C++ vectors (`vector::push`, the C++ growth) moved into the
    /// arena when not empty (`move_drafts`, T-K18); the labels are a vector
    /// of pointers copied when not empty.
    pub(super) fn parse_asm<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Stmt>>, ParserFailure<E>> {
        let location = this.st().location()?;
        let mut stmt = Self::node::<AsmStmt>(&this, StmtKind::Asm, location)?;
        this.st().has_inline_assembly_.set(true);
        let environment = this.st().assembly_environment_.get();
        stmt.set(|s| &s.assembly_environment, environment);
        this.st().next();
        let mut is_goto = false;
        loop {
            if this.st().accept(TokenKind::KW_VOLATILE)? {
                stmt.set(|s| &s.is_volatile, true);
            } else if this.st().accept(TokenKind::KW_INLINE)? {
                stmt.set(|s| &s.is_inline, true);
            } else if this.st().accept(TokenKind::KW_GOTO)? {
                stmt.set(|s| &s.is_goto, true);
                is_goto = true;
            } else {
                break;
            }
        }
        if !this.st().expect(TokenKind::OP_LPAREN)? || !Self::at_string_literal(this.rb())? {
            this.st().fail()?;
            return Ok(None);
        }
        let text = this.st().tokens().spelling_at(0)?;
        stmt.set_spelling(|s| &s.text, text);
        this.st().next();
        let mut outputs: Vec<DraftVal<'s, AsmOperand>> = Vec::new();
        let mut inputs: Vec<DraftVal<'s, AsmOperand>> = Vec::new();
        let mut labels: Vec<Option<Node<'s, GotoStmt>>> = Vec::new();
        let mut clobbers: Vec<DraftVal<'s, SpellingLink>> = Vec::new();
        let mut section = 0u32;
        let mut pending_colons = 0u32;
        loop {
            if pending_colons == 0 {
                if this.st().accept(TokenKind::OP_COLON)? {
                    pending_colons = 1;
                } else if this.st().accept(TokenKind::OP_COLON2)? {
                    pending_colons = 2;
                } else {
                    break;
                }
            }
            pending_colons = pending_colons.wrapping_sub(1);
            section = section.wrapping_add(1);
            if section > if is_goto { 4 } else { 3 } {
                this.st().fail()?;
                return Ok(None);
            }
            if pending_colons != 0
                || this.st().at(TokenKind::OP_COLON, 0)?
                || this.st().at(TokenKind::OP_COLON2, 0)?
                || this.st().at(TokenKind::OP_RPAREN, 0)?
            {
                continue;
            }
            loop {
                if section == 4 {
                    if !this.st().at_identifier(0)? {
                        this.st().fail()?;
                        return Ok(None);
                    }
                    let location = this.st().location()?;
                    let mut label = Self::node::<GotoStmt>(&this, StmtKind::Goto, location)?;
                    let name = this.st().identifier_at(0)?.must();
                    let target = Self::local_label_ident(&this, name);
                    label.set_ident(|l| &l.label, Some(target));
                    if !ptr::eq(target, name) {
                        label.set_ident(|l| &l.asm_spelling, Some(name));
                    }
                    vector::push(&mut labels, Some(label.publish()))?;
                    this.st().next();
                } else if section == 3 {
                    if !Self::at_string_literal(this.rb())? {
                        this.st().fail()?;
                        return Ok(None);
                    }
                    let mut clobber = DraftVal::<SpellingLink>::zeroed();
                    clobber.set_spelling(|c| c, this.st().tokens().spelling_at(0)?);
                    vector::push(&mut clobbers, clobber)?;
                    this.st().next();
                } else {
                    let mut operand = DraftVal::<AsmOperand>::zeroed();
                    let location = this.st().location()?;
                    operand.set(|o| &o.location, location);
                    if this.st().accept(TokenKind::OP_LSQUARE)? {
                        if !this.st().at_identifier(0)? {
                            this.st().fail()?;
                            return Ok(None);
                        }
                        operand.set_ident(|o| &o.name, this.st().identifier_at(0)?);
                        this.st().next();
                        if !this.st().expect(TokenKind::OP_RSQUARE)? {
                            return Ok(None);
                        }
                    }
                    if !Self::at_string_literal(this.rb())? {
                        this.st().fail()?;
                        return Ok(None);
                    }
                    operand.set_spelling(|o| &o.constraint, this.st().tokens().spelling_at(0)?);
                    this.st().next();
                    if !this.st().expect(TokenKind::OP_LPAREN)? {
                        return Ok(None);
                    }
                    let expression = G::parse_expression(this.rb())?;
                    operand.set_child(|o| &o.expression, expression);
                    if expression.is_none() || !this.st().expect(TokenKind::OP_RPAREN)? {
                        return Ok(None);
                    }
                    vector::push(
                        if section == 1 {
                            &mut outputs
                        } else {
                            &mut inputs
                        },
                        operand,
                    )?;
                }
                if !this.st().accept(TokenKind::OP_COMMA)? {
                    break;
                }
            }
        }
        if !this.st().expect(TokenKind::OP_RPAREN)? || !this.st().expect(TokenKind::OP_SEMICOLON)? {
            return Ok(None);
        }
        stmt.set(|s| &s.is_extended, section != 0);
        if !labels.is_empty() {
            let labels = this.arena().copy_slice(&labels)?;
            stmt.set_opt_child_nodes(|s| &s.labels, labels.as_slice());
        }
        let outputs = this.arena().move_drafts(outputs)?;
        stmt.set_list(|s| &s.outputs, outputs);
        let inputs = this.arena().move_drafts(inputs)?;
        stmt.set_list(|s| &s.inputs, inputs);
        let clobbers = this.arena().move_drafts(clobbers)?;
        stmt.set_list(|s| &s.clobbers, clobbers);
        Ok(Some(stmt.publish().upcast()))
    }

    /// Parser::parse_statement. `declaration_after_label` is the enclosing
    /// compound statement's slot for a C23 declaration after a label (None
    /// elsewhere; the C++ out-pointer, kept on this hot path).
    pub(super) fn parse_statement<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        declaration_after_label: Option<&mut Option<Node<'s, Stmt>>>,
    ) -> Result<Option<Node<'s, Stmt>>, ParserFailure<E>> {
        let _nesting = NestingGuard::new(this.cells())?;
        let mut labels = Vec::new();
        let mut body = loop {
            let following = this.st().tok(0)?;
            if !labels.is_empty()
                && this.st().c_source_
                && declaration_after_label.is_some()
                && following.is(TokenKind::OP_RBRACE)
            {
                this.require_c_extension_token(
                    &following,
                    CEdition::C23,
                    c"a label at the end of a compound statement requires C23",
                )?;
            } else {
                let mut attributes = AttributeChain::new();
                if !Self::collect_attributes(this.rb(), &mut attributes, CAlignment::EndAttributes)?
                {
                    return Ok(None);
                }
                let token = this.st().tok(0)?;
                let start = token.location;
                if token.is(TokenKind::KW_CASE) {
                    let mut label = Self::node::<CaseStmt>(&this, StmtKind::Case, start)?;
                    this.st().next();
                    let value = G::parse_expression(this.rb())?;
                    label.set_child(|l| &l.value, value);
                    if this.st().c_source_ && this.st().accept(TokenKind::OP_DOTS)? {
                        this.require_gnu_c_extension(start, c"case ranges are a GNU C extension")?;
                        let Some(last) = G::parse_expression(this.rb())? else {
                            return Ok(None);
                        };
                        let mut range_end = Self::draft::<CaseRangeEnd>(&this)?;
                        range_end.set_child(|r| &r.expression, Some(last));
                        label.set_opt_ref(|l| &l.range_end, Some(range_end.publish_ref()));
                    }
                    if value.is_none() || !this.st().expect(TokenKind::OP_COLON)? {
                        return Ok(None);
                    }
                    vector::push(&mut labels, PendingLabel::Case(label))?;
                    continue;
                }
                if token.is(TokenKind::KW_DEFAULT)
                    || (token.is_identifier() && this.st().at(TokenKind::OP_COLON, 1)?)
                {
                    let kind = if token.is_identifier() {
                        StmtKind::Labeled
                    } else {
                        StmtKind::Default
                    };
                    let mut label = Self::node::<LabeledStmt>(&this, kind, start)?;
                    if token.is_identifier() {
                        let name = this.st().identifier_at(0)?.must();
                        label.set_ident(|l| &l.label, Some(Self::local_label_ident(&this, name)));
                    }
                    this.st().next();
                    if !this.st().expect(TokenKind::OP_COLON)? {
                        return Ok(None);
                    }
                    vector::push(&mut labels, PendingLabel::NamedOrDefault(label))?;
                    continue;
                }
                let Some(body) =
                    Self::parse_unlabeled_statement(this.rb(), attributes.head(), token)?
                else {
                    return Ok(None);
                };
                if labels.is_empty() || !this.st().c_source_ || body.kind != StmtKind::Declaration {
                    break body;
                }
                let Some(slot) = declaration_after_label else {
                    return Err(ParseTokenFailure::Parse(ParseError::new(
                        following.location,
                        c"a label before a declaration requires an enclosing compound statement",
                    )?)
                    .into());
                };
                this.require_c_extension_token(
                    &following,
                    CEdition::C23,
                    c"a label before a declaration requires C23",
                )?;
                *slot = Some(body);
            }
            // A C23 free label has an implicit null statement.
            let empty =
                Self::node::<ExpressionStmt>(&this, StmtKind::Expression, following.location)?;
            break empty.publish().upcast();
        };
        for label in labels.into_iter().rev() {
            body = match label {
                PendingLabel::Case(mut label) => {
                    label.set_child(|l| &l.body, Some(body));
                    label.publish().upcast()
                }
                PendingLabel::NamedOrDefault(mut label) => {
                    label.set_child(|l| &l.body, Some(body));
                    label.publish().upcast()
                }
            };
        }
        Ok(Some(body))
    }

    fn parse_unlabeled_statement<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        attributes: Option<RefNode<'s, Attribute>>,
        token: ParseToken,
    ) -> Result<Option<Node<'s, Stmt>>, ParserFailure<E>> {
        let start = token.location;
        if Self::is_statement_coroutine_keyword(this.rb(), &token, TokenKind::KW_CO_RETURN, 2)? {
            this.st().next();
            let mut operand = None;
            if !this.st().at(TokenKind::OP_SEMICOLON, 0)? {
                operand = if this.st().at(TokenKind::OP_LBRACE, 0)? {
                    G::parse_braced_init_list(this.rb())?.map(Node::upcast)
                } else {
                    G::parse_expression(this.rb())?
                };
                if operand.is_none() {
                    return Ok(None);
                }
            }
            if !this.st().expect(TokenKind::OP_SEMICOLON)? {
                return Ok(None);
            }
            let mut stmt = Self::node::<ExpressionStmt>(&this, StmtKind::Expression, start)?;
            let expression =
                Self::coroutine_operation(this.rb(), TokenKind::KW_CO_RETURN, operand, start)?;
            stmt.set_child(|s| &s.expression, expression);
            return Ok(Some(stmt.publish().upcast()));
        }
        let part = if token.is_identifier() {
            let identifier = this.st().identifier_at(0)?.must();
            this.st().gnu_names_.kind(identifier)
        } else {
            0
        };
        if Self::is_statement_coroutine_keyword(this.rb(), &token, TokenKind::KW_CO_AWAIT, 0)?
            || Self::is_statement_coroutine_keyword(this.rb(), &token, TokenKind::KW_CO_YIELD, 1)?
            || part == GnuNames::kRealPart
            || part == GnuNames::kImagPart
        {
            return Self::parse_expression_statement(this);
        }
        if token.kind != ParseTokenKind::Simple {
            return Self::parse_declaration_or_expression_statement(this, attributes);
        }
        match token.simple {
            TokenKind::OP_LBRACE => {
                Ok(Self::parse_compound_statement(this, true)?.map(Node::upcast))
            }
            TokenKind::KW_IF | TokenKind::KW_SWITCH | TokenKind::KW_WHILE | TokenKind::KW_FOR => {
                // C++ HeadNamesSpecialized(tok(2), tok(3), scopes_); the
                // pinned C++ build evaluates the second token argument first.
                let specialized = this.st().scopes().any_member_conflicts() && {
                    let next = this.st().tok(3)?;
                    let name = this.st().tok(2)?;
                    name.is_identifier()
                        && (next.is(TokenKind::OP_LT) || next.is(TokenKind::OP_COLON2))
                        && {
                            let identifier = this.st().identifier_at(2)?.must();
                            this.st().scopes().member_conflicts(identifier)
                        }
                };
                if specialized {
                    return Self::read_statement(this, Self::parse_control_reading, None);
                }
                match token.simple {
                    TokenKind::KW_IF => Self::parse_if(this),
                    TokenKind::KW_SWITCH => Self::parse_loop_or_switch(this, StmtKind::Switch),
                    TokenKind::KW_WHILE => Self::parse_loop_or_switch(this, StmtKind::While),
                    _ => Self::parse_for(this),
                }
            }
            TokenKind::KW_DO => Self::parse_do(this),
            TokenKind::KW_TRY => Self::parse_try(this),
            TokenKind::KW_BREAK | TokenKind::KW_CONTINUE => {
                let kind = if token.simple == TokenKind::KW_BREAK {
                    StmtKind::Break
                } else {
                    StmtKind::Continue
                };
                let jump = Self::node::<Stmt>(&this, kind, start)?;
                this.st().next();
                Ok(if this.st().expect(TokenKind::OP_SEMICOLON)? {
                    Some(jump.publish_bare())
                } else {
                    None
                })
            }
            TokenKind::KW_GOTO => {
                let mut jump = Self::node::<GotoStmt>(&this, StmtKind::Goto, start)?;
                this.st().next();
                if this.st().accept(TokenKind::OP_STAR)? {
                    let target = G::parse_expression(this.rb())?;
                    jump.set_child(|j| &j.target, target);
                    return Ok(
                        if target.is_some() && this.st().expect(TokenKind::OP_SEMICOLON)? {
                            Some(jump.publish().upcast())
                        } else {
                            None
                        },
                    );
                }
                let Some(name) = this.st().identifier_at(0)? else {
                    this.st().fail()?;
                    return Ok(None);
                };
                jump.set_ident(|j| &j.label, Some(Self::local_label_ident(&this, name)));
                this.st().next();
                Ok(if this.st().expect(TokenKind::OP_SEMICOLON)? {
                    Some(jump.publish().upcast())
                } else {
                    None
                })
            }
            TokenKind::KW_RETURN | TokenKind::KW_THROW => {
                Self::read_statement(this, Self::parse_value_statement, None)
            }
            TokenKind::KW_ASM => Self::parse_asm(this),
            _ => Self::parse_declaration_or_expression_statement(this, attributes),
        }
    }

    /// Parser::parse_for. The range-for attempt is one region with the
    /// specifiers' frame left to the caller (`tentative_with_frame`): what
    /// the C++ does after `commit()` (the RangeForStmt, the frame's take,
    /// the bindings, the range and the body) runs after `Kept`, with the
    /// frame still open.
    pub(super) fn parse_for<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Stmt>>, ParserFailure<E>> {
        let start = this.st().location()?;
        this.st().next();
        if !this.st().expect(TokenKind::OP_LPAREN)? {
            return Ok(None);
        }
        let saved = this.st().scopes().current();
        if !this.c_before_c99_ {
            this.st().scopes().push_unnamed(ScopeKind::Block)?;
        }
        let mut attributes = AttributeChain::new();
        if this.st().at_attribute(0)?
            && !Self::collect_attributes(this.rb(), &mut attributes, CAlignment::EndAttributes)?
        {
            this.st().scopes().set_current(saved);
            return Ok(None);
        }
        let attributes = attributes.head();
        let mut tentative = false;
        if !this.st().c_source_ && Self::statement_starts_declaration(this.rb(), &mut tentative)? {
            // The region's SpecifierInfo is kept as S-10's workaround (a
            // marker holding 'a does not lift): its unbranded members are
            // written to `info` right before Kept, its one link (type_name)
            // is lifted and stored after.
            let mut info = SpecifierInfo::<'a, Linked<'s>>::ZEROED;
            let ranged = this.cells().specs_.with_records(|specifiers| {
                // The hidden identifier belongs to the translation unit.
                // Only the declarators need the committed region's lifetime.
                let mut hidden = None;
                let attempt = Self::tentative_with_frame::<
                    DeclSpecifier,
                    (),
                    (
                        Option<LiftRefNode<Name>>,
                        Option<LiftRefNode<Declarator>>,
                        (LiftVal<TokenKind>, LiftVec<LiftRefNode<Declarator>>),
                    ),
                    (),
                >(
                    this.rb(),
                    specifiers,
                    (),
                    |mut q, specifiers, (), _| {
                        let mut local = SpecifierInfo::<'a, Linked<'_>>::ZEROED;
                        let specified = G::parse_decl_specifier_seq(
                            q.rb(),
                            specifiers,
                            &mut local,
                            true,
                            false,
                            CAlignment::Declaration,
                        )? && local.has_type;
                        if specified && q.at_structured_binding()? {
                            let mut rf = TokenKind::OP_COMMA;
                            let mut names = Vec::new();
                            if G::parse_binding_names(q.rb(), &mut rf, &mut hidden, &mut names)?
                                && q.st().accept(TokenKind::OP_COLON)?
                            {
                                info = Self::info_without_link(&local);
                                let kept = (local.type_name, None, (rf, names));
                                return Ok(Speculated::Kept(kept));
                            }
                        } else if specified {
                            let declarator = G::parse_declarator(q.rb(), DeclaratorMode::Named)?;
                            if let Some(declarator) = declarator
                                && !q.st().c_source_
                                && q.st().accept(TokenKind::OP_COLON)?
                            {
                                info = Self::info_without_link(&local);
                                let binding = (TokenKind::OP_COMMA, Vec::new());
                                return Ok(Speculated::Kept((
                                    local.type_name,
                                    Some(declarator),
                                    binding,
                                )));
                            }
                        }
                        Ok(Speculated::Rewound(()))
                    },
                )?;
                let Speculated::Kept((type_name, declarator, (rf, names))) = attempt else {
                    return Ok::<_, ParserFailure<E>>(None);
                };
                info.type_name = type_name;
                let mut result = None;
                let mut stmt = Self::node::<RangeForStmt>(&this, StmtKind::RangeFor, start)?;
                let taken = specifiers.take(&mut this.arena())?;
                stmt.set_list(|s| &s.specifiers, taken);
                if let Some(declarator) = declarator {
                    stmt.set_opt_ref(|s| &s.declarator, Some(declarator));
                    G::declare_declarator(this.rb(), declarator, &info)?;
                    let range = Self::parse_range(this.rb())?;
                    stmt.set_child(|s| &s.range, range);
                    if range.is_some() && this.st().expect(TokenKind::OP_RPAREN)? {
                        let body = Self::parse_statement(this.rb(), None)?;
                        stmt.set_child(|s| &s.body, body);
                        if body.is_some() {
                            result = Some(stmt.publish().upcast());
                        }
                    }
                } else {
                    let hidden = hidden.expect("successful binding parse produced its hidden name");
                    let declarator = G::binding_declarator(this.rb(), hidden, rf, start)?;
                    stmt.set_opt_ref(|s| &s.declarator, declarator);
                    stmt.set(
                        |s| &s.array_decomposition_by_value,
                        rf == TokenKind::OP_COMMA,
                    );
                    let mut object = DraftVal::<InitDeclarator>::zeroed();
                    let declarator = G::binding_declarator(this.rb(), hidden, rf, start)?;
                    object.set_opt_ref(|o| &o.declarator, declarator);
                    let mut bindings = Self::node::<SimpleDecl>(&this, DeclKind::Simple, start)?;
                    bindings.set_list(|b| &b.specifiers, taken);
                    let declarators = G::binding_declarators(this.rb(), &names, &info, object)?;
                    bindings.set_list(|b| &b.declarators, declarators);
                    bindings.set(|b| &b.decomposition, true);
                    let range = Self::parse_range(this.rb())?;
                    stmt.set_child(|s| &s.range, range);
                    let body = if range.is_some() && this.st().expect(TokenKind::OP_RPAREN)? {
                        Self::parse_statement(this.rb(), None)?
                    } else {
                        None
                    };
                    if let Some(body) = body {
                        let mut declaration =
                            Self::node::<DeclarationStmt>(&this, StmtKind::Declaration, start)?;
                        declaration
                            .set_child(|d| &d.declaration, Some(bindings.publish().upcast()));
                        let declaration = declaration.publish().upcast();
                        let mut block =
                            Self::node::<CompoundStmt>(&this, StmtKind::Compound, start)?;
                        let items = this.cells().stmts_.with_children(|items| {
                            items.push(declaration)?;
                            items.push(body)?;
                            items.take_children(&mut this.arena())
                        })?;
                        block.set_located_child_list(|b| &b.items, items);
                        stmt.set_child(|s| &s.body, Some(block.publish().upcast()));
                        result = Some(stmt.publish().upcast());
                    }
                }
                this.st().scopes().set_current(saved);
                Ok(Some(result))
            })?;
            if let Some(result) = ranged {
                return Ok(result);
            }
        }
        let mut stmt = Self::node::<ForStmt>(&this, StmtKind::For, start)?;
        let mut parsed = true;
        let mut readings = None;
        if !this.st().accept(TokenKind::OP_SEMICOLON)? {
            let init = if this.c_before_c99_ {
                Self::parse_statement_reading_scoped(this.rb(), attributes, true)?
            } else {
                Self::parse_declaration_or_expression_statement(this.rb(), attributes)?
            };
            if let Some(init) = init {
                match init.kind {
                    StmtKind::Declaration => {
                        let declaration = init
                            .cast::<DeclarationStmt>()
                            .get()
                            .declaration
                            .get()
                            .must();
                        if this.c_before_c99_ {
                            this.require_c_extension(
                                declaration.location,
                                CEdition::C99,
                                c"a for-loop declaration requires C99",
                            )?;
                        }
                        if declaration.kind != DeclKind::Simple
                            && declaration.kind != DeclKind::Class
                            && declaration.kind != DeclKind::Enum
                            && !(this.st().c_source_ && declaration.kind == DeclKind::StaticAssert)
                        {
                            this.st().fail()?;
                            parsed = false;
                        }
                        stmt.set_child(|s| &s.init_declaration, Some(declaration));
                    }
                    StmtKind::Ambiguous => readings = Some(init),
                    _ => {
                        let expression = init.cast::<ExpressionStmt>().get().expression.get();
                        stmt.set_child(|s| &s.init_expression, expression);
                    }
                }
            } else {
                parsed = false;
            }
        }
        if parsed && !this.st().at(TokenKind::OP_SEMICOLON, 0)? {
            let mut condition = Self::draft::<Condition>(&this)?;
            parsed = Self::parse_condition(this.rb(), &mut condition)?;
            stmt.set_opt_ref(|s| &s.condition, Some(condition.publish_ref()));
        }
        parsed = parsed && this.st().expect(TokenKind::OP_SEMICOLON)?;
        if parsed && !this.st().at(TokenKind::OP_RPAREN, 0)? {
            let iteration = G::parse_expression(this.rb())?;
            stmt.set_child(|s| &s.iteration, iteration);
            parsed = iteration.is_some();
        }
        parsed = parsed && this.st().expect(TokenKind::OP_RPAREN)?;
        if parsed {
            let body = Self::parse_control_body(this.rb())?;
            stmt.set_child(|s| &s.body, body);
            parsed = body.is_some();
        }
        this.st().scopes().set_current(saved);
        if !parsed {
            return Ok(None);
        }
        let stmt = stmt.publish().upcast();
        let Some(readings) = readings else {
            return Ok(Some(stmt));
        };
        let mut block = Self::node::<CompoundStmt>(&this, StmtKind::Compound, start)?;
        let items = this.cells().stmts_.with_children(|items| {
            items.push(readings)?;
            items.push(stmt)?;
            items.take_children(&mut this.arena())
        })?;
        block.set_located_child_list(|b| &b.items, items);
        Ok(Some(block.publish().upcast()))
    }

    /// `info`'s members but its one link (`type_name`, None) at another
    /// brand: S-10's workaround for keeping a region's SpecifierInfo (the
    /// caller stores the lifted link after the region).
    #[inline(always)]
    fn info_without_link<'x, 'y>(
        info: &SpecifierInfo<'a, Linked<'x>>,
    ) -> SpecifierInfo<'a, Linked<'y>> {
        SpecifierInfo {
            has_type: info.has_type,
            c_auto_type: info.c_auto_type,
            c_auto_storage: info.c_auto_storage,
            has_typedef: info.has_typedef,
            has_friend: info.has_friend,
            defines_type: info.defines_type,
            type_scope: info.type_scope,
            type_template_member: info.type_template_member,
            type_name: None,
            type_name_info: info.type_name_info,
            type_mentions: info.type_mentions,
            only_int: info.only_int,
            sign_only: info.sign_only,
            complex_only: info.complex_only,
        }
    }

    /// The range of a range-for (parse_for's two arms):
    /// `at('{') ? parse_braced_init_list() : parse_expression()`.
    #[inline(always)]
    fn parse_range<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        Ok(if this.st().at(TokenKind::OP_LBRACE, 0)? {
            G::parse_braced_init_list(this)?.map(Node::upcast)
        } else {
            G::parse_expression(this)?
        })
    }
}

impl<'a, E: ParserThrown> Parser<'a, E> {
    pub(super) fn restore_local_labels(&self, first: usize) -> Result<(), BadAlloc> {
        // Copy each active binding before writing the map and popping it.
        while self.local_label_bindings_.len() > first {
            let binding = self.local_label_bindings_.last().unwrap();
            self.local_label_indices_
                .set(ptr::from_ref(binding.name).cast(), binding.previous)?;
            self.local_label_bindings_.pop();
        }
        Ok(())
    }
}
