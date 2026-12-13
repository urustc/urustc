//! Translation of dev/src/syntax/parser_declarators.cpp.
#![forbid(unsafe_code)]
use super::ast_h::*;
use super::generic_parameters_h::{
    GenericParametersFailure, HasInventedFunctionParameterSafe, InventedFunctionParametersSafe,
};
use super::gnu_builtins_h::GnuTrait;
use super::gnu_names_h::GnuNames;
use super::name_scopes_h::{NameBinding, NameCategory, ScopeKind, ScopeRef};
use super::parse_token_stream_h::{ParseError, ParseTokenFailure, ParseTokenKind, kStringLiteral};
use super::parser_constraints::ConstraintDeps;
use super::parser_h::{
    CAlignment, CParameterPrefix, DeclaratorMode, Linked, NameInfo, NameMode, Parser, PrefixState,
    SpecifierInfo, TypeIdContext,
};
use super::parser_names::names_type_hint;
use super::parser_regions_h::NestingGuard;
use super::parser_stage::{AttributeChain, FreshAttributes, Ps, Staged, StagedParser};
use super::parser_state_h::{ParserFailure, ParserState, ParserThrown};
use super::scratch_list_h::RecordFrame;
use super::source_language_h::CEdition;
use super::token_kind_h::IsAlternativeSpelling;
use super::token_kind_h::TokenKind;
use crate::compat::BadAlloc;
use crate::compat::node::Must as _;
use crate::compat::node::{DraftNode, DraftVal, LateRecord, Node, RefNode};
use crate::compat::stage::{LiftLateRecord, LiftRefNode, LiftVec, Speculated};
use crate::compat::vector;
use crate::compat::zeroed::Zeroed;
use std::ffi::CStr;
use std::mem::MaybeUninit;

/// C++ `IsNullability` (a static helper of parser_declarators.cpp): a Clang
/// nullability qualifier spelling (the identifier's spelling up to its null,
/// as the C++ compares C strings).
fn is_nullability(spelling: &CStr) -> bool {
    let spelling = spelling.to_bytes();
    spelling == b"_Nonnull"
        || spelling == b"_Nullable"
        || spelling == b"_Null_unspecified"
        || spelling == b"_Nullable_result"
}

/// C++ `FirstDerivation` (a static helper of parser_declarators.cpp): 1 when
/// the declarator's innermost derivation is a function suffix, 0 for any
/// other derivation, -1 when it has none.
fn first_derivation(declarator: &Declarator) -> i32 {
    if let Some(nested) = declarator.nested.get() {
        let nested = first_derivation(&nested);
        if nested != -1 {
            return nested;
        }
    }
    if let Some(first) = declarator.suffixes.get(0) {
        return if first.kind == DeclaratorSuffixKind::Function {
            1
        } else {
            0
        };
    }
    if !declarator.pointers.is_empty() {
        return 0;
    }
    -1
}

/// C++ `NamesDirectly`: the declarator names its entity with no pointer or
/// suffix between the name and the declarator (only parentheses).
pub(super) fn names_directly(declarator: &Declarator) -> bool {
    if declarator.name.get().is_some() {
        return true;
    }
    match declarator.nested.get() {
        Some(nested) => {
            nested.pointers.is_empty() && nested.suffixes.is_empty() && names_directly(&nested)
        }
        None => false,
    }
}

/// Parser::declarator_is_empty: a declarator with nothing in it (an abstract
/// declarator that the C++ does not link).
pub(super) fn declarator_is_empty(declarator: &Declarator) -> bool {
    declarator.pointers.is_empty()
        && declarator.pack.get() == PackPosition::None
        && declarator.name.get().is_none()
        && declarator.nested.get().is_none()
        && declarator.suffixes.is_empty()
}

/// Parser::declarator_name: the name of the declarator or of the innermost
/// nested declarator that has one.
pub(super) fn declarator_name<'s>(
    mut declarator: Option<RefNode<'s, Declarator>>,
) -> Option<RefNode<'s, Name>> {
    while let Some(part) = declarator {
        if let Some(name) = part.get().name.get() {
            return Some(name);
        }
        declarator = part.get().nested.get();
    }
    None
}

/// Parser::is_function_declarator.
#[allow(dead_code)] // for the staged callers (lanes D2, T)
pub(super) fn is_function_declarator(declarator: Option<RefNode<'_, Declarator>>) -> bool {
    match declarator {
        Some(part) => declarator_name(Some(part)).is_some() && first_derivation(&part) == 1,
        None => false,
    }
}

/// A C identifier-list clause with the late tokens of its parameters, in the
/// clause's order (kernel request E2-5): the clause whose parameters a
/// function definition's declaration list fills (C++
/// parse_c_parameter_declarations walks the declarator to it and stores each
/// parameter's `specifiers` and `declarator`), and for each parameter the
/// right to make those two stores. [`Staged::parse_declarator_c`] returns
/// the lists of a declarator; the caller selects the clause as the C++ walk
/// does and takes the list whose clause is that node.
pub(super) type CIdentifierList<'s> = (
    RefNode<'s, ParameterClause>,
    Vec<LateRecord<'s, ParameterDeclaration>>,
);

/// The lift marker of a [`CIdentifierList`], for a region that returns one.
#[allow(dead_code)] // lane D2's regions around parse_declarator_c
pub(super) type LiftCIdentifierList = (
    LiftRefNode<ParameterClause>,
    LiftVec<LiftLateRecord<ParameterDeclaration>>,
);

/// The grammar functions of other files that this file calls (the callback
/// parameters of the raw form), beyond those of the `ConstraintDeps` chain
/// (`CommitDeps` <- `NameDeps` <- `ConstraintDeps`), which this file
/// reaches as `G::f` (and the staged name and constraint functions as
/// `Self::f`).
pub(super) trait DeclaratorDeps<'a, E: ParserThrown>: ConstraintDeps<'a, E> {
    /// Parser::parse_initializer_clause (lane E1).
    fn parse_initializer_clause<'s>(
        this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
    /// Parser::collect_attribute_specifiers (lane S; the agreed signature: the
    /// accumulator, contract 5.2 and 6.6). C++ `collect_attributes` is
    /// `!this.st().at_attribute(0)? || G::collect_attribute_specifiers(..)?`.
    fn collect_attribute_specifiers<'s>(
        this: Ps<'_, 's, 'a, E>,
        list: &mut AttributeChain<'s>,
        standard: Option<&mut bool>,
        alignment: CAlignment,
    ) -> Result<bool, ParserFailure<E>>;
    /// Parser::collect_attribute_specifiers into a chain whose attributes
    /// are then picked from (`FreshAttributes`, which prepend_picked takes).
    fn collect_fresh_attribute_specifiers<'s>(
        this: Ps<'_, 's, 'a, E>,
        list: &mut FreshAttributes<'s>,
        standard: Option<&mut bool>,
        alignment: CAlignment,
    ) -> Result<bool, ParserFailure<E>>;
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
    /// Parser::leading_type_attributes (lane S).
    fn leading_type_attributes<'s>(
        this: Ps<'_, 's, 'a, E>,
        attributes: Option<RefNode<'s, Attribute>>,
        list: &mut RecordFrame<'_, 's, DeclSpecifier>,
    ) -> Result<(), BadAlloc>;
    /// Parser::parse_type_specifier_seq (lane S): the frame and the staged
    /// `SpecifierInfo`, as parse_decl_specifier_seq.
    fn parse_type_specifier_seq<'s>(
        this: Ps<'_, 's, 'a, E>,
        list: &mut RecordFrame<'_, 's, DeclSpecifier>,
        info: &mut SpecifierInfo<'a, Linked<'s>>,
        context: TypeIdContext,
    ) -> Result<bool, ParserFailure<E>>;
    /// Parser::continue_type_specifier_seq (lane S).
    fn continue_type_specifier_seq<'s>(
        this: Ps<'_, 's, 'a, E>,
        list: &mut RecordFrame<'_, 's, DeclSpecifier>,
        info: &mut SpecifierInfo<'a, Linked<'s>>,
        context: TypeIdContext,
    ) -> Result<bool, ParserFailure<E>>;
    /// Parser::add_default_c_int (lane S): C's implicit `int`. Lane S's
    /// staged form is `Staged::add_default_c_int` (no Deps bound); the
    /// parameter grammar calls it directly once the lanes merge, and this
    /// method and its shim go.
    fn add_default_c_int<'s>(
        list: &mut RecordFrame<'_, 's, DeclSpecifier>,
        info: &mut SpecifierInfo<'a, Linked<'s>>,
        location: u32,
    ) -> Result<(), BadAlloc>;
}

// Queries that call no grammar function of another file: callable as
// `Self::f` from every lane's `impl` block.
impl<'a, E: ParserThrown, G> Staged<'a, E, G> {
    /// generic_parameters' InventFunctionParameters for a staged caller
    /// (kernel request E2-6; C++ `InventFunctionParameters(arena_,
    /// *identifiers_, parameters, head, site)`): the handle's arena and the
    /// parser's identifier table; the failures map to the parser's as the
    /// raw caller maps them.
    #[allow(dead_code)] // lane E2's invent_lambda_parameters
    #[inline(always)]
    pub(super) fn invent_function_parameters<'s>(
        this: &Ps<'_, 's, 'a, E>,
        parameters: Option<RefNode<'s, ParameterClause>>,
        head: Option<RefNode<'s, TemplateParameterList>>,
        site: u32,
    ) -> Result<InventedFunctionParametersSafe<'s>, ParserFailure<E>> {
        generic_storage::invent_function_parameters_staged(this, parameters, head, site).map_err(
            |e| match e {
                GenericParametersFailure::Allocation(e) => ParserFailure::Allocation(e),
                GenericParametersFailure::String(e) => ParserFailure::String(e),
                GenericParametersFailure::Intern(e) => ParserFailure::Intern(e),
            },
        )
    }

    /// ParserState::typedef_record (parser_names.cpp), the staged twin: the
    /// specialization record of a type-id's naming specifier, or 0.
    pub(super) fn typedef_record<'s>(
        this: &Ps<'_, 's, 'a, E>,
        name: Option<RefNode<'s, Name>>,
        scope: Option<ScopeRef<'a>>,
        category: NameCategory,
        mentions: bool,
    ) -> Result<u8, ParserFailure<E>> {
        let Some(name) = name else {
            return Ok(0);
        };
        let Some(scope) = scope else {
            return Ok(0);
        };
        if scope.parameter_bases.get() == 0
            || (name.get().last_component().has_arguments
                && (category != NameCategory::TypeTemplate || mentions))
        {
            return Ok(0);
        }
        Self::specialization_record(this, name)
    }
}

impl<'a, E: ParserThrown, G: DeclaratorDeps<'a, E>> Staged<'a, E, G> {
    /// Parser::parse_throw_types: the type-ids of a dynamic exception
    /// specification, taken from a `type_ids_` frame. The C++ out-parameter
    /// is the result (agreed with lane E2): `None` where the C++ returns
    /// false (its out-parameter is not written then), the list where it
    /// returns true.
    #[inline(never)]
    pub(super) fn parse_throw_types<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<ArenaSlice<'s, OptRef<TypeId>>>, ParserFailure<E>> {
        if !this.st().expect(TokenKind::OP_LPAREN)? {
            return Ok(None);
        }
        this.cells().type_ids_.with_refs(|types| {
            if !this.st().at(TokenKind::OP_RPAREN, 0)? {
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
            }
            if !this.st().expect(TokenKind::OP_RPAREN)? {
                return Ok(None);
            }
            Ok(Some(types.take_opt_refs(&mut this.arena())?))
        })
    }

    /// Parser::parse_parameter_clause in the agreed form (contract 5.2,
    /// `ConstraintDeps`): a clause that is neither type-only nor after a C
    /// parameter prefix.
    #[inline(always)]
    pub(super) fn parse_parameter_clause<'s>(
        this: Ps<'_, 's, 'a, E>,
        declarator_scope: Option<ScopeRef<'a>>,
        requires_parameters: bool,
    ) -> Result<Option<RefNode<'s, ParameterClause>>, ParserFailure<E>> {
        Self::parse_parameter_clause_with(this, declarator_scope, requires_parameters, false, None)
    }

    /// Parser::parse_parameter_clause: `(`, the parameters into a `params_`
    /// frame, `)`, in a new function scope that `parameter_scope_` holds on
    /// success. After a C parameter prefix (`c_prefix`) the `(` and the
    /// prefix's attributes are already consumed.
    #[inline(always)]
    pub(super) fn parse_parameter_clause_with<'s>(
        this: Ps<'_, 's, 'a, E>,
        member_of: Option<ScopeRef<'a>>,
        definite: bool,
        type_only: bool,
        c_prefix: Option<&CParameterPrefix<Linked<'s>>>,
    ) -> Result<Option<RefNode<'s, ParameterClause>>, ParserFailure<E>> {
        Self::parse_parameter_clause_slots(this, member_of, definite, type_only, c_prefix, None)
    }

    /// [`Staged::parse_parameter_clause_with`], which also gives each
    /// identifier-list parameter's late token to `slots` (in the clause's
    /// order) when the caller collects them.
    #[inline(never)]
    fn parse_parameter_clause_slots<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        member_of: Option<ScopeRef<'a>>,
        mut definite: bool,
        type_only: bool,
        mut c_prefix: Option<&CParameterPrefix<Linked<'s>>>,
        mut slots: Option<&mut Vec<LateRecord<'s, ParameterDeclaration>>>,
    ) -> Result<Option<RefNode<'s, ParameterClause>>, ParserFailure<E>> {
        let _nesting = NestingGuard::new(this.cells())?;
        let mut clause = Self::draft::<ParameterClause>(&this)?;
        let location = match c_prefix {
            None => this.st().location()?,
            Some(prefix) => prefix.opening,
        };
        clause.set(|c| &c.location, location);
        if c_prefix.is_none() && !this.st().expect(TokenKind::OP_LPAREN)? {
            return Ok(None);
        }
        let outer = this.st().scopes().current();
        let scope = this.st().scopes().push_unnamed(ScopeKind::Function)?;
        scope.member_of.set(member_of);
        scope.uncertain_bases.set(
            scope.uncertain_bases.get()
                || member_of.is_some_and(|owner| owner.uncertain_bases.get()),
        );
        let saved_angle = this.st().angle_.get();
        let saved_template = this.st().pending_template_.get();
        this.st().angle_.set(false);
        this.st().pending_template_.set(false);
        let parameters =
            this.cells().params_.with_refs(
                |parameters| -> Result<
                    Option<ArenaSlice<'s, OptRef<ParameterDeclaration>>>,
                    ParserFailure<E>,
                > {
                    if this.st().c_source_
                        && c_prefix.is_none()
                        && let Some(identifier) = this.st().identifier_at(0)?
                        && (this.st().at(TokenKind::OP_COMMA, 1)?
                            || this.st().at(TokenKind::OP_RPAREN, 1)?)
                    {
                        let first_name =
                            this.st().scopes().lookup_ident(identifier, false, false)?;
                        clause.set(
                            |c| &c.c_identifier_list,
                            first_name.category != NameCategory::Type
                                && first_name.category != NameCategory::TypeTemplate,
                        );
                    }
                    let mut parsed = true;
                    while !this.st().at(TokenKind::OP_RPAREN, 0)? {
                        if this.st().at(TokenKind::OP_DOTS, 0)? {
                            if this.st().c_source_ && parameters.size() == 0 {
                                let token = this.st().tok(0)?;
                                this.require_c_extension_token(
                                    &token,
                                    CEdition::C23,
                                    c"a parameter list with only an ellipsis requires C23",
                                )?;
                            }
                            this.st().next();
                            clause.set(|c| &c.ellipsis, true);
                            break;
                        }
                        let mut late = None;
                        let parameter = if clause.c_identifier_list {
                            Self::parse_c_identifier_parameter(this.rb())?.map(
                                |(parameter, token)| {
                                    late = Some(token);
                                    parameter
                                },
                            )
                        } else {
                            Self::parse_parameter_declaration(
                                this.rb(),
                                definite,
                                type_only,
                                c_prefix,
                            )?
                        };
                        c_prefix = None;
                        let Some(parameter) = parameter else {
                            parsed = false;
                            break;
                        };
                        definite = true;
                        if parameter.default_argument.get().is_some() {
                            clause.set(|c| &c.has_defaults, true);
                        }
                        if this.st().c_source_
                            && parameter
                                .declarator
                                .get()
                                .is_some_and(|declarator| declarator.c_prototype_star)
                        {
                            clause.set(|c| &c.c_prototype_star, true);
                        }
                        parameters.push(Some(parameter))?;
                        if let (Some(slots), Some(late)) = (slots.as_deref_mut(), late) {
                            vector::push(slots, late)?;
                        }
                        if this.st().accept(TokenKind::OP_COMMA)? {
                            continue;
                        }
                        if this.st().accept(TokenKind::OP_DOTS)? {
                            clause.set(|c| &c.ellipsis, true);
                            clause.set(|c| &c.ellipsis_without_comma, true);
                        }
                        break;
                    }
                    this.st().angle_.set(saved_angle);
                    this.st().pending_template_.set(saved_template);
                    this.st().scopes().set_current(outer);
                    if !parsed || !this.st().expect(TokenKind::OP_RPAREN)? {
                        return Ok(None);
                    }
                    Ok(Some(parameters.take_opt_refs(&mut this.arena())?))
                },
            )?;
        let Some(parameters) = parameters else {
            return Ok(None);
        };
        clause.set_opt_ref_list(|c| &c.parameters, parameters);
        this.st().parameter_scope_.set(Some(scope));
        Ok(Some(clause.publish_ref()))
    }

    /// Parser::parse_c_identifier_parameter: one name of a C identifier
    /// list, declared in the parameter scope; with the parameter's late token
    /// (its `specifiers` and `declarator` are stored when a definition's
    /// declaration list is read).
    #[inline(never)]
    #[allow(clippy::type_complexity)]
    fn parse_c_identifier_parameter<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<
        Option<(
            RefNode<'s, ParameterDeclaration>,
            LateRecord<'s, ParameterDeclaration>,
        )>,
        ParserFailure<E>,
    > {
        // Finish the C-only lookahead before using any declarator callback.
        if !Parser::start_c_identifier_parameter(&this)? {
            return Ok(None);
        }
        let mut parameter = Self::draft::<ParameterDeclaration>(&this)?;
        let location = this.st().location()?;
        parameter.set(|p| &p.location, location);
        let declarator =
            Self::parse_declarator_with(this.rb(), DeclaratorMode::Parameter, false, None)?;
        parameter.set_ref_cell(|p| &p.declarator, declarator);
        let Some(name) = declarator_name(declarator) else {
            return Ok(None);
        };
        let current = this.st().scopes().current();
        // C++ `name->last()->identifier`: an identifier-list name is one
        // identifier (the lookahead above saw it).
        this.st().scopes().declare_ident(
            current,
            name.get().last_component().identifier().must(),
            NameBinding::with_category(NameCategory::Value, false, None, false, false),
        )?;
        Ok(Some(parameter.publish_late(|p| p)))
    }

    /// Parser::parse_parameter_declaration: attributes, the decl-specifiers
    /// (a `specs_` frame), a declarator tried as a parameter's in a region
    /// and else as an abstract one, and a default argument; the name is
    /// declared in the current (parameter) scope.
    pub(super) fn parse_parameter_declaration<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        definite: bool,
        type_only: bool,
        c_prefix: Option<&CParameterPrefix<Linked<'s>>>,
    ) -> Result<Option<RefNode<'s, ParameterDeclaration>>, ParserFailure<E>> {
        let mut parameter = Self::draft::<ParameterDeclaration>(&this)?;
        let location = match c_prefix {
            None => this.st().location()?,
            Some(prefix) => prefix.first_parameter,
        };
        parameter.set(|p| &p.location, location);
        let leading = match c_prefix {
            Some(prefix) => prefix.attributes,
            None => {
                let mut leading = AttributeChain::new();
                if this.st().at_attribute(0)?
                    && !G::collect_attribute_specifiers(
                        this.rb(),
                        &mut leading,
                        None,
                        CAlignment::Forbidden,
                    )?
                {
                    return Ok(None);
                }
                leading.head()
            }
        };
        let enclosing_mentions = this.st().parameter_mentions_.get();
        let mentions = this.st().pack_mentions_.get();
        this.st().parameter_mentions_.set(mentions);
        let specifiers = this.cells().specs_.with_records(
            |specifiers| -> Result<Option<ArenaSlice<'s, DeclSpecifier>>, ParserFailure<E>> {
                let mut info = SpecifierInfo::<'a, Linked<'s>>::ZEROED;
                G::leading_type_attributes(this.rb(), leading, specifiers)?;
                if !G::parse_decl_specifier_seq(
                    this.rb(),
                    specifiers,
                    &mut info,
                    definite,
                    type_only,
                    CAlignment::Forbidden,
                )? {
                    return Ok(None);
                }
                if specifiers.size() == 0 {
                    this.st().fail()?;
                    return Ok(None);
                }
                if this.c_before_c99_ && !info.has_type {
                    G::add_default_c_int(specifiers, &mut info, location)?;
                }
                Ok(Some(specifiers.take(&mut this.arena())?))
            },
        )?;
        let Some(specifiers) = specifiers else {
            return Ok(None);
        };
        parameter.set_list_cell(|p| &p.specifiers, specifiers);
        // The C++ region: the declarator as a parameter's, which reads the
        // parameter (its specifiers) for an invented template parameter.
        let declared = parameter.as_ref_node();
        let kept = Self::tentative::<LiftRefNode<Declarator>, ()>(this.rb(), |mut q, _| {
            match Self::parse_declarator_with(
                q.rb(),
                DeclaratorMode::Parameter,
                type_only,
                Some(declared),
            )? {
                Some(declarator) => Ok(Speculated::Kept(declarator)),
                None => Ok(Speculated::Rewound(())),
            }
        })?;
        let declarator = match kept.kept() {
            Some(declarator) => declarator,
            None => {
                if this.st().abandoning_lists_.get() {
                    return Ok(None);
                }
                match Self::parse_declarator_with(
                    this.rb(),
                    DeclaratorMode::Abstract,
                    type_only,
                    None,
                )? {
                    Some(declarator) => declarator,
                    None => return Ok(None),
                }
            }
        };
        // C++ `parameter->declarator`: linked unless the declarator is empty.
        let linked = (!declarator_is_empty(&declarator)).then_some(declarator);
        parameter.set_ref_cell(|p| &p.declarator, linked);
        if declarator.pack.get() != PackPosition::None {
            let mentions = this.st().parameter_mentions_.get();
            this.st().pack_mentions_.set(mentions);
        }
        this.st().parameter_mentions_.set(enclosing_mentions);
        if !this.st().skip_attributes()? {
            return Ok(None);
        }
        if this.st().accept(TokenKind::OP_ASS)? {
            if this.st().c_source_ {
                this.st().fail()?;
                return Ok(None);
            }
            let mut initializer = Self::draft::<Initializer>(&this)?;
            initializer.set(|i| &i.kind, InitializerKind::Assign);
            let location = this.st().location()?;
            initializer.set(|i| &i.location, location);
            let expression = G::parse_initializer_clause(this.rb())?;
            initializer.set_child(|i| &i.expression, expression);
            if expression.is_none() {
                return Ok(None);
            }
            parameter.set_ref(|p| &p.default_argument, Some(initializer.publish_ref()));
        }
        if let Some(name) = declarator_name(linked)
            && !name.qualified()
            && name.last_component().kind == NameComponentKind::Identifier
        {
            let current = this.st().scopes().current();
            this.st().scopes().declare_ident(
                current,
                name.get().last_component().identifier().must(),
                NameBinding::with_category(NameCategory::Value, false, None, false, false),
            )?;
        }
        Ok(Some(parameter.publish_ref()))
    }

    /// Parser::nested_declarator_ahead.
    pub(super) fn nested_declarator_ahead(
        this: &mut Ps<'_, '_, 'a, E>,
        mode: DeclaratorMode,
        ahead: u32,
    ) -> Result<bool, ParserFailure<E>> {
        if mode == DeclaratorMode::Named {
            return Ok(true);
        }
        if this.st().at(TokenKind::OP_STAR, ahead)?
            || this.st().at(TokenKind::OP_AMP, ahead)?
            || this.st().at(TokenKind::OP_LAND, ahead)?
            || this.member_pointer_ahead(ahead)?
            || (this.st().hosted_ && this.st().at(TokenKind::OP_XOR, ahead)?)
            || (this.st().at(TokenKind::OP_LSQUARE, ahead)?
                && !this.st().at(TokenKind::OP_LSQUARE, ahead.wrapping_add(1))?)
            || this.st().at(TokenKind::OP_LPAREN, ahead)?
        {
            return Ok(true);
        }
        if mode == DeclaratorMode::Abstract {
            return Ok(false);
        }
        if mode == DeclaratorMode::Parameter
            && this.st().at_identifier(ahead)?
            && this.st().at(TokenKind::OP_COLON2, ahead.wrapping_add(1))?
        {
            return Ok(false);
        }
        if let Some(identifier) = this.st().identifier_at(ahead)? {
            let binding = this.st().scopes().lookup_ident(identifier, false, false)?;
            if binding.category == NameCategory::None {
                if this.st().hosted_ && mode == DeclaratorMode::Parameter {
                    return Ok(true);
                }
                return Ok(!names_type_hint(this.st().lexical_hints_, identifier));
            }
            return Ok(binding.category != NameCategory::Type
                && binding.category != NameCategory::TypeTemplate);
        }
        Ok(false)
    }

    /// Parser::parse_ptr_operator: one ptr-operator into the `pointers_`
    /// frame. `declaration_attributes` is the C named declarator's chain:
    /// the GNU function attributes after a `*` move to its front.
    fn parse_ptr_operator<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        pointers: &mut RecordFrame<'_, 's, PtrOperator>,
        mut declaration_attributes: Option<&mut AttributeChain<'s>>,
    ) -> Result<bool, ParserFailure<E>> {
        if this.st().c_source_
            && (this.st().at(TokenKind::OP_AMP, 0)?
                || this.st().at(TokenKind::OP_LAND, 0)?
                || this.member_pointer_ahead(0)?)
        {
            return this.st().fail();
        }
        let mut pointer = DraftVal::<PtrOperator>::zeroed();
        if this.st().at(TokenKind::OP_STAR, 0)?
            || this.st().at(TokenKind::OP_AMP, 0)?
            || this.st().at(TokenKind::OP_LAND, 0)?
            || this.st().at(TokenKind::OP_XOR, 0)?
        {
            let kind = this.st().tok(0)?.simple;
            pointer.set(|p| &p.kind, kind);
            let alternative = this.st().spelled_alternative_at(0)?;
            pointer.set(|p| &p.alternative, alternative);
            this.st().next();
        } else {
            let mut info = MaybeUninit::uninit();
            pointer.set(|p| &p.kind, TokenKind::OP_COLON2);
            let class_name = Self::parse_name(this.rb(), NameMode::Type, &mut info)?;
            pointer.set_ref(|p| &p.class_name, class_name);
            if class_name.is_none()
                || !this.st().expect(TokenKind::OP_COLON2)?
                || !this.st().expect(TokenKind::OP_STAR)?
            {
                return Ok(false);
            }
        }
        let kind = pointer.kind;
        if kind == TokenKind::OP_STAR || kind == TokenKind::OP_COLON2 || kind == TokenKind::OP_XOR {
            let cvs = this.cells().cvs_.with_records(
                |cv| -> Result<Option<ArenaSlice<'s, TokenKind>>, ParserFailure<E>> {
                    let mut legacy_cv = 0u8;
                    loop {
                        if !Self::ptr_operator_attributes(
                            this.rb(),
                            declaration_attributes.as_deref_mut(),
                        )? {
                            return Ok(None);
                        }
                        if this.st().c_source_
                            && let Some(identifier) = this.st().identifier_at(0)?
                            && this.st().gnu_names_.kind(identifier) == GnuTrait::AddAtomic.0 + 1
                        {
                            let token = this.st().tok(0)?;
                            this.require_c_extension_token(
                                &token,
                                CEdition::C11,
                                c"the _Atomic qualifier is a C11 extension",
                            )?;
                            pointer.set(|p| &p.atomic, true);
                            this.st().next();
                            continue;
                        }
                        if let Some(identifier) = this.st().identifier_at(0)?
                            && identifier.length() >= 8
                            && identifier.spelling_bytes().starts_with(b"_N")
                            && is_nullability(identifier.spelling_cstr())
                        {
                            this.st().next();
                            continue;
                        }
                        let token = this.st().tok(0)?;
                        if token.kind != ParseTokenKind::Simple
                            || !matches!(
                                token.simple,
                                TokenKind::KW_CONST
                                    | TokenKind::KW_VOLATILE
                                    | TokenKind::KW_RESTRICT
                            )
                        {
                            break;
                        }
                        if this.c_before_c99_ {
                            let bit = if token.simple == TokenKind::KW_CONST {
                                1
                            } else if token.simple == TokenKind::KW_VOLATILE {
                                2
                            } else {
                                4
                            };
                            if legacy_cv & bit != 0 {
                                this.require_c_extension_token(
                                    &token,
                                    CEdition::C99,
                                    c"a repeated pointer qualifier requires C99",
                                )?;
                            }
                            legacy_cv |= bit;
                        }
                        cv.push(DraftVal::new(token.simple))?;
                        this.st().next();
                    }
                    Ok(Some(cv.take(&mut this.arena())?))
                },
            )?;
            let Some(cvs) = cvs else {
                return Ok(false);
            };
            pointer.set_list(|p| &p.cv, cvs);
        } else if !Self::ptr_operator_attributes(this.rb(), declaration_attributes)? {
            return Ok(false);
        }
        pointers.push(pointer)?;
        Ok(true)
    }

    /// parse_ptr_operator's `parse_attributes` lambda.
    #[inline(always)]
    fn ptr_operator_attributes<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        declaration_attributes: Option<&mut AttributeChain<'s>>,
    ) -> Result<bool, ParserFailure<E>> {
        let Some(declaration_attributes) = declaration_attributes else {
            return this.st().skip_attributes();
        };
        let mut attributes = FreshAttributes::new();
        if this.st().at_attribute(0)?
            && !G::collect_fresh_attribute_specifiers(
                this.rb(),
                &mut attributes,
                None,
                CAlignment::Forbidden,
            )?
        {
            return Ok(false);
        }
        declaration_attributes.prepend_picked(&this, attributes, |attribute| {
            matches!(
                attribute.kind,
                AttributeKind::AlwaysInline
                    | AttributeKind::NoInline
                    | AttributeKind::GnuInline
                    | AttributeKind::Weak
                    | AttributeKind::Section
            )
        });
        Ok(true)
    }

    /// Parser::parse_declarator in the agreed form (contract 5.2).
    #[inline(always)]
    pub(super) fn parse_declarator<'s>(
        this: Ps<'_, 's, 'a, E>,
        mode: DeclaratorMode,
    ) -> Result<Option<RefNode<'s, Declarator>>, ParserFailure<E>> {
        Self::parse_declarator_with(this, mode, false, None)
    }

    /// Parser::parse_declarator: a declarator record, filled by
    /// parse_declarator_into.
    #[inline(always)]
    pub(super) fn parse_declarator_with<'s>(
        this: Ps<'_, 's, 'a, E>,
        mode: DeclaratorMode,
        type_only: bool,
        parameter: Option<RefNode<'_, ParameterDeclaration>>,
    ) -> Result<Option<RefNode<'s, Declarator>>, ParserFailure<E>> {
        Self::parse_declarator_lists(this, mode, type_only, parameter, None)
    }

    /// [`Staged::parse_declarator`] for a declarator whose C identifier-list
    /// clauses a function definition's declaration list may fill (C++
    /// parse_init_declarator's declarator, which reaches
    /// parse_c_parameter_declarations): the declarator with the
    /// [`CIdentifierList`] of each identifier-list clause in it (its own
    /// suffixes and its nested declarators', in the order they were parsed).
    #[allow(dead_code)] // lane D2's parse_init_declarator
    #[inline(always)]
    #[allow(clippy::type_complexity)]
    pub(super) fn parse_declarator_c<'s>(
        this: Ps<'_, 's, 'a, E>,
        mode: DeclaratorMode,
    ) -> Result<Option<(RefNode<'s, Declarator>, Vec<CIdentifierList<'s>>)>, ParserFailure<E>> {
        let mut lists = Vec::new();
        let declarator = Self::parse_declarator_lists(this, mode, false, None, Some(&mut lists))?;
        Ok(declarator.map(|declarator| (declarator, lists)))
    }

    /// [`Staged::parse_declarator_with`], which also collects the
    /// identifier-list clauses' tokens into `lists` when the caller does.
    #[inline(never)]
    fn parse_declarator_lists<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        mode: DeclaratorMode,
        type_only: bool,
        parameter: Option<RefNode<'_, ParameterDeclaration>>,
        lists: Option<&mut Vec<CIdentifierList<'s>>>,
    ) -> Result<Option<RefNode<'s, Declarator>>, ParserFailure<E>> {
        let mut declarator = Self::draft::<Declarator>(&this)?;
        declarator.set(
            |d| &d.r#abstract,
            mode != DeclaratorMode::Named && mode != DeclaratorMode::Parameter,
        );
        let location = this.st().location()?;
        declarator.set(|d| &d.location, location);
        let mut attributes = AttributeChain::new();
        if !Self::parse_declarator_into(
            this.rb(),
            mode,
            &mut declarator,
            &mut attributes,
            type_only,
            parameter,
            lists,
        )? {
            return Ok(None);
        }
        declarator.set_ref_cell(|d| &d.attributes, attributes.head());
        Ok(Some(declarator.publish_ref()))
    }

    /// Parser::parse_declarator_into: fills `declarator` (its attributes
    /// accumulate in `attributes`; the caller stores the chain's head into
    /// the record before publishing it). `lists` collects the C
    /// identifier-list clauses' tokens of this declarator and its nested
    /// ones when the caller does ([`Staged::parse_declarator_c`]).
    #[allow(clippy::too_many_arguments)]
    fn parse_declarator_into<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        mode: DeclaratorMode,
        declarator: &mut DraftNode<'s, Declarator>,
        attributes: &mut AttributeChain<'s>,
        type_only: bool,
        parameter: Option<RefNode<'_, ParameterDeclaration>>,
        mut lists: Option<&mut Vec<CIdentifierList<'s>>>,
    ) -> Result<bool, ParserFailure<E>> {
        let _nesting = NestingGuard::new(this.cells())?;
        if this.st().c_source_
            && mode == DeclaratorMode::Named
            && let Some(identifier) = this.st().identifier_at(0)?
            && this.st().gnu_names_.kind(identifier) == GnuNames::kAttribute
            && this.st().at_attribute(0)?
            && !G::collect_attribute_specifiers(this.rb(), attributes, None, CAlignment::Forbidden)?
        {
            return Ok(false);
        }
        let pointers = this.cells().pointers_.with_records(
            |pointers| -> Result<Option<ArenaSlice<'s, PtrOperator>>, ParserFailure<E>> {
                while this.ptr_operator_ahead(0)? {
                    let declaration_attributes =
                        if this.st().c_source_ && mode == DeclaratorMode::Named {
                            Some(&mut *attributes)
                        } else {
                            None
                        };
                    if !Self::parse_ptr_operator(this.rb(), pointers, declaration_attributes)? {
                        return Ok(None);
                    }
                }
                Ok(Some(pointers.take(&mut this.arena())?))
            },
        )?;
        let Some(pointers) = pointers else {
            return Ok(false);
        };
        declarator.set_list(|d| &d.pointers, pointers);
        if mode == DeclaratorMode::Conversion {
            return Ok(true);
        }
        if mode == DeclaratorMode::New {
            return Self::parse_declarator_suffixes_lists(
                this, mode, declarator, attributes, false, None, type_only, None, lists,
            );
        }
        if this.st().at(TokenKind::OP_DOTS, 0)?
            && (mode != DeclaratorMode::Parameter
                || !this.st().at(TokenKind::OP_RPAREN, 1)?
                || this.st().pack_mentions_.get() > this.st().parameter_mentions_.get()
                || (this.st().cxx14_ && parameter.is_some_and(HasInventedFunctionParameterSafe)))
        {
            declarator.pack.set(PackPosition::BeforeName);
            this.st().next();
        }
        let mut member_of = None;
        if this.st().at(TokenKind::OP_LPAREN, 0)? {
            // C++ `consumed`: the C parameter prefix, its attributes kept as
            // a whole chain (a nested declarator continues it).
            let mut consumed: Option<(CParameterPrefix<Linked<'s>>, AttributeChain<'s>)> = None;
            if this.st().c_source_ {
                let first = this.st().tok(1)?;
                if let Some(identifier) = this.st().identifier_at(1)?
                    && this.st().gnu_names_.kind(identifier) == GnuNames::kAttribute
                {
                    let opening = this.st().location()?;
                    this.st().next();
                    let mut prefix_attributes = AttributeChain::new();
                    if this.st().at_attribute(0)?
                        && !G::collect_attribute_specifiers(
                            this.rb(),
                            &mut prefix_attributes,
                            None,
                            CAlignment::Forbidden,
                        )?
                    {
                        return Ok(false);
                    }
                    let prefix = CParameterPrefix {
                        opening,
                        first_parameter: first.location,
                        attributes: prefix_attributes.head(),
                    };
                    consumed = Some((prefix, prefix_attributes));
                }
            }
            let ahead = if consumed.is_none() { 1 } else { 0 };
            if Self::nested_declarator_ahead(&mut this, mode, ahead)? {
                if consumed.is_none() {
                    this.st().next();
                }
                let mut nested = Self::draft::<Declarator>(&this)?;
                nested.set(|d| &d.r#abstract, declarator.r#abstract);
                let location = this.st().location()?;
                nested.set(|d| &d.location, location);
                let mut has_type_prefix = false;
                let mut nested_attributes = AttributeChain::new();
                if let Some((_, prefix_attributes)) = consumed {
                    prefix_attributes.for_each(|attribute| {
                        if matches!(
                            attribute.kind,
                            AttributeKind::VectorSize
                                | AttributeKind::ExtVectorType
                                | AttributeKind::Mode
                        ) {
                            attribute.c_declarator_prefix.set(true);
                            has_type_prefix = true;
                        }
                    });
                    nested_attributes = prefix_attributes;
                }
                if !Self::parse_declarator_into(
                    this.rb(),
                    mode,
                    &mut nested,
                    &mut nested_attributes,
                    type_only,
                    parameter,
                    lists.as_deref_mut(),
                )? || !this.st().expect(TokenKind::OP_RPAREN)?
                {
                    return Ok(false);
                }
                nested.set_ref_cell(|d| &d.attributes, nested_attributes.head());
                let c_prototype_star = nested.c_prototype_star;
                let c_nested_type_attributes = has_type_prefix || nested.c_nested_type_attributes;
                declarator.set_ref(|d| &d.nested, Some(nested.publish_ref()));
                declarator.set(|d| &d.c_prototype_star, c_prototype_star);
                declarator.set(|d| &d.c_nested_type_attributes, c_nested_type_attributes);
                member_of = this.st().declarator_member_of_.get();
            } else if let Some((prefix, _)) = &consumed {
                declarator.set(|d| &d.r#abstract, true);
                let parsed = Self::parse_declarator_suffixes_lists(
                    this.rb(),
                    mode,
                    declarator,
                    attributes,
                    false,
                    None,
                    type_only,
                    Some(prefix),
                    lists,
                )?;
                this.st().declarator_member_of_.set(None);
                return Ok(parsed);
            } else if mode == DeclaratorMode::Parameter
                && (this.st().at(TokenKind::OP_RPAREN, 1)?
                    || this.st().at(TokenKind::OP_DOTS, 1)?)
            {
                declarator.set(|d| &d.r#abstract, true);
            }
        } else if mode != DeclaratorMode::Abstract
            && (this.st().at_identifier(0)?
                || this.st().at(TokenKind::OP_COLON2, 0)?
                || this.st().at(TokenKind::KW_OPERATOR, 0)?
                || this.st().at(TokenKind::OP_COMPL, 0)?)
        {
            let mut info = NameInfo::ZEROED;
            let name = Self::parse_name_into(this.rb(), NameMode::Declarator, &mut info)?;
            declarator.set_ref(|d| &d.name, name);
            let Some(name) = name else {
                return Ok(false);
            };
            if name.qualified()
                && info.prefix == PrefixState::Known
                && !(this.st().friend_declarator_.get()
                    && mode == DeclaratorMode::Named
                    && info
                        .prefix_scope
                        .is_some_and(|scope| scope.kind() == ScopeKind::Namespace))
            {
                member_of = info.prefix_scope;
            }
            if this.st().at_attribute(0)?
                && !G::collect_attribute_specifiers(
                    this.rb(),
                    attributes,
                    None,
                    CAlignment::Forbidden,
                )?
            {
                return Ok(false);
            }
        } else if mode == DeclaratorMode::Named {
            return this.st().fail();
        }
        let named = names_directly(declarator);
        let parsed = Self::parse_declarator_suffixes_lists(
            this.rb(),
            mode,
            declarator,
            attributes,
            named,
            member_of,
            type_only,
            None,
            lists,
        )?;
        this.st().declarator_member_of_.set(member_of);
        Ok(parsed)
    }

    /// Parser::parse_declarator_suffixes: the array and function suffixes
    /// (a `suffixes_` frame) and a named declarator's asm label, into
    /// `declarator` and its attribute chain `attributes`.
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    pub(super) fn parse_declarator_suffixes<'s>(
        this: Ps<'_, 's, 'a, E>,
        mode: DeclaratorMode,
        declarator: &mut DraftNode<'s, Declarator>,
        attributes: &mut AttributeChain<'s>,
        named: bool,
        member_of: Option<ScopeRef<'a>>,
        type_only: bool,
        c_prefix: Option<&CParameterPrefix<Linked<'s>>>,
    ) -> Result<bool, ParserFailure<E>> {
        Self::parse_declarator_suffixes_lists(
            this, mode, declarator, attributes, named, member_of, type_only, c_prefix, None,
        )
    }

    /// [`Staged::parse_declarator_suffixes`], which also gives each kept C
    /// identifier-list clause with its parameters' tokens to `lists` when the
    /// caller collects them.
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn parse_declarator_suffixes_lists<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        mode: DeclaratorMode,
        declarator: &mut DraftNode<'s, Declarator>,
        attributes: &mut AttributeChain<'s>,
        named: bool,
        member_of: Option<ScopeRef<'a>>,
        type_only: bool,
        mut c_prefix: Option<&CParameterPrefix<Linked<'s>>>,
        mut lists: Option<&mut Vec<CIdentifierList<'s>>>,
    ) -> Result<bool, ParserFailure<E>> {
        let suffixes = this.cells().suffixes_.with_records(
            |suffixes| -> Result<Option<ArenaSlice<'s, DeclaratorSuffix>>, ParserFailure<E>> {
                let mut bound_scope: Option<ScopeRef<'a>> = None;
                loop {
                    if c_prefix.is_none()
                        && this.st().at(TokenKind::OP_LSQUARE, 0)?
                        && !this.st().at(TokenKind::OP_LSQUARE, 1)?
                    {
                        let mut suffix = DraftVal::<DeclaratorSuffix>::zeroed();
                        suffix.set(|s| &s.kind, DeclaratorSuffixKind::Array);
                        if this.c_before_c99_ {
                            let token = this.st().tok(0)?;
                            let quiet = this.quiet_c_extensions(&token);
                            suffix.set(|s| &s.quiet_c_extensions, quiet);
                        }
                        this.st().next();
                        if this.st().c_source_ && mode == DeclaratorMode::Parameter && suffixes.size() == 0 {
                            Self::array_parameter_modifiers(&mut this, &mut suffix)?;
                        }
                        if suffix.array_static && this.st().at(TokenKind::OP_RSQUARE, 0)? {
                            this.st().fail()?;
                            return Ok(None);
                        }
                        if this.st().c_source_
                            && this.st().at(TokenKind::OP_STAR, 0)?
                            && this.st().at(TokenKind::OP_RSQUARE, 1)?
                        {
                            let token = this.st().tok(0)?;
                            if this.c_before_c99_ {
                                this.require_c_extension_token(
                                    &token,
                                    CEdition::C99,
                                    c"[*] in an array declarator requires C99",
                                )?;
                            }
                            if !matches!(mode, DeclaratorMode::Parameter | DeclaratorMode::Abstract)
                                || suffix.array_static
                            {
                                return Err(ParseTokenFailure::Parse(ParseError::new(
                                    token.location,
                                    c"[*] requires a C prototype declarator without a static minimum bound",
                                )?)
                                .into());
                            }
                            suffix.set(|s| &s.array_star, true);
                            declarator.set(|d| &d.c_prototype_star, true);
                            this.st().next();
                        } else if !this.st().at(TokenKind::OP_RSQUARE, 0)? {
                            let saved_angle = this.st().angle_.get();
                            this.st().angle_.set(false);
                            let mut outer = None;
                            if let Some(member_of) = member_of {
                                let scope = match bound_scope {
                                    Some(scope) => scope,
                                    None => {
                                        let scope = Self::member_lookup_scope(&mut this, member_of)?;
                                        bound_scope = Some(scope);
                                        scope
                                    }
                                };
                                outer = Some(this.st().scopes().enter(scope));
                            }
                            let bound = if this.st().c_source_ {
                                G::parse_assignment_expression(this.rb())?
                            } else {
                                G::parse_expression(this.rb())?
                            };
                            suffix.set_child(|s| &s.bound, bound);
                            if let Some(outer) = outer {
                                this.st().scopes().set_current(outer);
                            }
                            this.st().angle_.set(saved_angle);
                            if bound.is_none() {
                                return Ok(None);
                            }
                        }
                        // The attributes appended after `]` appertain to the type.
                        let added = attributes.mark();
                        if !this.st().expect(TokenKind::OP_RSQUARE)?
                            || (this.st().at_attribute(0)?
                                && !G::collect_attribute_specifiers(
                                    this.rb(),
                                    attributes,
                                    None,
                                    CAlignment::Forbidden,
                                )?)
                        {
                            return Ok(None);
                        }
                        attributes.for_each_since(&added, |attribute| attribute.on_type.set(true));
                        suffixes.push(suffix)?;
                        continue;
                    }
                    if c_prefix.is_none()
                        && (!this.st().at(TokenKind::OP_LPAREN, 0)?
                            || mode == DeclaratorMode::New
                            || mode == DeclaratorMode::Conversion)
                    {
                        break;
                    }
                    let mut suffix = DraftVal::<DeclaratorSuffix>::zeroed();
                    suffix.set(|s| &s.kind, DeclaratorSuffixKind::Function);
                    {
                        let class_member = mode == DeclaratorMode::Named
                            && this.st().declaration_scope().kind() == ScopeKind::Class;
                        let definite = (mode != DeclaratorMode::Named && !this.st().angle_.get())
                            || this.st().special_member_clause_.get()
                            || class_member
                            || declarator
                                .name
                                .get()
                                .is_some_and(|name| name.last_component().kind != NameComponentKind::Identifier);
                        let parameter_type_only = type_only
                            || class_member
                            || declarator.name.get().is_some_and(|name| name.qualified());
                        let clause_member_of = if suffixes.size() == 0 { member_of } else { None };
                        // The prefix enters the region as its scalars and its
                        // attributes (carried), and is rebuilt at the region's
                        // brand.
                        let prefix_scalars = c_prefix.map(|prefix| (prefix.opening, prefix.first_parameter));
                        let prefix_attributes = c_prefix.and_then(|prefix| prefix.attributes);
                        // The clause's identifier-list tokens leave the
                        // region with it when the caller collects them.
                        let collect = lists.is_some();
                        let clause = Self::tentative_with::<
                            Option<LiftRefNode<Attribute>>,
                            (
                                LiftRefNode<ParameterClause>,
                                Option<LiftVec<LiftLateRecord<ParameterDeclaration>>>,
                            ),
                            bool,
                        >(this.rb(), prefix_attributes, |mut q, carried, _| {
                            let prefix = prefix_scalars.map(|(opening, first_parameter)| CParameterPrefix {
                                opening,
                                first_parameter,
                                attributes: carried,
                            });
                            let mut slots = if collect { Some(Vec::new()) } else { None };
                            match Self::parse_parameter_clause_slots(
                                q.rb(),
                                clause_member_of,
                                definite,
                                parameter_type_only,
                                prefix.as_ref(),
                                slots.as_mut(),
                            )? {
                                Some(clause) => Ok(Speculated::Kept((clause, slots))),
                                // C++ reads abandoning_lists_ before the
                                // region's restore.
                                None => Ok(Speculated::Rewound(q.st().abandoning_lists_.get())),
                            }
                        })?;
                        let parameters = match clause {
                            Speculated::Kept((clause, slots)) => {
                                if clause.c_identifier_list
                                    && let (Some(lists), Some(slots)) = (lists.as_deref_mut(), slots)
                                {
                                    vector::push(lists, (clause, slots))?;
                                }
                                clause
                            }
                            Speculated::Rewound(abandoning) => {
                                if abandoning || c_prefix.is_some() {
                                    return Ok(None);
                                }
                                break;
                            }
                        };
                        suffix.set_ref(|s| &s.parameters, Some(parameters));
                        c_prefix = None;
                    }
                    if named && suffixes.size() == 0 {
                        let scope = this.st().parameter_scope_.get();
                        this.st().function_scope_.set(scope);
                    }
                    let qualifiers = this.cells().qualifiers_.with_records(
                        |qualifiers| -> Result<Option<ArenaSlice<'s, FunctionQualifier>>, ParserFailure<E>> {
                            let scope = this.st().parameter_scope_.get().must();
                            let outer = this.st().scopes().enter(scope);
                            let declaration_attributes =
                                if mode == DeclaratorMode::Named { Some(&mut *attributes) } else { None };
                            let qualified =
                                Self::parse_function_qualifiers(this.rb(), qualifiers, declaration_attributes)?;
                            this.st().scopes().set_current(outer);
                            if !qualified {
                                return Ok(None);
                            }
                            Ok(Some(qualifiers.take(&mut this.arena())?))
                        },
                    )?;
                    let Some(qualifiers) = qualifiers else {
                        return Ok(None);
                    };
                    suffix.set_list(|s| &s.qualifiers, qualifiers);
                    suffixes.push(suffix)?;
                }
                Ok(Some(suffixes.take(&mut this.arena())?))
            },
        )?;
        let Some(suffixes) = suffixes else {
            return Ok(false);
        };
        declarator.set_list(|d| &d.suffixes, suffixes);
        if mode == DeclaratorMode::Named && this.st().at(TokenKind::KW_ASM, 0)? {
            let start = this.st().location()?;
            this.st().next();
            if !this.st().expect(TokenKind::OP_LPAREN)? {
                return Ok(false);
            }
            let token = this.st().tok(0)?;
            if !token.is_literal() || (token.flags & kStringLiteral) == 0 {
                return this.st().fail();
            }
            let mut label = Self::draft::<Attribute>(&this)?;
            label.update_tagged_head(|a| &a.head, |h| h.kind = AttributeKind::AsmLabel);
            label.set(|a| &a.location, start);
            let expression = G::parse_primary_expression(this.rb())?;
            label.set_child(|a| &a.expression, expression);
            attributes.append(label);
            if !this.st().expect(TokenKind::OP_RPAREN)?
                || (this.st().at_attribute(0)?
                    && !G::collect_attribute_specifiers(
                        this.rb(),
                        attributes,
                        None,
                        CAlignment::Forbidden,
                    )?)
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn array_parameter_modifiers<'s>(
        this: &mut Ps<'_, 's, 'a, E>,
        suffix: &mut DraftVal<'s, DeclaratorSuffix>,
    ) -> Result<(), ParserFailure<E>> {
        let modifier = this.st().tok(0)?;
        let array_static = this.st().accept(TokenKind::KW_STATIC)?;
        suffix.set(|s| &s.array_static, array_static);
        loop {
            let bit = if this.st().at(TokenKind::KW_CONST, 0)? {
                DeclaratorSuffix::kArrayConst
            } else if this.st().at(TokenKind::KW_VOLATILE, 0)? {
                DeclaratorSuffix::kArrayVolatile
            } else if this.st().at(TokenKind::KW_RESTRICT, 0)? {
                DeclaratorSuffix::kArrayRestrict
            } else {
                let token = this.st().tok(0)?;
                // C++ `token.is_identifier() && gnu_names_.kind(token.identifier)`.
                match this.st().identifier_at(0)? {
                    Some(identifier)
                        if this.st().gnu_names_.kind(identifier) == GnuTrait::AddAtomic.0 + 1 => {}
                    _ => break,
                }
                this.require_c_extension_token(
                    &token,
                    CEdition::C11,
                    c"the _Atomic qualifier is a C11 extension",
                )?;
                DeclaratorSuffix::kArrayAtomic
            };
            let cv = suffix.array_cv | bit;
            suffix.set(|s| &s.array_cv, cv);
            this.st().next();
        }
        if !suffix.array_static {
            let array_static = this.st().accept(TokenKind::KW_STATIC)?;
            suffix.set(|s| &s.array_static, array_static);
        }
        if this.c_before_c99_ && (suffix.array_static || suffix.array_cv != 0) {
            this.require_c_extension_token(
                &modifier,
                CEdition::C99,
                c"array parameter declarator modifiers require C99",
            )?;
        }

        Ok(())
    }

    /// Parser::parse_function_qualifiers: the qualifiers after a parameter
    /// clause into the `qualifiers_` frame; a named declarator's attributes
    /// among them go to its chain (`attributes`), the standard ones
    /// appertaining to the type.
    pub(super) fn parse_function_qualifiers<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        qualifiers: &mut RecordFrame<'_, 's, FunctionQualifier>,
        mut attributes: Option<&mut AttributeChain<'s>>,
    ) -> Result<bool, ParserFailure<E>> {
        let mut ref_qualified = false;
        loop {
            if let Some(attributes) = attributes.as_deref_mut() {
                let added = attributes.mark();
                if this.st().at_attribute(0)?
                    && !G::collect_attribute_specifiers(
                        this.rb(),
                        attributes,
                        None,
                        CAlignment::Forbidden,
                    )?
                {
                    return Ok(false);
                }
                attributes.for_each_since(&added, |attribute| {
                    attribute
                        .on_type
                        .set(attribute.on_type.get() || attribute.standard);
                });
            } else if !this.st().skip_attributes()? {
                return Ok(false);
            }
            let mut qualifier = DraftVal::<FunctionQualifier>::zeroed();
            let location = this.st().location()?;
            qualifier.set(|q| &q.location, location);
            if this.st().at(TokenKind::KW_CONST, 0)? || this.st().at(TokenKind::KW_VOLATILE, 0)? {
                qualifier.set(|q| &q.kind, FunctionQualifierKind::Cv);
                let token = this.st().tok(0)?.simple;
                qualifier.set(|q| &q.token, token);
                this.st().next();
            } else if this.st().at(TokenKind::OP_AMP, 0)? || this.st().at(TokenKind::OP_LAND, 0)? {
                if ref_qualified {
                    return this.st().fail();
                }
                ref_qualified = true;
                qualifier.set(|q| &q.kind, FunctionQualifierKind::Ref);
                let token = this.st().tok(0)?.simple;
                qualifier.set(|q| &q.token, token);
                this.st().next();
            } else if this.st().accept(TokenKind::KW_NOEXCEPT)? {
                qualifier.set(|q| &q.kind, FunctionQualifierKind::Noexcept);
                if this.st().at(TokenKind::OP_LPAREN, 0)? {
                    this.st().next();
                    qualifier.set(|q| &q.has_operand, true);
                    let saved_angle = this.st().angle_.get();
                    this.st().angle_.set(false);
                    let operand = G::parse_expression(this.rb())?;
                    qualifier.set_child(|q| &q.noexcept_operand, operand);
                    this.st().angle_.set(saved_angle);
                    if operand.is_none() || !this.st().expect(TokenKind::OP_RPAREN)? {
                        return Ok(false);
                    }
                }
            } else if this.st().accept(TokenKind::KW_THROW)? {
                qualifier.set(|q| &q.kind, FunctionQualifierKind::Throw);
                let Some(types) = Self::parse_throw_types(this.rb())? else {
                    return Ok(false);
                };
                qualifier.set_opt_ref_list(|q| &q.throw_types, types);
            } else if this.st().accept(TokenKind::OP_ARROW)? {
                qualifier.set(|q| &q.kind, FunctionQualifierKind::TrailingReturn);
                let trailing = Self::parse_type_id_specified(
                    this.rb(),
                    DeclaratorMode::Abstract,
                    true,
                    None,
                    TypeIdContext::TrailingReturn,
                )?;
                qualifier.set_ref(|q| &q.trailing, trailing);
                if trailing.is_none() {
                    return Ok(false);
                }
            } else if this.st().cxx20_ && this.st().accept(TokenKind::KW_REQUIRES)? {
                qualifier.set(|q| &q.kind, FunctionQualifierKind::Requires);
                let operand = Self::parse_constraint_expression(this.rb(), false)?;
                qualifier.set_child(|q| &q.noexcept_operand, operand);
                if operand.is_none() {
                    return Ok(false);
                }
                qualifiers.push(qualifier)?;
                return Ok(true);
            } else if {
                let final_ident = this.st().final_ident();
                this.st().at_identifier_named(final_ident)?
            } || {
                let override_ident = this.st().override_ident();
                this.st().at_identifier_named(override_ident)?
            } {
                qualifier.set(|q| &q.kind, FunctionQualifierKind::Virt);
                let virt = this.st().identifier_at(0)?;
                qualifier.set_ident(|q| &q.virt, virt);
                this.st().next();
            } else {
                return Ok(true);
            }
            qualifiers.push(qualifier)?;
        }
    }

    /// Parser::parse_type_id in the chain's form (contract 5.2).
    #[inline(always)]
    pub(super) fn parse_type_id<'s>(
        this: Ps<'_, 's, 'a, E>,
        mode: DeclaratorMode,
        definite: bool,
        context: TypeIdContext,
    ) -> Result<Option<RefNode<'s, TypeId>>, ParserFailure<E>> {
        Self::parse_type_id_specified(this, mode, definite, None, context)
    }

    /// Parser::parse_type_id with its `specified` record (the agreed form):
    /// type-specifiers into a `specs_` frame, then finish_type_id.
    #[inline(never)]
    pub(super) fn parse_type_id_specified<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        mode: DeclaratorMode,
        definite: bool,
        specified: Option<&mut SpecifierInfo<'a, Linked<'s>>>,
        context: TypeIdContext,
    ) -> Result<Option<RefNode<'s, TypeId>>, ParserFailure<E>> {
        let mut r#type = Self::draft::<TypeId>(&this)?;
        let location = this.st().location()?;
        r#type.set(|t| &t.location, location);
        let mut info = SpecifierInfo::<'a, Linked<'s>>::ZEROED;
        let specifiers = this.cells().specs_.with_records(
            |specifiers| -> Result<Option<ArenaSlice<'s, DeclSpecifier>>, ParserFailure<E>> {
                let saved_definite = this.st().definite_type_.get();
                let cxx20 = this.st().cxx20_;
                this.st().definite_type_.set(if definite {
                    ParserState::<E>::kDefiniteType
                        | if cxx20 {
                            ParserState::<E>::kTypeOnly
                        } else {
                            0
                        }
                } else {
                    0
                });
                let parsed =
                    G::parse_type_specifier_seq(this.rb(), specifiers, &mut info, context)?;
                this.st().definite_type_.set(saved_definite);
                if !parsed {
                    return Ok(None);
                }
                Ok(Some(specifiers.take(&mut this.arena())?))
            },
        )?;
        let Some(specifiers) = specifiers else {
            return Ok(None);
        };
        r#type.set_list_cell(|t| &t.specifiers, specifiers);
        if let Some(specified) = specified {
            *specified = info;
        }
        let type_only = definite && this.st().cxx20_;
        Self::finish_type_id(this, r#type, &info, mode, type_only)
    }

    /// Parser::parse_type_id_from_name: a type-id whose leading type name
    /// the caller parsed (a decltype or a named type specifier), continued
    /// by continue_type_specifier_seq, then finish_type_id.
    #[inline(never)]
    pub(super) fn parse_type_id_from_name<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        name: RefNode<'s, Name>,
        name_info: &NameInfo<'a>,
        start: u32,
    ) -> Result<Option<RefNode<'s, TypeId>>, ParserFailure<E>> {
        let mut r#type = Self::draft::<TypeId>(&this)?;
        r#type.set(|t| &t.location, start);
        let mut info = SpecifierInfo::<'a, Linked<'s>>::ZEROED;
        let specifiers = this.cells().specs_.with_records(
            |specifiers| -> Result<Option<ArenaSlice<'s, DeclSpecifier>>, ParserFailure<E>> {
                let mut specifier = DraftVal::<DeclSpecifier>::zeroed();
                if !name.global
                    && name.components.len() == 1
                    && name.last_component().kind == NameComponentKind::Decltype
                {
                    specifier.update_tagged_head(
                        |s| &s.head,
                        |h| {
                            h.location = start;
                            h.kind = DeclSpecKind::Decltype;
                        },
                    );
                    specifier
                        .set_tagged_n2(|s| &s.head, name.get().last_component().decltype_operand());
                } else {
                    specifier.update_tagged_head(
                        |s| &s.head,
                        |h| {
                            h.location = start;
                            h.kind = DeclSpecKind::Name;
                        },
                    );
                    specifier.set_tagged_r1(|s| &s.head, Some(name));
                    info.type_scope = name_info.scope;
                    info.type_template_member = name_info.template_member;
                }
                specifiers.push(specifier)?;
                info.has_type = true;
                let saved_definite = this.st().definite_type_.get();
                this.st().definite_type_.set(0);
                let parsed = G::continue_type_specifier_seq(
                    this.rb(),
                    specifiers,
                    &mut info,
                    TypeIdContext::General,
                )?;
                this.st().definite_type_.set(saved_definite);
                if !parsed {
                    return Ok(None);
                }
                Ok(Some(specifiers.take(&mut this.arena())?))
            },
        )?;
        let Some(specifiers) = specifiers else {
            return Ok(None);
        };
        r#type.set_list_cell(|t| &t.specifiers, specifiers);
        Self::finish_type_id(this, r#type, &info, DeclaratorMode::Abstract, false)
    }

    /// Parser::finish_type_id: the abstract declarator, then the type-id's
    /// scope and specialization record cells.
    fn finish_type_id<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        mut r#type: DraftNode<'s, TypeId>,
        info: &SpecifierInfo<'a, Linked<'s>>,
        mode: DeclaratorMode,
        type_only: bool,
    ) -> Result<Option<RefNode<'s, TypeId>>, ParserFailure<E>> {
        let mut declarator = Self::draft::<Declarator>(&this)?;
        declarator.set(|d| &d.r#abstract, true);
        let location = this.st().location()?;
        declarator.set(|d| &d.location, location);
        let mut attributes = AttributeChain::new();
        if !Self::parse_declarator_into(
            this.rb(),
            mode,
            &mut declarator,
            &mut attributes,
            type_only,
            None,
            None,
        )? {
            return Ok(None);
        }
        declarator.set_ref_cell(|d| &d.attributes, attributes.head());
        let linked = if declarator_is_empty(&declarator) {
            None
        } else {
            Some(declarator.publish_ref())
        };
        r#type.set_ref(|t| &t.declarator, linked);
        this.st().type_id_scope_.set(if linked.is_none() {
            info.type_scope
        } else {
            None
        });
        let record = if linked.is_none()
            && info
                .type_scope
                .is_some_and(|scope| scope.parameter_bases.get() != 0)
        {
            Self::typedef_record(
                &this,
                info.type_name,
                info.type_name_info.scope,
                info.type_name_info.category,
                info.type_mentions,
            )?
        } else {
            0
        };
        this.st().type_id_record_.set(record);
        Ok(Some(r#type.publish_ref()))
    }
}

pub(super) mod generic_storage {
    #![forbid(unsafe_code)]
    use super::super::ast_names_h::{Name, NameComponent, NameComponentKind};
    use super::super::ast_types_h::{
        DeclSpecKind, DeclSpecifier, Declarator, DeclaratorSuffix, ParameterClause,
        ParameterDeclaration, TemplateParameter, TemplateParameterKind, TemplateParameterList,
    };
    use super::super::generic_parameters_cpp::{
        has_invented_function_parameter, has_invented_function_parameters,
        invent_function_parameters_safe, own_function_suffix, with_function_parameters,
    };
    use super::super::generic_parameters_h::{
        GenericParametersFailure, InventedFunctionParametersSafe,
    };
    use super::super::identifier_table_h::{Identifier, IdentifierInterner};
    use super::super::parser_stage::Ps;
    use super::super::parser_state_h::ParserThrown;
    use super::super::token_kind_h::TokenKind;
    use crate::compat::BadAlloc;
    use crate::compat::CppDefault;
    use crate::compat::arena_h::MonotonicArena;
    use crate::compat::node::{DraftVal, OptRef, RefNode};
    use crate::compat::stage::{StageArena, StageArray};
    use std::mem::MaybeUninit;

    pub(in super::super) struct SignatureStorage<'h, 'g>(StageArena<'h, 'g>);

    pub(in super::super) struct ParameterRow<'g>(StageArray<'g, OptRef<ParameterDeclaration>>);

    pub(in super::super) struct SuffixRow<'g>(StageArray<'g, DeclaratorSuffix>);

    #[repr(transparent)]
    #[derive(Clone, Copy)]
    pub(in super::super) struct TemplateIdentity<'g>(RefNode<'g, TemplateParameter>);

    impl CppDefault for TemplateIdentity<'_> {
        fn cpp_default() -> MaybeUninit<Self> {
            MaybeUninit::uninit()
        }
    }

    impl<'g> ParameterRow<'g> {
        pub(in super::super) fn replace(
            &mut self,
            index: usize,
            parameter: RefNode<'g, ParameterDeclaration>,
        ) {
            self.0.at(index).set_ref(|slot| slot, Some(parameter));
        }
    }

    impl<'g> SignatureStorage<'_, 'g> {
        pub(in super::super) fn copy_parameter_row(
            &mut self,
            parameters: RefNode<'g, ParameterClause>,
        ) -> Result<ParameterRow<'g>, BadAlloc> {
            let input = parameters.get().parameters.as_slice();
            let mut row = self
                .0
                .reserve_array::<OptRef<ParameterDeclaration>>(input.len())?;
            for (i, source) in input.iter().enumerate() {
                row.at(i).set_ref(|slot| slot, source.get());
            }
            Ok(ParameterRow(row))
        }

        pub(in super::super) fn store_type(
            &mut self,
            kind: TemplateParameterKind,
            pack: bool,
            location: u32,
            name: &'g Identifier,
            constraint: Option<&'g DeclSpecifier>,
        ) -> Result<TemplateIdentity<'g>, BadAlloc> {
            let mut parameter = DraftVal::<TemplateParameter>::zeroed();
            parameter.set(|p| &p.kind, kind);
            parameter.set(|p| &p.key, TokenKind::KW_TYPENAME);
            parameter.set(|p| &p.pack, pack);
            parameter.set(|p| &p.location, location);
            if let Some(constraint) = constraint {
                assert!(constraint.kind == DeclSpecKind::ConstrainedAuto);
                let mut specifier = self.0.alloc_draft(DraftVal::copy_of(constraint))?;
                specifier.update_tagged_head(|s| &s.head, |h| h.kind = DeclSpecKind::Name);
                parameter.set_list(|p| &p.specifiers, specifier.into_single_slice());
            }
            parameter.set_ident(|p| &p.name, Some(name));
            Ok(TemplateIdentity(
                self.0.alloc_draft(parameter)?.publish_ref(),
            ))
        }

        pub(in super::super) fn normalize_parameter(
            &mut self,
            parameter: RefNode<'g, ParameterDeclaration>,
            index: usize,
            identifier: &'g Identifier,
            location: u32,
        ) -> Result<RefNode<'g, ParameterDeclaration>, BadAlloc> {
            let mut copy = self.0.alloc_draft(DraftVal::copy_of_ref_node(parameter))?;
            let source = parameter.get().specifiers.as_slice();
            let mut specifiers = self.0.reserve_array::<DeclSpecifier>(source.len())?;
            for (i, original) in source.iter().enumerate() {
                specifiers.set(i, DraftVal::copy_of(original));
            }
            let specifier = specifiers.at(index);
            specifier.update_tagged_head(|s| &s.head, |h| h.kind = DeclSpecKind::Name);
            let mut component = DraftVal::<NameComponent>::zeroed();
            component.update_tagged_head(|c| &c.head, |h| h.kind = NameComponentKind::Identifier);
            let mut name = self.0.alloc_zeroed::<Name>()?;
            let mut components = self.0.alloc_draft(component)?;
            name.set(|n| &n.location, location);
            components.set_tagged_a(|c| &c.head, Some(identifier));
            name.set_list(|n| &n.components, components.into_single_slice());
            specifier.set_tagged_r1(|s| &s.head, Some(name.publish_ref()));
            copy.set_list_cell(|p| &p.specifiers, specifiers.publish());
            Ok(copy.publish_ref())
        }

        pub(in super::super) fn join_head(
            &mut self,
            head: Option<RefNode<'g, TemplateParameterList>>,
            location: u32,
            invented: &[TemplateIdentity<'g>],
        ) -> Result<RefNode<'g, TemplateParameterList>, BadAlloc> {
            let mut copy = self.0.alloc_zeroed::<TemplateParameterList>()?;
            copy.set(|h| &h.location, location);
            let written = head.map_or(&[][..], |head| head.get().parameters.as_slice());
            let n = written.len() as u32;
            let count = n.wrapping_add(invented.len() as u32);
            assert!(count >= n, "template parameter row overflow");
            let mut values = self
                .0
                .reserve_array::<OptRef<TemplateParameter>>(count as usize)?;
            for (i, source) in written.iter().enumerate() {
                values.at(i).set_ref(|slot| slot, source.get());
            }
            for (i, source) in invented.iter().enumerate() {
                values
                    .at(written.len() + i)
                    .set_ref(|slot| slot, Some(source.0));
            }
            copy.set_opt_ref_list(|h| &h.parameters, values.publish());
            Ok(copy.publish_ref())
        }

        pub(in super::super) fn publish_parameters(
            &mut self,
            original: RefNode<'g, ParameterClause>,
            row: ParameterRow<'g>,
        ) -> Result<RefNode<'g, ParameterClause>, BadAlloc> {
            let mut copy = self.0.alloc_draft(DraftVal::copy_of_ref_node(original))?;
            assert_eq!(row.0.len(), copy.parameters.len());
            copy.set_opt_ref_list(|c| &c.parameters, row.0.publish());
            Ok(copy.publish_ref())
        }

        pub(in super::super) fn replace_suffix_parameters(
            &mut self,
            original: RefNode<'g, Declarator>,
            index: usize,
            parameters: Option<RefNode<'g, ParameterClause>>,
        ) -> Result<SuffixRow<'g>, BadAlloc> {
            let source = original.get().suffixes.as_slice();
            let mut row = self.0.reserve_array::<DeclaratorSuffix>(source.len())?;
            for (i, suffix) in source.iter().enumerate() {
                row.set(i, DraftVal::copy_of(suffix));
            }
            row.at(index).set_ref(|s| &s.parameters, parameters);
            Ok(SuffixRow(row))
        }

        pub(in super::super) fn publish_declarator(
            &mut self,
            original: RefNode<'g, Declarator>,
            nested: Option<RefNode<'g, Declarator>>,
            suffixes: Option<SuffixRow<'g>>,
        ) -> Result<RefNode<'g, Declarator>, BadAlloc> {
            let mut copy = self.0.alloc_draft(DraftVal::copy_of_ref_node(original))?;
            copy.set_ref(|d| &d.nested, nested);
            if let Some(row) = suffixes {
                assert_eq!(row.0.len(), copy.suffixes.len());
                copy.set_list(|d| &d.suffixes, row.0.publish());
            }
            Ok(copy.publish_ref())
        }
    }

    /// The call borrows the parser's arena at the current region's brand.
    /// No rewind can overlap this loan.
    pub(in super::super) fn invent_function_parameters_staged<'s, 'a, E: ParserThrown>(
        this: &Ps<'_, 's, 'a, E>,
        parameters: Option<RefNode<'s, ParameterClause>>,
        head: Option<RefNode<'s, TemplateParameterList>>,
        site: u32,
    ) -> Result<InventedFunctionParametersSafe<'s>, GenericParametersFailure> {
        invent_function_parameters_safe(
            SignatureStorage(this.arena()),
            this.host().state.interner(),
            parameters,
            head,
            site,
        )
    }

    pub fn OwnFunctionSuffixSafe<'g>(
        declarator: Option<RefNode<'g, Declarator>>,
    ) -> Option<&'g DeclaratorSuffix> {
        own_function_suffix(declarator)
    }

    pub fn HasInventedFunctionParameterSafe(parameter: RefNode<'_, ParameterDeclaration>) -> bool {
        has_invented_function_parameter(parameter)
    }

    pub fn HasInventedFunctionParametersSafe(
        parameters: Option<RefNode<'_, ParameterClause>>,
    ) -> bool {
        has_invented_function_parameters(parameters)
    }

    pub fn InventFunctionParametersSafe<'g>(
        arena: MonotonicArena<'g>,
        identifiers: &'g dyn IdentifierInterner,
        parameters: Option<RefNode<'g, ParameterClause>>,
        head: Option<RefNode<'g, TemplateParameterList>>,
        site: u32,
    ) -> Result<InventedFunctionParametersSafe<'g>, GenericParametersFailure> {
        invent_function_parameters_safe(
            SignatureStorage(StageArena::from_monotonic(arena)),
            identifiers,
            parameters,
            head,
            site,
        )
    }

    pub fn WithFunctionParametersSafe<'g>(
        arena: MonotonicArena<'g>,
        declarator: Option<RefNode<'g, Declarator>>,
        suffix: &DeclaratorSuffix,
        parameters: Option<RefNode<'g, ParameterClause>>,
    ) -> Result<Option<RefNode<'g, Declarator>>, BadAlloc> {
        with_function_parameters(
            &mut SignatureStorage(StageArena::from_monotonic(arena)),
            declarator,
            suffix,
            parameters,
        )
    }
}

impl<'a, E: ParserThrown> Parser<'a, E> {
    pub(super) fn member_pointer_ahead(&self, ahead: u32) -> Result<bool, ParserFailure<E>> {
        let tokens = self.state.tokens();
        let mut i = ahead;
        if crate::compat::cpp_try!(tokens.at(TokenKind::OP_COLON2, i)) {
            i = i.wrapping_add(1);
        }
        #[allow(unused_assignments)]
        let mut any = false;
        loop {
            if crate::compat::cpp_try!(tokens.at(TokenKind::KW_TEMPLATE, i)) {
                i = i.wrapping_add(1);
            }
            if !crate::compat::cpp_try!(tokens.at_identifier(i)) {
                return Ok(false);
            }
            i = i.wrapping_add(1);
            if crate::compat::cpp_try!(tokens.at(TokenKind::OP_LT, i)) {
                let mut depth = 0i32;
                self.state.closers_.clear();
                loop {
                    let token = crate::compat::cpp_try!(tokens.tok(i));
                    if token.is_end() || token.is(TokenKind::OP_SEMICOLON) {
                        return Ok(false);
                    }
                    if token.is(TokenKind::OP_LPAREN) {
                        crate::compat::cpp_try!(self.state.closers_.push(TokenKind::OP_RPAREN));
                    } else if token.is(TokenKind::OP_LSQUARE) {
                        crate::compat::cpp_try!(self.state.closers_.push(TokenKind::OP_RSQUARE));
                    } else if token.is(TokenKind::OP_LBRACE) {
                        crate::compat::cpp_try!(self.state.closers_.push(TokenKind::OP_RBRACE));
                    } else if token.is(TokenKind::OP_RPAREN)
                        || token.is(TokenKind::OP_RSQUARE)
                        || token.is(TokenKind::OP_RBRACE)
                    {
                        if self.state.closers_.is_empty()
                            || !token.is(self.state.closers_.last().unwrap())
                        {
                            return Ok(false);
                        }
                        self.state.closers_.pop();
                    } else if self.state.closers_.is_empty() {
                        if token.is(TokenKind::OP_LT) {
                            depth += 1;
                        } else if token.is(TokenKind::OP_GT) {
                            depth -= 1;
                        }
                        if depth == 0 {
                            i = i.wrapping_add(1);
                            break;
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
            if !crate::compat::cpp_try!(tokens.at(TokenKind::OP_COLON2, i)) {
                return Ok(false);
            }
            i = i.wrapping_add(1);
            any = true;
            if crate::compat::cpp_try!(tokens.at(TokenKind::OP_STAR, i)) {
                return Ok(any);
            }
        }
    }
    #[inline(never)]
    pub(super) fn ptr_operator_ahead(&self, ahead: u32) -> Result<bool, ParserFailure<E>> {
        let tokens = self.state.tokens();
        if crate::compat::cpp_try!(tokens.at(TokenKind::OP_STAR, ahead))
            || crate::compat::cpp_try!(tokens.at(TokenKind::OP_AMP, ahead))
            || crate::compat::cpp_try!(tokens.at(TokenKind::OP_LAND, ahead))
            || (self.state.hosted_ && crate::compat::cpp_try!(tokens.at(TokenKind::OP_XOR, ahead)))
        {
            return Ok(true);
        }
        if crate::compat::cpp_try!(tokens.at_identifier(ahead))
            || crate::compat::cpp_try!(tokens.at(TokenKind::OP_COLON2, ahead))
        {
            return self.member_pointer_ahead(ahead);
        }
        Ok(false)
    }
}
