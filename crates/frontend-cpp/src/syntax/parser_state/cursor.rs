//! Translation of dev/src/syntax/parser_state.cpp.
#![forbid(unsafe_code)]
use super::super::arena_h::Arena;
use super::super::ast_h::*;
use super::super::gnu_builtins_h::IsGnuTypeTransform;
use super::super::gnu_builtins_h::{GnuTrait, kGnuKeywords};
use super::super::gnu_names_h::GnuNames;
use super::super::identifier_table_h::{Identifier, IdentifierTable};
use super::super::name_conflicts_h::NameConflicts;
use super::super::name_scopes_h::{NameBinding, NameCategory, NameScopes, ScopeKind, ScopeRef};
use super::super::parse_token_stream_h::{ParseTokenKind, ParseTokenStream};
use super::super::scratch_list_h::{ListFrame, ScratchStack};
use super::super::stack_budget_h::stack_budget_bytes;
use super::super::telemetry_h::{self as telemetry, Counter, SmallCounter};
use super::super::token_kind_h::{IsAlternativeSpelling, TokenKind};
use super::{
    AngleFence, AttributeTokenRef, Checkpoint, ParserCounters, ParserFailure, ParserState,
    ParserThrown, TokenPayload,
};
use crate::compat::arena_h::ArenaRef;
use crate::compat::initialized_fields::write_uninit_field_at;
use crate::compat::node::{Must as _, OptChild, OptRef, RefNode};
use crate::compat::reentrant::Slot;
use crate::compat::stage::StageCore;
use crate::compat::storage_slot::StorageSlot;
use crate::compat::{BadAlloc, vector};
use std::{cell::Cell, mem::MaybeUninit, ptr};

// NullCounter has no read conversion; these expansions preserve the original
// initialization, increment and assignment operators in both telemetry modes.
macro_rules! counter_value {
    ($ty:ty, $value:expr) => {{
        #[cfg(not(feature = "telemetry-off"))]
        {
            $value as $ty
        }
        #[cfg(feature = "telemetry-off")]
        {
            <$ty>::from_value($value as _)
        }
    }};
}
macro_rules! increment {
    ($field:expr) => {{
        #[cfg(not(feature = "telemetry-off"))]
        {
            $field.set($field.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            let mut value = $field.get();
            value.pre_increment();
            $field.set(value);
        }
    }};
}

impl<'a, E: ParserThrown> ParserState<'a, E> {
    /// The state over a token stream, an identifier table and two arenas,
    /// all for `'a`: the stream and the arenas lent exclusively, the
    /// table shared (it interns
    /// through `&self` only). The loans are disjoint by construction. Scope
    /// and edge records go into scope_arena, which nothing but this state
    /// allocates from or rewinds while `'a` lasts; the syntax arena gets a
    /// same-size request for each (NameScopes). The state takes each loan's
    /// pointer or a short borrow at each use and keeps no reference across a
    /// demand, a rewind, or a point where an owner's other identities may
    /// touch it. The caller keeps the original owner drop order.
    #[inline(never)]
    pub fn new(
        tokens: &'a mut ParseTokenStream<'a, E>,
        identifiers: &'a IdentifierTable<'_>,
        (arena, scope_arena): (&'a mut Arena, &'a mut Arena),
        crate::parser_state_h::ParserOptions {
            hosted,
            cxx14,
            cxx17,
            c_source,
            lexical_hints,
            cxx20,
        }: crate::parser_state_h::ParserOptions,
    ) -> Result<(Self, StageCore<'a>), ParserFailure<E>> {
        let core = StageCore::new(arena);
        let scopes = crate::compat::cpp_try!(NameScopes::new(
            core.reservations(),
            ArenaRef::from_mut(scope_arena)
        ));
        let stack_budget = stack_budget_bytes();
        let gnu_names = crate::compat::cpp_try!(GnuNames::new(identifiers));
        let mut state = Self {
            tokens_: tokens,
            replay_: crate::compat::stage::RunSlot::default(),
            identifiers_: identifiers,
            scopes_: super::ParserScopes::new(scopes),
            decls_: ScratchStack::new(),
            stmts_: ScratchStack::new(),
            exprs_: ScratchStack::new(),
            generic_associations_: ScratchStack::new(),
            specs_: ScratchStack::new(),
            components_: ScratchStack::new(),
            template_args_: ScratchStack::new(),
            pointers_: ScratchStack::new(),
            cvs_: ScratchStack::new(),
            suffixes_: ScratchStack::new(),
            qualifiers_: ScratchStack::new(),
            params_: ScratchStack::new(),
            type_ids_: ScratchStack::new(),
            init_declarators_: ScratchStack::new(),
            mem_inits_: ScratchStack::new(),
            handlers_: ScratchStack::new(),
            bases_: ScratchStack::new(),
            enumerators_: ScratchStack::new(),
            bit_fields_: ScratchStack::new(),
            template_params_: ScratchStack::new(),
            captures_: ScratchStack::new(),
            deferred_lambdas_: Cell::new(counter_value!(Counter, 0)),
            deferred_tokens_: Cell::new(counter_value!(Counter, 0)),
            peak_run_bytes_: Cell::new(counter_value!(Counter, 0)),
            failed_template_lists_: Slot::new(Vec::new()),
            closers_: Slot::new(Vec::new()),
            angle_fences_: StorageSlot::new(Vec::new()),
            class_names_: Slot::new(Vec::new()),
            function_scope_: Cell::new(None),
            parameter_scope_: Cell::new(None),
            declarator_member_of_: Cell::new(None),
            type_id_scope_: Cell::new(None),
            type_id_record_: Cell::new(0),
            parameter_bases_: std::cell::RefCell::new(Vec::new()),
            angle_: Cell::new(false),
            definite_type_: Cell::new(0),
            special_member_clause_: Cell::new(false),
            friend_declarator_: Cell::new(false),
            naming_declared_: Cell::new(false),
            alternatives_active_: Cell::new(false),
            template_query_id_: Cell::new(u32::MAX),
            template_query_depth_: Cell::new(0),
            template_query_result_: Cell::new(false),
            pack_mentions_: Cell::new(0),
            parameter_mentions_: Cell::new(0),
            assembly_environment_: Cell::new(0),
            has_inline_assembly_: Cell::new(false),
            template_parameter_mentions_: Cell::new(0),
            conflicts_: NameConflicts::new(),
            pending_template_: Cell::new(false),
            tentative_depth_: Cell::new(0),
            speculation_: Cell::new(0),
            open_lists_: Slot::new(Vec::new()),
            open_lists_base_: Cell::new(0),
            abandoning_lists_: Cell::new(false),
            abandoned_error_position_: Cell::new(0),
            abandoned_error_location_: Cell::new(0),
            nesting_: Cell::new(0),
            peak_nesting_: Cell::new(counter_value!(SmallCounter, 0)),
            stack_base_: Cell::new(0),
            stack_budget_: stack_budget,
            error_position_: Cell::new(0),
            error_location_: Cell::new(0),
            checkpoints_: Cell::new(counter_value!(Counter, 0)),
            rewinds_: Cell::new(counter_value!(Counter, 0)),
            deferred_count_: Cell::new(counter_value!(Counter, 0)),
            c_source_: c_source,
            lexical_hints_: lexical_hints && !c_source,
            hosted_: hosted,
            cxx14_: cxx14 || cxx17,
            cxx17_: cxx17,
            cxx20_: cxx20,
            final_: ptr::null(),
            override_: ptr::null(),
            function_body_syntax_: Cell::new(0),
            coroutine_keywords_: [ptr::null(); 3],
            unnamed_namespace_: None,
            extended_types_: [ptr::null(); 10],
            gnu_names_: gnu_names,
            c_extension_: ptr::null(),
            func_: ptr::null(),
        };
        state.scopes_.set_c_source(state.c_source_);
        state.final_ = crate::compat::cpp_try!(identifiers.intern_borrowed(b"final"));
        state.coroutine_keywords_[0] =
            crate::compat::cpp_try!(identifiers.intern_borrowed(b"co_await"));
        state.coroutine_keywords_[1] =
            crate::compat::cpp_try!(identifiers.intern_borrowed(b"co_yield"));
        state.coroutine_keywords_[2] =
            crate::compat::cpp_try!(identifiers.intern_borrowed(b"co_return"));
        state.override_ = crate::compat::cpp_try!(identifiers.intern_borrowed(b"override"));
        state.unnamed_namespace_ = Some(crate::compat::cpp_try!(
            identifiers.intern_borrowed(b" unnamed")
        ));
        if !state.c_source_ {
            crate::compat::cpp_try!(state.scopes_.declare_ident(
                state.scopes_.global(),
                crate::compat::cpp_try!(identifiers.intern_borrowed(b"nullptr_t")),
                NameBinding::with_category(NameCategory::Type, false, None, false, false),
            ));
        }
        for gnu in &kGnuKeywords {
            let identifier = crate::compat::cpp_try!(
                identifiers.intern_borrowed(gnu.spelling.as_c_str().to_bytes())
            );
            if state.c_source_ && gnu.dropped && gnu.kind == TokenKind::KW_INLINE {
                state.c_extension_ = identifier;
            } else if gnu.dropped && !(state.c_source_ && gnu.kind == TokenKind::KW_RESTRICT) {
                state.tokens_.ignore(identifier);
            } else {
                identifier.set_keyword(gnu.kind.0.wrapping_add(1));
            }
        }
        let func = crate::compat::cpp_try!(identifiers.intern_borrowed(b"__func__"));
        state.func_ = func;
        crate::compat::cpp_try!(state.scopes_.declare_ident(
            state.scopes_.global(),
            func,
            NameBinding::with_category(NameCategory::Value, false, None, false, false),
        ));
        for predefined in [b"__FUNCTION__".as_slice(), b"__PRETTY_FUNCTION__"] {
            crate::compat::cpp_try!(state.scopes_.declare_ident(
                state.scopes_.global(),
                crate::compat::cpp_try!(identifiers.intern_borrowed(predefined)),
                NameBinding::with_category(NameCategory::Value, false, None, false, false),
            ));
        }
        state.tokens_.read_as_literal(
            crate::compat::cpp_try!(identifiers.intern_borrowed(b"__null")),
            b"0L",
        );
        let mut extended = 0;
        for wide in [
            b"__int128".as_slice(),
            b"__int128_t",
            b"__uint128_t",
            b"_Float16",
            b"_Float32",
            b"_Float64",
            b"_Float128",
            b"_Float32x",
            b"_Float64x",
            b"__float128",
            b"_Complex",
            b"__complex__",
            b"__complex",
            b"__bf16",
            b"__fp16",
        ] {
            let identifier = crate::compat::cpp_try!(identifiers.intern_borrowed(wide));
            crate::compat::cpp_try!(state.scopes_.declare_ident(
                state.scopes_.global(),
                identifier,
                NameBinding::with_category(NameCategory::Type, false, None, false, false),
            ));
            if extended < state.extended_types_.len() {
                state.extended_types_[extended] = identifier;
                extended += 1;
            }
        }
        Ok((state, core))
    }
    pub fn counters(&self, arena_bytes: usize, run_bytes: usize) -> ParserCounters {
        ParserCounters {
            tokens: self.stream_tokens_read(),
            checkpoints: self.checkpoints_.get(),
            rewinds: self.rewinds_.get(),
            deferred_bodies: self.deferred_count_.get(),
            lookups: self.scopes_.lookups(),
            bindings: self.scopes_.binding_count(),
            peak_window: self.stream_peak_window(),
            peak_nesting: self.peak_nesting_.get(),
            arena_bytes: counter_value!(Counter, arena_bytes),
            deferred_tokens: self.deferred_tokens_.get(),
            peak_run_bytes: {
                let mut peak = self.peak_run_bytes_.get();
                telemetry::note_peak(&mut peak, run_bytes);
                peak
            },
            deferred_lambdas: self.deferred_lambdas_.get(),
            kept_searches: counter_value!(SmallCounter, self.scopes_.kept_searches()),
        }
    }
    /// The constructor's producer and identifier contract covers the demands.
    #[inline(never)]
    pub fn at_trait(&self, r#trait: &mut GnuTrait) -> Result<bool, ParserFailure<E>> {
        let tokens = self.tokens();
        let token = crate::compat::cpp_try!(tokens.tok_payload(0));
        let name = if token.is_identifier() {
            self.gnu_names_.kind(token.identifier().must())
        } else {
            0
        };
        if name == 0
            || name >= GnuNames::kFirstSpecial
            || !crate::compat::cpp_try!(tokens.at(TokenKind::OP_LPAREN, 1))
        {
            return Ok(false);
        }
        *r#trait = GnuTrait(name - 1);
        Ok(true)
    }
    /// The constructor's producer and identifier contract covers the demands.
    #[inline(never)]
    pub fn at_gnu_decltype(&self, ahead: u32) -> Result<bool, ParserFailure<E>> {
        let tokens = self.tokens();
        if !crate::compat::cpp_try!(tokens.tok(ahead)).is_identifier()
            || !crate::compat::cpp_try!(tokens.at(TokenKind::OP_LPAREN, ahead.wrapping_add(1)))
        {
            return Ok(false);
        }
        let name = {
            let identifier = crate::compat::cpp_try!(tokens.identifier_at(ahead));
            self.gnu_names_.kind(identifier.must())
        };
        Ok(name == GnuNames::kTypeof
            || (name != 0
                && name < GnuNames::kFirstSpecial
                && IsGnuTypeTransform(GnuTrait(name - 1))))
    }
    /// The constructor's producer and identifier contract covers the demand.
    pub fn at_typeof(&self) -> Result<bool, ParserFailure<E>> {
        let token = crate::compat::cpp_try!(self.tokens().tok_payload(0));
        Ok(token.is_identifier()
            && self.gnu_names_.kind(token.identifier().must()) == GnuNames::kTypeof)
    }
    pub fn accept(&self, kind: TokenKind) -> Result<bool, ParserFailure<E>> {
        let tokens = self.tokens();
        if !crate::compat::cpp_try!(tokens.at(kind, 0)) {
            return Ok(false);
        }
        tokens.next();
        Ok(true)
    }
    pub fn expect(&self, kind: TokenKind) -> Result<bool, ParserFailure<E>> {
        if crate::compat::cpp_try!(self.accept(kind)) {
            return Ok(true);
        }
        self.fail()
    }
    #[inline(never)]
    pub fn fail(&self) -> Result<bool, ParserFailure<E>> {
        if self.stream_absolute_position() >= self.error_position_.get() {
            self.error_position_.set(self.stream_absolute_position());
            self.error_location_
                .set(crate::compat::cpp_try!(self.tok(0)).location);
        }
        Ok(false)
    }
    /// The stage saves the arena and queues alongside this snapshot.
    #[inline(never)]
    pub fn save(&self, lambdas: usize) -> Checkpoint<'a> {
        let tokens = self.tokens();
        increment!(self.checkpoints_);
        self.tentative_depth_
            .set(self.tentative_depth_.get().wrapping_add(1));
        self.speculation_
            .set(self.speculation_.get().wrapping_add(1));
        tokens.retain();
        self.scopes_.begin_logging();
        Checkpoint {
            position: tokens.position(),
            function_body_syntax: self.function_body_syntax_.get(),
            log: self.scopes_.log_mark(),
            environment: self.scopes_.environment(),
            scope: self.scopes_.current(),
            lambdas,
            classes: self.class_names_.len(),
            function_scope: self.function_scope_.get(),
            angle: self.angle_.get(),
            pending_template: self.pending_template_.get(),
            definite_type: self.definite_type_.get(),
            special_member_clause: self.special_member_clause_.get(),
            assembly_environment: self.assembly_environment_.get(),
            pack_mentions: self.pack_mentions_.get(),
            parameter_mentions: self.parameter_mentions_.get(),
            conflict: self.conflicts_.statement(),
        }
    }

    pub fn before_restore(&self, checkpoint: &Checkpoint<'a>) {
        increment!(self.rewinds_);
        self.tokens().rewind(checkpoint.position);
    }

    #[inline(never)]
    pub fn restore(&self, checkpoint: &Checkpoint<'a>) -> Result<(), BadAlloc> {
        crate::compat::cpp_try!(self.scopes_.undo_to(checkpoint.log));
        self.scopes_.set_environment(checkpoint.environment);
        self.scopes_.set_current(checkpoint.scope);
        self.class_names_.truncate(checkpoint.classes);
        self.function_scope_.set(checkpoint.function_scope);
        self.angle_.set(checkpoint.angle);
        self.pending_template_.set(checkpoint.pending_template);
        self.definite_type_.set(checkpoint.definite_type);
        self.special_member_clause_
            .set(checkpoint.special_member_clause);
        self.assembly_environment_
            .set(checkpoint.assembly_environment);
        self.pack_mentions_.set(checkpoint.pack_mentions);
        self.parameter_mentions_.set(checkpoint.parameter_mentions);
        self.function_body_syntax_
            .set(checkpoint.function_body_syntax);
        self.conflicts_.set_statement(checkpoint.conflict);
        self.speculation_
            .set(self.speculation_.get().wrapping_sub(1));
        self.close();
        Ok(())
    }

    pub fn commit<'s>(
        &'s self,
        checkpoint: &Checkpoint<'a>,
        lambdas: impl FnOnce() -> usize,
        parse_deferred_lambdas: impl FnOnce(usize) -> Result<(), ParserFailure<E>>,
    ) -> Result<(), ParserFailure<E>> {
        self.speculation_
            .set(self.speculation_.get().wrapping_sub(1));
        if self.speculation_.get() == 0 && lambdas() > checkpoint.lambdas {
            crate::compat::cpp_try!(parse_deferred_lambdas(checkpoint.lambdas));
        }
        self.close();
        Ok(())
    }

    fn close(&self) {
        self.tokens().release();
        self.scopes_.end_logging();
        self.tentative_depth_
            .set(self.tentative_depth_.get().wrapping_sub(1));
    }
    pub fn declaration_scope(&self) -> ScopeRef<'a> {
        let mut scope = self.scopes_.current();
        while scope.kind() == ScopeKind::Template
            && let Some(parent) = scope.parent.get()
        {
            scope = parent;
        }
        scope
    }
    pub fn in_template_definition(&self) -> bool {
        let current = self.scopes_.current();
        if current.id == self.template_query_id_.get()
            && current.depth.get() == self.template_query_depth_.get()
        {
            return self.template_query_result_.get();
        }
        let mut result = false;
        let mut scope = Some(current);
        while !result && let Some(s) = scope {
            result = s.kind() == ScopeKind::Template;
            scope = s.parent.get();
        }
        self.template_query_id_.set(current.id);
        self.template_query_depth_.set(current.depth.get());
        self.template_query_result_.set(result);
        result
    }
    #[inline(never)]
    pub fn skip_balanced(&self) -> Result<bool, ParserFailure<E>> {
        let tokens = self.tokens();
        self.closers_.clear();
        loop {
            let token = crate::compat::cpp_try!(tokens.tok(0));
            if token.is_end() {
                return self.fail();
            }
            if token.is(TokenKind::OP_LPAREN) {
                crate::compat::cpp_try!(self.closers_.push(TokenKind::OP_RPAREN));
            } else if token.is(TokenKind::OP_LSQUARE) {
                crate::compat::cpp_try!(self.closers_.push(TokenKind::OP_RSQUARE));
            } else if token.is(TokenKind::OP_LBRACE) {
                crate::compat::cpp_try!(self.closers_.push(TokenKind::OP_RBRACE));
            } else if token.is(TokenKind::OP_RPAREN)
                || token.is(TokenKind::OP_RSQUARE)
                || token.is(TokenKind::OP_RBRACE)
            {
                if self.closers_.is_empty() || !token.is(self.closers_.last().unwrap()) {
                    return self.fail();
                }
                self.closers_.pop();
            } else if self.closers_.is_empty() {
                return self.fail();
            }
            tokens.next();
            if self.closers_.is_empty() {
                return Ok(true);
            }
        }
    }
    #[inline(never)]
    pub fn closing_angle_ahead(&self) -> Result<bool, ParserFailure<E>> {
        let base = self.stream_absolute_position();
        // std::upper_bound: preserve its half-interval comparator order.
        let (mut first, mut len) = (0, self.angle_fences_.len());
        while len > 0 {
            let half = len / 2;
            let middle = first + half;
            if base < self.angle_fences_.at(middle).begin {
                len = half;
            } else {
                first = middle + 1;
                len -= half + 1;
            }
        }
        let fence = first;
        if fence != 0 && base <= self.angle_fences_.at(fence - 1).end {
            return Ok(self.angle_fences_.at(fence - 1).found);
        }
        let first_new = self.angle_fences_.len();
        let mut run_begin = base;
        let mut depth = 0i32;
        let result;
        let mut ahead = 1u32;
        loop {
            let token = crate::compat::cpp_try!(self.tok(ahead));
            let opener = token.is(TokenKind::OP_LPAREN)
                || token.is(TokenKind::OP_LSQUARE)
                || token.is(TokenKind::OP_LBRACE);
            let closer = token.is(TokenKind::OP_RPAREN)
                || token.is(TokenKind::OP_RSQUARE)
                || token.is(TokenKind::OP_RBRACE);
            let found = depth == 0 && token.is(TokenKind::OP_GT);
            if token.is_end()
                || found
                || (depth == 0 && (closer || token.is(TokenKind::OP_SEMICOLON)))
            {
                result = found;
                if depth == 0 {
                    crate::compat::cpp_try!(self.angle_fences_.push(AngleFence {
                        begin: run_begin,
                        end: base.wrapping_add(ahead as u64).wrapping_sub(1),
                        found: false,
                    }));
                }
                break;
            }
            if opener {
                if depth == 0 {
                    crate::compat::cpp_try!(self.angle_fences_.push(AngleFence {
                        begin: run_begin,
                        end: base.wrapping_add(ahead as u64),
                        found: false,
                    }));
                }
                depth += 1;
            } else if closer {
                depth -= 1;
                if depth == 0 {
                    run_begin = base.wrapping_add(ahead as u64);
                }
            }
            ahead = ahead.wrapping_add(1);
        }
        for i in first_new..self.angle_fences_.len() {
            let mut fence = self.angle_fences_.at(i);
            fence.found = result;
            self.angle_fences_.set_at(i, fence);
        }
        self.angle_fences_
            .inplace_merge(first_new, |a, b| a.begin < b.begin);
        Ok(result)
    }
    /// The constructor's producer and identifier contract covers the demands.
    #[inline(never)]
    pub fn at_attribute(&self, ahead: u32) -> Result<bool, ParserFailure<E>> {
        let tokens = self.tokens();
        let token = crate::compat::cpp_try!(tokens.tok_payload(ahead));
        if token.is_identifier() {
            return Ok(self.gnu_names_.kind(token.identifier().must()) == GnuNames::kAttribute);
        }
        Ok(token.is(TokenKind::KW_ALIGNAS)
            || (token.is(TokenKind::OP_LSQUARE)
                && crate::compat::cpp_try!(
                    tokens.at(TokenKind::OP_LSQUARE, ahead.wrapping_add(1))
                )))
    }
    #[inline(never)]
    pub fn attribute_using_prefix_ref(&self) -> Result<Option<&'a Identifier>, ParserFailure<E>> {
        if !self.cxx17_
            || !self.at(TokenKind::KW_USING, 0)?
            || !self.at_identifier(1)?
            || !self.at(TokenKind::OP_COLON, 2)?
        {
            return Ok(None);
        }
        let prefix = self.tokens().identifier_at(1)?;
        self.next();
        self.next();
        self.next();
        Ok(prefix)
    }
    #[inline(never)]
    pub fn parse_attribute_token_ref(
        &self,
        attribute: &mut AttributeTokenRef<'a>,
        prefix: Option<&'a Identifier>,
    ) -> Result<bool, ParserFailure<E>> {
        let tokens = self.tokens();
        let mut token = tokens.tok_payload(0)?;
        if !IsAttributeIdentifier(&token) {
            return self.fail();
        }
        *attribute = AttributeTokenRef {
            name_space: None,
            name: None,
            scoped: false,
            const_keyword: false,
        };
        attribute.name = if token.is_identifier() {
            token.identifier()
        } else {
            None
        };
        attribute.const_keyword = token.is(TokenKind::KW_CONST);
        tokens.next();
        if self.accept(TokenKind::OP_COLON2)? {
            if prefix.is_some() {
                return self.fail();
            }
            attribute.scoped = true;
            attribute.name_space = attribute.name;
            token = tokens.tok_payload(0)?;
            if !IsAttributeIdentifier(&token) {
                return self.fail();
            }
            attribute.name = if token.is_identifier() {
                token.identifier()
            } else {
                None
            };
            attribute.const_keyword = token.is(TokenKind::KW_CONST);
            tokens.next();
        } else if prefix.is_some() {
            attribute.scoped = true;
            attribute.name_space = prefix;
        }
        Ok(true)
    }
    #[inline(never)]
    pub fn attribute_end(&self, ignored: bool) -> Result<bool, ParserFailure<E>> {
        let tokens = self.tokens();
        if ignored {
            self.accept(TokenKind::OP_DOTS)?;
        }
        Ok(tokens.at(TokenKind::OP_COMMA, 0)?
            || tokens.at(TokenKind::OP_RSQUARE, 0)?
            || self.fail()?)
    }
    #[inline(never)]
    pub fn skip_attributes(&self) -> Result<bool, ParserFailure<E>> {
        while crate::compat::cpp_try!(self.at_attribute(0)) {
            // Taken in the loop: most calls find no attribute at all.
            let tokens = self.tokens();
            if self.c_source_ && tokens.at(TokenKind::KW_ALIGNAS, 0)? {
                return self.fail();
            }
            if crate::compat::cpp_try!(tokens.at(TokenKind::OP_LSQUARE, 0)) {
                tokens.next();
                tokens.next();
                let prefix = self.attribute_using_prefix_ref()?;
                while !tokens.at(TokenKind::OP_RSQUARE, 0)? {
                    if self.accept(TokenKind::OP_COMMA)? {
                        continue;
                    }
                    // C++ default initialization leaves the record unread
                    // until parse_attribute_token succeeds or writes it.
                    let mut attribute = AttributeTokenRef {
                        name_space: None,
                        name: None,
                        scoped: false,
                        const_keyword: false,
                    };
                    if !self.parse_attribute_token_ref(&mut attribute, prefix)?
                        || (tokens.at(TokenKind::OP_LPAREN, 0)? && !self.skip_balanced()?)
                        || !self.attribute_end(true)?
                    {
                        return Ok(false);
                    }
                }
                if !self.expect(TokenKind::OP_RSQUARE)?
                    || !crate::compat::cpp_try!(self.expect(TokenKind::OP_RSQUARE))
                {
                    return Ok(false);
                }
                continue;
            }
            tokens.next();
            if !crate::compat::cpp_try!(tokens.at(TokenKind::OP_LPAREN, 0))
                || !crate::compat::cpp_try!(self.skip_balanced())
            {
                return self.fail();
            }
        }
        Ok(true)
    }
}

fn IsAttributeIdentifier(token: &TokenPayload<'_>) -> bool {
    token.is_identifier()
        || (token.kind == ParseTokenKind::Simple
            && ((i32::from(token.simple.0) >= i32::from(TokenKind::KW_ALIGNAS.0)
                && i32::from(token.simple.0) <= i32::from(TokenKind::KW_WHILE.0))
                || token.simple == TokenKind::KW_TYPEOF
                || token.simple == TokenKind::KW_TYPEOF_UNQUAL
                || IsAlternativeSpelling(token.spelling(), token.spelling.length)))
}
