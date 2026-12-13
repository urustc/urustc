#![forbid(unsafe_code)]
//! Translation of dev/src/sema/analyzer_types.cpp.
use super::analysis_records_h::BodyContext;
use super::analyzer_h::{
    Analyzer, AnalyzerFailure, DeclaratorUse, Message, NameTypeUse, OptExprNode,
};
use super::analyzer_keys_h::DefaultKey;
use super::ast_declarations_h::SimpleDecl;
use super::ast_expressions_h::{BuiltinTraitExpr, Expr, ExprKind, LiteralExpr, ParameterPack};
use super::ast_names_h::{Name, NameComponent, NameComponentKind};
use super::ast_types_h::{
    Attribute, AttributeKind, DeclSpecKind, DeclSpecifier, Declarator, DeclaratorSuffix,
    DeclaratorSuffixKind, FunctionQualifierKind, PackPosition, ParameterClause,
    ParameterDeclaration, PtrOperator, TypeId,
};
use super::conversions_h::{ClassOfRef, IsIntegralOrUnscopedEnum, IsVoid};
use super::declaration_records_h::{
    DeclaratorInfo, NamePrefix, PendingPrototype, RepeatedTypeEvaluation, RuntimeTypeEvaluation,
    RuntimeTypeEvaluationPayload, Specifiers,
};
use super::entity_records_h::{
    C_REGISTER_STORAGE, ClassEntity, Entity, EntityKind, EnumEntity, EnumeratorEntity,
    NamespaceAliasEntity, NamespaceEntity,
};
use super::expression_facts_h::{kBitField, kImplicit, kValueDependentUse};
use super::fundamental_type_cpp::FundamentalTypeSize;
use super::fundamental_type_h::FundamentalType;
use super::gnu_builtins_h::{GnuTrait, IsTypeofOperand};
use super::gnu_mode_types_cpp::{
    ModeApplication, ModePrefix, declaration_modes, dependent_mode_suffix,
    machine_mode_application, machine_mode_prefix, select_machine_mode,
};
use super::identifier_table_h::Identifier;
use super::integral_arithmetic_h::{IsIntegralType, IsSignedConstant};
use super::lookup_h::{LookupFilter, LookupResult, NameLookup};
use super::semantic_graph_h::{Binding, BindingKind, Scope, ScopeKind};
use super::semantic_types_h::{
    Access, Constant, RefQualifier, Type, TypeKind, kAtomic, kConst, kRestrict, kVolatile,
};
use super::small_list_h::SmallList;
use super::source_language_h::CEdition;
use super::template_records_h::{IsDependentMember, TemplateRole, TypeList};
use super::token_kind_h::TokenKind;
use crate::compat::BadAlloc;
use crate::compat::arena_h::{ArenaNode, MonotonicArena};
use crate::compat::arena_slice::{ArenaSlice, ListLink, all_some_refs, refs_as_opt_refs};
use crate::compat::byte_string::{BorrowedCStr, ByteString, StringError};
use crate::compat::derived::GraphRef;
use crate::compat::node::{DraftVal, Must as _, Node, OptChild, RefNode};
use std::ffi::CStr;
use std::ptr;

impl<'a> Analyzer<'a> {
    pub(super) fn require_c_extension(
        &self,
        location: u32,
        edition: CEdition,
        message: &'static CStr,
    ) -> Result<(), AnalyzerFailure> {
        if let Some(positions) = self.positions_.get()
            && !positions.allow_c_extension(location, edition, message)?
        {
            return Err(self.error(location, Message::new(message)));
        }
        Ok(())
    }

    pub(super) fn check_template_name_type(
        &self,
        binding: &'a Binding,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if binding.kind == BindingKind::TypeAlias
            && binding
                .entity
                .get()
                .is_some_and(|entity| entity.kind() == EntityKind::AliasTemplate)
        {
            return Self::substitution_error(
                self,
                location,
                Message::new(c"an alias template name without a template argument list"),
                false,
            );
        }
        if ClassTemplateNameAlone(binding) {
            return Self::substitution_error(
                self,
                location,
                Message::new(c"a class template name without a template argument list"),
                false,
            );
        }
        Ok(true)
    }

    pub(super) fn binding_type(
        &self,
        binding: &'a Binding,
        location: u32,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        match binding.kind {
            BindingKind::Type => Ok(binding.entity.get().must().r#type.get()),
            BindingKind::TypeAlias => Ok(binding.r#type.get()),
            _ => Err(Self::error(
                self,
                location,
                Message::new(c"name does not denote a type"),
            )),
        }
    }

    #[inline(never)]
    pub(super) fn asm_label(&self, spelling: &[u8]) -> Result<BorrowedCStr<'a>, AnalyzerFailure> {
        let mut name = ByteString::new();
        let mut inside = false;
        let mut i = 0usize;
        while i < spelling.len() {
            let c = spelling[i];
            if c == b'"' {
                inside = !inside;
            } else if inside && c == b'\\' && i + 1 < spelling.len() {
                i += 1;
                crate::compat::cpp_try!(name.push_back(spelling[i]));
            } else if inside {
                crate::compat::cpp_try!(name.push_back(c));
            }
            i += 1;
        }
        self.copy_label_bytes(name.as_bytes())
            .map_err(AnalyzerFailure::Allocation)
    }

    #[inline(never)]
    pub(super) fn qualified_lookup_scope(
        &self,
        qualifier: ArenaNode<'a, Scope>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<ArenaNode<'a, Scope>, AnalyzerFailure> {
        let scope_ref = scope.as_ref();
        if scope_ref.kind != ScopeKind::TemplateParameters {
            let mut frames = false;
            let mut s = Some(qualifier.as_ref());
            while !frames
                && let Some(cur) = s
                && cur.kind != ScopeKind::Namespace
            {
                frames = cur.kind == ScopeKind::TemplateParameters;
                s = cur.parent.get();
            }
            if !frames {
                return Ok(qualifier);
            }
            let empty = crate::compat::cpp_try!(self.new_scope_node(
                ScopeKind::TemplateParameters,
                Some(qualifier),
                None,
                None,
                None,
            ));
            let empty_ref = empty.as_ref();
            Scope::set_dumped(empty_ref, false);
            empty_ref.lists.set(0);
            Scope::set_bridge(empty_ref, true);
            Scope::set_concrete_members(empty_ref, qualifier.kind == ScopeKind::Class);
            return Ok(empty);
        }
        let bridge = crate::compat::cpp_try!(self.new_scope_node(
            ScopeKind::TemplateParameters,
            Some(qualifier),
            None,
            None,
            None,
        ));
        let bridge_ref = bridge.as_ref();
        Scope::set_dumped(bridge_ref, false);
        Scope::set_bridge(bridge_ref, true);
        let mut lists = 0u32;
        let mut current = Some(scope_ref);
        while let Some(cur) = current
            && cur.kind == ScopeKind::TemplateParameters
        {
            lists = lists.wrapping_add(1);
            current = cur.parent.get();
        }
        let enclosing = Self::EnclosingTemplateLists(Some(qualifier.as_ref()));
        bridge_ref.lists.set(lists.saturating_sub(enclosing) as u8);
        let mut level = 0u32;
        let mut current = Some(scope);
        while let Some(cur) = current
            && cur.as_ref().kind == ScopeKind::TemplateParameters
        {
            let own = level.wrapping_add(enclosing) < lists;
            let mut binding = cur.get_same_link(|s| &s.bindings);
            while let Some(b) = binding {
                let b_ref = b.as_ref();
                let next = b.get_same_link(|b| &b.next);
                if b_ref
                    .entity
                    .get()
                    .is_none_or(|e| e.kind() != EntityKind::TemplateParameter)
                {
                    binding = next;
                    continue;
                }
                let name = b_ref.name.borrow().must();
                if self.names_.find(bridge_ref, name).is_some() {
                    binding = next;
                    continue;
                }
                if !own
                    && crate::compat::cpp_try!(
                        self.member_hides_parameter(qualifier.as_ref(), name)
                    )
                {
                    binding = next;
                    continue;
                }
                crate::compat::cpp_try!(Self::declare_in(self, bridge, b));
                binding = next;
            }
            current = cur.get_same_link(|s| &s.parent);
            level = level.wrapping_add(1);
        }
        Ok(bridge)
    }

    pub(super) fn member_hides_parameter(
        &self,
        qualifier: &'a Scope,
        name: &'a Identifier,
    ) -> Result<bool, BadAlloc> {
        let mut current = Some(qualifier);
        while let Some(cur) = current
            && (cur.kind == ScopeKind::Class || cur.kind == ScopeKind::TemplateParameters)
        {
            if cur.kind == ScopeKind::Class
                && crate::compat::cpp_try!(self.names_.members(cur, name, LookupFilter::Ordinary))
                    .found()
            {
                return Ok(true);
            }
            current = cur.parent.get();
        }
        Ok(false)
    }
}

#[inline(always)]
pub(super) fn IsBareName(name: &Name, keys: &[Option<&Identifier>]) -> bool {
    let components = name.components.as_slice();
    if name.global || components.len() != 1 {
        return false;
    }
    let last = &components[0];
    if last.kind != NameComponentKind::Identifier || last.has_arguments {
        return false;
    }
    let id = last.identifier_ptr();
    for &key in keys {
        if id == key.map_or(ptr::null(), ptr::from_ref) {
            return true;
        }
    }
    false
}

pub(super) fn HasVirtSpecifier(suffix: &DeclaratorSuffix) -> bool {
    if suffix.kind != DeclaratorSuffixKind::Function {
        return false;
    }
    for qualifier in suffix.qualifiers.as_slice() {
        if qualifier.kind == FunctionQualifierKind::Virt {
            return true;
        }
    }
    false
}

#[inline(always)]
fn CvBit(kind: TokenKind) -> u8 {
    match kind {
        TokenKind::KW_CONST => kConst,
        TokenKind::KW_VOLATILE => kVolatile,
        TokenKind::KW_RESTRICT => kRestrict,
        _ => 0,
    }
}

pub(super) fn CvBits(cv: &[TokenKind]) -> u8 {
    let mut bits = 0u8;
    for &kind in cv {
        bits |= CvBit(kind);
    }
    bits
}

fn SupportsCRestrict(mut ty: &Type) -> bool {
    while let Some(element) = ty.array_element() {
        ty = element;
    }
    ty.pointee()
        .is_some_and(|pointee| pointee.kind != TypeKind::Function)
}

#[inline(always)]
pub(super) fn IsTypeKeyword(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::KW_VOID
            | TokenKind::KW_BOOL
            | TokenKind::KW_CHAR
            | TokenKind::KW_CHAR8_T
            | TokenKind::KW_CHAR16_T
            | TokenKind::KW_CHAR32_T
            | TokenKind::KW_WCHAR_T
            | TokenKind::KW_SHORT
            | TokenKind::KW_INT
            | TokenKind::KW_LONG
            | TokenKind::KW_SIGNED
            | TokenKind::KW_UNSIGNED
            | TokenKind::KW_FLOAT
            | TokenKind::KW_DOUBLE
    )
}

pub(super) fn NameHoldsValues(name: &Name, level: u32) -> bool {
    if level > 32 {
        return true;
    }
    for component in name.components.as_slice() {
        if component.kind == NameComponentKind::Decltype {
            return true;
        }
        for argument in component.arguments.as_slice() {
            if argument.expression.get().is_some()
                || argument.r#type.get().is_some_and(|ty| {
                    SpecifiersNeedParameterScope::<false>(
                        ty.get().specifiers.as_slice(),
                        level.wrapping_add(1),
                    )
                })
            {
                return true;
            }
        }
    }
    false
}

pub(super) fn SpecifiersNeedParameterScope<const C_SOURCE: bool>(
    specifiers: &[DeclSpecifier],
    level: u32,
) -> bool {
    for specifier in specifiers {
        if specifier.kind == DeclSpecKind::Decltype
            || (specifier.kind == DeclSpecKind::Name
                && specifier
                    .name()
                    .is_some_and(|name| NameHoldsValues(name.get(), level)))
        {
            return true;
        }
        if C_SOURCE
            && matches!(
                specifier.kind,
                DeclSpecKind::Class | DeclSpecKind::Elaborated | DeclSpecKind::Enum
            )
        {
            return true;
        }
    }
    false
}

pub(super) fn NeedsParameterScope(parameter: &ParameterDeclaration, c_source: bool) -> bool {
    let mut declarator = parameter.declarator.get();
    while let Some(d) = declarator {
        for suffix in d.get().suffixes.as_slice() {
            if suffix.kind == DeclaratorSuffixKind::Array
                && suffix
                    .bound
                    .get()
                    .is_some_and(|bound| bound.kind != ExprKind::Literal)
            {
                return true;
            }
        }
        declarator = d.get().nested.get();
    }
    if c_source {
        SpecifiersNeedParameterScope::<true>(parameter.specifiers.as_slice(), 0)
    } else {
        SpecifiersNeedParameterScope::<false>(parameter.specifiers.as_slice(), 0)
    }
}

#[inline(always)]
pub(super) fn ClassTemplateNameAlone(binding: &Binding) -> bool {
    if binding.kind != BindingKind::Type {
        return false;
    }
    let Some(cls) = binding.entity.get_as::<ClassEntity>() else {
        return false;
    };
    cls.templ
        .get()
        .is_some_and(|templ| templ.role.get() == TemplateRole::Template)
        && binding.declared_in.ptr() != cls.scope.ptr()
}

#[inline(always)]
pub(super) fn DeclaratorId<'a>(
    mut declarator: Option<RefNode<'a, Declarator>>,
) -> Option<RefNode<'a, Name>> {
    while let Some(d) = declarator {
        if let Some(name) = d.get().name.get() {
            return Some(name);
        }
        declarator = d.get().nested.get();
    }
    None
}

const DECLARATOR_SKIP_PACK: u8 = 1;
const DECLARATOR_SKIP_OUTER_ARRAY: u8 = 2;
const TYPE_ID_SKIP_OUTER_ARRAY: u8 = 4;

impl<'a> Analyzer<'a> {
    pub(super) fn checked_vector(
        &self,
        lane: &'a Type,
        size: u64,
        bytes: bool,
        location: u32,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let lane = lane.unqualified_type();
        if lane.kind != TypeKind::Fundamental
            || IsVoid(lane)
            || lane.fundamental == FundamentalType::NullptrT
            || (bytes && lane.fundamental == FundamentalType::Bool)
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"a vector of no integral or floating type"),
                false,
            ));
            return Ok(None);
        }
        let lane_size = FundamentalTypeSize(lane.fundamental) as u64;
        let lanes = if bytes { size / lane_size } else { size };
        if lanes == 0
            || lanes > 1024
            || (bytes && (!size.is_multiple_of(lane_size) || (lanes & lanes.wrapping_sub(1)) != 0))
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(
                    c"a vector size that is no positive power-of-two multiple of its lane's size",
                ),
                false,
            ));
            return Ok(None);
        }
        self.types_
            .vector_with_kind(lane, lanes, None, false, !bytes)
            .map(Some)
            .map_err(AnalyzerFailure::Allocation)
    }

    pub(super) fn keyword_type(
        &self,
        list: &[DeclSpecifier],
        location: u32,
    ) -> Result<&'a Type, AnalyzerFailure> {
        let (
            mut signed_count,
            mut unsigned_count,
            mut short_count,
            mut long_count,
            mut int_count,
            mut char_count,
            mut double_count,
            mut other_count,
        ) = (0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32);
        let mut other = FundamentalType::Void;
        for specifier in list {
            if specifier.kind != DeclSpecKind::Keyword {
                continue;
            }
            match specifier.keyword {
                TokenKind::KW_SIGNED => signed_count = signed_count.wrapping_add(1),
                TokenKind::KW_UNSIGNED => unsigned_count = unsigned_count.wrapping_add(1),
                TokenKind::KW_SHORT => short_count = short_count.wrapping_add(1),
                TokenKind::KW_LONG => {
                    long_count = long_count.wrapping_add(1);
                    if long_count == 2 && self.c_before_c99_.get() && !specifier.quiet_c_extensions
                    {
                        Self::require_c_extension(
                            self,
                            specifier.location,
                            CEdition::C99,
                            c"long long requires C99",
                        )?;
                    }
                }
                TokenKind::KW_INT => int_count = int_count.wrapping_add(1),
                TokenKind::KW_CHAR => char_count = char_count.wrapping_add(1),
                TokenKind::KW_DOUBLE => double_count = double_count.wrapping_add(1),
                TokenKind::KW_VOID => {
                    other_count = other_count.wrapping_add(1);
                    other = FundamentalType::Void;
                }
                TokenKind::KW_BOOL => {
                    if self.c_before_c99_.get() && !specifier.quiet_c_extensions {
                        Self::require_c_extension(
                            self,
                            specifier.location,
                            CEdition::C99,
                            c"_Bool requires C99",
                        )?;
                    }
                    other_count = other_count.wrapping_add(1);
                    other = FundamentalType::Bool;
                }
                TokenKind::KW_CHAR8_T => {
                    other_count = other_count.wrapping_add(1);
                    other = FundamentalType::Char8T;
                }
                TokenKind::KW_CHAR16_T => {
                    other_count = other_count.wrapping_add(1);
                    other = FundamentalType::Char16T;
                }
                TokenKind::KW_CHAR32_T => {
                    other_count = other_count.wrapping_add(1);
                    other = FundamentalType::Char32T;
                }
                TokenKind::KW_WCHAR_T => {
                    other_count = other_count.wrapping_add(1);
                    other = FundamentalType::WcharT;
                }
                TokenKind::KW_FLOAT => {
                    other_count = other_count.wrapping_add(1);
                    other = FundamentalType::Float;
                }
                _ => {}
            }
        }
        let sign = signed_count.wrapping_add(unsigned_count);
        if signed_count > 1
            || unsigned_count > 1
            || (signed_count != 0 && unsigned_count != 0)
            || short_count > 1
            || long_count > 2
            || int_count > 1
            || char_count > 1
            || double_count > 1
            || other_count > 1
            || (short_count != 0 && long_count != 0)
        {
            return Err(Self::error(
                self,
                location,
                Message::new(c"invalid combination of type specifiers"),
            ));
        }
        if other_count != 0 {
            if sign != 0
                || short_count != 0
                || long_count != 0
                || int_count != 0
                || char_count != 0
                || double_count != 0
            {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(c"invalid combination of type specifiers"),
                ));
            }
            return Ok(self.types_.fundamental_ref(other).must());
        }
        if char_count != 0 {
            if short_count != 0 || long_count != 0 || int_count != 0 || double_count != 0 {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(c"invalid combination of type specifiers"),
                ));
            }
            return Ok(self
                .types_
                .fundamental_ref(if signed_count != 0 {
                    FundamentalType::SignedChar
                } else if unsigned_count != 0 {
                    FundamentalType::UnsignedChar
                } else {
                    FundamentalType::Char
                })
                .must());
        }
        if double_count != 0 {
            if sign != 0 || short_count != 0 || int_count != 0 || long_count > 1 {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(c"invalid combination of type specifiers"),
                ));
            }
            return Ok(self
                .types_
                .fundamental_ref(if long_count != 0 {
                    FundamentalType::LongDouble
                } else {
                    FundamentalType::Double
                })
                .must());
        }
        let result = if short_count != 0 {
            if unsigned_count != 0 {
                FundamentalType::UnsignedShortInt
            } else {
                FundamentalType::ShortInt
            }
        } else if long_count == 2 {
            if unsigned_count != 0 {
                FundamentalType::UnsignedLongLongInt
            } else {
                FundamentalType::LongLongInt
            }
        } else if long_count == 1 {
            if unsigned_count != 0 {
                FundamentalType::UnsignedLongInt
            } else {
                FundamentalType::LongInt
            }
        } else if unsigned_count != 0 {
            FundamentalType::UnsignedInt
        } else {
            FundamentalType::Int
        };
        Ok(self.types_.fundamental_ref(result).must())
    }

    pub(super) fn checked_pointer(
        &self,
        pointee: &'a Type,
        location: u32,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        if pointee.is_reference() {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"pointer to reference"),
                false,
            ));
            return Ok(None);
        }
        self.types_
            .pointer(pointee)
            .map(Some)
            .map_err(AnalyzerFailure::Allocation)
    }

    #[inline(always)]
    pub(super) fn parameter_object_type(&self, r#type: &'a Type) -> Result<&'a Type, BadAlloc> {
        if r#type.kind == TypeKind::Array {
            return self.types_.pointer(r#type.element_type().must());
        }
        if r#type.kind == TypeKind::Function {
            return self.types_.pointer(r#type);
        }
        Ok(r#type)
    }

    pub(super) fn prototype_dependence(
        &self,
        scope: &'a Scope,
        pattern: &'a Type,
        clause: &'a ParameterClause,
        packs: &[ParameterPack],
    ) {
        let pattern = pattern.canonical_type();
        let mut binding = scope.bindings.get();
        let mut next = 0usize;
        let params = pattern.param_list();
        let clause_params = clause.parameters.as_slice();
        for (i, &param) in params.iter().enumerate() {
            let Some(current_binding) = binding else {
                break;
            };
            let declarator = clause_params[i].get().must().get().declarator.get();
            let arity = if declarator.is_some_and(|d| d.pack.get() != PackPosition::None)
                && next < packs.len()
            {
                let arity = packs[next].second;
                next += 1;
                arity
            } else {
                1
            };
            let dependent = self.dependent_type(param);
            let mut k = 0u32;
            let mut cur = Some(current_binding);
            while k < arity
                && let Some(b) = cur
            {
                Binding::set_dependent(b, dependent);
                k = k.wrapping_add(1);
                cur = b.next.get();
            }
            binding = cur;
        }
    }

    #[inline(never)]
    pub(super) fn checked_array(
        &self,
        element: &'a Type,
        bound: u64,
        location: u32,
        zero_length: bool,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        if bound > i64::MAX as u64 {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"an array bound exceeds PTRDIFF_MAX"),
                false,
            ));
            return Ok(None);
        }
        let failure = if element.is_reference() {
            Some(c"array of references")
        } else if element.kind == TypeKind::Function {
            Some(c"array of functions")
        } else if IsVoid(element) {
            Some(c"array of void")
        } else if element.kind == TypeKind::Array
            && !element.has_array_bound()
            && !element.runtime_array()
            && element.owner.is_null()
        {
            Some(c"array of arrays of unknown bound")
        } else {
            None
        };
        if let Some(failure) = failure {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(failure),
                false,
            ));
            return Ok(None);
        }
        if self.c_source_.get()
            && ((element.kind == TypeKind::Class && !ClassOfRef(element).must().complete.get())
                || (element.kind == TypeKind::Enum
                    && element
                        .entity
                        .get_as::<EnumEntity>()
                        .must()
                        .underlying
                        .get()
                        .is_none()))
        {
            Self::substitution_error(
                self,
                location,
                Message::new(c"a C array has incomplete element type"),
                false,
            )?;
            return Ok(None);
        }
        if self.c_source_.get()
            && element.kind == TypeKind::Class
            && ClassOfRef(element).must().c_contains_flexible_array.get()
        {
            let message = c"an array element containing a flexible array is a GNU C extension";
            if let Some(positions) = self.positions_.get()
                && !positions.allow_gnu_c_extension(location, message)?
            {
                return Err(Self::error(self, location, Message::new(message)));
            }
        }
        if !self.c_source_.get()
            && self.semantic()
            && self.template_depth_.get() == 0
            && !crate::compat::cpp_try!(self.check_abstract_object(Some(element), location))
        {
            return Ok(None);
        }
        Ok(Some(crate::compat::cpp_try!(self.types_.array_with_bound(
            element,
            bound,
            None,
            None,
            zero_length,
        ))))
    }

    pub(super) fn prototype_scope(
        &self,
        clause: &'a ParameterClause,
        types: &[&'a Type],
        scope: ArenaNode<'a, Scope>,
    ) -> Result<ArenaNode<'a, Scope>, AnalyzerFailure> {
        let prototype = crate::compat::cpp_try!(self.new_scope_node(
            ScopeKind::Function,
            Some(scope),
            None,
            None,
            None,
        ));
        for (i, &ty) in types.iter().enumerate() {
            crate::compat::cpp_try!(self.declare_parameter(prototype, clause, i as u32, ty));
        }
        Ok(prototype)
    }

    #[inline(never)]
    pub(super) fn declare_parameter(
        &self,
        prototype: ArenaNode<'a, Scope>,
        clause: &'a ParameterClause,
        index: u32,
        ty: &'a Type,
    ) -> Result<ArenaNode<'a, Binding>, AnalyzerFailure> {
        let source = clause.parameters.get(index).must().get().must().get();
        let declarator = source.declarator.get();
        let id = DeclaratorId(declarator);
        let name = id.and_then(|id| {
            let last = id.get().last_component();
            if last.kind == NameComponentKind::Identifier {
                last.identifier()
            } else {
                None
            }
        });
        if self.c_source_.get()
            && let Some(name) = name
            && self.names_.find(prototype.as_ref(), name).is_some()
        {
            return Err(Self::error(
                self,
                id.must().location,
                Message::new(c"duplicate parameter name"),
            ));
        }
        let parameter = crate::compat::cpp_try!(self.new_entity_node::<Entity>(
            EntityKind::Parameter,
            name,
            Some(prototype),
            Some(ty),
        ));
        parameter.flags()[C_REGISTER_STORAGE].set(source.c_register_storage.get());
        let binding = crate::compat::cpp_try!(self.new_binding_node(
            BindingKind::Parameter,
            name,
            Some(parameter),
            Some(ty),
        ));
        Scope::set_has_parameter_packs(
            prototype.as_ref(),
            Scope::has_parameter_packs(prototype.as_ref()) || ty.kind == TypeKind::Expansion,
        );
        Self::print_in_node(prototype, binding);
        if name.is_some() {
            crate::compat::cpp_try!(Self::declare_in(self, prototype, binding));
        }
        if name.is_some() && self.semantic() {
            crate::compat::cpp_try!(self.note_nothrow_target(
                parameter.as_graph_ref(),
                ty,
                declarator,
                Some(prototype),
            ));
        }
        Ok(binding)
    }

    #[inline(always)]
    pub(super) fn name_prefix_of(
        &self,
        name: &'a Name,
        scope: ArenaNode<'a, Scope>,
        declared: bool,
    ) -> Result<NamePrefix<'a>, AnalyzerFailure> {
        self.name_prefix(name.global, name.components.as_slice(), scope, declared)
    }

    #[inline(never)]
    pub(super) fn name_prefix(
        &self,
        global: bool,
        components: &'a [NameComponent],
        scope: ArenaNode<'a, Scope>,
        declared: bool,
    ) -> Result<NamePrefix<'a>, AnalyzerFailure> {
        let scope_ref = scope.as_ref();
        let empty = NamePrefix::empty();
        let mut prefix = empty;
        if global {
            let global = self.graph_.global_node().map(ArenaNode::as_graph_ref);
            prefix = NamePrefix {
                scope: global,
                entity: global.and_then(|g| g.get().entity.handle()),
                dependent: None,
            };
        }
        let prefix_len = components.len().saturating_sub(1);
        for component in &components[..prefix_len] {
            if component.kind == NameComponentKind::Decltype {
                let Some(ty) = crate::compat::cpp_try!(
                    self.decltype_type(component.decltype_operand(), Some(scope))
                ) else {
                    return Ok(empty);
                };
                let ty = ty.unqualified_type();
                if self.template_depth_.get() != 0 && self.dependent_type(ty) {
                    prefix = NamePrefix {
                        scope: None,
                        entity: None,
                        dependent: Some(ty),
                    };
                    continue;
                }
                if ty.kind != TypeKind::Class && ty.kind != TypeKind::Enum {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        component.location,
                        Message::new(
                            c"decltype in a nested-name-specifier must name a class or enumeration",
                        ),
                        false,
                    ));
                    return Ok(empty);
                }
                prefix = crate::compat::cpp_try!(self.scope_of_type(ty, component.location));
                if self.failed() {
                    return Ok(prefix);
                }
                continue;
            }
            if component.kind != NameComponentKind::Identifier {
                return Err(Self::error(
                    self,
                    component.location,
                    Message::new(c"invalid nested-name-specifier"),
                ));
            }
            let ident = component.identifier().must();
            if let Some(dep) = prefix.dependent
                && component.has_arguments
            {
                if !component.template_keyword {
                    return Err(Self::error(
                        self,
                        component.location,
                        Message::new(c"a dependent member template-id needs template"),
                    ));
                }
                let mut arguments = TypeList::new();
                if !crate::compat::cpp_try!(self.template_arguments(
                    component,
                    scope,
                    &mut arguments,
                    None,
                    None,
                )) {
                    return Ok(empty);
                }
                let templ = crate::compat::cpp_try!(self.dependent_template_name(dep, ident));
                prefix = NamePrefix {
                    scope: None,
                    entity: None,
                    dependent: crate::compat::cpp_try!(self.specialize_template(
                        templ,
                        &mut arguments,
                        component.location,
                    )),
                };
                continue;
            }
            let first = prefix.entity.is_none() && prefix.dependent.is_none();
            let result = if first {
                crate::compat::cpp_try!(self.names_.unqualified(
                    scope_ref,
                    ident,
                    LookupFilter::Prefix
                ))
            } else {
                crate::compat::cpp_try!(self.lookup_in(&prefix, ident, LookupFilter::Prefix))
            };
            let Some(binding_ref) = result.binding else {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    component.location,
                    Message::new(c"undeclared name in a nested-name-specifier"),
                    false,
                ));
                return Ok(empty);
            };
            if result.ambiguous && !(result.injected_template && component.has_arguments) {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    component.location,
                    Message::new(c"ambiguous name in a nested-name-specifier"),
                    false,
                ));
                return Ok(empty);
            }
            let mut binding = binding_ref.as_ref();
            if self.template_depth_.get() != 0
                && self.body_field(|body| &body.pattern).unwrap_or(false)
                && let Some(declared_in) = binding.declared_in.get()
                && declared_in.kind == ScopeKind::Class
                && (binding.access.get() != Access::Public
                    || prefix.scope.is_some_and(|ps| {
                        ps.kind == ScopeKind::Class && !ptr::eq(ps.get(), declared_in)
                    }))
            {
                self.names_.note_dependent_use();
            }
            if self.semantic() && self.template_depth_.get() == 0 && !declared {
                if first
                    && binding
                        .declared_in
                        .get()
                        .is_some_and(|s| s.kind == ScopeKind::Class)
                {
                    crate::compat::cpp_try!(Self::check_unqualified_access(
                        self,
                        binding,
                        Some(scope_ref),
                        component.location,
                    ));
                } else if let Some(ps) = prefix.scope
                    && ps.kind == ScopeKind::Class
                {
                    crate::compat::cpp_try!(Self::check_access(
                        self,
                        Some(binding),
                        ps.get().entity.get_as::<ClassEntity>(),
                        None,
                        Some(scope_ref),
                        component.location,
                    ));
                }
            }
            if component.has_arguments && prefix.dependent.is_none() {
                let specialized = crate::compat::cpp_try!(self.template_id_binding(
                    binding_ref,
                    component,
                    scope
                ));
                if self.failed() {
                    return Ok(empty);
                }
                let Some(specialized) = specialized else {
                    return Err(Self::error(
                        self,
                        component.location,
                        Message::new(
                            c"a template-id in a nested-name-specifier that names no class template",
                        ),
                    ));
                };
                binding = specialized.as_ref();
            } else if ClassTemplateNameAlone(binding) {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    component.location,
                    Message::new(c"a class template name without a template argument list"),
                    false,
                ));
                return Ok(empty);
            }
            prefix = crate::compat::cpp_try!(self.scope_of_binding(binding, component.location));
            if self.failed() {
                return Ok(prefix);
            }
        }
        Ok(prefix)
    }

    #[inline(never)]
    pub(super) fn scope_of_binding(
        &self,
        binding: &'a Binding,
        location: u32,
    ) -> Result<NamePrefix<'a>, AnalyzerFailure> {
        let empty = NamePrefix::empty();
        match binding.kind {
            BindingKind::Namespace => {
                let entity = binding.entity.handle().must().cast::<NamespaceEntity>();
                return Ok(NamePrefix {
                    scope: entity.get().scope.handle(),
                    entity: Some(entity.upcast()),
                    dependent: None,
                });
            }
            BindingKind::NamespaceAlias => {
                let target = binding
                    .entity
                    .get_as::<NamespaceAliasEntity>()
                    .must()
                    .target
                    .handle()
                    .must();
                return Ok(NamePrefix {
                    scope: target.get().scope.handle(),
                    entity: Some(target.upcast()),
                    dependent: None,
                });
            }
            BindingKind::Type | BindingKind::TypeAlias => {}
            _ => {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    location,
                    Message::new(c"name before :: is not a class, namespace or enumeration"),
                    false,
                ));
                return Ok(empty);
            }
        }
        let ty = crate::compat::cpp_try!(self.binding_type(binding, location))
            .must()
            .unqualified_type();
        self.scope_of_type(ty, location)
    }

    #[inline(never)]
    pub(super) fn type_id_for_use(
        &self,
        written: &'a TypeId,
        scope: ArenaNode<'a, Scope>,
        allow_placeholder: bool,
        runtime_bounds: Option<&mut Option<ArenaNode<'a, RuntimeTypeEvaluation>>>,
        use_: DeclaratorUse,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let skip_outer_array = self.declarator_flags_.get() & TYPE_ID_SKIP_OUTER_ARRAY != 0;
        if skip_outer_array {
            self.declarator_flags_.set(0);
        }
        if self.c_source_.get()
            && written.declarator.get().is_some_and(|d| d.c_prototype_star)
            && !Scope::c_prototype_parameters(scope.as_ref())
        {
            return Err(Self::error(
                self,
                written.location,
                Message::new(c"[*] is allowed only in C function prototype scope"),
            ));
        }
        let mut specs = Specifiers::zeroed();
        crate::compat::cpp_try!(self.specifiers(
            written.specifiers.view(),
            scope,
            &mut specs,
            false,
            false,
        ));
        if specs.is_constinit {
            return Err(Self::error(
                self,
                written.location,
                Message::new(c"__constinit in a type-id"),
            ));
        }
        if specs.is_consteval {
            return Err(Self::error(
                self,
                written.location,
                Message::new(c"consteval in a type-id"),
            ));
        }
        if self.failed() {
            return Ok(None);
        }
        if specs.r#type.is_none() {
            return Err(Self::error(
                self,
                written.location,
                Message::new(c"type-id without a type"),
            ));
        }
        if !specs.mode_specifiers.is_empty() {
            self.filter_mode_alias(&mut specs);
        }
        if skip_outer_array {
            self.declarator_flags_.set(DECLARATOR_SKIP_OUTER_ARRAY);
        }
        let info = crate::compat::cpp_try!(self.declarator(
            written.declarator.get().map(RefNode::get),
            specs.r#type,
            scope,
            written.location,
            if specs.mode_specifiers.is_empty() {
                None
            } else {
                Some(&specs)
            },
            use_,
        ));
        if self.failed() {
            return Ok(None);
        }
        if info.r#type.is_some_and(|t| {
            self.auto_placeholder_ref().is_some_and(|p| ptr::eq(t, p))
                || self
                    .decltype_auto_placeholder_ref()
                    .is_some_and(|p| ptr::eq(t, p))
        }) && !allow_placeholder
        {
            return Err(Self::error(
                self,
                written.location,
                Message::new(c"auto in a type-id"),
            ));
        }
        if info.virt_suffix.is_some() {
            return Err(Self::error(
                self,
                written.location,
                Message::new(c"a virt-specifier in a type-id"),
            ));
        }
        if info.r#type.must().layout_flags.c_variably_modified() && use_ != DeclaratorUse::TypeQuery
        {
            let Some(runtime_bounds) = runtime_bounds else {
                return Err(Self::error(
                    self,
                    written.location,
                    Message::new(c"a variably modified type name is unsupported in this context"),
                ));
            };
            *runtime_bounds = self.runtime_type_with_specifier(&specs, info.runtime_bounds)?;
            if !self.repeated_type_bounds_.is_null() {
                let push_result =
                    self.repeated_type_bounds_
                        .with_top_mut(|repeated| -> Result<(), BadAlloc> {
                            let mut bound = info.runtime_bounds.map(ArenaNode::as_ref);
                            while let Some(step) = bound {
                                let expression = match &step.payload {
                                    RuntimeTypeEvaluationPayload::ArrayBound(array) => {
                                        array.get().and_then(Type::runtime_bound_node)
                                    }
                                    _ => None,
                                };
                                repeated.push(OptExprNode(expression))?;
                                bound = step.next.get();
                            }
                            Ok(())
                        });
                if let Some(res) = push_result {
                    res?;
                }
            }
        }
        self.type_id_alignment_.set(
            if info.r#type.map_or(ptr::null(), ptr::from_ref)
                == specs.r#type.map_or(ptr::null(), ptr::from_ref)
            {
                specs.alias_alignment
            } else {
                0
            },
        );
        Ok(info.r#type)
    }

    pub(super) fn c_type_query(
        &self,
        written: &'a TypeId,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        self.repeated_type_bounds_.with_cleared(|| {
            self.unevaluated_
                .set(self.unevaluated_.get().wrapping_add(1));
            let result =
                self.type_id_for_use(written, scope, false, None, DeclaratorUse::TypeQuery)?;
            self.unevaluated_
                .set(self.unevaluated_.get().wrapping_sub(1));
            Ok(result)
        })
    }

    pub(super) fn runtime_type_with_specifier(
        &self,
        specifiers: &Specifiers<'a>,
        suffix: Option<ArenaNode<'a, RuntimeTypeEvaluation>>,
    ) -> Result<Option<ArenaNode<'a, RuntimeTypeEvaluation>>, AnalyzerFailure> {
        let Some(source) = specifiers.type_specifier else {
            return Ok(suffix);
        };
        if source.kind != DeclSpecKind::Decltype {
            return Ok(suffix);
        }
        let prefix = self.graph_.runtime_bounds_ref(source.operand_ptr().cast());
        if prefix.is_none() {
            return Ok(suffix);
        }
        let step = RuntimeTypeEvaluation::alloc_sequence(self.arena_, prefix, suffix)?;
        Ok(Some(step))
    }

    #[inline(never)]
    pub(super) fn c_declaration_specifiers(
        &self,
        decl: Node<'a, SimpleDecl>,
        scope: ArenaNode<'a, Scope>,
        out: &mut Specifiers<'a>,
    ) -> Result<(), AnalyzerFailure> {
        let decl_ref = decl.get();
        let multiple = decl_ref.declarators.len() > 1;
        let (result, bounds) = if multiple {
            self.repeated_type_bounds_.with_frame_out(
                SmallList::<OptExprNode<'a>, 8>::new(),
                || {
                    self.specifiers(
                        decl_ref.specifiers.view(),
                        scope,
                        out,
                        decl_ref.declarators.empty(),
                        false,
                    )
                },
            )
        } else {
            let result = self.repeated_type_bounds_.with_cleared(|| {
                self.specifiers(
                    decl_ref.specifiers.view(),
                    scope,
                    out,
                    decl_ref.declarators.empty(),
                    false,
                )
            });
            (result, SmallList::new())
        };
        result?;
        if out.is_register
            && (out.is_static || out.is_extern || out.is_typedef || out.is_thread_local)
        {
            return Err(Self::error(
                self,
                decl_ref.base_.location,
                Message::new(c"register with an incompatible storage-class specifier"),
            ));
        }
        if out.c_auto_storage {
            if self.declaration_scope(scope.as_ref()).kind != ScopeKind::Block
                || decl_ref.declarators.empty()
                || out.is_static
                || out.is_extern
                || out.is_typedef
                || out.is_thread_local
                || out.is_constexpr
                || out
                    .type_specifier
                    .is_some_and(|ts| ts.kind == DeclSpecKind::CAutoType)
            {
                return Err(Self::error(
                    self,
                    decl_ref.base_.location,
                    Message::new(
                        c"auto with a written type requires a block-scope object without another storage class",
                    ),
                ));
            }
            if out.is_register {
                return Err(Self::error(
                    self,
                    decl_ref.base_.location,
                    Message::new(c"register and auto with a written type"),
                ));
            }
        }
        if out
            .r#type
            .is_some_and(|t| self.auto_placeholder_ref().is_some_and(|p| ptr::eq(t, p)))
            && out
                .type_specifier
                .is_some_and(|ts| ts.kind == DeclSpecKind::CAutoType)
        {
            out.r#type = self.deduce_c_auto_type(decl, out, scope)?;
            return Ok(());
        }
        if out
            .r#type
            .is_none_or(|ty| !ty.layout_flags.c_variably_modified())
        {
            return Ok(());
        }
        let Some(mut plan) = self.runtime_type_with_specifier(out, None)? else {
            return Ok(());
        };
        if multiple && EvaluatesTypeofOperand(Some(plan.as_ref())) {
            let repeated_slot = self.arena_.allocate_uninit::<RepeatedTypeEvaluation>()?;
            let bounds_slice = self
                .arena_
                .alloc_draft_slice_with(bounds.len(), |i| {
                    let mut child = DraftVal::<OptChild<Expr>>::zeroed();
                    child.set_child(|c| c, bounds[i].0);
                    child
                })?
                .publish();
            let repeated = repeated_slot.write_draft_with_self(|_| {
                let mut draft = DraftVal::<'a, RepeatedTypeEvaluation>::zeroed();
                draft.set_value_link_ref(|r| &r.sequence, Some(plan.as_ref()));
                draft.set_opt_child_list(|r| &r.bounds, bounds_slice);
                draft
            });
            plan = RuntimeTypeEvaluation::alloc_repeated(self.arena_, repeated.as_ref(), None)?;
        }
        self.graph_
            .set_runtime_bounds(decl.as_ptr().cast_const().cast(), plan.as_ref())?;
        Ok(())
    }

    pub(super) fn visit_runtime_bounds(
        &self,
        site: Node<'a, Expr>,
        visit: &mut impl FnMut(Node<'a, Expr>) -> Result<(), BadAlloc>,
    ) -> Result<(), BadAlloc> {
        fn walk<'b, F: FnMut(Node<'b, Expr>) -> Result<(), BadAlloc>>(
            mut evaluation: Option<&'b RuntimeTypeEvaluation>,
            visit: &mut F,
        ) -> Result<(), BadAlloc> {
            while let Some(step) = evaluation {
                match &step.payload {
                    RuntimeTypeEvaluationPayload::ArrayBound(array) => {
                        visit(array.get().and_then(Type::runtime_bound_node).must())?;
                    }
                    RuntimeTypeEvaluationPayload::Operand(operand) => {
                        visit(operand.get().must())?;
                    }
                    RuntimeTypeEvaluationPayload::Sequence(sequence) => {
                        walk(sequence.get(), visit)?;
                    }
                    RuntimeTypeEvaluationPayload::Repeated(repeated) => {
                        let repeated = repeated.get().must();
                        walk(repeated.sequence.get(), visit)?;
                        for bound in repeated.bounds.as_slice() {
                            visit(bound.get().must())?;
                        }
                    }
                }
                evaluation = step.next.get();
            }
            Ok(())
        }
        walk(
            self.graph_
                .runtime_bounds_ref(site.as_ptr().cast_const().cast()),
            visit,
        )
    }
}

struct CInferredName<'a> {
    names_: &'a NameLookup<'a>,
    scope_: &'a Scope,
    name_: Option<&'a Identifier>,
}

impl<'a> CInferredName<'a> {
    fn new(
        arena: MonotonicArena<'a>,
        names: &'a NameLookup<'a>,
        scope: ArenaNode<'a, Scope>,
        name: Option<&'a Identifier>,
        placeholder: Option<&'a Type>,
    ) -> Result<Self, BadAlloc> {
        let scope_ref = scope.as_ref();
        if let Some(name) = name {
            let binding = arena.alloc_node(Binding::zeroed(BindingKind::PendingType, 0))?;
            binding.set_link_ref(|b| &b.r#type, placeholder);
            binding.set_identity_link(|b| &b.name, Some(name));
            binding.set_same_link(|b| &b.declared_in, Some(scope));
            let entry = names.entry(scope_ref, name)?;
            names.set_entry_value(entry, Some(binding));
        }
        Ok(Self {
            names_: names,
            scope_: scope_ref,
            name_: name,
        })
    }
}

impl Drop for CInferredName<'_> {
    fn drop(&mut self) {
        if let Some(name) = self.name_ {
            let entry = match self.names_.entry(self.scope_, name) {
                Ok(entry) => entry,
                Err(error) => crate::compat::process::terminate(StringError::Allocation(error)),
            };
            self.names_.set_entry_value(entry, None);
        }
    }
}

impl<'a> Analyzer<'a> {
    fn deduce_c_auto_type(
        &self,
        decl: Node<'a, SimpleDecl>,
        specifiers: &Specifiers<'a>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let decl_ref = decl.get();
        let written = decl_ref.declarators.as_slice().first().must();
        let initializer = written
            .initializer
            .get()
            .must()
            .get()
            .expression
            .get()
            .must();
        let standard = specifiers.type_specifier.must().keyword == TokenKind::KW_AUTO;
        let home = self.declaration_scope_node(scope);
        let mut name: Option<&'a Identifier> = None;
        if standard {
            let identifier = DeclaratorId(written.declarator.get()).must();
            let name_ref = identifier.get().last_component().identifier().must();
            name = Some(name_ref);
            if self
                .names_
                .declared(home.as_ref(), name_ref, LookupFilter::Ordinary)?
                .found()
            {
                return Err(Self::error(
                    self,
                    written.declarator.get().must().location,
                    Message::new(c"an inferred C declaration repeats a name in the same scope"),
                ));
            }
        }
        {
            let _pending = CInferredName::new(
                self.arena_,
                self.names_,
                home,
                name,
                self.auto_placeholder_ref(),
            )?;
            if !self.body_.is_null() {
                self.typed_value(Some(initializer), scope)?;
            } else {
                self.with_body_context_if_null(
                    BodyContext::zeroed,
                    || -> Result<(), AnalyzerFailure> {
                        crate::compat::cpp_try!(self.typed_value(Some(initializer), scope));
                        Ok(())
                    },
                )?;
            }
        }
        let Some(facts) =
            Self::facts_of_ref(initializer.get()).filter(|facts| facts.r#type.get().is_some())
        else {
            return Err(Self::error(
                self,
                initializer.location,
                Message::new(c"initializer for an inferred C type has no value type"),
            ));
        };
        if !standard && facts.flags() & kBitField != 0 {
            return Err(Self::error(
                self,
                initializer.location,
                Message::new(c"__auto_type cannot deduce from a bit-field"),
            ));
        }
        facts.or_flags(kImplicit);
        let decayed = self.decayed(facts)?;
        if IsVoid(decayed) {
            return Err(Self::error(
                self,
                initializer.location,
                Message::new(c"cannot infer a void object"),
            ));
        }
        if specifiers.cv & kRestrict != 0 && !SupportsCRestrict(decayed) {
            return Err(Self::error(
                self,
                decl_ref.base_.location,
                Message::new(c"restrict requires a pointer to an object type"),
            ));
        }
        let mut ty = Some(self.types_.qualified(decayed, specifiers.cv)?);
        for specifier in decl_ref.specifiers.as_slice() {
            if specifier.kind == DeclSpecKind::Vector {
                ty = self.vector_type(
                    ty,
                    specifier.operand().must(),
                    specifier.keyword == TokenKind::KW_SIZEOF,
                    scope,
                    specifier.location,
                )?;
            }
        }
        Ok(ty)
    }

    #[inline(never)]
    pub(super) fn default_template_argument_names(
        &self,
        written: RefNode<'a, TypeId>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        self.template_depth_
            .set(self.template_depth_.get().wrapping_add(1));
        let bound = crate::compat::cpp_try!(self.type_id(written.get(), scope));
        self.template_depth_
            .set(self.template_depth_.get().wrapping_sub(1));
        let key = DefaultKey {
            r#type: written.as_ptr().cast(),
            scope: scope.as_ptr().cast(),
        };
        if let Some(bound) = bound
            && !self.failed()
            && !self.unbound_defaults_.contains(&key)
        {
            crate::compat::cpp_try!(self.unbound_defaults_.insert(&key, &bound));
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn array_bound(
        &self,
        bound: Node<'a, Expr>,
        scope: ArenaNode<'a, Scope>,
        runtime: Option<&mut bool>,
        zero_length: Option<&mut bool>,
    ) -> Result<u64, AnalyzerFailure> {
        let mut value = Constant::zero();
        if self.semantic() && self.template_depth_.get() == 0 {
            let target = self
                .types_
                .fundamental_ref(FundamentalType::UnsignedLongInt);
            crate::compat::cpp_try!(self.integral_constant_operand(bound, scope, target));
        } else if self.semantic() {
            crate::compat::cpp_try!(self.validate_fixed_expression(Some(bound), scope));
        }
        if self.failed() {
            return Ok(1);
        }
        let c_runtime = self.c_source_.get() && runtime.is_some() && self.semantic();
        if c_runtime && !IsIntegralOrUnscopedEnum(bound.facts.get().must().r#type.get().must()) {
            return Err(Self::error(
                self,
                bound.location,
                Message::new(c"a C array bound must have integer type"),
            ));
        }
        if let Some(facts) = bound.facts.get()
            && facts.flags() & kValueDependentUse != 0
        {
            self.names_.note_dependent_use();
        }
        if !crate::compat::cpp_try!(self.integer_constant_expression(
            bound,
            Some(scope),
            &mut value,
            !c_runtime && self.template_depth_.get() == 0 && self.soft_substitution_.get() == 0,
            None,
            false,
        )) {
            if let Some(runtime) = runtime.filter(|_| c_runtime) {
                *runtime = true;
                return Ok(0);
            }
            if self.template_depth_.get() == 0 {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    bound.location,
                    Message::new(c"an array bound that is not an integral constant expression"),
                    false,
                ));
            }
            return Ok(0);
        }
        let value_type = value.r#type.must();
        if self.hosted_.get()
            && value.bits == 0
            && self.soft_substitution_.get() == 0
            && value_type.kind != TypeKind::Enum
        {
            if let Some(zero_length) = zero_length {
                *zero_length = true;
            }
            return Ok(0);
        }
        if self.template_depth_.get() != 0
            && (value.bits == 0 || (IsSignedConstant(&value) && (value.bits as i64) < 0))
        {
            return Ok(0);
        }
        let failure = if value_type.kind == TypeKind::Enum
            && value_type.entity.get_as::<EnumEntity>().must().scoped.get()
        {
            Some(c"a scoped enumeration value is not an array bound")
        } else if IsSignedConstant(&value) && (value.bits as i64) < 0 {
            Some(c"negative array bound")
        } else if value.bits == 0 {
            Some(c"array bound is zero")
        } else {
            None
        };
        if let Some(failure) = failure {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                bound.location,
                Message::new(failure),
                false,
            ));
            return Ok(1);
        }
        Ok(value.bits)
    }
}

fn EvaluatesTypeofOperand(mut step: Option<&RuntimeTypeEvaluation>) -> bool {
    while let Some(current) = step {
        match &current.payload {
            RuntimeTypeEvaluationPayload::Operand(_) => return true,
            RuntimeTypeEvaluationPayload::Sequence(seq) => {
                if EvaluatesTypeofOperand(seq.get()) {
                    return true;
                }
            }
            RuntimeTypeEvaluationPayload::ArrayBound(_)
            | RuntimeTypeEvaluationPayload::Repeated(_) => {}
        }
        step = current.next.get();
    }
    false
}

impl<'a> Analyzer<'a> {
    pub(super) fn complete_pointee(
        &self,
        pointer: &'a Type,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let element = pointer.unqualified_type().element_type().must();
        if self.c_source_.get() && (IsVoid(element) || element.kind == TypeKind::Function) {
            let message = if element.kind == TypeKind::Function {
                c"arithmetic on a function pointer is a GNU C extension"
            } else {
                c"arithmetic on a void pointer is a GNU C extension"
            };
            if self.c_explicit_extension_.get() {
                return Ok(true);
            }
            if let Some(positions) = self.positions_.get() {
                if positions.allow_gnu_c_extension(location, message)? {
                    return Ok(true);
                }
            } else {
                return Ok(true);
            }
            return Self::substitution_error(self, location, Message::new(message), false);
        }
        if IsVoid(element)
            || (element.kind == TypeKind::Array
                && !element.has_array_bound()
                && element.owner.is_null()
                && !element.runtime_array())
        {
            return Self::substitution_error(
                self,
                location,
                Message::new(c"arithmetic on a pointer to an incomplete type"),
                false,
            );
        }
        let cls = ClassOfRef(element);
        if cls.is_some() && !self.require_complete(cls)? {
            return Self::substitution_error(
                self,
                location,
                Message::new(c"arithmetic on a pointer to an incomplete class"),
                true,
            );
        }
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn declaration_mode_type(
        &self,
        ty: Option<&'a Type>,
        specifiers: Option<&Specifiers<'a>>,
        attributes: Option<RefNode<'_, Attribute>>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        declaration_modes(
            ty,
            specifiers.map(|s| s.mode_specifiers),
            attributes,
            |ty, mode, location| self.mode_type(ty, mode, location),
        )
    }

    #[inline(never)]
    pub(super) fn mode_type(
        &self,
        ty: Option<&'a Type>,
        mode: Option<&Identifier>,
        location: u32,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let Some(ty) = ty else {
            return Ok(None);
        };
        let mode = mode.must();
        let Some((representation, complex)) =
            select_machine_mode(mode, || self.types_.layout().long_bytes)
        else {
            return Err(Self::error(
                self,
                location,
                Message::new(c"an unknown or unsupported scalar machine mode"),
            ));
        };
        self.apply_mode(ty, representation, location, complex)
    }

    #[inline(never)]
    pub(super) fn filter_mode_alias(&self, specifiers: &mut Specifiers<'a>) {
        if let Some(ty) = specifiers.r#type
            && self.dependent_type(ty)
        {
            specifiers.mode_specifiers = dependent_mode_suffix(specifiers.mode_specifiers);
        }
    }

    #[inline(never)]
    pub(super) fn apply_mode(
        &self,
        ty: &'a Type,
        target: FundamentalType,
        location: u32,
        complex_mode: bool,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let base = ty.unqualified_type();
        let (integer_mode, prefix) = machine_mode_prefix(base, target);
        if matches!(prefix, ModePrefix::Unchanged) {
            return Ok(Some(ty));
        }
        if matches!(prefix, ModePrefix::AskDependence) && self.dependent_type(base) {
            let mode = crate::compat::cpp_try!(
                self.types_
                    .mode(base, target, complex_mode)
                    .map_err(AnalyzerFailure::Allocation)
            );
            return self
                .types_
                .qualified(mode, ty.cv)
                .map(Some)
                .map_err(AnalyzerFailure::Allocation);
        }
        let representation =
            match machine_mode_application(base, target, complex_mode, integer_mode) {
                ModeApplication::Concrete(result) => {
                    let representation = self.types_.fundamental_ref(result).must();
                    if complex_mode {
                        crate::compat::cpp_try!(
                            self.types_
                                .complex(representation)
                                .map_err(AnalyzerFailure::Allocation)
                        )
                    } else {
                        representation
                    }
                }
                ModeApplication::Invalid(message) => {
                    return Err(Self::error(self, location, Message::new(message)));
                }
            };
        self.types_
            .qualified(representation, ty.cv)
            .map(Some)
            .map_err(AnalyzerFailure::Allocation)
    }
}

#[path = "analyzer_types/declarators.rs"]
mod declarators;
#[path = "analyzer_types/specifiers.rs"]
mod specifiers;
