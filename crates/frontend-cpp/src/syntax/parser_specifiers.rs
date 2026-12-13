//! Translation of dev/src/syntax/parser_specifiers.cpp.
//! The class and enum parsers publish their specifiers in the order the
//! scopes require. Attribute collection accepts a fresh list for an in-place
//! filter or a chain that may already have a tail.
//! Two structural changes against the raw form, each with the same outputs:
//! * `parse_transform_specifier` / `parse_typeof_specifier` store the operand
//!   in the specifier before pushing it and return whether there was one; the
//!   raw callers wrote it into `list.back()` right after the push (the
//!   record's final contents and the frame's order are the same, and nothing
//!   reads the record in between).
//! * `gnu_attribute` takes the spelling as bytes (identifier spellings hold no
//!   NUL, so the raw C-string view and the byte view are the same string).
//!
#![forbid(unsafe_code)]
use super::ast_h::*;
use super::gnu_builtins_h::{GnuTrait, IsGnuTypeTransform};
use super::gnu_names_h::GnuNames;
use super::identifier_table_h::Identifier;
use super::name_scopes_h::{CategoryBit, NameBinding, NameCategory, ScopeKind, ScopeRef};
use super::parse_token_stream_h::{
    ParseError, ParseToken, ParseTokenFailure, ParseTokenKind, kStringLiteral,
};
use super::parser_constraints::ConstraintDeps;
use super::parser_h::{
    CAlignment, DeclContext, DeclaratorMode, Linked, NameInfo, NameMode, PrefixState,
    SpecifierInfo, TypeIdContext,
};
use super::parser_names::is_type;
use super::parser_regions_h::SpeculationBoundary;
use super::parser_stage::{
    AttributeChain, BodyQueue, ChainMark, FreshAttributes, Ps, QueueMark, Staged, StagedParser,
};
use super::parser_state_h::{AttributeTokenRef, ParserFailure, ParserState, ParserThrown};
use super::scratch_list_h::{NodeFrame, RecordFrame};
use super::source_language_h::CEdition;
use super::target_model_h::{WasmFunctionAttribute, wasm_function_attribute};
use super::telemetry_h as telemetry;
use super::token_kind_h::TokenKind;
use crate::compat::BadAlloc;
use crate::compat::arena_slice::ArenaSlice;
use crate::compat::node::Must as _;
use crate::compat::node::{DraftNode, DraftVal, Node, RefNode};
use crate::compat::pointer_map_h::PointerMap;
use crate::compat::stage::{LiftNode, LiftRefNode, LiftVal, Speculated};
use crate::compat::zeroed::Zeroed as _;

/// Only appends are needed during attribute collection. Keeping a fresh
/// list distinct allows its caller to relink selected attributes afterwards.
pub(super) trait AppendAttribute<'s> {
    fn append_attribute(&mut self, attribute: DraftNode<'s, Attribute>);
}

impl<'s> AppendAttribute<'s> for AttributeChain<'s> {
    #[inline(always)]
    fn append_attribute(&mut self, attribute: DraftNode<'s, Attribute>) {
        self.append(attribute);
    }
}

impl<'s> AppendAttribute<'s> for FreshAttributes<'s> {
    #[inline(always)]
    fn append_attribute(&mut self, attribute: DraftNode<'s, Attribute>) {
        self.append(attribute);
    }
}

/// The grammar functions of other files that this file calls (the callback
/// parameters of the raw form), beyond those of the `ConstraintDeps` chain
/// (`CommitDeps` <- `NameDeps` <- `ConstraintDeps`), which this file
/// reaches as `G::f` (and the staged name and constraint functions as
/// `Self::f`).
pub(super) trait SpecifierDeps<'a, E: ParserThrown>: ConstraintDeps<'a, E> {
    /// Parser::continue_expression (lane E1).
    fn continue_expression<'s>(
        this: Ps<'_, 's, 'a, E>,
        primary: Node<'s, Expr>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
    /// Parser::parse_builtin_trait (lane E2).
    fn parse_builtin_trait<'s>(
        this: Ps<'_, 's, 'a, E>,
        r#trait: GnuTrait,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
    /// Parser::parse_typeof_operand (lane E1).
    fn parse_typeof_operand<'s>(
        this: Ps<'_, 's, 'a, E>,
    ) -> Result<Option<Node<'s, Expr>>, ParserFailure<E>>;
    /// Parser::parse_declaration_seq (item E's file).
    fn parse_declaration_seq<'s>(
        this: Ps<'_, 's, 'a, E>,
        list: &mut NodeFrame<'_, 's, Decl>,
        until_brace: bool,
        context: DeclContext,
    ) -> Result<bool, ParserFailure<E>>;
    /// Parser::parse_deferred_bodies (item E's file): the bodies queued from the
    /// mark on (`Staged::deferred_mark`).
    fn parse_deferred_bodies<'s>(
        this: Ps<'_, 's, 'a, E>,
        from: QueueMark<'s, BodyQueue>,
    ) -> Result<bool, ParserFailure<E>>;
}

/// C++ IsKeywordSpecifier.
#[inline(always)]
fn is_keyword_specifier(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::KW_TYPEDEF
            | TokenKind::KW_FRIEND
            | TokenKind::KW_STATIC
            | TokenKind::KW_EXTERN
            | TokenKind::KW_INLINE
            | TokenKind::KW_VIRTUAL
            | TokenKind::KW_EXPLICIT
            | TokenKind::KW_CONSTEXPR
            | TokenKind::KW_CONSTEVAL
            | TokenKind::KW_CONSTINIT
            | TokenKind::KW_THREAD_LOCAL
            | TokenKind::KW_MUTABLE
            | TokenKind::KW_REGISTER
            | TokenKind::KW_CONST
            | TokenKind::KW_VOLATILE
            | TokenKind::KW_RESTRICT
    )
}

/// C++ ExtendedType: `identifier` is one of the interned extended type
/// names (compared by identity).
fn extended_type(names: &[*const Identifier; 10], identifier: &Identifier) -> bool {
    names.iter().any(|&name| std::ptr::eq(name, identifier))
}

/// C++ IsSimpleTypeKeyword.
pub(super) fn is_simple_type_keyword(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::KW_AUTO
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
    )
}

/// C++ IsClassKey.
fn is_class_key(kind: TokenKind) -> bool {
    kind == TokenKind::KW_CLASS || kind == TokenKind::KW_STRUCT || kind == TokenKind::KW_UNION
}

/// C++ SignOnly.
fn sign_only(has_type: bool, sign_only: bool, kind: TokenKind) -> bool {
    (!has_type || sign_only) && (kind == TokenKind::KW_SIGNED || kind == TokenKind::KW_UNSIGNED)
}

/// C++ IsDeprecatedAttribute.
#[inline(always)]
fn is_deprecated_attribute(spelling: &[u8]) -> bool {
    spelling == b"deprecated" || spelling == b"__deprecated__"
}

/// What parse_named_type_specifier's region keeps of the specifier it built
/// (the C++ locals `specifier` and `complex`).
#[derive(Clone, Copy)]
struct NamedParts {
    kind: DeclSpecKind,
    keyword: TokenKind,
    location: u32,
    complex: bool,
}

/// C++ KeywordSpecifier: a value-initialized keyword specifier.
#[inline(always)]
fn keyword_draft<'s>(kind: TokenKind, location: u32) -> DraftVal<'s, DeclSpecifier> {
    let mut specifier = DraftVal::<DeclSpecifier>::zeroed();
    specifier.update_tagged_head(
        |s| &s.head,
        |h| {
            h.kind = DeclSpecKind::Keyword;
            h.quiet_c_extensions = false;
            h.keyword = kind;
            h.location = location;
        },
    );
    specifier
}

/// The specifier of a value-initialized `DeclSpecifier` of `kind` at
/// `location` (the C++ `DeclSpecifier specifier; specifier.kind = ..;
/// specifier.location = ..;`).
#[inline(always)]
fn kind_draft<'s>(kind: DeclSpecKind, location: u32) -> DraftVal<'s, DeclSpecifier> {
    let mut specifier = DraftVal::<DeclSpecifier>::zeroed();
    specifier.update_tagged_head(
        |s| &s.head,
        |h| {
            h.kind = kind;
            h.location = location;
        },
    );
    specifier
}

/// The functions that call no grammar of another file: other lanes' staged
/// code calls them directly (`Self::add_default_c_int`, ..), with no seam.
impl<'a, E: ParserThrown, G> Staged<'a, E, G> {
    /// Parser::add_default_c_int.
    #[inline(never)]
    pub(super) fn add_default_c_int<'s>(
        list: &mut RecordFrame<'_, 's, DeclSpecifier>,
        info: &mut SpecifierInfo<'a, Linked<'s>>,
        location: u32,
    ) -> Result<(), BadAlloc> {
        list.push(keyword_draft(TokenKind::KW_INT, location))?;
        info.has_type = true;
        Ok(())
    }

    /// Parser::keyword_specifier.
    #[inline(always)]
    fn keyword_specifier<'s>(
        this: &mut Ps<'_, 's, 'a, E>,
        token: &ParseToken,
    ) -> DraftVal<'s, DeclSpecifier> {
        let mut specifier = keyword_draft(token.simple, token.location);
        if this.st().c_source_ {
            let quiet = this.quiet_c_extensions(token);
            specifier.update_tagged_head(|s| &s.head, |h| h.quiet_c_extensions = quiet);
        }
        specifier
    }

    /// Parser::at_constrained_placeholder.
    #[inline(never)]
    pub(super) fn at_constrained_placeholder<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<bool, ParserFailure<E>> {
        Ok(this.st().at(TokenKind::KW_AUTO, 0)?
            || (this.st().at(TokenKind::KW_DECLTYPE, 0)?
                && this.st().at(TokenKind::OP_LPAREN, 1)?
                && this.st().at(TokenKind::KW_AUTO, 2)?
                && this.st().at(TokenKind::OP_RPAREN, 3)?))
    }

    /// Parser::constrained_placeholder: `specifier` is the caller's
    /// specifier record (contract 5.2, an out-record that links).
    pub(super) fn constrained_placeholder<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        specifier: &mut DraftVal<'s, DeclSpecifier>,
    ) -> Result<(), ParserFailure<E>> {
        let keyword = this.st().tok(0)?.simple;
        specifier.update_tagged_head(
            |s| &s.head,
            |h| {
                h.kind = DeclSpecKind::ConstrainedAuto;
                h.keyword = keyword;
            },
        );
        let count = if specifier.keyword == TokenKind::KW_AUTO {
            1
        } else {
            4
        };
        for _ in 0..count {
            this.st().next();
        }
        Ok(())
    }

    /// Parser::at_constinit_specifier.
    #[inline(never)]
    pub(super) fn at_constinit_specifier<'s>(
        mut this: Ps<'_, 's, 'a, E>,
    ) -> Result<bool, ParserFailure<E>> {
        // C++ `token = tok(0)`, `token.is_identifier()`, `token.identifier`:
        // one demand of token 0 (contract R6).
        let Some(identifier) = this.st().identifier_at(0)? else {
            return Ok(false);
        };
        if this.st().gnu_names_.kind(identifier) != GnuNames::kConstinit {
            return Ok(false);
        }
        if identifier.length() != 9 {
            return Ok(true);
        }
        if !this.st().hosted_
            || this
                .st()
                .scopes()
                .lookup_ident(identifier, false, false)?
                .category
                != NameCategory::None
        {
            return Ok(false);
        }
        let following = this.st().tok(1)?;
        Ok(this.at_type_specifier_start(1)?
            || (following.kind == ParseTokenKind::Simple && is_keyword_specifier(following.simple)))
    }

    /// Parser::parse_c_atomic_qualifier.
    pub(super) fn parse_c_atomic_qualifier<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        list: &mut RecordFrame<'_, 's, DeclSpecifier>,
    ) -> Result<bool, ParserFailure<E>> {
        if !this.st().c_source_ {
            return Ok(false);
        }
        // C++ `tok(0).is_identifier()` then `tok(0).identifier`: one demand
        // of token 0 (contract R6).
        let Some(identifier) = this.st().identifier_at(0)? else {
            return Ok(false);
        };
        if this.st().gnu_names_.kind(identifier) != GnuTrait::AddAtomic.0 + 1
            || this.st().at(TokenKind::OP_LPAREN, 1)?
        {
            return Ok(false);
        }
        let token = this.st().tok(0)?;
        this.require_c_extension_token(
            &token,
            CEdition::C11,
            c"the _Atomic qualifier is a C11 extension",
        )?;
        let location = this.st().location()?;
        list.push(kind_draft(DeclSpecKind::AtomicQualifier, location))?;
        this.st().next();
        Ok(true)
    }

    /// Leading attributes include any links held by a tentative caller.
    #[inline(never)]
    pub(super) fn leading_type_attributes<'s>(
        this: Ps<'_, 's, 'a, E>,
        attributes: Option<RefNode<'s, Attribute>>,
        list: &mut RecordFrame<'_, 's, DeclSpecifier>,
    ) -> Result<(), BadAlloc> {
        let mut next = attributes;
        while let Some(current) = next {
            let attribute = current.get();
            next = Self::attribute_next(&this, current);
            if attribute.kind != AttributeKind::VectorSize
                && attribute.kind != AttributeKind::ExtVectorType
                && attribute.kind != AttributeKind::Mode
            {
                continue;
            }
            list.push(Self::type_attribute_specifier(attribute))?;
        }
        Ok(())
    }

    /// Parser::type_attributes. The C++ walks the chain from the link it is
    /// given (`&attributes`, or parse_decl_specifiers' `added`, the end of
    /// the pending chain before its collect) and unlinks each `vector_size`,
    /// `ext_vector_type` or `mode` attribute after pushing its specifier:
    /// here the chain itself with `since` `None` (from the head) or the mark
    /// taken where `added` stood. A failed push leaves the attribute linked
    /// and stops the walk, as the C++ throw does. `this` is unused, as in the
    /// raw form (the form agreed with D2: chain and frame).
    #[inline(never)]
    pub(super) fn type_attributes<'s>(
        this: &Ps<'_, 's, 'a, E>,
        attributes: &mut AttributeChain<'s>,
        since: Option<&ChainMark<'s>>,
        list: &mut RecordFrame<'_, 's, DeclSpecifier>,
    ) -> Result<(), BadAlloc> {
        let take = |current| Self::take_type_attribute(list, current);
        match since {
            Some(mark) => attributes.remove_since(this, mark, take),
            None => attributes.remove_all(this, take),
        }
    }

    /// type_attributes' test for one attribute: a `vector_size`,
    /// `ext_vector_type` or `mode` attribute has its specifier pushed and is
    /// to be unlinked (`true`); a failed push stops the walk with the
    /// attribute linked.
    #[inline(always)]
    fn take_type_attribute<'s>(
        list: &mut RecordFrame<'_, 's, DeclSpecifier>,
        current: RefNode<'s, Attribute>,
    ) -> Result<bool, BadAlloc> {
        let attribute = current.get();
        if attribute.kind != AttributeKind::VectorSize
            && attribute.kind != AttributeKind::ExtVectorType
            && attribute.kind != AttributeKind::Mode
        {
            return Ok(false);
        }
        list.push(Self::type_attribute_specifier(attribute))?;
        Ok(true)
    }

    /// The specifier type_attributes and leading_type_attributes push for a
    /// `vector_size`, `ext_vector_type` or `mode` attribute.
    #[inline(always)]
    fn type_attribute_specifier<'s>(attribute: &'s Attribute) -> DraftVal<'s, DeclSpecifier> {
        let kind = if attribute.kind == AttributeKind::Mode {
            DeclSpecKind::Mode
        } else {
            DeclSpecKind::Vector
        };
        let keyword = if attribute.kind == AttributeKind::VectorSize {
            TokenKind::KW_SIZEOF
        } else {
            TokenKind::OP_LSQUARE
        };
        let location = attribute.location;
        let mut vector = DraftVal::<DeclSpecifier>::zeroed();
        vector.update_tagged_head(
            |s| &s.head,
            |h| {
                h.kind = kind;
                h.keyword = keyword;
                h.location = location;
            },
        );
        if attribute.kind == AttributeKind::Mode {
            vector.set_tagged_a(|s| &s.head, attribute.mode());
        } else {
            vector.set_tagged_n2(|s| &s.head, attribute.expression.get());
        }
        vector
    }

    /// Parser::defined_later.
    pub(super) fn defined_later<'s>(
        this: &mut Ps<'_, 's, 'a, E>,
        binding: &NameBinding<'a>,
        name: Option<&Identifier>,
    ) -> bool {
        let Some(scope) = binding.scope else {
            return false;
        };
        let Some(name) = name else {
            return false;
        };
        scope.kind() == ScopeKind::Class
            && scope.name.is_some_and(|n| std::ptr::eq(n, name))
            && !scope.specialization.get()
            && (binding.category == NameCategory::Type
                || binding.category == NameCategory::TypeTemplate
                || binding.category == NameCategory::Value)
            && this.st().scopes().own_ident(scope, name).category == NameCategory::None
    }

    /// parse_class_body's `forward` lambda: a binding that a definition of
    /// the class may complete (a type or type template that has no scope
    /// yet or one defined later).
    #[inline(always)]
    fn forward_binding<'s>(
        this: &mut Ps<'_, 's, 'a, E>,
        binding: &NameBinding<'a>,
        class_identifier: Option<&Identifier>,
    ) -> bool {
        (binding.category == NameCategory::Type || binding.category == NameCategory::TypeTemplate)
            && (binding.scope.is_none() || Self::defined_later(this, binding, class_identifier))
    }

    /// Parser::declare_class (`name` is never null: its one caller tests it).
    pub(super) fn declare_class<'s>(
        this: &mut Ps<'_, 's, 'a, E>,
        name: &Identifier,
        is_template: bool,
        scope: ScopeRef<'a>,
    ) -> Result<(), BadAlloc> {
        let mut where_ = this.st().declaration_scope();
        while this.st().c_source_ && where_.kind() == ScopeKind::Class {
            where_ = where_.parent.get().must();
        }
        let existing = this.st().scopes().own_ident(where_, name);
        if let Some(existing_scope) = existing.scope
            && existing_scope != scope
            && (existing.category == NameCategory::TypeTemplate
                || existing.category == NameCategory::Type)
        {
            this.st().scopes().add_edge(scope, existing_scope)?;
        }
        let c_source = this.st().c_source_;
        this.st().scopes().declare_ident(
            where_,
            name,
            NameBinding::with_category(
                if is_template {
                    NameCategory::TypeTemplate
                } else {
                    NameCategory::Type
                },
                false,
                Some(scope),
                false,
                c_source,
            ),
        )
    }

    /// Parser::link_specialization: a class template specialization linked to
    /// its primary, whose scope is made ahead (and the template declared)
    /// when the primary has none yet. `template_name` is the identifier at
    /// the table's lifetime (`component_identifier` / `table_identifier`,
    /// S-7), as `push_named` takes it.
    pub(super) fn link_specialization<'s>(
        this: &mut Ps<'_, 's, 'a, E>,
        template_name: &'a Identifier,
        scope: ScopeRef<'a>,
    ) -> Result<(), BadAlloc> {
        let primary = this
            .st()
            .scopes()
            .lookup_ident(template_name, true, false)?;
        if primary.category != NameCategory::TypeTemplate {
            return Ok(());
        }
        let target = match primary.scope {
            Some(target) => target,
            None => {
                let target = Self::class_scope_ahead(this, template_name)?;
                let declaration_scope = this.st().declaration_scope();
                this.st().scopes().declare_ident(
                    declaration_scope,
                    template_name,
                    NameBinding::with_category(
                        NameCategory::TypeTemplate,
                        false,
                        Some(target),
                        false,
                        false,
                    ),
                )?;
                target
            }
        };
        this.st().scopes().add_specialization(target, scope)
    }

    /// Parser::class_scope_ahead: a class scope pushed for `name` and the
    /// current scope put back; a failed push propagates before the restore,
    /// as the C++ throw does.
    pub(super) fn class_scope_ahead<'s>(
        this: &mut Ps<'_, 's, 'a, E>,
        name: &'a Identifier,
    ) -> Result<ScopeRef<'a>, BadAlloc> {
        let current = this.st().scopes().current();
        let scope = this
            .st()
            .scopes()
            .push_named(ScopeKind::Class, Some(name))?;
        this.st().scopes().set_current(current);
        Ok(scope)
    }
}

impl<'a, E: ParserThrown, G: SpecifierDeps<'a, E>> Staged<'a, E, G> {
    /// Parser::gnu_attribute: `attribute` and `kept` are the caller's
    /// (`attribute` an out-record that links, contract 5.2).
    pub(super) fn gnu_attribute<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        spelling: &[u8],
        attribute: &mut DraftVal<'s, Attribute>,
        kept: &mut bool,
    ) -> Result<bool, ParserFailure<E>> {
        if spelling == b"cleanup" || spelling == b"__cleanup__" {
            attribute.update_tagged_head(|a| &a.head, |h| h.kind = AttributeKind::Cleanup);
            *kept = true;
            if !this.st().expect(TokenKind::OP_LPAREN)? {
                return Ok(false);
            }
            let expression = G::parse_assignment_expression(this.rb())?;
            attribute.set_child(|a| &a.expression, expression);
            return Ok(expression.is_some() && this.st().expect(TokenKind::OP_RPAREN)?);
        }
        if spelling == b"unavailable" || spelling == b"__unavailable__" {
            attribute.update_tagged_head(|a| &a.head, |h| h.kind = AttributeKind::Unavailable);
            *kept = true;
            if !this.st().accept(TokenKind::OP_LPAREN)? {
                return Ok(true);
            }
            if !this.st().tok(0)?.is_literal() || (this.st().tok(0)?.flags & kStringLiteral) == 0 {
                return this.st().fail();
            }
            let expression = G::parse_primary_expression(this.rb())?;
            attribute.set_child(|a| &a.expression, expression);
            return Ok(expression.is_some() && this.st().expect(TokenKind::OP_RPAREN)?);
        }
        let constructor = spelling == b"constructor" || spelling == b"__constructor__";
        if constructor || spelling == b"destructor" || spelling == b"__destructor__" {
            let kind = if constructor {
                AttributeKind::Startup
            } else {
                AttributeKind::Shutdown
            };
            attribute.update_tagged_head(|a| &a.head, |h| h.kind = kind);
            *kept = true;
            if !this.st().accept(TokenKind::OP_LPAREN)? {
                return Ok(true);
            }
            let expression = G::parse_assignment_expression(this.rb())?;
            attribute.set_child(|a| &a.expression, expression);
            return Ok(expression.is_some() && this.st().expect(TokenKind::OP_RPAREN)?);
        }
        if (spelling == b"malloc" || spelling == b"__malloc__")
            && this.st().at(TokenKind::OP_LPAREN, 0)?
        {
            return Ok(false);
        }
        const SIMPLE: &[(&[u8], &[u8], AttributeKind)] = &[
            (b"noinline", b"__noinline__", AttributeKind::NoInline),
            (b"packed", b"__packed__", AttributeKind::Packed),
            (b"weak", b"__weak__", AttributeKind::Weak),
            (b"may_alias", b"__may_alias__", AttributeKind::MayAlias),
            (b"pure", b"__pure__", AttributeKind::Pure),
            (b"const", b"__const__", AttributeKind::Const),
            (
                b"using_if_exists",
                b"__using_if_exists__",
                AttributeKind::UsingIfExists,
            ),
            (
                b"exclude_from_explicit_instantiation",
                b"__exclude_from_explicit_instantiation__",
                AttributeKind::ExcludeFromExplicitInstantiation,
            ),
            (
                b"always_inline",
                b"__always_inline__",
                AttributeKind::AlwaysInline,
            ),
            (
                b"overloadable",
                b"__overloadable__",
                AttributeKind::Overloadable,
            ),
            (
                b"transparent_union",
                b"__transparent_union__",
                AttributeKind::TransparentUnion,
            ),
            (b"gnu_inline", b"__gnu_inline__", AttributeKind::GnuInline),
            (b"used", b"__used__", AttributeKind::Used),
            (b"noreturn", b"__noreturn__", AttributeKind::NoReturn),
            (
                b"returns_nonnull",
                b"__returns_nonnull__",
                AttributeKind::ReturnsNonNull,
            ),
            (b"malloc", b"__malloc__", AttributeKind::Malloc),
            (b"cold", b"__cold__", AttributeKind::Cold),
            (b"naked", b"__naked__", AttributeKind::Naked),
            (
                b"uninitialized",
                b"__uninitialized__",
                AttributeKind::Uninitialized,
            ),
        ];
        for simple in SIMPLE {
            if spelling == simple.0 || spelling == simple.1 {
                attribute.update_tagged_head(|a| &a.head, |h| h.kind = simple.2);
                *kept = true;
                return Ok(true);
            }
        }
        if spelling == b"vector_size"
            || spelling == b"__vector_size__"
            || spelling == b"ext_vector_type"
            || spelling == b"__ext_vector_type__"
        {
            let kind = if spelling.windows(4).any(|w| w == b"ext_") {
                AttributeKind::ExtVectorType
            } else {
                AttributeKind::VectorSize
            };
            attribute.update_tagged_head(|a| &a.head, |h| h.kind = kind);
            if !this.st().expect(TokenKind::OP_LPAREN)? {
                return Ok(false);
            }
            let expression = G::parse_assignment_expression(this.rb())?;
            attribute.set_child(|a| &a.expression, expression);
            *kept = true;
            return Ok(expression.is_some() && this.st().expect(TokenKind::OP_RPAREN)?);
        }
        if spelling == b"mode" || spelling == b"__mode__" {
            attribute.update_tagged_head(|a| &a.head, |h| h.kind = AttributeKind::Mode);
            if !this.st().expect(TokenKind::OP_LPAREN)? {
                return this.st().fail();
            }
            // C++ `!at_identifier(0)` then `tok(0).identifier` (contract R6).
            let Some(identifier) = this.st().identifier_at(0)? else {
                return this.st().fail();
            };
            attribute.set_tagged_a(|a| &a.head, Some(identifier));
            this.st().next();
            *kept = true;
            return this.st().expect(TokenKind::OP_RPAREN);
        }
        if spelling == b"aligned" || spelling == b"__aligned__" {
            attribute.update_tagged_head(
                |a| &a.head,
                |h| {
                    h.kind = AttributeKind::Alignas;
                    h.gnu = true;
                },
            );
            *kept = true;
            if !this.st().accept(TokenKind::OP_LPAREN)? {
                return Ok(true);
            }
            let expression = G::parse_assignment_expression(this.rb())?;
            attribute.set_child(|a| &a.expression, expression);
            return Ok(expression.is_some() && this.st().expect(TokenKind::OP_RPAREN)?);
        }
        if spelling == b"visibility" || spelling == b"__visibility__" {
            attribute.update_tagged_head(|a| &a.head, |h| h.kind = AttributeKind::Visibility);
            *kept = true;
            if !this.st().expect(TokenKind::OP_LPAREN)?
                || !this.st().tok(0)?.is_literal()
                || (this.st().tok(0)?.flags & kStringLiteral) == 0
            {
                return this.st().fail();
            }
            let expression = G::parse_primary_expression(this.rb())?;
            attribute.set_child(|a| &a.expression, expression);
            return Ok(expression.is_some() && this.st().expect(TokenKind::OP_RPAREN)?);
        }
        let binding = wasm_function_attribute(spelling, spelling.len());
        let alias = spelling == b"alias" || spelling == b"__alias__";
        if alias || binding != WasmFunctionAttribute::None {
            let kind = if alias {
                AttributeKind::ObjectAlias
            } else if binding == WasmFunctionAttribute::ImportModule {
                AttributeKind::WasmImportModule
            } else if binding == WasmFunctionAttribute::ImportName {
                AttributeKind::WasmImportName
            } else {
                AttributeKind::WasmExportName
            };
            attribute.update_tagged_head(|a| &a.head, |h| h.kind = kind);
            *kept = true;
            if !this.st().expect(TokenKind::OP_LPAREN)? {
                return Ok(false);
            }
            let expression = G::parse_assignment_expression(this.rb())?;
            attribute.set_child(|a| &a.expression, expression);
            return Ok(expression.is_some() && this.st().expect(TokenKind::OP_RPAREN)?);
        }
        Ok(false)
    }

    /// Parser::parse_transform_specifier: the operand goes into the pushed
    /// specifier here (the raw callers stored it through `list.back()` right
    /// after the push); `false` where the raw form returned null.
    pub(super) fn parse_transform_specifier<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        list: &mut RecordFrame<'_, 's, DeclSpecifier>,
        info: &mut SpecifierInfo<'a, Linked<'s>>,
        r#trait: GnuTrait,
    ) -> Result<bool, ParserFailure<E>> {
        let location = this.st().location()?;
        let mut specifier = kind_draft(DeclSpecKind::Decltype, location);
        let Some(operand) = G::parse_builtin_trait(this.rb(), r#trait)? else {
            return Ok(false);
        };
        specifier.set_tagged_n2(|s| &s.head, Some(operand));
        list.push(specifier)?;
        info.has_type = true;
        info.sign_only = false;
        Ok(true)
    }

    /// Parser::parse_typeof_specifier, in the form of
    /// [`Self::parse_transform_specifier`].
    pub(super) fn parse_typeof_specifier<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        list: &mut RecordFrame<'_, 's, DeclSpecifier>,
        info: &mut SpecifierInfo<'a, Linked<'s>>,
    ) -> Result<bool, ParserFailure<E>> {
        let location = this.st().location()?;
        let mut specifier = kind_draft(DeclSpecKind::Decltype, location);
        let Some(operand) = G::parse_typeof_operand(this.rb())? else {
            return Ok(false);
        };
        specifier.set_tagged_n2(|s| &s.head, Some(operand));
        list.push(specifier)?;
        info.has_type = true;
        info.sign_only = false;
        Ok(true)
    }

    /// collect_attribute_specifiers' `keep` lambda: the attribute is moved into
    /// a new arena record (the C++ `make<Attribute>()` and copy: one request of
    /// the record's size) and linked at the end of `list`.
    #[inline(always)]
    fn keep<'s>(
        this: &Ps<'_, 's, 'a, E>,
        attribute: DraftVal<'s, Attribute>,
        list: &mut impl AppendAttribute<'s>,
    ) -> Result<(), BadAlloc> {
        list.append_attribute(this.arena().alloc_draft(attribute)?);
        Ok(())
    }

    /// collect_attribute_specifiers' `section_operand` lambda.
    fn section_operand<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        attribute: &mut DraftVal<'s, Attribute>,
    ) -> Result<bool, ParserFailure<E>> {
        attribute.update_tagged_head(|a| &a.head, |h| h.kind = AttributeKind::Section);
        if !this.st().expect(TokenKind::OP_LPAREN)?
            || !this.st().tok(0)?.is_literal()
            || (this.st().tok(0)?.flags & kStringLiteral) == 0
        {
            return this.st().fail();
        }
        let expression = G::parse_primary_expression(this.rb())?;
        attribute.set_child(|a| &a.expression, expression);
        Ok(expression.is_some() && this.st().expect(TokenKind::OP_RPAREN)?)
    }

    /// collect_attribute_specifiers' `deprecated_operand` lambda.
    fn deprecated_operand<'s>(mut this: Ps<'_, 's, 'a, E>) -> Result<bool, ParserFailure<E>> {
        if !this.st().accept(TokenKind::OP_LPAREN)? || this.st().accept(TokenKind::OP_RPAREN)? {
            return Ok(true);
        }
        if this.st().tok(0)?.kind != ParseTokenKind::Literal
            || (this.st().tok(0)?.flags & kStringLiteral) == 0
        {
            return this.st().fail();
        }
        this.st().next();
        this.st().expect(TokenKind::OP_RPAREN)
    }

    /// collect_attribute_specifiers' `abi_tag_operands` lambda: `attribute`
    /// is the caller's record by value (the C++ lambda's by-value parameter);
    /// every operand keeps a copy of it.
    fn abi_tag_operands<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        mut attribute: DraftVal<'s, Attribute>,
        list: &mut impl AppendAttribute<'s>,
    ) -> Result<bool, ParserFailure<E>> {
        attribute.update_tagged_head(|a| &a.head, |h| h.kind = AttributeKind::AbiTag);
        if !this.st().at(TokenKind::OP_LPAREN, 0)? {
            Self::keep(&this, attribute, list)?;
            return Ok(true);
        }
        this.st().next();
        loop {
            if !this.st().tok(0)?.is_literal() || (this.st().tok(0)?.flags & kStringLiteral) == 0 {
                return this.st().fail();
            }
            let location = this.st().location()?;
            attribute.set(|a| &a.location, location);
            let expression = G::parse_primary_expression(this.rb())?;
            attribute.set_child(|a| &a.expression, expression);
            if expression.is_none() {
                return Ok(false);
            }
            Self::keep(&this, attribute.draft_copy(), list)?;
            attribute.update_tagged_head(|a| &a.head, |h| h.continued = true);
            if !this.st().accept(TokenKind::OP_COMMA)? {
                break;
            }
        }
        this.st().expect(TokenKind::OP_RPAREN)
    }

    /// The GNU `__attribute__((..))` branch of collect_attribute_specifiers'
    /// loop (split out of the loop body; the caller goes on with the loop
    /// when it returns `true` and returns `false` otherwise, as the inline
    /// code did).
    #[inline(always)]
    fn gnu_attribute_specifier<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        list: &mut impl AppendAttribute<'s>,
    ) -> Result<bool, ParserFailure<E>> {
        this.st().next();
        if !this.st().expect(TokenKind::OP_LPAREN)? || !this.st().expect(TokenKind::OP_LPAREN)? {
            return Ok(false);
        }
        while !this.st().at(TokenKind::OP_RPAREN, 0)? {
            // C++ `at_identifier(0)` then `tok(0).identifier` (contract R6);
            // the spelling of an identifier holds no NUL, so its bytes are the
            // C string the raw form tested.
            let spelling: &[u8] = match this.st().identifier_at(0)? {
                Some(identifier) => identifier.spelling_bytes(),
                None if this.st().at(TokenKind::KW_CONST, 0)? => b"const",
                None => b"",
            };
            let location = this.st().location()?;
            this.st().next();
            let mut attribute = DraftVal::<Attribute>::zeroed();
            attribute.set(|a| &a.location, location);
            let mut kept = false;
            if is_deprecated_attribute(spelling) {
                if !Self::deprecated_operand(this.rb())? {
                    return Ok(false);
                }
            } else if !Self::gnu_attribute(this.rb(), spelling, &mut attribute, &mut kept)? {
                if kept {
                    return Ok(false);
                }
                if spelling == b"section" || spelling == b"__section__" {
                    if !Self::section_operand(this.rb(), &mut attribute)? {
                        return Ok(false);
                    }
                    kept = true;
                } else if spelling == b"abi_tag" || spelling == b"__abi_tag__" {
                    // The raw form passed a bitwise copy and left `kept`
                    // false, so its own record was not used again: moved here,
                    // and the end of the iteration (no keep) follows.
                    if !Self::abi_tag_operands(this.rb(), attribute, list)? {
                        return Ok(false);
                    }
                    if !this.st().accept(TokenKind::OP_COMMA)? {
                        break;
                    }
                    continue;
                } else if this.st().at(TokenKind::OP_LPAREN, 0)? && !this.st().skip_balanced()? {
                    return Ok(false);
                }
            }
            if kept {
                Self::keep(&this, attribute, list)?;
            }
            if !this.st().accept(TokenKind::OP_COMMA)? {
                break;
            }
        }
        Ok(this.st().expect(TokenKind::OP_RPAREN)? && this.st().expect(TokenKind::OP_RPAREN)?)
    }
    /// Parser::parse_named_type_specifier. The C++ `Tentative` (T3) is
    /// `Staged::tentative`; the specifier the C++ builds inside it and pushes
    /// after `commit()` is rebuilt after the region from the lifted parts
    /// (kind, keyword, location, the name or the decltype operand). The
    /// `info` members the C++ writes inside the region on its kept path are
    /// written there too, right before `Kept`, except `type_name` (the
    /// region's name), written after the lift; nothing reads `info` in
    /// between (a lift marker holding `'a`, such as `LiftVal<NameInfo<'a>>`,
    /// does not type-check: `Liftable::At<'i>` needs `Self: 'i` for every
    /// region brand).
    pub(super) fn parse_named_type_specifier<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        list: &mut RecordFrame<'_, 's, DeclSpecifier>,
        info: &mut SpecifierInfo<'a, Linked<'s>>,
    ) -> Result<bool, ParserFailure<E>> {
        // C++ `tok(0).is_identifier()` then `tok(0).identifier` (contract R6).
        if this.st().c_source_
            && let Some(identifier) = this.st().identifier_at(0)?
            && (this
                .st()
                .scopes()
                .lookup_ident(identifier, false, false)?
                .flags
                & NameBinding::kTag)
                != 0
        {
            return Ok(false);
        }
        if this.st().at(TokenKind::KW_DECLTYPE, 0)?
            && this.st().at(TokenKind::OP_LPAREN, 1)?
            && this.st().at(TokenKind::KW_AUTO, 2)?
            && this.st().at(TokenKind::OP_RPAREN, 3)?
        {
            let location = this.st().location()?;
            let specifier = kind_draft(DeclSpecKind::DecltypeAuto, location);
            for _ in 0..4 {
                this.st().next();
            }
            list.push(specifier)?;
            info.has_type = true;
            info.sign_only = false;
            return Ok(true);
        }
        let kept = Self::tentative::<
            (
                LiftVal<NamedParts>,
                Option<LiftRefNode<Name>>,
                Option<LiftNode<Expr>>,
            ),
            (),
        >(this.rb(), |mut q, _| {
            let location = q.st().location()?;
            // C++ `tok(0).is_identifier() && kind(tok(0).identifier) ==
            // kComplex`, then `tok(0).identifier` again for the spelling.
            let complex_identifier = match q.st().identifier_at(0)? {
                Some(identifier) if q.st().gnu_names_.kind(identifier) == GnuNames::kComplex => {
                    Some(identifier)
                }
                _ => None,
            };
            let complex_name = complex_identifier.is_some();
            let complex = !info.has_type && complex_name;
            if let Some(identifier) = complex_identifier
                && q.c_before_c99_
                // Every kComplex spelling has a second byte.
                && identifier.spelling_bytes().get(1) == Some(&b'C')
            {
                let token = q.st().tok(0)?;
                q.require_c_extension_token(&token, CEdition::C99, c"_Complex requires C99")?;
            }
            let typename_keyword = q.st().accept(TokenKind::KW_TYPENAME)?;
            let mut name_info = NameInfo::ZEROED;
            let parameters = q.st().template_parameter_mentions_.get();
            let Some(name) = Self::parse_name_into(q.rb(), NameMode::Type, &mut name_info)? else {
                return Ok(Speculated::Rewound(()));
            };
            let n = name.get();
            let mut parts = NamedParts {
                kind: DeclSpecKind::Name,
                keyword: TokenKind(0),
                location,
                complex,
            };
            if !n.global
                && n.components.len() == 1
                && n.last_component().kind == NameComponentKind::Decltype
            {
                if typename_keyword {
                    // C++ `return fail();` inside the guard: fail records the
                    // error position (not in the checkpoint) and gives false.
                    q.st().fail()?;
                    return Ok(Speculated::Rewound(()));
                }
                parts.kind = DeclSpecKind::Decltype;
                let operand = n.last_component().decltype_operand();
                return Ok(Speculated::Kept((parts, None, operand)));
            }
            if q.st().cxx20_
                && !typename_keyword
                && name_info.category == NameCategory::Concept
                && Self::at_constrained_placeholder(q.rb())?
            {
                let mut placeholder = DraftVal::<DeclSpecifier>::zeroed();
                Self::constrained_placeholder(q.rb(), &mut placeholder)?;
                parts.kind = placeholder.kind;
                parts.keyword = placeholder.keyword;
                return Ok(Speculated::Kept((parts, Some(name), None)));
            }
            n.typename_keyword.set(typename_keyword);
            let lexical_hints = q.st().lexical_hints_;
            let mut r#type = is_type(lexical_hints, n, &name_info);
            let dependent = name_info.prefix != PrefixState::Unqualified
                && q.st().template_parameter_mentions_.get() != parameters;
            if !r#type
                && name_info.category == NameCategory::None
                && (((q.st().definite_type_.get() & ParserState::<E>::kDefiniteType) != 0
                    && (!dependent || name_info.prefix_uncertain))
                    || (q.st().at_identifier(0)? && {
                        let final_ident = q.st().final_ident();
                        !q.st().at_identifier_named(final_ident)?
                    } && {
                        let override_ident = q.st().override_ident();
                        !q.st().at_identifier_named(override_ident)?
                    })
                    || q.st().at(TokenKind::KW_OPERATOR, 0)?
                    // C++ `components.at(0)`: a parsed name has a component.
                    || (n
                        .components
                        .get(0)
                        .is_some_and(|c| c.kind == NameComponentKind::Decltype)
                        && (q.st().at(TokenKind::OP_STAR, 0)?
                            || q.st().at(TokenKind::OP_AMP, 0)?
                            || q.st().at(TokenKind::OP_LAND, 0)?)
                        && (q.st().at(TokenKind::OP_RPAREN, 1)?
                            || q.st().at(TokenKind::OP_COMMA, 1)?)))
            {
                // An Identifier component has its identifier.
                let gnu = if !n.global
                    && n.components.len() == 1
                    && n.last_component().kind == NameComponentKind::Identifier
                {
                    n.last_component()
                        .identifier()
                        .map_or(0, |identifier| q.st().gnu_names_.kind(identifier))
                } else {
                    0
                };
                r#type = gnu != GnuNames::kRealPart && gnu != GnuNames::kImagPart;
            }
            if !r#type
                && name_info.category == NameCategory::Value
                && name_info.prefix == PrefixState::Known
                && q.st().scopes().has_category_conflicts()
                && q.st().declaration_scope().kind() == ScopeKind::Namespace
                && n.last_component().kind == NameComponentKind::Identifier
            {
                let found = q.st().scopes().lookup_in_ident(
                    name_info.prefix_scope.must(),
                    n.last_component().identifier().must(),
                    false,
                    name_info.prefix_specialization,
                    false,
                )?;
                r#type = found.conflicted
                    && (found.alternatives
                        & (CategoryBit(NameCategory::Type)
                            | CategoryBit(NameCategory::TypeTemplate)))
                        != 0;
            }
            if (q.st().definite_type_.get() & ParserState::<E>::kTypeOnly) != 0
                && !typename_keyword
                && name_info.prefix != PrefixState::Unqualified
                && n.last_component().kind == NameComponentKind::Identifier
                && (if r#type {
                    name_info.prefix != PrefixState::Known || name_info.prefix_dependent
                } else {
                    name_info.category == NameCategory::None
                })
            {
                r#type = true;
                n.typename_keyword.set(true);
                n.typename_implied.set(true);
            }
            if !r#type {
                return Ok(Speculated::Rewound(()));
            }
            info.type_scope = name_info.scope;
            info.type_template_member = name_info.template_member;
            info.type_name_info = name_info;
            info.type_mentions = q.st().template_parameter_mentions_.get() != parameters;
            Ok(Speculated::Kept((parts, Some(name), None)))
        })?;
        let Some((parts, name, operand)) = kept.kept() else {
            return Ok(false);
        };
        let mut specifier = DraftVal::<DeclSpecifier>::zeroed();
        specifier.update_tagged_head(
            |s| &s.head,
            |h| {
                h.kind = parts.kind;
                h.keyword = parts.keyword;
                h.location = parts.location;
            },
        );
        if operand.is_some() {
            specifier.set_tagged_n2(|s| &s.head, operand);
        }
        if name.is_some() {
            specifier.set_tagged_r1(|s| &s.head, name);
        }
        if parts.kind == DeclSpecKind::Name {
            info.type_name = name;
        }
        list.push(specifier)?;
        info.has_type = true;
        info.sign_only = false;
        info.complex_only = parts.complex;
        Ok(true)
    }

    /// C++ AlignmentType: `alignas(type-id)` keeps the type, and a pack
    /// declarator of the type moves its pack to the attribute. The attribute
    /// is an `Alignas` draft (its kind is set before the operand is parsed);
    /// the declarator's pack is a cell of the published type-id (S-2).
    fn alignment_type<'s>(attribute: &mut DraftVal<'s, Attribute>, r#type: RefNode<'s, TypeId>) {
        attribute.set_tagged_r1(|a| &a.head, Some(r#type));
        if let Some(declarator) = r#type.get().declarator.get()
            && declarator.pack.get() != PackPosition::None
        {
            attribute.update_tagged_head(|a| &a.head, |h| h.pack = true);
            declarator.pack.set(PackPosition::None);
        }
    }

    /// Parser::parse_alignment_operand. `attribute` is the caller's `Alignas`
    /// attribute, allocated before the operand as the C++ `make` is (the
    /// caller passes its DraftNode). Each C++ `Tentative` is a region that
    /// keeps the type-id; where the C++ reads `abandoning_lists_` inside the
    /// guard (before its restore), the region reads it and returns it with
    /// `Rewound`. The name parsed before the first region reaches it carried
    /// (`tentative_with`); `info` is a local the region reads by reference.
    fn parse_alignment_operand<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        attribute: &mut DraftVal<'s, Attribute>,
    ) -> Result<bool, ParserFailure<E>> {
        if this.name_starts_here()? {
            let start = this.st().location()?;
            let mut info = NameInfo::ZEROED;
            let Some(name) = Self::parse_name_into(this.rb(), NameMode::Expression, &mut info)?
            else {
                return Ok(false);
            };
            let lexical_hints = this.st().lexical_hints_;
            if is_type(lexical_hints, name.get(), &info) {
                let read = Self::tentative_with::<LiftRefNode<Name>, LiftRefNode<TypeId>, bool>(
                    this.rb(),
                    name,
                    |mut q, name, _| {
                        let r#type = G::parse_type_id_from_name(q.rb(), name, &info, start)?;
                        if let Some(r#type) = r#type
                            && (q.st().at(TokenKind::OP_RPAREN, 0)?
                                || q.st().at(TokenKind::OP_DOTS, 0)?)
                        {
                            return Ok(Speculated::Kept(r#type));
                        }
                        Ok(Speculated::Rewound(q.st().abandoning_lists_.get()))
                    },
                )?;
                match read {
                    Speculated::Kept(r#type) => {
                        Self::alignment_type(attribute, r#type);
                        return Ok(true);
                    }
                    Speculated::Rewound(true) => return Ok(false),
                    Speculated::Rewound(false) => {}
                }
            }
            let primary = G::primary_from_name(this.rb(), name, &mut info, start, false)?;
            let expr = match primary {
                None => None,
                Some(primary) => G::continue_expression(this.rb(), primary)?,
            };
            let present = expr.is_some();
            attribute.set_child(|a| &a.expression, expr);
            return Ok(present);
        }
        if this.at_type_specifier_start(0)? {
            let read = Self::tentative::<LiftRefNode<TypeId>, bool>(this.rb(), |mut q, _| {
                let r#type = G::parse_type_id(
                    q.rb(),
                    DeclaratorMode::Abstract,
                    false,
                    TypeIdContext::General,
                )?;
                if let Some(r#type) = r#type
                    && (q.st().at(TokenKind::OP_RPAREN, 0)? || q.st().at(TokenKind::OP_DOTS, 0)?)
                {
                    return Ok(Speculated::Kept(r#type));
                }
                Ok(Speculated::Rewound(q.st().abandoning_lists_.get()))
            })?;
            match read {
                Speculated::Kept(r#type) => {
                    Self::alignment_type(attribute, r#type);
                    return Ok(true);
                }
                Speculated::Rewound(true) => return Ok(false),
                Speculated::Rewound(false) => {}
            }
        }
        let expr = G::parse_assignment_expression(this.rb())?;
        let present = expr.is_some();
        attribute.set_child(|a| &a.expression, expr);
        Ok(present)
    }

    /// Parser::collect_attribute_specifiers. `list` is the chain the C++
    /// passes as `Attribute** list` (its walk to the end of the list is the
    /// chain's tail; each kept attribute is appended there) and `standard`
    /// the C++ nullable flag. The C++ lambdas are the associated functions
    /// `keep`, `section_operand`, `deprecated_operand` and
    /// `abi_tag_operands`, and the GNU `__attribute__((..))` branch of the
    /// loop is `gnu_attribute_specifier`. The standard branch reads the token
    /// through `AttributeTokenRef` (S-1). The alignas attribute is allocated
    /// before its operand and linked after the closing parenthesis, as the
    /// C++ `make` and `*tail = attribute`.
    #[inline(never)]
    pub(super) fn collect_attribute_specifiers<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        list: &mut impl AppendAttribute<'s>,
        mut standard: Option<&mut bool>,
        alignment: CAlignment,
    ) -> Result<bool, ParserFailure<E>> {
        while this.st().at_attribute(0)? {
            let start = this.st().location()?;
            if this.st().at(TokenKind::OP_LSQUARE, 0)? {
                if let Some(standard) = standard.as_deref_mut() {
                    *standard = true;
                }
                this.st().next();
                this.st().next();
                let prefix = this.st().attribute_using_prefix_ref()?;
                while !this.st().at(TokenKind::OP_RSQUARE, 0)? {
                    if this.st().accept(TokenKind::OP_COMMA)? {
                        continue;
                    }
                    let mut attribute = DraftVal::<Attribute>::zeroed();
                    let location = this.st().location()?;
                    attribute.set(|a| &a.location, location);
                    attribute.update_tagged_head(|a| &a.head, |h| h.standard = true);
                    let mut token = AttributeTokenRef {
                        name_space: None,
                        name: None,
                        scoped: false,
                        const_keyword: false,
                    };
                    if !this.st().parse_attribute_token_ref(&mut token, prefix)? {
                        return Ok(false);
                    }
                    // Identifier spellings hold no NUL: their bytes are the C
                    // strings the raw form compared.
                    let space = token.name_space.map(Identifier::spelling_bytes);
                    let gnu = matches!(space, Some(b"gnu" | b"__gnu__"));
                    let wasm = space == Some(b"clang")
                        && token.name.is_some_and(|name| {
                            wasm_function_attribute(name.spelling_bytes(), name.length() as usize)
                                != WasmFunctionAttribute::None
                        });
                    let spelling: &[u8] = match token.name {
                        Some(name) if gnu || wasm => name.spelling_bytes(),
                        _ if gnu && token.const_keyword => b"const",
                        _ => b"",
                    };
                    let mut skipped = false;
                    if is_deprecated_attribute(spelling) {
                        if !Self::deprecated_operand(this.rb())? {
                            return Ok(false);
                        }
                    } else if spelling == b"section" || spelling == b"__section__" {
                        if !Self::section_operand(this.rb(), &mut attribute)? {
                            return Ok(false);
                        }
                        Self::keep(&this, attribute, list)?;
                    } else if spelling == b"abi_tag" || spelling == b"__abi_tag__" {
                        if !Self::abi_tag_operands(this.rb(), attribute, list)? {
                            return Ok(false);
                        }
                    } else if !spelling.is_empty() {
                        // C++ `*spelling != 0`.
                        let mut kept = false;
                        if Self::gnu_attribute(this.rb(), spelling, &mut attribute, &mut kept)? {
                            Self::keep(&this, attribute, list)?;
                        } else if kept {
                            return Ok(false);
                        } else {
                            skipped = true;
                        }
                    } else if !token.scoped
                        && token.name.is_some_and(|name| {
                            matches!(
                                name.spelling_bytes(),
                                b"no_unique_address" | b"__no_unique_address__"
                            )
                        })
                    {
                        attribute.update_tagged_head(
                            |a| &a.head,
                            |h| h.kind = AttributeKind::NoUniqueAddress,
                        );
                        Self::keep(&this, attribute, list)?;
                    } else if !token.scoped
                        && token.name.is_some_and(|name| {
                            matches!(name.spelling_bytes(), b"noreturn" | b"__noreturn__")
                        })
                    {
                        if this.st().at(TokenKind::OP_LPAREN, 0)? {
                            return this.st().fail();
                        }
                        attribute
                            .update_tagged_head(|a| &a.head, |h| h.kind = AttributeKind::NoReturn);
                        Self::keep(&this, attribute, list)?;
                    } else {
                        skipped = true;
                    }
                    if skipped
                        && this.st().at(TokenKind::OP_LPAREN, 0)?
                        && !this.st().skip_balanced()?
                    {
                        return Ok(false);
                    }
                    if !this.st().attribute_end(skipped)? {
                        return Ok(false);
                    }
                }
                if !this.st().expect(TokenKind::OP_RSQUARE)?
                    || !this.st().expect(TokenKind::OP_RSQUARE)?
                {
                    return Ok(false);
                }
                continue;
            }
            if this.st().at(TokenKind::KW_ALIGNAS, 0)? {
                if this.st().c_source_ {
                    if alignment == CAlignment::EndAttributes {
                        break;
                    }
                    if alignment == CAlignment::Forbidden {
                        return Err(ParseTokenFailure::Parse(ParseError::new(
                            start,
                            c"an alignment specifier is not permitted here",
                        )?)
                        .into());
                    }
                    let token = this.st().tok(0)?;
                    this.require_c_extension_token(
                        &token,
                        CEdition::C11,
                        c"_Alignas is a C11 extension",
                    )?;
                }
                this.st().next();
                if !this.st().expect(TokenKind::OP_LPAREN)? {
                    return Ok(false);
                }
                let mut attribute = Self::draft::<Attribute>(&this)?;
                attribute.update_tagged_head(|a| &a.head, |h| h.kind = AttributeKind::Alignas);
                attribute.set(|a| &a.location, start);
                if !Self::parse_alignment_operand(this.rb(), &mut attribute)? {
                    return Ok(false);
                }
                if !attribute.pack {
                    let pack = this.st().accept(TokenKind::OP_DOTS)?;
                    attribute.update_tagged_head(|a| &a.head, |h| h.pack = pack);
                }
                if !this.st().expect(TokenKind::OP_RPAREN)? {
                    return Ok(false);
                }
                list.append_attribute(attribute);
                continue;
            }
            if !Self::gnu_attribute_specifier(this.rb(), list)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Parser::parse_type_specifier_seq: the caller's record value-initialized
    /// (C++ `*info = SpecifierInfo()`), then the sequence.
    #[inline(never)]
    pub(super) fn parse_type_specifier_seq<'s>(
        this: Ps<'_, 's, 'a, E>,
        list: &mut RecordFrame<'_, 's, DeclSpecifier>,
        info: &mut SpecifierInfo<'a, Linked<'s>>,
        context: TypeIdContext,
    ) -> Result<bool, ParserFailure<E>> {
        *info = SpecifierInfo::ZEROED;
        Self::continue_type_specifier_seq(this, list, info, context)
    }

    /// Parser::continue_type_specifier_seq. The C++ copies `tok(0)` once per
    /// iteration and later reads `token.identifier` from the copy; staged
    /// code may not read that member (contract R6), so the copy and its
    /// identifier come from one observation (`tok_ident`). The token is the
    /// current one when the identifier is read (parse_c_atomic_qualifier
    /// consumed nothing when it returned false).
    #[inline(never)]
    pub(super) fn continue_type_specifier_seq<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        list: &mut RecordFrame<'_, 's, DeclSpecifier>,
        info: &mut SpecifierInfo<'a, Linked<'s>>,
        context: TypeIdContext,
    ) -> Result<bool, ParserFailure<E>> {
        loop {
            let mut attributes = AttributeChain::new();
            if this.st().at_attribute(0)?
                && !Self::collect_attribute_specifiers(
                    this.rb(),
                    &mut attributes,
                    None,
                    CAlignment::Declaration,
                )?
            {
                return Ok(false);
            }
            if !attributes.is_empty() {
                Self::type_attributes(&this, &mut attributes, None, list)?;
            }
            let (token, identifier) = this.st().tokens().tok_ident(0)?;
            if Self::parse_c_atomic_qualifier(this.rb(), list)? {
                continue;
            }
            if token.kind == ParseTokenKind::Simple {
                let kind = token.simple;
                if this.st().c_source_ && kind == TokenKind::KW_AUTO {
                    return this.st().fail();
                }
                if kind == TokenKind::KW_CONST
                    || kind == TokenKind::KW_VOLATILE
                    || kind == TokenKind::KW_RESTRICT
                    || is_simple_type_keyword(kind)
                {
                    if is_simple_type_keyword(kind) {
                        info.sign_only = sign_only(info.has_type, info.sign_only, kind);
                        info.complex_only = false;
                    }
                    info.has_type = info.has_type || is_simple_type_keyword(kind);
                    let specifier = Self::keyword_specifier(&mut this, &token);
                    list.push(specifier)?;
                    this.st().next();
                    continue;
                }
                if is_class_key(kind) || kind == TokenKind::KW_ENUM {
                    if info.has_type {
                        break;
                    }
                    if !Self::parse_class_or_enum_specifier(this.rb(), list, info, context)? {
                        return Ok(false);
                    }
                    continue;
                }
                if kind == TokenKind::KW_TYPENAME
                    || kind == TokenKind::KW_DECLTYPE
                    || kind == TokenKind::OP_COLON2
                {
                    if info.has_type || !Self::parse_named_type_specifier(this.rb(), list, info)? {
                        break;
                    }
                    continue;
                }
                if matches!(kind, TokenKind::KW_TYPEOF | TokenKind::KW_TYPEOF_UNQUAL) {
                    if info.has_type {
                        break;
                    }
                    if !Self::parse_typeof_specifier(this.rb(), list, info)? {
                        return Ok(false);
                    }
                    continue;
                }
                break;
            }
            if token.is_identifier() && !info.has_type && this.st().at_typeof()? {
                if !Self::parse_typeof_specifier(this.rb(), list, info)? {
                    return Ok(false);
                }
                continue;
            }
            let mut r#trait = GnuTrait(0);
            if token.is_identifier()
                && this.st().at_trait(&mut r#trait)?
                && IsGnuTypeTransform(r#trait)
                && (!info.has_type || (info.sign_only && r#trait == GnuTrait::BitInt))
            {
                if !Self::parse_transform_specifier(this.rb(), list, info, r#trait)? {
                    return Ok(false);
                }
                continue;
            }
            // C++ `!token.is_identifier() || (...) || !parse_named_type_specifier(..)`.
            let Some(identifier) = identifier else {
                break;
            };
            if info.has_type
                && !(info.sign_only
                    && std::ptr::eq(identifier, this.st().extended_type_idents()[0]))
                && !(info.complex_only
                    && extended_type(this.st().extended_type_idents(), identifier))
                && this.st().gnu_names_.kind(identifier) != GnuNames::kComplex
            {
                break;
            }
            if !Self::parse_named_type_specifier(this.rb(), list, info)? {
                break;
            }
        }
        if this.st().abandoning_lists_.get() {
            return Ok(false);
        }
        if !info.has_type {
            return this.st().fail();
        }
        Ok(true)
    }

    /// Parser::parse_base_clause: `: base-specifier-list` of a class head,
    /// each base pushed on `bases` and noted in the class scope's graph.
    pub(super) fn parse_base_clause<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        bases: &mut RecordFrame<'_, 's, BaseSpecifier>,
        class_scope: ScopeRef<'a>,
        primary_template: bool,
    ) -> Result<bool, ParserFailure<E>> {
        if !this.st().expect(TokenKind::OP_COLON)? {
            return Ok(false);
        }
        let mut reached = PointerMap::new();
        loop {
            let mut base = DraftVal::<BaseSpecifier>::zeroed();
            let location = this.st().location()?;
            base.set(|b| &b.location, location);
            if !this.st().skip_attributes()? {
                return Ok(false);
            }
            if this.st().accept(TokenKind::KW_VIRTUAL)? {
                base.set(|b| &b.is_virtual, true);
                base.set(|b| &b.virtual_first, true);
            }
            if this.st().at(TokenKind::KW_PUBLIC, 0)?
                || this.st().at(TokenKind::KW_PROTECTED, 0)?
                || this.st().at(TokenKind::KW_PRIVATE, 0)?
            {
                base.set(|b| &b.has_access, true);
                let access = this.st().tok(0)?.simple;
                base.set(|b| &b.access, access);
                this.st().next();
            }
            if !base.is_virtual && this.st().accept(TokenKind::KW_VIRTUAL)? {
                base.set(|b| &b.is_virtual, true);
            }
            let mut info = NameInfo::ZEROED;
            let mentions = this.st().pack_mentions_.get();
            let parameters = this.st().template_parameter_mentions_.get();
            let name = Self::parse_name_into(this.rb(), NameMode::Type, &mut info)?;
            base.set_ref(|b| &b.name, name);
            let Some(name) = name else {
                return Ok(false);
            };
            let n = name.get();
            let pack = this.st().accept(TokenKind::OP_DOTS)?;
            base.set(|b| &b.pack, pack);
            if pack {
                this.st().pack_mentions_.set(mentions);
            }
            if let Some(info_scope) = info.scope {
                let dependent = this.st().template_parameter_mentions_.get() != parameters;
                let specialization = info.specialization || n.last_component().has_arguments;
                this.st().scopes().add_base_edge(
                    class_scope,
                    info_scope,
                    dependent,
                    specialization,
                    &mut reached,
                )?;
                let parameter_members = info_scope.parameter_bases.get() != 0
                    || info_scope.parameter_dependent_bases.get();
                class_scope
                    .parameter_dependent_bases
                    .set(class_scope.parameter_dependent_bases.get() || parameter_members);
                if this.st().template_parameter_mentions_.get() == parameters
                    && (parameter_members || info_scope.uncertain_bases.get())
                {
                    class_scope.uncertain_bases.set(true);
                    this.st().scopes().note_uncertain();
                }
                if this.st().template_parameter_mentions_.get() == parameters
                    && info_scope.parameter_bases.get() != 0
                {
                    let last = n.last_component();
                    let record = if last.has_arguments {
                        0
                    } else {
                        Self::specialization_record(&this, name)?
                    };
                    if last.has_arguments {
                        let arguments = ArenaSlice::from_list_link(&last.arguments);
                        Self::record_fixed_base(&this, class_scope, info_scope, arguments)?;
                    } else if record != 0 {
                        let arguments = Self::specialization_record_arguments(&this, record);
                        Self::record_fixed_base(&this, class_scope, info_scope, arguments)?;
                    }
                }
                if class_scope.specialization.get() {
                    this.st().scopes().note_specialization_base(class_scope)?;
                }
            } else if primary_template
                && this.st().template_parameter_mentions_.get() != parameters
                && !n.global
                && n.components.len() == 1
                && n.last_component().kind == NameComponentKind::Identifier
                && !n.last_component().has_arguments
            {
                // An Identifier component carries its identifier.
                let identifier = n.last_component().identifier().must();
                Self::record_parameter_base(&this, class_scope, identifier, pack)?;
            }
            bases.push(base)?;
            if !this.st().accept(TokenKind::OP_COMMA)? {
                break;
            }
        }
        Ok(true)
    }

    /// Parser::parse_class_body: the class head after the name, the base
    /// clause and the member specification. The ClassSpecifier is allocated
    /// first, as the C++ `make` before the children, and returned as a
    /// draft (`None` for the C++ null): the caller writes first_token,
    /// attributes, pack and pragma_visibility and then publishes it. Nothing
    /// links it before that, so the deferred bodies parsed at the end of an
    /// outermost class cannot read it. `declared` is the C++ out-parameter
    /// (the caller's `info.type_scope`). The C++ `runs = runs_.mark()` ..
    /// `runs_.rewind(runs)` is `run_scope` (S-9); the speculation boundary
    /// is made before the run mark rather than after it (two independent
    /// writes) so that, as in the C++, it is dropped after the rewind.
    pub(super) fn parse_class_body<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        key: TokenKind,
        name: Option<RefNode<'s, Name>>,
        r#final: bool,
        start: u32,
        member_of: Option<ScopeRef<'a>>,
        declared: &mut Option<ScopeRef<'a>>,
    ) -> Result<Option<DraftNode<'s, ClassSpecifier>>, ParserFailure<E>> {
        let mut specifier = Self::draft::<ClassSpecifier>(&this)?;
        specifier.set(|c| &c.key, key);
        specifier.set_ref(|c| &c.name, name);
        specifier.set(|c| &c.r#final, r#final);
        specifier.set(|c| &c.location, start);
        let is_template = this.st().pending_template_.get();
        this.st().pending_template_.set(false);
        let mut class_identifier: Option<&'a Identifier> = None;
        let mut specialization = false;
        if let Some(name) = name
            && name.get().last_component().kind == NameComponentKind::Identifier
        {
            class_identifier = this.st().component_identifier(name.get().last_component());
            specialization = name.get().last_component().has_arguments;
        }
        // `class_identifier` is Some only with a name.
        let qualified = || name.is_some_and(|n| n.get().qualified());
        let qualified_member =
            class_identifier.is_some() && qualified() && member_of.is_some() && !specialization;
        let mut home = member_of;
        let mut existing = NameBinding::new();
        if let Some(member_of) = member_of
            && qualified_member
        {
            let identifier = class_identifier.must();
            existing = this.st().scopes().own_ident(member_of, identifier);
            let mut edges = if Self::forward_binding(&mut this, &existing, class_identifier) {
                None
            } else {
                member_of.edges.get()
            };
            while let Some(edge) = edges {
                let target = edge.target;
                let candidate = if target.specialization.get() {
                    this.st().scopes().own_ident(target, identifier)
                } else {
                    NameBinding::new()
                };
                if Self::forward_binding(&mut this, &candidate, class_identifier) {
                    home = Some(target);
                    existing = candidate;
                }
                edges = edge.next;
            }
            let mut space = member_of;
            loop {
                if space.kind() != ScopeKind::Namespace
                    || Self::forward_binding(&mut this, &existing, class_identifier)
                {
                    break;
                }
                let mut inner: Option<ScopeRef<'a>> = None;
                let mut edges = space.edges.get();
                while let Some(edge) = edges.filter(|_| inner.is_none()) {
                    if edge.at.is_none() {
                        let target = edge.target;
                        if target.kind() == ScopeKind::Namespace
                            && target.name.is_some()
                            && this.st().scopes().own_ident(target, identifier).category
                                != NameCategory::None
                        {
                            inner = Some(target);
                        }
                    }
                    edges = edge.next;
                }
                let Some(next_space) = inner else {
                    break;
                };
                space = next_space;
                let candidate = this.st().scopes().own_ident(space, identifier);
                if Self::forward_binding(&mut this, &candidate, class_identifier) {
                    home = Some(space);
                    existing = candidate;
                }
            }
        } else if let Some(identifier) = class_identifier
            && !qualified()
            && !specialization
        {
            let declaration_scope = this.st().declaration_scope();
            existing = this.st().scopes().own_ident(declaration_scope, identifier);
        }
        let enclosing = this.st().scopes().current();
        let scope;
        if Self::defined_later(&mut this, &existing, class_identifier) {
            scope = existing.scope.must();
            this.st().scopes().reopen(scope);
            if is_template && scope.edges.get().is_some() {
                this.st().scopes().note_late_primary(class_identifier)?;
            }
        } else {
            scope = this
                .st()
                .scopes()
                .push_named(ScopeKind::Class, class_identifier)?;
        }
        scope.member_of.set(member_of);
        scope.uncertain_bases.set(
            scope.uncertain_bases.get()
                || member_of.is_some_and(|owner| owner.uncertain_bases.get()),
        );
        this.st().scopes().set_current(enclosing);
        if let Some(identifier) = class_identifier
            && !qualified()
        {
            if specialization {
                Self::link_specialization(&mut this, identifier, scope)?;
            } else {
                Self::declare_class(&mut this, identifier, is_template, scope)?;
            }
        } else if qualified_member
            && Self::forward_binding(&mut this, &existing, class_identifier)
            && existing.scope != Some(scope)
        {
            this.st().scopes().declare_ident(
                home.must(),
                class_identifier.must(),
                NameBinding::with_category(existing.category, false, Some(scope), false, false),
            )?;
        }
        if let Some(identifier) = class_identifier {
            let c_source = this.st().c_source_;
            this.st().scopes().declare_ident(
                scope,
                identifier,
                NameBinding::with_category(
                    if is_template || specialization {
                        NameCategory::TypeTemplate
                    } else {
                        NameCategory::Type
                    },
                    false,
                    Some(scope),
                    false,
                    c_source,
                ),
            )?;
        }
        if this.st().at(TokenKind::OP_COLON, 0)? {
            specifier.set(|c| &c.has_base_clause, true);
            let primary_template = is_template && !specialization && class_identifier.is_some();
            let taken = this.cells().bases_.with_records(
                |bases| -> Result<Option<ArenaSlice<'s, BaseSpecifier>>, ParserFailure<E>> {
                    if !Self::parse_base_clause(this.rb(), bases, scope, primary_template)? {
                        return Ok(None);
                    }
                    Ok(Some(bases.take(&mut this.arena())?))
                },
            )?;
            let Some(taken) = taken else {
                return Ok(None);
            };
            specifier.set_list(|c| &c.bases, taken);
        }
        if !this.st().expect(TokenKind::OP_LBRACE)? {
            return Ok(None);
        }
        if this.st().c_source_ && this.st().at(TokenKind::OP_RBRACE, 0)? {
            this.require_gnu_c_extension(start, c"an empty record is a GNU C extension")?;
        }
        this.st().scopes().enter(scope);
        this.st().push_class_name(class_identifier)?;
        let first_deferred = Self::deferred_mark(&this);
        let _boundary = SpeculationBoundary::new(this.cells());
        let parsed = Self::run_scope(&mut this, |mut p| -> Result<_, ParserFailure<E>> {
            let members =
                p.cells()
                    .decls_
                    .with_nodes(|members| -> Result<_, ParserFailure<E>> {
                        let enclosing_attributes = Self::pending_attributes(&p);
                        let parsed =
                            G::parse_declaration_seq(p.rb(), members, true, DeclContext::Class)?
                                && p.st().expect(TokenKind::OP_RBRACE)?;
                        Self::set_pending_attributes(&p, enclosing_attributes);
                        let end_token = p.st().stream_absolute_position();
                        specifier.set(|c| &c.end_token, end_token);
                        p.st().class_names_.pop();
                        p.st().scopes().set_current(enclosing);
                        if !parsed {
                            return Ok(None);
                        }
                        p.st()
                            .scopes()
                            .complete_class(scope, is_template || specialization);
                        *declared = Some(scope);
                        Ok(Some(members.take_opt_children(&mut p.arena())?))
                    })?;
            let Some(members) = members else {
                return Ok((false, false));
            };
            specifier.set_opt_child_list(|c| &c.members, members);
            if p.st().class_names_.is_empty() {
                if !G::parse_deferred_bodies(p.rb(), first_deferred)? {
                    return Ok((false, false));
                }
                let mut peak = p.st().peak_run_bytes_.get();
                telemetry::note_peak(&mut peak, p.runs(|f| &f.6).bytes_reserved());
                p.st().peak_run_bytes_.set(peak);
                return Ok((true, true));
            }
            Ok((true, false))
        })?;
        Ok(parsed.then_some(specifier))
    }

    /// Parser::parse_decl_specifier_seq: the caller's record
    /// value-initialized, the definite/type-only flags set for the sequence
    /// and put back after it (not when an error propagates, as in the C++).
    #[inline(never)]
    pub(super) fn parse_decl_specifier_seq<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        list: &mut RecordFrame<'_, 's, DeclSpecifier>,
        info: &mut SpecifierInfo<'a, Linked<'s>>,
        definite: bool,
        type_only: bool,
        alignment: CAlignment,
    ) -> Result<bool, ParserFailure<E>> {
        *info = SpecifierInfo::ZEROED;
        let saved_definite = this.st().definite_type_.get();
        let cxx20 = this.st().cxx20_;
        this.st().definite_type_.set(
            (if definite {
                ParserState::<E>::kDefiniteType
            } else {
                0
            }) | (if type_only && cxx20 {
                ParserState::<E>::kTypeOnly
            } else {
                0
            }),
        );
        let parsed = Self::parse_decl_specifiers(this.rb(), list, info, alignment)?;
        this.st().definite_type_.set(saved_definite);
        Ok(parsed)
    }

    /// Each round advances the C++ `added` link to the end of the pending
    /// list. Reads and removals see the same list, including any stores
    /// that must wait for an enclosing tentative parse to commit.
    #[inline(never)]
    pub(super) fn parse_decl_specifiers<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        list: &mut RecordFrame<'_, 's, DeclSpecifier>,
        info: &mut SpecifierInfo<'a, Linked<'s>>,
        alignment: CAlignment,
    ) -> Result<bool, ParserFailure<E>> {
        let mut added = Self::pending_link(&this);
        let mut standard_after = 0;
        let mut c_auto_index = u32::MAX;
        loop {
            Self::link_to_end(&this, &mut added);
            let mut standard = false;
            if this.st().at_attribute(0)? {
                let mut chain = Self::tail_chain(&this, &added)?;
                if !Self::collect_attribute_specifiers(
                    this.rb(),
                    &mut chain,
                    Some(&mut standard),
                    alignment,
                )? {
                    return Ok(false);
                }
            }
            let mut attribute = Self::link_value(&this, &added);
            while let Some(current) = attribute
                && list.size() != 0
            {
                let on_type = !(this.st().c_source_
                    && current.kind == AttributeKind::Alignas
                    && !current.gnu);
                current.on_type.set(on_type);
                attribute = Self::attribute_next(&this, current);
            }
            if Self::link_value(&this, &added).is_some() {
                Self::link_remove(&this, &added, |current| {
                    Self::take_type_attribute(list, current)
                })?;
            }
            if standard && standard_after == 0 {
                standard_after = list.size();
            }
            // C++ `token = tok(0)` and later `token.identifier`: one demand
            // of token 0 (contract R6).
            let (token, identifier) = this.st().tokens().tok_ident(0)?;
            let gnu = match identifier {
                Some(identifier) => this.st().gnu_names_.kind(identifier),
                None => 0,
            };
            if gnu == GnuNames::kCAutoType {
                list.push(kind_draft(DeclSpecKind::CAutoType, token.location))?;
                info.c_auto_type = true;
                info.has_type = true;
                info.sign_only = false;
                this.st().next();
                continue;
            }
            if gnu == GnuNames::kCNoReturn {
                this.require_c_extension_token(
                    &token,
                    CEdition::C11,
                    c"_Noreturn is a C11 extension",
                )?;
                let mut attribute = Self::draft::<Attribute>(&this)?;
                attribute.update_tagged_head(
                    |a| &a.head,
                    |h| {
                        h.kind = AttributeKind::NoReturn;
                        h.standard = true;
                    },
                );
                let location = this.st().location()?;
                attribute.set(|a| &a.location, location);
                Self::prepend_pending(&this, attribute);
                this.st().next();
                continue;
            }
            if Self::parse_c_atomic_qualifier(this.rb(), list)? {
                continue;
            }
            if token.kind == ParseTokenKind::Simple {
                let kind = token.simple;
                if this.st().c_source_ && kind == TokenKind::KW_AUTO {
                    if info.c_auto_storage {
                        return Err(ParseTokenFailure::Parse(ParseError::new(
                            token.location,
                            c"repeated auto storage-class specifier",
                        )?)
                        .into());
                    }
                    info.c_auto_storage = true;
                    c_auto_index = list.size();
                    let specifier = Self::keyword_specifier(&mut this, &token);
                    list.push(specifier)?;
                    this.st().next();
                    continue;
                }
                if is_keyword_specifier(kind) || is_simple_type_keyword(kind) {
                    info.has_typedef = info.has_typedef || kind == TokenKind::KW_TYPEDEF;
                    info.has_friend = info.has_friend || kind == TokenKind::KW_FRIEND;
                    if is_simple_type_keyword(kind) {
                        info.sign_only = sign_only(info.has_type, info.sign_only, kind);
                        info.complex_only = false;
                    }
                    info.has_type = info.has_type || is_simple_type_keyword(kind);
                    let mut specifier = Self::keyword_specifier(&mut this, &token);
                    if kind == TokenKind::KW_CONSTINIT {
                        specifier
                            .update_tagged_head(|s| &s.head, |h| h.kind = DeclSpecKind::Constinit);
                    }
                    // C++ `token.spelling.text[1] != '_'` (`__thread`): the
                    // spelling of token 0, which is still `token`.
                    if kind == TokenKind::KW_THREAD_LOCAL
                        && this.st().c_source_
                        && this.st().tokens().spelling_at(0)?[1] != b'_'
                    {
                        this.require_c_extension_token(
                            &token,
                            CEdition::C11,
                            c"_Thread_local is a C11 extension",
                        )?;
                    }
                    this.st().next();
                    if kind == TokenKind::KW_EXPLICIT && this.st().at(TokenKind::OP_LPAREN, 0)? {
                        let operand = Self::parse_decltype_operand(this.rb())?;
                        specifier.set_tagged_n2(|s| &s.head, operand);
                        if operand.is_none() {
                            return Ok(false);
                        }
                        if !this.st().cxx20_ {
                            this.require_cxx_extension(
                                token.location,
                                20,
                                c"conditional explicit is a C++20 extension",
                                true,
                            )?;
                        }
                    }
                    list.push(specifier)?;
                    continue;
                }
                if is_class_key(kind) || kind == TokenKind::KW_ENUM {
                    if info.has_type {
                        break;
                    }
                    if !Self::parse_class_or_enum_specifier(
                        this.rb(),
                        list,
                        info,
                        TypeIdContext::General,
                    )? {
                        return Ok(false);
                    }
                    continue;
                }
                if kind == TokenKind::KW_TYPENAME
                    || kind == TokenKind::KW_DECLTYPE
                    || kind == TokenKind::OP_COLON2
                {
                    if info.has_type {
                        break;
                    }
                    if !Self::parse_named_type_specifier(this.rb(), list, info)? {
                        if kind == TokenKind::KW_TYPENAME {
                            return this.st().fail();
                        }
                        break;
                    }
                    continue;
                }
                if matches!(kind, TokenKind::KW_TYPEOF | TokenKind::KW_TYPEOF_UNQUAL) {
                    if info.has_type {
                        break;
                    }
                    if !Self::parse_typeof_specifier(this.rb(), list, info)? {
                        return Ok(false);
                    }
                    continue;
                }
                break;
            }
            if gnu == GnuNames::kConstinit && Self::at_constinit_specifier(this.rb())? {
                list.push(kind_draft(DeclSpecKind::Constinit, token.location))?;
                this.st().next();
                continue;
            }
            if !info.has_type && gnu == GnuNames::kTypeof {
                if !Self::parse_typeof_specifier(this.rb(), list, info)? {
                    return Ok(false);
                }
                continue;
            }
            let mut r#trait = GnuTrait(0);
            if token.is_identifier()
                && this.st().at_trait(&mut r#trait)?
                && IsGnuTypeTransform(r#trait)
                && (!info.has_type || (info.sign_only && r#trait == GnuTrait::BitInt))
            {
                if !Self::parse_transform_specifier(this.rb(), list, info, r#trait)? {
                    return Ok(false);
                }
                continue;
            }
            // C++ `!token.is_identifier() || (...) || !parse_named_type_specifier(..)`.
            let Some(identifier) = identifier else {
                break;
            };
            if info.has_type
                && !(info.sign_only
                    && std::ptr::eq(identifier, this.st().extended_type_idents()[0]))
                && !(info.complex_only
                    && extended_type(this.st().extended_type_idents(), identifier))
                && gnu != GnuNames::kComplex
            {
                break;
            }
            if !Self::parse_named_type_specifier(this.rb(), list, info)? {
                break;
            }
        }
        if this.st().abandoning_lists_.get() {
            return Ok(false);
        }
        if standard_after != 0 && list.size() > standard_after {
            return this.st().fail();
        }
        if info.c_auto_storage && !info.has_type {
            list.update_at(c_auto_index, |specifier| {
                specifier.update_tagged_head(|s| &s.head, |h| h.kind = DeclSpecKind::CAutoType);
            });
            info.c_auto_type = true;
            info.has_type = true;
        }
        info.only_int = list.size() == 1
            && list
                .last(|specifier| {
                    specifier.kind == DeclSpecKind::Keyword
                        && specifier.keyword == TokenKind::KW_INT
                })
                .must();
        Ok(true)
    }

    /// The scope records the definition before its enumerators are read.
    /// Publish at that point and retain the late members for the stores
    /// after the push. An opaque declaration has no definition to record.
    pub(super) fn parse_enum_specifier<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        context: TypeIdContext,
    ) -> Result<Option<RefNode<'s, EnumSpecifier>>, ParserFailure<E>> {
        let mut specifier = Self::draft::<EnumSpecifier>(&this)?;
        specifier.set(|e| &e.location, this.st().location()?);
        if !this.st().expect(TokenKind::KW_ENUM)? {
            return Ok(None);
        }
        if this.st().at(TokenKind::KW_CLASS, 0)? || this.st().at(TokenKind::KW_STRUCT, 0)? {
            if context == TypeIdContext::TrailingReturn {
                this.st().fail()?;
                return Ok(None);
            }
            specifier.set(|e| &e.scoped, true);
            specifier.set(|e| &e.key, this.st().tok(0)?.simple);
            this.st().next();
        }
        let mut attributes = FreshAttributes::new();
        if this.st().at_attribute(0)?
            && !Self::collect_attribute_specifiers(
                this.rb(),
                &mut attributes,
                None,
                CAlignment::Forbidden,
            )?
        {
            return Ok(None);
        }
        let mut chain = AttributeChain::new();
        chain.append_picked(&this, attributes, |a| {
            a.kind == AttributeKind::AbiTag
                || a.kind == AttributeKind::Packed
                || (a.kind == AttributeKind::Alignas && !a.gnu)
                || (a.kind == AttributeKind::NoReturn && a.standard)
        });
        specifier.set_ref_cell(|e| &e.attributes, chain.head());
        let mut simple_name = None;
        let mut qualified_owner = None;
        if this.st().at_identifier(0)? || this.st().at(TokenKind::OP_COLON2, 0)? {
            let mut info = NameInfo::ZEROED;
            let saved_declared = this.st().naming_declared_.get();
            this.st().naming_declared_.set(true);
            let name = Self::parse_name_into(this.rb(), NameMode::Type, &mut info)?;
            specifier.set_ref(|e| &e.name, name);
            this.st().naming_declared_.set(saved_declared);
            let Some(name) = name else {
                return Ok(None);
            };
            if !name.qualified() && !name.last_component().has_arguments {
                simple_name = this.st().component_identifier(name.last_component());
            } else if this.st().cxx20_
                && info.prefix == PrefixState::Known
                && info.prefix_scope.is_some_and(|scope| {
                    matches!(scope.kind(), ScopeKind::Namespace | ScopeKind::Class)
                })
                && name.last_component().kind == NameComponentKind::Identifier
                && !name.last_component().has_arguments
            {
                qualified_owner = info.prefix_scope;
            }
        }
        if context == TypeIdContext::TrailingReturn && this.st().at(TokenKind::OP_COLON, 0)? {
            this.st().fail()?;
            return Ok(None);
        }
        if context != TypeIdContext::CGenericAssociation && this.st().accept(TokenKind::OP_COLON)? {
            let mut underlying = Self::draft::<TypeId>(&this)?;
            underlying.set(|t| &t.location, this.st().location()?);
            let mut info = SpecifierInfo::<'a, Linked<'s>>::ZEROED;
            let parsed = this.cells().specs_.with_records(
                |specifiers| -> Result<bool, ParserFailure<E>> {
                    if !Self::parse_type_specifier_seq(
                        this.rb(),
                        specifiers,
                        &mut info,
                        TypeIdContext::General,
                    )? {
                        return Ok(false);
                    }
                    underlying
                        .set_list_cell(|t| &t.specifiers, specifiers.take(&mut this.arena())?);
                    specifier.set_ref(|e| &e.underlying, Some(underlying.publish_ref()));
                    Ok(true)
                },
            )?;
            if !parsed {
                return Ok(None);
            }
        }
        let enclosing = this.st().scopes().current();
        if context == TypeIdContext::TrailingReturn || !this.st().at(TokenKind::OP_LBRACE, 0)? {
            if specifier.name.is_null() {
                this.st().fail()?;
                return Ok(None);
            }
            if let Some(simple_name) = simple_name
                && (specifier.scoped
                    || !specifier.underlying.is_null()
                    || this.st().at(TokenKind::OP_SEMICOLON, 0)?)
            {
                let scope = this.st().declaration_scope();
                let existing = this.st().scopes().own_ident(scope, simple_name);
                if existing.category != NameCategory::Type
                    && existing.category != NameCategory::Value
                    && existing.category != NameCategory::FunctionTemplate
                {
                    let mut opaque = None;
                    if this.st().cxx20_ {
                        this.st().scopes().set_current(scope);
                        opaque = Some(Self::push_enum(&this, Some(simple_name), None)?);
                        this.st().scopes().set_current(enclosing);
                    }
                    let c_source = this.st().c_source_;
                    this.st().scopes().declare_ident(
                        scope,
                        simple_name,
                        NameBinding::with_category(
                            NameCategory::Type,
                            false,
                            opaque,
                            false,
                            c_source,
                        ),
                    )?;
                }
            }
            return Ok(Some(specifier.publish_ref()));
        }
        specifier.set(|e| &e.has_body, true);
        let defined_name = if qualified_owner.is_none() {
            simple_name
        } else {
            this.st()
                .component_identifier(specifier.name.get().must().last_component())
        };
        let (specifier, late) = specifier.publish_late(|e| e);
        let scope = Self::push_enum(&this, defined_name, Some(specifier))?;
        this.st().scopes().set_current(enclosing);
        let members = match qualified_owner {
            Some(owner) => owner,
            None => this.st().declaration_scope(),
        };
        if let Some(defined_name) = defined_name {
            let c_source = this.st().c_source_;
            this.st().scopes().declare_ident(
                members,
                defined_name,
                NameBinding::with_category(NameCategory::Type, false, Some(scope), false, c_source),
            )?;
        }
        this.st().next();
        this.cells().enumerators_.with_records(|enumerators| {
            while !this.st().at(TokenKind::OP_RBRACE, 0)? {
                let mut enumerator = DraftVal::<Enumerator>::zeroed();
                enumerator.set(|e| &e.location, this.st().location()?);
                if !this.st().at_identifier(0)? {
                    this.st().fail()?;
                    return Ok(None);
                }
                let name = this.st().identifier_at(0)?.must();
                enumerator.set_ident(|e| &e.name, Some(name));
                this.st().next();
                if !this.st().skip_attributes()? {
                    return Ok(None);
                }
                if this.st().accept(TokenKind::OP_ASS)? {
                    let value = G::parse_assignment_expression(this.rb())?;
                    enumerator.set_child(|e| &e.value, value);
                    if value.is_none() {
                        return Ok(None);
                    }
                }
                this.st().scopes().declare_ident(
                    scope,
                    name,
                    NameBinding::with_category(NameCategory::Value, false, None, false, false),
                )?;
                if !specifier.scoped {
                    this.st().scopes().declare_ident(
                        members,
                        name,
                        NameBinding::with_category(NameCategory::Value, false, None, false, false),
                    )?;
                }
                enumerators.push(enumerator)?;
                if !this.st().accept(TokenKind::OP_COMMA)? {
                    break;
                }
                specifier
                    .trailing_comma
                    .set(this.st().at(TokenKind::OP_RBRACE, 0)?);
            }
            if this.c_before_c99_ && specifier.trailing_comma.get() {
                let token = this.st().tok(0)?;
                this.require_c_extension_token(
                    &token,
                    CEdition::C99,
                    c"a trailing comma in an enumeration requires C99",
                )?;
            }
            if !this.st().expect(TokenKind::OP_RBRACE)? {
                return Ok(None);
            }
            late.fill_list(|e| &e.enumerators, enumerators.take(&mut this.arena())?);
            let (token, identifier) = this.st().tokens().tok_ident(0)?;
            if token.is_identifier()
                && this.st().gnu_names_.kind(identifier.must()) == GnuNames::kAttribute
                && !Self::collect_attribute_specifiers(
                    this.rb(),
                    &mut chain.into_member(late.member_fill(|e| &e.attributes)),
                    None,
                    CAlignment::EndAttributes,
                )?
            {
                return Ok(None);
            }
            Ok(Some(specifier))
        })
    }

    /// Parser::parse_class_or_enum_specifier. The class specifier comes back
    /// from parse_class_body as a draft: its late members (first_token,
    /// attributes, pack, pragma_visibility) are written here after the
    /// trailing attributes, as the C++ writes them, and it is published and
    /// stored in the specifier then (the C++ stores the pointer first;
    /// nothing reads the local specifier or the class in between). The class
    /// attributes copied before the pending list are a fresh chain prepended
    /// with `prepend_pending_chain` (S-5); each copy is the C++ `make` and
    /// whole-record copy.
    #[inline(never)]
    pub(super) fn parse_class_or_enum_specifier<'s>(
        mut this: Ps<'_, 's, 'a, E>,
        list: &mut RecordFrame<'_, 's, DeclSpecifier>,
        info: &mut SpecifierInfo<'a, Linked<'s>>,
        context: TypeIdContext,
    ) -> Result<bool, ParserFailure<E>> {
        let mut specifier = DraftVal::<DeclSpecifier>::zeroed();
        if this.st().c_source_ {
            let token = this.st().tok(0)?;
            let quiet = this.quiet_c_extensions(&token);
            specifier.update_tagged_head(|s| &s.head, |h| h.quiet_c_extensions = quiet);
        }
        let location = this.st().location()?;
        specifier.update_tagged_head(|s| &s.head, |h| h.location = location);
        info.has_type = true;
        let definition_allowed = context != TypeIdContext::TrailingReturn;
        if this.st().at(TokenKind::KW_ENUM, 0)? {
            specifier.update_tagged_head(|s| &s.head, |h| h.kind = DeclSpecKind::Enum);
            let enum_specifier = Self::parse_enum_specifier(this.rb(), context)?;
            specifier.set_tagged_r4(|s| &s.head, enum_specifier);
            let Some(enum_specifier) = enum_specifier else {
                return Ok(false);
            };
            info.defines_type =
                enum_specifier.get().has_body || this.st().at(TokenKind::OP_SEMICOLON, 0)?;
            list.push(specifier)?;
            return Ok(true);
        }
        let key = this.st().tok(0)?.simple;
        let start = this.st().location()?;
        let first_token = this.st().stream_absolute_position();
        let is_template = definition_allowed && this.st().pending_template_.get();
        if definition_allowed {
            this.st().pending_template_.set(false);
        }
        this.st().next();
        let mut class_attributes = AttributeChain::new();
        if this.st().at_attribute(0)?
            && !Self::collect_attribute_specifiers(
                this.rb(),
                &mut class_attributes,
                None,
                CAlignment::Forbidden,
            )?
        {
            return Ok(false);
        }
        let mut name = None;
        let mut name_info = NameInfo::ZEROED;
        if this.st().at_identifier(0)? || this.st().at(TokenKind::OP_COLON2, 0)? {
            let saved_declared = this.st().naming_declared_.get();
            this.st().naming_declared_.set(true);
            name = Self::parse_name_into(this.rb(), NameMode::Type, &mut name_info)?;
            this.st().naming_declared_.set(saved_declared);
            if name.is_none() {
                return Ok(false);
            }
        }
        let mut r#final = false;
        if !this.st().c_source_
            && definition_allowed
            && {
                let final_ident = this.st().final_ident();
                this.st().at_identifier_named(final_ident)?
            }
            && (this.st().at(TokenKind::OP_LBRACE, 1)? || this.st().at(TokenKind::OP_COLON, 1)?)
        {
            r#final = true;
            this.st().next();
        }
        if definition_allowed
            && (this.st().at(TokenKind::OP_LBRACE, 0)?
                || (!this.st().c_source_ && this.st().at(TokenKind::OP_COLON, 0)?))
        {
            this.st().pending_template_.set(is_template);
            specifier.update_tagged_head(|s| &s.head, |h| h.kind = DeclSpecKind::Class);
            let member_of = if name_info.prefix == PrefixState::Known {
                name_info.prefix_scope
            } else {
                None
            };
            let Some(mut class) = Self::parse_class_body(
                this.rb(),
                key,
                name,
                r#final,
                start,
                member_of,
                &mut info.type_scope,
            )?
            else {
                return Ok(false);
            };
            let (token, identifier) = this.st().tokens().tok_ident(0)?;
            if token.is_identifier()
                && identifier.is_some_and(|identifier| {
                    this.st().gnu_names_.kind(identifier) == GnuNames::kAttribute
                })
                && (this.st().at_attribute(0)?
                    && !Self::collect_attribute_specifiers(
                        this.rb(),
                        &mut class_attributes,
                        None,
                        CAlignment::EndAttributes,
                    )?)
            {
                return Ok(false);
            }
            class.set(|c| &c.first_token, first_token);
            class.set_ref(|c| &c.attributes, class_attributes.head());
            let pack = this.st().tokens().pack_at(first_token);
            class.set(|c| &c.pack, pack);
            let visibility = this.st().tokens().visibility_at(first_token);
            class.set(|c| &c.pragma_visibility, visibility);
            info.defines_type = true;
            specifier.set_tagged_r3(|s| &s.head, Some(class.publish_ref()));
            list.push(specifier)?;
            return Ok(true);
        }
        let Some(name) = name else {
            return this.st().fail();
        };
        let mut tags = AttributeChain::new();
        let mut attribute = class_attributes.head();
        while let Some(current) = attribute {
            let a = current.get();
            attribute = Self::attribute_next(&this, current);
            if a.kind != AttributeKind::AbiTag
                && a.kind != AttributeKind::Visibility
                && !(a.kind == AttributeKind::Alignas && a.gnu)
                && !(a.kind == AttributeKind::NoReturn && a.standard)
            {
                continue;
            }
            let mut node = this
                .arena()
                .alloc_draft(DraftVal::copy_of_ref_node(current))?;
            node.update_tagged_head(|n| &n.head, |h| h.on_class = true);
            tags.append(node);
        }
        Self::prepend_pending_chain(&this, tags);
        specifier.update_tagged_head(
            |s| &s.head,
            |h| {
                h.kind = DeclSpecKind::Elaborated;
                h.keyword = key;
            },
        );
        specifier.set_tagged_r1(|s| &s.head, Some(name));
        info.defines_type = this.st().at(TokenKind::OP_SEMICOLON, 0)?;
        let template_type = is_template && info.defines_type;
        info.type_scope = name_info.scope;
        let n = name.get();
        if !n.qualified()
            && !n.last_component().has_arguments
            && n.last_component().kind == NameComponentKind::Identifier
        {
            // An Identifier component carries its identifier.
            let identifier = this.st().component_identifier(n.last_component()).must();
            if !is_template && list.size() == 0 && this.st().at(TokenKind::OP_SEMICOLON, 0)? {
                let declaration_scope = this.st().declaration_scope();
                if this
                    .st()
                    .scopes()
                    .own_ident(declaration_scope, identifier)
                    .category
                    == NameCategory::None
                {
                    let where_ = this.st().declaration_scope();
                    let scope = Self::class_scope_ahead(&mut this, identifier)?;
                    let c_source = this.st().c_source_;
                    this.st().scopes().declare_ident(
                        where_,
                        identifier,
                        NameBinding::with_category(
                            NameCategory::Type,
                            false,
                            Some(scope),
                            false,
                            c_source,
                        ),
                    )?;
                }
                list.push(specifier)?;
                return Ok(true);
            }
            let existing = if template_type && !info.has_friend {
                let declaration_scope = this.st().declaration_scope();
                this.st().scopes().own_ident(declaration_scope, identifier)
            } else {
                this.st().scopes().lookup_ident(identifier, true, false)?
            };
            let mut declared = existing.scope;
            if declared.is_none() && !info.has_friend {
                declared = Some(Self::class_scope_ahead(&mut this, identifier)?);
            }
            if template_type {
                let declaration_scope = this.st().declaration_scope();
                this.st().scopes().declare_ident(
                    declaration_scope,
                    identifier,
                    NameBinding::with_category(
                        NameCategory::TypeTemplate,
                        false,
                        declared,
                        false,
                        false,
                    ),
                )?;
            } else if existing.category == NameCategory::None && !info.has_friend {
                let mut where_ = this.st().declaration_scope();
                while let Some(parent) = where_.parent.get() {
                    if where_.kind() == ScopeKind::Namespace || where_.kind() == ScopeKind::Block {
                        break;
                    }
                    where_ = parent;
                }
                let c_source = this.st().c_source_;
                this.st().scopes().declare_ident(
                    where_,
                    identifier,
                    NameBinding::with_category(
                        NameCategory::Type,
                        false,
                        declared,
                        false,
                        c_source,
                    ),
                )?;
                info.type_scope = declared;
            }
        }
        list.push(specifier)?;
        Ok(true)
    }
}

impl<'a, E: ParserThrown> super::parser_state_h::ParserState<'a, E> {
    #[inline(never)]
    pub(super) fn scope_pending(&self, scope: ScopeRef<'a>) -> bool {
        let Some(name) = scope.name else {
            return false;
        };
        scope.kind() == ScopeKind::Class
            && !scope.specialization.get()
            && scope.edges.get().is_none()
            && self.scopes().own_ident(scope, name).category == NameCategory::None
    }
}
