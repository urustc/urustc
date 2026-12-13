//! Translation of dev/src/lower/debug_info.cpp.
#![forbid(unsafe_code)]
use super::debug_info_h::{DebugFailure, DebugInfo};
use super::entity_records_h::{ClassEntity, EnumeratorEntity, FactState, VariableEntity};
use super::function_records_h::FunctionEntity;
use super::fundamental_type_h::{
    FundamentalType, FundamentalTypeName, FundamentalTypeSize, IsFloatingFundamental,
};
use super::integral_arithmetic_h::{IntegralKind, IntegralKindOf};
use super::lowir_debug_info_h::*;
use super::lowir_instruction_h::{SlotId, SymbolId, kNoId};
use super::pointer_map_h::PointerMap;
use super::program_lowering_h::UnitLowering;
use super::semantic_graph_h::{Scope, ScopeKind};
use super::semantic_types_h::{Type, TypeKind, kConst, kVolatile};
use super::target_model_h::bit_int_bytes;
use super::token_kind_h::TokenKind;
use crate::compat::{BadAlloc, byte_string::ByteString, node::Must as _, vector};

impl DebugInfo {
    #[inline(never)]
    pub(super) fn new() -> Self {
        Self {
            aliases_: PointerMap::new(),
            scopes_: PointerMap::new(),
            types_: PointerMap::new(),
        }
    }

    #[inline(never)]
    pub(super) fn function(
        &mut self,
        lowering: &UnitLowering<'_, '_, '_>,
        function: Option<&FunctionEntity>,
    ) -> Result<(), DebugFailure> {
        if let Some(owner) = function.and_then(|function| function.base.owner.get())
            && owner.kind == ScopeKind::Class
        {
            crate::compat::cpp_try!(self.type_of(lowering, owner.entity.get().must().r#type.get()));
        }
        Ok(())
    }

    pub(super) fn intern(
        &mut self,
        lowering: &UnitLowering<'_, '_, '_>,
        text: &ByteString,
    ) -> Result<u32, BadAlloc> {
        if text.as_bytes().is_empty() {
            return Ok(0);
        }
        lowering.intern_bytes(text.as_bytes())
    }
    pub(super) fn add(
        &mut self,
        lowering: &UnitLowering<'_, '_, '_>,
        record: DebugType,
    ) -> Result<u32, BadAlloc> {
        lowering.program_.with_debug_mut(|info| {
            let id = info.types.len() as u32;
            crate::compat::cpp_try!(vector::push(&mut info.types, record));
            Ok(id)
        })
    }

    #[inline(never)]
    pub(super) fn scope(
        &mut self,
        lowering: &UnitLowering<'_, '_, '_>,
        owner: Option<&Scope>,
    ) -> Result<u32, DebugFailure> {
        let Some(scope) = owner else {
            return Ok(0);
        };
        if scope.kind == ScopeKind::Class
            && let Some(entity) = scope.entity.get()
        {
            return self.type_of(lowering, entity.r#type.get());
        }
        if scope.kind != ScopeKind::Namespace {
            return self.scope(lowering, scope.parent.get());
        }
        let Some(name) = scope.entity.get().and_then(|entity| entity.name.borrow()) else {
            return self.scope(lowering, scope.parent.get());
        };
        let identity = std::ptr::from_ref(scope).cast();
        let found = self.scopes_.find(identity);
        if found != PointerMap::kMissing {
            return Ok(found);
        }
        let defaults = DebugType::default();
        let record = DebugType {
            kind: DebugKind::Namespace,
            name: crate::compat::cpp_try!(self.intern(
                lowering,
                &crate::compat::cpp_try!(ByteString::from_bytes(name.spelling_cstr().to_bytes(),)),
            )),
            parent: crate::compat::cpp_try!(self.scope(lowering, scope.parent.get())),
            ..defaults
        };
        let id = crate::compat::cpp_try!(self.add(lowering, record));
        crate::compat::cpp_try!(self.scopes_.set(identity, id));
        Ok(id)
    }
    #[inline(never)]
    pub(super) fn local(
        &mut self,
        lowering: &UnitLowering<'_, '_, '_>,
        function: SymbolId,
        slot: SlotId,
        variable: &VariableEntity,
        location: u32,
        lexical_scope: u32,
    ) -> Result<(), DebugFailure> {
        if slot == kNoId || variable.base.name.borrow().is_none() {
            return Ok(());
        }
        let id = crate::compat::cpp_try!(self.type_of(lowering, variable.base.r#type.get()));
        crate::compat::cpp_try!(lowering.program_.with_debug_mut(|info| {
            if function as usize >= info.functions.len() {
                crate::compat::cpp_try!(vector::resize_default(
                    &mut info.functions,
                    function.wrapping_add(1) as usize,
                ));
            }
            Ok::<_, BadAlloc>(())
        }));
        let name = variable.base.name.borrow().must();
        let name_text =
            crate::compat::cpp_try!(ByteString::from_bytes(name.spelling_cstr().to_bytes()));
        let name = crate::compat::cpp_try!(self.intern(lowering, &name_text));
        let declaration = crate::compat::cpp_try!(lowering.debug_location(location));
        crate::compat::cpp_try!(lowering.program_.with_debug_mut(|info| {
            vector::push(
                &mut info.functions[function as usize].locals,
                DebugLocal {
                    slot,
                    r#type: id,
                    name,
                    declaration,
                    scope: lexical_scope,
                },
            )
        }));
        Ok(())
    }

    #[inline(never)]
    pub(super) fn type_of(
        &mut self,
        lowering: &UnitLowering<'_, '_, '_>,
        source: Option<&Type>,
    ) -> Result<u32, DebugFailure> {
        let Some(source) = source else {
            return Ok(0);
        };
        let found = self.types_.find(std::ptr::from_ref(source).cast());
        if found != PointerMap::kMissing {
            if source.kind == TypeKind::Class
                && source.cv == 0
                && lowering
                    .program_
                    .with_debug(|info| info.types[found as usize].flags & DF_DECLARATION.0 != 0)
            {
                let entity = source
                    .entity
                    .handle()
                    .and_then(|entity| entity.downcast::<ClassEntity>())
                    .must();
                if entity.layout.get() == FactState::Done {
                    lowering.program_.with_debug_mut(|info| {
                        info.types[found as usize].flags &= !DF_DECLARATION.0;
                        info.types[found as usize].bytes = entity.size.get();
                        if entity.polymorphic.get() {
                            info.types[found as usize].flags |= DF_POLYMORPHIC.0;
                        }
                    });
                    crate::compat::cpp_try!(self.members(lowering, found, entity));
                }
            }
            return Ok(found);
        }
        let id = crate::compat::cpp_try!(self.add(lowering, DebugType::default()));
        crate::compat::cpp_try!(self.types_.set(std::ptr::from_ref(source).cast(), id));
        let mut record = DebugType::default();
        if source.cv != 0 {
            record.r#type =
                crate::compat::cpp_try!(self.type_of(lowering, Some(source.unqualified_type())));
            record.kind = if source.cv & kConst != 0 {
                DebugKind::Const
            } else if source.cv & kVolatile != 0 {
                DebugKind::Volatile
            } else {
                DebugKind::Alias
            };
            if record.kind == DebugKind::Alias {
                let mut text =
                    crate::compat::cpp_try!(self.name(Some(source.unqualified_type()), false));
                crate::compat::cpp_try!(text.insert_prefix(b"_Atomic("));
                crate::compat::cpp_try!(text.append(b")"));
                record.name = crate::compat::cpp_try!(self.intern(lowering, &text));
            }
            if source.cv & (kConst | kVolatile) == (kConst | kVolatile) {
                let qualified = DebugType {
                    kind: DebugKind::Volatile,
                    r#type: record.r#type,
                    ..DebugType::default()
                };
                record.r#type = crate::compat::cpp_try!(self.add(lowering, qualified));
            }
        } else {
            match source.kind {
                TypeKind::BitInt => {
                    record.kind = DebugKind::Base;
                    record.name = {
                        let text = crate::compat::cpp_try!(self.name(Some(source), false));
                        crate::compat::cpp_try!(self.intern(lowering, &text))
                    };
                    record.bytes = u64::from(bit_int_bytes(source.bound as u32));
                    record.encoding = if source.fundamental == FundamentalType::Int {
                        DebugEncoding::Signed
                    } else {
                        DebugEncoding::Unsigned
                    };
                }
                TypeKind::Fundamental => {
                    let fundamental = source.fundamental;
                    record.kind = DebugKind::Base;
                    record.name = crate::compat::cpp_try!(self.intern(
                        lowering,
                        &crate::compat::cpp_try!(ByteString::from_bytes(
                            FundamentalTypeName(fundamental).to_bytes(),
                        )),
                    ));
                    record.bytes = FundamentalTypeSize(fundamental) as u64;
                    record.encoding = if IsFloatingFundamental(fundamental) {
                        DebugEncoding::Floating
                    } else if fundamental == FundamentalType::Bool {
                        DebugEncoding::Boolean
                    } else if fundamental == FundamentalType::NullptrT {
                        DebugEncoding::Address
                    } else {
                        let mut kind = IntegralKind::new(0, false, false, false);
                        if IntegralKindOf(source, &mut kind) && kind.is_signed {
                            DebugEncoding::Signed
                        } else {
                            DebugEncoding::Unsigned
                        }
                    };
                    if (fundamental == FundamentalType::Char
                        && !source.layout_flags.plain_char_unsigned())
                        || fundamental == FundamentalType::SignedChar
                    {
                        record.encoding = DebugEncoding::SignedChar;
                    }
                    if fundamental == FundamentalType::UnsignedChar
                        || source.layout_flags.plain_char_unsigned()
                    {
                        record.encoding = DebugEncoding::UnsignedChar;
                    }
                    if fundamental == FundamentalType::Void {
                        record.kind = DebugKind::Unspecified;
                    }
                }
                TypeKind::Pointer | TypeKind::LValueReference | TypeKind::RValueReference => {
                    record.kind = if source.kind == TypeKind::Pointer {
                        DebugKind::Pointer
                    } else if source.kind == TypeKind::LValueReference {
                        DebugKind::Reference
                    } else {
                        DebugKind::RvalueReference
                    };
                    record.bytes = 8;
                    record.r#type =
                        crate::compat::cpp_try!(self.type_of(lowering, source.element_type()));
                }
                TypeKind::Array => {
                    record.kind = DebugKind::Array;
                    record.r#type =
                        crate::compat::cpp_try!(self.type_of(lowering, source.element_type()));
                    record.count = source.bound;
                }
                TypeKind::Class => {
                    let entity = source
                        .entity
                        .handle()
                        .and_then(|entity| entity.downcast::<ClassEntity>())
                        .must();
                    record.kind = if entity.key.get() == TokenKind::KW_UNION {
                        DebugKind::Union
                    } else {
                        DebugKind::Structure
                    };
                    record.name = {
                        let text =
                            crate::compat::cpp_try!(self.entity_name(entity.upcast(), false));
                        crate::compat::cpp_try!(self.intern(lowering, &text))
                    };
                    record.parent =
                        crate::compat::cpp_try!(self.scope(lowering, entity.base.owner.get()));
                    if entity.layout.get() == FactState::Done {
                        record.bytes = entity.size.get();
                        if entity.polymorphic.get() {
                            record.flags |= DF_POLYMORPHIC.0;
                        }
                        crate::compat::cpp_try!(self.members(lowering, id, entity));
                    } else {
                        record.flags |= DF_DECLARATION.0;
                    }
                }
                TypeKind::Enum => {
                    let entity = source.enum_entity().must();
                    record.kind = DebugKind::Enumeration;
                    if entity.scoped.get() {
                        record.flags |= DF_SCOPED_ENUM.0;
                    }
                    record.name = {
                        let text = crate::compat::cpp_try!(
                            self.entity_name(source.entity.handle().must(), false)
                        );
                        crate::compat::cpp_try!(self.intern(lowering, &text))
                    };
                    record.parent =
                        crate::compat::cpp_try!(self.scope(lowering, entity.base.owner.get()));
                    record.r#type =
                        crate::compat::cpp_try!(self.type_of(lowering, entity.underlying.get()));
                    record.bytes = entity.underlying.get().map_or(0, |underlying| {
                        FundamentalTypeSize(underlying.fundamental) as u64
                    });
                    let mut binding = entity.scope.get().and_then(|scope| scope.bindings.get());
                    while let Some(current) = binding {
                        if let Some(value) = current.entity.get_as::<EnumeratorEntity>()
                            && std::ptr::eq(value.enumeration.ptr().cast_const(), entity)
                        {
                            let mut child = DebugType {
                                kind: DebugKind::Enumerator,
                                parent: id,
                                ..DebugType::default()
                            };
                            child.name = if let Some(name) = value.base.name.borrow() {
                                crate::compat::cpp_try!(self.intern(
                                    lowering,
                                    &crate::compat::cpp_try!(ByteString::from_bytes(
                                        name.spelling_cstr().to_bytes()
                                    ))
                                ))
                            } else {
                                0
                            };
                            child.constant = value.value.get().bits;
                            crate::compat::cpp_try!(self.add(lowering, child));
                        }
                        binding = current.next.get();
                    }
                }
                TypeKind::Function => {
                    record.kind = DebugKind::Subroutine;
                    record.r#type =
                        crate::compat::cpp_try!(self.type_of(lowering, source.element_type()));
                    for &parameter in source.param_list() {
                        let child = DebugType {
                            kind: DebugKind::Parameter,
                            parent: id,
                            r#type: crate::compat::cpp_try!(
                                self.type_of(lowering, Some(parameter))
                            ),
                            ..DebugType::default()
                        };
                        crate::compat::cpp_try!(self.add(lowering, child));
                    }
                }
                _ => {
                    let text = crate::compat::cpp_try!(self.name(Some(source), false));
                    record.name = crate::compat::cpp_try!(self.intern(lowering, &text));
                }
            }
        }
        lowering
            .program_
            .with_debug_mut(|info| info.types[id as usize] = record);
        Ok(id)
    }
}
