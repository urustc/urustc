//! Translation of dev/src/syntax/parser_names.cpp.
#![forbid(unsafe_code)]
use super::ast_h::*;
use super::gnu_builtins_h::{GnuTrait, IsGnuTypeTransform};
use super::identifier_table_h::Identifier;
use super::name_scopes_h::{CategoryBit, NameBinding, NameCategory, ScopeKind, ScopeRef};
use super::parse_token_stream_h::{ParseToken, ParseTokenKind, kSecondShiftHalf, kStringLiteral};
use super::parser_h::Parser;
use super::parser_h::{
    DeclaratorMode, NameInfo, NameMode, PrefixState, TemplateIdChoice, TypeIdContext,
};
use super::parser_regions_h::NestingGuard;
use super::parser_stage::{CommitDeps, PrefixArguments, Ps, Staged, StagedParser};
use super::parser_state_h::ParserState;
use super::parser_state_h::{ParserFailure, ParserThrown, TemplateListKey};
use super::scratch_list_h::RecordFrame;
use super::source_language_h::CEdition;
use super::token_kind_h::IsAlternativeSpelling;
use super::token_kind_h::TokenKind;
use crate::compat::node::Must as _;
use crate::compat::node::{DraftVal, Node, RefNode};
use crate::compat::stage::{LiftArenaSlice, LiftRefNode, Speculated};
use crate::compat::vector;
use crate::compat::zeroed::Zeroed;
use std::mem::MaybeUninit;
use std::ptr;

/// The grammar functions of other files that this file calls (the callback
/// parameters of the raw form).
pub(super) trait NameDeps<'a, E: ParserThrown>: CommitDeps<'a, E> {
    /// Parser::parse_gnu_decltype_operand.
    fn parse_gnu_decltype_operand<'s>(
        this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
    /// Parser::parse_type_id.
    fn parse_type_id<'s>(
        this: Ps<'_, 's, 'a, E>,
        mode: DeclaratorMode,
        definite: bool,
        context: TypeIdContext,
    ) -> Result<Option<RefNode<'s, TypeId>>, ParserFailure<E>>;
    /// Parser::parse_type_id_from_name.
    fn parse_type_id_from_name<'s>(
        this: Ps<'_, 's, 'a, E>,
        name: RefNode<'s, Name>,
        info: &NameInfo<'a>,
        start: u32,
    ) -> Result<Option<RefNode<'s, TypeId>>, ParserFailure<E>>;
    /// Parser::primary_from_name.
    fn primary_from_name<'s>(
        this: Ps<'_, 's, 'a, E>,
        name: RefNode<'s, Name>,
        info: &mut NameInfo<'a>,
        start: u32,
        constraint_operand: bool,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
    /// Parser::continue_assignment_expression.
    fn continue_assignment_expression<'s>(
        this: Ps<'_, 's, 'a, E>,
        left: Node<'s, Expr>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
    /// Parser::parse_assignment_expression.
    fn parse_assignment_expression<'s>(
        this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
    /// Parser::parse_expression.
    fn parse_expression<'s>(
        this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
}

/// The value parse_name_components assigns to its `info` out-parameter
/// before anything else (C++ `info = NameInfo();` with the record's member
/// initializers). A literal at each use, not a function returning the
/// record: built by a call, the record was made in a temporary and copied
/// into the caller's storage (parser-12: +10 instructions a call).
macro_rules! name_info_start {
    () => {
        // Every member initializer is zero (the constant is a literal at
        // each use, as the record written out was).
        <NameInfo<'_> as Zeroed>::ZEROED
    };
}

/// advance_prefix's write of the prefix arguments, applied by its caller.
#[derive(Clone, Copy)]
pub(super) enum NextPrefixArguments {
    Unchanged,
    None,
    /// The arguments of the component just parsed.
    Component,
    /// An index into `specialization_records_`, plus one.
    Record(std::num::NonZeroU8),
}

fn IsOverloadableOperator(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::OP_PLUS
            | TokenKind::OP_MINUS
            | TokenKind::OP_STAR
            | TokenKind::OP_DIV
            | TokenKind::OP_MOD
            | TokenKind::OP_XOR
            | TokenKind::OP_AMP
            | TokenKind::OP_BOR
            | TokenKind::OP_COMPL
            | TokenKind::OP_LNOT
            | TokenKind::OP_ASS
            | TokenKind::OP_LT
            | TokenKind::OP_GT
            | TokenKind::OP_PLUSASS
            | TokenKind::OP_MINUSASS
            | TokenKind::OP_STARASS
            | TokenKind::OP_DIVASS
            | TokenKind::OP_MODASS
            | TokenKind::OP_XORASS
            | TokenKind::OP_BANDASS
            | TokenKind::OP_BORASS
            | TokenKind::OP_LSHIFT
            | TokenKind::OP_RSHIFTASS
            | TokenKind::OP_LSHIFTASS
            | TokenKind::OP_EQ
            | TokenKind::OP_NE
            | TokenKind::OP_LE
            | TokenKind::OP_SPACESHIP
            | TokenKind::OP_GE
            | TokenKind::OP_LAND
            | TokenKind::OP_LOR
            | TokenKind::OP_INC
            | TokenKind::OP_DEC
            | TokenKind::OP_COMMA
            | TokenKind::OP_ARROWSTAR
            | TokenKind::OP_ARROW
            | TokenKind::KW_CO_AWAIT
    )
}

fn IsTemplateCategory(category: NameCategory) -> bool {
    category == NameCategory::TypeTemplate
        || category == NameCategory::FunctionTemplate
        || category == NameCategory::Concept
}

fn MemberTemplateSuffix(token: &ParseToken) -> bool {
    if token.kind != ParseTokenKind::Simple {
        return false;
    }
    matches!(
        token.simple,
        TokenKind::OP_LPAREN
            | TokenKind::OP_COLON2
            | TokenKind::OP_COMMA
            | TokenKind::OP_RPAREN
            | TokenKind::OP_RSQUARE
            | TokenKind::OP_RBRACE
            | TokenKind::OP_SEMICOLON
    )
}

/// Parser::names_type_hint (other files call it as
/// `parser_names::names_type_hint(this.st().lexical_hints_, identifier)`).
pub(super) fn names_type_hint(lexical_hints: bool, identifier: &Identifier) -> bool {
    if !lexical_hints {
        return false;
    }
    for &c in identifier.spelling_bytes() {
        if c == b'C' || c == b'Y' || c == b'E' || c == b'T' {
            return true;
        }
    }
    false
}

/// Parser::is_type (other files call it as
/// `parser_names::is_type(this.st().lexical_hints_, &name, &info)`).
pub(super) fn is_type(lexical_hints: bool, name: &Name, info: &NameInfo<'_>) -> bool {
    if name.typename_keyword.get() {
        return true;
    }
    let last = name.last_component();
    if last.kind == NameComponentKind::Decltype {
        return true;
    }
    if last.kind != NameComponentKind::Identifier {
        return false;
    }
    match info.category {
        NameCategory::Type | NameCategory::TypeTemplate => return true,
        NameCategory::Value
        | NameCategory::FunctionTemplate
        | NameCategory::Concept
        | NameCategory::Namespace => {
            return false;
        }
        NameCategory::None => {}
        _ => unreachable!(),
    }
    if info.prefix == PrefixState::Dependent || info.prefix_dependent {
        return false;
    }
    names_type_hint(lexical_hints, last.identifier().must())
}

impl<'a, E: ParserThrown, G: NameDeps<'a, E>> Staged<'a, E, G> {
    /// ParserState::uncertain_base_class.
    pub(super) fn uncertain_base_class<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        identifier: &Identifier,
    ) -> Result<Option<ScopeRef<'a>>, ParserFailure<E>> {
        let mut scope = Some(this.st().scopes().current());
        while let Some(current) = scope {
            if current.kind() == ScopeKind::Namespace {
                break;
            }
            if this.st().scopes().own_ident(current, identifier).category != NameCategory::None {
                return Ok(None);
            }
            let cls = if current.kind() == ScopeKind::Class {
                Some(current)
            } else {
                current.member_of.get()
            };
            if let Some(cls) = cls {
                if this
                    .st()
                    .scopes()
                    .lookup_in_ident(cls, identifier, false, false, false)?
                    .category
                    != NameCategory::None
                {
                    return Ok(None);
                }
                if cls.uncertain_bases.get() {
                    return Ok(Some(cls));
                }
            }
            scope = current.parent.get();
        }
        Ok(None)
    }

    pub(super) fn resolve_component<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        identifier: &Identifier,
        info: &NameInfo<'a>,
        prefix_arguments: &PrefixArguments<'s>,
        prefix_only: bool,
        declared: bool,
        namespace_only: bool,
    ) -> Result<NameBinding<'a>, ParserFailure<E>> {
        match info.prefix {
            PrefixState::Unqualified => {
                let binding =
                    this.st()
                        .scopes()
                        .lookup_ident(identifier, prefix_only, namespace_only)?;
                if declared || namespace_only || !this.st().scopes().current().uncertain_bases.get()
                {
                    return Ok(binding);
                }
                let Some(cls) = Self::uncertain_base_class(this.rb(), identifier)? else {
                    return Ok(binding);
                };
                let member = Self::fixed_base_lookup_ident(&this, cls, identifier, prefix_only)?;
                if member.category != NameCategory::None {
                    return Ok(member);
                }
                return Ok(if prefix_only {
                    binding
                } else {
                    Self::guessed_component(&mut this, identifier, binding)
                });
            }
            PrefixState::Known => {
                let prefix_scope = info.prefix_scope.must();
                let mut binding = this.st().scopes().lookup_in_ident(
                    prefix_scope,
                    identifier,
                    prefix_only,
                    info.prefix_specialization,
                    namespace_only,
                )?;
                if binding.category == NameCategory::None
                    && prefix_scope.parameter_bases.get() != 0
                    && info.prefix_specialization
                {
                    binding = Self::prefix_parameter_base_lookup(
                        &this,
                        prefix_scope,
                        prefix_arguments,
                        identifier,
                        prefix_only,
                    )?;
                }
                if binding.category == NameCategory::None
                    && !namespace_only
                    && prefix_scope.kind() == ScopeKind::Class
                    && prefix_scope.uncertain_bases.get()
                {
                    binding = Self::fixed_base_lookup_ident(
                        &this,
                        prefix_scope,
                        identifier,
                        prefix_only,
                    )?;
                }
                if info.prefix_dependent
                    && binding.category != NameCategory::None
                    && this.st().scopes().has_conflicts()
                    && this
                        .st()
                        .scopes()
                        .member_categories_differ_ident(prefix_scope, identifier)
                    && !this.st().current_instantiation(prefix_scope)
                {
                    return Ok(NameBinding::with_category(
                        NameCategory::Value,
                        false,
                        None,
                        false,
                        false,
                    ));
                }
                if binding.conflicted || (info.prefix_approximate && !prefix_only) {
                    return Ok(Self::guessed_component(&mut this, identifier, binding));
                }
                return Ok(binding);
            }
            PrefixState::Dependent => {
                if info.prefix_uncertain && !prefix_only {
                    return Ok(Self::guessed_component(
                        &mut this,
                        identifier,
                        NameBinding::new(),
                    ));
                }
            }
            PrefixState::Unknown => {}
            _ => unreachable!(),
        }
        Ok(NameBinding::new())
    }

    pub(super) fn guessed_component<'s>(
        this: &mut Ps<'_, 's, 'a, E>,
        identifier: &Identifier,
        mut binding: NameBinding<'a>,
    ) -> NameBinding<'a> {
        let first = this.st().conflicts().statement();
        if binding.category == NameCategory::None
            && !binding.conflicted
            && this.st().conflicts().take.get() != NameCategory::None
            && first.has_name()
            && !std::ptr::eq(Self::statement_conflict_identifier(this), identifier)
        {
            return binding;
        }
        if !binding.conflicted {
            if !this.st().alternatives_active_.get() {
                return binding;
            }
            if binding.category == NameCategory::None {
                binding.alternatives =
                    CategoryBit(NameCategory::Type) | CategoryBit(NameCategory::Value);
            } else if binding.category == NameCategory::Value
                || binding.category == NameCategory::Type
            {
                binding.alternatives = CategoryBit(if binding.category == NameCategory::Value {
                    NameCategory::Type
                } else {
                    NameCategory::Value
                });
            } else {
                return binding;
            }
            binding.conflicted = true;
        }
        let uses = this.st().conflicts().uses.get().wrapping_add(1);
        this.st().conflicts().uses.set(uses);
        let all = binding.alternatives | CategoryBit(binding.category);
        let seen = this.st().conflicts().seen.get() | binding.alternatives;
        this.st().conflicts().seen.set(seen);
        let take = this.st().conflicts().take.get();
        if take != NameCategory::None && (binding.alternatives & CategoryBit(take)) != 0 {
            binding = NameBinding::with_category(take, false, None, false, false);
        }
        this.st().conflicts().last.set(binding.category);
        this.st()
            .conflicts()
            .last_alternatives
            .set(all & !CategoryBit(binding.category));
        binding
    }

    #[inline(never)]
    /// C++ advance_prefix. Its write of `info.prefix_arguments` (and
    /// `prefix_argument_count`) is the returned [`NextPrefixArguments`],
    /// which the caller applies on return: nothing reads the record in
    /// between, and the arguments of the component are the caller's.
    pub(super) fn advance_prefix<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        component: &NameComponent,
        info: &mut NameInfo<'a>,
        prefix_arguments: &PrefixArguments<'s>,
        dependent_arguments: bool,
        declared: bool,
        namespace_only: bool,
    ) -> Result<NextPrefixArguments, ParserFailure<E>> {
        if component.kind != NameComponentKind::Identifier {
            info.prefix_uncertain = if info.prefix == PrefixState::Dependent {
                info.prefix_uncertain
            } else {
                !this.st().in_template_definition()
            };
            info.prefix = PrefixState::Dependent;
            info.prefix_scope = None;
            info.prefix_specialization = false;
            info.prefix_approximate = false;
            return Ok(NextPrefixArguments::Unchanged);
        }
        let identifier = component.identifier().must();
        let binding = Self::resolve_component(
            this.rb(),
            identifier,
            info,
            prefix_arguments,
            true,
            false,
            namespace_only,
        )?;
        if binding.pack {
            let mentions = this.st().pack_mentions_.get().wrapping_add(1);
            this.st().pack_mentions_.set(mentions);
        }
        if binding.parameter || binding.dependent() {
            let mentions = this.st().template_parameter_mentions_.get().wrapping_add(1);
            this.st().template_parameter_mentions_.set(mentions);
        }
        let mut guesses = 0;
        if binding.scope.is_some()
            && ((binding.flags & (NameBinding::kApproximate | NameBinding::kDependent)) != 0
                || (info.prefix == PrefixState::Known
                    && (info.prefix_dependent
                        || info.prefix_approximate
                        || info.prefix_specialization)))
        {
            guesses = Self::prefix_guesses(&mut this, identifier, info, &binding, declared);
        }
        let dependent = guesses & NameBinding::kDependent != 0;
        let was_dependent = info.prefix == PrefixState::Dependent;
        let dependent_prefix = info.prefix_dependent;
        let specialized_prefix = info.prefix_specialization;
        info.prefix_specialization = false;
        info.prefix_dependent = false;
        info.prefix_approximate = false;
        let mut next = NextPrefixArguments::None;
        if let Some(binding_scope) = binding.scope
            && !this.st().scope_pending(binding_scope)
            && !dependent
        {
            info.prefix = PrefixState::Known;
            info.prefix_scope = Some(binding_scope);
            let record = std::num::NonZeroU8::new(if component.has_arguments {
                0
            } else {
                binding.specialization_record()
            });
            info.prefix_specialization = if component.has_arguments {
                !dependent_arguments && binding.category == NameCategory::TypeTemplate
            } else {
                binding.specialization()
            };
            info.prefix_dependent = component.has_arguments
                && dependent_arguments
                && binding.category == NameCategory::TypeTemplate;
            info.prefix_approximate = guesses & NameBinding::kApproximate != 0;
            if info.prefix_specialization
                && binding_scope.parameter_bases.get() != 0
                && (component.has_arguments || record.is_some())
            {
                // record is None exactly when the component has arguments.
                next = match record {
                    Some(record) => NextPrefixArguments::Record(record),
                    None => NextPrefixArguments::Component,
                };
            }
        } else if binding.category == NameCategory::Type
            || binding.category == NameCategory::TypeTemplate
            || was_dependent
            || dependent
        {
            if !was_dependent {
                info.prefix_uncertain = !this.st().in_template_definition()
                    || (!dependent_arguments
                        && !dependent_prefix
                        && (specialized_prefix
                            || (component.has_arguments
                                && binding.category == NameCategory::TypeTemplate)));
            }
            info.prefix = PrefixState::Dependent;
            info.prefix_scope = None;
        } else {
            info.prefix = PrefixState::Unknown;
            info.prefix_scope = None;
        }
        Ok(next)
    }

    pub(super) fn prefix_guesses<'s>(
        this: &mut Ps<'_, 's, 'a, E>,
        identifier: &Identifier,
        info: &NameInfo<'a>,
        binding: &NameBinding<'a>,
        declared: bool,
    ) -> u8 {
        let known = info.prefix == PrefixState::Known;
        let mut dependent = false;
        if !declared && known && info.prefix_dependent {
            dependent =
                !this.st().current_instantiation(info.prefix_scope.must()) || binding.dependent();
        } else if !declared && binding.dependent() {
            dependent = info.prefix == PrefixState::Unqualified
                || (known && this.st().current_instantiation(info.prefix_scope.must()));
        }
        if dependent {
            return NameBinding::kDependent;
        }
        let approximate = binding.approximate()
            || (known
                && (info.prefix_approximate
                    || (info.prefix_specialization
                        && this.st().scopes().has_category_conflicts()
                        && this
                            .st()
                            .scopes()
                            .member_specialized_ident(info.prefix_scope.must(), identifier))));
        if approximate {
            NameBinding::kApproximate
        } else {
            0
        }
    }

    pub(super) fn template_id_follows<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        identifier: &Identifier,
        info: &NameInfo<'a>,
        prefix_arguments: &PrefixArguments<'s>,
        mode: NameMode,
        template_keyword: bool,
    ) -> Result<TemplateIdChoice, ParserFailure<E>> {
        if template_keyword {
            return Ok(TemplateIdChoice::Yes);
        }
        if mode == NameMode::Member && info.prefix == PrefixState::Unqualified {
            return Ok(if this.st().scopes().ever_template(identifier) {
                TemplateIdChoice::MaybeCall
            } else {
                TemplateIdChoice::No
            });
        }
        let binding = Self::resolve_component(
            this.rb(),
            identifier,
            info,
            prefix_arguments,
            false,
            mode == NameMode::Declarator,
            false,
        )?;
        if IsTemplateCategory(binding.category) {
            return Ok(TemplateIdChoice::Yes);
        }
        if binding.category == NameCategory::Value
            && info.prefix == PrefixState::Unqualified
            && this.st().scopes().unqualified_template_ident(identifier)?
        {
            return Ok(TemplateIdChoice::Yes);
        }
        if binding.category != NameCategory::None {
            return Ok(TemplateIdChoice::No);
        }
        if info.prefix == PrefixState::Dependent
            && (!info.prefix_uncertain || !this.st().scopes().ever_template(identifier))
        {
            return Ok(TemplateIdChoice::No);
        }
        Ok(TemplateIdChoice::Maybe)
    }

    /// C++ `parse_name(mode, info)` with the caller's `NameInfo info;`
    /// uninitialized, as the C++ declares it. parse_name_components assigns
    /// the whole record before it reads anything; here that assignment is
    /// the first statement of parse_name, which writes the storage and
    /// hands the initialized record on (nothing reads the caller's record
    /// in between, so the order of effects is the same).
    pub(super) fn parse_name<'s>(
        this: Ps<'_, 's, 'a, E>,
        mode: NameMode,
        info: &mut MaybeUninit<NameInfo<'a>>,
    ) -> Result<Option<RefNode<'s, Name>>, ParserFailure<E>> {
        let info = info.write(name_info_start!());
        Self::parse_name_started(this, mode, info)
    }

    /// parse_name for a caller whose record is already initialized (a
    /// staged caller's local): the same assignment, then the same body.
    pub(super) fn parse_name_into<'s>(
        this: Ps<'_, 's, 'a, E>,
        mode: NameMode,
        info: &mut NameInfo<'a>,
    ) -> Result<Option<RefNode<'s, Name>>, ParserFailure<E>> {
        *info = name_info_start!();
        Self::parse_name_started(this, mode, info)
    }

    /// parse_name after the assignment of `info` that begins
    /// parse_name_components.
    fn parse_name_started<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        mode: NameMode,
        info: &mut NameInfo<'a>,
    ) -> Result<Option<RefNode<'s, Name>>, ParserFailure<E>> {
        if !this.st().scopes().has_conflicts() && !this.st().alternatives_active_.get() {
            return Self::parse_name_components(this, mode, info);
        }
        let outer_component = this.st().conflicts().name_component.get();
        let outer_category = this.st().conflicts().name_category.get();
        let outer_alternatives = this.st().conflicts().name_alternatives.get();
        this.st().conflicts().name_component.set(-1);
        let name = Self::parse_name_components(this.rb(), mode, info)?;
        if let Some(name) = name
            && this.st().conflicts().name_component.get() >= 0
            && !this.st().conflicts().statement().has_name()
        {
            let component = this.st().conflicts().name_component.get() as u32;
            let category = this.st().conflicts().name_category.get();
            let alternatives = this.st().conflicts().name_alternatives.get();
            Self::set_statement_conflict(&this, name, component, category, alternatives);
        }
        this.st().conflicts().name_component.set(outer_component);
        this.st().conflicts().name_category.set(outer_category);
        this.st()
            .conflicts()
            .name_alternatives
            .set(outer_alternatives);
        Ok(name)
    }

    pub(super) fn parse_name_components<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        mode: NameMode,
        info: &mut NameInfo<'a>,
    ) -> Result<Option<RefNode<'s, Name>>, ParserFailure<E>> {
        // `info` holds name_info_start!(): parse_name assigned it.
        let mut name = Self::draft::<Name>(&this)?;
        let location = this.st().location()?;
        name.set(|n| &n.location, location);
        if this.st().at(TokenKind::OP_COLON2, 0)? {
            this.st().next();
            name.set(|n| &n.global, true);
            info.prefix = PrefixState::Known;
            info.prefix_scope = Some(this.st().scopes().global());
        }
        this.cells().components_.with_records(|components| {
            let mut prefix_arguments = PrefixArguments::None;
            let mut more = true;
            while more {
                if !Self::parse_name_component(
                    this.rb(),
                    mode,
                    components,
                    info,
                    &mut prefix_arguments,
                    &mut more,
                )? {
                    return Ok(None);
                }
            }
            let components = components.take(&mut this.arena())?;
            name.set_list(|n| &n.components, components);
            Ok(Some(name.publish_ref()))
        })
    }

    pub(super) fn parse_name_component<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        mode: NameMode,
        components: &mut RecordFrame<'_, 's, NameComponent>,
        info: &mut NameInfo<'a>,
        prefix_arguments: &mut PrefixArguments<'s>,
        more: &mut bool,
    ) -> Result<bool, ParserFailure<E>> {
        *more = false;
        let mut component = DraftVal::<NameComponent>::zeroed();
        let mut component_arguments = ArenaSlice::empty();
        let location = this.st().location()?;
        component.update_tagged_head(|c| &c.head, |h| h.location = location);
        if this.st().at(TokenKind::KW_TEMPLATE, 0)?
            && (info.prefix != PrefixState::Unqualified || mode == NameMode::Member)
        {
            component.update_tagged_head(|c| &c.head, |h| h.template_keyword = true);
            this.st().next();
        }
        let gnu_decltype = components.is_empty()
            && info.prefix == PrefixState::Unqualified
            && (mode == NameMode::Expression || mode == NameMode::Type)
            && this.st().at(TokenKind::OP_LPAREN, 1)?
            && this.st().at_gnu_decltype(0)?;
        if let Some(identifier) = this.st().identifier_at(0)?
            && !gnu_decltype
        {
            component.update_tagged_head(|c| &c.head, |h| h.kind = NameComponentKind::Identifier);
            component.set_tagged_a(|c| &c.head, Some(identifier));
            if this.c_before_c99_
                && std::ptr::eq(identifier, this.st().func_ident())
                && mode == NameMode::Expression
            {
                let token = this.st().tok(0)?;
                this.require_c_extension_token(&token, CEdition::C99, c"__func__ requires C99")?;
            }
            this.st().next();
            let mentions = this.st().template_parameter_mentions_.get();
            let conflicts = this.st().conflicts().uses.get();
            if this.st().at(TokenKind::OP_LT, 0)? {
                let choice = Self::template_id_follows(
                    this.rb(),
                    identifier,
                    info,
                    prefix_arguments,
                    mode,
                    component.template_keyword,
                )?;
                if choice == TemplateIdChoice::Yes {
                    if !Self::parse_template_arguments(this.rb(), &mut component_arguments)? {
                        return Ok(false);
                    }
                    component.set_list(|c| &c.arguments, component_arguments);
                    component.update_tagged_head(|c| &c.head, |h| h.has_arguments = true);
                } else if choice == TemplateIdChoice::Maybe || choice == TemplateIdChoice::MaybeCall
                {
                    let call_follows = choice == TemplateIdChoice::MaybeCall;
                    let key = this.st().template_list_key(call_follows);
                    if !this.st().abandoning_lists_.get()
                        && !this.template_list_failed_before(&key)
                        && this.st().closing_angle_ahead()?
                    {
                        if this.st().open_lists_.len() == this.st().open_lists_base_.get() {
                            let has_arguments = Self::try_outermost_template_arguments(
                                this.rb(),
                                &mut component_arguments,
                                call_follows,
                                &key,
                            )?;
                            component.set_list(|c| &c.arguments, component_arguments);
                            component.update_tagged_head(
                                |c| &c.head,
                                |h| h.has_arguments = has_arguments,
                            );
                        } else {
                            this.st().open_lists_.push(key)?;
                            let arguments = Self::tentative::<LiftArenaSlice<TemplateArgument>, ()>(
                                this.rb(),
                                |mut q, _| {
                                    let mut arguments = ArenaSlice::empty();
                                    if !Self::parse_template_arguments(q.rb(), &mut arguments)?
                                        || q.st().abandoning_lists_.get()
                                        || (call_follows
                                            && (!MemberTemplateSuffix(&q.st().tok(0)?)
                                                || !q.member_template_arguments_plausible(
                                                    arguments.as_slice(),
                                                )))
                                    {
                                        // Inside the region, before its
                                        // rewind, as the C++ does.
                                        Self::abandon_template_lists(&mut q)?;
                                        return Ok(Speculated::Rewound(()));
                                    }
                                    Ok(Speculated::Kept(arguments))
                                },
                            )?;
                            let Some(arguments) = arguments.kept() else {
                                return Ok(false);
                            };
                            this.st().open_lists_.pop();
                            component_arguments = arguments;
                            component.set_list(|c| &c.arguments, component_arguments);
                            component.update_tagged_head(|c| &c.head, |h| h.has_arguments = true);
                        }
                    }
                }
            }
            let continues = this.st().at(TokenKind::OP_COLON2, 0)?
                && (this.st().at_identifier(1)?
                    || this.st().at(TokenKind::KW_TEMPLATE, 1)?
                    || this.st().at(TokenKind::OP_COMPL, 1)?
                    || this.st().at(TokenKind::KW_OPERATOR, 1)?);
            if continues {
                let dependent_arguments = this.st().template_parameter_mentions_.get() != mentions;
                let declared = mode == NameMode::Declarator || this.st().naming_declared_.get();
                let next = Self::advance_prefix(
                    this.rb(),
                    &component,
                    info,
                    prefix_arguments,
                    dependent_arguments,
                    declared,
                    mode == NameMode::Namespace,
                )?;
                match next {
                    NextPrefixArguments::Unchanged => {}
                    NextPrefixArguments::None => *prefix_arguments = PrefixArguments::None,
                    NextPrefixArguments::Component => {
                        *prefix_arguments = PrefixArguments::Component(component_arguments)
                    }
                    NextPrefixArguments::Record(record) => {
                        *prefix_arguments = PrefixArguments::Record(record)
                    }
                }
                this.st().next();
                this.note_name_conflict(conflicts, components.size());
                components.push(component)?;
                *more = true;
                return Ok(true);
            }
            let declared = mode == NameMode::Declarator || this.st().naming_declared_.get();
            let binding = Self::resolve_component(
                this.rb(),
                identifier,
                info,
                prefix_arguments,
                false,
                declared,
                mode == NameMode::Namespace,
            )?;
            info.category = binding.category;
            info.scope = binding.scope;
            info.template_member = info.prefix == PrefixState::Known
                && (info.prefix_specialization || info.prefix_dependent);
            info.approximate = binding.approximate();
            info.dependent = binding.dependent() && info.prefix == PrefixState::Unqualified;
            info.specialization = binding.specialization()
                || (component.has_arguments
                    && binding.category == NameCategory::TypeTemplate
                    && this.st().template_parameter_mentions_.get() == mentions);
            if binding.pack && mode != NameMode::Member {
                let mentions = this.st().pack_mentions_.get().wrapping_add(1);
                this.st().pack_mentions_.set(mentions);
            }
            if binding.parameter && mode != NameMode::Member {
                let mentions = this.st().template_parameter_mentions_.get().wrapping_add(1);
                this.st().template_parameter_mentions_.set(mentions);
            }
            this.note_name_conflict(conflicts, components.size());
            components.push(component)?;
            return Ok(true);
        }
        Self::parse_non_identifier_component(
            this,
            mode,
            components,
            info,
            more,
            component,
            gnu_decltype,
        )
    }

    #[inline(never)]
    fn parse_non_identifier_component<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        mode: NameMode,
        components: &mut RecordFrame<'_, 's, NameComponent>,
        info: &mut NameInfo<'a>,
        more: &mut bool,
        mut component: DraftVal<'s, NameComponent>,
        gnu_decltype: bool,
    ) -> Result<bool, ParserFailure<E>> {
        if this.st().at(TokenKind::OP_COMPL, 0)? && mode != NameMode::Type {
            this.st().next();
            component.update_tagged_head(|c| &c.head, |h| h.kind = NameComponentKind::Destructor);
            if this.st().at(TokenKind::KW_DECLTYPE, 0)? {
                this.st().next();
                component.update_tagged_head(|c| &c.head, |h| h.destructor_decltype = true);
                let operand = Self::parse_decltype_operand(this.rb())?;
                component.set_tagged_n2(|c| &c.head, operand);
                if operand.is_none() {
                    return Ok(false);
                }
            } else {
                let Some(identifier) = this.st().identifier_at(0)? else {
                    return this.st().fail();
                };
                component.set_tagged_a(|c| &c.head, Some(identifier));
                this.st().next();
                if this.st().at(TokenKind::OP_LT, 0)? {
                    let mut arguments = ArenaSlice::empty();
                    if !Self::parse_template_arguments(this.rb(), &mut arguments)? {
                        return Ok(false);
                    }
                    component.set_list(|c| &c.arguments, arguments);
                    component.update_tagged_head(|c| &c.head, |h| h.has_arguments = true);
                }
            }
            components.push(component)?;
            return Ok(true);
        }
        if this.st().at(TokenKind::KW_OPERATOR, 0)? && mode != NameMode::Type {
            let member_of = if info.prefix == PrefixState::Known
                && info
                    .prefix_scope
                    .is_some_and(|scope| scope.kind() == ScopeKind::Class)
            {
                info.prefix_scope
            } else {
                None
            };
            if !Self::parse_operator_name(this.rb(), &mut component, member_of)? {
                return Ok(false);
            }
            if this.st().at(TokenKind::OP_LT, 0)? && component.kind != NameComponentKind::Conversion
            {
                let arguments = Self::tentative::<LiftArenaSlice<TemplateArgument>, bool>(
                    this.rb(),
                    |mut q, _| {
                        let mut arguments = ArenaSlice::empty();
                        if Self::parse_template_arguments(q.rb(), &mut arguments)? {
                            return Ok(Speculated::Kept(arguments));
                        }
                        // Read before the rewind, as the C++ reads it while
                        // its guard is still open (restore does not change it).
                        Ok(Speculated::Rewound(q.st().abandoning_lists_.get()))
                    },
                )?;
                match arguments {
                    Speculated::Kept(arguments) => {
                        component.set_list(|c| &c.arguments, arguments);
                        component.update_tagged_head(|c| &c.head, |h| h.has_arguments = true);
                    }
                    Speculated::Rewound(abandoning) => {
                        if abandoning {
                            return Ok(false);
                        }
                    }
                }
            }
            info.category = NameCategory::Value;
            components.push(component)?;
            return Ok(true);
        }
        if gnu_decltype
            || (this.st().at(TokenKind::KW_DECLTYPE, 0)?
                && components.is_empty()
                && info.prefix == PrefixState::Unqualified)
        {
            component.update_tagged_head(|c| &c.head, |h| h.kind = NameComponentKind::Decltype);
            let operand = if gnu_decltype {
                G::parse_gnu_decltype_operand(this.rb())?
            } else {
                this.st().next();
                Self::parse_decltype_operand(this.rb())?
            };
            component.set_tagged_n2(|c| &c.head, operand);
            if operand.is_none() {
                return Ok(false);
            }
            components.push(component)?;
            if this.st().at(TokenKind::OP_COLON2, 0)?
                && (this.st().at_identifier(1)?
                    || this.st().at(TokenKind::KW_TEMPLATE, 1)?
                    || this.st().at(TokenKind::OP_COMPL, 1)?)
            {
                this.st().next();
                info.prefix = PrefixState::Dependent;
                *more = true;
                return Ok(true);
            }
            info.category = NameCategory::Type;
            return Ok(true);
        }
        this.st().fail()
    }

    pub(super) fn parse_operator_name<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        component: &mut DraftVal<'s, NameComponent>,
        member_of: Option<ScopeRef<'a>>,
    ) -> Result<bool, ParserFailure<E>> {
        if !this.st().expect(TokenKind::KW_OPERATOR)? {
            return Ok(false);
        }
        component.update_tagged_head(|c| &c.head, |h| h.kind = NameComponentKind::Operator);
        let token = this.st().tok(0)?;
        if token.is(TokenKind::KW_NEW) || token.is(TokenKind::KW_DELETE) {
            component.update_tagged_head(|c| &c.head, |h| h.op = token.simple);
            this.st().next();
            if this.st().at(TokenKind::OP_LSQUARE, 0)? && this.st().at(TokenKind::OP_RSQUARE, 1)? {
                component.update_tagged_head(|c| &c.head, |h| h.array_form = true);
                this.st().next();
                this.st().next();
            }
            return Ok(true);
        }
        if (token.is(TokenKind::OP_LPAREN) && this.st().at(TokenKind::OP_RPAREN, 1)?)
            || (token.is(TokenKind::OP_LSQUARE) && this.st().at(TokenKind::OP_RSQUARE, 1)?)
        {
            component.update_tagged_head(|c| &c.head, |h| h.op = token.simple);
            this.st().next();
            this.st().next();
            return Ok(true);
        }
        if this.st().at_shift_right()? && (this.st().tok(1)?.flags & kSecondShiftHalf) != 0 {
            component.update_tagged_head(|c| &c.head, |h| h.op = TokenKind::OP_RSHIFT);
            this.st().next();
            this.st().next();
            return Ok(true);
        }
        let next = this.st().tok(1)?;
        let keyword_suffix = next.kind == ParseTokenKind::Simple
            && next.location == token.location.wrapping_add(2)
            && next.spelling.length != 0
            && this.st().spelled_word_at(1)?;
        if token.is_literal()
            && token.flags & kStringLiteral != 0
            && token.spelling.length == 2
            && (this.st().at_identifier(1)? || keyword_suffix)
        {
            component
                .update_tagged_head(|c| &c.head, |h| h.kind = NameComponentKind::LiteralOperator);
            this.st().next();
            let identifier = this.st().suffix_identifier_at(0)?;
            component.set_tagged_a(|c| &c.head, identifier);
            this.st().next();
            return Ok(true);
        }
        if token.kind == ParseTokenKind::Simple && IsOverloadableOperator(token.simple) {
            let alternative = this.st().spelled_alternative_at(0)?;
            component.update_tagged_head(
                |c| &c.head,
                |h| {
                    h.op = token.simple;
                    h.alternative = alternative;
                },
            );
            this.st().next();
            return Ok(true);
        }
        component.update_tagged_head(|c| &c.head, |h| h.kind = NameComponentKind::Conversion);
        let outer = if let Some(member_of) = member_of {
            let member_scope = Self::member_lookup_scope(&mut this, member_of)?;
            Some(this.st().scopes().enter(member_scope))
        } else {
            None
        };
        let conversion = G::parse_type_id(
            this.rb(),
            DeclaratorMode::Conversion,
            true,
            TypeIdContext::General,
        )?;
        component.set_tagged_r1(|c| &c.head, conversion);
        if let Some(outer) = outer {
            this.st().scopes().set_current(outer);
        }
        Ok(conversion.is_some())
    }

    /// Parser::member_lookup_scope (parser_declarators.cpp).
    pub(super) fn member_lookup_scope<'s>(
        this: &mut Ps<'_, 's, 'a, E>,
        member_of: ScopeRef<'a>,
    ) -> Result<ScopeRef<'a>, ParserFailure<E>> {
        let outer = this.st().scopes().current();
        let scope = this.st().scopes().push_unnamed(ScopeKind::Block)?;
        scope.member_of.set(Some(member_of));
        scope
            .uncertain_bases
            .set(scope.uncertain_bases.get() || member_of.uncertain_bases.get());
        this.st().scopes().set_current(outer);
        Ok(scope)
    }

    pub(super) fn parse_template_arguments<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        arguments: &mut ArenaSlice<'s, TemplateArgument>,
    ) -> Result<bool, ParserFailure<E>> {
        // The C++ opens its ListFrame after the nesting guard and the `<`;
        // opening the frame first only records the stack's length, and keeps
        // the whole body in the one closure (two levels of call otherwise:
        // the small function inlines into its callers, the closure then has
        // several call sites and inlines into none).
        this.cells().template_args_.with_records(|list| {
            let _nesting = NestingGuard::new(this.cells())?;
            if !this.st().expect(TokenKind::OP_LT)? {
                return Ok(false);
            }
            let saved_angle = this.st().angle_.get();
            this.st().angle_.set(true);
            let mut parsed = true;
            if !this.st().at_close_angle()? {
                loop {
                    if !Self::parse_template_argument(this.rb(), list)? {
                        parsed = false;
                        break;
                    }
                    if !this.st().accept(TokenKind::OP_COMMA)? {
                        break;
                    }
                }
            }
            this.st().angle_.set(saved_angle);
            if !parsed || !this.st().at_close_angle()? {
                return this.st().fail();
            }
            this.st().next();
            *arguments = list.take(&mut this.arena())?;
            Ok(true)
        })
    }

    pub(super) fn try_outermost_template_arguments<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        arguments: &mut ArenaSlice<'s, TemplateArgument>,
        call_follows: bool,
        key: &TemplateListKey,
    ) -> Result<bool, ParserFailure<E>> {
        this.st().open_lists_.push(*key)?;
        let kept =
            Self::tentative::<LiftArenaSlice<TemplateArgument>, ()>(this.rb(), |mut q, _| {
                let mut arguments = ArenaSlice::empty();
                let parsed = Self::parse_template_arguments(q.rb(), &mut arguments)?
                    && !q.st().abandoning_lists_.get()
                    && (!call_follows
                        || (MemberTemplateSuffix(&q.st().tok(0)?)
                            && q.member_template_arguments_plausible(arguments.as_slice())));
                Ok(if parsed {
                    Speculated::Kept(arguments)
                } else {
                    Speculated::Rewound(())
                })
            })?;
        if this.st().abandoning_lists_.get() {
            this.st().abandoning_lists_.set(false);
            let position = this.st().abandoned_error_position_.get();
            this.st().error_position_.set(position);
            let location = this.st().abandoned_error_location_.get();
            this.st().error_location_.set(location);
        }
        let base = this.st().open_lists_base_.get();
        this.st().open_lists_.truncate(base);
        match kept {
            Speculated::Kept(kept) => {
                *arguments = kept;
                Ok(true)
            }
            Speculated::Rewound(()) => {
                *arguments = ArenaSlice::empty();
                Self::remember_failed_template_list(&mut this, key)?;
                Ok(false)
            }
        }
    }

    /// Parser::remember_failed_template_lists for one key.
    fn remember_failed_template_list<'s>(
        this: &mut Ps<'_, 's, 'a, E>,
        key: &TemplateListKey,
    ) -> Result<(), ParserFailure<E>> {
        let size = this.st().failed_template_lists_.len();
        // One key: the growth of the range rule (size + max(size, 1)) is the
        // growth of push.
        this.st().failed_template_lists_.push(*key)?;
        this.st()
            .failed_template_lists_
            .inplace_merge(size, TemplateListKey::less);
        Ok(())
    }

    /// Parser::abandon_template_lists.
    fn abandon_template_lists<'s>(this: &mut Ps<'_, 's, 'a, E>) -> Result<(), ParserFailure<E>> {
        let base = this.st().open_lists_base_.get();
        let size = this.st().failed_template_lists_.len();
        let count = this.st().open_lists_.len() - base;
        if count != 0 {
            // The C++ inserts the open lists as one range: a request of the
            // range rule when they do not fit, then the copies.
            this.st().failed_template_lists_.reserve_len(size + count)?;
            for index in base..base + count {
                let key = this.st().open_lists_.at(index);
                this.st().failed_template_lists_.push(key)?;
            }
        }
        this.st()
            .failed_template_lists_
            .inplace_merge(size, TemplateListKey::less);
        this.st().open_lists_.truncate(base);
        if this.st().abandoning_lists_.get() {
            return Ok(());
        }
        this.st().abandoning_lists_.set(true);
        let position = this.st().error_position_.get();
        this.st().abandoned_error_position_.set(position);
        let location = this.st().error_location_.get();
        this.st().abandoned_error_location_.set(location);
        Ok(())
    }

    pub(super) fn parse_template_argument<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        arguments: &mut RecordFrame<'_, 's, TemplateArgument>,
    ) -> Result<bool, ParserFailure<E>> {
        let _nesting = NestingGuard::new(this.cells())?;
        let mentions = this.st().pack_mentions_.get();
        let mut r#type: Option<RefNode<'s, TypeId>> = None;
        let mut expression: Option<Node<'s, Expr>> = None;
        // at_trait writes its enum even when the resulting predicate fails.
        let mut r#trait = GnuTrait(0);
        let trait_expression = this.st().at_trait(&mut r#trait)? && !IsGnuTypeTransform(r#trait);
        if !trait_expression && this.name_starts_here()? {
            let start = this.st().location()?;
            // C++ `NameInfo info;`, which parse_name assigns first.
            let mut info = name_info_start!();
            let Some(name) = Self::parse_name_started(this.rb(), NameMode::Expression, &mut info)?
            else {
                return Ok(false);
            };
            let mut type_name = is_type(this.st().lexical_hints_, &name, &info);
            if !type_name
                && info.category == NameCategory::None
                && ((info.prefix == PrefixState::Known && !info.prefix_dependent)
                    || (info.prefix == PrefixState::Dependent && info.prefix_uncertain))
            {
                type_name = this.template_argument_declarator_ahead()?;
            }
            if type_name {
                let kept = Self::tentative_with::<LiftRefNode<Name>, LiftRefNode<TypeId>, ()>(
                    this.rb(),
                    name,
                    |mut q, name, _| {
                        let r#type = G::parse_type_id_from_name(q.rb(), name, &info, start)?;
                        if let Some(r#type) = r#type
                            && (q.st().at(TokenKind::OP_COMMA, 0)?
                                || q.st().at_close_angle()?
                                || q.st().at(TokenKind::OP_DOTS, 0)?)
                        {
                            return Ok(Speculated::Kept(r#type));
                        }
                        Ok(Speculated::Rewound(()))
                    },
                )?;
                r#type = kept.kept();
                if this.st().abandoning_lists_.get() {
                    return Ok(false);
                }
            }
            if r#type.is_none() {
                let primary = G::primary_from_name(this.rb(), name, &mut info, start, false)?;
                expression = match primary {
                    None => None,
                    Some(primary) => G::continue_assignment_expression(this.rb(), primary)?,
                };
                if expression.is_none() {
                    return Ok(false);
                }
            }
        } else if !trait_expression && this.at_type_specifier_start(0)? {
            let kept = Self::tentative::<LiftRefNode<TypeId>, ()>(this.rb(), |mut q, _| {
                let r#type = G::parse_type_id(
                    q.rb(),
                    DeclaratorMode::Abstract,
                    false,
                    TypeIdContext::General,
                )?;
                if let Some(r#type) = r#type
                    && (q.st().at(TokenKind::OP_COMMA, 0)?
                        || q.st().at_close_angle()?
                        || q.st().at(TokenKind::OP_DOTS, 0)?)
                {
                    return Ok(Speculated::Kept(r#type));
                }
                Ok(Speculated::Rewound(()))
            })?;
            r#type = kept.kept();
            if this.st().abandoning_lists_.get() {
                return Ok(false);
            }
        }
        if r#type.is_none() && expression.is_none() {
            expression = G::parse_assignment_expression(this.rb())?;
            if expression.is_none() {
                return Ok(false);
            }
        }
        let pack = this.st().accept(TokenKind::OP_DOTS)?;
        if pack
            || r#type.is_some_and(|r#type| {
                r#type
                    .declarator
                    .get()
                    .is_some_and(|declarator| declarator.pack.get() != PackPosition::None)
            })
        {
            this.st().pack_mentions_.set(mentions);
        }
        let mut argument = DraftVal::<TemplateArgument>::zeroed();
        argument.set_ref(|a| &a.r#type, r#type);
        argument.set_child(|a| &a.expression, expression);
        argument.set(|a| &a.pack, pack);
        arguments.push(argument)?;
        Ok(true)
    }

    pub(super) fn parse_decltype_operand<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        if !this.st().expect(TokenKind::OP_LPAREN)? {
            return Ok(None);
        }
        let saved_angle = this.st().angle_.get();
        this.st().angle_.set(false);
        let operand = G::parse_expression(this.rb())?;
        this.st().angle_.set(saved_angle);
        if operand.is_none() || !this.st().expect(TokenKind::OP_RPAREN)? {
            return Ok(None);
        }
        Ok(operand)
    }
}

impl<'a, E: ParserThrown> Parser<'a, E> {
    pub(super) fn note_name_conflict(&self, conflicts: u32, component: u32) {
        if self.state.conflicts().uses.get() != conflicts
            && self.state.conflicts().name_component.get() < 0
        {
            self.state.conflicts().name_component.set(component as i32);
            self.state
                .conflicts()
                .name_category
                .set(self.state.conflicts().last.get());
            self.state
                .conflicts()
                .name_alternatives
                .set(self.state.conflicts().last_alternatives.get());
        }
    }
}

impl<'a, E: ParserThrown> ParserState<'a, E> {
    pub(super) fn current_instantiation(&self, templ: ScopeRef<'a>) -> bool {
        let mut scope = Some(self.scopes_.current());
        while let Some(current) = scope {
            if current == templ {
                return true;
            }
            let mut cls = current.member_of.get();
            while let Some(c) = cls {
                if c.kind() != ScopeKind::Class {
                    break;
                }
                if c == templ {
                    return true;
                }
                cls = c.member_of.get().or_else(|| c.parent.get());
            }
            scope = current.parent.get();
        }
        false
    }

    fn argument_class(
        &self,
        argument: &TemplateArgument,
    ) -> Result<NameBinding<'a>, ParserFailure<E>> {
        let Some(r#type) = argument.r#type.get() else {
            return Ok(NameBinding::new());
        };
        if argument.pack || !r#type.declarator.is_null() || r#type.specifiers.len() != 1 {
            return Ok(NameBinding::new());
        }
        let specifier = r#type.get().specifiers.get(0).must();
        if specifier.kind != DeclSpecKind::Name {
            return Ok(NameBinding::new());
        }
        let name = specifier.name().must();
        let mut scope = if name.global {
            Some(self.scopes_.global())
        } else {
            None
        };
        let mut binding = NameBinding::new();
        let mut specialization = false;
        for (i, component) in name.components.iter().enumerate() {
            if component.kind != NameComponentKind::Identifier {
                return Ok(NameBinding::new());
            }
            let prefix = (i as u32).wrapping_add(1) < name.components.len();
            binding = if let Some(current) = scope {
                crate::compat::cpp_try!(self.scopes_.lookup_in_ident(
                    current,
                    component.identifier().must(),
                    prefix,
                    specialization,
                    false
                ))
            } else {
                crate::compat::cpp_try!(self.scopes_.lookup_ident(
                    component.identifier().must(),
                    prefix,
                    false
                ))
            };
            let Some(next_scope) = binding.scope else {
                return Ok(NameBinding::new());
            };
            if self.scope_pending(next_scope) {
                return Ok(NameBinding::new());
            }
            scope = Some(next_scope);
            specialization = component.has_arguments || binding.specialization();
        }
        Ok(if scope.is_some_and(|s| s.kind() == ScopeKind::Class) {
            binding
        } else {
            NameBinding::new()
        })
    }
}

impl<'a, E: ParserThrown, G> Staged<'a, E, G> {
    pub(super) fn record_fixed_base<'s>(
        this: &Ps<'_, 's, 'a, E>,
        class_scope: ScopeRef<'a>,
        templ: ScopeRef<'a>,
        arguments: ArenaSlice<'s, TemplateArgument>,
    ) -> Result<(), ParserFailure<E>> {
        this.tables(|f| &f.5)
            .push_row(&class_scope.as_ref().fixed_bases, templ, arguments)?;
        Ok(())
    }

    pub(super) fn fixed_base_lookup(
        this: &Ps<'_, '_, 'a, E>,
        cls: ScopeRef<'a>,
        identifier: &Identifier,
        prefix_only: bool,
        depth: u32,
    ) -> Result<NameBinding<'a>, ParserFailure<E>> {
        if !cls.uncertain_bases.get() || depth > 8 {
            return Ok(NameBinding::new());
        }
        if cls.fixed_bases.get() != 0 {
            let j = cls.fixed_bases.get() as usize - 1;
            let tables = this.tables(|f| &f.5);
            let mut i = 0;
            while i < tables.row_len(j) {
                let (templ, arguments) = tables.row(j, i);
                let binding = Self::parameter_base_lookup(
                    this,
                    templ,
                    arguments,
                    identifier,
                    prefix_only,
                    depth.wrapping_add(1),
                )?;
                if binding.category != NameCategory::None {
                    return Ok(binding);
                }
                i += 1;
            }
        }
        let mut edge = cls.edges.get();
        while let Some(current) = edge {
            if !current.dependent && current.target.kind() == ScopeKind::Class {
                let binding = Self::fixed_base_lookup(
                    this,
                    current.target,
                    identifier,
                    prefix_only,
                    depth.wrapping_add(1),
                )?;
                if binding.category != NameCategory::None {
                    return Ok(binding);
                }
            }
            edge = current.next;
        }
        Ok(NameBinding::new())
    }

    pub(super) fn parameter_base_lookup<'s>(
        this: &Ps<'_, 's, 'a, E>,
        templ: ScopeRef<'a>,
        arguments: ArenaSlice<'s, TemplateArgument>,
        identifier: &Identifier,
        prefix_only: bool,
        depth: u32,
    ) -> Result<NameBinding<'a>, ParserFailure<E>> {
        if templ.parameter_bases.get() == 0 || depth > 8 {
            return Ok(NameBinding::new());
        }
        let state = &this.host().state;
        let j = templ.parameter_bases.get() as usize - 1;
        let bases = state.parameter_bases_.borrow();
        for b in 0..bases[j].len() {
            let base = bases[j][b];
            let index = base & !ParserState::<E>::kPackBase;
            let end = if base & ParserState::<E>::kPackBase != 0 {
                arguments.len()
            } else {
                index.wrapping_add(1)
            };
            let mut i = index;
            while i < end && i < arguments.len() {
                let argument = &arguments.as_slice()[i as usize];
                let argument_binding = state.argument_class(argument)?;
                let Some(named) = argument_binding.scope else {
                    i = i.wrapping_add(1);
                    continue;
                };
                let name = argument
                    .r#type
                    .get()
                    .must()
                    .get()
                    .specifiers
                    .get(0)
                    .must()
                    .name()
                    .must();
                let last = name.get().last_component();
                let record = if !last.has_arguments && named.parameter_bases.get() != 0 {
                    Self::specialization_record(this, name)?
                } else {
                    0
                };
                let specialization = last.has_arguments || argument_binding.specialization();
                let mut binding = state.scopes_.lookup_in_ident(
                    named,
                    identifier,
                    prefix_only,
                    specialization,
                    false,
                )?;
                if binding.category == NameCategory::None
                    && specialization
                    && named.parameter_bases.get() != 0
                    && (last.has_arguments || record != 0)
                {
                    let args = if last.has_arguments {
                        ArenaSlice::from_list_link(&last.arguments)
                    } else {
                        Self::specialization_record_arguments(this, record)
                    };
                    binding = Self::parameter_base_lookup(
                        this,
                        named,
                        args,
                        identifier,
                        prefix_only,
                        depth.wrapping_add(1),
                    )?;
                }
                if binding.category == NameCategory::None && !specialization {
                    binding = Self::fixed_base_lookup(
                        this,
                        named,
                        identifier,
                        prefix_only,
                        depth.wrapping_add(1),
                    )?;
                }
                if binding.category != NameCategory::None {
                    return Ok(binding);
                }
                i = i.wrapping_add(1);
            }
        }
        Ok(NameBinding::new())
    }

    pub(super) fn specialization_record<'s>(
        this: &Ps<'_, 's, 'a, E>,
        name: RefNode<'s, Name>,
    ) -> Result<u8, ParserFailure<E>> {
        let last = name.get().last_component();
        if last.has_arguments {
            let records = this.tables(|f| &f.5);
            if records.record_count() >= 0xff {
                return Ok(0);
            }
            records.push_record(ArenaSlice::from_list_link(&last.arguments))?;
            return Ok(records.record_count() as u8);
        }
        if name.qualified() || last.kind != NameComponentKind::Identifier {
            return Ok(0);
        }
        Ok(this
            .host()
            .state
            .scopes_
            .lookup_ident(last.identifier().must(), false, false)?
            .specialization_record())
    }

    #[inline(never)]
    pub(super) fn record_parameter_base(
        this: &Ps<'_, '_, 'a, E>,
        class_scope: ScopeRef<'a>,
        name: &Identifier,
        pack: bool,
    ) -> Result<(), ParserFailure<E>> {
        let Some(head) = Self::template_head(this) else {
            return Ok(());
        };
        for (i, parameter) in head.parameters.iter().enumerate() {
            let parameter = parameter.get().must();
            if !ptr::eq(parameter.name.ptr(), name)
                || (parameter.kind != TemplateParameterKind::Type
                    && parameter.kind != TemplateParameterKind::ConstrainedType)
            {
                continue;
            }
            if parameter.pack != pack {
                return Ok(());
            }
            let i = i as u32;
            let base = if pack {
                i | ParserState::<E>::kPackBase
            } else {
                i
            };
            let mut rows = this.host().state.parameter_bases_.borrow_mut();
            if class_scope.parameter_bases.get() == 0 {
                vector::push(&mut rows, Vec::new())?;
                class_scope.parameter_bases.set(rows.len() as u32);
            }
            let bases = &mut rows[class_scope.parameter_bases.get() as usize - 1];
            if !bases.contains(&base) {
                vector::push(bases, base)?;
            }
            return Ok(());
        }
        Ok(())
    }
}

impl<'a, E: ParserThrown> Parser<'a, E> {
    pub(super) fn template_list_failed_before(&self, key: &TemplateListKey) -> bool {
        // std::binary_search uses lower_bound then !(key < *first). Preserve
        // the source comparator (including duplicate keys), not byte equality.
        let values = &self.state.failed_template_lists_;
        let (mut first, mut len) = (0, values.len());
        while len > 0 {
            let half = len / 2;
            let middle = first + half;
            if values.at(middle).less(key) {
                first = middle + 1;
                len -= half + 1;
            } else {
                len = half;
            }
        }
        first != values.len() && !key.less(&values.at(first))
    }
    pub(super) fn member_template_arguments_plausible(
        &self,
        arguments: &[TemplateArgument],
    ) -> bool {
        for argument in arguments {
            let Some(expression) = argument.expression.get() else {
                continue;
            };
            if let Some(binary) = expression.downcast::<BinaryExpr>()
                && (binary.op == TokenKind::OP_LOR || binary.op == TokenKind::OP_LAND)
            {
                return false;
            }
        }
        true
    }
    pub(super) fn at_type_specifier_start(&self, ahead: u32) -> Result<bool, ParserFailure<E>> {
        let token = crate::compat::cpp_try!(self.state.tok(ahead));
        if token.is_identifier() {
            return Ok(true);
        }
        if token.kind != super::parse_token_stream_h::ParseTokenKind::Simple {
            return Ok(false);
        }
        Ok(matches!(
            token.simple,
            TokenKind::OP_COLON2
                | TokenKind::KW_CONST
                | TokenKind::KW_VOLATILE
                | TokenKind::KW_RESTRICT
                | TokenKind::KW_TYPENAME
                | TokenKind::KW_DECLTYPE
                | TokenKind::KW_TYPEOF
                | TokenKind::KW_TYPEOF_UNQUAL
                | TokenKind::KW_CLASS
                | TokenKind::KW_STRUCT
                | TokenKind::KW_UNION
                | TokenKind::KW_ENUM
                | TokenKind::KW_AUTO
                | TokenKind::KW_BOOL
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
                | TokenKind::KW_WCHAR_T
        ))
    }
}

impl<'a, E: ParserThrown> Parser<'a, E> {
    pub(super) fn template_argument_declarator_ahead(&self) -> Result<bool, ParserFailure<E>> {
        if crate::compat::cpp_try!(self.state.at(TokenKind::KW_CONST, 0))
            || crate::compat::cpp_try!(self.state.at(TokenKind::KW_VOLATILE, 0))
        {
            return Ok(true);
        }
        if !crate::compat::cpp_try!(self.ptr_operator_ahead(0)) {
            return Ok(false);
        }
        if crate::compat::cpp_try!(self.state.at_identifier(0))
            || crate::compat::cpp_try!(self.state.at(TokenKind::OP_COLON2, 0))
        {
            return Ok(true);
        }
        let next = crate::compat::cpp_try!(self.state.tok(1));
        if next.is_identifier() || next.is(TokenKind::OP_COLON2) {
            return Ok(crate::compat::cpp_try!(self.ptr_operator_ahead(1))
                || crate::compat::cpp_try!(self.state.at_attribute(1)));
        }
        if next.kind != ParseTokenKind::Simple {
            return Ok(false);
        }
        Ok(match next.simple {
            TokenKind::OP_STAR
            | TokenKind::OP_AMP
            | TokenKind::OP_LAND
            | TokenKind::KW_CONST
            | TokenKind::KW_VOLATILE
            | TokenKind::KW_ALIGNAS
            | TokenKind::OP_LPAREN
            | TokenKind::OP_LSQUARE
            | TokenKind::OP_COMMA
            | TokenKind::OP_GT
            | TokenKind::OP_DOTS => true,
            TokenKind::OP_XOR => self.state.hosted_,
            _ => false,
        })
    }
}
