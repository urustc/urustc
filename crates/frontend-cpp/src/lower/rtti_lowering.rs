//! Translation of dev/src/lower/rtti_lowering.cpp: runtime declarations and RTTI objects.
#![forbid(unsafe_code)]

use super::abi_encoder_h::AbiTarget;
use super::abi_graph_h::AbiNode;
use super::abi_mangle_h::*;
use super::entity_records_h::ClassEntity;
use super::fundamental_type_cpp::FundamentalTypeName;
use super::fundamental_type_h::FundamentalType;
use super::ir_symbol_model_h::*;
use super::lowir_instruction_h::{Constant, Literal, SymbolId, kNoId};
use super::lowir_program_h::{DataItem, Global, Parameter, Signature, SymbolKind, SymbolMetadata};
use super::lowir_types_h::{
    DataItemKind, GlobalInit, Type as IrType, TypeKind as IrKind, ValueKind,
};
use super::member_pointer_representation_cpp::{AbiTableHeaderBytes, AbiWordType};
use super::pointer_map_h::PointerMap;
use super::program_lowering_h::*;
use super::semantic_graph_h::ScopeKind;
use super::semantic_types_h::{Type, TypeKind, kConst, kVolatile};
use super::symbol_lowering_cpp::SymbolFailure;
use super::vtable_lowering_cpp::{AddressItem, ScalarItem};
use crate::compat::{
    BadAlloc,
    byte_string::{ByteString, StringError},
    node::Must as _,
};
use std::ptr;

fn IsFundamentalRttiClass(entity: &ClassEntity) -> bool {
    const CLASS: &[u8] = b"__fundamental_type_info";
    let Some(name) = entity.base.name.borrow() else {
        return false;
    };
    if name.length() as usize != CLASS.len() || !entity.templ.is_null() {
        return false;
    }
    let scope = entity.base.owner.get().must();
    scope.kind == ScopeKind::Namespace
        && scope
            .parent
            .get()
            .is_some_and(|parent| parent.parent.is_null())
        && scope.entity.get().is_some_and(|namespace| {
            namespace
                .name
                .borrow()
                .is_some_and(|name| name.spelling_cstr().to_bytes() == b"__cxxabiv1")
        })
        && name.spelling_cstr().to_bytes() == CLASS
}

#[inline(never)]
pub(super) fn FundamentalSpelling(kind: FundamentalType) -> Result<ByteString, StringError> {
    if kind == FundamentalType::NullptrT {
        return ByteString::from_bytes(b"nullptr_t");
    }
    let mut spelling =
        crate::compat::cpp_try!(ByteString::from_bytes(FundamentalTypeName(kind).to_bytes()));
    for c in spelling.as_mut_bytes() {
        if *c == b' ' {
            *c = b'_';
        }
    }
    Ok(spelling)
}

pub(super) fn PointeeFlags(pointee: &Type) -> u32 {
    let mut flags = if pointee.is_nothrow_function() {
        0x40
    } else {
        0
    };
    if pointee.cv & kConst != 0 {
        flags |= 1;
    }
    if pointee.cv & kVolatile != 0 {
        flags |= 2;
    }
    let mut target = pointee.unqualified_type();
    while let Some(element) = target.pointee() {
        target = element.unqualified_type();
    }
    if target.kind == TypeKind::Class
        && target
            .unqualified_type()
            .class_entity()
            .is_some_and(|class| !class.complete.get())
    {
        flags |= 8;
    }
    flags
}

struct RuntimeSpec {
    spelling: &'static [u8],
    object: &'static [u8],
    role: SymbolRole,
    parameters: &'static [u8],
    result: u8,
    noreturn: bool,
}

const kRuntime: [RuntimeSpec; RuntimeFunction::Count as usize] = [
    RuntimeSpec {
        spelling: b"__external_runtime____cxa_bad_typeid",
        object: b"__cxa_bad_typeid",
        role: SR_BAD_TYPEID,
        parameters: b"",
        result: b'v',
        noreturn: true,
    },
    RuntimeSpec {
        spelling: b"__external_runtime____cxa_bad_cast",
        object: b"__cxa_bad_cast",
        role: SR_BAD_CAST,
        parameters: b"",
        result: b'v',
        noreturn: true,
    },
    RuntimeSpec {
        spelling: b"__external_runtime____dynamic_cast",
        object: b"__dynamic_cast",
        role: SR_DYNAMIC_CAST,
        parameters: b"pppl",
        result: b'p',
        noreturn: false,
    },
    RuntimeSpec {
        spelling: b"__external_runtime____cxa_allocate_exception",
        object: b"__cxa_allocate_exception",
        role: SR_EH_ALLOCATE_EXCEPTION,
        parameters: b"l",
        result: b'p',
        noreturn: false,
    },
    RuntimeSpec {
        spelling: b"__external_runtime____cxa_throw",
        object: b"__cxa_throw",
        role: SR_EH_THROW,
        parameters: b"ppp",
        result: b'v',
        noreturn: true,
    },
    RuntimeSpec {
        spelling: b"__external_runtime____cxa_rethrow",
        object: b"__cxa_rethrow",
        role: SR_EH_RETHROW,
        parameters: b"",
        result: b'v',
        noreturn: true,
    },
    RuntimeSpec {
        spelling: b"__external_runtime____cxa_begin_catch",
        object: b"__cxa_begin_catch",
        role: SR_EH_BEGIN_CATCH,
        parameters: b"p",
        result: b'p',
        noreturn: false,
    },
    RuntimeSpec {
        spelling: b"__external_runtime____cxa_end_catch",
        object: b"__cxa_end_catch",
        role: SR_EH_END_CATCH,
        parameters: b"",
        result: b'v',
        noreturn: false,
    },
    RuntimeSpec {
        spelling: b"__external_runtime____cxa_call_unexpected",
        object: b"__cxa_call_unexpected",
        role: SR_NONE,
        parameters: b"p",
        result: b'v',
        noreturn: true,
    },
    RuntimeSpec {
        spelling: b"__external_runtime____cxa_throw_bad_array_new_length",
        object: b"__cxa_throw_bad_array_new_length",
        role: SR_BAD_ARRAY_NEW_LENGTH,
        parameters: b"",
        result: b'v',
        noreturn: true,
    },
];

impl ProgramLowering<'_> {
    #[inline(never)]
    pub fn runtime_function(&self, which: RuntimeFunction) -> Result<SymbolId, SymbolFailure> {
        let index = which as usize;
        let existing = self.runtime_functions_.at(index);
        if existing != kNoId {
            return Ok(existing);
        }
        let spec = &kRuntime[index];
        let spelling = crate::compat::cpp_try!(ByteString::from_bytes(spec.spelling));
        let symbol = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()));
        drop(spelling);
        let mut signature = Signature {
            first_parameter: self.program_.parameters_len() as u32,
            parameter_count: 0,
            result: IrType::scalar(IrKind::Void),
            boundary: Default::default(),
        };
        let count = spec.parameters.len() as u32;
        for i in 0..count {
            let parameter = Parameter {
                name: crate::compat::cpp_try!(self.argument_name(i)),
                r#type: if spec.parameters[i as usize] == b'l' {
                    AbiWordType(self.program_.target())
                } else {
                    self.program_.pointer_type()
                },
                metadata: Default::default(),
            };
            crate::compat::cpp_try!(self.program_.push_parameter(parameter));
        }
        signature.parameter_count = count;
        signature.result = if spec.result == b'p' {
            self.program_.pointer_type()
        } else {
            IrType::scalar(IrKind::Void)
        };
        if spec.noreturn {
            signature.boundary.returns = CRM_NORETURN;
        }
        let id = crate::compat::cpp_try!(self.program_.add_signature(&signature));
        crate::compat::cpp_try!(self.program_.declare_function(
            symbol,
            SymbolKind::FunctionDeclaration,
            id,
        ));
        self.program_.set_symbol_role(symbol as usize, spec.role);
        self.program_.set_symbol_linkage(symbol as usize, LLM_C);
        self.program_
            .set_symbol_binding(symbol as usize, SBM_STRONG);
        let object = crate::compat::cpp_try!(self.intern_bytes(spec.object));
        self.program_.set_symbol_object(symbol as usize, object);
        self.runtime_functions_.set_at(index, symbol);
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .declarations
                .set(self.counters_.declarations.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.counters_.declarations.get();
                counter.pre_increment();
                self.counters_.declarations.set(counter);
            }
        }
        Ok(symbol)
    }

    fn define_rtti_data(
        &self,
        symbol: SymbolId,
        (vtable, name): (SymbolId, SymbolId),
        pointee: SymbolId,
        flags: u32,
        owner: SymbolId,
        metadata: SymbolMetadata,
    ) -> Result<(), BadAlloc> {
        let first = crate::compat::cpp_try!(self.data_item(&AddressItem(
            &self.program_,
            vtable,
            i64::from(AbiTableHeaderBytes(self.program_.target())),
        )));
        crate::compat::cpp_try!(self.data_item(&AddressItem(&self.program_, name, 0)));
        if pointee != kNoId {
            crate::compat::cpp_try!(self.data_item(&ScalarItem(IrKind::I32, u64::from(flags))));
            crate::compat::cpp_try!(self.data_item(&AddressItem(&self.program_, pointee, 0)));
        }
        if owner != kNoId {
            crate::compat::cpp_try!(self.data_item(&AddressItem(&self.program_, owner, 0)));
        }
        self.define_data(symbol, first, metadata)
    }

    fn define_fundamental_rtti(
        &self,
        ty: AbiNode,
        vtable: SymbolId,
        pointee: SymbolId,
        flags: u32,
        visibility: SymbolVisibility,
    ) -> Result<SymbolId, SymbolFailure> {
        let encoding = crate::compat::cpp_try!(self.type_object_node(ty, ABI_TARGET_TYPE));
        let symbol = {
            let spelling =
                crate::compat::cpp_try!(ByteString::concat(b"__rtti_type_", encoding.as_bytes()));
            let object = crate::compat::cpp_try!(ByteString::concat(
                abi_target_prefix(ABI_TARGET_TYPEINFO).to_bytes(),
                encoding.as_bytes(),
            ));
            crate::compat::cpp_try!(self.external_symbol(object.as_bytes(), spelling.as_bytes()))
        };
        let name = {
            let spelling = crate::compat::cpp_try!(ByteString::concat(
                b"__typeinfo_name_type_",
                encoding.as_bytes(),
            ));
            let object = crate::compat::cpp_try!(ByteString::concat(
                abi_target_prefix(ABI_TARGET_TYPEINFO_NAME).to_bytes(),
                encoding.as_bytes(),
            ));
            crate::compat::cpp_try!(self.external_symbol(object.as_bytes(), spelling.as_bytes()))
        };
        let mut metadata = SymbolMetadata::default();
        metadata.facts.binding = SBM_STRONG;
        metadata.facts.visibility = visibility;
        crate::compat::cpp_try!(self.define_type_name_data(name, encoding.as_bytes(), metadata));
        crate::compat::cpp_try!(self.define_rtti_data(
            symbol,
            (vtable, name),
            pointee,
            flags,
            kNoId,
            metadata
        ));
        Ok(symbol)
    }

    pub fn RuntimeTypeInformation(ty: &Type) -> bool {
        let base = if let Some(pointee) = ty.pointee() {
            pointee
        } else {
            ty
        };
        let pointer = !ptr::eq(base, ty);
        base.kind == TypeKind::Fundamental
            && base.cv & kVolatile == 0
            && (pointer || base.fundamental != FundamentalType::Void)
    }

    fn declare_runtime_rtti(&self, symbol: SymbolId) -> Result<(), BadAlloc> {
        if self.program_.symbol(symbol as usize).kind != SymbolKind::Unresolved {
            return Ok(());
        }
        let global = Global {
            typed: false,
            r#type: IrType::scalar(IrKind::Void),
            init: GlobalInit::None,
            constant: Constant {
                kind: ValueKind::None,
                float_kind: IrKind::Void,
                bits: Literal { low: 0, high: 0 },
            },
            address: 0,
            addend: 0,
            first_item: 0,
            item_count: 0,
        };
        crate::compat::cpp_try!(self.program_.declare_global(
            symbol,
            SymbolKind::GlobalDeclaration,
            &global,
        ));
        self.program_.set_symbol_role(symbol as usize, SR_RTTI_DATA);
        self.program_
            .set_symbol_binding(symbol as usize, SBM_STRONG);
        self.program_
            .set_symbol_object(symbol as usize, self.symbol_objects_.at(symbol as usize));
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .declarations
                .set(self.counters_.declarations.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.counters_.declarations.get();
                counter.pre_increment();
                self.counters_.declarations.set(counter);
            }
        }
        Ok(())
    }

    fn define_type_name_data(
        &self,
        symbol: SymbolId,
        name: &[u8],
        metadata: SymbolMetadata,
    ) -> Result<(), BadAlloc> {
        let first = self.program_.data_items_len() as u32;
        for &c in name {
            crate::compat::cpp_try!(self.data_item(&ScalarItem(IrKind::I8, u64::from(c))));
        }
        crate::compat::cpp_try!(self.data_item(&ScalarItem(IrKind::I8, 0)));
        self.define_data(symbol, first, metadata)
    }

    fn type_object_node(
        &self,
        ty: AbiNode,
        kind: AbiTargetKind,
    ) -> Result<ByteString, SymbolFailure> {
        let target = AbiTarget {
            kind,
            node: ty,
            ..Default::default()
        };
        let mut out = ByteString::new();
        crate::compat::cpp_try!(
            self.abi_graph_
                .encode_with(&self.encoder_, &target, &mut out)
        );
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .mangled_names
                .set(self.counters_.mangled_names.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.counters_.mangled_names.get();
                counter.pre_increment();
                self.counters_.mangled_names.set(counter);
            }
        }
        Ok(out)
    }

    #[inline(never)]
    pub fn rtti_vtable(&self, kind: TypeInfoKind) -> Result<SymbolId, SymbolFailure> {
        let index = kind as usize;
        let existing = self.rtti_vtables_.at(index);
        if existing != kNoId {
            return Ok(existing);
        }
        const NAMES: [&[u8]; 9] = [
            b"__class_type_info",
            b"__si_class_type_info",
            b"__vmi_class_type_info",
            b"__fundamental_type_info",
            b"__pointer_type_info",
            b"__pointer_to_member_type_info",
            b"__function_type_info",
            b"__array_type_info",
            b"__enum_type_info",
        ];
        const OBJECTS: [&[u8]; 9] = [
            b"_ZTVN10__cxxabiv117__class_type_infoE",
            b"_ZTVN10__cxxabiv120__si_class_type_infoE",
            b"_ZTVN10__cxxabiv121__vmi_class_type_infoE",
            b"_ZTVN10__cxxabiv123__fundamental_type_infoE",
            b"_ZTVN10__cxxabiv119__pointer_type_infoE",
            b"_ZTVN10__cxxabiv129__pointer_to_member_type_infoE",
            b"_ZTVN10__cxxabiv120__function_type_infoE",
            b"_ZTVN10__cxxabiv117__array_type_infoE",
            b"_ZTVN10__cxxabiv116__enum_type_infoE",
        ];
        const ROLES: [SymbolRole; 3] = [SR_RTTI_CLASS, SR_RTTI_SI, SR_RTTI_VMI];
        let mut spelling =
            crate::compat::cpp_try!(ByteString::from_bytes(b"__external_rtti_vtable__"));
        crate::compat::cpp_try!(spelling.append(NAMES[index]));
        let symbol = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()));
        drop(spelling);
        let global = Global {
            typed: false,
            r#type: IrType::scalar(IrKind::Void),
            init: GlobalInit::None,
            constant: Constant {
                kind: ValueKind::None,
                float_kind: IrKind::Void,
                bits: Literal { low: 0, high: 0 },
            },
            address: 0,
            addend: 0,
            first_item: 0,
            item_count: 0,
        };
        crate::compat::cpp_try!(self.program_.declare_global(
            symbol,
            SymbolKind::GlobalDeclaration,
            &global,
        ));
        self.program_.set_symbol_role(
            symbol as usize,
            if index < 3 {
                ROLES[index]
            } else if kind == TypeInfoKind::Pointer {
                SR_RTTI_POINTER
            } else {
                SR_RTTI_DATA
            },
        );
        self.program_
            .set_symbol_binding(symbol as usize, SBM_STRONG);
        let object = crate::compat::cpp_try!(self.intern_bytes(OBJECTS[index]));
        self.program_.set_symbol_object(symbol as usize, object);
        self.rtti_vtables_.set_at(index, symbol);
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .declarations
                .set(self.counters_.declarations.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.counters_.declarations.get();
                counter.pre_increment();
                self.counters_.declarations.set(counter);
            }
        }
        Ok(symbol)
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn type_information(&self, ty: &'u Type) -> Result<SymbolId, SymbolFailure> {
        let ty_view = ty.canonical_type().unqualified_type();
        let ty_key = ptr::from_ref(ty_view).cast();
        if ty_view.kind == TypeKind::Class {
            return self.class_information(ty_view.class_entity().must(), false);
        }
        if self.host_objects_.get() && ProgramLowering::RuntimeTypeInformation(ty_view) {
            return self.exception_type_information(ty_view);
        }
        let found = self.type_informations_.find(ty_key);
        if found != PointerMap::kMissing {
            return Ok(found);
        }
        if ty_view.kind == TypeKind::Fundamental && ty_view.fundamental == FundamentalType::Void {
            if self.void_information_.get() == kNoId {
                self.void_information_.set(crate::compat::cpp_try!(
                    self.external_symbol(b"_ZTIv", b"__external_rtti__void")
                ));
                crate::compat::cpp_try!(self.declare_runtime_rtti(self.void_information_.get()));
            }
            crate::compat::cpp_try!(
                self.type_informations_
                    .set(ty_key, self.void_information_.get())
            );
            return Ok(self.void_information_.get());
        }
        let fundamental = ty_view.kind == TypeKind::Fundamental;
        let label = if fundamental {
            crate::compat::cpp_try!(FundamentalSpelling(ty_view.fundamental))
        } else {
            let mut text = crate::compat::cpp_try!(self.type_object(ty_view, ABI_TARGET_TYPE));
            crate::compat::cpp_try!(text.insert_prefix(b"type_"));
            text
        };
        let object = crate::compat::cpp_try!(self.type_object(ty_view, ABI_TARGET_TYPEINFO));
        let internal =
            crate::compat::cpp_try!(self.type_locality(ty_view, false)) != Locality::External;
        let symbol = if internal || self.local_type_information(ty_view) {
            let spelling =
                crate::compat::cpp_try!(ByteString::concat(b"__rtti_", label.as_bytes()));
            let s = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()));
            drop(spelling);
            {
                let stored = crate::compat::cpp_try!(self.local_object(object.as_bytes(), false));
                self.symbol_objects_.set_at(s as usize, stored);
            }
            s
        } else {
            let spelling =
                crate::compat::cpp_try!(ByteString::concat(b"__rtti_", label.as_bytes()));
            crate::compat::cpp_try!(self.external_symbol(object.as_bytes(), spelling.as_bytes()))
        };
        crate::compat::cpp_try!(self.type_informations_.set(ty_key, symbol));
        if self.program_.symbol(symbol as usize).kind != SymbolKind::Unresolved {
            return Ok(symbol);
        }
        let mut kind = TypeInfoKind::Fundamental;
        let mut pointee = kNoId;
        let mut owner = kNoId;
        match ty_view.kind {
            TypeKind::Pointer | TypeKind::MemberPointer => {
                kind = if ty_view.kind == TypeKind::Pointer {
                    TypeInfoKind::Pointer
                } else {
                    TypeInfoKind::PointerToMember
                };
                // The pointer's flags record noexcept. The referred RTTI
                // is for the matching potentially-throwing function type.
                let mut referred = ty_view.element_type().must();
                if referred.is_nothrow_function() {
                    referred = crate::compat::cpp_try!(self.unit_graph().types.function(
                        referred.element_type().must(),
                        referred.param_list(),
                        referred.variadic,
                        referred.function_cv,
                        referred.r#ref,
                    ));
                }
                pointee = crate::compat::cpp_try!(self.type_information(referred));
                if ty_view.kind == TypeKind::MemberPointer {
                    owner =
                        crate::compat::cpp_try!(self.type_information(ty_view.owner_type().must()));
                }
            }
            TypeKind::Function => kind = TypeInfoKind::Function,
            TypeKind::Array => kind = TypeInfoKind::Array,
            TypeKind::Enum => kind = TypeInfoKind::Enum,
            _ => {}
        }
        if !self.host_objects_.get()
            && pointee != kNoId
            && self.program_.symbol(pointee as usize).kind == SymbolKind::GlobalDeclaration
            && ProgramLowering::RuntimeTypeInformation(
                ty_view
                    .element_type()
                    .must()
                    .canonical_type()
                    .unqualified_type(),
            )
        {
            pointee = crate::compat::cpp_try!(
                self.defined_type_information(
                    ty_view
                        .element_type()
                        .must()
                        .canonical_type()
                        .unqualified_type(),
                )
            );
        }
        let vtable = crate::compat::cpp_try!(self.rtti_vtable(kind));
        let name = if fundamental {
            let n = crate::compat::cpp_try!(ByteString::concat(b"_", label.as_bytes()));
            crate::compat::cpp_try!(self.type_name_object(ty_view, n.as_bytes(), internal))
        } else {
            let n = crate::compat::cpp_try!(ByteString::from_bytes(label.as_bytes()));
            crate::compat::cpp_try!(self.type_name_object(ty_view, n.as_bytes(), internal))
        };
        let mut flags = 0;
        if pointee != kNoId {
            let holder = if owner != kNoId {
                ty_view
                    .owner_type()
                    .must()
                    .unqualified_type()
                    .class_entity()
            } else {
                None
            };
            flags = PointeeFlags(ty_view.element_type().must())
                | if holder.is_some_and(|holder| !holder.complete.get()) {
                    0x10
                } else {
                    0
                };
        }
        let mut metadata = SymbolMetadata::default();
        metadata.facts.binding = if internal || self.local_type_information(ty_view) {
            SBM_INTERNAL
        } else {
            SBM_WEAK
        };
        crate::compat::cpp_try!(self.define_rtti_data(
            symbol,
            (vtable, name),
            pointee,
            flags,
            owner,
            metadata
        ));
        Ok(symbol)
    }

    #[inline(never)]
    pub(super) fn maybe_define_fundamental_rtti(
        &self,
        entity: &'u ClassEntity,
        vtable: SymbolId,
        visibility: SymbolVisibility,
    ) -> Result<(), SymbolFailure> {
        const TYPES: [AbiBuiltinTypeKind; 25] = [
            ABI_BUILTIN_TYPE_VOID,
            ABI_BUILTIN_TYPE_NULLPTR,
            ABI_BUILTIN_TYPE_BOOL,
            ABI_BUILTIN_TYPE_WCHAR,
            ABI_BUILTIN_TYPE_CHAR,
            ABI_BUILTIN_TYPE_UNSIGNED_CHAR,
            ABI_BUILTIN_TYPE_SIGNED_CHAR,
            ABI_BUILTIN_TYPE_SHORT,
            ABI_BUILTIN_TYPE_UNSIGNED_SHORT,
            ABI_BUILTIN_TYPE_INT,
            ABI_BUILTIN_TYPE_UNSIGNED_INT,
            ABI_BUILTIN_TYPE_LONG,
            ABI_BUILTIN_TYPE_UNSIGNED_LONG,
            ABI_BUILTIN_TYPE_LONG_LONG,
            ABI_BUILTIN_TYPE_UNSIGNED_LONG_LONG,
            ABI_BUILTIN_TYPE_INT128,
            ABI_BUILTIN_TYPE_UINT128,
            ABI_BUILTIN_TYPE_HALF,
            ABI_BUILTIN_TYPE_FLOAT,
            ABI_BUILTIN_TYPE_DOUBLE,
            ABI_BUILTIN_TYPE_LONG_DOUBLE,
            ABI_BUILTIN_TYPE_FLOAT128,
            ABI_BUILTIN_TYPE_CHAR8,
            ABI_BUILTIN_TYPE_CHAR16,
            ABI_BUILTIN_TYPE_CHAR32,
        ];
        if (!self.object_mode_.get() && !super::target_model_h::is_wasm(self.program_.target()))
            || !IsFundamentalRttiClass(entity)
        {
            return Ok(());
        }
        let pointer_vtable = crate::compat::cpp_try!(self.rtti_vtable(TypeInfoKind::Pointer));
        for fundamental in TYPES {
            let ty = crate::compat::cpp_try!(self.abi_graph_.builtin(fundamental));
            let constant = crate::compat::cpp_try!(
                self.abi_graph_
                    .qualified(ty, u32::from(ABI_QUALIFIER_CONST.0))
            );
            let pointee = crate::compat::cpp_try!(
                self.define_fundamental_rtti(ty, vtable, kNoId, 0, visibility)
            );
            let pointer = crate::compat::cpp_try!(self.abi_graph_.pointer(ty));
            crate::compat::cpp_try!(self.define_fundamental_rtti(
                pointer,
                pointer_vtable,
                pointee,
                0,
                visibility,
            ));
            let pointer = crate::compat::cpp_try!(self.abi_graph_.pointer(constant));
            crate::compat::cpp_try!(self.define_fundamental_rtti(
                pointer,
                pointer_vtable,
                pointee,
                1,
                visibility,
            ));
        }
        Ok(())
    }

    #[inline(never)]
    pub fn exception_type_information(&self, ty: &'u Type) -> Result<SymbolId, SymbolFailure> {
        let ty = ty.canonical_type().unqualified_type();
        let base = if let Some(pointee) = ty.pointee() {
            pointee
        } else {
            ty
        };
        let pointer = !ptr::eq(base, ty);
        if !ProgramLowering::RuntimeTypeInformation(ty) {
            return self.type_information(ty);
        }
        let ty_key = ptr::from_ref(ty).cast();
        let found = self.exception_informations_.find(ty_key);
        if found != PointerMap::kMissing {
            return Ok(found);
        }
        let mut spelling = crate::compat::cpp_try!(ByteString::from_bytes(b"__external_rtti__"));
        if pointer {
            crate::compat::cpp_try!(spelling.append(if base.cv & kConst != 0 {
                b"pointer_to_const_"
            } else {
                b"pointer_to_"
            }));
        }
        let fundamental = crate::compat::cpp_try!(FundamentalSpelling(base.fundamental));
        crate::compat::cpp_try!(spelling.append(fundamental.as_bytes()));
        drop(fundamental);
        let object = crate::compat::cpp_try!(self.type_object(ty, ABI_TARGET_TYPEINFO));
        let symbol =
            crate::compat::cpp_try!(self.external_symbol(object.as_bytes(), spelling.as_bytes()));
        drop(object);
        crate::compat::cpp_try!(self.declare_runtime_rtti(symbol));
        crate::compat::cpp_try!(self.exception_informations_.set(ty_key, symbol));
        Ok(symbol)
    }

    #[inline(never)]
    pub fn thrown_type(&self, ty: &'u Type) -> Result<(), SymbolFailure> {
        if self.object_mode_.get() {
            return Ok(());
        }
        let ty = ty.canonical_type().unqualified_type();
        let ty_key = ptr::from_ref(ty).cast();
        if self.thrown_types_.find(ty_key) != PointerMap::kMissing {
            return Ok(());
        }
        crate::compat::cpp_try!(self.thrown_types_.set(ty_key, 1));
        let information = crate::compat::cpp_try!(self.defined_type_information(ty));
        let name = self.program_.symbol(information as usize).name;
        let mut stem = crate::compat::cpp_try!(
            self.program_
                .spelling_bytes_with(name, ByteString::from_bytes)
        );
        if stem.as_bytes().starts_with(b"__rtti_") {
            let length = stem.len();
            stem.as_mut_bytes().copy_within(7.., 0);
            stem.erase_suffix(length - 7);
        }
        let spelling = crate::compat::cpp_try!(ByteString::concat(b"__ehobj_", stem.as_bytes()));
        let symbol = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()));
        drop(spelling);
        let mut zero = DataItem {
            kind: DataItemKind::Scalar,
            r#type: IrType::scalar(IrKind::Void),
            constant: Constant {
                kind: ValueKind::None,
                float_kind: IrKind::Void,
                bits: Literal { low: 0, high: 0 },
            },
            address: 0,
            amount: 0,
        };
        zero.kind = DataItemKind::Zero;
        zero.amount = crate::compat::cpp_try!(self.size_of(ty, 0)) as i64;
        let first = crate::compat::cpp_try!(self.data_item(&zero));
        let mut metadata = SymbolMetadata::default();
        metadata.facts.binding = SBM_INTERNAL;
        crate::compat::cpp_try!(self.define_data(symbol, first, metadata));
        self.program_
            .set_symbol_storage(symbol as usize, GSM_DEFAULT);
        Ok(())
    }

    pub fn caught_type(&self, ty: &'u Type) -> Result<(), SymbolFailure> {
        if !self.object_mode_.get() {
            crate::compat::cpp_try!(
                self.defined_type_information(ty.canonical_type().unqualified_type())
            );
        }
        Ok(())
    }

    pub fn defined_type_information(&self, ty: &'u Type) -> Result<SymbolId, SymbolFailure> {
        if !ProgramLowering::RuntimeTypeInformation(ty) {
            return self.type_information(ty);
        }
        let ty_key = ptr::from_ref(ty).cast();
        let found = self.defined_informations_.find(ty_key);
        if found != PointerMap::kMissing {
            return Ok(found);
        }
        let found = self.type_informations_.find(ty_key);
        if found != PointerMap::kMissing
            && self.program_.symbol(found as usize).kind == SymbolKind::GlobalDefinition
        {
            return Ok(found);
        }
        let pointer = ty.kind == TypeKind::Pointer;
        let pointee = if pointer {
            crate::compat::cpp_try!(self.defined_type_information(
                ty.element_type().must().canonical_type().unqualified_type(),
            ))
        } else {
            kNoId
        };
        let label = if pointer {
            let mut text = crate::compat::cpp_try!(self.type_object(ty, ABI_TARGET_TYPE));
            crate::compat::cpp_try!(text.insert_prefix(b"type_"));
            text
        } else {
            crate::compat::cpp_try!(FundamentalSpelling(ty.fundamental))
        };
        let spelling = crate::compat::cpp_try!(ByteString::concat(b"__rtti_", label.as_bytes()));
        let symbol = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()));
        drop(spelling);
        crate::compat::cpp_try!(self.defined_informations_.set(ty_key, symbol));
        let vtable = crate::compat::cpp_try!(self.rtti_vtable(if pointer {
            TypeInfoKind::Pointer
        } else {
            TypeInfoKind::Fundamental
        }));
        let name = if pointer {
            let n = crate::compat::cpp_try!(ByteString::from_bytes(label.as_bytes()));
            crate::compat::cpp_try!(self.type_name_object(ty, n.as_bytes(), false))
        } else {
            let n = crate::compat::cpp_try!(ByteString::concat(b"_", label.as_bytes()));
            crate::compat::cpp_try!(self.type_name_object(ty, n.as_bytes(), false))
        };
        let mut metadata = SymbolMetadata::default();
        metadata.facts.binding = SBM_INTERNAL;
        let flags = if pointer {
            PointeeFlags(ty.pointee().must())
        } else {
            0
        };
        crate::compat::cpp_try!(self.define_rtti_data(
            symbol,
            (vtable, name),
            pointee,
            flags,
            kNoId,
            metadata
        ));
        Ok(symbol)
    }

    pub fn class_information(
        &self,
        entity: &'u ClassEntity,
        table: bool,
    ) -> Result<SymbolId, SymbolFailure> {
        if table && !self.host_objects_.get() {
            crate::compat::cpp_try!(self.class_table(Some(entity)));
        }
        self.typeinfo_symbol(entity, false)
    }

    pub fn class_table(&self, entity: Option<&'u ClassEntity>) -> Result<(), SymbolFailure> {
        if let Some(entity) = entity
            && entity.dynamic.get()
            && entity.complete.get()
            && ProgramLowering::emits_vtable(entity)
        {
            crate::compat::cpp_try!(self.vtable_symbol(entity));
        }
        Ok(())
    }

    pub fn type_name_object(
        &self,
        ty: &'u Type,
        label: &[u8],
        internal: bool,
    ) -> Result<SymbolId, SymbolFailure> {
        let object = crate::compat::cpp_try!(self.type_object(ty, ABI_TARGET_TYPEINFO_NAME));
        let spelling = crate::compat::cpp_try!(ByteString::concat(b"__typeinfo_name_", label));
        let symbol = if internal {
            let s = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()));
            drop(spelling);
            {
                let stored = crate::compat::cpp_try!(self.local_object(object.as_bytes(), false));
                self.symbol_objects_.set_at(s as usize, stored);
            }
            s
        } else {
            let s = crate::compat::cpp_try!(
                self.external_symbol(object.as_bytes(), spelling.as_bytes())
            );
            drop(spelling);
            s
        };
        if self.program_.symbol(symbol as usize).kind != SymbolKind::Unresolved {
            return Ok(symbol);
        }
        // The pinned overload evaluates its right string operand first.
        let mut name = crate::compat::cpp_try!(self.type_object(ty, ABI_TARGET_TYPE));
        let prefix = if self.object_mode_.get()
            && internal
            && crate::compat::cpp_try!(self.private_type_name(ty))
        {
            b"*" as &[u8]
        } else {
            b""
        };
        crate::compat::cpp_try!(name.insert_prefix(prefix));
        let mut metadata = SymbolMetadata::default();
        metadata.facts.binding = if internal { SBM_INTERNAL } else { SBM_WEAK };
        crate::compat::cpp_try!(self.define_type_name_data(symbol, name.as_bytes(), metadata));
        Ok(symbol)
    }

    pub fn type_object(
        &self,
        ty: &'u Type,
        kind: AbiTargetKind,
    ) -> Result<ByteString, SymbolFailure> {
        let node = crate::compat::cpp_try!(self.abi_type(ty));
        self.type_object_node(node, kind)
    }
}
