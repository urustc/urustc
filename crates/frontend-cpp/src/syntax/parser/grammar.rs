//! Translation of dev/src/syntax/parser.cpp.
#![forbid(unsafe_code)]
use super::arena_h::Arena;
use super::ast_h::*;
use super::identifier_table_h::Identifier;
use super::identifier_table_h::IdentifierTable;
use super::name_scopes_h::ScopeRef;
use super::parse_token_stream_h::{ParseError, ParseTokenFailure};
use super::parse_token_stream_h::{ParseToken, ParseTokenStream, kQuietSystemToken};
use super::parser_constraints::ConstraintDeps;
use super::parser_h::{DeclContext, NameInfo, NameMode};
use super::parser_h::{Parser, ParserOwner};
use super::parser_regions_h::SpeculationBoundary;
use super::parser_stage::{
    BodyQueue, LambdaMarks, LambdaQueue, Ps, QueueMark, QueuedBody, ReadingLambdas, Staged,
    StagedParser,
};
use super::parser_state_h::ParserState;
use super::parser_state_h::{FunctionBodySyntaxScope, ParserFailure, ParserThrown};
use super::source_language_h::CEdition;
use super::token_kind_h::TokenKind;
use crate::compat::node::{DraftVal, LateRecord, Node, RefNode};
use crate::compat::reentrant::Slot;
use crate::compat::scratch_list_h::{NodeFrame, RecordFrame};
use crate::compat::stage::{ManagedStage, StageHost};
use crate::compat::zeroed::Zeroed;
use std::cell::Cell;
use std::ffi::CStr;

/// What the staged functions of parser.cpp call in other files.
pub(super) trait UnitDeps<'a, E: ParserThrown>: ConstraintDeps<'a, E> {
    /// Parser::parse_lambda_body (lane E2).
    fn parse_lambda_body<'s>(
        this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, CompoundStmt>>, ParserFailure<E>>;
    /// Parser::parse_compound_statement (lane T).
    fn parse_compound_statement<'s>(
        this: Ps<'_, 's, 'a, E>,
        new_scope: bool,
    ) -> Result<Option<Node<'s, CompoundStmt>>, ParserFailure<E>>;
    /// Parser::parse_handler (lane T): fills the zeroed draft, true if a
    /// handler parsed.
    fn parse_handler<'s>(
        this: Ps<'_, 's, 'a, E>,
        handler: &mut DraftVal<'s, Handler>,
    ) -> Result<bool, ParserFailure<E>>;
    /// Parser::parse_declaration (lane D2): `None` if no declaration parsed.
    fn parse_declaration<'s>(
        this: Ps<'_, 's, 'a, E>,
        context: DeclContext,
        leading: Option<RefNode<'s, Attribute>>,
    ) -> Result<Option<Node<'s, Decl>>, ParserFailure<E>>;
    /// Parser::parse_braced_init_list (lane E2).
    fn parse_braced_init_list<'s>(
        this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, BracedInitList>>, ParserFailure<E>>;
    /// Parser::parse_expression_list (lane E2; the agreed signature, contract
    /// 5.2).
    fn parse_expression_list<'s>(
        this: Ps<'_, 's, 'a, E>,
        list: &mut NodeFrame<'_, 's, Expr>,
        close: TokenKind,
    ) -> Result<bool, ParserFailure<E>>;
}

impl<'a, E: ParserThrown, G: UnitDeps<'a, E>> Staged<'a, E, G> {
    /// Parser::parse_translation_unit: records the stack base the nesting
    /// guards measure from (the marker's address, observed as a number),
    /// then the declaration sequence to the end of file, then the unit:
    /// requested after the sequence and before the list is taken, as the
    /// C++ orders the two requests.
    #[inline(never)]
    pub(super) fn parse_translation_unit<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<RefNode<'s, TranslationUnit>>, ParserFailure<E>> {
        let marker = 0u8;
        this.st().stack_base_.set((&marker as *const u8) as usize);
        this.cells().decls_.with_nodes(|list| {
            if !Self::parse_declaration_seq(this.rb(), list, false, DeclContext::Namespace)? {
                return Ok(None);
            }
            let mut unit = Self::draft::<TranslationUnit>(&this)?;
            let declarations = list.take_opt_children(&mut this.arena())?;
            unit.set_opt_child_list(|u| &u.declarations, declarations);
            unit.set(
                |u| &u.assembly_declarations,
                this.st().assembly_environment_.get(),
            );
            unit.set(
                |u| &u.has_inline_assembly,
                this.st().has_inline_assembly_.get(),
            );
            Ok(Some(unit.publish_ref()))
        })
    }

    /// Parser::parse_declaration_seq: declarations to a closing brace
    /// (`until_brace`) or to the end of file, each pushed on `list`. At
    /// every declaration outside speculation the template-list and angle
    /// caches are cleared; in C the published floating pragmas are applied
    /// first (to a copy of the parser's member, stored back after the one
    /// demand, the only fallible step, succeeded).
    #[inline(never)]
    pub(super) fn parse_declaration_seq<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        list: &mut NodeFrame<'_, 's, Decl>,
        until_brace: bool,
        context: DeclContext,
    ) -> Result<bool, ParserFailure<E>> {
        loop {
            if this.st().tentative_depth() == 0 {
                this.st().failed_template_lists_.clear();
                this.st().angle_fences_.clear();
            }
            if until_brace && this.st().at(TokenKind::OP_RBRACE, 0)? {
                return Ok(true);
            }
            if this.st().tok(0)?.is_end() {
                return if until_brace {
                    this.st().fail()
                } else {
                    Ok(true)
                };
            }
            if this.st().c_source_ {
                let mut pragmas = this.host().c_float_pragmas_.get();
                this.st().tokens().apply_c_float_pragmas(&mut pragmas)?;
                this.host().c_float_pragmas_.set(pragmas);
            }
            let Some(decl) = G::parse_declaration(this.rb(), context, None)? else {
                return Ok(false);
            };
            list.push(Some(decl))?;
        }
    }

    /// Parser::parse_deferred_bodies: the outermost class is complete, so
    /// each captured body is parsed once, in its function's scope (bodies of
    /// local classes queue and finish at their own class's end). The queue's
    /// length is read again each round, as the C++ reads `deferred_.size()`.
    #[inline(never)]
    pub(super) fn parse_deferred_bodies<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        first: QueueMark<'s, BodyQueue>,
    ) -> Result<bool, ParserFailure<E>> {
        let mut i = first.len();
        while i < Self::deferred_len(&this) {
            let entry = Self::deferred_take(&this, &first, i);
            #[cfg(not(feature = "telemetry-off"))]
            {
                let count = this.st().deferred_count_.get();
                this.st().deferred_count_.set(count.wrapping_add(1));
            }
            #[cfg(feature = "telemetry-off")]
            {
                let mut value = this.st().deferred_count_.get();
                value.pre_increment();
                this.st().deferred_count_.set(value);
            }
            let parsed = Self::with_replayed_run(&mut this, entry.run(), |mut this| {
                let saved = this.st().scopes_.enter(entry.scope);
                let saved_angle = this.st().angle_.get();
                this.st().angle_.set(false);
                let mut parsed = Self::parse_function_body(
                    this.rb(),
                    &entry.target,
                    entry.allow_ctor_initializer,
                )?;
                if parsed && !this.st().tok(0)?.is_end() {
                    parsed = this.st().fail()?;
                }
                this.st().angle_.set(saved_angle);
                this.st().scopes_.set_current(saved);
                Ok::<bool, ParserFailure<E>>(parsed)
            })??;
            if !parsed {
                return Ok(false);
            }
            i += 1;
        }
        Self::deferred_truncate(&this, first);
        Ok(true)
    }

    /// Parser::parse_function_body: an optional `try`, the ctor-initializer
    /// where allowed, the compound statement and a function-try-block's
    /// handlers, filled into the body's late members. The body starts with
    /// an empty reserved-call slot and pending templates off; on every exit
    /// the body records the slot and the enclosing one comes back (C++
    /// ReservedCall's destructor, after the frame and the syntax scope).
    /// The try statement is requested before the handler list is taken, as
    /// the C++ orders the two requests, and linked once complete (the C++
    /// links it first: only a reader after a failed request, which ends the
    /// parse, could tell).
    #[inline(never)]
    pub(super) fn parse_function_body<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        body: &LateRecord<'s, FunctionBody>,
        allow_ctor_initializer: bool,
    ) -> Result<bool, ParserFailure<E>> {
        body.fill_ref(|b| &b.ctor_initializer, None);
        body.fill_child(|b| &b.try_block, None);
        let _reserved = ReservedCall::new(&this.host().reserved_call_, body);
        let try_block = this.st().accept(TokenKind::KW_TRY)?;
        if allow_ctor_initializer && this.st().at(TokenKind::OP_COLON, 0)? {
            let initializer = Self::parse_ctor_initializer(this.rb())?;
            body.fill_ref(|b| &b.ctor_initializer, initializer);
            if initializer.is_none() {
                return Ok(false);
            }
        }
        let saved_template = this.st().pending_template_.get();
        this.st().pending_template_.set(false);
        let _syntax_scope = FunctionBodySyntaxScope::new(&this.cells().function_body_syntax_);
        let compound = G::parse_compound_statement(this.rb(), true)?;
        body.fill_child(|b| &b.body, compound);
        this.st().pending_template_.set(saved_template);
        let Some(compound) = compound else {
            return Ok(false);
        };
        compound
            .base_
            .function_body_syntax
            .set(this.st().function_body_syntax_.get());
        if !try_block {
            return Ok(true);
        }
        this.cells().handlers_.with_records(|handlers| {
            if !Self::parse_handlers(this.rb(), handlers)? {
                return Ok(false);
            }
            compound
                .base_
                .function_body_syntax
                .set(this.st().function_body_syntax_.get());
            let location = compound.base_.location;
            let mut statement = Self::node::<TryStmt>(&this, StmtKind::Try, location)?;
            statement.set_child(|t| &t.body, Some(compound));
            let handlers = handlers.take(&mut this.arena())?;
            statement.set_list(|t| &t.handlers, handlers);
            body.fill_child(|b| &b.try_block, Some(statement.publish()));
            Ok(true)
        })
    }

    /// Parser::parse_ctor_initializer: `:` and the mem-initializers, separated
    /// by commas. The record is requested first (C++ `make` before the
    /// members), a decltype member's name after its operand and before its
    /// one component's copy, as the C++ orders those requests.
    pub(super) fn parse_ctor_initializer<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<RefNode<'s, CtorInitializer>>, ParserFailure<E>> {
        let mut initializer = Self::draft::<CtorInitializer>(&this)?;
        let location = this.st().location()?;
        initializer.set(|i| &i.location, location);
        if !this.st().expect(TokenKind::OP_COLON)? {
            return Ok(None);
        }
        this.cells().mem_inits_.with_records(|members| {
            loop {
                let mut member = DraftVal::<MemInitializer>::zeroed();
                let location = this.st().location()?;
                member.set(|m| &m.location, location);
                let mentions = this.st().pack_mentions_.get();
                let name = if this.st().at(TokenKind::KW_DECLTYPE, 0)? {
                    let mut component = DraftVal::<NameComponent>::zeroed();
                    let location = this.st().location()?;
                    component.update_tagged_head(
                        |c| &c.head,
                        |h| {
                            h.kind = NameComponentKind::Decltype;
                            h.location = location;
                        },
                    );
                    this.st().next();
                    let operand = Self::parse_decltype_operand(this.rb())?;
                    component.set_tagged_n2(|c| &c.head, operand);
                    if operand.is_none() {
                        return Ok(None);
                    }
                    let mut name = Self::draft::<Name>(&this)?;
                    name.set(|n| &n.global, false);
                    name.set(|n| &n.location, location);
                    let components = this.arena().copy_drafts([component])?;
                    name.set_list(|n| &n.components, components);
                    Some(name.publish_ref())
                } else {
                    let mut info = NameInfo::ZEROED;
                    G::parse_name(this.rb(), NameMode::Type, &mut info)?
                };
                let Some(name) = name else {
                    return Ok(None);
                };
                member.set_ref(|m| &m.name, Some(name));
                if this.st().at(TokenKind::OP_LBRACE, 0)? {
                    member.set(|m| &m.braced, true);
                    let list = G::parse_braced_init_list(this.rb())?;
                    member.set_child(|m| &m.list, list);
                    if list.is_none() {
                        return Ok(None);
                    }
                } else {
                    if !this.st().expect(TokenKind::OP_LPAREN)? {
                        return Ok(None);
                    }
                    let arguments = this.cells().exprs_.with_nodes(|arguments| {
                        if !G::parse_expression_list(this.rb(), arguments, TokenKind::OP_RPAREN)? {
                            return Ok::<_, ParserFailure<E>>(None);
                        }
                        Ok(Some(arguments.take_opt_children(&mut this.arena())?))
                    })?;
                    let Some(arguments) = arguments else {
                        return Ok(None);
                    };
                    member.set_opt_child_list(|m| &m.arguments, arguments);
                }
                let pack = this.st().accept(TokenKind::OP_DOTS)?;
                member.set(|m| &m.pack, pack);
                if pack {
                    this.st().pack_mentions_.set(mentions);
                }
                members.push(member)?;
                if !this.st().accept(TokenKind::OP_COMMA)? {
                    break;
                }
            }
            let initializers = members.take(&mut this.arena())?;
            initializer.set_list(|i| &i.initializers, initializers);
            Ok(Some(initializer.publish_ref()))
        })
    }

    /// Parser::parse_handlers: the handler-seq of a try block or a
    /// function-try-block (at least one `catch`); each handler is pushed
    /// after it parsed.
    #[inline(never)]
    pub(super) fn parse_handlers<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        handlers: &mut RecordFrame<'_, 's, Handler>,
    ) -> Result<bool, ParserFailure<E>> {
        if !this.st().at(TokenKind::KW_CATCH, 0)? {
            return this.st().fail();
        }
        while this.st().at(TokenKind::KW_CATCH, 0)? {
            let mut handler = DraftVal::zeroed();
            if !G::parse_handler(this.rb(), &mut handler)? {
                return Ok(false);
            }
            handlers.push(handler)?;
        }
        Ok(true)
    }

    /// Parser::parse_deferred_lambdas: the commit hook of every region but
    /// a statement's reading.
    #[inline(never)]
    pub(super) fn parse_deferred_lambdas<'s>(
        this: Ps<'_, 's, 'a, E>,
        first: QueueMark<'s, LambdaQueue>,
    ) -> Result<(), ParserFailure<E>> {
        Self::deferred_lambdas(this, first)
    }

    /// Parser::parse_deferred_reading_lambdas: the commit hook of a
    /// statement's reading (its shared bodies need no undo entry).
    #[inline(never)]
    pub(super) fn parse_deferred_reading_lambdas<'s>(
        this: Ps<'_, 's, 'a, E>,
        first: QueueMark<'s, ReadingLambdas>,
    ) -> Result<(), ParserFailure<E>> {
        Self::deferred_lambdas(this, first)
    }

    /// C++ `Parser::parse_deferred_lambdas(first)`. The outermost
    /// speculation has committed, so the lambda bodies it skipped belong to
    /// the tree: each is parsed once, in source order, in its scope and with
    /// only the names declared before it visible (later name changes of the
    /// committed region are detached meanwhile). A body that does not parse
    /// is a syntax error of the translation unit.
    #[inline(always)]
    fn deferred_lambdas<'s, Q: LambdaMarks>(
        mut this: Ps<'_, 's, 'a, E>,
        first: QueueMark<'s, Q>,
    ) -> Result<(), ParserFailure<E>> {
        let last = this.queue_len(|f| &f.4);
        let resume = this.st().tokens().position();
        let scope = this.st().scopes_.current();
        let function_scope = this.st().function_scope_.get();
        let parameter_scope = this.st().parameter_scope_.get();
        let type_id_scope = this.st().type_id_scope_.get();
        let type_id_record = this.st().type_id_record_.get();
        let angle = this.st().angle_.get();
        let pending_template = this.st().pending_template_.get();
        let definite_type = this.st().definite_type_.get();
        let special_member_clause = this.st().special_member_clause_.get();
        let base = Self::lambda_take(&this, &first, first.len()).log;
        let mut later = Vec::new();
        this.st().scopes_.detach(base, &mut later)?;
        let mut reattached = 0;
        Self::with_lambda_window(&mut this, &first, |mut this, window| {
            for i in first.len()..last {
                let deferred = Self::lambda_take(&this, &first, i);
                let end = deferred.log.wrapping_sub(base) as usize;
                this.st().scopes_.reattach(&later, reattached, end)?;
                reattached = end;
                if let Some(body) = window.shared_body(deferred.begin) {
                    deferred.lambda.fill_child(|l| &l.body, body);
                    continue;
                }
                let _boundary = SpeculationBoundary::new(this.cells());
                #[cfg(not(feature = "telemetry-off"))]
                {
                    let count = this.st().deferred_lambdas_.get();
                    this.st().deferred_lambdas_.set(count.wrapping_add(1));
                }
                #[cfg(feature = "telemetry-off")]
                {
                    let mut value = this.st().deferred_lambdas_.get();
                    value.pre_increment();
                    this.st().deferred_lambdas_.set(value);
                }
                this.st().tokens().rewind(deferred.begin);
                this.st().scopes_.set_current(deferred.scope);
                this.st().angle_.set(false);
                this.st().pending_template_.set(false);
                this.st().definite_type_.set(deferred.definite_type);
                this.st()
                    .special_member_clause_
                    .set(deferred.special_member_clause);
                let body = G::parse_lambda_body(this.rb())?;
                let Some(body) = body.filter(|_| this.st().tokens().position() == deferred.end)
                else {
                    let location = this.st().error_location_.get();
                    return Err(ParserFailure::Tokens(ParseTokenFailure::Parse(
                        ParseError::new(location, c"syntax error")?,
                    )));
                };
                deferred.lambda.fill_child(|l| &l.body, Some(body));
                window.share(&this, deferred.begin, body)?;
            }
            Ok::<(), ParserFailure<E>>(())
        })?;
        this.st()
            .scopes_
            .reattach(&later, reattached, later.len())?;
        Self::lambda_truncate(&this, first);
        this.st().tokens().rewind(resume);
        this.st().scopes_.set_current(scope);
        this.st().function_scope_.set(function_scope);
        this.st().parameter_scope_.set(parameter_scope);
        this.st().type_id_scope_.set(type_id_scope);
        this.st().type_id_record_.set(type_id_record);
        this.st().angle_.set(angle);
        this.st().pending_template_.set(pending_template);
        this.st().definite_type_.set(definite_type);
        this.st().special_member_clause_.set(special_member_clause);
        Ok(())
    }
}

/// The functions of parser.cpp that other files' staged functions call
/// directly (`Self::defer_function_body`), whatever their own dependencies.
impl<'a, E: ParserThrown, G> Staged<'a, E, G> {
    /// Parser::at_function_body_start: a function body (or a
    /// function-try-block, or, where allowed, a ctor-initializer) starts here.
    #[inline(never)]
    pub(super) fn at_function_body_start(
        mut this: Ps<'_, '_, 'a, E>,
        allow_ctor_initializer: bool,
    ) -> Result<bool, ParserFailure<E>> {
        Ok(this.st().tokens().at(TokenKind::OP_LBRACE, 0)?
            || this.st().tokens().at(TokenKind::KW_TRY, 0)?
            || (allow_ctor_initializer && this.st().tokens().at(TokenKind::OP_COLON, 0)?))
    }

    /// Parser::skip_function_body: skips a function body without parsing
    /// it (with its ctor-initializer and a function-try-block's handlers),
    /// true if it is balanced.
    pub(super) fn skip_function_body(
        mut this: Ps<'_, '_, 'a, E>,
    ) -> Result<bool, ParserFailure<E>> {
        let try_block = this.st().accept(TokenKind::KW_TRY)?;
        if this.st().accept(TokenKind::OP_COLON)? {
            let mut after_name = false;
            loop {
                if this.st().tokens().tok(0)?.is_end() {
                    return this.st().fail();
                }
                if this.st().tokens().at(TokenKind::OP_LBRACE, 0)? && !after_name {
                    break;
                }
                if this.st().tokens().at(TokenKind::OP_LPAREN, 0)?
                    || this.st().tokens().at(TokenKind::OP_LSQUARE, 0)?
                    || this.st().tokens().at(TokenKind::OP_LBRACE, 0)?
                {
                    if !this.st().skip_balanced()? {
                        return Ok(false);
                    }
                    after_name = false;
                    continue;
                }
                after_name = this.st().tokens().at_identifier(0)?
                    || this.st().tokens().at(TokenKind::OP_GT, 0)?;
                this.st().tokens().next();
            }
        }
        if !this.st().tokens().at(TokenKind::OP_LBRACE, 0)? || !this.st().skip_balanced()? {
            return this.st().fail();
        }
        if !try_block {
            return Ok(true);
        }
        if !this.st().tokens().at(TokenKind::KW_CATCH, 0)? {
            return this.st().fail();
        }
        while this.st().accept(TokenKind::KW_CATCH)? {
            if !this.st().tokens().at(TokenKind::OP_LPAREN, 0)?
                || !this.st().skip_balanced()?
                || !this.st().tokens().at(TokenKind::OP_LBRACE, 0)?
                || !this.st().skip_balanced()?
            {
                return this.st().fail();
            }
        }
        Ok(true)
    }

    /// Parser::defer_function_body: skips the body, captures its tokens and
    /// queues it with its scope for the end of the outermost class
    /// (parse_deferred_bodies); false, with nothing queued, if the body does
    /// not skip. The body's late members are cleared when it is queued.
    #[inline(never)]
    pub(super) fn defer_function_body<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        body: LateRecord<'s, FunctionBody>,
        allow_ctor_initializer: bool,
        scope: ScopeRef<'a>,
    ) -> Result<bool, ParserFailure<E>> {
        let Some(run) = Self::capture_run(&mut this, |this| Self::skip_function_body(this))? else {
            return Ok(false);
        };
        #[cfg(not(feature = "telemetry-off"))]
        {
            let count = this.st().deferred_tokens_.get();
            this.st()
                .deferred_tokens_
                .set(count.wrapping_add(u64::from(run.len())));
        }
        #[cfg(feature = "telemetry-off")]
        {
            let mut value = this.st().deferred_tokens_.get();
            value.add_value(u64::from(run.len()));
            this.st().deferred_tokens_.set(value);
        }
        Self::defer_body(
            &this,
            QueuedBody::new(body, run, scope, allow_ctor_initializer),
        )?;
        Ok(true)
    }
}

/// C++ parse_function_body's local `ReservedCall`: clears the parser's
/// reserved-call slot for the body; when dropped, stores the slot's value in
/// the body and restores the enclosing value.
struct ReservedCall<'b, 's, 'a: 's> {
    current: &'b Cell<Option<&'a Identifier>>,
    saved: Option<&'a Identifier>,
    body: &'b LateRecord<'s, FunctionBody>,
}

impl<'b, 's, 'a: 's> ReservedCall<'b, 's, 'a> {
    #[inline(always)]
    fn new(
        current: &'b Cell<Option<&'a Identifier>>,
        body: &'b LateRecord<'s, FunctionBody>,
    ) -> Self {
        let saved = current.get();
        current.set(None);
        Self {
            current,
            saved,
            body,
        }
    }
}

impl<'s, 'a: 's> Drop for ReservedCall<'_, 's, 'a> {
    #[inline(always)]
    fn drop(&mut self) {
        self.body
            .fill_ident(|b| &b.reserved_call, self.current.get());
        self.current.set(self.saved);
    }
}

impl<'a, E: ParserThrown> ParserOwner<'a, E> {
    pub fn counters(&self) -> super::parser_state_h::ParserCounters {
        self.state.counters(
            self.0.stage().bytes_reserved(),
            self.0.fields().6.bytes_reserved(),
        )
    }

    /// The parser over ParserState::new's loans and table (see there).
    #[inline(never)]
    pub fn new(
        tokens: &'a mut ParseTokenStream<'a, E>,
        identifiers: &'a IdentifierTable<'_>,
        (arena, scope_arena): (&'a mut Arena, &'a mut Arena),
        options: crate::parser_state_h::ParserOptions,
    ) -> Result<Self, ParserFailure<E>> {
        // Construct the base before derived members, propagating its exception.
        let (state, core) = crate::compat::cpp_try!(ParserState::new(
            tokens,
            identifiers,
            (arena, scope_arena),
            options
        ));
        Ok(Self(ManagedStage::new(
            core,
            Parser {
                state,
                reserved_call_: Cell::new(None),
                c_float_pragmas_: Cell::new(Default::default()),
                c_contract_by_default_: false,
                c_before_c99_: false,
                c23_va_start_: std::ptr::null(),
                source_positions_: None,
                in_c_extension_: Cell::new(false),
                failed_selection_inits_: Slot::new(Vec::new()),
                local_label_indices_: Slot::new(super::pointer_map_h::PointerMap::new()),
                local_label_bindings_: Slot::new(Vec::new()),
                local_label_count_: Cell::new(0),
            },
        )))
    }
    /// The token stream, for the unit's setters between demands (C++
    /// `tokens_` of the unit; ParserState::tokens_mut).
    pub fn tokens_mut(&mut self) -> &mut ParseTokenStream<'a, E> {
        self.state.tokens_mut()
    }
}

impl<'a, E: ParserThrown> Parser<'a, E> {
    pub(super) fn require_cxx_extension(
        &self,
        location: u32,
        edition: u8,
        message: &CStr,
        suppressible_in_headers: bool,
    ) -> Result<(), ParserFailure<E>> {
        if let Some(positions) = self.source_positions_
            && !positions
                .allow_cxx_extension(location, edition, message, suppressible_in_headers)
                .map_err(super::post_tokenizer_h::PostTokenFailure::Diagnostic)
                .map_err(ParseTokenFailure::Input)?
        {
            return Err(ParseTokenFailure::Parse(ParseError::new(location, message)?).into());
        }
        Ok(())
    }
    pub(super) fn require_c_extension_token(
        &self,
        token: &ParseToken,
        edition: CEdition,
        message: &CStr,
    ) -> Result<(), ParserFailure<E>> {
        if token.flags & kQuietSystemToken == 0 {
            self.require_c_extension(token.location, edition, message)?;
        }
        Ok(())
    }
    pub(super) fn require_c_extension(
        &self,
        location: u32,
        edition: CEdition,
        message: &CStr,
    ) -> Result<(), ParserFailure<E>> {
        if !self.in_c_extension_.get()
            && let Some(positions) = self.source_positions_
            && !positions
                .allow_c_extension(location, edition, message)
                .map_err(super::post_tokenizer_h::PostTokenFailure::Diagnostic)
                .map_err(ParseTokenFailure::Input)?
        {
            return Err(ParseTokenFailure::Parse(ParseError::new(location, message)?).into());
        }
        Ok(())
    }
    pub(super) fn require_gnu_c_extension(
        &self,
        location: u32,
        message: &CStr,
    ) -> Result<(), ParserFailure<E>> {
        if let Some(positions) = self.source_positions_
            && !positions
                .allow_gnu_c_extension(location, message)
                .map_err(super::post_tokenizer_h::PostTokenFailure::Diagnostic)
                .map_err(ParseTokenFailure::Input)?
        {
            return Err(ParseTokenFailure::Parse(ParseError::new(location, message)?).into());
        }
        Ok(())
    }
    pub(super) fn consume_c_extensions(&self) -> Result<(), ParserFailure<E>> {
        loop {
            self.state.next();
            if !self.at_c_extension()? {
                return Ok(());
            }
        }
    }
}
