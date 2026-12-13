//! Source-order translation of dev/src/lower/local_static_lowering.cpp.
#![forbid(unsafe_code)]

use super::abi_graph_h::AbiNode;
use super::ast_declarations_h::InitDeclarator;
use super::ast_expressions_h::Expr;
use super::ast_types_h::{Initializer, InitializerKind};
use super::entity_records_h::{ClassEntity, VariableEntity};
use super::expression_facts_h::ValueCategory;
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{
    Cleanup, FunctionLowering, FunctionLoweringScope, Local, Place, RValue, StaticInitialization,
    StaticTemporaries,
};
use super::function_records_h::FunctionEntity;
use super::fundamental_type_h::FundamentalType;
use super::identifier_table_h::Identifier;
use super::ir_symbol_model_h::{CUM_NO, GSM_THREAD_LOCAL, LLM_C, SBM_INTERNAL, SBM_STRONG};
use super::lowir_instruction_h::{Constant, Literal, Value, kNoId};
use super::lowir_program_h::{Global, Parameter, Signature, SymbolKind};
use super::lowir_types_h::{GlobalInit, Type, TypeKind, ValueKind};
use super::program_lowering_h::{
    EntryVariant, Finalizer, GuardCall, ProgramLowering, UnitLowering,
};
use super::semantic_graph_h::ScopeKind;
use super::semantic_types_h::Type as SemanticType;
use super::symbol_lowering_cpp::SymbolFailure;
use super::target_model_h::cxx_abi;
use crate::compat::derived::GraphRef;
use crate::compat::node::{Must as _, Node, RefNode};
use crate::compat::{byte_string::ByteString, decimal, vector};
use std::ptr;

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub fn local_static_name(
        &self,
        variable: &'u VariableEntity,
    ) -> Result<AbiNode, SymbolFailure> {
        let scope = crate::compat::cpp_try!(self.abi_scope(variable.base.owner.get()));
        let ordinal = self
            .unit_graph()
            .local_discriminator(ptr::from_ref(&variable.base));
        let discriminator =
            crate::compat::cpp_try!(self.local_discriminator(&variable.base, ordinal));
        let source = crate::compat::cpp_try!(self.variable_source_name(variable));
        let name = crate::compat::cpp_try!(self.tagged_name(
            scope,
            source,
            ptr::from_ref(variable).cast(),
            discriminator,
            false,
        ));
        self.with_implicit_tags(name, variable.base.r#type.get().must())
    }
}

impl ProgramLowering<'_> {
    #[inline(never)]
    pub fn atexit_function(&self) -> Result<u32, SymbolFailure> {
        if self.atexit_.get() != kNoId {
            return Ok(self.atexit_.get());
        }
        let spelling = crate::compat::cpp_try!(ByteString::from_bytes(b"__cppgm_runtime_atexit"));
        self.atexit_.set(crate::compat::cpp_try!(
            self.new_symbol(spelling.as_bytes())
        ));
        drop(spelling);
        let mut signature = Signature {
            first_parameter: self.program_.parameters_len() as u32,
            parameter_count: 0,
            result: Type::scalar(TypeKind::Void),
            boundary: Default::default(),
        };
        let name = crate::compat::cpp_try!(self.intern_bytes(&b"arg0"[..4]));
        let function = Parameter {
            name,
            r#type: self.program_.pointer_type(),
            metadata: Default::default(),
        };
        crate::compat::cpp_try!(self.program_.push_parameter(function,));
        signature.parameter_count = 1;
        signature.result = Type::scalar(TypeKind::I32);
        signature.boundary.unwind = CUM_NO;
        let signature = crate::compat::cpp_try!(self.program_.add_signature(&signature));
        crate::compat::cpp_try!(self.program_.declare_function(
            self.atexit_.get(),
            SymbolKind::FunctionDeclaration,
            signature,
        ));
        self.program_
            .set_symbol_linkage(self.atexit_.get() as usize, LLM_C);
        self.program_
            .set_symbol_binding(self.atexit_.get() as usize, SBM_STRONG);
        let object = crate::compat::cpp_try!(self.intern_bytes(&b"atexit"[..6]));
        self.program_
            .set_symbol_object(self.atexit_.get() as usize, object);
        Ok(self.atexit_.get())
    }
    pub fn guard_function(&self, call: GuardCall) -> Result<u32, SymbolFailure> {
        let index = call as usize;
        if self.guard_functions_.get()[index] != kNoId {
            return Ok(self.guard_functions_.get()[index]);
        }
        let names: [&[u8]; 3] = [
            b"__cxa_guard_acquire",
            b"__cxa_guard_release",
            b"__cxa_guard_abort",
        ];
        let name = names[index];
        let mut spelling = crate::compat::cpp_try!(ByteString::from_bytes(b"__cppgm_runtime_"));
        crate::compat::cpp_try!(spelling.append(&name[2..]));
        {
            let stored = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()));
            self.guard_functions_.set_at(index, stored);
        }
        drop(spelling);
        let mut signature = Signature {
            first_parameter: self.program_.parameters_len() as u32,
            parameter_count: 0,
            result: Type::scalar(TypeKind::Void),
            boundary: Default::default(),
        };
        let name_id = crate::compat::cpp_try!(self.argument_name(0));
        let guard = Parameter {
            name: name_id,
            r#type: self.program_.pointer_type(),
            metadata: Default::default(),
        };
        crate::compat::cpp_try!(self.program_.push_parameter(guard,));
        signature.parameter_count = 1;
        signature.result = Type::scalar(if call == GuardCall::Acquire {
            TypeKind::I32
        } else {
            TypeKind::Void
        });
        let signature = crate::compat::cpp_try!(self.program_.add_signature(&signature));
        let symbol = self.guard_functions_.get()[index];
        crate::compat::cpp_try!(self.program_.declare_function(
            symbol,
            SymbolKind::FunctionDeclaration,
            signature,
        ));
        self.program_.set_symbol_linkage(symbol as usize, LLM_C);
        self.program_
            .set_symbol_binding(symbol as usize, SBM_STRONG);
        let object = crate::compat::cpp_try!(self.intern_bytes(name));
        self.program_.set_symbol_object(symbol as usize, object);
        Ok(symbol)
    }
    pub fn thread_atexit_function(&self) -> Result<u32, SymbolFailure> {
        if self.thread_atexit_.get() != kNoId {
            return Ok(self.thread_atexit_.get());
        }
        let spelling =
            crate::compat::cpp_try!(ByteString::from_bytes(b"__cppgm_runtime_cxa_thread_atexit",));
        self.thread_atexit_.set(crate::compat::cpp_try!(
            self.new_symbol(spelling.as_bytes())
        ));
        drop(spelling);
        let darwin = self.darwin_host_objects();
        let arity = if darwin { 2 } else { 3 };
        let mut signature = Signature {
            first_parameter: self.program_.parameters_len() as u32,
            parameter_count: 0,
            result: Type::scalar(TypeKind::Void),
            boundary: Default::default(),
        };
        for i in 0..arity {
            let name = crate::compat::cpp_try!(self.argument_name(i));
            crate::compat::cpp_try!(self.program_.push_parameter(Parameter {
                name,
                r#type: self.program_.pointer_type(),
                metadata: Default::default(),
            },));
        }
        signature.parameter_count = arity;
        signature.result = Type::scalar(if darwin {
            TypeKind::Void
        } else {
            TypeKind::I32
        });
        let signature = crate::compat::cpp_try!(self.program_.add_signature(&signature));
        crate::compat::cpp_try!(self.program_.declare_function(
            self.thread_atexit_.get(),
            SymbolKind::FunctionDeclaration,
            signature,
        ));
        self.program_
            .set_symbol_linkage(self.thread_atexit_.get() as usize, LLM_C);
        self.program_
            .set_symbol_binding(self.thread_atexit_.get() as usize, SBM_STRONG);
        let object = if darwin {
            crate::compat::cpp_try!(self.intern_bytes(&b"_tlv_atexit"[..11]))
        } else {
            crate::compat::cpp_try!(self.intern_bytes(&b"__cxa_thread_atexit"[..19]))
        };
        self.program_
            .set_symbol_object(self.thread_atexit_.get() as usize, object);
        Ok(self.thread_atexit_.get())
    }
    #[inline(never)]
    pub fn dso_handle(&self) -> Result<u32, SymbolFailure> {
        if self.dso_handle_.get() != kNoId {
            return Ok(self.dso_handle_.get());
        }
        let spelling =
            crate::compat::cpp_try!(ByteString::from_bytes(b"__cppgm_runtime_dso_handle",));
        self.dso_handle_.set(crate::compat::cpp_try!(
            self.new_symbol(spelling.as_bytes())
        ));
        drop(spelling);
        // The C++ Global() has no type, initializer, symbol or items yet.
        let global = Global {
            typed: false,
            r#type: Type::scalar(TypeKind::Void),
            init: GlobalInit::None,
            constant: Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            },
            address: 0,
            addend: 0,
            first_item: 0,
            item_count: 0,
        };
        crate::compat::cpp_try!(self.program_.declare_global(
            self.dso_handle_.get(),
            SymbolKind::GlobalDeclaration,
            &global,
        ));
        self.program_
            .set_symbol_linkage(self.dso_handle_.get() as usize, LLM_C);
        self.program_
            .set_symbol_binding(self.dso_handle_.get() as usize, SBM_STRONG);
        let object = crate::compat::cpp_try!(self.intern_bytes(&b"__dso_handle"[..12]));
        self.program_
            .set_symbol_object(self.dso_handle_.get() as usize, object);
        Ok(self.dso_handle_.get())
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub fn local_static_destructor(
        &self,
        global: u32,
        ty: &'u SemanticType,
        location: u32,
        thread: bool,
    ) -> Result<u32, EmissionFailure> {
        let finalizer = crate::compat::cpp_try!(self.finalizer_for(global, ty, location));
        let mut temporaries = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut temporaries, 1, finalizer));
        self.local_static_destructor_temporaries(global, &temporaries, thread)
    }
    pub fn local_static_destructor_temporaries(
        &self,
        global: u32,
        temporaries: &[Finalizer],
        mut thread: bool,
    ) -> Result<u32, EmissionFailure> {
        thread = thread
            || self.program_.symbol(global as usize).metadata.facts.storage == GSM_THREAD_LOCAL;
        let name = self.program_.symbol(global as usize).name;
        let mut spelling = crate::compat::cpp_try!(
            self.program_
                .spelling_bytes_with(name, ByteString::from_bytes)
                .map_err(SymbolFailure::from)
        );
        crate::compat::cpp_try!(
            spelling
                .insert_prefix(b"__cppgm_local_static_destructor__")
                .map_err(SymbolFailure::from)
        );
        let symbol = crate::compat::cpp_try!(
            self.new_symbol(spelling.as_bytes())
                .map_err(SymbolFailure::from)
        );
        drop(spelling);
        let mut signature = Signature {
            first_parameter: self.program_.parameters_len() as u32,
            parameter_count: 0,
            result: Type::scalar(TypeKind::Void),
            boundary: Default::default(),
        };
        if thread {
            let name = crate::compat::cpp_try!(self.argument_name(0).map_err(SymbolFailure::from));
            let parameter = Parameter {
                name,
                r#type: self.program_.pointer_type(),
                metadata: Default::default(),
            };
            crate::compat::cpp_try!(self.program_.push_parameter(parameter,));
            signature.parameter_count = 1;
        }
        signature.boundary.unwind = CUM_NO;
        let signature = crate::compat::cpp_try!(self.program_.add_signature(&signature));
        crate::compat::cpp_try!(self.program_.declare_function(
            symbol,
            SymbolKind::FunctionDefinition,
            signature,
        ));
        self.program_
            .set_symbol_binding(symbol as usize, SBM_INTERNAL);
        {
            let scope = crate::compat::cpp_try!(FunctionLoweringScope::new(
                self,
                symbol,
                None,
                EntryVariant::Complete,
            ));
            let body = scope.lowering();
            for i in (0..temporaries.len()).rev() {
                crate::compat::cpp_try!(body.finalize_global(&temporaries[i]));
            }
            crate::compat::cpp_try!(body.finish_initializer());
        }
        crate::compat::cpp_try!(self.release_definition(symbol));
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .functions
                .set(self.counters_.functions.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.counters_.functions.get();
                counter.pre_increment();
                self.counters_.functions.set(counter);
            }
        }
        Ok(symbol)
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn guard_call(&self, call: GuardCall, guard: u32) -> Result<RValue, EmissionFailure> {
        let mut flag: Place = crate::compat::zeroed::zeroed();
        flag.storage = Value::symbol(guard);
        let base = self.arguments_.len();
        let address = crate::compat::cpp_try!(self.address_of(&flag));
        crate::compat::cpp_try!(self.arguments_.push(address));
        let ty = Type::scalar(if call == GuardCall::Acquire {
            TypeKind::I32
        } else {
            TypeKind::Void
        });
        let callee = Value::symbol(crate::compat::cpp_try!(self.lowering_.guard_function(call)));
        Ok(RValue {
            r#type: ty,
            value: crate::compat::cpp_try!(self.emit_call(ty, callee, base, kNoId, false, false)),
        })
    }
    #[inline(never)]
    pub fn static_temporary(
        &self,
        storage: u32,
        ty: &'u SemanticType,
        location: u32,
    ) -> Result<bool, EmissionFailure> {
        if self.static_temporaries_.is_null() || self.lowering_.object_mode() {
            return Ok(false);
        }
        let i8 = Type::scalar(TypeKind::I8);
        let mut flag: Place = crate::compat::zeroed::zeroed();
        if !self.static_local_.get() {
            flag.storage = Value::symbol(crate::compat::cpp_try!(
                self.lowering_
                    .static_temporary_constructed(storage, ty, location,)
            ));
            let one = crate::compat::cpp_try!(self.integer(i8, 1));
            crate::compat::cpp_try!(self.store(i8, &one, &flag));
            return Ok(true);
        }
        let mut made =
            crate::compat::cpp_try!(self.lowering_.finalizer_for(storage, ty, location,));
        let is_reference = self
            .static_temporaries_
            .with_top_mut(|t| t.reference)
            .must();
        if is_reference {
            made.reference_temporary = true;
            made.constructed = crate::compat::cpp_try!(self.lowering_.constructed_flag(storage));
            flag.storage = Value::symbol(made.constructed);
            let one = crate::compat::cpp_try!(self.integer(i8, 1));
            crate::compat::cpp_try!(self.store(i8, &one, &flag));
        }
        crate::compat::cpp_try!(
            self.static_temporaries_
                .with_top_mut(|t| vector::push(&mut t.made, made))
                .must()
        );
        Ok(true)
    }
    pub fn register_static_temporaries(
        &self,
        global: u32,
        made: &[Finalizer],
    ) -> Result<(), EmissionFailure> {
        if made.is_empty() {
            return Ok(());
        }
        let thread =
            self.program_.symbol(global as usize).metadata.facts.storage == GSM_THREAD_LOCAL;
        let symbol = crate::compat::cpp_try!(
            self.lowering_
                .local_static_destructor_temporaries(global, made, thread,)
        );
        self.register_exit_callback(symbol, thread)
    }
    #[inline(never)]
    pub fn register_destruction(
        &self,
        object: u32,
        ty: &'u SemanticType,
        location: u32,
        mut thread: bool,
    ) -> Result<(), EmissionFailure> {
        thread = thread
            || self.program_.symbol(object as usize).metadata.facts.storage == GSM_THREAD_LOCAL;
        let destructor = crate::compat::cpp_try!(
            self.lowering_
                .local_static_destructor(object, ty, location, thread,)
        );
        self.register_exit_callback(destructor, thread)
    }

    // Resolve the registrar and DSO before reading the selected signature.
    fn register_exit_callback(&self, callback: u32, thread: bool) -> Result<(), EmissionFailure> {
        let base = self.arguments_.len();
        crate::compat::cpp_try!(self.arguments_.push(Value::symbol(callback)));
        if thread {
            let pointer = self.program_.pointer_type();
            let zero = crate::compat::cpp_try!(self.integer(pointer, 0));
            crate::compat::cpp_try!(self.arguments_.push(zero.value));
            if !self.lowering_.darwin_host_objects() {
                let handle = crate::compat::cpp_try!(self.lowering_.dso_handle());
                crate::compat::cpp_try!(self.arguments_.push(Value::symbol(handle),));
            }
        }
        let registrar = if thread {
            crate::compat::cpp_try!(self.lowering_.thread_atexit_function())
        } else {
            crate::compat::cpp_try!(self.lowering_.atexit_function())
        };
        let detail = self.program_.symbol(registrar as usize).detail;
        let signature = self.program_.function_signature(detail as usize);
        let result = self.program_.signature(signature as usize).result;
        crate::compat::cpp_try!(self.emit_call(
            result,
            Value::symbol(registrar),
            base,
            kNoId,
            false,
            false,
        ));
        Ok(())
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub fn local_static(
        &self,
        variable: &'u VariableEntity,
        (function, ordinal): (&'u FunctionEntity, u32),
        initializer: Option<RefNode<'u, Initializer>>,
        location: u32,
        guard: &mut u32,
        tokens: Option<&'u InitDeclarator>,
    ) -> Result<u32, SymbolFailure> {
        let found = self
            .local_static_index_
            .find(ptr::from_ref(variable).cast());
        if found != super::pointer_map_h::PointerMap::kMissing {
            *guard = self.local_statics_.at(found as usize).guard;
            return Ok(self.local_statics_.at(found as usize).symbol);
        }
        let owner = crate::compat::cpp_try!(self.function_symbol(function));

        let owner_binding = if self.program_.symbol(owner as usize).kind == SymbolKind::Unresolved {
            crate::compat::cpp_try!(self.function_metadata(function, owner))
                .facts
                .binding
        } else {
            self.program_.symbol(owner as usize).metadata.facts.binding
        };
        let mut spelling = crate::compat::cpp_try!(ByteString::from_bytes(b"__local_static__"));
        let mut home = function.base.owner.get();
        while let Some(scope) = home
            && scope.kind == ScopeKind::Class
            && scope
                .entity
                .get_as::<ClassEntity>()
                .is_none_or(|cls| self.closure_call(cls).is_none())
        {
            home = scope.parent.get();
        }
        let local_member = home.is_some_and(|scope| {
            function
                .base
                .owner
                .get()
                .is_none_or(|owner_scope| !ptr::eq(scope, owner_scope))
                && (scope.kind == ScopeKind::Block || scope.kind == ScopeKind::Function)
        });
        let closure_member = home.is_some_and(|scope| scope.kind == ScopeKind::Class);
        if function.instantiated.get()
            || (owner_binding == super::ir_symbol_model_h::SBM_WEAK
                && (local_member || closure_member))
        {
            const HEX: &[u8] = b"0123456789abcdef";
            crate::compat::cpp_try!(spelling.append(b"function_symbol_"));
            {
                let object = crate::compat::cpp_try!(
                    self.function_object(function, EntryVariant::Complete,)
                );
                for &c in object.as_bytes() {
                    crate::compat::cpp_try!(spelling.push_back(HEX[(c >> 4) as usize]));
                    crate::compat::cpp_try!(spelling.push_back(HEX[(c & 15) as usize]));
                }
            }
        } else {
            let name = self.program_.symbol(owner as usize).name;
            crate::compat::cpp_try!(self.program_.append_spelling(name, &mut spelling));
        }
        let name = variable
            .base
            .name
            .borrow()
            .map_or(b"object".as_slice(), Identifier::spelling_bytes);
        crate::compat::cpp_try!(Self::append_local_identity(
            &mut spelling,
            name,
            tokens,
            owner_binding,
            function,
            ordinal
        ));
        let symbol = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()));
        let index = self.local_statics_.len() as u32;
        crate::compat::cpp_try!(
            self.local_static_index_
                .set(ptr::from_ref(variable).cast(), index)
        );
        crate::compat::cpp_try!(
            self.local_statics_
                .push(super::program_lowering_h::LocalStatic {
                    symbol,
                    guard: kNoId,
                },)
        );
        let mut metadata = super::lowir_program_h::SymbolMetadata::default();
        metadata.facts.binding = if owner_binding == super::ir_symbol_model_h::SBM_WEAK {
            super::ir_symbol_model_h::SBM_WEAK
        } else {
            SBM_INTERNAL
        };
        if variable.is_thread_local().get() {
            metadata.facts.storage = GSM_THREAD_LOCAL;
        }
        let mut abi_name = super::abi_graph_h::ABI_NONE;
        if !variable.base.name.is_null()
            || self
                .unit_graph()
                .decomposition_ref(ptr::from_ref(&variable.base))
                .is_some()
        {
            abi_name = crate::compat::cpp_try!(self.local_static_name(variable));
            let object = crate::compat::cpp_try!(
                self.special_object(super::abi_mangle_h::ABI_TARGET_ENTITY, abi_name,)
            );
            metadata.object = if metadata.facts.binding == SBM_INTERNAL {
                crate::compat::cpp_try!(self.local_object(object.as_bytes(), false,))
            } else {
                crate::compat::cpp_try!(self.intern_bytes(object.as_bytes()))
            };
        }
        metadata.section = crate::compat::cpp_try!(self.variable_section(variable));
        if let Some(asm_label) = self
            .unit_graph()
            .asm_label_cstr(ptr::from_ref(&variable.base))
        {
            let label =
                crate::compat::cpp_try!(self.asm_object_name(asm_label.as_c_str().to_bytes()));
            metadata.object = if metadata.facts.binding == SBM_INTERNAL {
                crate::compat::cpp_try!(self.local_object(label.as_bytes(), false,))
            } else {
                crate::compat::cpp_try!(self.intern_bytes(label.as_bytes()))
            };
        }
        self.static_scope_.set(
            variable
                .base
                .owner
                .handle()
                .map(|s| self.unit_graph().arena.own_graph(s)),
        );
        let names = self.begin_temporary_names(Some(variable), symbol);
        let outcome = crate::compat::cpp_try!(self.static_global(
            symbol,
            variable,
            initializer,
            location,
            metadata,
        ));
        self.end_temporary_names(&names);
        self.static_scope_.set(None);
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .globals
                .set(self.counters_.globals.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.counters_.globals.get();
                counter.pre_increment();
                self.counters_.globals.set(counter);
            }
        }
        let var_type = variable.base.r#type.get().must();
        let destroyed = FunctionLowering::needs_destruction(var_type) && !var_type.is_reference();
        if outcome.evaluated && !destroyed {
            if let Some(constructor) = variable.constructor.get()
                && !constructor.trivial.get()
            {
                crate::compat::cpp_try!(self.demand(constructor, EntryVariant::Complete,));
            }
            crate::compat::cpp_try!(self.demand_constructions(initializer));
        }
        *guard = kNoId;
        if outcome.dynamic || destroyed {
            {
                let guarded =
                    crate::compat::cpp_try!(ByteString::concat(spelling.as_bytes(), b"__guard",));
                *guard = crate::compat::cpp_try!(self.new_symbol(guarded.as_bytes(),));
            }
            let flag = Global {
                typed: true,
                r#type: Type::scalar(if cxx_abi(self.program_.target()).guard_bytes == 4 {
                    TypeKind::I32
                } else {
                    TypeKind::I64
                }),
                init: GlobalInit::Zero,
                constant: Constant {
                    kind: ValueKind::None,
                    float_kind: TypeKind::Void,
                    bits: Literal { low: 0, high: 0 },
                },
                address: 0,
                addend: 0,
                first_item: 0,
                item_count: 0,
            };
            crate::compat::cpp_try!(self.program_.declare_global(
                *guard,
                SymbolKind::GlobalDefinition,
                &flag,
            ));
            self.program_
                .set_symbol_binding(*guard as usize, metadata.facts.binding);
            if variable.is_thread_local().get() {
                self.program_
                    .set_symbol_storage(*guard as usize, GSM_THREAD_LOCAL);
            }
            if abi_name != super::abi_graph_h::ABI_NONE {
                let object = crate::compat::cpp_try!(
                    self.special_object(super::abi_mangle_h::ABI_TARGET_GUARD_VARIABLE, abi_name,)
                );
                let name = if metadata.facts.binding == SBM_INTERNAL {
                    crate::compat::cpp_try!(self.local_object(object.as_bytes(), false,))
                } else {
                    crate::compat::cpp_try!(self.intern_bytes(object.as_bytes()))
                };
                self.program_.set_symbol_object(*guard as usize, name);
            }
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.counters_
                    .globals
                    .set(self.counters_.globals.get().wrapping_add(1));
            }
            #[cfg(feature = "telemetry-off")]
            {
                {
                    let mut counter = self.counters_.globals.get();
                    counter.pre_increment();
                    self.counters_.globals.set(counter);
                }
            }
        }
        {
            let stored = *guard;
            self.local_statics_.update_at(index as usize, |updated| {
                updated.guard = stored;
            });
        }
        Ok(symbol)
    }

    fn append_local_identity(
        spelling: &mut ByteString,
        name: &[u8],
        tokens: Option<&'u InitDeclarator>,
        owner_binding: super::ir_symbol_model_h::SymbolBindingMode,
        function: &'u FunctionEntity,
        ordinal: u32,
    ) -> Result<(), SymbolFailure> {
        if let Some(tokens) = tokens
            && owner_binding != super::ir_symbol_model_h::SBM_WEAK
            && !function.instantiated.get()
            && tokens.end_token > tokens.first_token
        {
            crate::compat::cpp_try!(spelling.append(b"__"));
            crate::compat::cpp_try!(spelling.append(name));
            {
                let ending =
                    crate::compat::cpp_try!(decimal::unsigned(u64::from(tokens.end_token,)));
                let mut suffix =
                    crate::compat::cpp_try!(decimal::unsigned(u64::from(tokens.first_token),));
                crate::compat::cpp_try!(suffix.insert_prefix(b"__tokens"));
                crate::compat::cpp_try!(suffix.append(b"_"));
                crate::compat::cpp_try!(suffix.append(ending.as_bytes()));
                crate::compat::cpp_try!(spelling.append(suffix.as_bytes()));
            }
        } else {
            {
                let mut suffix = crate::compat::cpp_try!(decimal::unsigned(u64::from(ordinal)));
                crate::compat::cpp_try!(suffix.insert_prefix(b"__decl"));
                crate::compat::cpp_try!(suffix.append(b"__"));
                crate::compat::cpp_try!(spelling.append(suffix.as_bytes()));
            }
            crate::compat::cpp_try!(spelling.append(name));
        }

        Ok(())
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn initializer_temporaries(
        &self,
        variable: &'u VariableEntity,
        init: Option<RefNode<'u, Initializer>>,
    ) -> Result<bool, EmissionFailure> {
        let Some(init) = init else {
            return Ok(false);
        };
        if init.kind == InitializerKind::Default {
            return Ok(false);
        }
        let single = if init.kind == InitializerKind::Parenthesized {
            let args = init.get().arguments.as_nodes();
            if args.len() == 1 { args[0] } else { None }
        } else {
            init.get().expression.get()
        };
        if variable.base.r#type.get().must().is_reference() {
            let Some(single) = single else {
                return Ok(false);
            };
            let bound = Self::reference_initializer(single);
            let mut inner = bound;
            while let Some(paren) = inner.downcast::<super::ast_expressions_h::ParenExpr>() {
                inner = paren.get().inner.get();
            }
            if let Some(facts) = inner.get().facts.get()
                && facts.category() == ValueCategory::PRValue
            {
                return Ok(true);
            }
            return Ok(self.binding_temporary(Some(bound)).is_some()
                || crate::compat::cpp_try!(self.creates_temporaries(
                    Some(bound),
                    None,
                    false,
                    None,
                )));
        }
        if let Some(single) = single
            && Self::list_object(single).is_some()
        {
            return Ok(true);
        }
        if init.kind == InitializerKind::Parenthesized {
            for &arg in init.get().arguments.as_nodes() {
                if crate::compat::cpp_try!(self.creates_temporaries(arg, None, false, None)) {
                    return Ok(true);
                }
            }
            return Ok(false);
        }
        Ok(single.is_some()
            && crate::compat::cpp_try!(self.creates_temporaries(single, None, false, None)))
    }
    #[inline(never)]
    pub fn local_static_variable(
        &self,
        variable: GraphRef<'u, VariableEntity>,
        init: Option<&'u InitDeclarator>,
        initializer: Option<RefNode<'u, Initializer>>,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let var = variable.get();
        let mut guard = kNoId;
        let tokens = if crate::compat::cpp_try!(self.initializer_temporaries(var, initializer)) {
            init
        } else {
            None
        };
        let ordinal = self.local_static_ordinal_.get();
        self.local_static_ordinal_
            .set(self.local_static_ordinal_.get().wrapping_add(1));
        let global = crate::compat::cpp_try!(self.lowering_.local_static(
            var,
            (self.function_.get().must(), ordinal),
            initializer,
            location,
            &mut guard,
            tokens,
        ));
        let local = Local {
            slot: kNoId,
            reference: var.base.r#type.get().must().is_reference(),
            captured: false,
            address: Value::symbol(global),
            depth: 0,
        };
        crate::compat::cpp_try!(
            self.local_index_
                .set(ptr::from_ref(var).cast(), self.locals_.len() as u32)
        );
        crate::compat::cpp_try!(self.locals_.push(local));
        if guard == kNoId || self.unreachable_storage_.get() {
            return Ok(());
        }
        let detail = self.program_.symbol(guard as usize).detail;
        let guard_type = self.program_.global(detail as usize).r#type;
        let mut flag: Place = crate::compat::zeroed::zeroed();
        flag.storage = Value::symbol(guard);
        let ready = crate::compat::cpp_try!(
            self.new_block(super::lowir_local_kinds_h::BlockKind::LocalStaticReady)
        );
        let initialize = crate::compat::cpp_try!(
            self.new_block(super::lowir_local_kinds_h::BlockKind::LocalStaticInit)
        );
        let guard_api = !var.is_thread_local().get();
        let mut aborting = usize::MAX;
        if guard_api {
            let i8 = Type::scalar(TypeKind::I8);
            let i32 = Type::scalar(TypeKind::I32);
            let acquire = crate::compat::cpp_try!(
                self.new_block(super::lowir_local_kinds_h::BlockKind::LocalStaticCtorRun)
            );
            let mut first: Place = crate::compat::zeroed::zeroed();
            first.storage = crate::compat::cpp_try!(self.address_of(&flag));
            let zero = crate::compat::cpp_try!(self.integer(i8, 0));
            let loaded = crate::compat::cpp_try!(self.load(i8, &first));
            let test = crate::compat::cpp_try!(self.compare(
                super::lowir_types_h::ComparePredicate::Ne,
                i8,
                &loaded,
                &zero,
            ));
            crate::compat::cpp_try!(self.branch(&test, ready, acquire));
            crate::compat::cpp_try!(self.place(acquire));
            let acquired = crate::compat::cpp_try!(self.guard_call(GuardCall::Acquire, guard));
            let zero = crate::compat::cpp_try!(self.integer(i32, 0));
            let test = crate::compat::cpp_try!(self.compare(
                super::lowir_types_h::ComparePredicate::Ne,
                i32,
                &acquired,
                &zero,
            ));
            crate::compat::cpp_try!(self.branch(&test, initialize, ready));
            crate::compat::cpp_try!(self.place(initialize));
            aborting = self.cleanups_.len();
            let ty = self
                .lowering_
                .unit_graph()
                .types
                .fundamental_ref(FundamentalType::Void);
            let mut cleanup: Cleanup<'u> = crate::compat::zeroed::zeroed();
            cleanup.storage = Value::symbol(guard);
            cleanup.r#type = ty;
            cleanup.unwind = kNoId;
            cleanup.shared_return = kNoId;
            cleanup.conditional = kNoId;
            cleanup.aborts_guard = true;
            crate::compat::cpp_try!(self.cleanups_.push(cleanup));
            crate::compat::cpp_try!(self.split_region());
        } else {
            let zero = crate::compat::cpp_try!(self.integer(guard_type, 0));
            let loaded = crate::compat::cpp_try!(self.load(guard_type, &flag));
            let test = crate::compat::cpp_try!(self.compare(
                super::lowir_types_h::ComparePredicate::Ne,
                guard_type,
                &loaded,
                &zero,
            ));
            crate::compat::cpp_try!(self.branch(&test, ready, initialize));
            crate::compat::cpp_try!(self.place(initialize));
        }
        let ty = var.base.r#type.get().must();
        let mut storage: Place = crate::compat::zeroed::zeroed();
        storage.storage = Value::symbol(global);
        let mut object: Place = crate::compat::zeroed::zeroed();
        object.storage = crate::compat::cpp_try!(self.address_of(&storage));
        Self::qualify(&mut object, ty);
        let saved = self.static_local_.get();
        self.static_local_.set(true);
        let names = self.lowering_.begin_temporary_names(Some(var), global);
        let listed = Self::list_variable(Some(variable), initializer);
        let capture_temporaries = local.reference || listed.is_some();
        let initialization = StaticInitialization {
            variable: var,
            global,
            guard,
            location,
            aborting,
            guard_api,
            capture_temporaries,
        };
        let run_init = || -> Result<(), EmissionFailure> {
            if let Some(listed) = listed
                && !listed.elements.is_empty()
                && !self.lowering_.object_mode()
            {
                let storage = crate::compat::cpp_try!(
                    self.lowering_
                        .storage_type(listed.get().base_.facts.get().must().target().must())
                );
                crate::compat::cpp_try!(
                    self.generated_slot(super::lowir_local_kinds_h::SlotKind::Initlist, storage)
                );
            }
            if !local.reference && Self::object_class(ty).is_some() {
                crate::compat::cpp_try!(self.local_object(
                    variable,
                    &object,
                    initializer,
                    location,
                    None,
                    Some(&initialization),
                ));
            } else if let Some(written) = initializer {
                let single: Option<Node<'u, Expr>> =
                    if written.kind == InitializerKind::Parenthesized {
                        let args = written.get().arguments.as_nodes();
                        if args.len() == 1 { args[0] } else { None }
                    } else {
                        written.get().expression.get()
                    };
                let mut first = self.cleanups_.len();
                let region =
                    crate::compat::cpp_try!(self.begin_full_expression(single, false, false));
                let saved_root = self.full_root(single);
                if local.reference {
                    let bound = Self::reference_initializer(single.must());
                    crate::compat::cpp_try!(self.extension_path(bound));
                    let address = crate::compat::cpp_try!(self.bind_reference(
                        bound,
                        ty,
                        super::function_lowering_h::ConversionContext::Initialization,
                        true,
                    ));
                    self.persistent_path_.clear();
                    let address = RValue {
                        value: address,
                        r#type: self.program_.pointer_type(),
                    };
                    crate::compat::cpp_try!(self.store(address.r#type, &address, &object));
                } else {
                    crate::compat::cpp_try!(
                        self.initialize_storage(ty, &object, written, location)
                    );
                }
                self.choice_root_.set(saved_root);
                crate::compat::cpp_try!(
                    self.complete_static_initialization(&initialization, &mut first)
                );
                crate::compat::cpp_try!(self.destroy_temporaries(first, true, None));
                crate::compat::cpp_try!(self.end_full_expression(region));
            } else {
                let mut first = self.cleanups_.len();
                crate::compat::cpp_try!(
                    self.complete_static_initialization(&initialization, &mut first)
                );
            }
            Ok(())
        };
        if capture_temporaries {
            crate::compat::cpp_try!(self.static_temporaries_.with_frame(
                StaticTemporaries {
                    made: Vec::new(),
                    reference: local.reference,
                },
                run_init,
            ));
        } else {
            crate::compat::cpp_try!(run_init());
        }
        self.lowering_.end_temporary_names(&names);
        self.static_local_.set(saved);
        crate::compat::cpp_try!(self.jump(ready));
        crate::compat::cpp_try!(self.place(ready));
        Ok(())
    }
    #[inline(never)]
    pub fn complete_static_initialization(
        &self,
        initialization: &StaticInitialization<'u>,
        first: &mut usize,
    ) -> Result<(), EmissionFailure> {
        if self.tracked_.get().active {
            crate::compat::cpp_try!(self.finish_tracking());
        }
        let aborting = initialization.aborting;
        if aborting != usize::MAX {
            crate::compat::cpp_try!(self.close_region());
            self.cleanups_.remove(aborting);
            *first = first.wrapping_sub(1);
            if self.tracked_.get().active && self.tracked_.get().floor > aborting {
                let mut value = self.tracked_.get();
                value.floor -= 1;
                self.tracked_.set(value);
            }
            if self.construction_depth_.get() > aborting {
                self.construction_depth_
                    .set(self.construction_depth_.get() - 1);
            }
            if self.segment_floor_.get() > aborting {
                self.segment_floor_.set(self.segment_floor_.get() - 1);
            }
            for i in aborting..self.cleanups_.len() {
                self.cleanups_.update_at(i, |updated| {
                    updated.unwind = kNoId;
                    updated.shared_return = kNoId;
                    updated.conditional = kNoId;
                    updated.eh_marked = 0;
                    updated.eh_unmarked = 0;
                });
            }
        }
        if initialization.capture_temporaries {
            struct RestoreMade<'a>(
                &'a crate::compat::reentrant::ScopedStackSlot<StaticTemporaries>,
                Vec<Finalizer>,
            );
            impl Drop for RestoreMade<'_> {
                fn drop(&mut self) {
                    let made = std::mem::take(&mut self.1);
                    let _ = self.0.with_top_mut(|t| t.made = made);
                }
            }
            let made = self
                .static_temporaries_
                .with_top_mut(|t| std::mem::take(&mut t.made))
                .must();
            let guard = RestoreMade(&self.static_temporaries_, made);
            crate::compat::cpp_try!(
                self.register_static_temporaries(initialization.global, &guard.1)
            );
        }
        let variable = initialization.variable;
        let var_type = variable.base.r#type.get().must();
        if Self::needs_destruction(var_type) && !var_type.is_reference() {
            let thread = variable.is_thread_local().get() && self.lowering_.object_mode();
            crate::compat::cpp_try!(self.register_destruction(
                initialization.global,
                var_type,
                initialization.location,
                thread,
            ));
        }
        if initialization.guard_api {
            crate::compat::cpp_try!(self.guard_call(GuardCall::Release, initialization.guard));
        } else {
            let detail = self.program_.symbol(initialization.guard as usize).detail;
            let guard_type = self.program_.global(detail as usize).r#type;
            let mut flag: Place = crate::compat::zeroed::zeroed();
            flag.storage = Value::symbol(initialization.guard);
            let one = crate::compat::cpp_try!(self.integer(guard_type, 1));
            crate::compat::cpp_try!(self.store(guard_type, &one, &flag));
        }
        Ok(())
    }
}
