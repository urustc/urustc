//! Declaration grammar from dev/src/syntax/parser_declarations.cpp.
//! The parser publishes declarations after their last ordinary field
//! writes. Members that C++ fills after publication use the current
//! region's late-fill tokens.
#![forbid(unsafe_code)]
use super::ast_h::*;
use super::generic_parameters_cpp::{has_invented_function_parameters, own_function_suffix};
use super::gnu_names_h::GnuNames;
use super::identifier_table_h::Identifier;
use super::name_scopes_h::{NameBinding, NameCategory, ScopeKind, ScopeRef};
use super::parse_token_stream_h::{ParseError, ParseTokenFailure, ParseTokenKind, kStringLiteral};
use super::parser_constraints::ConstraintDeps;
use super::parser_declarators::{
    CIdentifierList, declarator_is_empty, declarator_name, is_function_declarator,
};
use super::parser_h::{
    CAlignment, DeclContext, DeclarationList, DeclaratorMode, Linked, NameInfo, NameMode,
    PrefixState, SpecifierInfo, TypeIdContext,
};
use super::parser_names::NextPrefixArguments;
use super::parser_regions_h::{CExtensionScope, NestingGuard};
use super::parser_stage::{
    AttributeChain, AttributeLink, Kinded, PrefixArguments, Ps, Staged, StagedParser,
};
use super::parser_state_h::{ParserFailure, ParserState, ParserThrown};
use super::scratch_list_h::{NodeFrame, RecordFrame};
use super::source_language_h::CEdition;
use super::token_kind_h::TokenKind;
use super::visibility_pragma_h::VisibilityPragma;
use crate::compat::BadAlloc;
use crate::compat::node::Must as _;
use crate::compat::node::{DraftNode, DraftVal, LateRecord, Node, OptChild, OptRef, RefNode};
use crate::compat::stage::{LiftLateRecord, LiftNode, Speculated};
use crate::compat::zeroed::Zeroed;
use crate::compat::{byte_string::ByteString, vector};
use std::mem::MaybeUninit;

impl<'a, E: ParserThrown> super::parser_h::Parser<'a, E> {
    #[inline(never)]
    pub(super) fn at_structured_binding(&self) -> Result<bool, ParserFailure<E>> {
        let tokens = self.state.tokens();
        let ahead = if crate::compat::cpp_try!(tokens.at(TokenKind::OP_AMP, 0))
            || crate::compat::cpp_try!(tokens.at(TokenKind::OP_LAND, 0))
        {
            1
        } else {
            0
        };
        Ok(
            crate::compat::cpp_try!(tokens.at(TokenKind::OP_LSQUARE, ahead))
                && !crate::compat::cpp_try!(tokens.at(TokenKind::OP_LSQUARE, ahead + 1)),
        )
    }
}

/// The parameters of one C identifier list and their late-fill tokens.
/// The symbols are visible from the clause as soon as the declarator has
/// been read. A subsequent declaration installs both links in source order.
pub(super) struct CIdentifierSlots<'s> {
    clause: RefNode<'s, ParameterClause>,
    slots: Vec<LateRecord<'s, ParameterDeclaration>>,
}

impl<'s> CIdentifierSlots<'s> {
    pub(super) fn view(&self) -> &[OptRef<ParameterDeclaration>] {
        self.clause.parameters.as_slice()
    }

    pub(super) fn install(
        &mut self,
        index: usize,
        simple: Node<'s, SimpleDecl>,
        declarator_index: usize,
    ) {
        let simple = simple.get();
        let declarator = simple.declarators.as_slice()[declarator_index]
            .declarator
            .get()
            .must();
        let parameter = &self.slots[index];
        parameter.fill_list(|p| &p.specifiers, simple.specifiers.view());
        parameter.fill_ref(|p| &p.declarator, Some(declarator));
    }
}

/// The grammar functions of other files that this file calls (the callback
/// parameters of the raw form), beyond those of the `ConstraintDeps` chain
/// (`CommitDeps` <- `NameDeps` <- `ConstraintDeps`), which this file
/// reaches as `G::f` (and the staged name and constraint functions as
/// `Self::f`).
pub(super) trait DeclarationDeps<'a, E: ParserThrown>: ConstraintDeps<'a, E> {
    /// Parser::collect_attribute_specifiers (lane S; the agreed signature: the
    /// accumulator, contract 5.2 and 6.6). C++ `collect_attributes` is
    /// `!this.st().at_attribute(0)? || G::collect_attribute_specifiers(..)?`.
    fn collect_attribute_specifiers<'s>(
        this: Ps<'_, 's, 'a, E>,
        list: &mut AttributeChain<'s>,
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
    /// Parser::parse_decl_specifiers (lane S; agreed as parse_decl_specifier_seq).
    fn parse_decl_specifiers<'s>(
        this: Ps<'_, 's, 'a, E>,
        list: &mut RecordFrame<'_, 's, DeclSpecifier>,
        info: &mut SpecifierInfo<'a, Linked<'s>>,
        alignment: CAlignment,
    ) -> Result<bool, ParserFailure<E>>;
    /// Parser::parse_declarator (lane D1; the agreed signature, contract 5.2).
    fn parse_declarator<'s>(
        this: Ps<'_, 's, 'a, E>,
        mode: DeclaratorMode,
    ) -> Result<Option<RefNode<'s, Declarator>>, ParserFailure<E>>;
    /// Parser::parse_type_id with its `specified` record (lane D1; NameDeps'
    /// `parse_type_id` passes none).
    fn parse_type_id_specified<'s>(
        this: Ps<'_, 's, 'a, E>,
        mode: DeclaratorMode,
        definite: bool,
        specified: Option<&mut SpecifierInfo<'a, Linked<'s>>>,
        context: TypeIdContext,
    ) -> Result<Option<RefNode<'s, TypeId>>, ParserFailure<E>>;
    /// Parser::parse_conditional_expression (lane E1).
    fn parse_conditional_expression<'s>(
        this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
    /// Parser::parse_initializer_clause (lane E1).
    fn parse_initializer_clause<'s>(
        this: Ps<'_, 's, 'a, E>,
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
    /// Parser::parse_function_body (item E's file; the agreed signature: the body
    /// record by its late-fill token, contract 5.2 and 6.5).
    fn parse_function_body<'s>(
        this: Ps<'_, 's, 'a, E>,
        body: &LateRecord<'s, FunctionBody>,
        allow_ctor_initializer: bool,
    ) -> Result<bool, ParserFailure<E>>;
    /// Parser::parse_declaration_seq (item E's file).
    fn parse_declaration_seq<'s>(
        this: Ps<'_, 's, 'a, E>,
        list: &mut NodeFrame<'_, 's, Decl>,
        until_brace: bool,
        context: DeclContext,
    ) -> Result<bool, ParserFailure<E>>;
    /// Parser::parse_declarator_suffixes (lane D1; its staged signature with
    /// the raw `Suffixes` request's `type_only` (false) and C prefix (none),
    /// which the binding passes).
    fn parse_declarator_suffixes<'s>(
        this: Ps<'_, 's, 'a, E>,
        mode: DeclaratorMode,
        declarator: &mut DraftNode<'s, Declarator>,
        attributes: &mut AttributeChain<'s>,
        named: bool,
        member_of: Option<ScopeRef<'a>>,
    ) -> Result<bool, ParserFailure<E>>;
    /// Parser::parse_asm_declaration (statement grammar).
    fn parse_asm_declaration<'s>(
        this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Decl>>, ParserFailure<E>>;
    /// The identifier-list clauses carried by the first declarator in C.
    fn parse_declarator_c<'s>(
        this: Ps<'_, 's, 'a, E>,
        mode: DeclaratorMode,
    ) -> Result<Option<ParsedDeclarator<'s>>, ParserFailure<E>>;
}

fn IsAccessSpecifier(kind: TokenKind) -> bool {
    kind == TokenKind::KW_PUBLIC || kind == TokenKind::KW_PROTECTED || kind == TokenKind::KW_PRIVATE
}

fn IsMemberFunctionSpecifier(kind: TokenKind) -> bool {
    kind == TokenKind::KW_INLINE
        || kind == TokenKind::KW_VIRTUAL
        || kind == TokenKind::KW_EXPLICIT
        || kind == TokenKind::KW_CONSTEXPR
        || kind == TokenKind::KW_CONSTEVAL
        || kind == TokenKind::KW_FRIEND
        || kind == TokenKind::KW_STATIC
}

/// What try_special_member read before the declaration (C++ its `name`
/// and `declarator` locals): a name whose declarator follows, or a
/// parenthesized declarator with the name it declares.
enum SpecialName<'s> {
    Named(RefNode<'s, Name>),
    Parenthesized(Option<RefNode<'s, Name>>, RefNode<'s, Declarator>),
}

/// parse_special_member up to the C++ commit: nothing (C++ null, the
/// region not committed), a declaration, or a definition whose body is
/// parsed after the commit.
enum SpecialMember<'s> {
    Failed,
    Declared(Node<'s, SpecialMemberDecl>),
    Defined(Node<'s, SpecialMemberDecl>, LateRecord<'s, FunctionBody>),
}

impl<'a, E: ParserThrown, G: DeclarationDeps<'a, E>> Staged<'a, E, G> {
    /// A declaration in `context`. `leading` are attributes the caller
    /// collected (a statement's): the C++ collects the declaration's own
    /// behind them (`collect_attributes(&leading_attributes_, ..)` walks to
    /// the end of the caller's chain).
    #[inline(never)]
    pub(super) fn parse_declaration<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        context: DeclContext,
        leading: Option<RefNode<'s, Attribute>>,
    ) -> Result<Option<Node<'s, Decl>>, ParserFailure<E>> {
        let _nesting = NestingGuard::new(this.cells())?;
        if this.at_c_extension()? {
            this.consume_c_extensions()?;
            let _extension = CExtensionScope::new(&this.host().in_c_extension_);
            return Self::parse_declaration(this, context, leading);
        }
        let start = this.st().location()?;
        // C++ `LeadingAttributes restore(leading_attributes_, leading)`; the
        // attributes collected here go into the cell (C++ collect_attributes
        // into `&leading_attributes_`), so they are the leading attributes
        // for the rest of the declaration.
        Self::with_leading_attributes(&mut this, leading, |mut this| {
            if this.st().at_attribute(0)? {
                let mut standard = false;
                if let Some(head) = leading {
                    // Behind the caller's chain, keeping the cell's head.
                    if this.st().at_attribute(0)? {
                        let mut list = Self::tail_chain(&this, &Self::link_end_of(&this, head))?;
                        if !G::collect_attribute_specifiers(
                            this.rb(),
                            &mut list,
                            Some(&mut standard),
                            CAlignment::Declaration,
                        )? {
                            return Ok(None);
                        }
                    }
                    return Self::parse_declaration_rest(this, context, start, Some(standard));
                }
                let mut list = AttributeChain::new();
                // C++ collect_attributes: `!at_attribute(0) || ..` again.
                if this.st().at_attribute(0)?
                    && !G::collect_attribute_specifiers(
                        this.rb(),
                        &mut list,
                        Some(&mut standard),
                        CAlignment::Declaration,
                    )?
                {
                    return Ok(None);
                }
                let collected = list.head();
                return Self::with_leading_attributes(&mut this, collected, |this| {
                    Self::parse_declaration_rest(this, context, start, Some(standard))
                });
            }
            Self::parse_declaration_rest(this, context, start, None)
        })
    }

    /// parse_declaration after its leading attributes (split from it at the
    /// attribute collection; `attributed` is `Some(standard)` when attributes
    /// were collected there).
    fn parse_declaration_rest<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        context: DeclContext,
        start: u32,
        attributed: Option<bool>,
    ) -> Result<Option<Node<'s, Decl>>, ParserFailure<E>> {
        if let Some(standard) = attributed
            && this.st().accept(TokenKind::OP_SEMICOLON)?
        {
            if standard && context == DeclContext::Class {
                this.st().fail()?;
                return Ok(None);
            }
            return Ok(Some(
                Self::node::<Decl>(&this, DeclKind::Empty, start)?.publish_bare(),
            ));
        }
        let token = this.st().tok(0)?;
        if token.kind == ParseTokenKind::Simple {
            match token.simple {
                TokenKind::KW_ASM => {
                    if context == DeclContext::Class {
                        this.st().fail()?;
                        return Ok(None);
                    }
                    return G::parse_asm_declaration(this);
                }
                TokenKind::OP_SEMICOLON => {
                    this.st().next();
                    return Ok(Some(
                        Self::node::<Decl>(&this, DeclKind::Empty, start)?.publish_bare(),
                    ));
                }
                TokenKind::KW_NAMESPACE => {
                    return Self::parse_namespace(this);
                }
                TokenKind::KW_INLINE => {
                    if this.st().at(TokenKind::KW_NAMESPACE, 1)? {
                        return Self::parse_namespace(this);
                    }
                }
                TokenKind::KW_CONCEPT => {
                    return Self::parse_concept_definition(this);
                }
                TokenKind::KW_USING => {
                    return Self::parse_using(this);
                }
                TokenKind::KW_TEMPLATE => {
                    if this.st().at(TokenKind::OP_LT, 1)? {
                        return Self::parse_template_declaration(this, context);
                    }
                    return Self::parse_explicit_instantiation(this, context);
                }
                TokenKind::KW_EXTERN => {
                    if this.st().tok(1)?.is_literal()
                        && this.st().tok(1)?.flags & kStringLiteral != 0
                    {
                        return Self::parse_linkage_specification(this, context);
                    }
                    if this.st().at(TokenKind::KW_TEMPLATE, 1)? {
                        return Self::parse_explicit_instantiation(this, context);
                    }
                }
                TokenKind::KW_STATIC_ASSERT => {
                    return Self::parse_static_assert(this);
                }
                _ => {
                    if context == DeclContext::Class
                        && IsAccessSpecifier(token.simple)
                        && this.st().at(TokenKind::OP_COLON, 1)?
                    {
                        let mut access = Self::node::<AccessDecl>(&this, DeclKind::Access, start)?;
                        access.set(|a| &a.access, token.simple);
                        this.st().next();
                        this.st().next();
                        return Ok(Some(access.publish().upcast()));
                    }
                }
            }
        }
        if !this.st().c_source_
            && context != DeclContext::Block
            && Self::at_deduction_guide(&mut this)?
        {
            return Self::parse_deduction_guide(this, start);
        }
        let mut special = None;
        if !this.st().c_source_
            && context != DeclContext::Block
            && Self::try_special_member(this.rb(), context, &mut special)?
        {
            return Ok(special);
        }
        Self::parse_simple_or_function(this, context)
    }

    /// A constructor, destructor or conversion function (C++
    /// try_special_member): the member-function specifiers, the name and
    /// the declaration are read in a tentative region, kept where the C++
    /// commits; a definition's body follows the commit. `decl` is the
    /// declaration (none when the C++ returns null); the result is whether
    /// the region was kept. Leading attributes are linked after commit.
    fn try_special_member<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        context: DeclContext,
        decl: &mut Option<Node<'s, Decl>>,
    ) -> Result<bool, ParserFailure<E>> {
        *decl = None;
        let mut conditional_explicit = 0u32;
        let mut scope = None;
        let read = Self::tentative::<
            (
                LiftNode<SpecialMemberDecl>,
                Option<LiftLateRecord<FunctionBody>>,
            ),
            (),
        >(this.rb(), |mut this, _| {
            let start = this.st().location()?;
            let Some((specifiers, name)) =
                Self::special_member_head(&mut this, context, &mut conditional_explicit)?
            else {
                return Ok(Speculated::Rewound(()));
            };
            Ok(
                match Self::parse_special_member(this.rb(), specifiers, name, start, &mut scope)? {
                    SpecialMember::Failed => Speculated::Rewound(()),
                    SpecialMember::Declared(member) => Speculated::Kept((member, None)),
                    SpecialMember::Defined(member, body) => Speculated::Kept((member, Some(body))),
                },
            )
        })?;
        let Some((member, body)) = read.kept() else {
            return Ok(false);
        };
        // The C++ parse_special_member after its commit.
        if let Some(body) = body {
            let scope = scope.must();
            if context == DeclContext::Class {
                if !Self::defer_function_body(this.rb(), body, true, scope)? {
                    return Ok(true);
                }
            } else {
                let saved = this.st().scopes().enter(scope);
                let parsed = G::parse_function_body(this.rb(), &body, true)?;
                this.st().scopes().set_current(saved);
                if !parsed {
                    return Ok(true);
                }
            }
        }
        *decl = Some(member.upcast());
        if !this.st().cxx20_ && conditional_explicit != 0 {
            this.require_cxx_extension(
                conditional_explicit,
                20,
                c"conditional explicit is a C++20 extension",
                true,
            )?;
        }
        if let Some(head) = Self::leading_attributes(&this) {
            let tail = Self::link_end_of(&this, head);
            Self::store_link(&this, &tail, member.get().attributes.get())?;
            // The just-committed member belongs to this region.
            this.late_record(RefNode::from_ref(member.get()))
                .must()
                .fill_ref(|d| &d.attributes, Self::leading_attributes(&this));
        }
        Ok(true)
    }

    /// try_special_member before parse_special_member: the member-function
    /// specifiers (a `specs_` record frame, taken), the attributes among
    /// them into `pending_attributes_`, and the name or parenthesized
    /// declarator; none where the C++ returns false.
    fn special_member_head<'s>(
        this: &mut Ps<'_, 's, 'a, E>,
        context: DeclContext,
        conditional_explicit: &mut u32,
    ) -> Result<Option<(ArenaSlice<'s, DeclSpecifier>, SpecialName<'s>)>, ParserFailure<E>> {
        this.cells().specs_.with_records(|specifiers| {
            Self::set_pending_attributes(this, None);
            loop {
                if this.st().at_attribute(0)? {
                    let mut list = Self::tail_chain(this, &Self::pending_link(this))?;
                    if !G::collect_attribute_specifiers(
                        this.rb(),
                        &mut list,
                        None,
                        CAlignment::Forbidden,
                    )? {
                        return Ok(None);
                    }
                }
                let token = this.st().tok(0)?;
                if token.kind != ParseTokenKind::Simple || !IsMemberFunctionSpecifier(token.simple)
                {
                    break;
                }
                let keyword = token.simple;
                let location = this.st().location()?;
                let mut specifier = DraftVal::<DeclSpecifier>::zeroed();
                specifier.update_tagged_head(
                    |s| &s.head,
                    |h| {
                        h.kind = DeclSpecKind::Keyword;
                        h.keyword = keyword;
                        h.location = location;
                    },
                );
                this.st().next();
                if keyword == TokenKind::KW_EXPLICIT && this.st().at(TokenKind::OP_LPAREN, 0)? {
                    let operand = Self::parse_decltype_operand(this.rb())?;
                    specifier.set_tagged_n2(|s| &s.head, operand);
                    if operand.is_none() {
                        return Ok(None);
                    }
                    *conditional_explicit = location;
                }
                specifiers.push(specifier)?;
            }
            let name = if this.st().at(TokenKind::OP_LPAREN, 0)? {
                let mut member_of = None;
                let attributes = Self::pending_attributes(this);
                Self::set_pending_attributes(this, None);
                let mut name = None;
                let declarator = Self::parse_parenthesized_special_member(
                    this.rb(),
                    context,
                    &mut name,
                    &mut member_of,
                )?;
                Self::set_pending_attributes(this, attributes);
                let Some(declarator) = declarator else {
                    return Ok(None);
                };
                SpecialName::Parenthesized(name, declarator)
            } else {
                match Self::special_member_ahead(this, context, false)? {
                    Some(name) => SpecialName::Named(name),
                    None => return Ok(None),
                }
            };
            Ok(Some((specifiers.take(&mut this.arena())?, name)))
        })
    }

    /// Whether the name of a constructor, destructor or conversion function
    /// follows (C++ special_member_ahead): the name, parsed, when it does
    /// (the C++ out-parameter, which its callers read only then).
    fn special_member_ahead<'s>(
        this: &mut Ps<'_, 's, 'a, E>,
        context: DeclContext,
        parenthesized: bool,
    ) -> Result<Option<RefNode<'s, Name>>, ParserFailure<E>> {
        if context == DeclContext::Class {
            let class_name = this.st().class_name_top();
            if let Some(identifier) = this.st().identifier_at(0)?
                && let Some(class_name) = class_name
                && std::ptr::eq(identifier, class_name)
                && Self::follows_special_name(this, 1, parenthesized)?
            {
                let location = this.st().location()?;
                let name = Self::make_simple_name(this, Some(class_name), location)?;
                this.st().next();
                return Ok(Some(name));
            }
            if (this.st().at(TokenKind::OP_COMPL, 0)? && this.st().at_identifier(1)?)
                || this.st().at(TokenKind::KW_OPERATOR, 0)?
            {
                let mut info = MaybeUninit::uninit();
                let name = Self::parse_name(this.rb(), NameMode::Declarator, &mut info)?;
                let Some(name) = name else {
                    return Ok(None);
                };
                if !Self::follows_special_name(this, 0, parenthesized)? {
                    return Ok(None);
                }
                let kind = name.last_component().kind;
                return Ok((kind == NameComponentKind::Destructor
                    || kind == NameComponentKind::Conversion)
                    .then_some(name));
            }
        }
        if !this.st().at_identifier(0)? && !this.st().at(TokenKind::OP_COLON2, 0)? {
            return Ok(None);
        }
        let mut info = MaybeUninit::uninit();
        let Some(name) = Self::parse_name(this.rb(), NameMode::Declarator, &mut info)? else {
            return Ok(None);
        };
        let components = name.get().components.as_slice();
        if !name.qualified()
            || components.len() < 2
            || !Self::follows_special_name(this, 0, parenthesized)?
        {
            return Ok(None);
        }
        // Two components or more (above).
        let [.., owner, last] = components else {
            return Ok(None);
        };
        if last.kind == NameComponentKind::Destructor || last.kind == NameComponentKind::Conversion
        {
            return Ok(Some(name));
        }
        Ok((last.kind == NameComponentKind::Identifier
            && !last.has_arguments
            && owner.kind == NameComponentKind::Identifier
            && owner.identifier_ptr() == last.identifier_ptr())
        .then_some(name))
    }

    /// special_member_ahead's `follows_name`: `(` (or, parenthesized, `)`)
    /// `ahead` tokens on.
    fn follows_special_name(
        this: &mut Ps<'_, '_, 'a, E>,
        ahead: u32,
        parenthesized: bool,
    ) -> Result<bool, ParserFailure<E>> {
        Ok(this.st().at(TokenKind::OP_LPAREN, ahead)?
            || (parenthesized && this.st().at(TokenKind::OP_RPAREN, ahead)?))
    }

    /// ParserState::make_simple_name: a name of one identifier component;
    /// the component's record is requested before the name's, as the C++.
    fn make_simple_name<'s>(
        this: &Ps<'_, 's, 'a, E>,
        identifier: Option<&'a Identifier>,
        location: u32,
    ) -> Result<RefNode<'s, Name>, ParserFailure<E>> {
        let mut component = DraftVal::<NameComponent>::zeroed();
        component.update_tagged_head(
            |c| &c.head,
            |h| {
                h.kind = NameComponentKind::Identifier;
                h.location = location;
            },
        );
        component.set_tagged_a(|c| &c.head, identifier);
        let components = this.arena().copy_drafts([component])?;
        let mut name = Self::draft::<Name>(this)?;
        name.set_list(|n| &n.components, components);
        name.set(|n| &n.location, location);
        Ok(name.publish_ref())
    }

    /// `( declarator )` of a special member (C++
    /// parse_parenthesized_special_member): `name` is the name the
    /// innermost declarator declares.
    fn parse_parenthesized_special_member<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        context: DeclContext,
        name: &mut Option<RefNode<'s, Name>>,
        member_of: &mut Option<ScopeRef<'a>>,
    ) -> Result<Option<RefNode<'s, Declarator>>, ParserFailure<E>> {
        let _nesting = NestingGuard::new(this.cells())?;
        let start = this.st().location()?;
        this.st().next();
        let mut nested = None;
        if this.st().at(TokenKind::OP_LPAREN, 0)? {
            nested = Self::parse_parenthesized_special_member(this.rb(), context, name, member_of)?;
        } else if let Some(found) = Self::special_member_ahead(&mut this, context, true)? {
            *name = Some(found);
            nested = Self::parse_special_member_declarator(this.rb(), found, member_of)?;
        }
        let Some(nested) = nested else {
            return Ok(None);
        };
        if !this.st().expect(TokenKind::OP_RPAREN)? {
            return Ok(None);
        }
        let mut declarator = Self::draft::<Declarator>(&this)?;
        declarator.set(|d| &d.location, start);
        declarator.set_ref(|d| &d.nested, Some(nested));
        this.st().special_member_clause_.set(true);
        let mut attributes = AttributeChain::new();
        let parsed = G::parse_declarator_suffixes(
            this.rb(),
            DeclaratorMode::Named,
            &mut declarator,
            &mut attributes,
            true,
            *member_of,
        )?;
        this.st().special_member_clause_.set(false);
        declarator.set_ref_cell(|d| &d.attributes, attributes.head());
        Ok(parsed.then(|| declarator.publish_ref()))
    }

    /// The declarator of a special member named `name` (C++
    /// parse_special_member_declarator): its suffixes, with the class a
    /// qualified name's prefix names (`member_of`).
    fn parse_special_member_declarator<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        name: RefNode<'s, Name>,
        member_of: &mut Option<ScopeRef<'a>>,
    ) -> Result<Option<RefNode<'s, Declarator>>, ParserFailure<E>> {
        this.st().pending_template_.set(false);
        let mut declarator = Self::draft::<Declarator>(&this)?;
        declarator.set_ref(|d| &d.name, Some(name));
        declarator.set(|d| &d.location, name.location);
        *member_of = None;
        if name.qualified() {
            // C++ a copy of the name without its last component.
            let prefix = name
                .get()
                .components
                .as_slice()
                .split_last()
                .map_or(&[][..], |(_, prefix)| prefix);
            let mut info = <NameInfo<'a> as Zeroed>::ZEROED;
            info.category = NameCategory::None;
            info.prefix = PrefixState::Unqualified;
            if name.global {
                info.prefix = PrefixState::Known;
                info.prefix_scope = Some(this.st().scopes().global());
            }
            let mut prefix_arguments = PrefixArguments::None;
            for component in prefix {
                match Self::advance_prefix(
                    this.rb(),
                    component,
                    &mut info,
                    &prefix_arguments,
                    true,
                    true,
                    false,
                )? {
                    NextPrefixArguments::Unchanged => {}
                    NextPrefixArguments::None => prefix_arguments = PrefixArguments::None,
                    NextPrefixArguments::Component => {
                        prefix_arguments = PrefixArguments::Component(ArenaSlice::from_list_link(
                            &component.arguments,
                        ))
                    }
                    NextPrefixArguments::Record(record) => {
                        prefix_arguments = PrefixArguments::Record(record)
                    }
                }
            }
            if info.prefix == PrefixState::Known {
                *member_of = info.prefix_scope;
            }
        }
        this.st().function_scope_.set(None);
        this.st().special_member_clause_.set(true);
        let mut attributes = AttributeChain::new();
        let suffixes = G::parse_declarator_suffixes(
            this.rb(),
            DeclaratorMode::Named,
            &mut declarator,
            &mut attributes,
            true,
            *member_of,
        )?;
        this.st().special_member_clause_.set(false);
        declarator.set_ref_cell(|d| &d.attributes, attributes.head());
        Ok(suffixes.then(|| declarator.publish_ref()))
    }

    /// The special member's declaration up to the C++ commit (C++
    /// parse_special_member; the body of a definition follows the commit,
    /// in try_special_member). `scope` gets C++ `function_scope_` as the
    /// declarator left it.
    fn parse_special_member<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        specifiers: ArenaSlice<'s, DeclSpecifier>,
        name: SpecialName<'s>,
        start: u32,
        scope: &mut Option<ScopeRef<'a>>,
    ) -> Result<SpecialMember<'s>, ParserFailure<E>> {
        let mut decl = Self::node::<SpecialMemberDecl>(&this, DeclKind::SpecialMember, start)?;
        decl.set_list(|d| &d.specifiers, specifiers);
        let attributes = Self::take_pending_attributes(&this);
        decl.set_ref_cell(|d| &d.attributes, attributes);
        let declarator = match name {
            SpecialName::Named(name) => {
                decl.set_ref(|d| &d.name, Some(name));
                let mut member_of = None;
                Self::parse_special_member_declarator(this.rb(), name, &mut member_of)?
            }
            SpecialName::Parenthesized(name, declarator) => {
                decl.set_ref(|d| &d.name, name);
                Some(declarator)
            }
        };
        let Some(declarator) = declarator else {
            return Ok(SpecialMember::Failed);
        };
        if !is_function_declarator(Some(declarator)) {
            this.st().fail()?;
            return Ok(SpecialMember::Failed);
        }
        decl.set_ref(|d| &d.declarator, Some(declarator));
        *scope = this.st().function_scope_.get();
        if this.st().at(TokenKind::OP_ASS, 0)? {
            let initializer = Self::parse_initializer(this.rb(), false)?;
            decl.set_ref(|d| &d.initializer, initializer);
            if initializer.is_none() || !this.st().expect(TokenKind::OP_SEMICOLON)? {
                return Ok(SpecialMember::Failed);
            }
            return Ok(SpecialMember::Declared(decl.publish()));
        }
        if this.st().accept(TokenKind::OP_SEMICOLON)? {
            return Ok(SpecialMember::Declared(decl.publish()));
        }
        if !Self::at_function_body_start(this.rb(), true)? {
            this.st().fail()?;
            return Ok(SpecialMember::Failed);
        }
        decl.set(|d| &d.definition, true);
        let (member, body) = decl.publish_late(|d| &d.body);
        Ok(SpecialMember::Defined(member, body))
    }

    /// Parser::note_type_name (parser_names.cpp; its callers are in this
    /// file): the flags of the binding `binding` of a name declared with the
    /// type the specifiers `info` describe (a typedef, or an alias when
    /// `alias_template`), and the scope graph's uncertainty note.
    fn note_type_name<'s>(
        this: &mut Ps<'_, 's, 'a, E>,
        info: &SpecifierInfo<'a, Linked<'s>>,
        binding: &mut NameBinding<'a>,
        alias_template: bool,
    ) {
        let Some(name) = info.type_name else {
            return;
        };
        let name_info = &info.type_name_info;
        let specialization =
            if binding.scope.is_some() && !alias_template && name_info.specialization {
                NameBinding::kSpecialization
            } else {
                0
            };
        binding.flags = specialization;
        if !alias_template && binding.scope.is_none() && (info.type_mentions || name_info.dependent)
        {
            binding.flags = NameBinding::kDependent;
        }
        if binding.scope.is_some()
            && name.get().last_component().kind == NameComponentKind::Identifier
        {
            let last = name.get().last_component();
            let known = name_info.prefix == PrefixState::Known;
            let approximate = name_info.approximate
                || (known
                    && (name_info.prefix_approximate
                        || (name_info.prefix_specialization
                            && this.st().scopes().has_category_conflicts()
                            && {
                                let prefix = name_info.prefix_scope.must();
                                // An identifier component holds its identifier
                                // (the C++ dereferences it in the lookup).
                                this.st()
                                    .scopes()
                                    .member_specialized_ident(prefix, last.identifier().must())
                            })));
            let mut dependent = name_info.dependent;
            if !dependent && info.type_mentions && known && name_info.prefix_dependent {
                dependent = !this
                    .st()
                    .current_instantiation(name_info.prefix_scope.must());
            } else if !dependent
                && info.type_mentions
                && last.has_arguments
                && name_info.category == NameCategory::TypeTemplate
            {
                dependent = name_info
                    .scope
                    .is_none_or(|scope| !this.st().current_instantiation(scope));
            }
            binding.flags = (if approximate {
                NameBinding::kApproximate
            } else {
                0
            }) | (if dependent && !alias_template {
                NameBinding::kDependent
            } else {
                0
            }) | specialization;
            if !approximate {
                return;
            }
        } else if binding.scope.is_some() {
            return;
        }
        this.st().scopes().note_uncertain();
    }

    /// Declares the name a declarator declares (C++ declare_declarator):
    /// an unqualified identifier without template arguments, in the
    /// declaration's scope, as a type (a typedef), a function template or a
    /// value.
    #[inline(never)]
    pub(super) fn declare_declarator<'s>(
        this: &mut Ps<'_, 's, 'a, E>,
        declarator: RefNode<'s, Declarator>,
        info: &SpecifierInfo<'a, Linked<'s>>,
    ) -> Result<(), ParserFailure<E>> {
        let Some(name) = declarator_name(Some(declarator)) else {
            return Ok(());
        };
        if name.qualified()
            || name.get().last_component().kind != NameComponentKind::Identifier
            || name.get().last_component().has_arguments
        {
            return Ok(());
        }
        let last = name.get().last_component();
        let mut binding =
            NameBinding::with_category(NameCategory::Value, false, None, false, false);
        if info.has_typedef {
            binding.category = NameCategory::Type;
            if declarator.pointers.empty()
                && declarator.suffixes.empty()
                && declarator.nested.get().is_none()
            {
                binding.scope = info.type_scope;
                Self::note_type_name(this, info, &mut binding, false);
                if info
                    .type_scope
                    .is_some_and(|scope| scope.parameter_bases.get() != 0)
                {
                    binding.alternatives = Self::typedef_record(
                        this,
                        info.type_name,
                        info.type_name_info.scope,
                        info.type_name_info.category,
                        info.type_mentions,
                    )?;
                }
            }
        } else if this.st().pending_template_.get()
            || (this.st().cxx20_
                && own_function_suffix(Some(declarator)).is_some_and(|suffix| {
                    has_invented_function_parameters(suffix.parameters.get())
                }))
        {
            binding.category = NameCategory::FunctionTemplate;
        }
        let scope = this.st().declaration_scope();
        // An identifier component holds its identifier (the C++ dereferences
        // it in declare).
        this.st()
            .scopes()
            .declare_ident(scope, last.identifier().must(), binding)?;
        Ok(())
    }

    /// The declarator `ref name` of a structured binding (C++
    /// binding_declarator; `ref` is `&`, `&&`, or `,` for none): the
    /// declarator's record first, then the pointer's, then the name's, as
    /// the C++ requests them. Never none (the form agreed with lane T).
    pub(super) fn binding_declarator<'s>(
        this: &mut Ps<'_, 's, 'a, E>,
        name: &'a Identifier,
        r#ref: TokenKind,
        location: u32,
    ) -> Result<Option<RefNode<'s, Declarator>>, ParserFailure<E>> {
        let mut declarator = Self::draft::<Declarator>(this)?;
        declarator.set(|d| &d.location, location);
        if r#ref != TokenKind::OP_COMMA {
            let mut pointer = DraftVal::<PtrOperator>::zeroed();
            pointer.set(|p| &p.kind, r#ref);
            let pointers = this.arena().copy_drafts([pointer])?;
            declarator.set_list(|d| &d.pointers, pointers);
        }
        let name = Self::make_simple_name(this, Some(name), location)?;
        declarator.set_ref(|d| &d.name, Some(name));
        Ok(Some(declarator.publish_ref()))
    }

    /// The names of a structured binding, `[a, b, ..]` after an optional
    /// `&` or `&&` (C++ parse_binding_names): `ref` the reference token (`,`
    /// for none), `names` a declarator for each name, `hidden` the
    /// interned spelling `[a, b]` of the hidden variable.
    #[inline(never)]
    pub(super) fn parse_binding_names<'s>(
        this: &mut Ps<'_, 's, 'a, E>,
        r#ref: &mut TokenKind,
        hidden: &mut Option<&'a Identifier>,
        names: &mut Vec<RefNode<'s, Declarator>>,
    ) -> Result<bool, ParserFailure<E>> {
        *r#ref = TokenKind::OP_COMMA;
        if this.st().at(TokenKind::OP_AMP, 0)? || this.st().at(TokenKind::OP_LAND, 0)? {
            *r#ref = this.st().tok(0)?.simple;
            this.st().next();
        }
        this.st().next();
        let mut spelling = ByteString::from_bytes(b"[")?;
        loop {
            // C++ at_identifier(0), then tok(0).identifier.
            let Some(name) = this.st().identifier_at(0)? else {
                return this.st().fail();
            };
            let location = this.st().location()?;
            // Never none (binding_declarator).
            let declarator = Self::binding_declarator(this, name, TokenKind::OP_COMMA, location)?;
            vector::push(names, declarator.must())?;
            if spelling.len() > 1 {
                spelling.append(b", ")?;
            }
            spelling.append(name.spelling_bytes())?;
            this.st().next();
            if !this.st().accept(TokenKind::OP_COMMA)? {
                break;
            }
        }
        if !this.st().expect(TokenKind::OP_RSQUARE)? {
            return Ok(false);
        }
        spelling.push_back(b']')?;
        *hidden = Some(this.st().intern_bytes(spelling.as_bytes())?);
        Ok(true)
    }

    /// The init-declarators of a structured binding (C++
    /// binding_declarators): `object` (the hidden variable's, with the
    /// initializer) first, then one per name without an initializer, each
    /// name declared before its element is written; the array is requested
    /// before the first declaration, as the C++ requests it.
    #[inline(never)]
    pub(super) fn binding_declarators<'s>(
        this: &mut Ps<'_, 's, 'a, E>,
        names: &[RefNode<'s, Declarator>],
        info: &SpecifierInfo<'a, Linked<'s>>,
        object: DraftVal<'s, InitDeclarator>,
    ) -> Result<ArenaSlice<'s, InitDeclarator>, ParserFailure<E>> {
        let mut declarators = this
            .arena()
            .reserve_array::<InitDeclarator>(names.len() + 1)?;
        declarators.set(0, object);
        for (i, &name) in names.iter().enumerate() {
            Self::declare_declarator(this, name, info)?;
            // The element starts zeroed (the C++ zeroed record with a null
            // initializer).
            declarators.at(i + 1).set_ref(|d| &d.declarator, Some(name));
        }
        Ok(declarators.publish())
    }

    /// A structured binding declaration after its specifiers (C++
    /// parse_structured_binding): `[a, b] = init;` gives the hidden
    /// variable's declarator with the initializer first, then one
    /// declarator per name. `context` and `first_token` are the caller's,
    /// for the declaration's `pragma_visibility` (`namespace_visibility`).
    fn parse_structured_binding<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        specifiers: ArenaSlice<'s, DeclSpecifier>,
        info: &SpecifierInfo<'a, Linked<'s>>,
        start: u32,
        context: DeclContext,
        first_token: u64,
    ) -> Result<Option<Node<'s, Decl>>, ParserFailure<E>> {
        let mut r#ref = TokenKind::OP_COMMA;
        let mut hidden = None;
        let mut names = Vec::new();
        if !Self::parse_binding_names(&mut this, &mut r#ref, &mut hidden, &mut names)? {
            return Ok(None);
        }
        if !this.st().at(TokenKind::OP_ASS, 0)?
            && !this.st().at(TokenKind::OP_LBRACE, 0)?
            && !this.st().at(TokenKind::OP_LPAREN, 0)?
        {
            this.st().fail()?;
            return Ok(None);
        }
        let mut object = DraftVal::<InitDeclarator>::zeroed();
        // parse_binding_names sets the hidden name before it returns true.
        let declarator = Self::binding_declarator(&mut this, hidden.must(), r#ref, start)?;
        object.set_ref(|o| &o.declarator, declarator);
        let initializer = Self::parse_initializer(this.rb(), true)?;
        object.set_ref(|o| &o.initializer, initializer);
        if initializer.is_none() || !this.st().expect(TokenKind::OP_SEMICOLON)? {
            return Ok(None);
        }
        if !this.st().cxx17_ {
            this.require_cxx_extension(
                start,
                17,
                c"structured bindings are a C++17 extension",
                true,
            )?;
        }
        let mut decl = Self::node::<SimpleDecl>(&this, DeclKind::Simple, start)?;
        decl.set_list(|d| &d.specifiers, specifiers);
        decl.set_ref(|d| &d.attributes, Self::take_pending_attributes(&this));
        let declarators = Self::binding_declarators(&mut this, &names, info, object)?;
        decl.set_list(|d| &d.declarators, declarators);
        decl.set(|d| &d.decomposition, true);
        if let Some(visibility) = Self::namespace_visibility(&mut this, context, first_token) {
            decl.set(|d| &d.base_.pragma_visibility, visibility);
        }
        Ok(Some(decl.publish().upcast()))
    }

    /// The last identifier-list clause in the walk over the declarator
    /// and its nested declarators supplies the parameter slots. Select its
    /// tokens by clause identity, independently of their production order.
    #[inline(never)]
    fn parse_c_parameter_declarations<'s>(
        this: Ps<'_, 's, 'a, E>,
        declarator: RefNode<'s, Declarator>,
        lists: Vec<CIdentifierList<'s>>,
    ) -> Result<bool, ParserFailure<E>> {
        let mut clause = None;
        let mut part = Some(declarator);
        while let Some(at) = part {
            for suffix in at.get().suffixes.iter() {
                if suffix.kind == DeclaratorSuffixKind::Function {
                    let parameters = suffix.parameters.get().must();
                    if parameters.c_identifier_list {
                        clause = Some(parameters);
                    }
                }
            }
            part = at.get().nested.get();
        }
        let slots = clause.map(|clause| {
            let (_, slots) = lists.into_iter().find(|(found, _)| *found == clause).must();
            CIdentifierSlots { clause, slots }
        });
        Self::parse_c_parameter_declarations_with(this, slots)
    }

    /// A simple declaration or a function definition (C++
    /// parse_simple_or_function): the leading attributes become the
    /// pending ones, the decl-specifiers are read into a `specs_` frame
    /// (open until the declaration is finished, as the C++ local), and
    /// finish_simple_declaration reads the rest. The C++ stores the
    /// declaration's `pragma_visibility` after finish returns; the value is
    /// fixed once the first token is read (a visibility change is recorded
    /// at the next unread token), so the staged form writes it into each
    /// namespace-scope draft before publication (`namespace_visibility`).
    fn parse_simple_or_function<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        context: DeclContext,
    ) -> Result<Option<Node<'s, Decl>>, ParserFailure<E>> {
        let start = this.st().location()?;
        let first_token = this.st().tokens().absolute_position();
        let is_template = this.st().pending_template_.get();
        let mut info = SpecifierInfo::<'a, Linked<'s>>::ZEROED;
        this.cells().specs_.with_records(
            |list| -> Result<Option<Node<'s, Decl>>, ParserFailure<E>> {
                let leading = Self::leading_attributes(&this);
                Self::set_pending_attributes(&this, leading);
                Self::leading_type_attributes(this.rb(), leading, list)?;
                let type_only = context == DeclContext::Namespace || context == DeclContext::Class;
                if !G::parse_decl_specifier_seq(
                    this.rb(),
                    list,
                    &mut info,
                    false,
                    type_only,
                    CAlignment::Declaration,
                )? {
                    return Ok(None);
                }
                let omitted_specifiers = list.size() == 0;
                if omitted_specifiers && !(this.c_before_c99_ && context == DeclContext::Namespace)
                {
                    this.st().fail()?;
                    return Ok(None);
                }
                if this.c_before_c99_ && !info.has_type {
                    Self::add_default_c_int(list, &mut info, start)?;
                }
                let specifiers = list.take(&mut this.arena())?;
                this.st()
                    .pending_template_
                    .set(is_template && !info.defines_type);
                let decl = Self::finish_simple_declaration(
                    this.rb(),
                    context,
                    specifiers,
                    &info,
                    start,
                    omitted_specifiers,
                    first_token,
                )?;
                this.st().pending_template_.set(false);
                Ok(decl)
            },
        )
    }

    /// C++ parse_simple_or_function's `decl->pragma_visibility =
    /// tokens_.visibility_at(first_token)` for a namespace-scope
    /// declaration: the value to write into the draft, none elsewhere.
    fn namespace_visibility<'s>(
        this: &mut Ps<'_, 's, 'a, E>,
        context: DeclContext,
        first_token: u64,
    ) -> Option<VisibilityPragma> {
        if context == DeclContext::Namespace {
            Some(this.st().tokens().visibility_at(first_token))
        } else {
            None
        }
    }

    /// A simple declaration after its decl-specifiers (C++
    /// finish_simple_declaration): an empty declaration, a structured
    /// binding, a bit-field member, a function definition or a list of
    /// init-declarators. `first_token` is the caller's, for the
    /// declaration's `pragma_visibility`.
    fn finish_simple_declaration<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        context: DeclContext,
        specifiers: ArenaSlice<'s, DeclSpecifier>,
        info: &SpecifierInfo<'a, Linked<'s>>,
        start: u32,
        omitted_specifiers: bool,
        first_token: u64,
    ) -> Result<Option<Node<'s, Decl>>, ParserFailure<E>> {
        let specs = specifiers.as_slice();
        if omitted_specifiers && this.st().at(TokenKind::OP_SEMICOLON, 0)? {
            this.st().fail()?;
            return Ok(None);
        }
        if info.c_auto_type
            && (info.has_typedef
                || (context != DeclContext::Namespace && context != DeclContext::Block)
                || this.st().at(TokenKind::OP_SEMICOLON, 0)?)
        {
            return Err(ParseTokenFailure::Parse(ParseError::new(
                start,
                c"an inferred C type requires an initialized object declaration",
            )?)
            .into());
        }
        if this.st().accept(TokenKind::OP_SEMICOLON)? {
            return Self::finish_specifiers_only(
                this,
                context,
                specifiers,
                specs,
                info,
                start,
                first_token,
            );
        }
        if context != DeclContext::Class && this.at_structured_binding()? {
            return Self::parse_structured_binding(
                this,
                specifiers,
                info,
                start,
                context,
                first_token,
            );
        }
        this.st().function_scope_.set(None);
        let attributes = Self::take_pending_attributes(&this);
        let mut first = this.st().tokens().unit_position() as u32;
        let list = DeclarationList {
            specifiers,
            info,
            attributes,
            location: start,
        };
        if context == DeclContext::Class && this.st().at(TokenKind::OP_COLON, 0)? {
            return this.cells().init_declarators_.with_records(|declarators| {
                Self::parse_bit_field_rest(this.rb(), &list, declarators, first, None)
            });
        }
        let saved_friend = this.st().friend_declarator_.get();
        this.st().friend_declarator_.set(info.has_friend);
        let mode = if context == DeclContext::CParameter {
            DeclaratorMode::Parameter
        } else {
            DeclaratorMode::Named
        };
        let first_declarator = if this.st().c_source_ {
            G::parse_declarator_c(this.rb(), mode)?
        } else {
            G::parse_declarator(this.rb(), mode)?.map(|d| (d, Vec::new()))
        };
        this.st().friend_declarator_.set(saved_friend);
        let Some((mut declarator, lists)) = first_declarator else {
            return Ok(None);
        };
        if !Self::validate_first_declarator(
            this.rb(),
            context,
            specs,
            info.c_auto_type,
            declarator,
        )? {
            return Ok(None);
        }
        if this.st().c_source_
            && is_function_declarator(Some(declarator))
            && !Self::parse_c_parameter_declarations(this.rb(), declarator, lists)?
        {
            return Ok(None);
        }
        if is_function_declarator(Some(declarator))
            && Self::at_function_body_start(this.rb(), false)?
        {
            if this.st().c_source_ && context == DeclContext::Class {
                this.st().fail()?;
                return Ok(None);
            }
            let mut function = Self::node::<FunctionDecl>(&this, DeclKind::Function, start)?;
            function.set_list(|d| &d.specifiers, specifiers);
            function.set_ref(|d| &d.attributes, attributes);
            function.set_ref(|d| &d.declarator, Some(declarator));
            // The body starts zeroed (C++ `function->body = {}`).
            // parse_declarator set the scope of a function declarator (C++
            // dereferences it).
            let scope = this.st().function_scope_.get().must();
            Self::declare_declarator(&mut this, declarator, info)?;
            this.st().pending_template_.set(false);
            if let Some(visibility) = Self::namespace_visibility(&mut this, context, first_token) {
                function.set(|d| &d.base_.pragma_visibility, visibility);
            }
            let (function, body) = function.publish_late(|d| &d.body);
            if context == DeclContext::Class {
                if !Self::defer_function_body(this.rb(), body, false, scope)? {
                    return Ok(None);
                }
                return Ok(Some(function.upcast()));
            }
            let saved = this.st().scopes().enter(scope);
            let parsed = G::parse_function_body(this.rb(), &body, false)?;
            this.st().scopes().set_current(saved);
            return Ok(if parsed {
                Some(function.upcast())
            } else {
                None
            });
        }
        if omitted_specifiers {
            this.require_gnu_c_extension(
                start,
                c"a declaration without specifiers requires a function definition in ISO C90",
            )?;
        }
        this.cells().init_declarators_.with_records(
            |declarators| -> Result<Option<Node<'s, Decl>>, ParserFailure<E>> {
                loop {
                    if context == DeclContext::Class && this.st().at(TokenKind::OP_COLON, 0)? {
                        return Self::parse_bit_field_rest(
                            this.rb(),
                            &list,
                            declarators,
                            first,
                            Some(declarator),
                        );
                    }
                    if !info.c_auto_type || info.c_auto_storage {
                        Self::declare_declarator(&mut this, declarator, info)?;
                    }
                    let mut initializer = None;
                    if this.st().at(TokenKind::OP_ASS, 0)?
                        || this.st().at(TokenKind::OP_LBRACE, 0)?
                        || this.st().at(TokenKind::OP_LPAREN, 0)?
                    {
                        initializer = Self::parse_declarator_initializer(&mut this, context)?;
                        if initializer.is_none() {
                            return Ok(None);
                        }
                    }
                    let end_token = this.st().tokens().unit_position() as u32;
                    if info.c_auto_type {
                        // An assignment initializer holds its expression
                        // (C++ dereferences it).
                        let assigned = initializer.is_some_and(|initializer| {
                            initializer.kind == InitializerKind::Assign
                                && initializer.expression.get().must().kind != ExprKind::BracedInit
                        });
                        if !assigned {
                            return Err(ParseTokenFailure::Parse(ParseError::new(
                                declarator.location,
                                c"an inferred C type requires an expression initializer",
                            )?)
                            .into());
                        }
                        if this.st().at(TokenKind::OP_COMMA, 0)? {
                            let location = this.st().location()?;
                            return Err(ParseTokenFailure::Parse(ParseError::new(
                                location,
                                c"an inferred C type requires a single declarator",
                            )?)
                            .into());
                        }
                        if !info.c_auto_storage {
                            Self::declare_declarator(&mut this, declarator, info)?;
                        }
                    }
                    let mut current = DraftVal::<InitDeclarator>::zeroed();
                    current.set_ref(|c| &c.declarator, Some(declarator));
                    current.set_ref(|c| &c.initializer, initializer);
                    current.set(|c| &c.first_token, first);
                    current.set(|c| &c.end_token, end_token);
                    declarators.push(current)?;
                    if !this.st().accept(TokenKind::OP_COMMA)? {
                        break;
                    }
                    first = this.st().tokens().unit_position() as u32;
                    if context == DeclContext::Class && this.st().at(TokenKind::OP_COLON, 0)? {
                        return Self::parse_bit_field_rest(
                            this.rb(),
                            &list,
                            declarators,
                            first,
                            None,
                        );
                    }
                    this.st().friend_declarator_.set(info.has_friend);
                    let next = G::parse_declarator(this.rb(), DeclaratorMode::Named)?;
                    this.st().friend_declarator_.set(saved_friend);
                    let Some(next) = next else {
                        return Ok(None);
                    };
                    declarator = next;
                }
                if !this.st().expect(TokenKind::OP_SEMICOLON)? {
                    return Ok(None);
                }
                let mut decl = Self::node::<SimpleDecl>(&this, DeclKind::Simple, start)?;
                decl.set_list(|d| &d.specifiers, specifiers);
                decl.set_ref(|d| &d.attributes, attributes);
                let taken = declarators.take(&mut this.arena())?;
                decl.set_list(|d| &d.declarators, taken);
                if let Some(visibility) =
                    Self::namespace_visibility(&mut this, context, first_token)
                {
                    decl.set(|d| &d.base_.pragma_visibility, visibility);
                }
                Ok(Some(decl.publish().upcast()))
            },
        )
    }

    fn validate_first_declarator<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        context: DeclContext,
        specs: &'s [DeclSpecifier],
        c_auto_type: bool,
        declarator: RefNode<'s, Declarator>,
    ) -> Result<bool, ParserFailure<E>> {
        if c_auto_type {
            let mut part = Some(declarator);
            while let Some(at) = part {
                if !at.pointers.is_empty() || !at.suffixes.is_empty() {
                    return Err(ParseTokenFailure::Parse(ParseError::new(
                        declarator.location,
                        c"an inferred C type requires an identifier declarator",
                    )?)
                    .into());
                }
                part = at.get().nested.get();
            }
        }
        if context == DeclContext::Block && declarator.nested.get().is_some() {
            let mut leading_auto = false;
            for specifier in specs {
                leading_auto = leading_auto
                    || (specifier.kind == DeclSpecKind::Keyword
                        && specifier.keyword == TokenKind::KW_AUTO);
            }
            let mut part = Some(declarator);
            while !leading_auto && let Some(at) = part {
                for suffix in at.get().suffixes.iter() {
                    for qualifier in suffix.qualifiers.iter() {
                        if qualifier.kind == FunctionQualifierKind::TrailingReturn {
                            this.st().fail()?;
                            return Ok(false);
                        }
                    }
                }
                part = at.get().nested.get();
            }
        }

        Ok(true)
    }

    fn finish_specifiers_only<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        context: DeclContext,
        specifiers: ArenaSlice<'s, DeclSpecifier>,
        specs: &'s [DeclSpecifier],
        info: &SpecifierInfo<'a, Linked<'s>>,
        start: u32,
        first_token: u64,
    ) -> Result<Option<Node<'s, Decl>>, ParserFailure<E>> {
        // A class specifier's record (C++ dereferences it).
        if let [only] = specs
            && only.kind == DeclSpecKind::Class
            && only.class_specifier().must().name.get().is_none()
            && let Some(type_scope) = info.type_scope
        {
            let scope = this.st().declaration_scope();
            this.st().scopes().add_new_edge(scope, type_scope)?;
        }
        if !this.st().c_source_
            && Self::pending_attributes(&this).is_some()
            && let [only] = specs
            && only.kind == DeclSpecKind::Enum
        {
            let mut link = Self::pending_link(&this);
            while let Some(attribute) = Self::link_value(&this, &link) {
                if attribute.kind == AttributeKind::Alignas && !attribute.gnu {
                    Self::store_link(&this, &link, Self::attribute_next(&this, attribute))?;
                    let e = only.enum_specifier().must();
                    Self::store_attribute_next(&this, attribute, e.get().attributes.get())?;
                    // This enum was allocated in the decl-specifier sequence.
                    this.late_record(e)
                        .must()
                        .fill_ref(|e| &e.attributes, Some(attribute));
                } else {
                    link = AttributeLink::next_of(attribute);
                }
            }
        }
        let member_enum = context == DeclContext::Class
            && specs
                .first()
                .is_some_and(|first| first.kind == DeclSpecKind::Enum);
        let mut keep_attributes = false;
        let mut attribute = Self::pending_attributes(&this);
        while let Some(at) = attribute
            && !keep_attributes
        {
            keep_attributes = at.on_class
                || (this.st().c_source_ && at.kind == AttributeKind::Alignas && !at.gnu);
            attribute = Self::attribute_next(&this, at);
        }
        if let [only] = specs
            && only.kind != DeclSpecKind::Keyword
            && only.kind != DeclSpecKind::Name
            && only.kind != DeclSpecKind::Decltype
            && !member_enum
            && !keep_attributes
        {
            if only.kind == DeclSpecKind::Enum {
                let mut decl = Self::node::<EnumDecl>(&this, DeclKind::Enum, start)?;
                decl.set_ref(|d| &d.enum_specifier, only.enum_specifier());
                if let Some(visibility) =
                    Self::namespace_visibility(&mut this, context, first_token)
                {
                    decl.set(|d| &d.base_.pragma_visibility, visibility);
                }
                return Ok(Some(decl.publish().upcast()));
            }
            let mut decl = Self::node::<ClassDecl>(&this, DeclKind::Class, start)?;
            *decl.sub_mut(|d| &d.specifier) = DraftVal::copy_of(only);
            if let Some(visibility) = Self::namespace_visibility(&mut this, context, first_token) {
                decl.set(|d| &d.base_.pragma_visibility, visibility);
            }
            return Ok(Some(decl.publish().upcast()));
        }
        let mut decl = Self::node::<SimpleDecl>(&this, DeclKind::Simple, start)?;
        decl.set_list(|d| &d.specifiers, specifiers);
        decl.set_ref(|d| &d.attributes, Self::take_pending_attributes(&this));
        if let Some(visibility) = Self::namespace_visibility(&mut this, context, first_token) {
            decl.set(|d| &d.base_.pragma_visibility, visibility);
        }
        Ok(Some(decl.publish().upcast()))
    }

    /// The initializer of an init-declarator (C++
    /// parse_declarator_initializer), read in the scope of the class a
    /// qualified declarator names (`declarator_member_of_`) and outside the
    /// template being declared. The C++ stores it in `init.initializer` and
    /// returns whether there is one; its callers drop `init` on false, so
    /// the out-member is the result here (none for false).
    fn parse_declarator_initializer<'s>(
        this: &mut Ps<'_, 's, 'a, E>,
        context: DeclContext,
    ) -> Result<Option<RefNode<'s, Initializer>>, ParserFailure<E>> {
        if this.st().c_source_ && context == DeclContext::Class {
            this.st().fail()?;
            return Ok(None);
        }
        let saved_template = this.st().pending_template_.get();
        this.st().pending_template_.set(false);
        let outer = match this.st().declarator_member_of_.get() {
            Some(member_of) => {
                let member_scope = Self::member_lookup_scope(this, member_of)?;
                Some(this.st().scopes().enter(member_scope))
            }
            None => None,
        };
        let initializer = Self::parse_initializer(this.rb(), true)?;
        if let Some(outer) = outer {
            this.st().scopes().set_current(outer);
        }
        this.st().pending_template_.set(saved_template);
        Ok(initializer)
    }

    /// The GNU attributes following a width attach to the declarator.
    /// For an unnamed bit-field the C++ allocates an abstract declarator
    /// only when it kept an attribute. The initializer test uses the
    /// original declarator in either case.
    fn parse_bit_field_width<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        declarator: &mut Option<RefNode<'s, Declarator>>,
        initializer: &mut Option<RefNode<'s, Initializer>>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>> {
        let original = *declarator;
        if original.is_some() {
            let mut parts = original;
            while let Some(part) = parts {
                let mut attributes = part.get().attributes.get();
                while let Some(attribute) = attributes {
                    if !attribute.standard
                        && (attribute.kind == AttributeKind::Packed
                            || (attribute.kind == AttributeKind::Alignas && attribute.gnu))
                    {
                        return Err(ParseTokenFailure::Parse(ParseError::new(
                            attribute.location,
                            c"a GNU bit-field attribute before the width",
                        )?)
                        .into());
                    }
                    attributes = Self::attribute_next(&this, attribute);
                }
                parts = part.get().nested.get();
            }
            if let Some(name) = declarator_name(original)
                && !name.qualified()
                && name.last_component().kind == NameComponentKind::Identifier
            {
                let current = this.st().scopes().current();
                this.st().scopes().declare_ident(
                    current,
                    name.last_component().identifier().must(),
                    NameBinding::with_category(NameCategory::Value, false, None, false, false),
                )?;
            }
        }
        let Some(width) = G::parse_conditional_expression(this.rb())? else {
            return Ok(None);
        };
        let (token, identifier) = this.st().tokens().tok_ident(0)?;
        if token.is_identifier()
            && this.st().gnu_names_.kind(identifier.must()) == GnuNames::kAttribute
        {
            let mut attributes = match original {
                Some(d) => match d.get().attributes.get() {
                    Some(head) => Self::tail_chain(&this, &Self::link_end_of(&this, head))?,
                    None => {
                        // This declarator was allocated while reading the
                        // current member, in the enclosing parse region.
                        let member = this.late_record(d).must().member_fill(|d| &d.attributes);
                        AttributeChain::new().into_member(member)
                    }
                },
                None => AttributeChain::new(),
            };
            if this.st().at_attribute(0)?
                && !G::collect_attribute_specifiers(
                    this.rb(),
                    &mut attributes,
                    None,
                    CAlignment::Forbidden,
                )?
            {
                return Ok(None);
            }
            if original.is_none()
                && let Some(head) = attributes.head()
            {
                let mut unnamed = Self::draft::<Declarator>(&this)?;
                unnamed.set(|d| &d.r#abstract, true);
                unnamed.set(|d| &d.location, head.location);
                unnamed.set_ref_cell(|d| &d.attributes, Some(head));
                *declarator = Some(unnamed.publish_ref());
            }
        }
        if !this.st().c_source_
            && original.is_some()
            && (this.st().at(TokenKind::OP_ASS, 0)? || this.st().at(TokenKind::OP_LBRACE, 0)?)
        {
            if !this.st().cxx20_ {
                let location = this.st().location()?;
                this.require_cxx_extension(
                    location,
                    20,
                    c"a bit-field default member initializer requires C++20",
                    true,
                )?;
            }
            *initializer = Self::parse_initializer(this.rb(), false)?;
            if initializer.is_none() {
                return Ok(None);
            }
        }
        Ok(Some(width))
    }

    /// A member declaration with a bit-field after its first declarator
    /// (C++ parse_bit_field_rest), at a `:`: each init-declarator with its
    /// width or its initializer, then the BitFieldDecl over `list`. The
    /// C++ `current` record is its parts here (`first_token`, `declarator`:
    /// a draft's links are write-only); `declarators` is the caller's
    /// frame.
    fn parse_bit_field_rest<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        list: &DeclarationList<'_, 'a, Linked<'s>>,
        declarators: &mut RecordFrame<'_, 's, InitDeclarator>,
        first_token: u32,
        declarator: Option<RefNode<'s, Declarator>>,
    ) -> Result<Option<Node<'s, Decl>>, ParserFailure<E>> {
        this.cells().bit_fields_.with_records(
            |widths| -> Result<Option<Node<'s, Decl>>, ParserFailure<E>> {
                let saved_friend = this.st().friend_declarator_.get();
                let mut first_token = first_token;
                let mut declarator = declarator;
                loop {
                    let mut initializer = None;
                    if this.st().accept(TokenKind::OP_COLON)? {
                        let Some(width) = Self::parse_bit_field_width(
                            this.rb(),
                            &mut declarator,
                            &mut initializer,
                        )?
                        else {
                            return Ok(None);
                        };
                        let mut entry = DraftVal::<BitFieldWidth>::zeroed();
                        entry.set(|w| &w.index, declarators.size());
                        entry.set_child(|w| &w.width, Some(width));
                        widths.push(entry)?;
                    } else {
                        // C++ declare_declarator on `current.declarator`
                        // (it returns at once for none).
                        if let Some(declarator) = declarator {
                            Self::declare_declarator(&mut this, declarator, list.info)?;
                        }
                        if this.st().at(TokenKind::OP_ASS, 0)?
                            || this.st().at(TokenKind::OP_LBRACE, 0)?
                            || this.st().at(TokenKind::OP_LPAREN, 0)?
                        {
                            initializer =
                                Self::parse_declarator_initializer(&mut this, DeclContext::Class)?;
                            if initializer.is_none() {
                                return Ok(None);
                            }
                        }
                    }
                    let end_token = this.st().tokens().unit_position() as u32;
                    let mut current = DraftVal::<InitDeclarator>::zeroed();
                    current.set_ref(|c| &c.declarator, declarator);
                    current.set_ref(|c| &c.initializer, initializer);
                    current.set(|c| &c.first_token, first_token);
                    current.set(|c| &c.end_token, end_token);
                    declarators.push(current)?;
                    if !this.st().accept(TokenKind::OP_COMMA)? {
                        break;
                    }
                    first_token = this.st().tokens().unit_position() as u32;
                    declarator = None;
                    if !this.st().at(TokenKind::OP_COLON, 0)? {
                        this.st().friend_declarator_.set(list.info.has_friend);
                        declarator = G::parse_declarator(this.rb(), DeclaratorMode::Named)?;
                        this.st().friend_declarator_.set(saved_friend);
                        if declarator.is_none() {
                            return Ok(None);
                        }
                    }
                }
                if !this.st().expect(TokenKind::OP_SEMICOLON)? {
                    return Ok(None);
                }
                let mut decl =
                    Self::node::<BitFieldDecl>(&this, DeclKind::BitField, list.location)?;
                let simple = decl.sub_mut(|d| &d.base_);
                simple.set_list(|d| &d.specifiers, list.specifiers);
                simple.set_ref(|d| &d.attributes, list.attributes);
                let taken = declarators.take(&mut this.arena())?;
                decl.sub_mut(|d| &d.base_)
                    .set_list(|d| &d.declarators, taken);
                let taken = widths.take(&mut this.arena())?;
                decl.set_list(|d| &d.widths, taken);
                Ok(Some(decl.publish().upcast().upcast()))
            },
        )
    }

    /// `template <parameters> [requires constraint] declaration`. The
    /// template head is the declaration's parameter list while the
    /// declaration is parsed (`with_template_head`, put back on every exit,
    /// as the C++ guard). `pending_template_` and the scope are set back by
    /// hand on the ordinary path only, as in the C++.
    #[inline(never)]
    pub(super) fn parse_template_declaration<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        context: DeclContext,
    ) -> Result<Option<Node<'s, Decl>>, ParserFailure<E>> {
        let start = this.st().location()?;
        if !this.st().expect(TokenKind::KW_TEMPLATE)? {
            return Ok(None);
        }
        let enclosing = this.st().scopes().current();
        this.st().scopes().push_unnamed(ScopeKind::Template)?;
        let Some(parameters) = Self::parse_template_parameter_clause(this.rb())? else {
            return Ok(None);
        };
        if this.st().accept(TokenKind::KW_REQUIRES)? {
            let mut constrained =
                Self::node::<ConstrainedTemplateDecl>(&this, DeclKind::ConstrainedTemplate, start)?;
            let constraint = Self::parse_constraint_expression(this.rb(), false)?;
            constrained.set_child(|d| &d.constraint, constraint);
            if constraint.is_none() {
                return Ok(None);
            }
            let declared = Self::parse_template_body(
                &mut this,
                constrained.sub_mut(|d| &d.base_),
                parameters,
                context,
                enclosing,
            )?;
            return Ok(declared.then(|| constrained.publish().upcast().upcast()));
        }
        let mut decl = Self::node::<TemplateDecl>(&this, DeclKind::Template, start)?;
        let declared =
            Self::parse_template_body(&mut this, &mut decl, parameters, context, enclosing)?;
        Ok(declared.then(|| decl.publish().upcast()))
    }

    /// The part of parse_template_declaration after the record is made (the
    /// two record types share it): whether a declaration was parsed.
    fn parse_template_body<'s>(
        this: &mut Ps<'_, 's, 'a, E>,
        decl: &mut DraftVal<'s, TemplateDecl>,
        parameters: RefNode<'s, TemplateParameterList>,
        context: DeclContext,
        enclosing: ScopeRef<'a>,
    ) -> Result<bool, ParserFailure<E>> {
        decl.set_ref(|d| &d.parameters, Some(parameters));
        this.st()
            .pending_template_
            .set(!parameters.parameters.empty());
        let declaration = Self::with_template_head(this, Some(parameters), |this| {
            Self::parse_declaration(this, context, None)
        })?;
        decl.set_child(|d| &d.declaration, declaration);
        this.st().pending_template_.set(false);
        this.st().scopes().set_current(enclosing);
        Ok(declaration.is_some())
    }

    /// `[extern] template declaration`.
    #[inline(never)]
    pub(super) fn parse_explicit_instantiation<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        context: DeclContext,
    ) -> Result<Option<Node<'s, Decl>>, ParserFailure<E>> {
        let location = this.st().location()?;
        let mut decl = Self::node::<ExplicitInstantiationDecl>(
            &this,
            DeclKind::ExplicitInstantiation,
            location,
        )?;
        let is_extern = this.st().accept(TokenKind::KW_EXTERN)?;
        decl.set(|d| &d.is_extern, is_extern);
        if !this.st().expect(TokenKind::KW_TEMPLATE)? {
            return Ok(None);
        }
        let declaration = Self::parse_declaration(this.rb(), context, None)?;
        decl.set_child(|d| &d.declaration, declaration);
        if declaration.is_none() {
            return Ok(None);
        }
        Ok(Some(decl.publish().upcast()))
    }

    /// `< parameter, .. >`. The record is requested first and left
    /// unpublished on failure (the C++ returns null and leaks it); `angle_` is
    /// put back on the ordinary path only, as in the C++.
    #[inline(never)]
    pub(super) fn parse_template_parameter_clause<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<RefNode<'s, TemplateParameterList>>, ParserFailure<E>> {
        let mut list = Self::draft::<TemplateParameterList>(&this)?;
        let location = this.st().location()?;
        list.set(|l| &l.location, location);
        if !this.st().expect(TokenKind::OP_LT)? {
            return Ok(None);
        }
        let saved_angle = this.st().angle_.get();
        this.st().angle_.set(true);
        let parsed = this.cells().template_params_.with_refs(
            |parameters| -> Result<bool, ParserFailure<E>> {
                let mut parsed = true;
                if !this.st().at_close_angle()? {
                    loop {
                        let Some(parameter) = Self::parse_template_parameter(this.rb())? else {
                            parsed = false;
                            break;
                        };
                        parameters.push(Some(parameter))?;
                        if !this.st().accept(TokenKind::OP_COMMA)? {
                            break;
                        }
                    }
                }
                this.st().angle_.set(saved_angle);
                if !parsed || !this.st().at_close_angle()? {
                    this.st().fail()?;
                    return Ok(false);
                }
                this.st().next();
                let parameters = parameters.take_opt_refs(&mut this.arena())?;
                list.set_opt_ref_list(|l| &l.parameters, parameters);
                Ok(true)
            },
        )?;
        Ok(parsed.then(|| list.publish_ref()))
    }

    /// `static_assert ( condition [, message] ) ;` (`_Static_assert` in C).
    /// The record is requested after the C11 check and left unpublished on
    /// failure (the C++ returns null and leaks it).
    #[inline(never)]
    pub(super) fn parse_static_assert<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Decl>>, ParserFailure<E>> {
        let keyword = this.st().tok(0)?;
        if this.st().c_source_ {
            this.require_c_extension_token(
                &keyword,
                CEdition::C11,
                c"_Static_assert is a C11 extension",
            )?;
        }
        let mut assertion =
            Self::node::<StaticAssertDecl>(&this, DeclKind::StaticAssert, keyword.location)?;
        assertion.set(|a| &a.has_message, false);
        assertion.set(|a| &a.user_defined_message, false);
        if !this.st().expect(TokenKind::KW_STATIC_ASSERT)?
            || !this.st().expect(TokenKind::OP_LPAREN)?
        {
            return Ok(None);
        }
        let condition = G::parse_assignment_expression(this.rb())?;
        assertion.set_child(|a| &a.condition, condition);
        if condition.is_none() {
            return Ok(None);
        }
        let mut has_message = false;
        if this.st().accept(TokenKind::OP_COMMA)? {
            if !this.st().tok(0)?.is_literal() || this.st().tok(0)?.flags & kStringLiteral == 0 {
                this.st().fail()?;
                return Ok(None);
            }
            has_message = true;
            assertion.set(|a| &a.has_message, true);
            let user_defined = this.st().tok(0)?.kind == ParseTokenKind::UserDefinedLiteral;
            assertion.set(|a| &a.user_defined_message, user_defined);
            let message = this.st().tokens().spelling_at(0)?;
            assertion.set_spelling(|a| &a.message, message);
            this.st().next();
        }
        if !this.st().expect(TokenKind::OP_RPAREN)? || !this.st().expect(TokenKind::OP_SEMICOLON)? {
            return Ok(None);
        }
        if !has_message {
            if this.st().c_source_ {
                this.require_c_extension_token(
                    &keyword,
                    CEdition::C23,
                    c"_Static_assert without a message is a C23 extension",
                )?;
            } else if !this.st().cxx17_ {
                // C++ `assertion->location` is the keyword's (make_kind).
                this.require_cxx_extension(
                    keyword.location,
                    17,
                    c"static_assert without a message is a C++17 extension",
                    true,
                )?;
            }
        }
        Ok(Some(assertion.publish().upcast()))
    }

    /// `[inline] namespace [name] { declarations }`, `namespace a::b::c { .. }`
    /// (C++17) or the alias `namespace name = qualified-name;`. The records
    /// are requested where the C++ makes them (the alias's before its target;
    /// a nested name's record, then its one-element list in the enclosing
    /// record, `reserve_array` where the C++ copies) and published innermost
    /// first once the body is read. The scope is set back on the ordinary
    /// path only, as in the C++.
    #[inline(never)]
    pub(super) fn parse_namespace<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Decl>>, ParserFailure<E>> {
        let start = this.st().location()?;
        let is_inline = this.st().accept(TokenKind::KW_INLINE)?;
        if !this.st().expect(TokenKind::KW_NAMESPACE)? {
            return Ok(None);
        }
        // C++ at_identifier(0) && at('=', 1), then tok(0).identifier: one
        // observation of the token.
        if let Some(name) = this.st().identifier_at(0)?
            && this.st().at(TokenKind::OP_ASS, 1)?
        {
            let mut alias =
                Self::node::<NamespaceAliasDecl>(&this, DeclKind::NamespaceAlias, start)?;
            alias.set_ident(|a| &a.name, Some(name));
            this.st().next();
            this.st().next();
            let mut info = <NameInfo<'a> as Zeroed>::ZEROED;
            let target = Self::parse_name_into(this.rb(), NameMode::Namespace, &mut info)?;
            alias.set_ref(|a| &a.target, target);
            if target.is_none() || !this.st().expect(TokenKind::OP_SEMICOLON)? {
                return Ok(None);
            }
            let current = this.st().scopes().current();
            this.st().scopes().declare_ident(
                current,
                name,
                NameBinding::with_category(
                    NameCategory::Namespace,
                    false,
                    info.scope,
                    false,
                    false,
                ),
            )?;
            return Ok(Some(alias.publish().upcast()));
        }
        let mut attributes = AttributeChain::new();
        if this.st().at_attribute(0)?
            && !G::collect_attribute_specifiers(
                this.rb(),
                &mut attributes,
                None,
                CAlignment::Forbidden,
            )?
        {
            return Ok(None);
        }
        let mut ns = Self::node::<NamespaceDecl>(&this, DeclKind::Namespace, start)?;
        ns.set(|n| &n.is_inline, is_inline);
        // C++ at_identifier(0), then tok(0).identifier.
        let name = this.st().identifier_at(0)?;
        if name.is_some() {
            this.st().next();
        }
        ns.set_ident(|n| &n.name, name);
        if this.st().at_attribute(0)?
            && !G::collect_attribute_specifiers(
                this.rb(),
                &mut attributes,
                None,
                CAlignment::Forbidden,
            )?
        {
            return Ok(None);
        }
        ns.set_ref(|n| &n.attributes, attributes.head());
        let enclosing = this.st().scopes().current();
        Self::enter_namespace(&mut this, name, is_inline)?;
        let Some(declarations) =
            Self::parse_namespace_rest(this, start, enclosing, name.is_some(), is_inline, true)?
        else {
            return Ok(None);
        };
        ns.set_opt_child_list(|n| &n.declarations, declarations);
        Ok(Some(ns.publish().upcast()))
    }

    /// The rest of parse_namespace after a namespace's record (the C++ loop
    /// over `::name`, one level per call, then the body in the innermost):
    /// the declarations of the record before it. `named` and `is_inline` are
    /// the outermost namespace's; `outermost` is the C++ `innermost == ns`.
    fn parse_namespace_rest<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        start: u32,
        enclosing: ScopeRef<'a>,
        named: bool,
        is_inline: bool,
        outermost: bool,
    ) -> Result<Option<ArenaSlice<'s, OptChild<Decl>>>, ParserFailure<E>> {
        if this.st().accept(TokenKind::OP_COLON2)? {
            if !named || is_inline || !this.st().at_identifier(0)? {
                this.st().fail()?;
                this.st().scopes().set_current(enclosing);
                return Ok(None);
            }
            if !this.st().cxx17_ && outermost {
                this.require_cxx_extension(
                    start,
                    17,
                    c"nested namespace definitions are a C++17 extension",
                    true,
                )?;
            }
            let location = this.st().location()?;
            let mut nested = Self::node::<NamespaceDecl>(&this, DeclKind::Namespace, location)?;
            // C++ tok(0).identifier (an identifier: checked above).
            let name = this.st().identifier_at(0)?;
            nested.set_ident(|n| &n.name, name);
            nested.set(|n| &n.is_inline, false);
            this.st().next();
            let mut list = this.arena().reserve_array::<OptChild<Decl>>(1)?;
            Self::enter_namespace(&mut this, name, false)?;
            let Some(declarations) =
                Self::parse_namespace_rest(this.rb(), start, enclosing, named, is_inline, false)?
            else {
                return Ok(None);
            };
            nested.set_opt_child_list(|n| &n.declarations, declarations);
            list.at(0).set_child(|x| x, Some(nested.publish().upcast()));
            return Ok(Some(list.publish()));
        }
        this.cells().decls_.with_nodes(
            |declarations| -> Result<Option<ArenaSlice<'s, OptChild<Decl>>>, ParserFailure<E>> {
                let parsed = this.st().expect(TokenKind::OP_LBRACE)?
                    && G::parse_declaration_seq(
                        this.rb(),
                        declarations,
                        true,
                        DeclContext::Namespace,
                    )?
                    && this.st().expect(TokenKind::OP_RBRACE)?;
                this.st().scopes().set_current(enclosing);
                if !parsed {
                    return Ok(None);
                }
                Ok(Some(declarations.take_opt_children(&mut this.arena())?))
            },
        )
    }

    /// Enters the scope of a namespace named `name` (none: unnamed), making
    /// it on first sight (C++ enter_namespace, which reads the record's name
    /// and inline flag: the values written into the unpublished record).
    fn enter_namespace<'s>(
        this: &mut Ps<'_, 's, 'a, E>,
        name: Option<&'a Identifier>,
        is_inline: bool,
    ) -> Result<(), ParserFailure<E>> {
        let enclosing = this.st().scopes().current();
        let key = match name {
            Some(name) => name,
            None => this.st().unnamed_namespace(),
        };
        let existing = this.st().scopes().own_ident(enclosing, key);
        let scope = if existing.category == NameCategory::Namespace
            && let Some(scope) = existing.scope
        {
            scope
        } else {
            let scope = this.st().scopes().push_named(ScopeKind::Namespace, name)?;
            this.st().scopes().set_current(enclosing);
            this.st().scopes().declare_ident(
                enclosing,
                key,
                NameBinding::with_category(
                    NameCategory::Namespace,
                    false,
                    Some(scope),
                    false,
                    false,
                ),
            )?;
            scope
        };
        if name.is_none() || is_inline {
            this.st().scopes().add_edge(enclosing, scope)?;
        }
        this.st().scopes().enter(scope);
        Ok(())
    }

    /// A using directive, a using-enum or alias declaration, or a list
    /// of using-declarators.
    #[inline(never)]
    pub(super) fn parse_using<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Decl>>, ParserFailure<E>> {
        let start = this.st().location()?;
        let is_template = this.st().pending_template_.get();
        this.st().pending_template_.set(false);
        if !this.st().expect(TokenKind::KW_USING)? {
            return Ok(None);
        }
        if this.st().accept(TokenKind::KW_NAMESPACE)? {
            // typename_keyword and if_exists stay false (the zeroed record).
            let mut directive = Self::node::<UsingDecl>(&this, DeclKind::UsingDirective, start)?;
            let mut info = <NameInfo<'a> as Zeroed>::ZEROED;
            let target = Self::parse_name_into(this.rb(), NameMode::Namespace, &mut info)?;
            directive.set_ref(|d| &d.target, target);
            if target.is_none() || !this.st().expect(TokenKind::OP_SEMICOLON)? {
                return Ok(None);
            }
            if info.category == NameCategory::Namespace
                && let Some(scope) = info.scope
            {
                let current = this.st().scopes().current();
                this.st().scopes().add_using_directive(current, scope)?;
            }
            return Ok(Some(directive.publish().upcast()));
        }
        if this.st().accept(TokenKind::KW_ENUM)? {
            if !this.st().cxx20_ || is_template {
                this.st().fail()?;
                return Ok(None);
            }
            let mut declaration =
                Self::node::<UsingDecl>(&this, DeclKind::UsingDeclaration, start)?;
            declaration.set(|d| &d.using_enum, true);
            let mut info = <NameInfo<'a> as Zeroed>::ZEROED;
            let target = Self::parse_name_into(this.rb(), NameMode::Type, &mut info)?;
            declaration.set_ref(|d| &d.target, target);
            if target.is_none_or(|target| {
                target.get().last_component().kind != NameComponentKind::Identifier
            }) || !this.st().expect(TokenKind::OP_SEMICOLON)?
            {
                return Ok(None);
            }
            if let Some(scope) = info.scope
                && scope.kind() == ScopeKind::Enum
            {
                let mut definition = Self::enum_definition(&this, scope);
                if definition.is_none()
                    && let Some(parent) = scope.parent.get()
                {
                    // NameScopes::own reads the name (name_scopes.cpp:575): an
                    // enum scope found by name has one.
                    let updated = this.st().scopes().own_ident(parent, scope.name.must());
                    if let Some(updated_scope) = updated.scope
                        && updated_scope.kind() == ScopeKind::Enum
                    {
                        definition = Self::enum_definition(&this, updated_scope);
                    }
                }
                if let Some(definition) = definition {
                    for member in &definition.enumerators {
                        let current = this.st().scopes().current();
                        // NameScopes::declare reads the name: an enumerator
                        // has one.
                        this.st().scopes().declare_ident(
                            current,
                            member.name.get().must(),
                            NameBinding::with_category(
                                NameCategory::Value,
                                false,
                                None,
                                false,
                                false,
                            ),
                        )?;
                    }
                }
            }
            return Ok(Some(declaration.publish().upcast()));
        }
        // C++ at_identifier(0), then tok(0).identifier after the record is
        // made: one observation of the token.
        if let Some(name) = this.st().identifier_at(0)?
            && (this.st().at(TokenKind::OP_ASS, 1)? || this.st().at_attribute(1)?)
        {
            let mut alias = Self::node::<AliasDecl>(&this, DeclKind::Alias, start)?;
            alias.set_ident(|a| &a.name, Some(name));
            this.st().next();
            let mut attributes = AttributeChain::new();
            if (this.st().at_attribute(0)?
                && !G::collect_attribute_specifiers(
                    this.rb(),
                    &mut attributes,
                    None,
                    CAlignment::Forbidden,
                )?)
                || !this.st().expect(TokenKind::OP_ASS)?
            {
                return Ok(None);
            }
            alias.set_ref(|a| &a.attributes, attributes.head());
            let mut type_info = SpecifierInfo::<'a, Linked<'s>>::ZEROED;
            let ty = G::parse_type_id_specified(
                this.rb(),
                DeclaratorMode::Abstract,
                true,
                Some(&mut type_info),
                TypeIdContext::General,
            )?;
            alias.set_ref(|a| &a.r#type, ty);
            let Some(ty) = ty else {
                return Ok(None);
            };
            if !this.st().expect(TokenKind::OP_SEMICOLON)? {
                return Ok(None);
            }
            if !attributes.is_empty() {
                this.cells()
                    .specs_
                    .with_records(|specifiers| -> Result<(), BadAlloc> {
                        for source in ty.get().specifiers.iter() {
                            specifiers.push(DraftVal::copy_of(source))?;
                        }
                        let written = specifiers.size();
                        Self::type_attributes(&this, &mut attributes, None, specifiers)?;
                        if specifiers.size() != written {
                            // Mark only the added modes before publishing the
                            // replacement list. No caller observes it in between.
                            for i in written..specifiers.size() {
                                specifiers.update_at(i, |specifier| {
                                    if specifier.kind == DeclSpecKind::Mode {
                                        specifier.update_tagged_head(
                                            |s| &s.head,
                                            |h| h.keyword = TokenKind::KW_USING,
                                        );
                                    }
                                });
                            }
                            let added = specifiers.take(&mut this.arena())?;
                            this.late_record(ty)
                                .must()
                                .fill_list(|ty| &ty.specifiers, added);
                        }
                        Ok(())
                    })?;
            }
            let mut binding = NameBinding::with_category(
                if is_template {
                    NameCategory::TypeTemplate
                } else {
                    NameCategory::Type
                },
                false,
                if is_template && type_info.type_template_member {
                    None
                } else {
                    this.st().type_id_scope_.get()
                },
                false,
                false,
            );
            Self::note_type_name(&mut this, &type_info, &mut binding, is_template);
            if !is_template {
                binding.alternatives = this.st().type_id_record_.get();
            }
            let scope = this.st().declaration_scope();
            this.st().scopes().declare_ident(scope, name, binding)?;
            return Ok(Some(alias.publish().upcast()));
        }
        let Some(first) = Self::parse_using_declarator(&mut this, start)? else {
            return Ok(None);
        };
        // The C++ links each declarator into the one before it after both
        // are made (`last->following = following`); here each is published
        // once the next is linked, from the last one. A list (C++17) keeps
        // the later declarators in a vector.
        let mut rest = Vec::new();
        while this.st().at(TokenKind::OP_COMMA, 0)? {
            if !this.st().cxx17_ {
                let location = this.st().location()?;
                this.require_cxx_extension(
                    location,
                    17,
                    c"a list of using-declarators requires C++17",
                    true,
                )?;
            }
            this.st().next();
            let location = this.st().location()?;
            let Some(following) = Self::parse_using_declarator(&mut this, location)? else {
                return Ok(None);
            };
            vector::push(&mut rest, following)?;
        }
        if !this.st().expect(TokenKind::OP_SEMICOLON)? {
            return Ok(None);
        }
        let mut following = None;
        while let Some(mut declaration) = rest.pop() {
            declaration.set_child(|d| &d.following, following);
            following = Some(declaration.publish());
        }
        let mut first = first;
        first.set_child(|d| &d.following, following);
        Ok(Some(first.publish().upcast()))
    }

    /// One using-declarator (C++ parse_using_declarator): `[typename] name
    /// [...] [attributes]`; its last identifier is declared in the current
    /// scope with the category the name's lookup found. The record is a
    /// draft: the caller links the next declarator into it before it is
    /// published.
    fn parse_using_declarator<'s>(
        this: &mut Ps<'_, 's, 'a, E>,
        start: u32,
    ) -> Result<Option<Kinded<'s, UsingDecl>>, ParserFailure<E>> {
        let mut declaration = Self::node::<UsingDecl>(this, DeclKind::UsingDeclaration, start)?;
        let typename_keyword = this.st().accept(TokenKind::KW_TYPENAME)?;
        declaration.set(|d| &d.typename_keyword, typename_keyword);
        let mut info = <NameInfo<'a> as Zeroed>::ZEROED;
        let target = Self::parse_name_into(this.rb(), NameMode::Declarator, &mut info)?;
        declaration.set_ref(|d| &d.target, target);
        let pack = this.st().accept(TokenKind::OP_DOTS)?;
        declaration.set(|d| &d.pack, pack);
        let Some(target) = target else {
            return Ok(None);
        };
        // C++ collect_attributes(&attributes, nullptr, CAlignment::Forbidden).
        let mut attributes = AttributeChain::new();
        if this.st().at_attribute(0)?
            && !G::collect_attribute_specifiers(
                this.rb(),
                &mut attributes,
                None,
                CAlignment::Forbidden,
            )?
        {
            return Ok(None);
        }
        // A walk over the attributes collected just now (a chain of this
        // call's, not a caller's).
        let mut if_exists = false;
        let mut attribute = attributes.head();
        while let Some(at) = attribute {
            if_exists = if_exists || at.get().kind == AttributeKind::UsingIfExists;
            attribute = Self::attribute_next(this, at);
        }
        declaration.set(|d| &d.if_exists, if_exists);
        let last = target.get().last_component();
        if last.kind == NameComponentKind::Identifier {
            let mut binding =
                NameBinding::with_category(info.category, false, info.scope, false, false);
            if info.specialization && binding.scope.is_some() {
                binding.flags |= NameBinding::kSpecialization;
            }
            if typename_keyword && binding.category == NameCategory::None {
                binding.category = NameCategory::Type;
            }
            if binding.category != NameCategory::None {
                let current = this.st().scopes().current();
                // An identifier component holds its identifier (the C++
                // dereferences it in declare).
                this.st()
                    .scopes()
                    .declare_ident(current, last.identifier().must(), binding)?;
            }
        }
        Ok(Some(declaration))
    }

    /// `extern "language" declaration` or `extern "language" { declarations }`.
    #[inline(never)]
    pub(super) fn parse_linkage_specification<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        context: DeclContext,
    ) -> Result<Option<Node<'s, Decl>>, ParserFailure<E>> {
        if this.st().c_source_ {
            this.st().fail()?;
            return Ok(None);
        }
        let location = this.st().location()?;
        let mut linkage = Self::node::<LinkageDecl>(&this, DeclKind::Linkage, location)?;
        this.st().next();
        if this.st().tok(0)?.kind == ParseTokenKind::UserDefinedLiteral {
            this.st().fail()?;
            return Ok(None);
        }
        // C++ `literal.text + 1`, length `length - 2` (0 below 2): a string
        // literal token here, so at least `""`.
        let literal = this.st().tokens().spelling_at(0)?;
        let language = literal
            .get(1..literal.len().saturating_sub(1).max(1))
            .unwrap_or_default();
        linkage.set_spelling(|l| &l.language, language);
        this.st().next();
        let parsed =
            this.cells()
                .decls_
                .with_nodes(|declarations| -> Result<bool, ParserFailure<E>> {
                    let braced = this.st().accept(TokenKind::OP_LBRACE)?;
                    linkage.set(|l| &l.braced, braced);
                    if braced {
                        if !G::parse_declaration_seq(this.rb(), declarations, true, context)?
                            || !this.st().expect(TokenKind::OP_RBRACE)?
                        {
                            return Ok(false);
                        }
                    } else {
                        let decl = Self::parse_declaration(this.rb(), context, None)?;
                        if decl.is_none() {
                            return Ok(false);
                        }
                        declarations.push(decl)?;
                    }
                    let declarations = declarations.take_opt_children(&mut this.arena())?;
                    linkage.set_opt_child_list(|l| &l.declarations, declarations);
                    Ok(true)
                })?;
        Ok(parsed.then(|| linkage.publish().upcast()))
    }

    /// One template parameter: a template template parameter, a type
    /// parameter (`class`/`typename`, or a type constraint not followed by a
    /// placeholder) or a non-type parameter. The record is requested first
    /// and left unpublished on failure (the C++ returns null and leaks it);
    /// the scope is set back on the ordinary path only, as in the C++.
    #[inline(never)]
    pub(super) fn parse_template_parameter<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<RefNode<'s, TemplateParameter>>, ParserFailure<E>> {
        let mut parameter = Self::draft::<TemplateParameter>(&this)?;
        let location = this.st().location()?;
        parameter.set(|p| &p.location, location);
        if this.st().at(TokenKind::KW_TEMPLATE, 0)? {
            parameter.set(|p| &p.kind, TemplateParameterKind::Template);
            this.st().next();
            let enclosing = this.st().scopes().current();
            this.st().scopes().push_unnamed(ScopeKind::Template)?;
            let parameters = Self::parse_template_parameter_clause(this.rb())?;
            parameter.set_ref(|p| &p.parameters, parameters);
            this.st().scopes().set_current(enclosing);
            if parameters.is_none() {
                return Ok(None);
            }
            if !this.st().at(TokenKind::KW_CLASS, 0)? && !this.st().at(TokenKind::KW_TYPENAME, 0)? {
                this.st().fail()?;
                return Ok(None);
            }
            let key = this.st().tok(0)?.simple;
            parameter.set(|p| &p.key, key);
            this.st().next();
            let pack = this.st().accept(TokenKind::OP_DOTS)?;
            parameter.set(|p| &p.pack, pack);
            let name = this.st().identifier_at(0)?;
            if name.is_some() {
                parameter.set_ident(|p| &p.name, name);
                this.st().next();
            }
            if this.st().accept(TokenKind::OP_ASS)? {
                let default_type = G::parse_type_id(
                    this.rb(),
                    DeclaratorMode::Abstract,
                    true,
                    TypeIdContext::General,
                )?;
                parameter.set_ref(|p| &p.default_type, default_type);
                if default_type.is_none() {
                    return Ok(None);
                }
            }
            if let Some(name) = name {
                let current = this.st().scopes().current();
                this.st().scopes().declare_ident(
                    current,
                    name,
                    NameBinding::with_category(NameCategory::TypeTemplate, pack, None, true, false),
                )?;
            }
            return Ok(Some(parameter.publish_ref()));
        }
        let type_key =
            this.st().at(TokenKind::KW_CLASS, 0)? || this.st().at(TokenKind::KW_TYPENAME, 0)?;
        let constraint = if type_key {
            None
        } else {
            Self::parse_type_constraint(this.rb())?
        };
        let constrained_value =
            constraint.is_some() && Self::at_constrained_placeholder(this.rb())?;
        let type_parameter = (constraint.is_some() && !constrained_value)
            || type_key
                && (this.st().at(TokenKind::OP_DOTS, 1)?
                    || this.st().at(TokenKind::OP_COMMA, 1)?
                    || this.st().at(TokenKind::OP_GT, 1)?
                    || this.st().at(TokenKind::OP_ASS, 1)?
                    || (this.st().at_identifier(1)?
                        && (this.st().at(TokenKind::OP_COMMA, 2)?
                            || this.st().at(TokenKind::OP_GT, 2)?
                            || this.st().at(TokenKind::OP_ASS, 2)?)));
        if type_parameter {
            match constraint {
                None => {
                    parameter.set(|p| &p.kind, TemplateParameterKind::Type);
                    let key = this.st().tok(0)?.simple;
                    parameter.set(|p| &p.key, key);
                    this.st().next();
                }
                Some(constraint) => {
                    parameter.set(|p| &p.kind, TemplateParameterKind::ConstrainedType);
                    parameter.set(|p| &p.key, TokenKind::KW_TYPENAME);
                    let mut specifier = DraftVal::<DeclSpecifier>::zeroed();
                    specifier.update_tagged_head(
                        |s| &s.head,
                        |h| {
                            h.kind = DeclSpecKind::Name;
                            h.location = constraint.location;
                        },
                    );
                    specifier.set_tagged_r1(|s| &s.head, Some(constraint));
                    let specifiers = this.arena().copy_drafts([specifier])?;
                    parameter.set_list(|p| &p.specifiers, specifiers);
                }
            }
            let pack = this.st().accept(TokenKind::OP_DOTS)?;
            parameter.set(|p| &p.pack, pack);
            let name = this.st().identifier_at(0)?;
            if name.is_some() {
                parameter.set_ident(|p| &p.name, name);
                this.st().next();
            }
            if this.st().accept(TokenKind::OP_ASS)? {
                let default_type = G::parse_type_id(
                    this.rb(),
                    DeclaratorMode::Abstract,
                    true,
                    TypeIdContext::General,
                )?;
                parameter.set_ref(|p| &p.default_type, default_type);
                if default_type.is_none() {
                    return Ok(None);
                }
            }
            if let Some(name) = name {
                let current = this.st().scopes().current();
                this.st().scopes().declare_ident(
                    current,
                    name,
                    NameBinding::with_category(NameCategory::Type, pack, None, true, false),
                )?;
            }
            return Ok(Some(parameter.publish_ref()));
        }
        parameter.set(|p| &p.kind, TemplateParameterKind::NonType);
        let mut info = SpecifierInfo::<'a, Linked<'s>>::ZEROED;
        let parsed =
            this.cells()
                .specs_
                .with_records(|specifiers| -> Result<bool, ParserFailure<E>> {
                    if let Some(constraint) = constraint.filter(|_| constrained_value) {
                        let mut specifier = DraftVal::<DeclSpecifier>::zeroed();
                        specifier
                            .update_tagged_head(|s| &s.head, |h| h.location = constraint.location);
                        Self::constrained_placeholder(this.rb(), &mut specifier)?;
                        specifier.set_tagged_r1(|s| &s.head, Some(constraint));
                        specifiers.push(specifier)?;
                        info.has_type = true;
                        let saved_definite = this.st().definite_type_.get();
                        this.st().definite_type_.set(ParserState::<E>::kTypeOnly);
                        let parsed = G::parse_decl_specifiers(
                            this.rb(),
                            specifiers,
                            &mut info,
                            CAlignment::Declaration,
                        )?;
                        this.st().definite_type_.set(saved_definite);
                        if !parsed {
                            return Ok(false);
                        }
                    } else if !G::parse_decl_specifier_seq(
                        this.rb(),
                        specifiers,
                        &mut info,
                        false,
                        true,
                        CAlignment::Declaration,
                    )? {
                        return Ok(false);
                    }
                    if specifiers.size() == 0 {
                        this.st().fail()?;
                        return Ok(false);
                    }
                    let specifiers = specifiers.take(&mut this.arena())?;
                    parameter.set_list(|p| &p.specifiers, specifiers);
                    Ok(true)
                })?;
        if !parsed {
            return Ok(None);
        }
        let pack = this.st().accept(TokenKind::OP_DOTS)?;
        parameter.set(|p| &p.pack, pack);
        let Some(declarator) = G::parse_declarator(this.rb(), DeclaratorMode::Parameter)? else {
            return Ok(None);
        };
        let declarator = (!declarator_is_empty(&declarator)).then_some(declarator);
        parameter.set_ref(|p| &p.declarator, declarator);
        if this.st().accept(TokenKind::OP_ASS)? {
            let default_value = G::parse_assignment_expression(this.rb())?;
            parameter.set_child(|p| &p.default_value, default_value);
            let Some(default_value) = default_value else {
                return Ok(None);
            };
            if declarator_name(declarator).is_none()
                && info.only_int
                && default_value.kind == ExprKind::Literal
                && let Some(literal) = default_value.downcast::<LiteralExpr>()
            {
                literal.token_form.set(true);
            }
        }
        if let Some(name) = declarator_name(declarator)
            && !name.qualified()
            && name.last_component().kind == NameComponentKind::Identifier
            && let Some(identifier) = name.last_component().identifier()
        {
            let current = this.st().scopes().current();
            this.st().scopes().declare_ident(
                current,
                identifier,
                NameBinding::with_category(
                    NameCategory::Value,
                    parameter.is_pack(),
                    None,
                    true,
                    false,
                ),
            )?;
        }
        Ok(Some(parameter.publish_ref()))
    }

    fn at_deduction_guide<'s>(this: &mut Ps<'_, 's, 'a, E>) -> Result<bool, ParserFailure<E>> {
        let ahead = if this.st().at(TokenKind::KW_EXPLICIT, 0)? {
            1
        } else {
            0
        };
        // C++ `at_identifier(ahead)`, then the identifier of the same token.
        let Some(identifier) = this.st().identifier_at(ahead)? else {
            return Ok(false);
        };
        if !this.st().at(TokenKind::OP_LPAREN, ahead + 1)?
            || this
                .st()
                .scopes()
                .lookup_ident(identifier, false, false)?
                .category
                != NameCategory::TypeTemplate
        {
            return Ok(false);
        }
        let mut depth = 0u32;
        let mut i = ahead + 1;
        loop {
            let token = this.st().tok(i)?;
            if token.is_end() {
                return Ok(false);
            }
            if token.is(TokenKind::OP_LPAREN) {
                depth = depth.wrapping_add(1);
            } else if token.is(TokenKind::OP_RPAREN) {
                depth = depth.wrapping_sub(1);
                if depth == 0 {
                    return this.st().at(TokenKind::OP_ARROW, i.wrapping_add(1));
                }
            }
            i = i.wrapping_add(1);
        }
    }

    fn parse_deduction_guide<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        start: u32,
    ) -> Result<Option<Node<'s, Decl>>, ParserFailure<E>> {
        let mut guide = Self::node::<DeductionGuideDecl>(&this, DeclKind::DeductionGuide, start)?;
        let is_explicit = this.st().accept(TokenKind::KW_EXPLICIT)?;
        guide.set(|g| &g.is_explicit, is_explicit);
        // at_deduction_guide saw an identifier here.
        let name = this.st().identifier_at(0)?;
        guide.set_ident(|g| &g.name, name);
        this.st().next();
        let parameters = G::parse_parameter_clause(this.rb(), None, true)?;
        guide.set_ref(|g| &g.parameters, parameters);
        if parameters.is_none() || !this.st().expect(TokenKind::OP_ARROW)? {
            return Ok(None);
        }
        let scope = this.st().parameter_scope_.get().must();
        let outer = this.st().scopes().enter(scope);
        let result = G::parse_type_id(
            this.rb(),
            DeclaratorMode::Abstract,
            true,
            TypeIdContext::General,
        )?;
        guide.set_ref(|g| &g.result, result);
        this.st().scopes().set_current(outer);
        if result.is_none() || !this.st().expect(TokenKind::OP_SEMICOLON)? {
            return Ok(None);
        }
        Ok(Some(guide.publish().upcast()))
    }

    /// `= clause`, `= default`, `= delete`, a braced list, or (when allowed and
    /// not C) a parenthesized expression list. The record is requested first
    /// and left unpublished when its operand fails (the C++ returns null and
    /// leaks it). `angle_` is put back on the ordinary exit only, as in the
    /// C++ (an error ends the parse).
    #[inline(never)]
    pub(super) fn parse_initializer<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        allow_parenthesized: bool,
    ) -> Result<Option<RefNode<'s, Initializer>>, ParserFailure<E>> {
        let mut initializer = Self::draft::<Initializer>(&this)?;
        initializer.set(|i| &i.explicit_c_extension, this.in_c_extension_.get());
        let location = this.st().location()?;
        initializer.set(|i| &i.location, location);
        let saved_angle = this.st().angle_.get();
        this.st().angle_.set(false);
        let parsed = if this.st().accept(TokenKind::OP_ASS)? {
            if (this.st().at(TokenKind::KW_DEFAULT, 0)? || this.st().at(TokenKind::KW_DELETE, 0)?)
                && (this.st().at(TokenKind::OP_SEMICOLON, 1)?
                    || this.st().at(TokenKind::OP_COMMA, 1)?)
            {
                let kind = if this.st().at(TokenKind::KW_DEFAULT, 0)? {
                    InitializerKind::Default
                } else {
                    InitializerKind::Delete
                };
                initializer.set(|i| &i.kind, kind);
                this.st().next();
                true
            } else {
                initializer.set(|i| &i.kind, InitializerKind::Assign);
                let expression = G::parse_initializer_clause(this.rb())?;
                initializer.set_child(|i| &i.expression, expression);
                expression.is_some()
            }
        } else if this.st().at(TokenKind::OP_LBRACE, 0)? {
            initializer.set(|i| &i.kind, InitializerKind::Braced);
            let expression = G::parse_braced_init_list(this.rb())?.map(Node::upcast);
            initializer.set_child(|i| &i.expression, expression);
            expression.is_some()
        } else if allow_parenthesized
            && !this.st().c_source_
            && this.st().accept(TokenKind::OP_LPAREN)?
        {
            initializer.set(|i| &i.kind, InitializerKind::Parenthesized);
            this.cells()
                .exprs_
                .with_nodes(|arguments| -> Result<bool, ParserFailure<E>> {
                    if !G::parse_expression_list(this.rb(), arguments, TokenKind::OP_RPAREN)? {
                        return Ok(false);
                    }
                    let arguments = arguments.take_opt_children(&mut this.arena())?;
                    initializer.set_opt_child_list(|i| &i.arguments, arguments);
                    Ok(true)
                })?
        } else {
            this.st().fail()?;
            false
        };
        this.st().angle_.set(saved_angle);
        Ok(parsed.then(|| initializer.publish_ref()))
    }
}

type ParsedDeclarator<'s> = (RefNode<'s, Declarator>, Vec<CIdentifierList<'s>>);
