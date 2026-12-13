//! SourceInlining translation from dev/src/lower/source_inlining.cpp.
//! Mandatory source inlining, lazy marking and definition release.
#![forbid(unsafe_code)]
use super::function_records_h::{FunctionEntity, pattern_ref};
use super::ir_symbol_model_h::{CUM_NO, SF_FORCE_INLINE};
use super::lowir_instruction_h::*;
use super::lowir_program_h::{FunctionBody, Parameter, Signature, SymbolKind};
use super::lowir_types_h::{IF_VOLATILE, Opcode, Type, TypeKind, ValueKind};
use super::optimizer_h::OptimizerStats;
use super::program_lowering_cpp::ReleaseFailure;
use super::program_lowering_h::{
    EntryVariant, LoweringError, ProgramHandle, ProgramLowering, UnitLowering,
};
use super::source_inlining_h::SourceInlining;
use super::symbol_lowering_cpp::SymbolFailure;
use crate::compat::{
    BadAlloc,
    byte_string::{ByteString, StringError},
    node::Must as _,
    owned::Owned,
    vector,
};

// Translate the implicit C++ copy constructor for the private proof bodies.
#[inline(never)]
pub(super) fn copy_proof_body(original: &FunctionBody) -> Result<FunctionBody, BadAlloc> {
    // C++ implicit FunctionBody copy: member allocations in source
    // order, with reverse unwind if a later member fails. This is
    // a stack object, so no extra owned-object allocation occurs.
    let mut temps = Vec::new();
    crate::compat::cpp_try!(vector::assign_copy(&mut temps, &original.temps,));
    let mut slots = Vec::new();
    crate::compat::cpp_try!(vector::assign_copy(&mut slots, &original.slots,));
    let mut blocks = Vec::new();
    crate::compat::cpp_try!(vector::assign_copy(&mut blocks, &original.blocks,));
    let mut layout = Vec::new();
    crate::compat::cpp_try!(vector::assign_copy(&mut layout, &original.layout,));
    let mut instructions = Vec::new();
    crate::compat::cpp_try!(vector::assign_copy(
        &mut instructions,
        &original.instructions,
    ));
    let mut operands = Vec::new();
    crate::compat::cpp_try!(vector::assign_copy(&mut operands, &original.operands,));
    let mut literals = Vec::new();
    crate::compat::cpp_try!(vector::assign_copy(&mut literals, &original.literals,));
    let mut locations = Vec::new();
    crate::compat::cpp_try!(vector::assign_copy(&mut locations, &original.locations,));
    let mut argument_facts = Vec::new();
    crate::compat::cpp_try!(vector::assign_copy(
        &mut argument_facts,
        &original.argument_facts,
    ));
    let mut code_labels = Vec::new();
    vector::assign_copy(&mut code_labels, &original.code_labels)?;
    Ok(FunctionBody {
        construction_state: original.construction_state,
        pointer_bytes: original.pointer_bytes,
        code_labels,
        parameter_count: original.parameter_count,
        temps,
        slots,
        blocks,
        layout,
        instructions,
        operands,
        literals,
        locations,
        argument_facts,
    })
}

#[derive(Debug)]
pub enum SourceInliningFailure {
    Allocation(BadAlloc),
    Length(crate::compat::RuntimeError),
    Lowering(LoweringError),
}
impl From<BadAlloc> for SourceInliningFailure {
    fn from(e: BadAlloc) -> Self {
        Self::Allocation(e)
    }
}
impl From<StringError> for SourceInliningFailure {
    fn from(e: StringError) -> Self {
        match e {
            StringError::Allocation(e) => Self::Allocation(e),
            StringError::Length(e) => Self::Length(e),
        }
    }
}
impl SourceInlining {
    #[inline(never)]
    pub fn mark(
        &mut self,
        symbol: SymbolId,
        target: SymbolId,
        substitution_only: bool,
    ) -> Result<(), BadAlloc> {
        if substitution_only && self.substitution_only_.get(&symbol).is_none() {
            crate::compat::cpp_try!(self.substitution_only_.insert(&symbol, &true));
        }
        if self.required_.get(&symbol).is_none() {
            crate::compat::cpp_try!(self.required_.insert(&symbol, &target));
            crate::compat::cpp_try!(vector::push(&mut self.annotated_, symbol));
            self.aliases_ = self.aliases_ || symbol != target;
        }
        Ok(())
    }

    #[inline(never)]
    pub fn defer(
        &mut self,
        program: &ProgramHandle<'_>,
        symbol: SymbolId,
    ) -> Result<bool, BadAlloc> {
        if self.required_.get(&symbol).is_some() {
            crate::compat::cpp_try!(vector::push(&mut self.deferred_, symbol));
            return Ok(true);
        }
        let detail = program.symbol(symbol as usize).detail as usize;
        let found = program.with_function_body(detail, |body| {
            for &block in &body.layout {
                let mut i = body.blocks[block as usize].first;
                while i != kNoId {
                    let inst = &body.instructions[i as usize];
                    if inst.op == Opcode::Call
                        && inst.ops[0].is(ValueKind::Symbol)
                        && (self.required_.get(&inst.ops[0].index).is_some()
                            || self.immediate_call(inst)
                            || self.vector_call(inst, None))
                    {
                        return true;
                    }
                    i = body.instructions[i as usize].next;
                }
            }
            false
        });
        if found {
            crate::compat::cpp_try!(vector::push(&mut self.deferred_, symbol));
            return Ok(true);
        }
        Ok(false)
    }

    #[inline(never)]
    pub fn run(&mut self, program: &ProgramHandle<'_>) -> Result<(), SourceInliningFailure> {
        let mut flags = Vec::new();
        crate::compat::cpp_try!(vector::reserve(&mut flags, self.annotated_.len()));
        for &symbol in &self.annotated_ {
            crate::compat::cpp_try!(vector::push(
                &mut flags,
                program.symbol(symbol as usize).metadata.facts.flags,
            ));
            program.or_symbol_flags(symbol as usize, SF_FORCE_INLINE.0);
        }
        if self.aliases_ {
            for &symbol in &self.deferred_ {
                let detail = program.symbol(symbol as usize).detail as usize;
                program.with_function_body_mut(detail, |body| {
                    for &block in &body.layout {
                        let mut i = body.blocks[block as usize].first;
                        while i != kNoId {
                            let inst = &mut body.instructions[i as usize];
                            if inst.op == Opcode::Call
                                && inst.ops[0].is(ValueKind::Symbol)
                                && let Some(&target) = self.required_.get(&inst.ops[0].index)
                            {
                                inst.ops[0] = Value::symbol(target);
                            }
                            i = body.instructions[i as usize].next;
                        }
                    }
                });
            }
        }
        crate::compat::cpp_try!(
            program.with_program_mut(super::optimizer_cpp::inline_source_required)
        );
        if !self.vectors_.is_empty() {
            crate::compat::cpp_try!(self.select_vectors(program));
        }
        let incomplete = program.with_program(|p| {
            let mut incomplete = kNoId;
            for &symbol in &self.deferred_ {
                let body = p.functions[p.symbols[symbol as usize].detail as usize]
                    .body
                    .get()
                    .must();
                for &block in &body.layout {
                    let mut i = body.blocks[block as usize].first;
                    while i != kNoId {
                        let inst = &body.instructions[i as usize];
                        if inst.op == Opcode::Call
                            && inst.ops[0].is(ValueKind::Symbol)
                            && p.symbols[inst.ops[0].index as usize].metadata.facts.flags
                                & SF_FORCE_INLINE.0
                                != 0
                        {
                            incomplete = inst.ops[0].index;
                        }
                        i = body.instructions[i as usize].next;
                    }
                }
            }
            incomplete
        });
        if self.immediate_guard_ != kNoId {
            crate::compat::cpp_try!(self.validate_immediates(program));
        }
        for (i, flag_entry) in flags[..self.annotated_.len()].iter().enumerate() {
            program.set_symbol_flags(self.annotated_[i] as usize, *flag_entry);
        }
        if incomplete != kNoId {
            let mut message =
                crate::compat::cpp_try!(ByteString::from_bytes(b"an always_inline call of ",));
            let name = program.symbol(incomplete as usize).name;
            crate::compat::cpp_try!(program.append_spelling(name, &mut message));
            crate::compat::cpp_try!(message.append(b" whose body cannot be substituted"));
            return Err(SourceInliningFailure::Lowering(crate::compat::cpp_try!(
                LoweringError::new(0, message.as_c_str())
            )));
        }
        self.drop_substitution_bodies(program);
        Ok(())
    }

    pub(super) fn drop_substitution_bodies(&mut self, program: &ProgramHandle<'_>) {
        if self.substitution_only_.size() == 0 {
            return;
        }
        program.with_program_mut(|program| {
            let discard = |symbol: &SymbolId| self.substitution_only_.get(symbol).is_some();
            program.order.retain(|symbol| !discard(symbol));
            self.deferred_.retain(|symbol| {
                if !discard(symbol) {
                    return true;
                }
                let entry = &mut program.symbols[*symbol as usize];
                program.functions[entry.detail as usize].body.reset(None);
                entry.kind = SymbolKind::FunctionDeclaration;
                false
            });
        });
    }

    pub fn immediate_guard(
        &mut self,
        program: &ProgramHandle<'_>,
        symbol: SymbolId,
    ) -> Result<SymbolId, BadAlloc> {
        if self.immediate_guard_ != kNoId {
            return Ok(self.immediate_guard_);
        }
        self.immediate_guard_ = symbol;
        let guard = self.immediate_guard_;
        program.with_program_mut(|p| -> Result<(), BadAlloc> {
            let mut signature = Signature {
                first_parameter: p.parameters.len() as u32,
                parameter_count: 1,
                result: Type::scalar(TypeKind::Void),
                boundary: Default::default(),
            };
            signature.boundary.unwind = CUM_NO;
            let parameter = Parameter {
                name: 0,
                r#type: Type::scalar(TypeKind::I32),
                metadata: Default::default(),
            };
            crate::compat::cpp_try!(vector::push(&mut p.parameters, parameter));
            let signature = crate::compat::cpp_try!(p.add_signature(&signature));
            crate::compat::cpp_try!(p.declare_function(
                guard,
                SymbolKind::FunctionDeclaration,
                signature,
            ));
            Ok(())
        })?;
        Ok(self.immediate_guard_)
    }

    pub(super) fn immediate_call(&self, inst: &Instruction) -> bool {
        inst.op == Opcode::Call
            && inst.ops[0].is(ValueKind::Symbol)
            && inst.ops[0].index == self.immediate_guard_
    }

    pub(super) fn remove_immediates(&self, body: &mut FunctionBody) {
        for &block in &body.layout {
            let mut previous = kNoId;
            let mut i = body.blocks[block as usize].first;
            while i != kNoId {
                let next = body.instructions[i as usize].next;
                if self.immediate_call(&body.instructions[i as usize]) {
                    if previous == kNoId {
                        body.blocks[block as usize].first = next;
                    } else {
                        body.instructions[previous as usize].next = next;
                    }
                    if body.blocks[block as usize].last == i {
                        body.blocks[block as usize].last = previous;
                    }
                } else {
                    previous = i;
                }
                i = next;
            }
        }
    }

    pub(super) fn direct_immediates(&self, body: &FunctionBody) -> Result<bool, BadAlloc> {
        let mut constants = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut constants, body.temps.len(), 0u8));
        let mut slots = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut slots, body.slots.len(), 0u64));
        let mut epoch = 0u64;
        let constant = |value: Value, constants: &[u8]| {
            value.is(ValueKind::Integer)
                || (value.is(ValueKind::Temp) && constants[value.index as usize] != 0)
        };
        for &block in &body.layout {
            epoch = epoch.wrapping_add(1);
            let mut i = body.blocks[block as usize].first;
            while i != kNoId {
                let inst = &body.instructions[i as usize];
                let mut known = false;
                match inst.op {
                    Opcode::Const | Opcode::Copy => {
                        known = inst.r#type.is_integer() && constant(inst.ops[0], &constants)
                    }
                    Opcode::Convert => {
                        known = inst.r#type.is_integer()
                            && convert_source_type(inst).is_integer()
                            && constant(inst.ops[0], &constants)
                    }
                    Opcode::Load => {
                        known = inst.flags & IF_VOLATILE.0 == 0
                            && inst.ops[0].is(ValueKind::Slot)
                            && inst.r#type.is_integer()
                            && inst.r#type == body.slots[inst.ops[0].index as usize].r#type
                            && slots[inst.ops[0].index as usize] == epoch
                    }
                    Opcode::Store => {
                        if inst.ops[1].is(ValueKind::Slot) {
                            slots[inst.ops[1].index as usize] = if inst.flags & IF_VOLATILE.0 == 0
                                && inst.r#type.is_integer()
                                && inst.r#type == body.slots[inst.ops[1].index as usize].r#type
                                && constant(inst.ops[0], &constants)
                            {
                                epoch
                            } else {
                                0
                            };
                        } else {
                            epoch = epoch.wrapping_add(1);
                        }
                    }
                    Opcode::Call => {
                        if self.immediate_call(inst) {
                            if !constant(body.operands[inst.extra_first as usize], &constants) {
                                return Ok(false);
                            }
                        } else {
                            epoch = epoch.wrapping_add(1);
                        }
                    }
                    Opcode::ZeroInit | Opcode::CopyObject => {
                        let target = inst.ops[if inst.op == Opcode::ZeroInit { 0 } else { 1 }];
                        if target.is(ValueKind::Slot) {
                            slots[target.index as usize] = 0;
                        } else {
                            epoch = epoch.wrapping_add(1);
                        }
                    }
                    Opcode::Addr
                    | Opcode::Index
                    | Opcode::Unary
                    | Opcode::Binary
                    | Opcode::Compare
                    | Opcode::Select
                    | Opcode::Phi
                    | Opcode::Jump
                    | Opcode::Branch
                    | Opcode::Switch
                    | Opcode::Return => {}
                    _ => epoch = epoch.wrapping_add(1),
                }
                if inst.result != kNoId {
                    constants[inst.result as usize] = u8::from(known);
                }
                i = body.instructions[i as usize].next;
            }
        }
        Ok(true)
    }

    pub(super) fn validate_immediates(
        &mut self,
        program: &ProgramHandle<'_>,
    ) -> Result<(), SourceInliningFailure> {
        for &symbol in &self.deferred_ {
            let detail = program.symbol(symbol as usize).detail as usize;
            let (checked, unresolved) = program.with_function_body(detail, |original| {
                let mut checked = false;
                let mut unresolved = false;
                for &block in &original.layout {
                    let mut i = original.blocks[block as usize].first;
                    while i != kNoId {
                        let inst = &original.instructions[i as usize];
                        if self.immediate_call(inst) {
                            checked = true;
                            unresolved = unresolved
                                || !original.operands[inst.extra_first as usize]
                                    .is(ValueKind::Integer);
                        }
                        i = original.instructions[i as usize].next;
                    }
                }
                (checked, unresolved)
            });
            if !checked {
                continue;
            }
            if unresolved
                && program.symbol(symbol as usize).metadata.facts.flags & SF_FORCE_INLINE.0 == 0
                && !crate::compat::cpp_try!(
                    program.with_function_body(detail, |original| self.direct_immediates(original))
                )
            {
                let mut body =
                    crate::compat::cpp_try!(program.with_function_body(detail, copy_proof_body));
                let mut stats = OptimizerStats::default();
                crate::compat::cpp_try!(program.with_program_mut(
                    |p| -> Result<(), SourceInliningFailure> {
                        let mut context = super::passes_h::BorrowedBodyContext::new(
                            p, symbol, &mut body, &mut stats, 0,
                        );
                        crate::compat::cpp_try!(super::slot_promotion_cpp::promote_slots(
                            &mut context,
                        ));
                        crate::compat::cpp_try!(
                            super::constant_propagation_cpp::propagate_constants(&mut context)
                        );
                        crate::compat::cpp_try!(super::value_simplify_cpp::simplify_values(
                            &mut context,
                        ));
                        let analyzed = &context.body;
                        for &block in &analyzed.layout {
                            let mut i = analyzed.blocks[block as usize].first;
                            while i != kNoId {
                                let inst = &analyzed.instructions[i as usize];
                                if self.immediate_call(inst)
                                    && !analyzed.operands[inst.extra_first as usize]
                                        .is(ValueKind::Integer)
                                {
                                    let mut message = crate::compat::cpp_try!(ByteString::from_bytes(
                                        b"a packed lane shuffle selector is not constant after mandatory inlining in ",
                                    ));
                                    let prog = context.program();
                                    let name = prog.symbols[symbol as usize].name;
                                    crate::compat::cpp_try!(
                                        message.append(prog.spelling_cstr(name).to_bytes())
                                    );
                                    return Err(SourceInliningFailure::Lowering(
                                        crate::compat::cpp_try!(LoweringError::new(
                                            0,
                                            message.as_c_str(),
                                        )),
                                    ));
                                }
                                i = analyzed.instructions[i as usize].next;
                            }
                        }
                        Ok(())
                    }
                ));
            }
            program.with_function_body_mut(detail, |original| self.remove_immediates(original));
        }
        let guard = self.immediate_guard_;
        program.with_program_mut(|p| p.order.retain(|&s| s != guard));
        Ok(())
    }
}

impl ProgramLowering<'_> {
    pub(super) fn ensure_source_inlining(&self) -> Result<(), BadAlloc> {
        if self.source_inlining_.try_borrow().must().is_null() {
            let owner = crate::compat::cpp_try!(Owned::try_new_with(|| Ok::<_, BadAlloc>(
                SourceInlining::new()
            )));
            self.source_inlining_
                .try_borrow_mut()
                .must()
                .reset(Some(owner));
        }
        Ok(())
    }

    pub(super) fn known_source_vector(
        &self,
        operation: super::lowir_types_h::VectorOp,
    ) -> SymbolId {
        self.source_inlining_
            .try_borrow()
            .must()
            .get()
            .must()
            .vector_function(operation)
    }

    pub(super) fn publish_source_vector(
        &self,
        symbol: SymbolId,
        operation: super::lowir_types_h::VectorOp,
    ) -> Result<SymbolId, BadAlloc> {
        self.source_inlining_
            .try_borrow_mut()
            .must()
            .get_mut()
            .must()
            .add_vector_function(&self.program_, symbol, operation)
    }

    #[inline(never)]
    pub fn source_immediate_guard(&self) -> Result<SymbolId, SourceInliningFailure> {
        crate::compat::cpp_try!(self.ensure_source_inlining());
        let known = self
            .source_inlining_
            .try_borrow()
            .must()
            .get()
            .must()
            .immediate_guard_id();
        if known != kNoId {
            return Ok(known);
        }
        let spelling =
            crate::compat::cpp_try!(ByteString::from_bytes(b"__cppgm_source_immediate",));
        let symbol = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()));
        Ok(crate::compat::cpp_try!(
            self.source_inlining_
                .try_borrow_mut()
                .must()
                .get_mut()
                .must()
                .immediate_guard(&self.program_, symbol)
        ))
    }

    #[inline(never)]
    pub fn finish_source_inlining(
        &self,
    ) -> Result<(), super::program_lowering_cpp::ProgramFailure> {
        let mut work = std::mem::take(&mut *self.source_inlining_.try_borrow_mut().must());
        crate::compat::cpp_try!(
            work.get_mut()
                .must()
                .run(&self.program_)
                .map_err(ReleaseFailure::from)
        );
        let program = &self.program_;
        for &(symbol, operation) in work.get().must().vectors() {
            let detail = program.symbol(symbol as usize).detail;
            program.set_symbol_kind(symbol as usize, SymbolKind::FunctionDefinition);
            let owned = crate::compat::cpp_try!(Owned::try_new_with(|| Ok::<_, BadAlloc>(
                FunctionBody::default()
            )));
            program.set_function_body(detail as usize, Some(owned));
            {
                let unit = self.enter_synthetic_unit();
                let scope = crate::compat::cpp_try!(
                    super::function_lowering_h::FunctionLoweringScope::new(
                        &unit,
                        symbol,
                        None,
                        EntryVariant::Complete,
                    )
                );
                crate::compat::cpp_try!(scope.lowering().lower_vector_helper(operation));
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
        }
        for &symbol in work.get().must().deferred() {
            crate::compat::cpp_try!(self.release_definition(symbol));
        }
        // Drop the moved owner after the source loop, also on errors.
        drop(work);
        Ok(())
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn mark_source_inline(
        &self,
        function: &'u FunctionEntity,
        symbol: SymbolId,
    ) -> Result<(), SymbolFailure> {
        if function.no_inline.get() {
            return Ok(());
        }
        let pattern = if function.instantiated.get() {
            pattern_ref(function)
        } else {
            None
        };
        if !function.always_inline().get()
            && function
                .primary
                .get()
                .is_none_or(|primary| !primary.always_inline().get())
            && pattern.is_none_or(|pattern| !pattern.always_inline().get())
        {
            return Ok(());
        }
        crate::compat::cpp_try!(self.ensure_source_inlining());
        let mut target = symbol;
        if function.destructor.get()
            && !function.is_virtual.get()
            && self.base_symbols_.find(std::ptr::from_ref(function).cast()) == symbol
            && !ProgramLowering::HiddenBaseParameters(function, EntryVariant::Base)
        {
            target = crate::compat::cpp_try!(self.function_symbol(function));
        }
        let substitution_only = self
            .inline_copies_
            .find(std::ptr::from_ref(function).cast())
            == symbol;
        crate::compat::cpp_try!(
            self.source_inlining_
                .try_borrow_mut()
                .must()
                .get_mut()
                .must()
                .mark(symbol, target, substitution_only)
        );
        Ok(())
    }
}
