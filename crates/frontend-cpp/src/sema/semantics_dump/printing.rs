//! Translation of dev/src/sema/semantics_dump.cpp.
//! The printer borrows immutable analyzed records.
#![forbid(unsafe_code)]
use super::ast_declarations_h::*;
use super::ast_expressions_h::*;
use super::ast_names_h::NameComponentKind;
use super::ast_statements_h::*;
use super::ast_types_h::{DeclSpecKind, Initializer, InitializerKind};
use super::entity_records_h::{
    ClassEntity, EntityKind, EnumEntity, EnumeratorEntity, VariableEntity,
};
use super::expression_facts_h::*;
use super::function_records_h::FunctionEntity;
use super::fundamental_type_h::{FundamentalType, FundamentalTypeName};
use super::integral_arithmetic_h::{ConvertIntegral, IntegralKind, IntegralKindOf, IsSignedType};
use super::semantic_graph_h::{Binding, BindingKind, Scope, ScopeKind};
use super::semantic_types_h::{RefQualifier, Type, TypeKind, kConst, kRestrict, kVolatile};
use super::semantic_unit_h::SemanticGraph;
use super::string_literals_cpp::ReadLinkedStringCodeUnits;
use super::template_addresses_cpp::AddressArgument;
use super::token_kind_h::{TokenKind, TokenKindName, TokenKindSpelling_alternative};
use crate::compat::node::Must as _;
use crate::compat::{
    arena_slice::OptChildList,
    byte_string::{ByteString, StringError},
    decimal,
    deque::Deque,
    derived::GraphRef,
    node::{Node, RefNode},
    output_stream::OutputStream,
    pointer_set::PointerSet,
    vector,
};
use std::ptr;

// An admitted, analyzed graph with no mutation during either dump. The wrappers
// keep input provenance private, so pure formatting cannot manufacture a label,
// enumerator or derived entity from an arbitrary raw identity.
#[derive(Clone, Copy)]
pub(super) struct TypesDumpGraph<'a>(&'a SemanticGraph<'a>);

impl<'a> TypesDumpGraph<'a> {
    pub(super) fn admit(graph: &'a SemanticGraph<'a>) -> Self {
        Self(graph)
    }

    pub(super) fn global(self) -> TypesDumpScope<'a> {
        TypesDumpScope(self.0.global.get().must())
    }
}

#[derive(Clone, Copy)]
#[repr(transparent)]
pub(super) struct TypesDumpScope<'a>(&'a Scope);

const _: () = assert!(
    std::mem::size_of::<TypesDumpScope<'_>>() == std::mem::size_of::<*const Scope>()
        && std::mem::size_of::<(TypesDumpScope<'_>, u32)>()
            == std::mem::size_of::<(*const Scope, u32)>()
);

impl<'a> TypesDumpScope<'a> {
    pub(super) fn kind(self) -> ScopeKind {
        self.0.kind
    }

    pub(super) fn label(self) -> Option<&'a [u8]> {
        self.0.label.as_bytes()
    }

    pub(super) fn dumped(self) -> bool {
        self.0.dumped()
    }

    pub(super) fn bindings(self) -> Option<TypesDumpBinding<'a>> {
        self.0.bindings.get().map(TypesDumpBinding)
    }

    pub(super) fn children(self) -> Option<Self> {
        self.0.children.get().map(Self)
    }

    pub(super) fn next_sibling(self) -> Option<Self> {
        self.0.next_sibling.get().map(Self)
    }
}

#[derive(Clone, Copy)]
pub(super) struct TypesDumpBinding<'a>(&'a Binding);

impl<'a> TypesDumpBinding<'a> {
    pub(super) fn kind(self) -> BindingKind {
        self.0.kind
    }

    pub(super) fn next(self) -> Option<Self> {
        self.0.next.get().map(Self)
    }

    pub(super) fn hidden(self) -> bool {
        self.0.hidden()
    }

    pub(super) fn scoped(self) -> bool {
        self.0.scoped()
    }

    pub(super) fn key(self) -> TokenKind {
        self.0.key.get()
    }

    pub(super) fn identifier(self) -> Option<&'a [u8]> {
        self.0
            .name
            .borrow()
            .map(|name| name.spelling_cstr().to_bytes())
    }

    pub(super) fn name(self) -> &'a [u8] {
        if let Some(label) = self.0.label.as_bytes() {
            return label;
        }
        if let Some(name) = self.identifier() {
            return name;
        }
        self.entity().map_or(b"", TypesDumpEntity::label)
    }

    pub(super) fn declaration(self) -> Option<Self> {
        self.0.declaration.get().map(Self)
    }

    pub(super) fn entity(self) -> Option<TypesDumpEntity<'a>> {
        self.0.entity.handle().map(TypesDumpEntity)
    }

    pub(super) fn ty(self) -> Option<TypesDumpType<'a>> {
        self.0.r#type.get().map(TypesDumpType)
    }
}

#[derive(Clone, Copy)]
pub(super) struct TypesDumpEntity<'a>(GraphRef<'a, super::entity_records_h::Entity>);

impl<'a> TypesDumpEntity<'a> {
    pub(super) fn kind(self) -> EntityKind {
        self.0.kind()
    }

    pub(super) fn class_key(self) -> TokenKind {
        self.0.downcast::<ClassEntity>().must().get().key.get()
    }

    pub(super) fn scoped(self) -> bool {
        self.0.downcast::<EnumEntity>().must().get().scoped.get()
    }

    pub(super) fn identifier(self) -> Option<&'a [u8]> {
        self.0
            .get()
            .name
            .borrow()
            .map(|name| name.spelling_cstr().to_bytes())
    }

    pub(super) fn label(self) -> &'a [u8] {
        let label = if let Some(class) = self.0.downcast::<ClassEntity>() {
            class.get().label.as_bytes()
        } else if let Some(enumeration) = self.0.downcast::<EnumEntity>() {
            enumeration.get().label.as_bytes()
        } else {
            None
        };
        label.or_else(|| self.identifier()).unwrap_or(b"")
    }

    pub(super) fn ty(self) -> Option<TypesDumpType<'a>> {
        self.0.get().r#type.get().map(TypesDumpType)
    }

    pub(super) fn enumerator(self) -> TypesDumpEnumerator {
        use super::integral_arithmetic_h::IsWideIntegral;
        let enumerator = self.0.downcast::<EnumeratorEntity>().must();
        let ty = enumerator.get().value.type_ref();
        if enumerator.get().is_wide() && ty.is_some_and(IsWideIntegral) {
            TypesDumpEnumerator::Wide(wide_enumerator_parts(enumerator))
        } else {
            TypesDumpEnumerator::Short {
                bits: enumerator.get().value.bits.get(),
                signed: IsSignedType(ty),
            }
        }
    }
}

pub(super) enum TypesDumpEnumerator {
    Short { bits: u64, signed: bool },
    Wide(WideEnumeratorParts),
}

pub(super) struct WideEnumeratorParts {
    pub(super) high: u64,
    pub(super) low: u64,
    pub(super) signed: bool,
}

fn wide_enumerator_parts(enumerator: GraphRef<'_, EnumeratorEntity>) -> WideEnumeratorParts {
    let high = super::entity_records_h::wide_enumerator_high(enumerator).must();
    let value = &enumerator.get().value;
    WideEnumeratorParts {
        high,
        low: value.bits.get(),
        signed: IsSignedType(value.type_ref()),
    }
}

#[derive(Clone, Copy)]
pub(super) struct TypesDumpType<'a>(&'a Type);

impl<'a> TypesDumpType<'a> {
    pub(super) fn data(self) -> &'a Type {
        self.0
    }

    pub(super) fn entity(self) -> Option<TypesDumpEntity<'a>> {
        self.0.entity.handle().map(TypesDumpEntity)
    }

    pub(super) fn element(self) -> Self {
        Self(self.0.element_type().must())
    }

    pub(super) fn owner(self) -> Self {
        Self(self.0.owner_type().must())
    }

    pub(super) fn parameter(self, i: usize) -> Self {
        Self(self.0.param_list()[i])
    }
}

fn ClassKeySpelling(key: TokenKind) -> &'static [u8] {
    match key {
        TokenKind::KW_CLASS => b"class",
        TokenKind::KW_UNION => b"union",
        _ => b"struct",
    }
}

fn CategorySpelling(category: ValueCategory) -> &'static [u8] {
    match category {
        ValueCategory::LValue => b"lvalue",
        ValueCategory::XValue => b"xvalue",
        _ => b"prvalue",
    }
}

fn AppendCv(cv: u8, out: &mut ByteString) -> Result<(), StringError> {
    if cv & kConst != 0 {
        crate::compat::cpp_try!(out.append(b"const "));
    }
    if cv & kVolatile != 0 {
        crate::compat::cpp_try!(out.append(b"volatile "));
    }
    if cv & kRestrict != 0 {
        out.append(b"restrict ")?;
    }
    Ok(())
}

fn ClassLabel(entity: &ClassEntity) -> &[u8] {
    if let Some(label) = entity.local_label.as_bytes() {
        return label;
    }
    if let Some(label) = entity.label.as_bytes() {
        return label;
    }
    entity
        .base
        .name
        .borrow()
        .map_or(b"" as &[u8], |name| name.spelling_cstr().to_bytes())
}

fn EnumLabel(entity: &EnumEntity) -> &[u8] {
    if let Some(label) = entity.label.as_bytes() {
        return label;
    }
    entity
        .base
        .name
        .borrow()
        .map_or(b"" as &[u8], |name| name.spelling_cstr().to_bytes())
}

fn AppendQualifier(
    mut scope: Option<&Scope>,
    out: &mut ByteString,
    types: bool,
) -> Result<(), StringError> {
    let mut parts: Vec<&[u8]> = Vec::new();
    while let Some(current) = scope {
        if current.kind == ScopeKind::Namespace {
            let entity = current.entity.get();
            if entity.is_none_or(|entity| entity.name.is_null()) {
                if current.parent.is_null() {
                    break;
                }
                if types {
                    crate::compat::cpp_try!(vector::push(&mut parts, b"_GLOBAL__N_1" as &[u8]));
                }
                scope = current.parent.get();
                continue;
            }
            let entity = entity.must();
            crate::compat::cpp_try!(vector::push(
                &mut parts,
                entity.name.borrow().must().spelling_cstr().to_bytes(),
            ));
            scope = current.parent.get();
            continue;
        }
        if current.kind == ScopeKind::Class
            && let Some(entity) = current.entity.get_as::<ClassEntity>()
        {
            crate::compat::cpp_try!(vector::push(&mut parts, ClassLabel(entity)));
            scope = current.parent.get();
            continue;
        }
        if current.kind == ScopeKind::Enum || current.kind == ScopeKind::TemplateParameters {
            scope = current.parent.get();
            continue;
        }
        break;
    }
    for i in (0..parts.len()).rev() {
        crate::compat::cpp_try!(out.append(parts[i]));
        crate::compat::cpp_try!(out.append(b"::"));
    }
    Ok(())
}

fn AppendClassName(entity: &ClassEntity, out: &mut ByteString) -> Result<(), StringError> {
    crate::compat::cpp_try!(AppendQualifier(entity.base.owner.get(), out, true));
    out.append(ClassLabel(entity))
}

#[derive(Clone, Copy)]
struct ObjectPointer<'a> {
    object: &'a Type,
    cv: u8,
}

fn AppendObjectPointer(
    pointer: &ObjectPointer<'_>,
    out: &mut ByteString,
) -> Result<(), StringError> {
    crate::compat::cpp_try!(out.append(b"pointer to "));
    crate::compat::cpp_try!(AppendCv(pointer.cv, out));
    AppendType(pointer.object, out)
}

fn AppendFunctionSuffix(
    r#type: &Type,
    object: Option<&ObjectPointer<'_>>,
    out: &mut ByteString,
) -> Result<(), StringError> {
    crate::compat::cpp_try!(out.append(b"function of ("));
    let mut first = true;
    if let Some(object) = object {
        crate::compat::cpp_try!(AppendObjectPointer(object, out));
        first = false;
    }
    for &parameter in r#type.param_list() {
        if !first {
            crate::compat::cpp_try!(out.append(b", "));
        }
        first = false;
        crate::compat::cpp_try!(AppendType(parameter, out));
    }
    if r#type.variadic {
        crate::compat::cpp_try!(out.append(if first { b"..." } else { b", ..." }));
    }
    out.push_back(b')')
}

fn TypeReference(r#type: &Type) -> bool {
    r#type.kind == TypeKind::LValueReference || r#type.kind == TypeKind::RValueReference
}

fn AppendType(r#type: &Type, out: &mut ByteString) -> Result<(), StringError> {
    let mut type_ref = r#type.canonical_type();
    loop {
        if type_ref.kind != TypeKind::Array
            && type_ref.kind != TypeKind::Function
            && !TypeReference(type_ref)
        {
            crate::compat::cpp_try!(AppendCv(type_ref.cv, out));
        }
        match type_ref.kind {
            TypeKind::Fundamental => {
                crate::compat::cpp_try!(
                    out.append(FundamentalTypeName(type_ref.fundamental).to_bytes())
                );
                return Ok(());
            }
            TypeKind::BitInt => {
                if type_ref.fundamental == FundamentalType::UnsignedInt {
                    out.append(b"unsigned ")?;
                }
                let mut spelling = crate::compat::cpp_try!(decimal::unsigned(type_ref.bound));
                crate::compat::cpp_try!(spelling.insert_prefix(b"_BitInt("));
                crate::compat::cpp_try!(spelling.push_back(b')'));
                return out.append(spelling.as_bytes());
            }
            TypeKind::Class => {
                let entity = type_ref.class_entity().must();
                crate::compat::cpp_try!(out.append(ClassKeySpelling(entity.key.get())));
                crate::compat::cpp_try!(out.push_back(b' '));
                crate::compat::cpp_try!(AppendClassName(entity, out));
                return Ok(());
            }
            TypeKind::Enum => {
                let entity = type_ref.enum_entity().must();
                crate::compat::cpp_try!(out.append(if entity.scoped.get() {
                    b"enum class "
                } else {
                    b"enum "
                }));
                crate::compat::cpp_try!(out.append(EnumLabel(entity)));
                return Ok(());
            }
            TypeKind::TemplateParameter => {
                crate::compat::cpp_try!(out.append(b"typename "));
                crate::compat::cpp_try!(
                    out.append(
                        type_ref
                            .entity
                            .get()
                            .must()
                            .name
                            .borrow()
                            .map_or(b"" as &[u8], |name| name.spelling_cstr().to_bytes()),
                    )
                );
                return Ok(());
            }
            TypeKind::Value => {
                if AddressArgument(type_ref) {
                    crate::compat::cpp_try!(out.append(if type_ref.entity.is_null() {
                        b"nullptr"
                    } else if TypeReference(type_ref.element_type().must()) {
                        b""
                    } else {
                        b"&"
                    }));
                    crate::compat::cpp_try!(
                        out.append(
                            type_ref
                                .entity
                                .get()
                                .and_then(|entity| entity.name.borrow())
                                .map_or(b"" as &[u8], |name| name.spelling_cstr().to_bytes()),
                        )
                    );
                    return Ok(());
                }
                if IsSignedType(type_ref.element_type()) {
                    crate::compat::cpp_try!(out.append(
                        crate::compat::cpp_try!(decimal::signed(type_ref.bound as i64)).as_bytes(),
                    ));
                } else {
                    crate::compat::cpp_try!(out.append(
                        crate::compat::cpp_try!(decimal::unsigned(type_ref.bound)).as_bytes(),
                    ));
                }
                return Ok(());
            }
            TypeKind::Pack => {
                crate::compat::cpp_try!(out.append(b"pack of ("));
                for (i, &parameter) in type_ref.param_list().iter().enumerate() {
                    if i != 0 {
                        crate::compat::cpp_try!(out.append(b", "));
                    }
                    crate::compat::cpp_try!(AppendType(parameter, out));
                }
                crate::compat::cpp_try!(out.push_back(b')'));
                return Ok(());
            }
            TypeKind::Expansion => crate::compat::cpp_try!(out.append(b"expansion of ")),
            TypeKind::BoundPack => crate::compat::cpp_try!(out.append(b"bound ")),
            TypeKind::TemplateTemplateParameter => {
                crate::compat::cpp_try!(out.append(b"template-parameter "));
                crate::compat::cpp_try!(
                    out.append(
                        type_ref
                            .entity
                            .get()
                            .must()
                            .name
                            .borrow()
                            .map_or(b"" as &[u8], |name| name.spelling_cstr().to_bytes()),
                    )
                );
                return Ok(());
            }
            TypeKind::Template => {
                crate::compat::cpp_try!(out.append(b"template "));
                crate::compat::cpp_try!(
                    out.append(
                        type_ref
                            .entity
                            .get()
                            .must()
                            .name
                            .borrow()
                            .map_or(b"" as &[u8], |name| name.spelling_cstr().to_bytes()),
                    )
                );
                return Ok(());
            }
            TypeKind::Pointer => crate::compat::cpp_try!(out.append(b"pointer to ")),
            TypeKind::LValueReference => {
                crate::compat::cpp_try!(out.append(b"lvalue-reference to "))
            }
            TypeKind::RValueReference => {
                crate::compat::cpp_try!(out.append(b"rvalue-reference to "))
            }
            TypeKind::MemberPointer => {
                crate::compat::cpp_try!(out.append(b"member-pointer of "));
                crate::compat::cpp_try!(AppendType(type_ref.owner_type().must(), out,));
                crate::compat::cpp_try!(out.append(b" to "));
            }
            TypeKind::Array => {
                crate::compat::cpp_try!(out.append(b"array of "));
                crate::compat::cpp_try!(
                    out.append(
                        crate::compat::cpp_try!(decimal::unsigned(type_ref.bound)).as_bytes(),
                    )
                );
                crate::compat::cpp_try!(out.push_back(b' '));
            }
            TypeKind::Complex => crate::compat::cpp_try!(out.append(b"complex ")),
            TypeKind::BlockPointer => crate::compat::cpp_try!(out.append(b"block-pointer to ")),
            TypeKind::Mode => {
                crate::compat::cpp_try!(out.append(if type_ref.bound != 0 {
                    b"complex mode of "
                } else {
                    b"mode of "
                }))
            }
            TypeKind::Vector => {
                crate::compat::cpp_try!(out.append(b"vector of "));
                crate::compat::cpp_try!(
                    out.append(
                        crate::compat::cpp_try!(decimal::unsigned(type_ref.bound)).as_bytes(),
                    )
                );
                crate::compat::cpp_try!(out.push_back(b' '));
            }
            TypeKind::Function => {
                crate::compat::cpp_try!(AppendFunctionSuffix(type_ref, None, out));
                if type_ref.function_cv & kConst != 0 {
                    crate::compat::cpp_try!(out.append(b" const"));
                }
                if type_ref.function_cv & kVolatile != 0 {
                    crate::compat::cpp_try!(out.append(b" volatile"));
                }
                if type_ref.r#ref != RefQualifier::None {
                    crate::compat::cpp_try!(out.append(
                        if type_ref.r#ref == RefQualifier::LValue {
                            b" &"
                        } else {
                            b" &&"
                        },
                    ));
                }
                crate::compat::cpp_try!(out.append(b" returning "));
            }
            _ => {}
        }
        type_ref = type_ref.element_type().must();
    }
}

fn AppendValue(bits: u64, r#type: Option<&Type>, out: &mut ByteString) -> Result<(), StringError> {
    if IsSignedType(r#type) && (bits as i64) < 0 {
        crate::compat::cpp_try!(out.push_back(b'-'));
        crate::compat::cpp_try!(out.append(
            crate::compat::cpp_try!(decimal::unsigned(0u64.wrapping_sub(bits))).as_bytes()
        ));
    } else {
        crate::compat::cpp_try!(
            out.append(crate::compat::cpp_try!(decimal::unsigned(bits)).as_bytes())
        );
    }
    Ok(())
}

// Each queued kind selects the fields that are read when the item is popped.
// Expr carries a syntax node and may carry an explicit type and category.
// This, Address and ObjectCast carry a type, and Storage carries a binding.
#[derive(Clone, Copy)]
enum ItemKind {
    Expr,
    This,
    Storage,
    Address,
    ObjectCast,
}

#[derive(Clone, Copy)]
struct Item<'a> {
    kind: ItemKind,
    bare: bool,
    retyped: bool,
    category: ValueCategory,
    depth: u32,
    cv: u8,
    expr: Option<Node<'a, Expr>>,
    r#type: Option<&'a Type>,
    binding: Option<&'a Binding>,
}

fn WithoutParentheses<'a>(mut expr: Node<'a, Expr>) -> Node<'a, Expr> {
    while let Some(paren) = expr.downcast::<ParenExpr>() {
        expr = paren.get().inner.get();
    }
    expr
}

impl<'a> Item<'a> {
    // C++ Item() value-initialization, including first enum values/nulls.
    fn empty() -> Self {
        Self {
            kind: ItemKind::Expr,
            bare: false,
            retyped: false,
            category: ValueCategory::LValue,
            depth: 0,
            cv: 0,
            expr: None,
            r#type: None,
            binding: None,
        }
    }
}

struct Printer<'a, 'out, 'g, O: OutputStream> {
    // Physical reversal preserves C++ member destruction after ~Printer flush.
    units_: Vec<u64>,
    scheduled_: PointerSet<FunctionEntity>,
    members_: Deque<&'a FunctionEntity>,
    implicit_: Deque<&'a FunctionEntity>,
    stack_: Vec<Item<'a>>,
    function_: Option<&'a FunctionEntity>,
    line_: ByteString,
    out_: &'out mut O,
    graph_: &'a SemanticGraph<'g>,
}

impl<'a, 'out, 'g, O: OutputStream> Printer<'a, 'out, 'g, O> {
    fn new(graph: &'a SemanticGraph<'g>, out: &'out mut O) -> Result<Self, StringError> {
        let line_ = ByteString::new();
        let stack_ = Vec::new();
        let implicit_ = crate::compat::cpp_try!(Deque::new());
        let members_ = crate::compat::cpp_try!(Deque::new());
        let scheduled_ = PointerSet::new();
        let units_ = Vec::new();
        Ok(Self {
            graph_: graph,
            out_: out,
            line_,
            function_: None,
            stack_,
            implicit_,
            members_,
            scheduled_,
            units_,
        })
    }

    // The printer is the unique local of PrintSemanticsDump; nothing else
    // holds its address and its methods reach only the finished graph, the
    // output stream and its own members, so they take &mut self.
    fn begin(&mut self, depth: u32) -> Result<(), StringError> {
        Self::begin_line(&mut self.line_, depth)
    }

    fn begin_line(line: &mut ByteString, depth: u32) -> Result<(), StringError> {
        let n = depth.wrapping_mul(2) as usize;
        let len = line.len();
        line.resize(len + n, b' ')
    }

    fn end(&mut self) -> Result<(), StringError> {
        Self::end_line(&mut self.line_, self.out_)
    }

    fn end_line(line: &mut ByteString, out: &mut O) -> Result<(), StringError> {
        crate::compat::cpp_try!(line.push_back(b'\n'));
        if line.len() > (1 << 16) {
            Self::flush_line(line, out);
        }
        Ok(())
    }

    fn flush(&mut self) {
        Self::flush_line(&mut self.line_, self.out_);
    }

    fn flush_line(line: &mut ByteString, out: &mut O) {
        out.write(line.as_bytes());
        line.erase_suffix(0);
    }

    fn simple_line(&mut self, depth: u32, t: &[u8]) -> Result<(), StringError> {
        crate::compat::cpp_try!(self.begin(depth));
        crate::compat::cpp_try!(self.line_.append(t));
        self.end()
    }

    fn unit(&mut self, unit: RefNode<'a, TranslationUnit>) -> Result<(), StringError> {
        crate::compat::cpp_try!(self.simple_line(0, b"translation-unit"));
        crate::compat::cpp_try!(self.declarations(&unit.get().declarations, 1, false));
        self.trailing()
    }

    fn declarations(
        &mut self,
        list: &'a OptChildList<Decl>,
        depth: u32,
        block: bool,
    ) -> Result<(), StringError> {
        for decl in list.iter() {
            crate::compat::cpp_try!(self.declaration(decl.get().must(), depth, block,));
        }
        Ok(())
    }

    fn declaration(
        &mut self,
        decl: Node<'a, Decl>,
        depth: u32,
        block: bool,
    ) -> Result<(), StringError> {
        match decl.kind {
            DeclKind::Namespace => {
                let ns = decl.cast::<NamespaceDecl>();
                crate::compat::cpp_try!(self.begin(depth));
                crate::compat::cpp_try!(self.line_.append(b"namespace-definition "));
                crate::compat::cpp_try!(self.line_.append(
                    ns.name.get().map_or(b"<unnamed>" as &[u8], |name| {
                        name.spelling_cstr().to_bytes()
                    }),
                ));
                crate::compat::cpp_try!(self.end());
                self.declarations(&ns.get().declarations, depth.wrapping_add(1), false)
            }
            DeclKind::Linkage => {
                self.declarations(&decl.cast::<LinkageDecl>().get().declarations, depth, block)
            }
            DeclKind::Simple => self.simple(decl.cast::<SimpleDecl>(), depth, block),
            DeclKind::Alias => {
                let alias = decl.cast::<AliasDecl>();
                if let Some(declared) = alias.get().declared.get() {
                    crate::compat::cpp_try!(self.declared(declared, None, depth));
                }
                Ok(())
            }
            DeclKind::Function => {
                let f = decl.cast::<FunctionDecl>();
                let Some(declared) = f.get().declared.get() else {
                    return Ok(());
                };
                let entity = declared.entity.get_as::<FunctionEntity>().must();
                if !entity.inline_member.get() {
                    crate::compat::cpp_try!(self.function_definition(
                        entity,
                        Some(&f.get().body),
                        depth,
                    ));
                }
                Ok(())
            }
            DeclKind::SpecialMember => {
                let s = decl.cast::<SpecialMemberDecl>();
                let Some(declared) = s.get().declared.get() else {
                    return Ok(());
                };
                let entity = declared.entity.get_as::<FunctionEntity>().must();
                let defaulted = s
                    .get()
                    .initializer
                    .get()
                    .is_some_and(|init| init.kind == InitializerKind::Default);
                if s.definition || defaulted {
                    self.function_definition(
                        entity,
                        if s.definition {
                            Some(&s.get().body)
                        } else {
                            None
                        },
                        depth,
                    )
                } else if block {
                    self.function_declaration(entity, depth)
                } else {
                    Ok(())
                }
            }
            DeclKind::Class => {
                let s = &decl.cast::<ClassDecl>().get().specifier;
                if s.kind == DeclSpecKind::Class
                    && let Some(storage) = s
                        .class_specifier()
                        .and_then(|specifier| specifier.get().storage.get())
                {
                    if block {
                        crate::compat::cpp_try!(self.simple_line(depth, b"simple-declaration"));
                    }
                    crate::compat::cpp_try!(
                        self.storage(storage, if block { depth.wrapping_add(1) } else { depth },)
                    );
                    return Ok(());
                }
                if block && s.kind != DeclSpecKind::Class {
                    crate::compat::cpp_try!(self.simple_line(depth, b"simple-declaration"));
                }
                Ok(())
            }
            DeclKind::Enum => {
                if block {
                    crate::compat::cpp_try!(self.simple_line(depth, b"simple-declaration"));
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn simple(
        &mut self,
        decl: Node<'a, SimpleDecl>,
        depth: u32,
        block: bool,
    ) -> Result<(), StringError> {
        let mut anonymous: Option<RefNode<'a, ClassSpecifier>> = None;
        for s in decl.get().specifiers.iter() {
            if s.kind == DeclSpecKind::Class
                && let Some(specifier) = s.class_specifier()
                && !specifier.get().storage.is_null()
            {
                anonymous = Some(specifier);
            }
        }
        if block {
            crate::compat::cpp_try!(self.simple_line(depth, b"simple-declaration"));
        }
        let inner = if block { depth.wrapping_add(1) } else { depth };
        if let Some(anonymous) = anonymous {
            crate::compat::cpp_try!(self.storage(anonymous.get().storage.get().must(), inner,));
        }
        for init in decl.get().declarators.iter() {
            if let Some(declared) = init.declared.get() {
                crate::compat::cpp_try!(self.declared(declared, init.initializer.get(), inner));
            }
        }
        Ok(())
    }

    fn declared(
        &mut self,
        binding: &'a Binding,
        initializer: Option<RefNode<'a, Initializer>>,
        depth: u32,
    ) -> Result<(), StringError> {
        match binding.kind {
            BindingKind::TypeAlias => {
                crate::compat::cpp_try!(self.begin(depth));
                crate::compat::cpp_try!(self.line_.append(b"type-alias "));
                crate::compat::cpp_try!(
                    self.line_.append(
                        binding
                            .name
                            .borrow()
                            .map_or(b"" as &[u8], |name| name.spelling_cstr().to_bytes()),
                    )
                );
                crate::compat::cpp_try!(self.line_.push_back(b' '));
                crate::compat::cpp_try!(AppendType(binding.r#type.get().must(), &mut self.line_,));
                self.end()
            }
            BindingKind::Function => {
                if initializer.is_none_or(|init| init.kind != InitializerKind::Delete) {
                    crate::compat::cpp_try!(self.function_declaration(
                        binding.entity.get_as::<FunctionEntity>().must(),
                        depth,
                    ));
                }
                Ok(())
            }
            BindingKind::Variable => self.variable(binding, initializer, depth),
            _ => Ok(()),
        }
    }

    fn variable(
        &mut self,
        binding: &'a Binding,
        initializer: Option<RefNode<'a, Initializer>>,
        depth: u32,
    ) -> Result<(), StringError> {
        let entity = binding.entity.get_as::<VariableEntity>().must();
        let binding_type = binding.r#type.get().must();
        crate::compat::cpp_try!(self.begin(depth));
        crate::compat::cpp_try!(self.line_.append(b"variable "));
        crate::compat::cpp_try!(
            self.line_.append(
                binding
                    .label
                    .as_bytes()
                    .or_else(|| {
                        binding
                            .name
                            .borrow()
                            .map(|name| name.spelling_cstr().to_bytes())
                    })
                    .unwrap_or(b""),
            )
        );
        crate::compat::cpp_try!(self.line_.push_back(b' '));
        crate::compat::cpp_try!(AppendType(binding_type, &mut self.line_));
        crate::compat::cpp_try!(self.end());
        let inner = depth.wrapping_add(1);
        if let Some(init) = initializer
            && crate::compat::cpp_try!(self.string_initializer(binding_type, init, inner))
        {
            return Ok(());
        }
        if !entity.constructor.is_null() && (initializer.is_some() || !entity.is_extern.get()) {
            let name = binding
                .label
                .as_bytes()
                .unwrap_or_else(|| binding.name.borrow().must().spelling_cstr().to_bytes());
            crate::compat::cpp_try!(self.constructor_action(entity, name, initializer, inner));
            return Ok(());
        }
        let Some(initializer) = initializer else {
            return Ok(());
        };
        match initializer.kind {
            InitializerKind::Assign | InitializerKind::Braced => {
                let expr = initializer.get().expression.get().must();
                let facts = WithoutParentheses(expr).get().facts.get();
                if entity.is_constexpr.get()
                    && let Some(facts) = facts
                    && let Some(conversion) = facts.conversion.borrow()
                    && conversion.second == ValueConversion::None
                    && conversion.form == ConversionForm::Standard
                    && !TypeReference(entity.base.r#type.get().must())
                {
                    self.expression_retyped(expr, inner, entity.base.r#type.get())
                } else {
                    self.expression(expr, inner)
                }
            }
            InitializerKind::Parenthesized => {
                let arguments = &initializer.get().arguments;
                let facts = if arguments.len() == 1 {
                    WithoutParentheses(arguments.get(0).must().get().must())
                        .get()
                        .facts
                        .get()
                } else {
                    None
                };
                if entity.is_constexpr.get()
                    && let Some(facts) = facts
                    && let Some(conversion) = facts.conversion.borrow()
                    && conversion.second == ValueConversion::None
                    && conversion.form == ConversionForm::Standard
                    && !TypeReference(entity.base.r#type.get().must())
                {
                    crate::compat::cpp_try!(self.expression_retyped(
                        arguments.get(0).must().get().must(),
                        inner,
                        entity.base.r#type.get(),
                    ));
                } else {
                    for argument in arguments.iter() {
                        crate::compat::cpp_try!(self.expression(argument.get().must(), inner,));
                    }
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn string_initializer(
        &mut self,
        r#type: &'a Type,
        initializer: RefNode<'a, Initializer>,
        depth: u32,
    ) -> Result<bool, StringError> {
        if r#type.kind != TypeKind::Array || initializer.kind == InitializerKind::Parenthesized {
            return Ok(false);
        }
        let Some(init_expr) = initializer.get().expression.get() else {
            return Ok(false);
        };
        let mut expr = WithoutParentheses(init_expr);
        if let Some(list) = expr.downcast::<BracedInitList>() {
            if list.get().elements.len() != 1 {
                return Ok(false);
            }
            expr = WithoutParentheses(list.get().elements.get(0).must().get().must());
        }
        let Some(literal) = expr.downcast::<LiteralExpr>() else {
            return Ok(false);
        };
        if expr
            .get()
            .facts
            .get()
            .is_none_or(|facts| facts.r#type.get().must().kind != TypeKind::Array)
        {
            return Ok(false);
        }
        let Some((units, _)) =
            crate::compat::cpp_try!(ReadLinkedStringCodeUnits(literal, &mut self.units_))
        else {
            return Ok(false);
        };
        if !units.has_units() {
            return Ok(false);
        }
        crate::compat::cpp_try!(Self::begin_line(&mut self.line_, depth));
        crate::compat::cpp_try!(Self::header(
            &mut self.line_,
            b"braced-init-list",
            ValueCategory::LValue,
            Some(r#type),
        ));
        crate::compat::cpp_try!(Self::end_line(&mut self.line_, self.out_));
        let element = r#type.element_type().must();
        let mut kind = IntegralKind::new(8, true, false, false);
        IntegralKindOf(element, &mut kind);
        for i in 0..r#type.bound {
            let unit = if i < units.size() as u64 {
                units.unit(i as usize)
            } else {
                0
            };
            crate::compat::cpp_try!(Self::begin_line(&mut self.line_, depth.wrapping_add(1)));
            crate::compat::cpp_try!(Self::header(
                &mut self.line_,
                b"literal",
                ValueCategory::PRValue,
                Some(element),
            ));
            crate::compat::cpp_try!(self.line_.push_back(b' '));
            crate::compat::cpp_try!(AppendValue(
                ConvertIntegral(unit, kind),
                Some(element.unqualified_type()),
                &mut self.line_,
            ));
            crate::compat::cpp_try!(Self::end_line(&mut self.line_, self.out_));
        }
        Ok(true)
    }

    fn storage(&mut self, binding: &'a Binding, depth: u32) -> Result<(), StringError> {
        self.variable(binding, None, depth)
    }

    fn constructor_action(
        &mut self,
        variable: &'a VariableEntity,
        name: &[u8],
        initializer: Option<RefNode<'a, Initializer>>,
        depth: u32,
    ) -> Result<(), StringError> {
        let constructor = variable.constructor.get().must();
        let var_type = variable.base.r#type.get().must();
        if var_type.kind == TypeKind::Array && initializer.is_none() {
            crate::compat::cpp_try!(self.begin(depth));
            crate::compat::cpp_try!(Self::header(
                &mut self.line_,
                b"constructor-array-action",
                ValueCategory::PRValue,
                None,
            ));
            let len = self.line_.len();
            crate::compat::cpp_try!(self.line_.resize(len - b"prvalue ".len(), 0));
            crate::compat::cpp_try!(AppendType(var_type, &mut self.line_));
            crate::compat::cpp_try!(self.end());
            crate::compat::cpp_try!(self.begin(depth.wrapping_add(1)));
            crate::compat::cpp_try!(self.line_.append(b"constructor-action "));
            crate::compat::cpp_try!(self.function_name(constructor, false));
            return self.end();
        }
        crate::compat::cpp_try!(self.begin(depth));
        crate::compat::cpp_try!(self.line_.append(b"constructor-action "));
        crate::compat::cpp_try!(self.function_name(constructor, false));
        crate::compat::cpp_try!(self.end());
        if let Some(initializer) = initializer {
            if initializer.kind == InitializerKind::Parenthesized {
                for argument in initializer.get().arguments.iter() {
                    crate::compat::cpp_try!(
                        self.expression(argument.get().must(), depth.wrapping_add(1),)
                    );
                }
            } else {
                crate::compat::cpp_try!(self.expression(
                    initializer.get().expression.get().must(),
                    depth.wrapping_add(1),
                ));
            }
            return Ok(());
        }
        if !constructor.implicit.get() {
            return Ok(());
        }
        let mut object = var_type;
        while object.kind == TypeKind::Array {
            object = object.element_type().must();
        }
        crate::compat::cpp_try!(self.begin(depth.wrapping_add(1)));
        crate::compat::cpp_try!(self.line_.append(b"call-expression prvalue void"));
        crate::compat::cpp_try!(self.end());
        crate::compat::cpp_try!(self.begin(depth.wrapping_add(2)));
        crate::compat::cpp_try!(self.line_.append(b"callee "));
        crate::compat::cpp_try!(self.function_name(constructor, false));
        crate::compat::cpp_try!(self.line_.push_back(b' '));
        crate::compat::cpp_try!(self.function_type(constructor));
        crate::compat::cpp_try!(self.end());
        crate::compat::cpp_try!(self.begin(depth.wrapping_add(2)));
        crate::compat::cpp_try!(self.line_.append(b"unary-expression prvalue pointer to "));
        crate::compat::cpp_try!(AppendType(object, &mut self.line_));
        crate::compat::cpp_try!(self.line_.append(b" OP_AMP:&"));
        crate::compat::cpp_try!(self.end());
        crate::compat::cpp_try!(self.begin(depth.wrapping_add(3)));
        crate::compat::cpp_try!(self.line_.append(b"id-expression lvalue "));
        crate::compat::cpp_try!(AppendType(object, &mut self.line_));
        crate::compat::cpp_try!(self.line_.push_back(b' '));
        crate::compat::cpp_try!(self.line_.append(name));
        self.end()
    }

    fn this_type(&self, function: Option<&'a FunctionEntity>) -> Option<ObjectPointer<'a>> {
        let function = function?;
        if !function.member.get() || function.is_static.get() {
            return None;
        }
        let owner_entity = function.base.owner.get().must().entity.get()?;
        Some(ObjectPointer {
            object: owner_entity.r#type.get().must(),
            cv: function.base.r#type.get().must().function_cv,
        })
    }

    fn push_this(&mut self, depth: u32) -> Result<(), StringError> {
        let pointer = self.this_type(self.function_);
        let mut object = Item::empty();
        object.kind = ItemKind::This;
        object.depth = depth;
        if let Some(pointer) = pointer {
            object.r#type = Some(pointer.object);
            object.cv = pointer.cv;
        }
        crate::compat::cpp_try!(vector::push(&mut self.stack_, object));
        Ok(())
    }

    fn function_name(
        &mut self,
        function: &'a FunctionEntity,
        declaration: bool,
    ) -> Result<(), StringError> {
        let owner = function.base.owner.get();
        let class = if declaration {
            owner.and_then(|scope| {
                if scope.kind == ScopeKind::Class {
                    scope.entity.get_as::<ClassEntity>()
                } else {
                    None
                }
            })
        } else {
            None
        };
        if let Some(class) = class {
            crate::compat::cpp_try!(AppendClassName(class, &mut self.line_));
            crate::compat::cpp_try!(self.line_.append(b"::"));
        } else {
            crate::compat::cpp_try!(AppendQualifier(owner, &mut self.line_, false));
        }
        self.line_
            .append(function.label.as_bytes().unwrap_or_else(|| {
                function
                    .base
                    .name
                    .borrow()
                    .must()
                    .spelling_cstr()
                    .to_bytes()
            }))
    }

    fn function_type(&mut self, function: &'a FunctionEntity) -> Result<(), StringError> {
        let r#type = function.base.r#type.get().must().canonical_type();
        let Some(object) = self.this_type(Some(function)) else {
            return AppendType(r#type, &mut self.line_);
        };
        crate::compat::cpp_try!(AppendFunctionSuffix(r#type, Some(&object), &mut self.line_));
        crate::compat::cpp_try!(self.line_.append(b" returning "));
        AppendType(r#type.element_type().must(), &mut self.line_)
    }

    fn function_declaration(
        &mut self,
        function: &'a FunctionEntity,
        depth: u32,
    ) -> Result<(), StringError> {
        crate::compat::cpp_try!(self.begin(depth));
        crate::compat::cpp_try!(self.line_.append(b"function-declaration "));
        crate::compat::cpp_try!(self.function_name(function, true));
        crate::compat::cpp_try!(self.line_.push_back(b' '));
        crate::compat::cpp_try!(self.function_type(function));
        self.end()
    }

    fn function_definition(
        &mut self,
        function: &'a FunctionEntity,
        body: Option<&'a FunctionBody>,
        depth: u32,
    ) -> Result<(), StringError> {
        crate::compat::cpp_try!(self.begin(depth));
        crate::compat::cpp_try!(self.line_.append(b"function-definition "));
        crate::compat::cpp_try!(self.function_name(function, true));
        crate::compat::cpp_try!(self.line_.push_back(b' '));
        crate::compat::cpp_try!(self.function_type(function));
        crate::compat::cpp_try!(self.end());
        if let Some(object) = self.this_type(Some(function)) {
            crate::compat::cpp_try!(self.begin(depth.wrapping_add(1)));
            crate::compat::cpp_try!(self.line_.append(b"parameter this "));
            crate::compat::cpp_try!(AppendObjectPointer(&object, &mut self.line_));
            crate::compat::cpp_try!(self.end());
        }
        let r#type = function.base.r#type.get().must().canonical_type();
        let mut index = 0u32;
        let mut binding = function.scope.get().and_then(|scope| scope.bindings.get());
        while let Some(current) = binding {
            if current.kind != BindingKind::Parameter || index >= r#type.param_count() {
                binding = current.next.get();
                continue;
            }
            crate::compat::cpp_try!(self.begin(depth.wrapping_add(1)));
            crate::compat::cpp_try!(self.line_.append(b"parameter "));
            if let Some(name) = current.name.borrow() {
                crate::compat::cpp_try!(self.line_.append(name.spelling_cstr().to_bytes()));
            }
            crate::compat::cpp_try!(self.line_.push_back(b' '));
            let parameter = r#type.param_list()[index as usize];
            index = index.wrapping_add(1);
            crate::compat::cpp_try!(AppendType(parameter, &mut self.line_));
            crate::compat::cpp_try!(self.end());
            binding = current.next.get();
        }
        let saved = self.function_;
        self.function_ = Some(function);
        if let Some(compound) = body.and_then(|body| body.body.get()) {
            let special = function.constructor.get()
                || function
                    .label
                    .as_bytes()
                    .is_some_and(|label| label.first() == Some(&b'~'));
            if special {
                crate::compat::cpp_try!(
                    self.simple_line(depth.wrapping_add(1), b"compound-statement")
                );
            }
            crate::compat::cpp_try!(self.statement(
                compound.upcast(),
                if special {
                    depth.wrapping_add(2)
                } else {
                    depth.wrapping_add(1)
                },
            ));
        } else {
            crate::compat::cpp_try!(self.simple_line(depth.wrapping_add(1), b"compound-statement"));
        }
        self.function_ = saved;
        Ok(())
    }

    fn specialization_declaration(
        &mut self,
        function: &'a FunctionEntity,
        depth: u32,
    ) -> Result<(), StringError> {
        crate::compat::cpp_try!(self.function_declaration(function, depth));
        let r#type = function.base.r#type.get().must().canonical_type();
        let clause = function.parameters.get();
        for (i, &parameter) in r#type.param_list().iter().enumerate() {
            let mut declarator = clause
                .and_then(|clause| clause.parameters.get_node(i as u32))
                .and_then(|param| param.get().declarator.get());
            while let Some(current) = declarator {
                if !current.name.is_null() {
                    break;
                }
                declarator = current.get().nested.get();
            }
            crate::compat::cpp_try!(self.begin(depth.wrapping_add(1)));
            crate::compat::cpp_try!(self.line_.append(b"parameter "));
            if let Some(declarator) = declarator {
                let component = declarator.get().name.get().must().get().last_component();
                if component.kind == NameComponentKind::Identifier {
                    crate::compat::cpp_try!(
                        self.line_
                            .append(component.identifier().must().spelling_cstr().to_bytes(),)
                    );
                }
            }
            crate::compat::cpp_try!(self.line_.push_back(b' '));
            crate::compat::cpp_try!(AppendType(parameter, &mut self.line_));
            crate::compat::cpp_try!(self.end());
        }
        Ok(())
    }

    fn implicit_definition(
        &mut self,
        function: &'a FunctionEntity,
        depth: u32,
    ) -> Result<(), StringError> {
        self.function_definition(function, None, depth)
    }

    fn condition(&mut self, condition: &'a Condition, depth: u32) -> Result<(), StringError> {
        crate::compat::cpp_try!(self.simple_line(depth, b"condition"));
        let Some(declaration) = condition.declaration.get() else {
            return self.expression(condition.expression.get().must(), depth.wrapping_add(1));
        };
        crate::compat::cpp_try!(self.simple_line(depth.wrapping_add(1), b"condition-declaration"));
        if let Some(declared) = declaration.get().declared.get() {
            crate::compat::cpp_try!(self.declared(
                declared,
                declaration.get().initializer.get(),
                depth.wrapping_add(2),
            ));
        }
        Ok(())
    }

    fn statement(&mut self, stmt: Node<'a, Stmt>, depth: u32) -> Result<(), StringError> {
        match stmt.kind {
            StmtKind::Ambiguous => self.statement(AmbiguousStmt::reading(stmt.cast()), depth),
            StmtKind::Compound => {
                crate::compat::cpp_try!(self.simple_line(depth, b"compound-statement"));
                let compound = stmt.cast::<CompoundStmt>();
                for item in compound.get().items.iter() {
                    crate::compat::cpp_try!(self.statement(item, depth.wrapping_add(1)));
                }
                Ok(())
            }
            StmtKind::Expression => {
                crate::compat::cpp_try!(self.simple_line(depth, b"expression-statement"));
                if let Some(expr) = stmt.cast::<ExpressionStmt>().get().expression.get() {
                    crate::compat::cpp_try!(self.expression(expr, depth.wrapping_add(1)));
                }
                Ok(())
            }
            StmtKind::Declaration => self.declaration(
                stmt.cast::<DeclarationStmt>()
                    .get()
                    .declaration
                    .get()
                    .must(),
                depth,
                true,
            ),
            StmtKind::If => {
                let s = stmt.cast::<IfStmt>();
                crate::compat::cpp_try!(self.simple_line(depth, b"if-statement"));
                crate::compat::cpp_try!(self.condition(&s.get().condition, depth.wrapping_add(1)));
                crate::compat::cpp_try!(self.simple_line(depth.wrapping_add(1), b"then"));
                crate::compat::cpp_try!(
                    self.statement(s.get().then_branch.get().must(), depth.wrapping_add(2),)
                );
                if let Some(else_branch) = s.get().else_branch.get() {
                    crate::compat::cpp_try!(self.simple_line(depth.wrapping_add(1), b"else"));
                    crate::compat::cpp_try!(self.statement(else_branch, depth.wrapping_add(2)));
                }
                Ok(())
            }
            StmtKind::Switch | StmtKind::While => {
                let s = stmt.cast::<ConditionalLoopStmt>();
                crate::compat::cpp_try!(self.simple_line(
                    depth,
                    if stmt.kind == StmtKind::Switch {
                        b"switch-statement"
                    } else {
                        b"while-statement"
                    },
                ));
                crate::compat::cpp_try!(self.condition(&s.get().condition, depth.wrapping_add(1)));
                self.statement(s.get().body.get().must(), depth.wrapping_add(1))
            }
            StmtKind::Do => {
                let s = stmt.cast::<DoStmt>();
                crate::compat::cpp_try!(self.simple_line(depth, b"do-statement"));
                crate::compat::cpp_try!(
                    self.statement(s.get().body.get().must(), depth.wrapping_add(1),)
                );
                crate::compat::cpp_try!(self.simple_line(depth.wrapping_add(1), b"condition"));
                self.expression(s.get().condition.get().must(), depth.wrapping_add(2))
            }
            StmtKind::For => {
                let s = stmt.cast::<ForStmt>();
                crate::compat::cpp_try!(self.simple_line(depth, b"for-statement"));
                crate::compat::cpp_try!(
                    self.simple_line(depth.wrapping_add(1), b"for-init-statement")
                );
                if let Some(init_decl) = s.get().init_declaration.get() {
                    crate::compat::cpp_try!(self.declaration(
                        init_decl,
                        depth.wrapping_add(2),
                        true,
                    ));
                } else if let Some(init_expr) = s.get().init_expression.get() {
                    crate::compat::cpp_try!(self.expression(init_expr, depth.wrapping_add(2)));
                }
                if let Some(condition) = s.get().condition.get() {
                    crate::compat::cpp_try!(self.condition(condition.get(), depth.wrapping_add(1)));
                }
                if let Some(iteration) = s.get().iteration.get() {
                    crate::compat::cpp_try!(self.simple_line(depth.wrapping_add(1), b"iteration"));
                    crate::compat::cpp_try!(self.expression(iteration, depth.wrapping_add(2)));
                }
                self.statement(s.get().body.get().must(), depth.wrapping_add(1))
            }
            StmtKind::Case => {
                let s = stmt.cast::<CaseStmt>();
                crate::compat::cpp_try!(self.simple_line(depth, b"case-statement"));
                crate::compat::cpp_try!(
                    self.expression(s.get().value.get().must(), depth.wrapping_add(1),)
                );
                if let Some(range_end) = s.get().range_end.get() {
                    self.expression(
                        range_end.get().expression.get().must(),
                        depth.wrapping_add(1),
                    )?;
                }
                self.statement(s.get().body.get().must(), depth.wrapping_add(1))
            }
            StmtKind::Default => {
                crate::compat::cpp_try!(self.simple_line(depth, b"default-statement"));
                self.statement(
                    stmt.cast::<LabeledStmt>().get().body.get().must(),
                    depth.wrapping_add(1),
                )
            }
            StmtKind::Labeled => {
                self.statement(stmt.cast::<LabeledStmt>().get().body.get().must(), depth)
            }
            StmtKind::Break => self.simple_line(depth, b"break-statement"),
            StmtKind::Continue => self.simple_line(depth, b"continue-statement"),
            StmtKind::Return => {
                crate::compat::cpp_try!(self.simple_line(depth, b"return-statement"));
                if let Some(value) = stmt.cast::<ValueStmt>().get().value.get() {
                    crate::compat::cpp_try!(self.expression(value, depth.wrapping_add(1)));
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn header(
        line: &mut ByteString,
        kind: &[u8],
        category: ValueCategory,
        r#type: Option<&Type>,
    ) -> Result<(), StringError> {
        crate::compat::cpp_try!(line.append(kind));
        crate::compat::cpp_try!(line.push_back(b' '));
        crate::compat::cpp_try!(line.append(CategorySpelling(category)));
        crate::compat::cpp_try!(line.push_back(b' '));
        if let Some(r#type) = r#type {
            crate::compat::cpp_try!(AppendType(r#type, line));
        }
        Ok(())
    }

    fn token(&mut self, kind: TokenKind, alternative: bool) -> Result<(), StringError> {
        crate::compat::cpp_try!(self.line_.push_back(b' '));
        crate::compat::cpp_try!(self.line_.append(TokenKindName(kind).to_bytes()));
        crate::compat::cpp_try!(self.line_.push_back(b':'));
        self.line_
            .append(TokenKindSpelling_alternative(kind, alternative).to_bytes())
    }

    fn push(
        stack: &mut Vec<Item<'a>>,
        expr: Node<'a, Expr>,
        depth: u32,
    ) -> Result<(), StringError> {
        let mut item = Item::empty();
        item.kind = ItemKind::Expr;
        item.depth = depth;
        item.expr = Some(expr);
        crate::compat::cpp_try!(vector::push(stack, item));
        Ok(())
    }

    fn expression(&mut self, expr: Node<'a, Expr>, depth: u32) -> Result<(), StringError> {
        let base = self.stack_.len();
        crate::compat::cpp_try!(Self::push(&mut self.stack_, expr, depth));
        let _ = base;
        self.run()
    }

    fn expression_retyped(
        &mut self,
        expr: Node<'a, Expr>,
        depth: u32,
        r#type: Option<&'a Type>,
    ) -> Result<(), StringError> {
        let mut item = Item::empty();
        item.kind = ItemKind::Expr;
        item.depth = depth;
        item.expr = Some(expr);
        item.retyped = true;
        item.bare = true;
        item.r#type = r#type;
        item.category = WithoutParentheses(expr).get().facts.get().must().category();
        crate::compat::cpp_try!(vector::push(&mut self.stack_, item));
        self.run()
    }

    fn run(&mut self) -> Result<(), StringError> {
        while let Some(item) = self.stack_.pop() {
            crate::compat::cpp_try!(self.node(&item));
        }
        Ok(())
    }

    fn conversion_node(
        &mut self,
        item: &Item<'a>,
        facts: &'a ExprFacts,
    ) -> Result<bool, StringError> {
        let depth = item.depth;
        if !item.bare
            && let Some(conversion) = facts.conversion.borrow()
            && conversion.initialization
        {
            let reference = conversion.form == ConversionForm::Reference;
            let base = conversion.second == ValueConversion::DerivedToBase;
            let temporary = reference
                && conversion.temporary
                && (conversion.second != ValueConversion::None
                    || conversion.first == LvalueTransform::ArrayToPointer
                    || conversion.first == LvalueTransform::FunctionToPointer);
            if base || temporary {
                let null_literal = conversion.second == ValueConversion::NullPointer
                    && facts.flags() & kNullLiteral != 0;
                crate::compat::cpp_try!(self.begin(depth));
                if reference {
                    let target = conversion.target.borrow().must();
                    crate::compat::cpp_try!(Self::header(
                        &mut self.line_,
                        b"cast-expression",
                        if temporary {
                            ValueCategory::PRValue
                        } else if conversion.rvalue_reference {
                            ValueCategory::XValue
                        } else {
                            ValueCategory::LValue
                        },
                        if null_literal {
                            Some(target.element_type().must().unqualified_type())
                        } else {
                            target.element_type()
                        },
                    ));
                } else {
                    crate::compat::cpp_try!(Self::header(
                        &mut self.line_,
                        b"cast-expression",
                        ValueCategory::PRValue,
                        Some(conversion.target.borrow().must().unqualified_type(),),
                    ));
                }
                crate::compat::cpp_try!(self.end());
                let mut inner = *item;
                inner.bare = true;
                inner.depth = depth.wrapping_add(1);
                crate::compat::cpp_try!(vector::push(&mut self.stack_, inner));
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn node(&mut self, item: &Item<'a>) -> Result<(), StringError> {
        let depth = item.depth;
        match item.kind {
            ItemKind::This => {
                crate::compat::cpp_try!(self.begin(depth));
                crate::compat::cpp_try!(Self::header(
                    &mut self.line_,
                    b"id-expression",
                    ValueCategory::PRValue,
                    None,
                ));
                crate::compat::cpp_try!(AppendObjectPointer(
                    &ObjectPointer {
                        object: item.r#type.must(),
                        cv: item.cv,
                    },
                    &mut self.line_,
                ));
                crate::compat::cpp_try!(self.line_.append(b" this"));
                return self.end();
            }
            ItemKind::Storage => {
                let binding = item.binding.must();
                let storage = binding.entity.get_as::<VariableEntity>().must();
                crate::compat::cpp_try!(self.begin(depth));
                crate::compat::cpp_try!(Self::header(
                    &mut self.line_,
                    b"id-expression",
                    ValueCategory::LValue,
                    storage.base.r#type.get(),
                ));
                crate::compat::cpp_try!(self.line_.push_back(b' '));
                crate::compat::cpp_try!(self.line_.append(binding.label.as_bytes().must()));
                return self.end();
            }
            ItemKind::ObjectCast => {
                crate::compat::cpp_try!(self.begin(depth));
                crate::compat::cpp_try!(Self::header(
                    &mut self.line_,
                    b"cast-expression",
                    ValueCategory::PRValue,
                    None,
                ));
                crate::compat::cpp_try!(AppendObjectPointer(
                    &ObjectPointer {
                        object: item.r#type.must(),
                        cv: item.cv,
                    },
                    &mut self.line_,
                ));
                return self.end();
            }
            ItemKind::Address => {
                crate::compat::cpp_try!(self.begin(depth));
                crate::compat::cpp_try!(Self::header(
                    &mut self.line_,
                    b"unary-expression",
                    ValueCategory::PRValue,
                    None,
                ));
                crate::compat::cpp_try!(self.line_.append(b"pointer to "));
                crate::compat::cpp_try!(AppendType(item.r#type.must(), &mut self.line_,));
                crate::compat::cpp_try!(self.line_.append(b" OP_AMP:&"));
                return self.end();
            }
            ItemKind::Expr => {}
        }
        let syntax = WithoutParentheses(item.expr.must());
        let Some(facts) = syntax.get().facts.get() else {
            return Ok(());
        };
        let conversion = facts.conversion.borrow();
        if crate::compat::cpp_try!(self.conversion_node(item, facts)) {
            return Ok(());
        }
        let category = if item.retyped {
            item.category
        } else {
            facts.category()
        };
        let mut r#type = if item.retyped {
            item.r#type
        } else {
            facts.r#type.get()
        };
        if !item.bare
            && let Some(conversion) = conversion
            && conversion.initialization
            && conversion.second == ValueConversion::NullPointer
            && facts.flags() & kNullLiteral != 0
        {
            r#type = Some(conversion.result.borrow().must().unqualified_type());
        }
        crate::compat::cpp_try!(self.begin(depth));
        if facts.flags() & kFolded != 0 && syntax.kind != ExprKind::Literal {
            crate::compat::cpp_try!(Self::header(
                &mut self.line_,
                b"literal",
                ValueCategory::PRValue,
                if item.retyped {
                    r#type
                } else {
                    facts.r#type.get()
                },
            ));
            crate::compat::cpp_try!(self.line_.push_back(b' '));
            if facts.flags() & kWideFolded != 0 {
                crate::compat::cpp_try!(super::semantic_dump_h::AppendWideEnumeratorValue(
                    wide_enumerator_parts(facts.entity.handle().must().cast::<EnumeratorEntity>(),),
                    &mut self.line_,
                ));
            } else {
                let bits = facts.value();
                crate::compat::cpp_try!(AppendValue(bits, facts.r#type.get(), &mut self.line_));
            }
            return self.end();
        }
        match syntax.kind {
            ExprKind::Id => self.id_node(syntax.cast::<IdExpr>(), facts, category, r#type, depth),
            ExprKind::Literal => {
                let literal = syntax.cast::<LiteralExpr>();
                crate::compat::cpp_try!(Self::header(
                    &mut self.line_,
                    b"literal",
                    category,
                    r#type,
                ));
                crate::compat::cpp_try!(self.line_.push_back(b' '));
                let bytes = literal.spelling.bytes();
                crate::compat::cpp_try!(self.line_.append(bytes));
                self.end()
            }
            ExprKind::KeywordLiteral => {
                let keyword = syntax.cast::<KeywordLiteralExpr>().keyword;
                if keyword == TokenKind::KW_THIS {
                    crate::compat::cpp_try!(Self::header(
                        &mut self.line_,
                        b"id-expression",
                        category,
                        r#type,
                    ));
                    crate::compat::cpp_try!(self.line_.append(b" this"));
                    return self.end();
                }
                crate::compat::cpp_try!(Self::header(
                    &mut self.line_,
                    b"literal",
                    category,
                    r#type,
                ));
                crate::compat::cpp_try!(self.token(keyword, false));
                self.end()
            }
            ExprKind::Binary | ExprKind::Assign => {
                let binary = syntax.cast::<BinaryExpr>();
                crate::compat::cpp_try!(Self::header(
                    &mut self.line_,
                    if syntax.kind == ExprKind::Assign {
                        b"assignment-expression"
                    } else {
                        b"binary-expression"
                    },
                    category,
                    r#type,
                ));
                crate::compat::cpp_try!(self.token(binary.op, binary.alternative));
                crate::compat::cpp_try!(self.end());
                crate::compat::cpp_try!(Self::push(
                    &mut self.stack_,
                    binary.get().right.get().must(),
                    depth.wrapping_add(1),
                ));
                Self::push(
                    &mut self.stack_,
                    binary.get().left.get().must(),
                    depth.wrapping_add(1),
                )
            }
            ExprKind::Conditional => {
                let s = syntax.cast::<ConditionalExpr>();
                crate::compat::cpp_try!(Self::header(
                    &mut self.line_,
                    b"conditional-expression",
                    category,
                    r#type,
                ));
                crate::compat::cpp_try!(self.end());
                crate::compat::cpp_try!(Self::push(
                    &mut self.stack_,
                    s.get().else_expr.get().must(),
                    depth.wrapping_add(1),
                ));
                if let Some(then_expr) = s.get().then_expr.get() {
                    crate::compat::cpp_try!(Self::push(
                        &mut self.stack_,
                        then_expr,
                        depth.wrapping_add(1),
                    ));
                }
                Self::push(
                    &mut self.stack_,
                    s.get().condition.get().must(),
                    depth.wrapping_add(1),
                )
            }
            ExprKind::Unary | ExprKind::Postfix => {
                let unary = syntax.cast::<UnaryExpr>();
                crate::compat::cpp_try!(Self::header(
                    &mut self.line_,
                    if syntax.kind == ExprKind::Postfix {
                        b"postfix-expression"
                    } else {
                        b"unary-expression"
                    },
                    category,
                    r#type,
                ));
                crate::compat::cpp_try!(self.token(unary.op, unary.alternative));
                crate::compat::cpp_try!(self.end());
                Self::push(
                    &mut self.stack_,
                    unary.get().operand.get().must(),
                    depth.wrapping_add(1),
                )
            }
            ExprKind::Call => self.call(syntax.cast::<CallExpr>(), facts, item),
            ExprKind::Concept | ExprKind::Requires => {
                crate::compat::cpp_try!(Self::header(
                    &mut self.line_,
                    if syntax.kind == ExprKind::Concept {
                        b"concept-id"
                    } else {
                        b"requires-expression"
                    },
                    category,
                    r#type,
                ));
                self.end()
            }
            ExprKind::Selection => {
                let selection = syntax.cast::<SelectionExpr>();
                crate::compat::cpp_try!(Self::header(
                    &mut self.line_,
                    if selection.selection == SelectionKind::Generic {
                        b"generic-selection"
                    } else {
                        b"choose-expression"
                    },
                    category,
                    r#type,
                ));
                crate::compat::cpp_try!(self.end());
                Self::push(
                    &mut self.stack_,
                    selection.get().selected.node().must(),
                    depth.wrapping_add(1),
                )
            }
            ExprKind::FunctionalCast => {
                self.print_functional_cast(depth, syntax, facts, category, r#type)
            }
            ExprKind::Cast => self.print_cast_expression(depth, syntax, facts, category, r#type),
            ExprKind::Subscript => {
                self.print_subscript_expression(depth, syntax, facts, category, r#type)
            }
            ExprKind::Member => {
                let member = syntax.cast::<MemberExpr>();
                crate::compat::cpp_try!(Self::header(
                    &mut self.line_,
                    b"member-expression",
                    category,
                    r#type,
                ));
                crate::compat::cpp_try!(self.line_.push_back(b' '));
                crate::compat::cpp_try!(self.line_.append(TokenKindName(member.op).to_bytes()));
                crate::compat::cpp_try!(self.line_.push_back(b':'));
                crate::compat::cpp_try!(
                    self.line_.append(
                        facts
                            .entity
                            .get()
                            .and_then(|entity| entity.name.borrow())
                            .map_or(b"" as &[u8], |name| name.spelling_cstr().to_bytes()),
                    )
                );
                crate::compat::cpp_try!(self.end());
                Self::push(
                    &mut self.stack_,
                    member.get().base.node().must(),
                    depth.wrapping_add(1),
                )
            }
            ExprKind::Sizeof | ExprKind::TypeTrait | ExprKind::BuiltinTrait => {
                crate::compat::cpp_try!(Self::header(
                    &mut self.line_,
                    b"sizeof-expression",
                    category,
                    r#type,
                ));
                self.end()
            }
            ExprKind::BracedInit => {
                let list = syntax.cast::<BracedInitList>();
                crate::compat::cpp_try!(Self::header(
                    &mut self.line_,
                    b"braced-init-list",
                    category,
                    r#type,
                ));
                crate::compat::cpp_try!(self.end());
                for element in list.get().elements.as_slice().iter().rev() {
                    crate::compat::cpp_try!(Self::push(
                        &mut self.stack_,
                        element.get().must(),
                        depth.wrapping_add(1),
                    ));
                }
                Ok(())
            }
            _ => {
                crate::compat::cpp_try!(Self::header(
                    &mut self.line_,
                    b"expression",
                    category,
                    r#type,
                ));
                self.end()
            }
        }
    }

    fn print_subscript_expression(
        &mut self,
        depth: u32,
        syntax: Node<'a, Expr>,
        facts: &'a crate::expression_facts_h::ExprFacts,
        category: ValueCategory,
        r#type: Option<&'a Type>,
    ) -> Result<(), StringError> {
        let s = syntax.cast::<SubscriptExpr>();
        crate::compat::cpp_try!(Self::header(
            &mut self.line_,
            b"subscript-expression",
            category,
            r#type,
        ));
        crate::compat::cpp_try!(self.end());
        let commuted = facts.flags() & kCommuted != 0;
        crate::compat::cpp_try!(Self::push(
            &mut self.stack_,
            if commuted {
                s.get().base.get().must()
            } else {
                s.get().index.get().must()
            },
            depth.wrapping_add(1),
        ));
        Self::push(
            &mut self.stack_,
            if commuted {
                s.get().index.get().must()
            } else {
                s.get().base.get().must()
            },
            depth.wrapping_add(1),
        )
    }

    fn print_cast_expression(
        &mut self,
        depth: u32,
        syntax: Node<'a, Expr>,
        facts: &'a crate::expression_facts_h::ExprFacts,
        category: ValueCategory,
        r#type: Option<&'a Type>,
    ) -> Result<(), StringError> {
        let cast = syntax.cast::<CastExpr>();
        let ref_target = if facts.flags() & kReferenceCast != 0 {
            facts.target()
        } else {
            None
        };
        if let Some(target) = ref_target {
            let len = self.line_.len();
            crate::compat::cpp_try!(self.line_.resize(len - depth.wrapping_mul(2) as usize, 0));
            let mut inner = Item::empty();
            inner.kind = ItemKind::Expr;
            inner.depth = depth;
            inner.expr = Some(cast.get().operand.get().must());
            inner.retyped = true;
            inner.bare = true;
            inner.category = facts.category();
            inner.r#type = Some(target);
            crate::compat::cpp_try!(vector::push(&mut self.stack_, inner));
            return Ok(());
        }
        crate::compat::cpp_try!(Self::header(
            &mut self.line_,
            b"cast-expression",
            category,
            r#type,
        ));
        if cast.cast == TokenKind::OP_LPAREN {
            crate::compat::cpp_try!(self.line_.append(b" OP_LPAREN:"));
        } else {
            crate::compat::cpp_try!(self.token(cast.cast, false));
        }
        crate::compat::cpp_try!(self.end());
        Self::push(
            &mut self.stack_,
            cast.get().operand.get().must(),
            depth.wrapping_add(1),
        )
    }

    fn print_functional_cast(
        &mut self,
        depth: u32,
        syntax: Node<'a, Expr>,
        facts: &'a crate::expression_facts_h::ExprFacts,
        category: ValueCategory,
        r#type: Option<&'a Type>,
    ) -> Result<(), StringError> {
        let cast = syntax.cast::<FunctionalCastExpr>();
        if cast.braced.get().is_none_or(|list| list.elements.empty())
            && cast.arguments.is_empty()
            && r#type.is_some_and(|ty| {
                ty.kind == TypeKind::Fundamental && ty.fundamental == FundamentalType::Void
            })
        {
            crate::compat::cpp_try!(Self::header(&mut self.line_, b"literal", category, r#type,));
            crate::compat::cpp_try!(self.line_.append(b" 0"));
            return self.end();
        }
        let cast_type = if facts.flags() & kReferenceCast != 0 {
            facts.target()
        } else {
            r#type
        };
        crate::compat::cpp_try!(Self::header(
            &mut self.line_,
            b"cast-expression",
            category,
            cast_type,
        ));
        crate::compat::cpp_try!(self.end());
        if let Some(list) = cast.get().braced.get() {
            for element in list.get().elements.as_slice().iter().rev() {
                crate::compat::cpp_try!(Self::push(
                    &mut self.stack_,
                    element.get().must(),
                    depth.wrapping_add(1),
                ));
            }
        } else {
            for argument in cast.get().arguments.iter().rev() {
                crate::compat::cpp_try!(Self::push(
                    &mut self.stack_,
                    argument.get().must(),
                    depth.wrapping_add(1),
                ));
            }
        }
        Ok(())
    }

    fn id_node(
        &mut self,
        id: Node<'a, IdExpr>,
        facts: &'a ExprFacts,
        category: ValueCategory,
        r#type: Option<&'a Type>,
        depth: u32,
    ) -> Result<(), StringError> {
        let entity = facts.entity.handle();
        if facts.flags() & (kAnonymousMember | kImplicitThis) != 0 {
            crate::compat::cpp_try!(Self::header(
                &mut self.line_,
                b"member-expression",
                category,
                r#type,
            ));
            crate::compat::cpp_try!(self.line_.push_back(b' '));
            let entity = entity.must();
            crate::compat::cpp_try!(
                self.line_.append(
                    entity
                        .get()
                        .name
                        .borrow()
                        .map_or(b"" as &[u8], |name| name.spelling_cstr().to_bytes()),
                )
            );
            crate::compat::cpp_try!(self.end());
            let mut object = Item::empty();
            object.depth = depth.wrapping_add(1);
            if facts.flags() & kAnonymousMember != 0 {
                let home = entity
                    .get()
                    .owner
                    .get()
                    .must()
                    .entity
                    .get_as::<ClassEntity>()
                    .must();
                object.kind = ItemKind::Storage;
                object.r#type = home.base.r#type.get();
                object.binding = home.storage.get();
            } else {
                return self.push_this(depth.wrapping_add(1));
            }
            crate::compat::cpp_try!(vector::push(&mut self.stack_, object));
            return Ok(());
        }
        if let Some(entity) = entity
            && entity.kind() == EntityKind::Variable
            && let Some(owner) = entity.get().owner.get()
            && owner.kind == ScopeKind::Function
            && let Some(function) = owner.entity.get_as::<FunctionEntity>()
            && let Some(name) = entity.get().name.borrow()
            && name.spelling_cstr().to_bytes() == b"__func__"
        {
            crate::compat::cpp_try!(Self::header(&mut self.line_, b"literal", category, r#type,));
            crate::compat::cpp_try!(self.line_.append(b" \""));
            crate::compat::cpp_try!(self.line_.append(function.label.as_bytes().must()));
            crate::compat::cpp_try!(self.line_.push_back(b'"'));
            return self.end();
        }
        crate::compat::cpp_try!(Self::header(
            &mut self.line_,
            b"id-expression",
            category,
            None,
        ));
        if let Some(function) = entity.and_then(|entity| entity.downcast::<FunctionEntity>()) {
            crate::compat::cpp_try!(self.function_type(function.get()));
        } else if let Some(r#type) = r#type {
            crate::compat::cpp_try!(AppendType(r#type, &mut self.line_));
        }
        crate::compat::cpp_try!(self.line_.push_back(b' '));
        if let Some(variable) = entity.and_then(|entity| entity.downcast::<VariableEntity>())
            && variable.member.get()
        {
            let name = variable.get().base.name.borrow().must();
            crate::compat::cpp_try!(self.line_.append(name.spelling_cstr().to_bytes()));
        } else {
            crate::compat::cpp_try!(
                self.line_.append(
                    crate::compat::cpp_try!(super::ast_render_cpp::RenderName(
                        id.get().name.get().must(),
                    ))
                    .as_bytes(),
                )
            );
        }
        self.end()
    }

    fn call(
        &mut self,
        call: Node<'a, CallExpr>,
        facts: &'a ExprFacts,
        item: &Item<'a>,
    ) -> Result<(), StringError> {
        let depth = item.depth;
        let callee_expr = call.get().callee.node().must();
        let callee = WithoutParentheses(callee_expr);
        let Some(callee_facts) = callee.get().facts.get() else {
            let cast_type = if facts.flags() & kReferenceCast != 0 {
                facts.target()
            } else {
                facts.r#type.get()
            };
            crate::compat::cpp_try!(Self::header(
                &mut self.line_,
                b"cast-expression",
                facts.category(),
                cast_type,
            ));
            crate::compat::cpp_try!(self.end());
            for argument in call.get().arguments.iter().rev() {
                crate::compat::cpp_try!(Self::push(
                    &mut self.stack_,
                    argument.get().must(),
                    depth.wrapping_add(1),
                ));
            }
            return Ok(());
        };
        if facts.flags() & kDirectCall == 0 {
            let mut function = callee_facts.r#type.get().must();
            if function.kind != TypeKind::Function {
                function = function.unqualified_type().element_type().must();
            }
            crate::compat::cpp_try!(Self::header(
                &mut self.line_,
                b"call-expression",
                facts.category(),
                function.element_type(),
            ));
            crate::compat::cpp_try!(self.end());
            for argument in call.get().arguments.iter().rev() {
                crate::compat::cpp_try!(Self::push(
                    &mut self.stack_,
                    argument.get().must(),
                    depth.wrapping_add(1),
                ));
            }
            crate::compat::cpp_try!(Self::push(
                &mut self.stack_,
                callee_expr,
                depth.wrapping_add(1),
            ));
            return Ok(());
        }
        let function = facts.entity.handle().must().cast::<FunctionEntity>().get();
        let r#type = function.base.r#type.get().must().canonical_type();
        crate::compat::cpp_try!(Self::header(
            &mut self.line_,
            b"call-expression",
            facts.category(),
            r#type.element_type(),
        ));
        crate::compat::cpp_try!(self.end());
        crate::compat::cpp_try!(self.begin(depth.wrapping_add(1)));
        crate::compat::cpp_try!(self.line_.append(b"callee "));
        crate::compat::cpp_try!(self.function_name(function, false));
        crate::compat::cpp_try!(self.line_.push_back(b' '));
        crate::compat::cpp_try!(self.function_type(function));
        crate::compat::cpp_try!(self.end());
        if let Some(defaults) = function.default_arguments_slice() {
            for i in (call.get().arguments.len()..r#type.param_count()).rev() {
                if let Some(default) = defaults[i as usize].node() {
                    crate::compat::cpp_try!(Self::push(
                        &mut self.stack_,
                        default,
                        depth.wrapping_add(1),
                    ));
                }
            }
        }
        for argument in call.get().arguments.iter().rev() {
            crate::compat::cpp_try!(Self::push(
                &mut self.stack_,
                argument.get().must(),
                depth.wrapping_add(1),
            ));
        }
        if !function.member.get() || function.is_static.get() {
            return Ok(());
        }
        let member = callee.downcast::<MemberExpr>();
        if facts.flags() & kImplicitThis == 0 && member.is_none() {
            return Ok(());
        }
        let owner = function
            .base
            .owner
            .get()
            .must()
            .entity
            .get()
            .must()
            .r#type
            .get();
        let converted = callee_facts
            .conversion
            .borrow()
            .is_some_and(|object| object.second == ValueConversion::DerivedToBase);
        let at = if converted {
            depth.wrapping_add(2)
        } else {
            depth.wrapping_add(1)
        };
        if facts.flags() & kImplicitThis != 0 {
            crate::compat::cpp_try!(self.push_this(at));
        } else {
            let member = member.must();
            let member_base = member.get().base.node().must();
            if member.op == TokenKind::OP_ARROW {
                crate::compat::cpp_try!(Self::push(&mut self.stack_, member_base, at));
            } else {
                crate::compat::cpp_try!(Self::push(
                    &mut self.stack_,
                    member_base,
                    at.wrapping_add(1),
                ));
                let mut address = Item::empty();
                address.kind = ItemKind::Address;
                address.depth = at;
                let base = WithoutParentheses(member_base);
                address.r#type = base.get().facts.get().must().r#type.get();
                crate::compat::cpp_try!(vector::push(&mut self.stack_, address));
            }
        }
        if converted {
            let mut cast = Item::empty();
            cast.kind = ItemKind::ObjectCast;
            cast.depth = depth.wrapping_add(1);
            cast.r#type = owner;
            cast.cv = function.base.r#type.get().must().function_cv;
            crate::compat::cpp_try!(vector::push(&mut self.stack_, cast));
        }
        Ok(())
    }

    fn schedule(&mut self, mut list: Option<&'a DemandList>) -> Result<(), StringError> {
        while let Some(current) = list {
            let function = current.function.get().must();
            let function_ptr = ptr::from_ref(function);
            if self.scheduled_.contains(function_ptr) {
                list = current.next.get();
                continue;
            }
            if function.implicit.get() {
                if function.base.r#type.get().must().param_count() != 0 {
                    list = current.next.get();
                    continue;
                }
                crate::compat::cpp_try!(self.implicit_.push_back(function));
            } else if !function.primary.is_null()
                || function.inline_member.get()
                || (function.member.get() && !function.defined.get() && current.call.get())
            {
                crate::compat::cpp_try!(self.members_.push_back(function));
            } else {
                list = current.next.get();
                continue;
            }
            crate::compat::cpp_try!(self.scheduled_.insert(function_ptr));
            list = current.next.get();
        }
        Ok(())
    }

    fn trailing(&mut self) -> Result<(), StringError> {
        let demands = self.graph_.root_demands.get();
        crate::compat::cpp_try!(self.schedule(demands));
        while !self.implicit_.empty() || !self.members_.empty() {
            while !self.implicit_.empty() {
                let function = self.implicit_.front();
                self.implicit_.pop_front();
                crate::compat::cpp_try!(self.implicit_definition(function, 1));
                crate::compat::cpp_try!(self.schedule(function.demands.get()));
            }
            while !self.members_.empty() {
                let function = self.members_.front();
                self.members_.pop_front();
                if function.defined.get()
                    && let Some(body) = function.body.borrow()
                {
                    crate::compat::cpp_try!(self.function_definition(function, Some(body), 1));
                } else if !function.primary.is_null() {
                    crate::compat::cpp_try!(self.specialization_declaration(function, 1));
                } else {
                    crate::compat::cpp_try!(self.function_declaration(function, 1));
                }
                crate::compat::cpp_try!(self.schedule(function.demands.get()));
            }
        }
        Ok(())
    }
}

impl<O: OutputStream> Drop for Printer<'_, '_, '_, O> {
    fn drop(&mut self) {
        // Destruction uniquely owns the initialized printer. flush finishes
        // before the reversed physical members release their storage.
        self.flush();
    }
}

pub fn PrintSemanticsDump<O: OutputStream>(
    unit: super::ast_record_contracts::ParsedTree<'_>,
    graph: &SemanticGraph,
    out: &mut O,
) -> Result<(), StringError> {
    let mut printer = crate::compat::cpp_try!(Printer::new(graph, out));
    printer.unit(unit.as_node())
}
