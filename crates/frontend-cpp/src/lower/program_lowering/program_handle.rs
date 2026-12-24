use crate::compat::BadAlloc;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::node::Must as _;
use crate::compat::owned::Owned;
use crate::ir_symbol_model_h::{
    CallReturnMode, CallUnwindMode, GlobalStorageMode, LanguageLinkageMode, SymbolBindingMode,
    SymbolRole, SymbolVisibility,
};
use crate::lowir_assembly_h::AssemblyModule;
use crate::lowir_builder_h::OwnedBodyBuilder;
use crate::lowir_debug_info_h::DebugInfo;
use crate::lowir_instruction_h::{DebugLocation, SignatureId, SymbolId};
use crate::lowir_model_h::ExceptionAbi;
use crate::lowir_name_table_h::NameId;
use crate::lowir_program_h::{
    DataItem, EquivalentEntry, FunctionBinding, FunctionBody, Global, JumpThunk, MathFunction,
    ObjectAlias, Parameter, Program, Signature, Symbol, SymbolKind, SymbolMetadata,
};
use crate::lowir_types_h::{Type, VectorOp};
use crate::optimizer_h::OptimizerStats;
use crate::source_inlining_cpp::{SourceInliningFailure, copy_proof_body};
use crate::source_vectors_cpp::{pending_vector_calls, rewrite_proved_vectors};
use crate::target_model_h::Target;
use std::cell::RefCell;

/// Safe `RefCell`-backed handle to the LowIR `Program` being constructed.
/// Every borrow uses `.try_borrow().must()` / `.try_borrow_mut().must()` to
/// avoid `#[track_caller]` overhead in hot paths.
#[repr(transparent)]
pub struct ProgramHandle<'a>(RefCell<&'a mut Program>);

impl<'a> ProgramHandle<'a> {
    #[inline]
    pub fn new(program: &'a mut Program) -> Self {
        Self(RefCell::new(program))
    }

    #[inline]
    pub(crate) fn with_program<R>(&self, f: impl FnOnce(&Program) -> R) -> R {
        f(*self.0.try_borrow().must())
    }

    #[inline]
    pub(crate) fn with_program_mut<R>(&self, f: impl FnOnce(&mut Program) -> R) -> R {
        f(*self.0.try_borrow_mut().must())
    }

    #[inline]
    pub fn target(&self) -> Target {
        self.with_program(|p| p.target)
    }
    #[inline]
    pub fn set_target(&self, target: Target) {
        self.with_program_mut(|p| p.target = target)
    }
    #[inline]
    pub fn explicit_target(&self) -> bool {
        self.with_program(|p| p.explicit_target)
    }
    #[inline]
    pub fn set_explicit_target(&self, explicit_target: bool) {
        self.with_program_mut(|p| p.explicit_target = explicit_target)
    }
    #[inline]
    pub fn exception_abi(&self) -> ExceptionAbi {
        self.with_program(|p| p.exception_abi)
    }
    #[inline]
    pub fn set_exception_abi(&self, exception_abi: ExceptionAbi) {
        self.with_program_mut(|p| p.exception_abi = exception_abi)
    }
    #[inline]
    pub fn set_deferred_constant_probes(&self, on: bool) {
        self.with_program_mut(|p| p.deferred_constant_probes = on)
    }
    #[inline]
    pub fn pointer_type(&self) -> Type {
        self.with_program(|p| p.pointer_type())
    }
    #[inline]
    pub fn wasm_page_type(&self) -> Type {
        self.with_program(|p| p.wasm_page_type())
    }

    #[inline]
    pub fn symbol(&self, index: usize) -> Symbol {
        self.with_program(|p| p.symbols[index])
    }
    #[inline]
    pub fn symbols_len(&self) -> usize {
        self.with_program(|p| p.symbols.len())
    }
    #[inline]
    pub fn with_symbol_mut<R>(&self, index: usize, f: impl FnOnce(&mut Symbol) -> R) -> R {
        self.with_program_mut(|p| f(&mut p.symbols[index]))
    }
    #[inline]
    pub fn set_symbol_kind(&self, index: usize, kind: SymbolKind) {
        self.with_program_mut(|p| p.symbols[index].kind = kind)
    }
    #[inline]
    pub fn set_symbol_metadata(&self, index: usize, metadata: SymbolMetadata) {
        self.with_program_mut(|p| p.symbols[index].metadata = metadata)
    }
    #[inline]
    pub fn set_symbol_forward_metadata(
        &self,
        index: usize,
        linkage: LanguageLinkageMode,
        object: NameId,
    ) {
        self.with_program_mut(|p| {
            let metadata = &mut p.symbols[index].metadata;
            metadata.facts.linkage = linkage;
            metadata.object = object;
        });
    }
    #[inline(never)]
    pub(crate) fn set_lifetime_symbol_metadata(
        &self,
        symbol: SymbolId,
        section: NameId,
        binding: SymbolBindingMode,
        flags: u8,
    ) {
        self.with_program_mut(|p| {
            let metadata = &mut p.symbols[symbol as usize].metadata;
            metadata.section = section;
            metadata.facts.binding = binding;
            metadata.facts.flags = flags;
        });
    }

    #[inline]
    pub fn set_symbol_object(&self, index: usize, object: NameId) {
        self.with_program_mut(|p| p.symbols[index].metadata.object = object)
    }
    #[inline]
    pub fn set_symbol_tls_for(&self, index: usize, tls_for: SymbolId) {
        self.with_program_mut(|p| p.symbols[index].metadata.tls_for = tls_for)
    }
    #[inline]
    pub fn set_symbol_role(&self, index: usize, role: SymbolRole) {
        self.with_program_mut(|p| p.symbols[index].metadata.facts.role = role)
    }
    #[inline]
    pub fn set_symbol_linkage(&self, index: usize, linkage: LanguageLinkageMode) {
        self.with_program_mut(|p| p.symbols[index].metadata.facts.linkage = linkage)
    }
    #[inline]
    pub fn set_symbol_binding(&self, index: usize, binding: SymbolBindingMode) {
        self.with_program_mut(|p| p.symbols[index].metadata.facts.binding = binding)
    }
    #[inline]
    pub fn set_symbol_storage(&self, index: usize, storage: GlobalStorageMode) {
        self.with_program_mut(|p| p.symbols[index].metadata.facts.storage = storage)
    }
    #[inline]
    pub fn set_symbol_visibility(&self, index: usize, visibility: SymbolVisibility) {
        self.with_program_mut(|p| p.symbols[index].metadata.facts.visibility = visibility)
    }
    #[inline]
    pub fn set_symbol_flags(&self, index: usize, flags: u8) {
        self.with_program_mut(|p| p.symbols[index].metadata.facts.flags = flags)
    }
    #[inline]
    pub fn or_symbol_flags(&self, index: usize, flags: u8) {
        self.with_program_mut(|p| p.symbols[index].metadata.facts.flags |= flags)
    }
    #[inline(never)]
    pub fn find_symbol(&self, name: NameId) -> SymbolId {
        self.with_program(|p| p.find_symbol(name))
    }
    #[inline(never)]
    pub fn symbol_for(&self, name: NameId) -> Result<SymbolId, BadAlloc> {
        self.with_program_mut(|p| p.symbol_for(name))
    }
    #[inline(never)]
    pub fn declare_function(
        &self,
        id: SymbolId,
        kind: SymbolKind,
        signature: SignatureId,
    ) -> Result<(), BadAlloc> {
        self.with_program_mut(|p| p.declare_function(id, kind, signature))
    }
    #[inline(never)]
    pub fn declare_global(
        &self,
        id: SymbolId,
        kind: SymbolKind,
        global: &Global,
    ) -> Result<(), BadAlloc> {
        self.with_program_mut(|p| p.declare_global(id, kind, global))
    }
    #[inline(never)]
    pub fn math_function(&self, symbol: SymbolId) -> MathFunction {
        self.with_program(|p| p.math_function(symbol))
    }
    #[inline(never)]
    pub fn declared_math_function(
        &self,
        symbol: SymbolId,
        metadata: &SymbolMetadata,
    ) -> MathFunction {
        self.with_program(|p| p.declared_math_function(symbol, metadata))
    }
    #[inline(never)]
    pub fn forward_boundary(&self, symbol: SymbolId) -> SignatureId {
        self.with_program(|p| p.forward_boundary(symbol))
    }
    #[inline(never)]
    pub fn set_forward_boundary(
        &self,
        symbol: SymbolId,
        signature: SignatureId,
    ) -> Result<(), BadAlloc> {
        self.with_program_mut(|p| p.set_forward_boundary(symbol, signature))
    }
    #[inline(never)]
    pub fn set_forward_global(
        &self,
        symbol: SymbolId,
        binding: u8,
        storage: u8,
        defined: bool,
    ) -> Result<(), BadAlloc> {
        self.with_program_mut(|p| p.set_forward_global(symbol, binding, storage, defined))
    }

    #[inline]
    pub fn spelling_bytes_with<R>(&self, name: NameId, f: impl FnOnce(&[u8]) -> R) -> R {
        self.with_program(|p| f(p.spelling_cstr(name).to_bytes()))
    }
    #[inline(never)]
    pub fn append_spelling(&self, name: NameId, out: &mut ByteString) -> Result<(), StringError> {
        self.with_program(|p| out.append(p.spelling_cstr(name).to_bytes()))
    }
    #[inline(never)]
    pub fn intern_bytes(&self, text: &[u8]) -> Result<NameId, BadAlloc> {
        self.with_program_mut(|p| p.intern_name(text))
    }

    #[inline]
    pub fn functions_len(&self) -> usize {
        self.with_program(|p| p.functions.len())
    }
    #[inline]
    pub fn function_signature(&self, index: usize) -> SignatureId {
        self.with_program(|p| p.functions[index].signature)
    }
    #[inline(never)]
    pub fn has_function_body(&self, index: usize) -> bool {
        self.with_program(|p| !p.functions[index].body.is_null())
    }
    #[inline]
    pub fn with_function_body<R>(&self, index: usize, f: impl FnOnce(&FunctionBody) -> R) -> R {
        self.with_program(|p| f(p.functions[index].body.get().must()))
    }
    #[inline]
    pub fn with_function_body_mut<R>(
        &self,
        index: usize,
        f: impl FnOnce(&mut FunctionBody) -> R,
    ) -> R {
        self.with_program_mut(|p| f(p.functions[index].body.get_mut().must()))
    }
    #[inline(never)]
    pub fn set_function_body(&self, index: usize, body: Option<Owned<FunctionBody>>) {
        self.with_program_mut(|p| p.functions[index].body.reset(body));
    }
    #[inline(never)]
    pub fn open_body_builder(&self, symbol: SymbolId) -> Result<OwnedBodyBuilder, BadAlloc> {
        self.with_program_mut(|p| OwnedBodyBuilder::open(p, symbol))
    }
    pub fn with_temporary_builder<R, E: From<BadAlloc>>(
        &self,
        symbol: SymbolId,
        f: impl FnOnce(&mut OwnedBodyBuilder) -> Result<R, E>,
    ) -> Result<R, E> {
        let mut builder = self.open_body_builder(symbol)?;
        let result = f(&mut builder);
        self.with_program_mut(|p| builder.reattach_to(p));
        result
    }
    #[inline(never)]
    pub(crate) fn remove_exception_regions(&self, symbol: SymbolId) -> Result<(), BadAlloc> {
        let detail = self.symbol(symbol as usize).detail as usize;
        let unlinked = self.with_program_mut(|p| {
            let body_ref = p.functions[detail].body.get_mut().must();
            super::super::no_exceptions_cpp::unlink_exception_markers(body_ref)
        });
        if unlinked {
            let mut stats = super::super::optimizer_h::OptimizerStats::default();
            self.with_program_mut(|p| {
                super::super::passes_h::with_function_context(p, symbol, &mut stats, 0, |ctx| {
                    super::super::passes_h::cleanup_cfg(ctx)
                })
            })?;
        }
        Ok(())
    }

    #[inline(never)]
    pub(crate) fn add_assembly(
        &self,
        packet: &super::super::assembly_packet_h::PacketInput<'_>,
        types: &[Type],
        location: DebugLocation,
    ) -> Result<u32, StringError> {
        self.with_program_mut(|p| {
            super::super::lowir_assembly_builder_cpp::add_assembly(p, packet, types, location)
        })
    }

    #[inline(never)]
    pub(crate) fn set_assembly_environment(&self, template: u32, environment: u32) {
        self.with_program_mut(|p| {
            p.assembly.get_mut().must().templates[template as usize]
                .base_
                .environment = environment;
        });
    }

    #[inline(never)]
    pub(crate) fn push_assembly_global(
        &self,
        global: super::super::lowir_assembly_h::AssemblyGlobal,
    ) -> Result<(), BadAlloc> {
        self.with_program_mut(|p| {
            crate::compat::vector::push(&mut p.assembly.get_mut().must().globals, global)
        })
    }

    #[inline(never)]
    pub(crate) fn has_assembly_function(&self, symbol: SymbolId) -> bool {
        self.with_program(|p| {
            !super::super::lowir_assembly_functions_cpp::find_assembly_function(p, symbol).is_null()
        })
    }

    /// Select addressable vector operations on one deferred definition.
    /// The source's disjoint proof owner is retained through the rewrite.
    #[inline(never)]
    pub(crate) fn select_vector_definition(
        &self,
        symbol: SymbolId,
        vectors: &[(SymbolId, VectorOp)],
    ) -> Result<(), SourceInliningFailure> {
        let (detail, proof) = self.with_program(|p| -> Result<_, BadAlloc> {
            let detail = p.symbols[symbol as usize].detail as usize;
            let original = p.functions[detail].body.get().must();
            let proof = if pending_vector_calls(original, vectors) {
                Some(copy_proof_body(original)?)
            } else {
                None
            };
            Ok((detail, proof))
        })?;
        let Some(mut proof) = proof else {
            return Ok(());
        };
        let mut stats = OptimizerStats::default();
        self.with_program_mut(|p| -> Result<(), BadAlloc> {
            let mut context =
                crate::passes_h::BorrowedBodyContext::new(p, symbol, &mut proof, &mut stats, 0);
            crate::compat::cpp_try!(crate::slot_promotion_cpp::promote_slots(&mut context));
            crate::compat::cpp_try!(crate::constant_propagation_cpp::propagate_constants(
                &mut context
            ));
            crate::compat::cpp_try!(crate::value_simplify_cpp::simplify_values(&mut context));
            Ok(())
        })?;
        self.with_program_mut(|p| {
            let original = p.functions[detail].body.get_mut().must();
            rewrite_proved_vectors(original, &proof, vectors)
        })
    }

    #[inline]
    pub fn set_function_location(&self, index: usize, location: DebugLocation) {
        self.with_program_mut(|p| p.functions[index].location = location)
    }
    #[inline(never)]
    pub fn reset_function_body(&self, index: usize) {
        self.with_program_mut(|p| p.functions[index].body.reset(None))
    }

    #[inline]
    pub fn signature(&self, index: usize) -> Signature {
        self.with_program(|p| p.signatures[index])
    }
    #[inline]
    pub fn signatures_len(&self) -> usize {
        self.with_program(|p| p.signatures.len())
    }
    #[inline]
    pub fn with_signature_mut<R>(&self, index: usize, f: impl FnOnce(&mut Signature) -> R) -> R {
        self.with_program_mut(|p| f(&mut p.signatures[index]))
    }
    #[inline(never)]
    pub fn add_signature(&self, signature: &Signature) -> Result<SignatureId, BadAlloc> {
        self.with_program_mut(|p| p.add_signature(signature))
    }
    #[inline]
    pub fn set_signature_unwind(&self, index: usize, unwind: CallUnwindMode) {
        self.with_program_mut(|p| p.signatures[index].boundary.unwind = unwind)
    }
    #[inline]
    pub fn set_signature_returns(&self, index: usize, returns: CallReturnMode) {
        self.with_program_mut(|p| p.signatures[index].boundary.returns = returns)
    }
    #[inline]
    pub fn parameter(&self, index: usize) -> Parameter {
        self.with_program(|p| p.parameters[index])
    }
    #[inline]
    pub fn parameters_len(&self) -> usize {
        self.with_program(|p| p.parameters.len())
    }
    #[inline]
    pub fn with_parameter_mut<R>(&self, index: usize, f: impl FnOnce(&mut Parameter) -> R) -> R {
        self.with_program_mut(|p| f(&mut p.parameters[index]))
    }
    #[inline]
    pub fn with_parameters_mut<R>(&self, f: impl FnOnce(&mut Vec<Parameter>) -> R) -> R {
        self.with_program_mut(|p| f(p.parameters.as_mut_vec()))
    }
    #[inline(never)]
    pub(crate) fn fill_lifetime_parameters(
        &self,
        end: usize,
        count: usize,
        parameter: Parameter,
    ) -> Result<(), BadAlloc> {
        self.with_program_mut(|p| {
            crate::compat::vector::insert_fill(p.parameters.as_mut_vec(), end, count, parameter)
        })
    }
    #[inline(never)]
    pub fn push_parameter(&self, parameter: Parameter) -> Result<(), BadAlloc> {
        self.with_program_mut(|p| p.parameters.add(parameter))
    }
    #[inline]
    pub fn set_parameter_name(&self, index: usize, name: u32) {
        self.with_program_mut(|p| p.parameters[index].name = name)
    }
    #[inline]
    pub fn set_parameter_object_bytes(&self, index: usize, object_bytes: u64) {
        self.with_program_mut(|p| p.parameters[index].metadata.object_bytes = object_bytes)
    }
    #[inline]
    pub fn set_last_parameter_name(&self, name: u32) {
        self.with_program_mut(|p| p.parameters.as_mut_vec().last_mut().must().name = name)
    }

    #[inline]
    pub fn data_item(&self, index: usize) -> DataItem {
        self.with_program(|p| p.data_items[index])
    }
    #[inline]
    pub fn data_items_len(&self) -> usize {
        self.with_program(|p| p.data_items.len())
    }
    #[inline]
    pub fn with_data_items_mut<R>(&self, f: impl FnOnce(&mut Vec<DataItem>) -> R) -> R {
        self.with_program_mut(|p| f(p.data_items.as_mut_vec()))
    }
    #[inline(never)]
    pub fn push_data_item(&self, item: DataItem) -> Result<(), BadAlloc> {
        self.with_program_mut(|p| p.data_items.add(item))
    }
    #[inline(never)]
    pub fn insert_data_items(&self, items: &[DataItem]) -> Result<(), BadAlloc> {
        self.with_program_mut(|p| {
            crate::compat::vector::insert_copy(p.data_items.as_mut_vec(), items)
        })
    }

    #[inline]
    pub fn global(&self, index: usize) -> Global {
        self.with_program(|p| p.globals[index])
    }
    #[inline]
    pub fn globals_len(&self) -> usize {
        self.with_program(|p| p.globals.len())
    }
    #[inline]
    pub fn set_global(&self, index: usize, global: Global) {
        self.with_program_mut(|p| p.globals[index] = global)
    }

    #[inline(never)]
    pub fn push_alias(&self, alias: ObjectAlias) -> Result<(), BadAlloc> {
        self.with_program_mut(|p| crate::compat::vector::push(&mut p.aliases, alias))
    }
    #[inline(never)]
    pub fn push_equivalent_entry(&self, entry: EquivalentEntry) -> Result<(), BadAlloc> {
        self.with_program_mut(|p| crate::compat::vector::push(&mut p.equivalent_entries, entry))
    }
    #[inline(never)]
    pub fn push_jump_thunk(&self, thunk: JumpThunk) -> Result<(), BadAlloc> {
        self.with_program_mut(|p| crate::compat::vector::push(&mut p.jump_thunks, thunk))
    }
    #[inline(never)]
    pub fn push_function_binding(&self, binding: FunctionBinding) -> Result<(), BadAlloc> {
        self.with_program_mut(|p| crate::compat::vector::push(&mut p.function_bindings, binding))
    }

    #[inline(never)]
    pub fn append_lexical_scope(
        &self,
        debug_function: u32,
        parent: u32,
    ) -> Result<Option<u32>, BadAlloc> {
        self.with_program_mut(|program| {
            crate::debug_lexical_scopes_cpp::append_lexical_scope(
                &mut program.debug,
                program.symbols.as_vec(),
                debug_function,
                parent,
            )
        })
    }

    #[inline]
    pub fn has_debug(&self) -> bool {
        self.with_program(|p| !p.debug.is_null())
    }
    #[inline(never)]
    pub fn ensure_debug(&self) -> Result<(), BadAlloc> {
        if !self.has_debug() {
            let debug = Owned::try_new_with(DebugInfo::new)?;
            self.with_program_mut(|p| p.debug.reset(Some(debug)));
        }
        Ok(())
    }
    #[inline]
    pub fn with_debug<R>(&self, f: impl FnOnce(&DebugInfo) -> R) -> R {
        self.with_program(|p| f(p.debug.get().must()))
    }
    #[inline]
    pub fn with_debug_mut<R>(&self, f: impl FnOnce(&mut DebugInfo) -> R) -> R {
        self.with_program_mut(|p| f(p.debug.get_mut().must()))
    }
    #[inline]
    pub fn has_assembly(&self) -> bool {
        self.with_program(|p| !p.assembly.is_null())
    }
    #[inline]
    pub fn assembly_globals_len(&self) -> u32 {
        self.with_program(|p| p.assembly.get().map_or(0, |a| a.globals.len() as u32))
    }
    #[inline]
    pub fn with_assembly<R>(&self, f: impl FnOnce(&AssemblyModule) -> R) -> R {
        self.with_program(|p| f(p.assembly.get().must()))
    }
    #[inline]
    pub fn with_assembly_mut<R>(&self, f: impl FnOnce(&mut AssemblyModule) -> R) -> R {
        self.with_program_mut(|p| f(p.assembly.get_mut().must()))
    }
}
