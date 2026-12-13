//! Translation of dev/src/sema/pretty_function.cpp.
#![forbid(unsafe_code)]

use super::entity_records_h::{ClassEntity, EntityKind, EnumeratorEntity, NamespaceEntity};
use super::function_records_h::FunctionEntity;
use super::fundamental_type_cpp::FundamentalTypeName;
use super::fundamental_type_h::FundamentalType;
use super::integral_arithmetic_h::IsSignedType;
use super::semantic_graph_h::{Scope, ScopeKind};
use super::semantic_types_h::{
    RefQualifier, Type, TypeKind, kAtomic, kConst, kRestrict, kVolatile,
};
use super::semantic_unit_h::SemanticGraph;
use super::subobject_address_h::{SubobjectAddress, SubobjectOf};
use super::template_addresses_cpp::AddressArgument;
use super::template_records_h::{TemplateHead, TemplateRole};
use super::token_kind_h::TokenKind;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::node::Must as _;
use crate::compat::{decimal, vector};
use std::ptr;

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
    if cv & kAtomic != 0 {
        crate::compat::cpp_try!(out.append(b"_Atomic "));
    }
    Ok(())
}

fn FundamentalSpelling(r#type: FundamentalType) -> &'static [u8] {
    match r#type {
        FundamentalType::ShortInt => b"short",
        FundamentalType::LongInt => b"long",
        FundamentalType::LongLongInt => b"long long",
        FundamentalType::UnsignedShortInt => b"unsigned short",
        FundamentalType::UnsignedLongInt => b"unsigned long",
        FundamentalType::UnsignedLongLongInt => b"unsigned long long",
        FundamentalType::NullptrT => b"std::nullptr_t",
        _ => FundamentalTypeName(r#type).to_bytes(),
    }
}

fn AppendParameters(function: &Type, out: &mut ByteString) -> Result<(), StringError> {
    crate::compat::cpp_try!(out.push_back(b'('));
    for (i, &parameter) in function.param_list().iter().enumerate() {
        if i != 0 {
            crate::compat::cpp_try!(out.append(b", "));
        }
        if parameter.kind == TypeKind::Array {
            let element = parameter.element_type().must();
            crate::compat::cpp_try!(AppendType(
                element,
                crate::compat::cpp_try!(ByteString::from_bytes(
                    if element.kind == TypeKind::Array {
                        b"(*)"
                    } else {
                        b"*"
                    },
                )),
                out,
            ));
        } else if parameter.kind == TypeKind::Function {
            crate::compat::cpp_try!(AppendType(
                parameter,
                crate::compat::cpp_try!(ByteString::from_bytes(b"(*)")),
                out,
            ));
        } else {
            crate::compat::cpp_try!(AppendType(parameter, ByteString::new(), out));
        }
    }
    if function.variadic {
        crate::compat::cpp_try!(out.append(if function.param_count() != 0 {
            b", ..."
        } else {
            b"..."
        }));
    }
    crate::compat::cpp_try!(out.push_back(b')'));
    if function.function_cv & kConst != 0 {
        crate::compat::cpp_try!(out.append(b" const"));
    }
    if function.function_cv & kVolatile != 0 {
        crate::compat::cpp_try!(out.append(b" volatile"));
    }
    if function.r#ref != RefQualifier::None {
        crate::compat::cpp_try!(out.append(if function.r#ref == RefQualifier::LValue {
            b" &"
        } else {
            b" &&"
        }));
    }
    Ok(())
}

fn AppendClassName(cls: &ClassEntity, out: &mut ByteString) -> Result<(), StringError> {
    crate::compat::cpp_try!(AppendScope(cls.base.owner.get(), out));
    let Some(name) = cls.base.name.borrow() else {
        crate::compat::cpp_try!(out.append(if cls.key.get() == TokenKind::KW_UNION {
            b"(anonymous union)"
        } else if cls.key.get() == TokenKind::KW_STRUCT {
            b"(anonymous struct)"
        } else {
            b"(anonymous class)"
        }));
        return Ok(());
    };
    crate::compat::cpp_try!(out.append(name.spelling_cstr().to_bytes()));
    let Some(facts) = cls.templ.get() else {
        return Ok(());
    };
    if facts.role.get() != TemplateRole::Specialization {
        return Ok(());
    }
    crate::compat::cpp_try!(out.push_back(b'<'));
    let mut first = true;
    if let Some(arguments) = facts.argument_types() {
        for &argument in arguments {
            let argument_type = argument.must();
            if argument_type.kind == TypeKind::Pack {
                for &element in argument_type.param_list() {
                    if !first {
                        crate::compat::cpp_try!(out.append(b", "));
                    }
                    first = false;
                    crate::compat::cpp_try!(AppendArgument(element, out, false));
                }
            } else {
                if !first {
                    crate::compat::cpp_try!(out.append(b", "));
                }
                first = false;
                crate::compat::cpp_try!(AppendArgument(argument_type, out, false));
            }
        }
    }
    crate::compat::cpp_try!(out.push_back(b'>'));
    Ok(())
}

fn AppendScope(mut scope: Option<&Scope>, out: &mut ByteString) -> Result<(), StringError> {
    while let Some(candidate) = scope {
        if candidate.kind == ScopeKind::Namespace
            || candidate.kind == ScopeKind::Class
            || (candidate.kind == ScopeKind::Function
                && candidate
                    .entity
                    .get()
                    .is_some_and(|entity| entity.kind() == EntityKind::Function))
        {
            break;
        }
        scope = candidate.parent.get();
    }
    let Some(scope) = scope else {
        return Ok(());
    };
    let Some(entity) = scope.entity.handle() else {
        return Ok(());
    };
    if scope.kind == ScopeKind::Namespace {
        let space = entity.cast::<NamespaceEntity>().get();
        if space.base.owner.is_null() {
            return Ok(());
        }
        crate::compat::cpp_try!(AppendScope(space.base.owner.get(), out));
        if let Some(name) = space.base.name.borrow() {
            if !space.is_inline.get() {
                crate::compat::cpp_try!(out.append(name.spelling_cstr().to_bytes()));
                crate::compat::cpp_try!(out.append(b"::"));
            }
        } else {
            crate::compat::cpp_try!(out.append(b"(anonymous namespace)::"));
        }
        return Ok(());
    }
    if scope.kind == ScopeKind::Class {
        crate::compat::cpp_try!(AppendClassName(entity.cast::<ClassEntity>().get(), out));
        crate::compat::cpp_try!(out.append(b"::"));
        return Ok(());
    }
    let function = entity.cast::<FunctionEntity>().get();
    crate::compat::cpp_try!(AppendScope(function.base.owner.get(), out));
    crate::compat::cpp_try!(
        out.append(crate::compat::cpp_try!(predefined_function_name(function)).as_bytes())
    );
    crate::compat::cpp_try!(AppendParameters(function.base.r#type.get().must(), out,));
    crate::compat::cpp_try!(out.append(b"::"));
    Ok(())
}

fn AppendCharacter(value: u64, out: &mut ByteString) -> Result<(), StringError> {
    if (0x20..0x7f).contains(&value) && value != b'\'' as u64 && value != b'\\' as u64 {
        crate::compat::cpp_try!(out.push_back(value as u8));
    } else {
        // snprintf("\\x%llx") uses a bounded 24-byte local buffer and cannot
        // allocate. Produce exactly those lowercase hexadecimal bytes.
        let mut buffer = [0u8; 24];
        let mut end = buffer.len();
        let mut digits = value;
        loop {
            end -= 1;
            buffer[end] = b"0123456789abcdef"[(digits & 15) as usize];
            digits >>= 4;
            if digits == 0 {
                break;
            }
        }
        end -= 2;
        buffer[end..end + 2].copy_from_slice(b"\\x");
        crate::compat::cpp_try!(out.append(&buffer[end..]));
    }
    Ok(())
}

fn AppendValue(mut r#type: &Type, bits: u64, out: &mut ByteString) -> Result<(), StringError> {
    if r#type.kind == TypeKind::Enum {
        let enumeration = r#type.enum_entity().must();
        let scope = if enumeration.scoped.get() {
            enumeration.scope.get()
        } else {
            enumeration.base.owner.get()
        };
        let mut binding = scope.and_then(|scope| scope.bindings.get());
        while let Some(current) = binding {
            let Some(enumerator) = current.entity.get_as::<EnumeratorEntity>() else {
                binding = current.next.get();
                continue;
            };
            if enumerator.enumeration.ptr().cast_const() != ptr::from_ref(enumeration)
                || enumerator.value.bits.get() != bits
            {
                binding = current.next.get();
                continue;
            }
            if enumeration.scoped.get() {
                crate::compat::cpp_try!(AppendType(r#type, ByteString::new(), out));
                crate::compat::cpp_try!(out.append(b"::"));
            } else {
                crate::compat::cpp_try!(AppendScope(enumerator.base.owner.get(), out));
            }
            crate::compat::cpp_try!(
                out.append(
                    enumerator
                        .base
                        .name
                        .borrow()
                        .must()
                        .spelling_cstr()
                        .to_bytes()
                )
            );
            return Ok(());
        }
        crate::compat::cpp_try!(out.push_back(b'('));
        crate::compat::cpp_try!(AppendType(r#type, ByteString::new(), out));
        crate::compat::cpp_try!(out.push_back(b')'));
        if let Some(underlying) = enumeration.underlying.get() {
            r#type = underlying;
        }
        if r#type.kind == TypeKind::Enum {
            crate::compat::cpp_try!(
                out.append(crate::compat::cpp_try!(decimal::unsigned(bits)).as_bytes())
            );
            return Ok(());
        }
    }
    let negative = IsSignedType(Some(r#type)) && (bits as i64) < 0;
    let digits = if negative {
        let mut result = crate::compat::cpp_try!(decimal::unsigned(0u64.wrapping_sub(bits)));
        crate::compat::cpp_try!(result.insert_prefix(b"-"));
        result
    } else {
        crate::compat::cpp_try!(decimal::unsigned(bits))
    };
    match r#type.fundamental {
        FundamentalType::Bool => {
            crate::compat::cpp_try!(out.append(if bits != 0 { b"true" } else { b"false" }))
        }
        FundamentalType::Char
        | FundamentalType::Char16T
        | FundamentalType::Char8T
        | FundamentalType::Char32T
        | FundamentalType::WcharT => {
            crate::compat::cpp_try!(out.append(match r#type.fundamental {
                FundamentalType::Char8T => b"u8'",
                FundamentalType::Char16T => b"u'",
                FundamentalType::Char32T => b"U'",
                FundamentalType::WcharT => b"L'",
                _ => b"'",
            }));
            crate::compat::cpp_try!(AppendCharacter(bits, out));
            crate::compat::cpp_try!(out.push_back(b'\''));
        }
        FundamentalType::UnsignedInt
        | FundamentalType::LongInt
        | FundamentalType::UnsignedLongInt
        | FundamentalType::LongLongInt
        | FundamentalType::UnsignedLongLongInt => {
            let suffix: &[u8] = match r#type.fundamental {
                FundamentalType::UnsignedInt => b"U",
                FundamentalType::LongInt => b"L",
                FundamentalType::UnsignedLongInt => b"UL",
                FundamentalType::LongLongInt => b"LL",
                _ => b"ULL",
            };
            // The pinned const-string + literal overload reserves the
            // combined length once on an empty result string.
            let combined = crate::compat::cpp_try!(ByteString::concat(digits.as_bytes(), suffix));
            crate::compat::cpp_try!(out.append(combined.as_bytes()));
        }
        FundamentalType::Int => crate::compat::cpp_try!(out.append(digits.as_bytes())),
        _ => {
            crate::compat::cpp_try!(out.push_back(b'('));
            crate::compat::cpp_try!(out.append(FundamentalSpelling(r#type.fundamental)));
            crate::compat::cpp_try!(out.push_back(b')'));
            crate::compat::cpp_try!(out.append(digits.as_bytes()));
        }
    }
    Ok(())
}

fn AppendSubobject(
    address: &SubobjectAddress,
    out: &mut ByteString,
    qualified: bool,
) -> Result<(), StringError> {
    let Some(path) = address.described_path() else {
        let mut text = decimal::signed(address.offset)?;
        text.insert_prefix(b" + ")?;
        text.append(b" bytes")?;
        return out.append(text.as_bytes());
    };
    for step in path {
        let Some(member) = step.member.get() else {
            let mut text = decimal::unsigned(step.index)?;
            text.insert_prefix(b"[")?;
            text.push_back(b']')?;
            out.append(text.as_bytes())?;
            continue;
        };
        let variable = member.variable.get().must();
        out.push_back(b'.')?;
        if qualified {
            let owner_entity = variable.owner.get().must().entity.get().must();
            if !owner_entity.name.is_null() {
                AppendType(owner_entity.r#type.get().must(), ByteString::new(), out)?;
                out.append(b"::")?;
            }
        }
        out.append(variable.name.borrow().must().spelling_cstr().to_bytes())?;
    }
    if address.one_past {
        out.append(b" + 1")?;
    }
    Ok(())
}

fn AppendArgument(
    argument: &Type,
    out: &mut ByteString,
    source_location: bool,
) -> Result<(), StringError> {
    match argument.kind {
        TypeKind::Value => {
            if AddressArgument(argument) {
                let Some(entity) = argument.entity.get() else {
                    crate::compat::cpp_try!(out.append(b"nullptr"));
                    return Ok(());
                };
                let address = SubobjectOf(argument);
                let pointer = !argument.element_type().must().is_reference();
                let qualified = source_location && address.is_some();
                if pointer {
                    out.append(if qualified { b"(& " } else { b"&" })?;
                }
                crate::compat::cpp_try!(AppendScope(entity.owner.get(), out));
                crate::compat::cpp_try!(
                    out.append(
                        entity
                            .name
                            .borrow()
                            .map_or(b"" as &[u8], |name| name.spelling_cstr().to_bytes()),
                    )
                );
                if let Some(address) = address {
                    AppendSubobject(address, out, qualified)?;
                    if qualified && pointer {
                        out.push_back(b')')?;
                    }
                }
                return Ok(());
            }
            crate::compat::cpp_try!(AppendValue(
                argument.element_type().must(),
                argument.bound,
                out,
            ));
        }
        TypeKind::Template => {
            let entity = argument.entity.get().must();
            crate::compat::cpp_try!(AppendScope(entity.owner.get(), out));
            crate::compat::cpp_try!(
                out.append(
                    entity
                        .name
                        .borrow()
                        .map_or(b"" as &[u8], |name| name.spelling_cstr().to_bytes()),
                )
            );
        }
        TypeKind::Pack => {
            crate::compat::cpp_try!(out.push_back(b'<'));
            for (i, &element) in argument.param_list().iter().enumerate() {
                if i != 0 {
                    crate::compat::cpp_try!(out.append(b", "));
                }
                crate::compat::cpp_try!(AppendArgument(element, out, source_location));
            }
            crate::compat::cpp_try!(out.push_back(b'>'));
        }
        _ => crate::compat::cpp_try!(AppendType(argument, ByteString::new(), out)),
    }
    Ok(())
}

fn AppendType(
    mut r#type: &Type,
    mut inner: ByteString,
    out: &mut ByteString,
) -> Result<(), StringError> {
    loop {
        let wrap = !inner.as_bytes().is_empty();
        match r#type.kind {
            TypeKind::Pointer
            | TypeKind::BlockPointer
            | TypeKind::LValueReference
            | TypeKind::RValueReference
            | TypeKind::MemberPointer => {
                let mut prefix = ByteString::new();
                if r#type.kind == TypeKind::MemberPointer {
                    crate::compat::cpp_try!(AppendType(
                        r#type.owner_type().must(),
                        ByteString::new(),
                        &mut prefix,
                    ));
                    crate::compat::cpp_try!(prefix.append(b"::"));
                }
                crate::compat::cpp_try!(prefix.append(
                    if r#type.kind == TypeKind::Pointer || r#type.kind == TypeKind::MemberPointer {
                        b"*"
                    } else if r#type.kind == TypeKind::BlockPointer {
                        b"^"
                    } else if r#type.kind == TypeKind::LValueReference {
                        b"&"
                    } else {
                        b"&&"
                    },
                ));
                if r#type.cv != 0 {
                    let mut cv = ByteString::new();
                    crate::compat::cpp_try!(AppendCv(r#type.cv, &mut cv));
                    crate::compat::cpp_try!(cv.resize(cv.len() - 1, 0));
                    crate::compat::cpp_try!(prefix.append(cv.as_bytes()));
                    if wrap {
                        crate::compat::cpp_try!(prefix.push_back(b' '));
                    }
                }
                inner.move_assign(crate::compat::cpp_try!(ByteString::concat(
                    prefix.as_bytes(),
                    inner.as_bytes(),
                )));
                let element = r#type.element_type().must();
                let next = element.kind;
                if next == TypeKind::Array || next == TypeKind::Function {
                    let mut wrapped =
                        crate::compat::cpp_try!(ByteString::concat(b"(", inner.as_bytes()));
                    crate::compat::cpp_try!(wrapped.append(b")"));
                    inner.move_assign(wrapped);
                }
                r#type = element;
                continue;
            }
            TypeKind::Complex => {
                crate::compat::cpp_try!(AppendCv(r#type.cv, out));
                {
                    let mut text = crate::compat::cpp_try!(ByteString::from_bytes(b"_Complex "));
                    crate::compat::cpp_try!(text.append(FundamentalSpelling(
                        r#type.element_type().must().fundamental
                    )));
                    crate::compat::cpp_try!(out.append(text.as_bytes()));
                }
                if !inner.as_bytes().is_empty() {
                    crate::compat::cpp_try!(
                        out.append(
                            crate::compat::cpp_try!(ByteString::concat(b" ", inner.as_bytes()))
                                .as_bytes(),
                        )
                    );
                }
                return Ok(());
            }
            TypeKind::Mode => {
                r#type = r#type.element_type().must();
                continue;
            }
            TypeKind::Vector => {
                crate::compat::cpp_try!(AppendCv(r#type.cv, out));
                {
                    let mut text = crate::compat::cpp_try!(decimal::unsigned(r#type.bound));
                    crate::compat::cpp_try!(text.insert_prefix(b"__attribute__((__vector_size__("));
                    crate::compat::cpp_try!(text.append(b" * sizeof("));
                    crate::compat::cpp_try!(text.append(FundamentalSpelling(
                        r#type.element_type().must().fundamental
                    )));
                    crate::compat::cpp_try!(text.append(b")))) "));
                    crate::compat::cpp_try!(text.append(FundamentalSpelling(
                        r#type.element_type().must().fundamental
                    )));
                    crate::compat::cpp_try!(out.append(text.as_bytes()));
                }
                if !inner.as_bytes().is_empty() {
                    crate::compat::cpp_try!(
                        out.append(
                            crate::compat::cpp_try!(ByteString::concat(b" ", inner.as_bytes()))
                                .as_bytes(),
                        )
                    );
                }
                return Ok(());
            }
            TypeKind::Array => {
                if r#type.has_array_bound() {
                    let mut text = crate::compat::cpp_try!(decimal::unsigned(r#type.bound));
                    crate::compat::cpp_try!(text.insert_prefix(b"["));
                    crate::compat::cpp_try!(text.append(b"]"));
                    crate::compat::cpp_try!(inner.append(text.as_bytes()));
                } else {
                    crate::compat::cpp_try!(inner.append(b"[]"));
                }
                r#type = r#type.element_type().must();
                continue;
            }
            TypeKind::Function => {
                let mut parameters = ByteString::new();
                crate::compat::cpp_try!(AppendParameters(r#type, &mut parameters));
                crate::compat::cpp_try!(inner.append(parameters.as_bytes()));
                r#type = r#type.element_type().must();
                continue;
            }
            _ => (),
        }
        crate::compat::cpp_try!(AppendCv(r#type.cv, out));
        match r#type.kind {
            TypeKind::Fundamental => {
                crate::compat::cpp_try!(out.append(FundamentalSpelling(r#type.fundamental)))
            }
            TypeKind::Class => {
                crate::compat::cpp_try!(AppendClassName(r#type.class_entity().must(), out,))
            }
            TypeKind::Enum => {
                let entity = r#type.entity.get().must();
                crate::compat::cpp_try!(AppendScope(entity.owner.get(), out));
                crate::compat::cpp_try!(
                    out.append(
                        entity
                            .name
                            .borrow()
                            .map_or(b"(anonymous enum)" as &[u8], |name| name
                                .spelling_cstr()
                                .to_bytes()),
                    )
                );
            }
            TypeKind::Expansion => {
                crate::compat::cpp_try!(AppendType(
                    r#type.element_type().must(),
                    ByteString::new(),
                    out,
                ));
                crate::compat::cpp_try!(out.append(b"..."));
            }
            TypeKind::BoundPack | TypeKind::Value | TypeKind::Pack | TypeKind::Template => {
                crate::compat::cpp_try!(AppendArgument(
                    if r#type.kind == TypeKind::BoundPack {
                        r#type.element_type().must()
                    } else {
                        r#type
                    },
                    out,
                    false,
                ))
            }
            _ => crate::compat::cpp_try!(
                out.append(
                    r#type
                        .entity
                        .get()
                        .and_then(|entity| entity.name.borrow())
                        .map_or(b"auto" as &[u8], |name| name.spelling_cstr().to_bytes()),
                )
            ),
        }
        if wrap {
            crate::compat::cpp_try!(
                out.append(
                    crate::compat::cpp_try!(ByteString::concat(
                        if inner.as_bytes()[0] == b'[' {
                            b""
                        } else {
                            b" "
                        },
                        inner.as_bytes(),
                    ))
                    .as_bytes(),
                )
            );
        }
        return Ok(());
    }
}

fn AppendBindings<'a>(
    head: &TemplateHead,
    arguments: impl IntoIterator<Item = Option<&'a Type>>,
    out: &mut ByteString,
    source_location: bool,
) -> Result<(), StringError> {
    for (&parameter, argument) in head.parameter_list().iter().zip(arguments) {
        let Some(name) = parameter.base.name.borrow() else {
            continue;
        };
        crate::compat::cpp_try!(out.append(if out.as_bytes().is_empty() {
            b""
        } else {
            b", "
        }));
        crate::compat::cpp_try!(out.append(name.spelling_cstr().to_bytes()));
        crate::compat::cpp_try!(out.append(b" = "));
        crate::compat::cpp_try!(AppendArgument(argument.must(), out, source_location,));
    }
    Ok(())
}

pub(super) fn predefined_function_name(
    function: &FunctionEntity,
) -> Result<ByteString, StringError> {
    let label = function.label.as_bytes().must();
    if function.conversion.get() {
        let mut name = crate::compat::cpp_try!(ByteString::from_bytes(b"operator "));
        crate::compat::cpp_try!(AppendType(
            function.base.r#type.get().must().element_type().must(),
            ByteString::new(),
            &mut name,
        ));
        return Ok(name);
    }
    if label.starts_with(b"operator") && label.len() > 8 && label[8].is_ascii_lowercase() {
        let mut name = crate::compat::cpp_try!(ByteString::from_bytes(b"operator "));
        crate::compat::cpp_try!(name.append(&label[8..]));
        return Ok(name);
    }
    ByteString::from_bytes(label)
}

pub(super) fn pretty_function_name(
    function: &FunctionEntity,
    graph: &SemanticGraph,
    source_location: bool,
) -> Result<ByteString, StringError> {
    let mut text = ByteString::new();
    if function.is_static.get() && function.member.get() {
        crate::compat::cpp_try!(text.append(b"static "));
    }
    if function.is_virtual.get() {
        crate::compat::cpp_try!(text.append(b"virtual "));
    }
    let mut declarator = ByteString::new();
    crate::compat::cpp_try!(AppendScope(function.base.owner.get(), &mut declarator));
    crate::compat::cpp_try!(
        declarator.append(crate::compat::cpp_try!(predefined_function_name(function)).as_bytes())
    );
    crate::compat::cpp_try!(AppendParameters(
        function.base.r#type.get().must(),
        &mut declarator,
    ));
    let lambda = function.base.owner.get().is_some_and(|owner| {
        owner.kind == ScopeKind::Class
            && owner
                .entity
                .get_as::<ClassEntity>()
                .and_then(|cls| graph.closure_call(ptr::from_ref(cls)))
                .is_some_and(|call| ptr::eq(call, function))
    });
    if function.constructor.get() || function.destructor.get() {
        crate::compat::cpp_try!(text.append(declarator.as_bytes()));
    } else if function.placeholder_result.get() || lambda {
        crate::compat::cpp_try!(text.append(
            crate::compat::cpp_try!(ByteString::concat(b"auto ", declarator.as_bytes())).as_bytes(),
        ));
    } else {
        crate::compat::cpp_try!(AppendType(
            function.base.r#type.get().must().element_type().must(),
            crate::compat::cpp_try!(ByteString::from_bytes(declarator.as_bytes())),
            &mut text,
        ));
    }
    let mut classes = Vec::new();
    let mut scope = function.base.owner.get();
    while let Some(owner) = scope {
        if owner.kind == ScopeKind::Class
            && let Some(class) = owner.entity.get_as::<ClassEntity>()
            && let Some(template) = class.templ.get()
            && template.role.get() == TemplateRole::Specialization
            && template
                .pattern
                .get()
                .is_some_and(|pattern| !pattern.templ.is_null())
            && !template.explicit_specialization.get()
        {
            crate::compat::cpp_try!(vector::push(&mut classes, class));
        }
        scope = owner.parent.get();
    }
    let mut bindings = ByteString::new();
    let mut i = classes.len();
    while i != 0 {
        i -= 1;
        let facts = classes[i].templ.get().must();
        if let Some(head) = facts
            .pattern
            .get()
            .and_then(|pattern| pattern.templ.get())
            .and_then(|templ| templ.head.get())
            && let Some(arguments) = facts.argument_types()
        {
            crate::compat::cpp_try!(AppendBindings(
                head,
                arguments.iter().copied(),
                &mut bindings,
                source_location,
            ));
        }
    }
    if let Some(primary) = function.primary.get()
        && !function.explicit_specialization.get()
        && let Some(templ) = function.templ.get()
        && !templ.argument_list().is_empty()
        && let Some(head) = primary.templ.get().and_then(|templ| templ.head.get())
    {
        crate::compat::cpp_try!(AppendBindings(
            head,
            templ.argument_list().iter().copied().map(Some),
            &mut bindings,
            source_location,
        ));
    }
    if !bindings.as_bytes().is_empty() {
        let mut suffix = crate::compat::cpp_try!(ByteString::concat(b" [", bindings.as_bytes()));
        crate::compat::cpp_try!(suffix.append(b"]"));
        crate::compat::cpp_try!(text.append(suffix.as_bytes()));
    }
    Ok(text)
}

#[inline(never)]
pub fn PredefinedFunctionName(function: &FunctionEntity) -> Result<ByteString, StringError> {
    predefined_function_name(function)
}

#[inline(never)]
pub fn PrettyFunctionName(
    function: &FunctionEntity,
    graph: &SemanticGraph,
    source_location: bool,
) -> Result<ByteString, StringError> {
    pretty_function_name(function, graph, source_location)
}
