#![forbid(unsafe_code)]
//! Source-order translation of dev/src/lower/symbol_lowering.cpp.
use super::abi_encoder_h::{AbiTarget, EncoderError};
use super::abi_graph_h::{
    ABI_FLAG_VARIADIC, ABI_NODE_FUNCTION_ENCODING, ABI_NODE_LITERAL, ABI_NONE, AbiItems, AbiNode,
    GraphError,
};
use super::abi_mangle_h::*;
use super::analyzer_h::{Analyzer, AnalyzerFailure};
use super::ast_expressions_h::LabelAddressExpr;
use super::conversions_h::{ClassOfRef, IsFloating, IsVoid};
use super::entity_records_h::{
    ClassEntity, DataMember, Entity, EntityKind, EnumEntity, NamespaceEntity,
    TemplateParameterEntity, VariableEntity,
};
use super::function_records_h::{
    AllocationRole, ArgumentsOf, BuiltinFunction, ClosureFacts, CopyKind, FunctionEffect,
    FunctionEntity, InlineOnlyDefinition, IsLiteralOperator, arguments_slice, head_ref,
    kLiteralOperatorPrefix, pattern_ref,
};
use super::fundamental_type_h::FundamentalType;
use super::identifier_table_h::Identifier;
use super::ir_symbol_model_h::*;
use super::lowir_instruction_h::{Constant, Literal, SignatureId, SymbolId, Value, kNoId};
use super::lowir_name_table_h::NameId;
use super::lowir_object_classes_h::*;
use super::lowir_program_h::{
    Global, MathFunction, Parameter, Signature, SymbolKind, SymbolMetadata,
};
use super::lowir_types_h::{GlobalInit, Type as IrType, TypeKind as IrTypeKind, ValueKind};
use super::pointer_map_h::PointerMap;
use super::program_lowering_cpp::{BaseRouteFailure, BaseRouteFailureKind};
use super::program_lowering_h::{
    EncodingUnderway, EntryVariant, HeadDeclaration, Locality, LoweringError, PendingCodeLabel,
    PendingDeclaration, ProgramLowering, SoftFloat, SoftFloatOf, UnitLowering,
};
use super::semantic_graph_h::{BindingKind, Scope, ScopeKind};
use super::semantic_types_h::{
    ClassTemplateValue, DeducedClassParameter, RefQualifier, Type as SemanticType,
    TypeKind as SemanticTypeKind, kAtomic, kConst, kVolatile,
};
use super::subobject_address_h::SubobjectOf;
use super::target_model_h::{
    Architecture, Target, cxx_abi, describe, is_wasm, needs_aggregate_shape,
};
use super::template_records_h::{
    AliasTemplateEntity, TemplateHead, TemplateRole, VariableTemplateFacts,
};
use super::token_kind_h::TokenKind;
use super::vtable_records_h::VirtualBaseCount;
use crate::compat::arena_h::ArenaNode;
use crate::compat::node::{Must as _, Node};
use crate::compat::{
    BadAlloc,
    byte_string::{ByteString, StringError},
    decimal, vector,
};
use std::ffi::c_void;
use std::ptr;

#[inline(always)]
fn entity_as_class(entity: &Entity) -> Option<&ClassEntity> {
    if entity.kind() == EntityKind::Class {
        entity
            .r#type
            .get()
            .and_then(|ty| ty.entity.get_as::<ClassEntity>())
    } else {
        None
    }
}

impl ProgramLowering<'_> {
    #[inline(never)]
    pub fn new_symbol(&self, spelling: &[u8]) -> Result<SymbolId, StringError> {
        let base = crate::compat::cpp_try!(self.intern_bytes(spelling));
        let mut name = base;
        if self.program_.find_symbol(name) != kNoId {
            if self.next_suffix_.len() <= base as usize {
                let size =
                    (base.wrapping_add(1) as usize).max(self.next_suffix_.len().wrapping_mul(2));
                crate::compat::cpp_try!(self.next_suffix_.resize(size, 2));
            }
            let mut suffix = self.next_suffix_.at(base as usize);
            loop {
                let number = crate::compat::cpp_try!(decimal::unsigned(suffix as u64));
                suffix = suffix.wrapping_add(1);
                let mut numbered = crate::compat::cpp_try!(ByteString::concat(spelling, b"__"));
                crate::compat::cpp_try!(numbered.append(number.as_bytes()));
                name = crate::compat::cpp_try!(self.intern_bytes(numbered.as_bytes()));
                if self.program_.find_symbol(name) == kNoId {
                    break;
                }
            }
            self.next_suffix_.set_at(base as usize, suffix);
        }
        let symbol = crate::compat::cpp_try!(self.program_.symbol_for(name));
        crate::compat::cpp_try!(self.grow_symbol_tables());
        Ok(symbol)
    }

    pub fn grow_symbol_tables(&self) -> Result<(), BadAlloc> {
        let count = self.program_.symbols_len();
        if self.pending_index_.len() < count {
            let size = count.max(self.pending_index_.len().wrapping_mul(2));
            crate::compat::cpp_try!(self.pending_index_.resize(size, 0));
        }
        if self.symbol_objects_.len() < count {
            let size = count.max(self.symbol_objects_.len().wrapping_mul(2));
            crate::compat::cpp_try!(self.symbol_objects_.resize(size, 0));
        }

        Ok(())
    }
}

pub fn BuiltinKind(r#type: FundamentalType) -> AbiBuiltinTypeKind {
    match r#type {
        FundamentalType::SignedChar => ABI_BUILTIN_TYPE_SIGNED_CHAR,
        FundamentalType::ShortInt => ABI_BUILTIN_TYPE_SHORT,
        FundamentalType::Int => ABI_BUILTIN_TYPE_INT,
        FundamentalType::LongInt => ABI_BUILTIN_TYPE_LONG,
        FundamentalType::LongLongInt => ABI_BUILTIN_TYPE_LONG_LONG,
        FundamentalType::UnsignedChar => ABI_BUILTIN_TYPE_UNSIGNED_CHAR,
        FundamentalType::UnsignedShortInt => ABI_BUILTIN_TYPE_UNSIGNED_SHORT,
        FundamentalType::UnsignedInt => ABI_BUILTIN_TYPE_UNSIGNED_INT,
        FundamentalType::UnsignedLongInt => ABI_BUILTIN_TYPE_UNSIGNED_LONG,
        FundamentalType::UnsignedLongLongInt => ABI_BUILTIN_TYPE_UNSIGNED_LONG_LONG,
        FundamentalType::WcharT => ABI_BUILTIN_TYPE_WCHAR,
        FundamentalType::Char => ABI_BUILTIN_TYPE_CHAR,
        FundamentalType::Char16T => ABI_BUILTIN_TYPE_CHAR16,
        FundamentalType::Char8T => ABI_BUILTIN_TYPE_CHAR8,
        FundamentalType::Char32T => ABI_BUILTIN_TYPE_CHAR32,
        FundamentalType::Bool => ABI_BUILTIN_TYPE_BOOL,
        FundamentalType::Float => ABI_BUILTIN_TYPE_FLOAT,
        FundamentalType::Double => ABI_BUILTIN_TYPE_DOUBLE,
        FundamentalType::LongDouble => ABI_BUILTIN_TYPE_LONG_DOUBLE,
        FundamentalType::Void => ABI_BUILTIN_TYPE_VOID,
        FundamentalType::NullptrT => ABI_BUILTIN_TYPE_NULLPTR,
        FundamentalType::Int128 => ABI_BUILTIN_TYPE_INT128,
        FundamentalType::UnsignedInt128 => ABI_BUILTIN_TYPE_UINT128,
        FundamentalType::Float16 => ABI_BUILTIN_TYPE_FLOAT16,
        FundamentalType::StorageHalf => ABI_BUILTIN_TYPE_HALF,
        FundamentalType::Float32 => ABI_BUILTIN_TYPE_FLOAT32,
        FundamentalType::Float64 => ABI_BUILTIN_TYPE_FLOAT64,
        FundamentalType::Float128 => ABI_BUILTIN_TYPE_STDFLOAT128,
        FundamentalType::Float32x => ABI_BUILTIN_TYPE_FLOAT32X,
        FundamentalType::Float64x => ABI_BUILTIN_TYPE_FLOAT64X,
        FundamentalType::GnuFloat128 => ABI_BUILTIN_TYPE_FLOAT128,
        FundamentalType::BFloat16 => ABI_BUILTIN_TYPE_BFLOAT16,
        _ => ABI_BUILTIN_TYPE_NONE,
    }
}

pub fn OperatorTerminal(op: TokenKind, array: bool) -> AbiTerminalKind {
    match op {
        TokenKind::KW_NEW => {
            if array {
                ABI_TERMINAL_NEW_ARRAY
            } else {
                ABI_TERMINAL_NEW
            }
        }
        TokenKind::KW_DELETE => {
            if array {
                ABI_TERMINAL_DELETE_ARRAY
            } else {
                ABI_TERMINAL_DELETE
            }
        }
        TokenKind::OP_PLUS => ABI_TERMINAL_PLUS,
        TokenKind::OP_MINUS => ABI_TERMINAL_MINUS,
        TokenKind::OP_STAR => ABI_TERMINAL_MULTIPLY,
        TokenKind::OP_DIV => ABI_TERMINAL_DIVIDE,
        TokenKind::OP_MOD => ABI_TERMINAL_REMAINDER,
        TokenKind::OP_AMP => ABI_TERMINAL_BIT_AND,
        TokenKind::OP_BOR => ABI_TERMINAL_BIT_OR,
        TokenKind::OP_XOR => ABI_TERMINAL_BIT_XOR,
        TokenKind::OP_COMPL => ABI_TERMINAL_COMPLEMENT,
        TokenKind::OP_ASS => ABI_TERMINAL_ASSIGN,
        TokenKind::OP_PLUSASS => ABI_TERMINAL_PLUS_ASSIGN,
        TokenKind::OP_MINUSASS => ABI_TERMINAL_MINUS_ASSIGN,
        TokenKind::OP_STARASS => ABI_TERMINAL_MULTIPLY_ASSIGN,
        TokenKind::OP_DIVASS => ABI_TERMINAL_DIVIDE_ASSIGN,
        TokenKind::OP_MODASS => ABI_TERMINAL_REMAINDER_ASSIGN,
        TokenKind::OP_BANDASS => ABI_TERMINAL_AND_ASSIGN,
        TokenKind::OP_BORASS => ABI_TERMINAL_OR_ASSIGN,
        TokenKind::OP_XORASS => ABI_TERMINAL_XOR_ASSIGN,
        TokenKind::OP_LSHIFT => ABI_TERMINAL_LEFT_SHIFT,
        TokenKind::OP_RSHIFT => ABI_TERMINAL_RIGHT_SHIFT,
        TokenKind::OP_LSHIFTASS => ABI_TERMINAL_LEFT_SHIFT_ASSIGN,
        TokenKind::OP_RSHIFTASS => ABI_TERMINAL_RIGHT_SHIFT_ASSIGN,
        TokenKind::OP_EQ => ABI_TERMINAL_EQUAL,
        TokenKind::OP_NE => ABI_TERMINAL_NOT_EQUAL,
        TokenKind::OP_LT => ABI_TERMINAL_LESS,
        TokenKind::OP_GT => ABI_TERMINAL_GREATER,
        TokenKind::OP_LE => ABI_TERMINAL_LESS_EQUAL,
        TokenKind::OP_SPACESHIP => ABI_TERMINAL_THREE_WAY,
        TokenKind::KW_CO_AWAIT => ABI_TERMINAL_CO_AWAIT,
        TokenKind::OP_GE => ABI_TERMINAL_GREATER_EQUAL,
        TokenKind::OP_LNOT => ABI_TERMINAL_LOGICAL_NOT,
        TokenKind::OP_LAND => ABI_TERMINAL_LOGICAL_AND,
        TokenKind::OP_LOR => ABI_TERMINAL_LOGICAL_OR,
        TokenKind::OP_INC => ABI_TERMINAL_INCREMENT,
        TokenKind::OP_DEC => ABI_TERMINAL_DECREMENT,
        TokenKind::OP_COMMA => ABI_TERMINAL_COMMA,
        TokenKind::OP_ARROWSTAR => ABI_TERMINAL_MEMBER_POINTER,
        TokenKind::OP_ARROW => ABI_TERMINAL_ARROW,
        TokenKind::OP_LPAREN => ABI_TERMINAL_CALL,
        TokenKind::OP_LSQUARE => ABI_TERMINAL_INDEX,
        _ => ABI_TERMINAL_NONE,
    }
}

#[inline(never)]
pub fn EnclosingFunction(mut scope: Option<&Scope>) -> Option<&FunctionEntity> {
    while let Some(current) = scope
        && current.kind == ScopeKind::Class
    {
        scope = current.parent.get();
    }
    if !scope.is_some_and(|current| matches!(current.kind, ScopeKind::Block | ScopeKind::Function))
    {
        return None;
    }
    while let Some(current) = scope
        && !matches!(current.kind, ScopeKind::Namespace | ScopeKind::Class)
    {
        if current.kind == ScopeKind::Function
            && let Some(function) = current.entity.get_as::<FunctionEntity>()
        {
            return Some(function);
        }
        scope = current.parent.get();
    }
    None
}

#[inline(never)]
pub fn OutermostFunction(mut function: &FunctionEntity) -> &FunctionEntity {
    while let Some(outer) = EnclosingFunction(function.base.owner.get()) {
        function = outer;
    }
    function
}

/// The source spelling test precedes the check of the owning scope.
pub fn IsMain(function: &FunctionEntity, name: Option<&Identifier>) -> bool {
    name.is_some_and(|name| name.spelling_cstr().to_bytes() == b"main")
        && function
            .base
            .owner
            .get()
            .is_some_and(|owner| owner.kind == ScopeKind::Namespace && owner.parent.is_null())
        && !function.member.get()
}

/// An anonymous union's first named member, in source declaration order.
fn FirstNamedMember(cls: Option<&ClassEntity>) -> Option<&Identifier> {
    let mut member = cls.and_then(|cls| cls.members.get());
    while let Some(current) = member {
        let variable = current.variable.get().must();
        if let Some(name) = variable.name.borrow() {
            return Some(name);
        }
        if let Some(nested) = variable
            .r#type
            .get()
            .and_then(|ty| ty.unqualified_type().class_entity())
            && nested.anonymous.get()
            && let Some(found) = FirstNamedMember(Some(nested))
        {
            return Some(found);
        }
        member = current.next.get();
    }
    None
}

fn NamespaceSpelling(scope: &Scope) -> &[u8] {
    if let Some(name) = scope.entity.get().and_then(|entity| entity.name.borrow()) {
        name.spelling_cstr().to_bytes()
    } else {
        b"_GLOBAL__N_1"
    }
}

fn LinkageScope(mut scope: Option<&Scope>) -> Option<&Scope> {
    if scope.is_some_and(|current| current.kind == ScopeKind::Class) {
        return scope;
    }
    while let Some(current) = scope
        && current.kind != ScopeKind::Namespace
    {
        scope = current.parent.get();
    }
    scope
}

fn OwnLocalType(mut r#type: &SemanticType, function: &FunctionEntity) -> bool {
    while let Some(element) = r#type
        .referee()
        .or_else(|| r#type.pointee())
        .or_else(|| r#type.array_element())
    {
        r#type = element;
    }
    let r#type = r#type.unqualified_type();
    // The choice between class and enum precedes following a possibly null owner.
    let owner = r#type
        .class_entity()
        .map(|class| &class.base.owner)
        .or_else(|| {
            r#type
                .enum_entity()
                .map(|enumeration| &enumeration.base.owner)
        });
    EnclosingFunction(owner.and_then(|owner| owner.get()))
        .is_some_and(|enclosing| ptr::eq(enclosing, function))
}

fn NamespaceInternal(scope: Option<&Scope>) -> bool {
    scope.is_some_and(|scope| {
        scope.kind == ScopeKind::Namespace
            && scope
                .entity
                .get_as::<NamespaceEntity>()
                .is_some_and(|namespace| namespace.internal.get())
    })
}

fn Narrower(a: Locality, b: Locality) -> Locality {
    if a as u8 > b as u8 { a } else { b }
}

/// The named non-type parameter of a dependent bound, if one exists.
fn BoundParameter(array: &SemanticType) -> Option<&TemplateParameterEntity> {
    array
        .owner_type()?
        .entity
        .get_as::<TemplateParameterEntity>()
        .must()
        .named
        .get()
}

fn NamesBoundPack(r#type: &SemanticType) -> bool {
    match r#type.kind {
        SemanticTypeKind::BoundPack => true,
        SemanticTypeKind::TemplateParameter => {
            let parameter = r#type.entity.get_as::<TemplateParameterEntity>().must();
            parameter.qualifier.get().is_some_and(NamesBoundPack)
        }
        SemanticTypeKind::Class => {
            let Some(facts) = r#type.class_entity().must().templ.get() else {
                return false;
            };
            if facts.role.get() != TemplateRole::Specialization || !facts.dependent.get() {
                return false;
            }
            for &arg in facts.argument_types().unwrap_or(&[]) {
                if NamesBoundPack(arg.must()) {
                    return true;
                }
            }
            false
        }
        SemanticTypeKind::Pointer
        | SemanticTypeKind::LValueReference
        | SemanticTypeKind::RValueReference
        | SemanticTypeKind::Array => NamesBoundPack(r#type.element_type().must()),
        SemanticTypeKind::MemberPointer => {
            NamesBoundPack(r#type.owner_type().must())
                || NamesBoundPack(r#type.element_type().must())
        }
        SemanticTypeKind::Function | SemanticTypeKind::Pack => {
            for &param in r#type.param_list() {
                if NamesBoundPack(param) {
                    return true;
                }
            }
            r#type.kind == SemanticTypeKind::Function
                && NamesBoundPack(r#type.element_type().must())
        }
        _ => false,
    }
}

fn ClassLabel(entity: &ClassEntity) -> &[u8] {
    if let Some(name) = entity.base.name.borrow() {
        return name.spelling_cstr().to_bytes();
    }
    if let Some(label) = entity.local_label.as_cstr() {
        label.to_bytes()
    } else if let Some(label) = entity.label.as_cstr() {
        label.to_bytes()
    } else {
        b""
    }
}

const kLabelLimit: usize = 96;

fn AppendIdentifierSpelling(label: &[u8], out: &mut ByteString) -> Result<(), StringError> {
    let mut run = 0usize;
    let mut c = 0usize;
    while c < label.len() {
        let ch = label[c];
        if ch.is_ascii_alphanumeric() || ch == b'_' {
            c += 1;
            continue;
        }
        crate::compat::cpp_try!(out.append(&label[run..c]));
        if ch != b' ' {
            crate::compat::cpp_try!(out.push_back(b'_'));
        }
        c += 1;
        run = c;
    }
    crate::compat::cpp_try!(out.append(&label[run..c]));
    Ok(())
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    fn template_parameter_argument(&self, variable: &'u VariableEntity) -> &'u SemanticType {
        let target = ptr::from_ref(variable);
        let analyzer = self.analyzer();
        for i in 0..analyzer.parameter_objects_.len() {
            let node = analyzer.parameter_objects_.at(i);
            if ptr::eq(node.as_ref(), target) {
                return super::entity_records_h::template_parameter_object_argument(
                    node.as_graph_ref(),
                )
                .must()
                .get()
                .must();
            }
        }
        Option::<&'u SemanticType>::None.must()
    }

    #[inline(never)]
    pub fn type_locality(
        &self,
        mut r#type: &'u SemanticType,
        nested: bool,
    ) -> Result<Locality, BadAlloc> {
        loop {
            match r#type.kind {
                SemanticTypeKind::Class | SemanticTypeKind::Enum => {
                    return self.entity_locality(r#type.entity.get().must());
                }
                SemanticTypeKind::Pointer
                | SemanticTypeKind::LValueReference
                | SemanticTypeKind::RValueReference
                | SemanticTypeKind::Array => {
                    r#type = r#type.element_type().must();
                    continue;
                }
                SemanticTypeKind::MemberPointer
                | SemanticTypeKind::Function
                | SemanticTypeKind::Pack => {}
                SemanticTypeKind::Value => {
                    if matches!(
                        r#type.element_type().must().kind,
                        SemanticTypeKind::Class | SemanticTypeKind::Array
                    ) {
                        break;
                    }
                    if !super::template_addresses_cpp::AddressArgument(r#type)
                        || r#type.entity.is_null()
                    {
                        return Ok(Locality::External);
                    }
                    let local =
                        if let Some(function) = r#type.entity.get_as::<FunctionEntity>() {
                            crate::compat::cpp_try!(self.unit_local_function(function))
                        } else {
                            crate::compat::cpp_try!(self.unit_local_variable(
                                r#type.entity.get_as::<VariableEntity>().must()
                            ))
                        };
                    return Ok(if local {
                        Locality::Internal
                    } else {
                        Locality::External
                    });
                }
                _ => return Ok(Locality::External),
            }
            break;
        }
        if nested {
            let known = self.localities_.find(ptr::from_ref(r#type).cast());
            if known != PointerMap::kMissing {
                return Ok(match known {
                    0 => Locality::External,
                    1 => Locality::Internal,
                    _ => Locality::Local,
                });
            }
        }
        let pack = r#type.kind == SemanticTypeKind::Pack;
        let mut locality = if pack {
            Locality::External
        } else {
            crate::compat::cpp_try!(self.type_locality(r#type.element_type().must(), true))
        };
        if r#type.kind == SemanticTypeKind::MemberPointer {
            locality = Narrower(
                locality,
                crate::compat::cpp_try!(self.type_locality(r#type.owner_type().must(), true)),
            );
        }
        for &param in r#type.param_list() {
            locality = Narrower(
                locality,
                crate::compat::cpp_try!(self.type_locality(param, true)),
            );
        }
        if nested {
            crate::compat::cpp_try!(
                self.localities_
                    .set(ptr::from_ref(r#type).cast(), locality as u32)
            );
        }
        Ok(locality)
    }

    #[inline(never)]
    pub fn entity_locality(&self, entity: &'u Entity) -> Result<Locality, BadAlloc> {
        let cls = entity_as_class(entity);
        let facts = cls.and_then(|cls| cls.templ.get());
        let specialization =
            facts.is_some_and(|facts| facts.role.get() == TemplateRole::Specialization);
        if specialization {
            let known = self.localities_.find(ptr::from_ref(entity).cast());
            if known != PointerMap::kMissing {
                return Ok(match known {
                    0 => Locality::External,
                    1 => Locality::Internal,
                    _ => Locality::Local,
                });
            }
        }
        let mut locality = Locality::External;
        if specialization {
            for &arg in facts.must().argument_types().unwrap_or(&[]) {
                locality = Narrower(
                    locality,
                    crate::compat::cpp_try!(self.type_locality(arg.must(), false)),
                );
            }
        }
        let scope = entity.owner.get();
        if let Some(scope) = scope
            && scope.kind == ScopeKind::Class
        {
            locality = Narrower(
                locality,
                crate::compat::cpp_try!(self.entity_locality(scope.entity.get().must())),
            );
            let closure = if entity.name.is_null() {
                cls.and_then(|cls| self.unit_graph().closure_facts_ref(ptr::from_ref(cls)))
            } else {
                None
            };
            if let Some(closure) = closure
                && !closure.member_context()
                && !(self.object_mode_.get() && !closure.context.is_null())
            {
                locality = Locality::Local;
            }
        } else if let Some(scope) = scope
            && (scope.kind == ScopeKind::Block || scope.kind == ScopeKind::Function)
        {
            if !self.object_mode_.get() || !crate::compat::cpp_try!(self.shared_local(entity)) {
                locality = Locality::Local;
            }
        } else if entity.name.is_null() {
            locality = Locality::Local;
        } else if NamespaceInternal(scope) {
            locality = Narrower(locality, Locality::Internal);
        }
        if specialization {
            crate::compat::cpp_try!(
                self.localities_
                    .set(ptr::from_ref(entity).cast(), locality as u32)
            );
        }
        Ok(locality)
    }

    pub fn argument_locality(&self, function: &'u FunctionEntity) -> Result<Locality, BadAlloc> {
        let mut locality = Locality::External;
        if ArgumentsOf(function).is_null() {
            return Ok(locality);
        }
        let Some(primary) = function.primary.get() else {
            return Ok(locality);
        };
        let Some(head) = head_ref(primary) else {
            return Ok(locality);
        };
        let arguments = arguments_slice(function);
        for i in 0..head.parameter_count() {
            locality = Narrower(
                locality,
                crate::compat::cpp_try!(self.type_locality(arguments[i as usize], false)),
            );
        }
        Ok(locality)
    }

    #[inline(never)]
    pub fn unit_local_function(&self, function: &'u FunctionEntity) -> Result<bool, BadAlloc> {
        if crate::compat::cpp_try!(self.local_signature(function)) {
            return Ok(true);
        }
        let canonical = function.base.r#type.get().must().canonical_type();
        let mut result = canonical.element_type().must();
        while result.is_reference()
            || result.kind == SemanticTypeKind::Pointer
            || result.kind == SemanticTypeKind::Array
        {
            result = result.element_type().must();
        }
        let bare = result.unqualified_type();
        let r#type = if bare.kind == SemanticTypeKind::Class || bare.kind == SemanticTypeKind::Enum
        {
            bare.entity.get()
        } else {
            None
        };
        Ok(!function.c_linkage.get()
            && !OwnLocalType(result, function)
            && match r#type {
                None => true,
                Some(entity) => !crate::compat::cpp_try!(self.shared_local(entity)),
            }
            && crate::compat::cpp_try!(self.type_locality(canonical.element_type().must(), true))
                != Locality::External)
    }

    pub fn local_signature(&self, function: &'u FunctionEntity) -> Result<bool, BadAlloc> {
        let owner = function.base.owner.get();
        if function.internal_linkage.get()
            || crate::compat::cpp_try!(self.argument_locality(function)) != Locality::External
            || (owner.is_some_and(|owner| owner.kind == ScopeKind::Class)
                && crate::compat::cpp_try!(self.entity_locality(owner.must().entity.get().must()))
                    != Locality::External
                && !crate::compat::cpp_try!(self.shared_local(owner.must().entity.get().must())))
        {
            return Ok(true);
        }
        if function.c_linkage.get() {
            return Ok(false);
        }
        let r#type = function.base.r#type.get().must().canonical_type();
        for &param in r#type.param_list() {
            if crate::compat::cpp_try!(self.type_locality(param, true)) != Locality::External {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub fn shared_local(&self, entity: &'u Entity) -> Result<bool, BadAlloc> {
        let known = self.shared_locals_.find(ptr::from_ref(entity).cast());
        if known != PointerMap::kMissing {
            return Ok(known != 0);
        }
        let mut r#type = entity;
        let mut shared = true;
        loop {
            let owner = r#type.owner.get();
            let cls = entity_as_class(r#type);
            let closure = cls.is_some_and(|cls| self.closure_call(cls).is_some());
            let numbered = self.object_mode_.get()
                && r#type.name.is_null()
                && owner.is_some_and(|owner| {
                    owner.kind == ScopeKind::Class
                        || self
                            .unit_graph()
                            .unnamed_local_ordinal(ptr::from_ref(r#type))
                            != PointerMap::kMissing
                });
            if (r#type.name.is_null() && !closure && !numbered)
                || owner.is_none()
                || cls.is_some_and(|cls| !cls.templ.is_null())
            {
                shared = false;
                break;
            }
            let owner = owner.must();
            if owner.kind != ScopeKind::Class {
                break;
            }
            r#type = owner.entity.get().must();
        }
        if shared {
            shared = if let Some(function) = EnclosingFunction(r#type.owner.get()) {
                (if self.object_mode_.get() {
                    function.is_inline.get() || function.instantiated.get()
                } else {
                    function.is_inline.get() && !function.instantiated.get()
                }) && !crate::compat::cpp_try!(self.local_signature(function))
            } else {
                false
            };
        }
        crate::compat::cpp_try!(
            self.shared_locals_
                .set(ptr::from_ref(entity).cast(), u32::from(shared))
        );
        Ok(shared)
    }

    pub fn private_type_name(&self, mut r#type: &'u SemanticType) -> Result<bool, BadAlloc> {
        loop {
            match r#type.kind {
                SemanticTypeKind::Class | SemanticTypeKind::Enum => {
                    return self.private_entity_name(r#type.entity.get().must());
                }
                SemanticTypeKind::Pointer
                | SemanticTypeKind::LValueReference
                | SemanticTypeKind::RValueReference
                | SemanticTypeKind::Array => {
                    r#type = r#type.element_type().must();
                    continue;
                }
                SemanticTypeKind::MemberPointer => {
                    if crate::compat::cpp_try!(self.private_type_name(r#type.owner_type().must())) {
                        return Ok(true);
                    }
                    r#type = r#type.element_type().must();
                    continue;
                }
                SemanticTypeKind::Function => {
                    for &parameter in r#type.param_list() {
                        if crate::compat::cpp_try!(self.private_type_name(parameter)) {
                            return Ok(true);
                        }
                    }
                    r#type = r#type.element_type().must();
                    continue;
                }
                _ => {
                    return Ok(crate::compat::cpp_try!(self.type_locality(r#type, false))
                        != Locality::External);
                }
            }
        }
    }

    #[inline(never)]
    pub fn private_entity_name(&self, entity: &'u Entity) -> Result<bool, BadAlloc> {
        if crate::compat::cpp_try!(self.entity_locality(entity)) == Locality::External {
            return Ok(false);
        }
        if let Some(class) = entity_as_class(entity)
            && let Some(facts) = class.templ.get()
            && facts.role.get() == TemplateRole::Specialization
        {
            for &arg in facts.argument_types().unwrap_or(&[]) {
                if crate::compat::cpp_try!(self.private_type_name(arg.must())) {
                    return Ok(true);
                }
            }
            let scope = entity.owner.get();
            if let Some(scope) = scope
                && scope.kind == ScopeKind::Class
            {
                return self.private_entity_name(scope.entity.get().must());
            }
            return Ok(scope.is_none_or(|scope| {
                scope.kind != ScopeKind::Namespace || NamespaceInternal(Some(scope))
            }));
        }
        let mut r#type = entity;
        while let Some(owner) = r#type.owner.get()
            && owner.kind == ScopeKind::Class
        {
            let cls = entity_as_class(r#type);
            let closure = cls.is_some_and(|cls| self.closure_call(cls).is_some());
            if (r#type.name.is_null() && !closure) || cls.is_some_and(|cls| !cls.templ.is_null()) {
                return Ok(true);
            }
            r#type = owner.entity.get().must();
        }
        let cls = entity_as_class(r#type);
        let closure = cls.is_some_and(|cls| self.closure_call(cls).is_some());
        if (r#type.name.is_null() && !closure)
            || r#type.owner.is_null()
            || cls.is_some_and(|cls| !cls.templ.is_null())
        {
            return Ok(true);
        }
        let Some(function) = EnclosingFunction(r#type.owner.get()) else {
            return Ok(true);
        };
        Ok(!(function.is_inline.get() || function.instantiated.get())
            || crate::compat::cpp_try!(self.local_signature(function)))
    }

    pub fn unit_local_variable(&self, variable: &'u VariableEntity) -> Result<bool, BadAlloc> {
        if variable.is_template_parameter_object() {
            let argument = self.template_parameter_argument(variable);
            return Ok(self.type_locality(argument, false)? != Locality::External);
        }
        let owner = variable.base.owner.get();
        Ok(variable.internal_linkage.get()
            || (owner.is_some_and(|owner| owner.kind == ScopeKind::Class)
                && crate::compat::cpp_try!(self.entity_locality(owner.must().entity.get().must()))
                    != Locality::External)
            || (!variable.c_linkage.get()
                && crate::compat::cpp_try!(
                    self.type_locality(variable.base.r#type.get().must(), false)
                ) != Locality::External))
    }

    pub fn closure_call(&self, entity: &'u ClassEntity) -> Option<&'u FunctionEntity> {
        self.unit_graph().closure_call(ptr::from_ref(entity))
    }
}

// Result carries the zero-sized marker; the thrown object is the kind.
crate::compat::thrown_exception! {
    #[derive(Debug)]
    pub enum SymbolFailure as SymbolFailureKind {
        Allocation(BadAlloc),
        String(StringError),
        Graph(GraphError),
        Encoder(EncoderError),
        Lowering(LoweringError),
        Analysis(AnalyzerFailure),
        Internal(super::internal_error_h::InternalError),
        Debug(super::debug_info_h::DebugFailure),
        Stream(super::allocation_cpp::Error),
        Exception(super::machine_exception_analysis_h::ExceptionError),
    }
}
impl From<BadAlloc> for SymbolFailure {
    fn from(e: BadAlloc) -> Self {
        Self::Allocation(e)
    }
}
impl From<StringError> for SymbolFailure {
    fn from(e: StringError) -> Self {
        Self::String(e)
    }
}
impl From<GraphError> for SymbolFailure {
    fn from(e: GraphError) -> Self {
        Self::Graph(e)
    }
}
impl From<EncoderError> for SymbolFailure {
    fn from(e: EncoderError) -> Self {
        Self::Encoder(e)
    }
}
impl From<LoweringError> for SymbolFailure {
    fn from(e: LoweringError) -> Self {
        Self::Lowering(e)
    }
}
impl From<AnalyzerFailure> for SymbolFailure {
    fn from(e: AnalyzerFailure) -> Self {
        Self::Analysis(e)
    }
}
impl From<BaseRouteFailure> for SymbolFailure {
    fn from(e: BaseRouteFailure) -> Self {
        match e.into_kind() {
            BaseRouteFailureKind::Allocation(e) => e.into(),
            BaseRouteFailureKind::Analysis(e) => e.into(),
            BaseRouteFailureKind::Lowering(e) => e.into(),
        }
    }
}

impl ProgramLowering<'_> {
    #[inline(never)]
    pub fn asm_object_name(&self, label: &[u8]) -> Result<ByteString, StringError> {
        if !self.macho_objects_.get() {
            return ByteString::from_bytes(label);
        }
        if label.first() == Some(&b'_') {
            ByteString::from_bytes(&label[1..])
        } else {
            let mut out = crate::compat::cpp_try!(ByteString::from_bytes(b"\x01"));
            crate::compat::cpp_try!(out.append(label));
            Ok(out)
        }
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn variable_metadata(
        &self,
        variable: &'u VariableEntity,
        symbol: SymbolId,
    ) -> Result<SymbolMetadata, SymbolFailure> {
        let mut metadata = SymbolMetadata::default();
        let facts = variable.templ.get();
        if facts.is_some_and(|facts| facts.explicit_definition.get()) {
            metadata.facts.flags |= SF_OBJECT_ROOT.0;
        }
        if variable.c_linkage.get() {
            metadata.facts.linkage = LLM_C;
        }
        metadata.facts.binding = if crate::compat::cpp_try!(self.unit_local_variable(variable)) {
            SBM_INTERNAL
        } else if facts.is_some_and(|facts| !facts.pattern.is_null()) || variable.is_inline().get()
        {
            SBM_WEAK
        } else {
            SBM_STRONG
        };
        if metadata.facts.binding != SBM_INTERNAL {
            metadata.facts.visibility = self.variable_visibility(variable);
        }
        if variable.is_thread_local().get() {
            metadata.facts.storage = GSM_THREAD_LOCAL;
        }
        if let Some(attributes) = self
            .unit_graph()
            .symbol_attributes_copy(ptr::from_ref(&variable.base))
        {
            if attributes.used {
                metadata.facts.flags |= SF_OBJECT_ROOT.0;
            }
            if attributes.weak && metadata.facts.binding != SBM_INTERNAL {
                metadata.facts.binding = SBM_WEAK;
                metadata.facts.flags |= SF_REPLACEABLE.0;
            }
        }
        metadata.section = crate::compat::cpp_try!(self.variable_section(variable));
        let object = self.symbol_objects_.at(symbol as usize);
        if object != 0
            && (object != self.program_.symbol(symbol as usize).name
                || metadata.facts.binding == SBM_INTERNAL)
        {
            metadata.object = object;
        }
        Ok(metadata)
    }

    #[inline(never)]
    pub fn variable_section(&self, variable: &'u VariableEntity) -> Result<NameId, BadAlloc> {
        if self.unit_graph().symbol_attribute_list.is_empty() {
            return Ok(0);
        }
        let mut v = Some(variable);
        while let Some(cur) = v {
            if let Some(attributes) = self
                .unit_graph()
                .symbol_attributes_copy(ptr::from_ref(&cur.base))
                && let Some(section) = attributes.section
            {
                let text = section.as_c_str().to_bytes();
                return self.intern_bytes(text);
            }
            v = cur
                .templ
                .get()
                .and_then(|templ| templ.pattern.get())
                .filter(|&pattern| !ptr::eq(pattern, cur));
        }
        Ok(0)
    }

    pub fn tls_wrapper_object(
        &self,
        variable: &'u VariableEntity,
    ) -> Result<ByteString, SymbolFailure> {
        let name = crate::compat::cpp_try!(self.thread_local_name(variable));
        self.special_object(ABI_TARGET_TLS_WRAPPER, name)
    }

    pub fn thread_local_name(
        &self,
        variable: &'u VariableEntity,
    ) -> Result<AbiNode, SymbolFailure> {
        self.variable_name(variable)
    }
}

const CC_MEMORY: u32 = 0x100;
const CC_UNMODELED: u32 = 0x200;
const CC_KNOWN: u32 = 0x400;

pub fn MergeQuarters(quarters: &mut u32, first: u64, last: u64, cls: u32) {
    let mut quarter = first / 4;
    while quarter < 4 && quarter.wrapping_mul(4) < last {
        let shift = quarter.wrapping_mul(2) as u32;
        let current = (*quarters >> shift) & 3;
        let merged = if current == 1 {
            1
        } else if current == 0 {
            cls
        } else if cls == 1 {
            1
        } else {
            current
        };
        *quarters = (*quarters & !(3u32 << shift)) | (merged << shift);
        quarter = quarter.wrapping_add(1);
    }
}

fn BitFieldArgumentBits(member: &DataMember, target: Target) -> bool {
    // Only Darwin's nonzero-width fields require the variable name.
    member.width.get() != 0
        && (target != Target::MacOS || !member.variable.get().must().name.is_null())
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn passed_directly(&self, entity: &'u ClassEntity) -> Result<bool, SymbolFailure> {
        let known = self.direct_classes_.find(ptr::from_ref(entity).cast());
        if known != PointerMap::kMissing {
            return Ok(known == 1);
        }
        let direct = !entity.polymorphic.get()
            && entity
                .destructor
                .get()
                .is_none_or(|dtor| dtor.trivial.get())
            && crate::compat::cpp_try!(self.copied_trivially(entity));
        crate::compat::cpp_try!(
            self.direct_classes_
                .set(ptr::from_ref(entity).cast(), if direct { 1 } else { 2 })
        );
        Ok(direct)
    }

    pub fn copied_trivially(&self, entity: &'u ClassEntity) -> Result<bool, SymbolFailure> {
        crate::compat::cpp_try!(self.analyzer().implicit_copy_members(entity));
        let mut trivial = true;
        let mut usable = false;
        let admit =
            |function: Option<&'u FunctionEntity>, trivial: &mut bool, usable: &mut bool| {
                let Some(function) = function else {
                    return;
                };
                if function.deleted.get() {
                    return;
                }
                *trivial = *trivial && function.trivial.get();
                *usable = true;
            };
        admit(entity.copy_constructor.get(), &mut trivial, &mut usable);
        admit(entity.move_constructor.get(), &mut trivial, &mut usable);
        let mut binding = entity.scope.get().and_then(|scope| scope.bindings.get());
        while let Some(current) = binding
            && trivial
        {
            if current.kind != BindingKind::Function || current.entity.is_null() {
                binding = current.next.get();
                continue;
            }
            let function = current.entity.get_as::<FunctionEntity>().must();
            if function.constructor.get() && function.copy_kind.get() != CopyKind::None {
                admit(Some(function), &mut trivial, &mut usable);
            }
            binding = current.next.get();
        }
        Ok(trivial && usable)
    }

    #[inline(never)]
    pub fn classify_eightbytes(
        &self,
        r#type: &'u SemanticType,
        offset: u64,
        classes: &mut [u8; 2],
    ) -> Result<(), SymbolFailure> {
        let mark = |classes: &mut [u8; 2], eightbyte: u64, cls: u8| {
            if eightbyte < 2 {
                let byte = &mut classes[eightbyte as usize];
                *byte = merged_class(*byte, cls);
            } else {
                classes[0] = AC_MEMORY;
            }
        };
        let r#type = r#type.unqualified_type();
        if r#type.kind == SemanticTypeKind::Array && !r#type.has_array_bound() {
            return Ok(());
        }
        let mut size = 0;
        let mut alignment = 0;
        if !crate::compat::cpp_try!(self.analyzer().object_layout(
            r#type,
            &mut size,
            &mut alignment,
        )) || (alignment != 0 && !offset.is_multiple_of(alignment))
        {
            classes[0] = AC_MEMORY;
            return Ok(());
        }
        match r#type.kind {
            SemanticTypeKind::Fundamental => match r#type.fundamental {
                FundamentalType::Float
                | FundamentalType::Double
                | FundamentalType::Float16
                | FundamentalType::BFloat16
                | FundamentalType::StorageHalf
                | FundamentalType::Float32
                | FundamentalType::Float64
                | FundamentalType::Float32x => {
                    mark(classes, offset / 8, AC_SSE);
                    return Ok(());
                }
                FundamentalType::LongDouble | FundamentalType::Float64x => {
                    mark(classes, offset / 8, AC_X87);
                    mark(classes, (offset / 8).wrapping_add(1), AC_X87UP);
                    return Ok(());
                }
                FundamentalType::Float128 | FundamentalType::GnuFloat128 => {
                    mark(classes, offset / 8, AC_SSE);
                    mark(classes, (offset / 8).wrapping_add(1), AC_SSEUP);
                    return Ok(());
                }
                FundamentalType::Void => return Ok(()),
                _ => {
                    let mut e = offset / 8;
                    while e <= offset.wrapping_add(size).wrapping_sub(1) / 8 {
                        mark(classes, e, AC_INTEGER);
                        e = e.wrapping_add(1);
                    }
                    return Ok(());
                }
            },
            SemanticTypeKind::BitInt
            | SemanticTypeKind::Enum
            | SemanticTypeKind::Pointer
            | SemanticTypeKind::BlockPointer
            | SemanticTypeKind::LValueReference
            | SemanticTypeKind::RValueReference
            | SemanticTypeKind::MemberPointer => {
                let mut e = offset / 8;
                while e <= offset.wrapping_add(size).wrapping_sub(1) / 8 {
                    mark(classes, e, AC_INTEGER);
                    e = e.wrapping_add(1);
                }
            }
            SemanticTypeKind::Array => {
                let mut element = 0;
                if !crate::compat::cpp_try!(self.analyzer().object_layout(
                    r#type.element_type().must(),
                    &mut element,
                    &mut alignment,
                )) || element == 0
                {
                    classes[0] = AC_MEMORY;
                    return Ok(());
                }
                let mut i = 0u64;
                while i < r#type.bound {
                    crate::compat::cpp_try!(self.classify_eightbytes(
                        r#type.element_type().must(),
                        offset.wrapping_add(i.wrapping_mul(element)),
                        classes,
                    ));
                    i = i.wrapping_add(1);
                }
            }
            SemanticTypeKind::Complex => {
                crate::compat::cpp_try!(self.classify_eightbytes(
                    r#type.element_type().must(),
                    offset,
                    classes,
                ));
                crate::compat::cpp_try!(self.classify_eightbytes(
                    r#type.element_type().must(),
                    offset.wrapping_add(size / 2),
                    classes,
                ));
            }
            SemanticTypeKind::Vector => {
                let element_type = r#type.element_type().must();
                if r#type.bound == 1 && IsFloating(element_type) {
                    classes[0] = AC_MEMORY;
                    return Ok(());
                }
                if size == 16 || size == 8 {
                    mark(classes, offset / 8, AC_SSE);
                    if size == 16 {
                        mark(classes, (offset / 8).wrapping_add(1), AC_SSEUP);
                    }
                    return Ok(());
                }
                let mut e = offset / 8;
                while e <= offset.wrapping_add(size).wrapping_sub(1) / 8 {
                    mark(
                        classes,
                        e,
                        if IsFloating(element_type) {
                            AC_SSE
                        } else {
                            AC_INTEGER
                        },
                    );
                    e = e.wrapping_add(1);
                }
            }
            SemanticTypeKind::Class => {
                let entity = r#type.class_entity().must();
                if entity.c_contains_flexible_array.get() && self.program_.target() == Target::MacOS
                {
                    classes[0] = AC_MEMORY;
                    return Ok(());
                }
                let mut base = entity.bases.get();
                while let Some(base_record) = base {
                    if base_record.is_virtual.get() {
                        classes[0] = AC_MEMORY;
                    } else {
                        crate::compat::cpp_try!(self.classify_eightbytes(
                            base_record.entity().r#type.get().must(),
                            offset.wrapping_add(base_record.offset.get()),
                            classes,
                        ));
                    }
                    base = base_record.next.get();
                }
                let mut member = entity.members.get();
                while let Some(field) = member {
                    if !field.bit_field.get() {
                        crate::compat::cpp_try!(self.classify_eightbytes(
                            field.variable.get().must().r#type.get().must(),
                            offset.wrapping_add(field.offset.get() / 8),
                            classes,
                        ));
                        member = field.next.get();
                        continue;
                    }
                    if !BitFieldArgumentBits(field, self.program_.target()) {
                        member = field.next.get();
                        continue;
                    }
                    let first = offset.wrapping_mul(8).wrapping_add(field.offset.get());
                    let mut e = first / 64;
                    while e <= first.wrapping_add(field.width.get()).wrapping_sub(1) / 64 {
                        mark(classes, e, AC_INTEGER);
                        e = e.wrapping_add(1);
                    }
                    member = field.next.get();
                }
            }
            _ => classes[0] = AC_MEMORY,
        }
        Ok(())
    }

    #[inline(never)]
    pub fn object_classes(&self, r#type: Option<&'u SemanticType>) -> Result<u8, SymbolFailure> {
        if describe(self.program_.target()).architecture != Architecture::X86_64 {
            return Ok(0);
        }
        let r#type = r#type.must();
        let bare = r#type.unqualified_type();
        if self.object_mode_.get()
            && ((bare.kind == SemanticTypeKind::MemberPointer
                && bare.element_type().must().kind == SemanticTypeKind::Function)
                || (bare.kind == SemanticTypeKind::BitInt && bare.bound > 64))
        {
            return Ok(OC_STATED.0 | EB_INTEGER.0 | (EB_INTEGER.0 << 2));
        }
        if !r#type.is_reference() && SoftFloatOf(r#type) != SoftFloat::None {
            return Ok(self.soft_float_classes(SoftFloatOf(r#type)));
        }
        if !r#type.is_reference() && bare.kind == SemanticTypeKind::Complex {
            return self.complex_classes(r#type);
        }
        if !r#type.is_reference() && bare.kind == SemanticTypeKind::Vector {
            return self.vector_classes(r#type);
        }
        if !self.object_mode_.get() {
            return self.course_classes(r#type, false);
        }
        let entity = if !r#type.is_reference() {
            ClassOfRef(r#type)
        } else {
            None
        };
        let Some(entity) = entity else {
            return Ok(0);
        };
        let known = self.object_classes_.find(ptr::from_ref(entity).cast());
        if known != PointerMap::kMissing {
            return Ok(known as u8);
        }
        let mut result = OC_STATED.0 | OC_MEMORY.0;
        let mut size = 0;
        let mut alignment = 0;
        if crate::compat::cpp_try!(
            self.analyzer()
                .object_layout(r#type, &mut size, &mut alignment,)
        ) && size <= 16
        {
            let mut classes = [AC_NO_CLASS; 2];
            crate::compat::cpp_try!(self.classify_eightbytes(r#type, 0, &mut classes));
            result = object_classes_value(classes[0], classes[1]);
        }
        crate::compat::cpp_try!(
            self.object_classes_
                .set(ptr::from_ref(entity).cast(), result as u32)
        );
        Ok(result)
    }

    #[inline(never)]
    pub fn result_classes(&self, r#type: &'u SemanticType) -> Result<u8, SymbolFailure> {
        if describe(self.program_.target()).architecture != Architecture::X86_64 {
            return Ok(0);
        }
        if self.object_mode_.get() {
            self.object_classes(Some(r#type))
        } else {
            self.course_classes(r#type, true)
        }
    }

    pub fn course_member_quarters(
        &self,
        r#type: &'u SemanticType,
        offset: u64,
        quarters: &mut u32,
    ) -> Result<(), SymbolFailure> {
        let r#type = r#type.unqualified_type();
        let mut size = 0;
        let mut alignment = 0;
        if !crate::compat::cpp_try!(self.analyzer().object_layout(
            r#type,
            &mut size,
            &mut alignment,
        )) {
            *quarters |= CC_MEMORY;
            return Ok(());
        }
        if size == 0 {
            return Ok(());
        }
        if offset.wrapping_add(size) > 16 || (alignment != 0 && !offset.is_multiple_of(alignment)) {
            *quarters |= CC_MEMORY;
            return Ok(());
        }
        let mut cls = 1;
        match r#type.kind {
            SemanticTypeKind::Fundamental => match r#type.fundamental {
                FundamentalType::Float
                | FundamentalType::Double
                | FundamentalType::Float16
                | FundamentalType::BFloat16
                | FundamentalType::StorageHalf
                | FundamentalType::Float32
                | FundamentalType::Float32x
                | FundamentalType::Float64 => cls = 2,
                FundamentalType::LongDouble
                | FundamentalType::Float64x
                | FundamentalType::Float128
                | FundamentalType::GnuFloat128 => {
                    *quarters |= CC_UNMODELED;
                    return Ok(());
                }
                _ => {}
            },
            SemanticTypeKind::Array | SemanticTypeKind::Complex => {
                let element_type = r#type.element_type().must();
                let mut element = 0;
                let mut element_alignment = 0;
                if !crate::compat::cpp_try!(self.analyzer().object_layout(
                    element_type,
                    &mut element,
                    &mut element_alignment,
                )) || element == 0
                {
                    return Ok(());
                }
                let mut at = 0u64;
                while at < size {
                    crate::compat::cpp_try!(self.course_member_quarters(
                        element_type,
                        offset.wrapping_add(at),
                        quarters,
                    ));
                    at = at.wrapping_add(element);
                }
                return Ok(());
            }
            SemanticTypeKind::Vector => {
                if size > 8 {
                    *quarters |= CC_UNMODELED;
                }
                cls = 2;
            }
            SemanticTypeKind::Class => {
                let member = crate::compat::cpp_try!(
                    self.course_class_quarters(r#type.class_entity().must())
                );
                *quarters |= member & (CC_MEMORY | CC_UNMODELED);
                for quarter in 0..4u32 {
                    let inner = (member >> (quarter * 2)) & 3;
                    if inner != 0 {
                        let start = offset.wrapping_add(quarter as u64 * 4);
                        MergeQuarters(quarters, start, start.wrapping_add(4), inner);
                    }
                }
                return Ok(());
            }
            _ => {}
        }
        MergeQuarters(quarters, offset, offset.wrapping_add(size), cls);
        Ok(())
    }

    pub fn course_class_quarters(&self, entity: &'u ClassEntity) -> Result<u32, SymbolFailure> {
        let known = self.object_classes_.find(ptr::from_ref(entity).cast());
        if known != PointerMap::kMissing {
            return Ok(known);
        }
        let mut quarters = 0;
        let mut size = 0;
        let mut alignment = 0;
        if !entity.complete.get()
            || !crate::compat::cpp_try!(self.analyzer().object_layout(
                entity.base.r#type.get().must(),
                &mut size,
                &mut alignment,
            ))
            || size > 16
            || entity.dynamic.get()
        {
            quarters |= CC_MEMORY;
        }
        let mut base = entity.bases.get();
        while quarters & CC_MEMORY == 0
            && let Some(base_record) = base
        {
            crate::compat::cpp_try!(self.course_member_quarters(
                base_record.entity().r#type.get().must(),
                base_record.offset.get(),
                &mut quarters,
            ));
            base = base_record.next.get();
        }
        let mut member = entity.members.get();
        while quarters & CC_MEMORY == 0
            && let Some(field) = member
        {
            if !field.bit_field.get() {
                crate::compat::cpp_try!(self.course_member_quarters(
                    field.variable.get().must().r#type.get().must(),
                    field.offset.get() / 8,
                    &mut quarters,
                ));
                member = field.next.get();
                continue;
            }
            let mut unit = 0;
            let mut unit_alignment = 0;
            if !BitFieldArgumentBits(field, self.program_.target())
                || !crate::compat::cpp_try!(self.analyzer().object_layout(
                    field.variable.get().must().r#type.get().must(),
                    &mut unit,
                    &mut unit_alignment,
                ))
                || unit == 0
            {
                member = field.next.get();
                continue;
            }
            let first = (field.offset.get() / (8u64.wrapping_mul(unit))).wrapping_mul(unit);
            MergeQuarters(&mut quarters, first, first.wrapping_add(unit), 1);
            member = field.next.get();
        }
        if quarters & CC_MEMORY != 0 {
            quarters = CC_MEMORY;
        } else if quarters & CC_UNMODELED != 0 {
            quarters = CC_UNMODELED;
        }
        quarters |= CC_KNOWN;
        crate::compat::cpp_try!(
            self.object_classes_
                .set(ptr::from_ref(entity).cast(), quarters)
        );
        Ok(quarters)
    }

    pub fn course_classes(
        &self,
        r#type: &'u SemanticType,
        result: bool,
    ) -> Result<u8, SymbolFailure> {
        let entity = if r#type.is_reference() {
            None
        } else {
            ClassOfRef(r#type)
        };
        let mut size = 0;
        let mut alignment = 0;
        let Some(entity) = entity else {
            return Ok(0);
        };
        if !entity.complete.get()
            || !crate::compat::cpp_try!(self.analyzer().object_layout(
                r#type,
                &mut size,
                &mut alignment,
            ))
            || size == 0
            || size > 16
        {
            return Ok(0);
        }
        let quarters = crate::compat::cpp_try!(self.course_class_quarters(entity));
        if quarters & (CC_MEMORY | CC_UNMODELED) != 0 {
            return Ok(if result { 0 } else { OC_STATED.0 | OC_MEMORY.0 });
        }
        let mut classes = OC_STATED.0;
        let mut stated = false;
        let mut eightbyte = 0u32;
        while (eightbyte as u64) < size.wrapping_add(7) / 8 {
            let low = (quarters >> (eightbyte * 4)) & 3;
            let high = (quarters >> (eightbyte * 4 + 2)) & 3;
            let cls = if low == 1 || high == 1 {
                EB_INTEGER.0
            } else if low == 2 || high == 2 {
                EB_SSE.0
            } else {
                EB_NONE.0
            };
            stated = stated || cls != EB_INTEGER.0;
            classes |= cls << (2 * eightbyte);
            eightbyte = eightbyte.wrapping_add(1);
        }
        Ok(if stated { classes } else { 0 })
    }

    pub fn returned_directly(&self, entity: &'u ClassEntity) -> Result<bool, SymbolFailure> {
        if needs_aggregate_shape(self.program_.target()) {
            return self.passed_directly(entity);
        }
        Ok(crate::compat::cpp_try!(self.passed_directly(entity))
            && crate::compat::cpp_try!(self.size_of(entity.base.r#type.get().must(), 0)) <= 16
            && (self.object_mode_.get()
                || crate::compat::cpp_try!(self.course_class_quarters(entity)) & CC_MEMORY == 0))
    }

    #[inline(never)]
    pub fn parameter_for(
        &self,
        r#type: &'u SemanticType,
        name: NameId,
    ) -> Result<Parameter, SymbolFailure> {
        let r#type = super::aggregates_h::CTransparentUnionAbiTypeRef(r#type);
        let mut parameter = Parameter {
            name,
            r#type: IrType::scalar(IrTypeKind::Void),
            metadata: Default::default(),
        };
        let mut size = 0;
        let mut alignment = 0;
        if r#type.is_reference() {
            parameter.r#type = self.program_.pointer_type();
            parameter.metadata.pass = PPM_BY_ADDRESS;
            let mut element = r#type.element_type().must();
            while element.kind == SemanticTypeKind::Array {
                element = element.element_type().must();
            }
            let cls = ClassOfRef(element);
            if element.kind != SemanticTypeKind::Function
                && cls.is_none_or(|cls| cls.complete.get())
                && crate::compat::cpp_try!(self.analyzer().object_layout(
                    r#type.element_type().must(),
                    &mut size,
                    &mut alignment,
                ))
                && size != 0
            {
                parameter.metadata.object_bytes = size;
            }
            return Ok(parameter);
        }
        if let Some(cls) = r#type.unqualified_type().class_entity()
            && !crate::compat::cpp_try!(self.passed_directly(cls))
        {
            parameter.r#type = self.program_.pointer_type();
            parameter.metadata.pass = PPM_BY_ADDRESS;
            parameter.metadata.object_bytes = crate::compat::cpp_try!(self.size_of(r#type, 0));
            return Ok(parameter);
        }
        parameter.r#type = crate::compat::cpp_try!(self.storage_type(r#type));
        parameter.metadata.classes = crate::compat::cpp_try!(self.object_classes(Some(r#type)));
        if needs_aggregate_shape(self.program_.target())
            && (parameter.r#type.is_object() || self.aarch64_member_pointer_pair(r#type))
        {
            parameter.metadata.shape = crate::compat::cpp_try!(self.aggregate_shape(Some(r#type)));
        }
        if parameter.metadata.classes == OC_STATED.0 | OC_X87.0
            || parameter.metadata.classes == OC_STATED.0 | OC_COMPLEX_X87.0
        {
            parameter.metadata.classes = OC_STATED.0 | OC_MEMORY.0;
        }
        Ok(parameter)
    }

    pub fn indirect_result_type(
        &self,
        result: &'u SemanticType,
        _function: &'u SemanticType,
    ) -> Result<bool, SymbolFailure> {
        let entity = if result.is_reference() {
            None
        } else {
            ClassOfRef(result)
        };
        Ok(match entity {
            Some(entity) => {
                entity.complete.get() && !crate::compat::cpp_try!(self.returned_directly(entity))
            }
            None => false,
        })
    }

    pub fn indirect_result_function(
        &self,
        function: &'u FunctionEntity,
    ) -> Result<bool, SymbolFailure> {
        let fn_type = function.base.r#type.get().must();
        self.indirect_result_type(fn_type.canonical_type().element_type().must(), fn_type)
    }

    pub fn push_result_parameter(
        &self,
        result: &'u SemanticType,
        named: bool,
        signature: &mut Signature,
    ) -> Result<(), SymbolFailure> {
        let destination = Parameter {
            name: if named { self.ret_name_ } else { 0 },
            r#type: self.program_.pointer_type(),
            metadata: ParameterMetadata {
                pass: PPM_INDIRECT_RESULT,
                alias: PALM_EXCLUSIVE_RESULT,
                object_bytes: crate::compat::cpp_try!(self.size_of(result, 0)),
                ..Default::default()
            },
        };
        crate::compat::cpp_try!(self.program_.push_parameter(destination));
        signature.parameter_count = signature.parameter_count.wrapping_add(1);
        Ok(())
    }

    #[inline(never)]
    pub fn function_signature(
        &self,
        function: &'u FunctionEntity,
        named: bool,
        variant: EntryVariant,
    ) -> Result<u32, SymbolFailure> {
        let r#type = function.base.r#type.get().must().canonical_type();
        let omit_inherited = variant == EntryVariant::Base && function.inherits_virtual.get();
        let parameters = if omit_inherited {
            0
        } else {
            r#type.param_count()
        };
        let mut signature = Signature {
            first_parameter: self.program_.parameters_len() as u32,
            parameter_count: parameters,
            result: IrType::scalar(IrTypeKind::Void),
            boundary: Default::default(),
        };
        let result = r#type.element_type().must();
        let indirect = crate::compat::cpp_try!(self.indirect_result_function(function));
        if indirect {
            crate::compat::cpp_try!(self.push_result_parameter(result, named, &mut signature));
        }
        if function.member.get() && !function.is_static.get() {
            let parameter = Parameter {
                name: if named { self.this_name_ } else { 0 },
                r#type: self.program_.pointer_type(),
                metadata: ParameterMetadata {
                    object_bytes: crate::compat::cpp_try!(
                        self.size_of(
                            function
                                .base
                                .owner
                                .get()
                                .must()
                                .entity
                                .get()
                                .must()
                                .r#type
                                .get()
                                .must(),
                            0,
                        )
                    ),
                    ..Default::default()
                },
            };
            crate::compat::cpp_try!(self.program_.push_parameter(parameter));
            signature.parameter_count = signature.parameter_count.wrapping_add(1);
        }
        let distinct = function.copy_kind.get() == CopyKind::CopyConstructor
            || function.copy_kind.get() == CopyKind::MoveConstructor;
        if distinct {
            self.program_.with_parameters_mut(|params| {
                params.last_mut().must().metadata.alias = PALM_NOALIAS;
            });
        }
        if ProgramLowering::HiddenBaseParameters(function, variant) {
            let parameter = Parameter {
                name: if named {
                    crate::compat::cpp_try!(self.vtt_name())
                } else {
                    0
                },
                r#type: self.program_.pointer_type(),
                metadata: Default::default(),
            };
            crate::compat::cpp_try!(self.program_.push_parameter(parameter));
            signature.parameter_count = signature.parameter_count.wrapping_add(1);
        }
        let mut binding = if named {
            function.scope.get().and_then(|scope| scope.bindings.get())
        } else {
            None
        };
        let implicit_copy = named
            && function.implicit.get()
            && function.copy_kind.get() != CopyKind::None
            && r#type.param_count() == 1;
        for i in 0..parameters {
            while let Some(current) = binding {
                if current.kind == BindingKind::Parameter {
                    break;
                }
                binding = current.next.get();
            }
            let mut name = if implicit_copy { self.other_name_ } else { 0 };
            if let Some(binding_record) = binding {
                if let Some(identifier) = binding_record.name.borrow() {
                    name = crate::compat::cpp_try!(self.parameter_name(identifier));
                }
                binding = binding_record.next.get();
            }
            let ty = r#type.param_list()[i as usize];
            let mut parameter = crate::compat::cpp_try!(self.parameter_for(ty, name));
            if (function.builtin.get() == BuiltinFunction::Memcpy && i < 2) || (distinct && i == 0)
            {
                parameter.metadata.alias = PALM_NOALIAS;
            }
            crate::compat::cpp_try!(self.program_.push_parameter(parameter));
        }
        signature.boundary.this_return = cxx_abi(self.program_.target()).structor_returns_this
            && (function.constructor.get()
                || (function.destructor.get() && variant != EntryVariant::Deleting));
        let incomplete_result = result
            .unqualified_type()
            .class_entity()
            .is_some_and(|class| !class.complete.get())
            && !function.defined.get();
        signature.result = if incomplete_result || indirect {
            IrType::scalar(IrTypeKind::Void)
        } else if result.is_reference() {
            self.program_.pointer_type()
        } else {
            crate::compat::cpp_try!(self.storage_type(result))
        };
        signature.boundary.result_classes = if incomplete_result || indirect {
            0
        } else {
            crate::compat::cpp_try!(self.result_classes(result))
        };
        if needs_aggregate_shape(self.program_.target()) && signature.result.is_object() {
            signature.boundary.result_shape =
                crate::compat::cpp_try!(self.aggregate_shape(Some(result)));
        }
        if r#type.variadic && !omit_inherited {
            signature.boundary.arity = CAM_VARIADIC;
        }
        if crate::compat::cpp_try!(self.function_nothrow(function)) {
            signature.boundary.unwind = CUM_NO;
        }
        if function.builtin.get() == BuiltinFunction::Abort {
            signature.boundary.unwind = CUM_NO;
            signature.boundary.returns = CRM_NORETURN;
        }
        if function.noreturn().get() {
            signature.boundary.returns = CRM_NORETURN;
        } else if function.returns_nonnull.get()
            && result.unqualified_type().kind == SemanticTypeKind::Pointer
        {
            signature.boundary.returns = CRM_NONNULL;
        }
        signature.boundary.noalias_result = function.noalias_result.get()
            && result.unqualified_type().kind == SemanticTypeKind::Pointer;
        if !indirect {
            if function.builtin.get() == BuiltinFunction::Strlen
                || function.effects.get() == FunctionEffect::ReadOnly
            {
                signature.boundary.effects = CFXM_READONLY;
            }
            if function.effects.get() == FunctionEffect::ReadNone {
                signature.boundary.effects = CFXM_READNONE;
            }
            signature.boundary.repeatable = function.effects.get() != FunctionEffect::Default
                || function.builtin.get() == BuiltinFunction::Strlen;
        }
        Ok(crate::compat::cpp_try!(
            self.program_.add_signature(&signature)
        ))
    }

    #[inline(never)]
    pub fn member_call_signature(
        &self,
        member_pointer: &'u SemanticType,
        nothrow: bool,
    ) -> Result<u32, SymbolFailure> {
        let member_pointer = member_pointer.canonical_type().unqualified_type();
        let signatures = if nothrow {
            &self.nothrow_call_signatures_
        } else {
            &self.call_signatures_
        };
        let known = signatures.find(ptr::from_ref(member_pointer).cast());
        if known != PointerMap::kMissing {
            return Ok(known);
        }
        let r#type = member_pointer.element_type().must().canonical_type();
        let mut signature = Signature {
            first_parameter: self.program_.parameters_len() as u32,
            parameter_count: r#type.param_count(),
            result: IrType::scalar(IrTypeKind::Void),
            boundary: Default::default(),
        };
        let result = r#type.element_type().must();
        let indirect = crate::compat::cpp_try!(self.indirect_result_type(result, r#type));
        if indirect {
            crate::compat::cpp_try!(self.push_result_parameter(result, false, &mut signature));
            let name = crate::compat::cpp_try!(self.argument_name(0));
            self.program_.set_last_parameter_name(name);
        }
        let name = crate::compat::cpp_try!(
            self.argument_name(signature.parameter_count.wrapping_sub(r#type.param_count()))
        );
        let mut parameter = Parameter {
            name,
            r#type: self.program_.pointer_type(),
            metadata: Default::default(),
        };
        let owner_type = member_pointer.owner_type().must();
        if let Some(owner) = ClassOfRef(owner_type)
            && owner.complete.get()
            && owner.bases.is_null()
        {
            parameter.metadata.object_bytes = crate::compat::cpp_try!(self.size_of(owner_type, 0));
        }
        crate::compat::cpp_try!(self.program_.push_parameter(parameter));
        signature.parameter_count = signature.parameter_count.wrapping_add(1);
        for (i, &ty) in r#type.param_list().iter().enumerate() {
            let i = i as u32;
            let name = crate::compat::cpp_try!(
                self.argument_name(
                    signature
                        .parameter_count
                        .wrapping_sub(r#type.param_count())
                        .wrapping_add(i),
                )
            );
            let parameter = crate::compat::cpp_try!(self.parameter_for(ty, name));
            crate::compat::cpp_try!(self.program_.push_parameter(parameter));
        }
        signature.result = if indirect {
            IrType::scalar(IrTypeKind::Void)
        } else if result.is_reference() {
            self.program_.pointer_type()
        } else {
            crate::compat::cpp_try!(self.storage_type(result))
        };
        signature.boundary.result_classes = if indirect {
            0
        } else {
            crate::compat::cpp_try!(self.result_classes(result))
        };
        if needs_aggregate_shape(self.program_.target()) && signature.result.is_object() {
            signature.boundary.result_shape =
                crate::compat::cpp_try!(self.aggregate_shape(Some(result)));
        }
        if r#type.variadic {
            signature.boundary.arity = CAM_VARIADIC;
        }
        if nothrow {
            signature.boundary.unwind = CUM_NO;
        }
        let id = crate::compat::cpp_try!(self.program_.add_signature(&signature));
        crate::compat::cpp_try!(signatures.set(ptr::from_ref(member_pointer).cast(), id));
        Ok(id)
    }

    #[inline(never)]
    pub fn call_signature(
        &self,
        function: &'u SemanticType,
        nothrow: bool,
    ) -> Result<u32, SymbolFailure> {
        let r#type = function.canonical_type();
        let signatures = if nothrow {
            &self.nothrow_call_signatures_
        } else {
            &self.call_signatures_
        };
        let known = signatures.find(ptr::from_ref(r#type).cast());
        if known != PointerMap::kMissing {
            return Ok(known);
        }
        let mut signature = Signature {
            first_parameter: self.program_.parameters_len() as u32,
            parameter_count: r#type.param_count(),
            result: IrType::scalar(IrTypeKind::Void),
            boundary: Default::default(),
        };
        let result = r#type.element_type().must();
        let indirect = crate::compat::cpp_try!(self.indirect_result_type(result, r#type));
        if indirect {
            crate::compat::cpp_try!(self.push_result_parameter(result, false, &mut signature));
            let name = crate::compat::cpp_try!(self.argument_name(0));
            self.program_.set_last_parameter_name(name);
        }
        let mut complete = true;
        for (i, &ty) in r#type.param_list().iter().enumerate() {
            let i = i as u32;
            let name = crate::compat::cpp_try!(self.argument_name(if indirect {
                i.wrapping_add(1)
            } else {
                i
            }));
            let parameter = crate::compat::cpp_try!(self.parameter_for(ty, name));
            complete = complete
                && ty.referee().is_none_or(|referent| {
                    referent.kind == SemanticTypeKind::Function
                        || parameter.metadata.object_bytes != 0
                });
            crate::compat::cpp_try!(self.program_.push_parameter(parameter));
        }
        signature.result = if indirect {
            IrType::scalar(IrTypeKind::Void)
        } else if result.is_reference() {
            self.program_.pointer_type()
        } else {
            crate::compat::cpp_try!(self.storage_type(result))
        };
        signature.boundary.result_classes = if indirect {
            0
        } else {
            crate::compat::cpp_try!(self.result_classes(result))
        };
        if needs_aggregate_shape(self.program_.target()) && signature.result.is_object() {
            signature.boundary.result_shape =
                crate::compat::cpp_try!(self.aggregate_shape(Some(result)));
        }
        if r#type.variadic {
            signature.boundary.arity = CAM_VARIADIC;
        }
        if nothrow {
            signature.boundary.unwind = CUM_NO;
        }
        let id = crate::compat::cpp_try!(self.program_.add_signature(&signature));
        if complete {
            crate::compat::cpp_try!(signatures.set(ptr::from_ref(r#type).cast(), id));
        }
        Ok(id)
    }

    #[inline(never)]
    pub fn fenv_library_signature(
        &self,
        callee: Value,
        mut boundary: SignatureId,
    ) -> Result<SignatureId, SymbolFailure> {
        if !callee.is(ValueKind::Symbol) {
            return Ok(boundary);
        }
        let symbol = self.program_.symbol(callee.index as usize);
        let pending = if symbol.kind == SymbolKind::Unresolved
            && (callee.index as usize) < self.pending_index_.len()
            && self.pending_index_.at(callee.index as usize) != 0
        {
            Some(self.pending_index_.at(callee.index as usize) as usize - 1)
        } else {
            None
        };
        let math = if let Some(index) = pending
            && self.pending_.at(index).function
        {
            let metadata = self.pending_.at(index).metadata;
            self.program_
                .declared_math_function(callee.index, &metadata)
        } else {
            self.program_.math_function(callee.index)
        };
        if matches!(
            math,
            MathFunction::None | MathFunction::Abs | MathFunction::Fabs
        ) {
            return Ok(boundary);
        }
        if boundary == kNoId {
            if let Some(index) = pending {
                let declaration = self.pending_.at(index);
                if declaration.signature == kNoId
                    && let Some(entity) = self.pending_entity(index)
                {
                    let id = crate::compat::cpp_try!(self.function_signature(
                        entity,
                        false,
                        declaration.variant,
                    ));
                    let mut updated = self.pending_.at(index);
                    updated.signature = id;
                    self.pending_.set_at(index, updated);
                }
                boundary = self.pending_.at(index).signature;
            } else {
                boundary = self.program_.function_signature(symbol.detail as usize);
            }
        }
        if boundary == kNoId {
            return Ok(boundary);
        }
        let mut signature = self.program_.signature(boundary as usize);
        if signature.boundary.effects == CFXM_DEFAULT {
            return Ok(boundary);
        }
        let known = self.fenv_library_signatures_.find(&boundary);
        if let Some(known) = known {
            return Ok(known);
        }
        signature.boundary.effects = CFXM_DEFAULT;
        signature.boundary.repeatable = false;
        let effectful = crate::compat::cpp_try!(self.program_.add_signature(&signature));
        crate::compat::cpp_try!(self.fenv_library_signatures_.insert(&boundary, &effectful));
        Ok(effectful)
    }

    #[inline(never)]
    pub fn variable_symbol(&self, variable: &'u VariableEntity) -> Result<SymbolId, SymbolFailure> {
        let found = self.symbols_.find(ptr::from_ref(variable).cast());
        if found != PointerMap::kMissing {
            return Ok(found);
        }
        let mut spelling = ByteString::new();
        crate::compat::cpp_try!(
            self.qualified_spelling(LinkageScope(variable.base.owner.get()), &mut spelling)
        );
        let symbol;
        let decomposition = if variable.base.name.is_null() {
            self.unit_graph()
                .decomposition_ref(ptr::from_ref(&variable.base))
        } else {
            None
        };
        if !variable.is_template_parameter_object()
            && variable.base.name.is_null()
            && decomposition.is_none()
        {
            crate::compat::cpp_try!(spelling.append(b"__anonymous_union_object"));
            let symbol = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()));
            let class = variable
                .base
                .r#type
                .get()
                .must()
                .unqualified_type()
                .class_entity();
            if let Some(first) = FirstNamedMember(class) {
                // GNU evaluates the unqualified ABI string before the scope.
                let unqualified =
                    crate::compat::cpp_try!(self.abi_graph_.string(first.spelling_bytes()));
                let scope = crate::compat::cpp_try!(
                    self.abi_scope(LinkageScope(variable.base.owner.get()))
                );
                let target = AbiTarget {
                    kind: ABI_TARGET_ENTITY,
                    node: crate::compat::cpp_try!(self.abi_graph_.name(
                        scope,
                        unqualified,
                        AbiItems::Caller(&[]),
                        0,
                        false,
                    )),
                    ..Default::default()
                };
                let mut object = ByteString::new();
                crate::compat::cpp_try!(self.abi_graph_.encode_with(
                    &self.encoder_,
                    &target,
                    &mut object,
                ));
                #[cfg(not(feature = "telemetry-off"))]
                {
                    self.counters_
                        .mangled_names
                        .set(self.counters_.mangled_names.get().wrapping_add(1));
                }
                #[cfg(feature = "telemetry-off")]
                {
                    let mut counter = self.counters_.mangled_names.get();
                    counter.pre_increment();
                    self.counters_.mangled_names.set(counter);
                }
                let local = crate::compat::cpp_try!(self.local_object(object.as_bytes(), false));
                self.symbol_objects_.set_at(symbol as usize, local);
            }
            crate::compat::cpp_try!(self.symbols_.set(ptr::from_ref(variable).cast(), symbol));
            return Ok(symbol);
        }
        if variable.is_template_parameter_object() {
            crate::compat::cpp_try!(spelling.append(b"__template_parameter_object"));
        } else if let Some(decomposition) = decomposition {
            crate::compat::cpp_try!(spelling.append(b"__binding"));
            for binding in decomposition.binding_slice() {
                crate::compat::cpp_try!(spelling.append(b"__"));
                let binding = binding.get().must();
                crate::compat::cpp_try!(
                    spelling.append(
                        binding
                            .base
                            .base
                            .name
                            .borrow()
                            .must()
                            .spelling_cstr()
                            .to_bytes(),
                    )
                );
            }
        } else {
            crate::compat::cpp_try!(
                spelling.append(
                    variable
                        .base
                        .name
                        .borrow()
                        .must()
                        .spelling_cstr()
                        .to_bytes(),
                )
            );
        }
        let object = crate::compat::cpp_try!(self.variable_object(variable));
        if crate::compat::cpp_try!(self.unit_local_variable(variable)) {
            symbol = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()));
            let local = crate::compat::cpp_try!(
                self.local_object(object.as_bytes(), variable.c_linkage.get())
            );
            self.symbol_objects_.set_at(symbol as usize, local);
        } else {
            symbol = crate::compat::cpp_try!(
                self.external_symbol(object.as_bytes(), spelling.as_bytes())
            );
        }
        crate::compat::cpp_try!(self.symbols_.set(ptr::from_ref(variable).cast(), symbol));
        if self.program_.symbol(symbol as usize).kind == SymbolKind::Unresolved {
            let mut pending = PendingDeclaration {
                symbol,
                function: false,
                variant: EntryVariant::Complete,
                signature: 0,
                typed: false,
                r#type: IrType::scalar(IrTypeKind::Void),
                metadata: SymbolMetadata::default(),
                defined_here: false,
            };
            let ty = variable.base.r#type.get().must();
            pending.typed = ty.kind != SemanticTypeKind::Array
                && ty.unqualified_type().kind != SemanticTypeKind::Class
                && !IsVoid(ty);
            if pending.typed {
                pending.r#type = crate::compat::cpp_try!(self.storage_type(ty));
            }
            pending.metadata = crate::compat::cpp_try!(self.variable_metadata(variable, symbol));
            pending.defined_here =
                variable.defined.get() && pending.metadata.facts.flags & SF_REPLACEABLE.0 == 0;
            crate::compat::cpp_try!(self.set_pending(symbol, &pending, None));
        }
        let facts = variable.templ.get();
        if variable.is_template_parameter_object()
            && self.program_.symbol(symbol as usize).kind == SymbolKind::Unresolved
        {
            crate::compat::cpp_try!(self.define_global(symbol, variable, None, 0));
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.counters_
                    .globals
                    .set(self.counters_.globals.get().wrapping_add(1));
            }
            #[cfg(feature = "telemetry-off")]
            {
                let mut counter = self.counters_.globals.get();
                counter.pre_increment();
                self.counters_.globals.set(counter);
            }
        } else if let Some(facts) = facts
            && !facts.pattern.is_null()
            && self.program_.symbol(symbol as usize).kind == SymbolKind::Unresolved
            && !Analyzer::InstantiationSuppressed_variable(variable)
            && crate::compat::cpp_try!(self.analyzer().instantiate_variable(variable))
        {
            crate::compat::cpp_try!(self.define_global(
                symbol,
                variable,
                facts.initializer.ref_node(),
                facts.location().get(),
            ));
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.counters_
                    .globals
                    .set(self.counters_.globals.get().wrapping_add(1));
            }
            #[cfg(feature = "telemetry-off")]
            {
                let mut counter = self.counters_.globals.get();
                counter.pre_increment();
                self.counters_.globals.set(counter);
            }
        } else if facts.is_none()
            && variable.inline_member_definition().get()
            && variable.defined.get()
            && variable
                .base
                .owner
                .get()
                .is_some_and(|owner| owner.kind == ScopeKind::Class)
            && self.program_.symbol(symbol as usize).kind == SymbolKind::Unresolved
        {
            crate::compat::cpp_try!(self.define_global(symbol, variable, None, 0));
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.counters_
                    .globals
                    .set(self.counters_.globals.get().wrapping_add(1));
            }
            #[cfg(feature = "telemetry-off")]
            {
                let mut counter = self.counters_.globals.get();
                counter.pre_increment();
                self.counters_.globals.set(counter);
            }
        }
        if !self.0.c_constant_definitions_.is_empty() {
            let definition = self.c_constant_index_.find(ptr::from_ref(variable).cast());
            if definition != PointerMap::kMissing {
                self.demanded_c_constants_.push((definition, symbol))?;
            }
        }
        Ok(symbol)
    }
}

#[path = "symbol_lowering/type_encoding.rs"]
mod type_encoding;
use type_encoding::LibraryName;
#[path = "symbol_lowering/expressions.rs"]
mod expressions;
use expressions::{DeclaredClassInstantiation, ExplicitVisibility};
