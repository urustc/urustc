//! Translation of dev/src/lower/debug_names.cpp.
#![forbid(unsafe_code)]
use super::debug_info_h::{DebugFailure, DebugInfo};
use super::entity_records_h::{ClassEntity, ConstantState, Entity, EntityKind, VariableEntity};
use super::function_records_h::FunctionEntity;
use super::fundamental_type_h::{FundamentalType, FundamentalTypeName};
use super::integral_arithmetic_h::{IntegralKind, IntegralKindOf};
use super::lowir_debug_info_h::*;
use super::pointer_map_h::PointerMap;
use super::program_lowering_h::UnitLowering;
use super::semantic_graph_h::{Scope, ScopeKind};
use super::semantic_types_h::{Type, TypeKind, kConst, kVolatile};
use crate::compat::derived::GraphRef;
use crate::compat::{RuntimeError, byte_string::ByteString, decimal, node::Must as _, vector};
use std::ptr;

impl DebugInfo {
    #[inline(never)]
    pub fn finish(
        &mut self,
        lowering: &UnitLowering<'_, '_, '_>,
        root: Option<&Scope>,
    ) -> Result<(), DebugFailure> {
        let mut pending = Vec::new();
        if let Some(root) = root {
            crate::compat::cpp_try!(vector::push(&mut pending, root));
        }
        while let Some(current) = pending.pop() {
            let mut child = current.children.get();
            while let Some(next) = child {
                crate::compat::cpp_try!(vector::push(&mut pending, next));
                child = next.next_sibling.get();
            }
            if current.kind != ScopeKind::Namespace && current.kind != ScopeKind::Class {
                continue;
            }
            if current.kind == ScopeKind::Class
                && current.entity.get().is_none_or(|entity| {
                    self.types_.find(entity.r#type.ptr().cast()) == PointerMap::kMissing
                })
            {
                continue;
            }
            let mut bindings = current.bindings.get();
            while let Some(binding) = bindings {
                if let Some(entity) = binding.entity.get()
                    && entity.kind() == EntityKind::Typedef
                    && let Some(name) = entity.name.borrow()
                    && self.aliases_.find(ptr::from_ref(entity).cast()) == PointerMap::kMissing
                {
                    let referenced = self.types_.find(entity.r#type.ptr().cast());
                    if referenced != PointerMap::kMissing {
                        let mut alias = DebugType {
                            kind: DebugKind::Alias,
                            ..DebugType::default()
                        };
                        alias.parent =
                            crate::compat::cpp_try!(self.scope(lowering, entity.owner.get()));
                        alias.name = crate::compat::cpp_try!(self.intern(
                            lowering,
                            &crate::compat::cpp_try!(ByteString::from_bytes(
                                name.spelling_cstr().to_bytes(),
                            )),
                        ));
                        alias.r#type = referenced;
                        let id = crate::compat::cpp_try!(self.add(lowering, alias));
                        crate::compat::cpp_try!(
                            self.aliases_.set(ptr::from_ref(entity).cast(), id)
                        );
                    }
                }
                bindings = binding.next.get();
            }
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn entity_name(
        &mut self,
        entity: GraphRef<'_, Entity>,
        qualified: bool,
    ) -> Result<ByteString, DebugFailure> {
        let mut result = ByteString::new();
        let mut owner = entity.owner.get();
        if qualified {
            while let Some(scope) = owner {
                if scope.kind == ScopeKind::Namespace || scope.kind == ScopeKind::Class {
                    break;
                }
                owner = scope.parent.get();
            }
            if let Some(enclosing) = owner.and_then(|scope| scope.entity.handle())
                && enclosing.name.borrow().is_some()
            {
                let mut text = crate::compat::cpp_try!(self.entity_name(enclosing, true));
                crate::compat::cpp_try!(text.append(b"::"));
                result.move_assign(text);
            }
        }
        if let Some(name) = entity.name.borrow() {
            crate::compat::cpp_try!(result.append(name.spelling_cstr().to_bytes()));
        }
        if let Some(class) = entity.downcast::<ClassEntity>()
            && let Some(facts) = class.templ.get()
            && !facts.argument_pointer().is_null()
        {
            crate::compat::cpp_try!(result.push_back(b'<'));
            for (i, &argument) in facts.argument_types().must().iter().enumerate() {
                if i != 0 {
                    crate::compat::cpp_try!(result.append(b", "));
                }
                let text = crate::compat::cpp_try!(self.name(argument, true));
                crate::compat::cpp_try!(result.append(text.as_bytes()));
            }
            crate::compat::cpp_try!(result.push_back(b'>'));
        }
        Ok(result)
    }

    #[inline(never)]
    pub(super) fn name(
        &mut self,
        source: Option<&Type>,
        qualified: bool,
    ) -> Result<ByteString, DebugFailure> {
        let Some(source) = source else {
            return Ok(crate::compat::cpp_try!(ByteString::from_bytes(b"void",)));
        };
        if source.cv != 0 {
            let mut qualifiers =
                crate::compat::cpp_try!(ByteString::from_bytes(if source.cv & kConst != 0 {
                    b" const"
                } else {
                    b""
                },));
            crate::compat::cpp_try!(qualifiers.append(if source.cv & kVolatile != 0 {
                b" volatile"
            } else {
                b""
            },));
            if source.kind == TypeKind::Pointer {
                let mut text =
                    crate::compat::cpp_try!(self.name(Some(source.unqualified_type()), qualified));
                crate::compat::cpp_try!(text.append(qualifiers.as_bytes()));
                return Ok(text);
            }
            let mut inner =
                crate::compat::cpp_try!(self.name(Some(source.unqualified_type()), qualified));
            // The source uses substr(1), including its out_of_range on an
            // atomic-only qualifier with no const/volatile spelling.
            if qualifiers.is_empty() {
                return Err(DebugFailure::OutOfRange(crate::compat::cpp_try!(
                    RuntimeError::new(
                        b"basic_string::substr: __pos (which is 1) > this->size() (which is 0)",
                    )
                )));
            }
            let mut text =
                crate::compat::cpp_try!(ByteString::from_bytes(&qualifiers.as_bytes()[1..],));
            crate::compat::cpp_try!(text.append(b" "));
            // libstdc++ rvalue+rvalue operator+ may return the right
            // allocation when the combined bytes fit only that capacity.
            let length = text.len() + inner.len();
            if length > text.capacity() && length <= inner.capacity() {
                crate::compat::cpp_try!(inner.insert_prefix(text.as_bytes()));
                return Ok(inner);
            }
            crate::compat::cpp_try!(text.append(inner.as_bytes()));
            return Ok(text);
        }
        match source.kind {
            TypeKind::Fundamental => Ok(crate::compat::cpp_try!(ByteString::from_bytes(
                FundamentalTypeName(source.fundamental).to_bytes()
            ))),
            TypeKind::BitInt => {
                let mut digits = crate::compat::cpp_try!(decimal::unsigned(source.bound));
                let prefix = if source.fundamental == FundamentalType::UnsignedInt {
                    b"unsigned ".as_slice()
                } else {
                    b"".as_slice()
                };
                let mut text = crate::compat::cpp_try!(ByteString::from_bytes(prefix));
                crate::compat::cpp_try!(text.append(b"_BitInt("));
                let length = text.len() + digits.len();
                if length > text.capacity() && length <= digits.capacity() {
                    crate::compat::cpp_try!(digits.insert_prefix(text.as_bytes()));
                    crate::compat::cpp_try!(digits.push_back(b')'));
                    Ok(digits)
                } else {
                    crate::compat::cpp_try!(text.append(digits.as_bytes()));
                    crate::compat::cpp_try!(text.push_back(b')'));
                    Ok(text)
                }
            }
            TypeKind::Class | TypeKind::Enum => {
                self.entity_name(source.entity.handle().must(), qualified)
            }
            TypeKind::Pointer | TypeKind::LValueReference | TypeKind::RValueReference => {
                let mut result =
                    crate::compat::cpp_try!(self.name(source.element_type(), qualified));
                if source.kind == TypeKind::RValueReference {
                    crate::compat::cpp_try!(result.append(b"&&"));
                } else {
                    crate::compat::cpp_try!(result.push_back(
                        if source.kind == TypeKind::Pointer {
                            b'*'
                        } else {
                            b'&'
                        },
                    ));
                }
                Ok(result)
            }
            TypeKind::Array => {
                let mut digits = crate::compat::cpp_try!(decimal::unsigned(source.bound));
                let mut text = crate::compat::cpp_try!(self.name(source.element_type(), qualified));
                crate::compat::cpp_try!(text.push_back(b'['));
                let length = text.len() + digits.len();
                if length > text.capacity() && length <= digits.capacity() {
                    crate::compat::cpp_try!(digits.insert_prefix(text.as_bytes()));
                    crate::compat::cpp_try!(digits.push_back(b']'));
                    Ok(digits)
                } else {
                    crate::compat::cpp_try!(text.append(digits.as_bytes()));
                    crate::compat::cpp_try!(text.push_back(b']'));
                    Ok(text)
                }
            }
            TypeKind::Pack => {
                let mut result = ByteString::new();
                for (i, &param) in source.param_list().iter().enumerate() {
                    if i != 0 {
                        crate::compat::cpp_try!(result.append(b", "));
                    }
                    let text = crate::compat::cpp_try!(self.name(Some(param), qualified));
                    crate::compat::cpp_try!(result.append(text.as_bytes()));
                }
                Ok(result)
            }
            TypeKind::Value => {
                if let Some(entity) = source.entity.handle() {
                    let mut text = crate::compat::cpp_try!(self.entity_name(entity, true));
                    crate::compat::cpp_try!(text.insert_prefix(
                        if source.element_type().must().is_reference() {
                            b""
                        } else {
                            b"&"
                        },
                    ));
                    return Ok(text);
                }
                if source
                    .element_type()
                    .is_some_and(|element| element.kind == TypeKind::Pointer)
                {
                    return Ok(crate::compat::cpp_try!(ByteString::from_bytes(b"nullptr",)));
                }
                if source.element_type().is_some_and(|element| {
                    element.kind == TypeKind::Fundamental
                        && element.fundamental == FundamentalType::Bool
                }) {
                    return Ok(crate::compat::cpp_try!(ByteString::from_bytes(
                        if source.bound != 0 { b"true" } else { b"false" },
                    )));
                }
                let mut kind = IntegralKind::new(0, false, false, false);
                let text =
                    if IntegralKindOf(source.element_type().must(), &mut kind) && kind.is_signed {
                        crate::compat::cpp_try!(decimal::signed(source.bound as i64))
                    } else {
                        crate::compat::cpp_try!(decimal::unsigned(source.bound))
                    };
                Ok(text)
            }
            _ => {
                if let Some(entity) = source.entity.handle() {
                    self.entity_name(entity, qualified)
                } else {
                    Ok(ByteString::new())
                }
            }
        }
    }

    #[inline(never)]
    pub(super) fn members(
        &mut self,
        lowering: &UnitLowering<'_, '_, '_>,
        id: u32,
        entity: GraphRef<'_, ClassEntity>,
    ) -> Result<(), DebugFailure> {
        if entity.polymorphic.get() {
            let function = DebugType {
                kind: DebugKind::Subroutine,
                ..DebugType::default()
            };
            let mut pointee = crate::compat::cpp_try!(self.add(lowering, function));
            for _ in 0..2 {
                pointee = crate::compat::cpp_try!(self.add(
                    lowering,
                    DebugType {
                        kind: DebugKind::Pointer,
                        r#type: pointee,
                        bytes: 8,
                        ..DebugType::default()
                    }
                ));
            }
            let mut vptr = DebugType {
                kind: DebugKind::Member,
                parent: id,
                ..DebugType::default()
            };
            vptr.name = {
                let mut text = crate::compat::cpp_try!(self.entity_name(entity.upcast(), false));
                crate::compat::cpp_try!(text.insert_prefix(b"_vptr."));
                crate::compat::cpp_try!(self.intern(lowering, &text))
            };
            vptr.r#type = pointee;
            vptr.flags = DF_ARTIFICIAL.0;
            crate::compat::cpp_try!(self.add(lowering, vptr));
        }
        let mut members = entity.members.get();
        while let Some(member) = members {
            if !member.bit_field.get() || member.width.get() != 0 {
                let mut child = DebugType {
                    kind: DebugKind::Member,
                    parent: id,
                    ..DebugType::default()
                };
                let variable = member.variable.get().must();
                child.name = if let Some(name) = variable.name.borrow() {
                    crate::compat::cpp_try!(self.intern(
                        lowering,
                        &crate::compat::cpp_try!(ByteString::from_bytes(
                            name.spelling_cstr().to_bytes(),
                        ))
                    ))
                } else {
                    0
                };
                child.r#type =
                    crate::compat::cpp_try!(self.type_of(lowering, variable.r#type.get()));
                child.bit_offset = member.offset.get();
                if member.bit_field.get() {
                    child.flags |= DF_BIT_FIELD.0;
                    child.count = member.width.get();
                }
                crate::compat::cpp_try!(self.add(lowering, child));
            }
            members = member.next.get();
        }
        let mut bases = entity.bases.get();
        while let Some(base) = bases {
            if !base.dependent.get() && !base.is_virtual.get() {
                let child = DebugType {
                    kind: DebugKind::Inheritance,
                    parent: id,
                    r#type: crate::compat::cpp_try!(
                        self.type_of(lowering, base.entity().r#type.get())
                    ),
                    bit_offset: base.offset.get().wrapping_mul(8),
                    ..DebugType::default()
                };
                crate::compat::cpp_try!(self.add(lowering, child));
            }
            bases = base.next.get();
        }
        let mut bindings = entity.scope.get().and_then(|scope| scope.bindings.get());
        while let Some(binding) = bindings {
            if let Some(function) = binding.entity.get_as::<FunctionEntity>() {
                if function.is_virtual.get() && function.base.owner.ptr() == entity.scope.ptr() {
                    let mut child = DebugType {
                        kind: DebugKind::Method,
                        parent: id,
                        flags: DF_DECLARATION.0 | DF_VIRTUAL_METHOD.0,
                        ..DebugType::default()
                    };
                    child.name = {
                        let text = if function.destructor.get() {
                            let mut text =
                                crate::compat::cpp_try!(self.entity_name(entity.upcast(), false));
                            crate::compat::cpp_try!(text.insert_prefix(b"~"));
                            text
                        } else {
                            crate::compat::cpp_try!(ByteString::from_bytes(
                                function
                                    .base
                                    .name
                                    .borrow()
                                    .map_or(b"", |name| name.spelling_cstr().to_bytes()),
                            ))
                        };
                        crate::compat::cpp_try!(self.intern(lowering, &text))
                    };
                    child.r#type = crate::compat::cpp_try!(
                        self.type_of(lowering, function.base.r#type.get().must().element_type())
                    );
                    let method = crate::compat::cpp_try!(self.add(lowering, child));
                    for &parameter_type in function.base.r#type.get().must().param_list() {
                        let parameter = DebugType {
                            kind: DebugKind::Parameter,
                            parent: method,
                            r#type: crate::compat::cpp_try!(
                                self.type_of(lowering, Some(parameter_type))
                            ),
                            ..DebugType::default()
                        };
                        crate::compat::cpp_try!(self.add(lowering, parameter));
                    }
                }
                bindings = binding.next.get();
                continue;
            }
            if let Some(variable) = binding.entity.get_as::<VariableEntity>()
                && variable.is_static.get()
                && variable.constant.get() == ConstantState::Value
            {
                let mut child = DebugType {
                    kind: DebugKind::Constant,
                    parent: id,
                    ..DebugType::default()
                };
                child.name = if let Some(name) = variable.base.name.borrow() {
                    crate::compat::cpp_try!(self.intern(
                        lowering,
                        &crate::compat::cpp_try!(ByteString::from_bytes(
                            name.spelling_cstr().to_bytes(),
                        ))
                    ))
                } else {
                    0
                };
                child.r#type =
                    crate::compat::cpp_try!(self.type_of(lowering, variable.base.r#type.get()));
                child.constant = variable.value.get().bits;
                crate::compat::cpp_try!(self.add(lowering, child));
            }
            bindings = binding.next.get();
        }
        Ok(())
    }
}
