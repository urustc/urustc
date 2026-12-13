#![forbid(unsafe_code)]
//! Translation of dev/src/lower/coroutine_lowering.cpp.
use super::{
    ast_expressions_h::{CoroutineExpr, Expr},
    ast_statements_h::CompoundStmt,
    conversions_h::IsVoid,
    coroutine_exceptions_cpp::reconnect_coroutine_exception_regions,
    coroutine_frame_h::{
        CoroutineBody, CoroutineFrameLayout, CoroutineStartup, CoroutineSuspension,
    },
    coroutine_records_h::{CoroutineAwait, CoroutineFacts},
    coroutine_storage_cpp::relocate_coroutine_storage,
    entity_records_h::Entity,
    function_lowering_cpp::EmissionFailure,
    function_lowering_h::{
        ConversionContext, FunctionLowering, FunctionLoweringScope, LexicalScope, Local, Place,
        RValue,
    },
    function_records_h::FunctionEntity,
    ir_symbol_model_h::{CUM_DEFAULT, CUM_NO, SBM_INTERNAL},
    lowir_builder_cpp::make_instruction,
    lowir_instruction_h::*,
    lowir_local_kinds_h::{BlockKind, SlotKind},
    lowir_program_h::SymbolKind,
    lowir_records_h::{Parameter, Signature},
    lowir_types_h::{BinaryOp, ComparePredicate, Opcode, Type, TypeKind, ValueKind},
    member_pointer_representation_cpp::AbiWordType,
    pointer_map_h::PointerMap,
    program_lowering_h::{EntryVariant, LoweringError},
    symbol_lowering_cpp::SymbolFailure,
};
use crate::compat::{
    arena_slice::opt_child_slice_as_nodes,
    node::{Must as _, Node},
    reentrant::ScopedStackSlot,
    vector,
};
use std::ptr;

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
enum CoroutineAction {
    Start,
    Resume,
    Destroy,
}

enum ActiveCoroutineBody<'b> {
    Slot,
    Direct(&'b mut CoroutineBody),
}

impl ActiveCoroutineBody<'_> {
    #[inline(always)]
    fn with_mut<R>(
        &mut self,
        slot: &ScopedStackSlot<CoroutineBody>,
        f: impl FnOnce(&mut CoroutineBody) -> R,
    ) -> R {
        match self {
            Self::Slot => slot.with_top_mut(f).must(),
            Self::Direct(body) => f(body),
        }
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    fn coroutine_entry(
        &self,
        suffix: &[u8],
        with_action: bool,
    ) -> Result<SymbolId, EmissionFailure> {
        let mut name = self
            .lowering_
            .function_spelling(self.function().must())
            .map_err(SymbolFailure::from)?;
        name.append(suffix).map_err(SymbolFailure::from)?;
        let symbol = self
            .lowering_
            .new_symbol(name.as_bytes())
            .map_err(SymbolFailure::from)?;
        let pointer = self.program_.pointer_type();
        let mut signature = Signature {
            first_parameter: self.program_.parameters_len() as u32,
            parameter_count: if with_action { 2 } else { 1 },
            result: if with_action {
                pointer
            } else {
                Type::scalar(TypeKind::Void)
            },
            boundary: Default::default(),
        };
        signature.boundary.unwind = if self.lowering_.exceptions() {
            CUM_DEFAULT
        } else {
            CUM_NO
        };
        let frame = Parameter {
            name: self.lowering_.intern_bytes(&b"frame"[..5])?,
            r#type: pointer,
            metadata: Default::default(),
        };
        self.program_.push_parameter(frame)?;
        if with_action {
            let action = Parameter {
                name: self.lowering_.intern_bytes(&b"action"[..6])?,
                r#type: Type::scalar(TypeKind::U32),
                metadata: Default::default(),
            };
            self.program_.push_parameter(action)?;
        }
        let signature = self.program_.add_signature(&signature)?;
        self.program_
            .declare_function(symbol, SymbolKind::FunctionDefinition, signature)?;
        self.program_
            .set_symbol_binding(symbol as usize, SBM_INTERNAL);
        Ok(symbol)
    }

    fn allocate_coroutine_frame(
        &self,
        facts: &'u CoroutineFacts,
        bytes: u64,
        location: u32,
    ) -> Result<Value, EmissionFailure> {
        let allocator = facts.allocate.get().must();
        let signature = allocator.base.r#type.get().must().canonical_type();
        let params = signature.param_list();
        let first = self.arguments_.len();
        let alloc_args = opt_child_slice_as_nodes(facts.allocation_arguments.as_slice());
        self.note_call_arguments(Some(allocator), alloc_args)?;
        let throwing = self.call_may_throw(Some(allocator))?;
        self.begin_call(throwing)?;
        let size = self.integer(AbiWordType(self.program_.target()), bytes)?;
        self.arguments_.push(size.value)?;
        for (idx, &arg) in alloc_args.iter().enumerate() {
            let ty = params.get(idx + 1).copied();
            self.push_argument(arg.must(), ty)?;
        }
        for (i, &ty) in params.iter().enumerate().skip(alloc_args.len() + 1) {
            self.push_default_argument(Some(allocator), i as u32, ty, location)?;
        }
        let result = self.allocation_result(allocator, first)?;
        self.end_call(throwing);
        Ok(result)
    }

    #[inline(never)]
    pub(super) fn free_coroutine_frame(
        &self,
        facts: &'u CoroutineFacts,
        allocation: Value,
        bytes: Value,
    ) -> Result<(), EmissionFailure> {
        let function = facts.deallocate.get().must();
        let first = self.arguments_.len();
        let throwing = self.call_may_throw(Some(function))?;
        self.begin_call(throwing)?;
        self.arguments_.push(allocation)?;
        if function
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .param_count()
            == 2
        {
            self.arguments_.push(bytes)?;
        }
        self.lowering_.demand(function, EntryVariant::Complete)?;
        let target = Value::symbol(self.lowering_.function_symbol(function)?);
        self.emit_call(
            Type::scalar(TypeKind::Void),
            target,
            first,
            kNoId,
            throwing,
            false,
        )?;
        self.end_call(throwing);
        Ok(())
    }

    fn bind_coroutine_storage(
        &self,
        entity: &'u Entity,
        address: Value,
    ) -> Result<(), EmissionFailure> {
        let binding = Local {
            slot: kNoId,
            reference: entity.r#type.get().must().is_reference(),
            captured: false,
            address,
            depth: self.cleanups_.len(),
        };
        let key = ptr::from_ref(entity).cast();
        let index = self.local_index_.find(key);
        if index != PointerMap::kMissing {
            self.locals_.set_at(index as usize, binding);
            return Ok(());
        }
        self.local_index_.set(key, self.locals_.len() as u32)?;
        self.locals_.push(binding)?;
        Ok(())
    }

    fn prepare_coroutine_result(
        &self,
        expression: Node<'u, Expr>,
        startup: Option<&mut CoroutineStartup<'u>>,
    ) -> Result<Value, EmissionFailure> {
        let first = self.cleanups_.len();
        let region = self.begin_full_expression(Some(expression), false, false)?;
        let mut value = Value::none();
        let result = self
            .function()
            .must()
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .element_type()
            .must();
        if let Some(shape) = result.unqualified_type().class_entity() {
            let mut destination = self.result_destination_.get();
            if destination.kind == ValueKind::None {
                value = Value::slot(self.generated_slot(SlotKind::Retobj, self.result_type_)?);
                let mut holder: Place = crate::compat::zeroed::zeroed();
                holder.storage = value;
                destination = self.address_of(&holder)?;
            }
            self.initialize_result(
                expression,
                expression.get().facts.get().must().conversion.borrow(),
                shape,
                destination,
                expression.location,
            )?;
            if let Some(startup) = startup {
                let storage = if value.is(ValueKind::Slot) {
                    value
                } else {
                    self.result_destination_.get()
                };
                self.remember_coroutine_object(startup, result, storage, 0)?;
            }
        } else if IsVoid(result) {
            self.discard(expression)?;
        } else if result.is_reference() {
            value = self.bind_reference(expression, result, ConversionContext::Return, false)?;
        } else {
            let operand = self.operand(expression, ConversionContext::Return)?;
            value = self.fit(&operand, result)?.value;
        }
        self.destroy_temporaries(first, true, None)?;
        self.end_full_expression(region)?;
        Ok(value)
    }

    pub(super) fn coroutine_place(
        &self,
        frame: Value,
        offset: u64,
    ) -> Result<Place, EmissionFailure> {
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = self.element_address(frame, offset, 1)?;
        Ok(place)
    }

    fn emit_coroutine_suspend(
        &self,
        r#await: &'u CoroutineAwait,
        frame: Value,
        state_offset: u64,
        state: u32,
        resumed: BlockId,
        suspended: BlockId,
    ) -> Result<Value, EmissionFailure> {
        let suspending = self.new_block(BlockKind::IfThen)?;
        let first = self.cleanups_.len();
        let ready_expr = r#await.ready.get().must();
        let ready_region = self.begin_full_expression(Some(ready_expr), false, false)?;
        let ready = self.truth(ready_expr)?;
        self.destroy_temporaries(first, true, None)?;
        self.end_full_expression(ready_region)?;
        self.branch(&ready, resumed, suspending)?;
        self.place(suspending)?;
        let state_type = Type::scalar(TypeKind::U32);
        let place = self.coroutine_place(frame, state_offset)?;
        let stored = self.integer(state_type, u64::from(state))?;
        self.store(state_type, &stored, &place)?;
        let transfer_expr = r#await.transfer.get();
        let call = transfer_expr.unwrap_or_else(|| r#await.suspend.get().must());
        let boolean =
            transfer_expr.is_none() && !IsVoid(call.get().facts.get().must().r#type.get().must());
        let region = self.begin_full_expression(Some(call), !boolean, false)?;
        let mut suspended_now: RValue = crate::compat::zeroed::zeroed();
        let mut transfer = Value::none();
        if transfer_expr.is_some() {
            transfer = self.rvalue(call)?.value;
        } else if boolean {
            suspended_now = self.truth(call)?;
        } else {
            self.discard(call)?;
        }
        self.destroy_temporaries(first, true, None)?;
        self.end_full_expression(region)?;
        if boolean {
            self.branch(&suspended_now, suspended, resumed)?;
        } else {
            self.jump(suspended)?;
        }
        Ok(transfer)
    }

    fn lower_coroutine_implicit_await(
        &self,
        r#await: &'u CoroutineAwait,
        mut body: ActiveCoroutineBody<'_>,
        r#final: bool,
    ) -> Result<(), EmissionFailure> {
        let first = self.cleanups_.len();
        let region = self.begin_full_expression(r#await.source.get(), true, false)?;
        let resume = self.suspend_coroutine(r#await, &mut body, r#final)?;
        if !r#final && self.lowering_.exceptions() {
            let byte = Type::scalar(TypeKind::U8);
            let (address, offset) = body.with_mut(&self.coroutine_body_, |b| {
                (b.address, b.initial_resumed_offset)
            });
            let place = self.coroutine_place(address, offset)?;
            let one = self.integer(byte, 1)?;
            self.store(byte, &one, &place)?;
        }
        self.discard(resume)?;
        self.destroy_temporaries(first, true, None)?;
        self.end_full_expression(region)
    }

    pub(super) fn lower_coroutine_await(
        &self,
        expression: Node<'u, Expr>,
    ) -> Result<Node<'u, Expr>, EmissionFailure> {
        let r#await = if self.coroutine_body_.is_null() {
            None
        } else {
            expression.get().facts.get().must().coroutine_await()
        };
        let Some(r#await) = r#await else {
            return Err(LoweringError::new(
                expression.location,
                c"a suspension requires a coroutine frame",
            )?
            .into());
        };
        let mut body = ActiveCoroutineBody::Slot;
        self.suspend_coroutine(r#await, &mut body, false)
    }

    fn suspend_coroutine(
        &self,
        r#await: &'u CoroutineAwait,
        body: &mut ActiveCoroutineBody<'_>,
        r#final: bool,
    ) -> Result<Node<'u, Expr>, EmissionFailure> {
        let awaiter = r#await.awaiter.get().must();
        let source = r#await.source.get().must();
        let storage = if awaiter.base.r#type.get().must().is_reference() {
            let pointer = self.program_.pointer_type();
            let referent = self.address(source)?;
            let mut slot: Place = crate::compat::zeroed::zeroed();
            slot.storage = Value::slot(self.generated_slot(SlotKind::Tmpref, pointer)?);
            self.store(
                pointer,
                &RValue {
                    value: referent,
                    r#type: pointer,
                },
                &slot,
            )?;
            self.address_of(&slot)?
        } else {
            self.temporary_object(source, false, SlotKind::Tmpobj)?
        };
        self.bind_coroutine_storage(&awaiter.base, storage)?;
        let resume = self.new_block(BlockKind::IfEnd)?;
        let destroy = self.new_block(BlockKind::IfElse)?;
        let exceptions = self.lowering_.exceptions();
        let suspended = if exceptions || r#await.transfer.get().is_some() {
            self.new_block(BlockKind::IfElse)?
        } else {
            body.with_mut(&self.coroutine_body_, |b| b.suspend)
        };
        let (state, address, state_offset) = body.with_mut(&self.coroutine_body_, |b| {
            let state = b.suspensions.len() as u32;
            vector::push(
                &mut b.suspensions,
                CoroutineSuspension {
                    resume: if r#final && !exceptions {
                        kNoId
                    } else {
                        resume
                    },
                    destroy,
                    suspended,
                    r#final,
                    transfer: Value::none(),
                },
            )?;
            Ok::<_, EmissionFailure>((state, b.address, b.state_offset))
        })?;
        let transfer =
            self.emit_coroutine_suspend(r#await, address, state_offset, state, resume, suspended)?;
        body.with_mut(&self.coroutine_body_, |b| {
            b.suspensions[state as usize].transfer = transfer;
        });
        if exceptions {
            self.place(suspended)?;
            let yes = self.integer(Type::scalar(TypeKind::I64), 1)?;
            self.branch(&yes, resume, destroy)?;
        } else if !transfer.is(ValueKind::None) {
            self.place(suspended)?;
            let mut ret = make_instruction(Opcode::Return, self.program_.pointer_type());
            ret.ops[0] = transfer;
            self.terminate(&ret)?;
        }
        self.place(destroy)?;
        self.destroy_cleanups(0, false, 0)?;
        let destroy_target = body.with_mut(&self.coroutine_body_, |b| b.destroy);
        self.jump(destroy_target)?;
        self.place(resume)?;
        if exceptions {
            self.move_expression_region_start();
        }
        Ok(r#await.resume.get().must())
    }

    fn dispatch_coroutine(
        &self,
        body: &CoroutineBody,
        invalid: BlockId,
        resume: bool,
    ) -> Result<(), EmissionFailure> {
        let word = Type::scalar(TypeKind::U32);
        let place = self.coroutine_place(body.address, body.state_offset)?;
        let state = self.load(word, &place)?;
        let mut cases = Vec::new();
        for (i, point) in body.suspensions.iter().enumerate() {
            let target = if resume { point.resume } else { point.destroy };
            if target == kNoId {
                continue;
            }
            let value = self.integer(word, i as u32 as u64)?.value;
            vector::push(&mut cases, value)?;
            vector::push(&mut cases, Value::block(target))?;
        }
        let mut select = make_instruction(Opcode::Switch, Type::scalar(TypeKind::Void));
        select.ops[0] = state.value;
        select.ops[1] = Value::block(invalid);
        select.extra_first = self.builder_.add_operands(&cases)?;
        select.extra_count = cases.len() as u32;
        self.terminate(&select)
    }

    #[inline(never)]
    pub(super) fn coroutine_return(
        &self,
        expr: Node<'u, CoroutineExpr>,
    ) -> Result<(), EmissionFailure> {
        if let Some(operand) = expr.get().operand.get()
            && let Some(facts) = operand.get().facts.get()
            && IsVoid(facts.r#type.get().must())
        {
            let first = self.cleanups_.len();
            let region = self.begin_full_expression(Some(operand), true, false)?;
            self.discard(operand)?;
            self.destroy_temporaries(first, true, None)?;
            self.end_full_expression(region)?;
        }
        self.coroutine_return_call(expr.get().base_.facts.get().must().replacement().must())
    }

    fn coroutine_return_call(&self, call: Node<'u, Expr>) -> Result<(), EmissionFailure> {
        let first = self.cleanups_.len();
        let region = self.begin_full_expression(Some(call), true, false)?;
        self.discard(call)?;
        self.destroy_temporaries(first, true, None)?;
        self.end_full_expression(region)?;
        self.destroy_cleanups(0, false, 0)?;
        self.jump(self.coroutine_final_suspend_.get())
    }

    fn lower_coroutine_actor(
        &self,
        symbol: SymbolId,
        frame: &mut CoroutineFrameLayout<'u>,
        facts: &'u CoroutineFacts,
        body: Node<'u, CompoundStmt>,
    ) -> Result<(), EmissionFailure> {
        let self_value = Value::temp(self.builder_.parameter(0));
        let word = Type::scalar(TypeKind::U32);
        let action = RValue {
            value: Value::temp(self.builder_.parameter(1)),
            r#type: word,
        };
        let pointer = self.program_.pointer_type();
        let location = body.base_.location;
        for parameter in &frame.parameters {
            let from = self.coroutine_place(self_value, parameter.offset)?;
            self.bind_coroutine_storage(parameter.entity.get(), from.storage)?;
            if facts
                .object
                .get()
                .is_some_and(|object| ptr::eq(parameter.entity.get(), &object.base))
            {
                self.this_slot_
                    .set(self.new_slot(self.lowering_.this_name(), pointer)?);
                let mut to: Place = crate::compat::zeroed::zeroed();
                to.storage = Value::slot(self.this_slot_.get());
                let value = self.load(pointer, &from)?;
                self.store(pointer, &value, &to)?;
            }
        }
        self.closure_captures()?;
        let promise = self.coroutine_place(self_value, frame.promise)?;
        self.bind_coroutine_storage(&facts.promise.get().must().base, promise.storage)?;

        let create = self.new_block(BlockKind::IfThen)?;
        let resume_or_destroy = self.new_block(BlockKind::IfElse)?;
        let resume_suspended = self.new_block(BlockKind::IfThen)?;
        let suspend = self.new_block(BlockKind::IfEnd)?;
        let destroy_suspended = self.new_block(BlockKind::IfElse)?;
        let destroy_frame = self.new_block(BlockKind::IfEnd)?;
        let invalid = self.new_block(BlockKind::IfElse)?;
        self.coroutine_final_suspend_
            .set(self.new_block(BlockKind::IfEnd)?);
        let context = CoroutineBody {
            resume_offset: frame.resume,
            state_offset: frame.state,
            initial_resumed_offset: frame.initial_resumed,
            address: self_value,
            suspend,
            destroy: destroy_frame,
            suspensions: Vec::new(),
        };

        let is_action = |expected: CoroutineAction| -> Result<RValue, EmissionFailure> {
            let expected = self.integer(word, expected as u32 as u64)?;
            self.compare(ComparePredicate::Eq, word, &action, &expected)
        };
        let starting = is_action(CoroutineAction::Start)?;
        self.branch(&starting, create, resume_or_destroy)?;
        self.place(resume_or_destroy)?;
        let exceptions = self.lowering_.exceptions();
        let resuming = is_action(CoroutineAction::Resume)?;
        self.branch(
            &resuming,
            if exceptions {
                invalid
            } else {
                resume_suspended
            },
            if exceptions {
                invalid
            } else {
                destroy_suspended
            },
        )?;

        self.place(create)?;
        let (actor_result, mut context) =
            self.coroutine_body_
                .with_frame_out(context, || -> Result<(), EmissionFailure> {
                    let enclosing = if exceptions {
                        self.begin_coroutine_try()?
                    } else {
                        usize::MAX
                    };
                    self.lower_coroutine_implicit_await(
                        facts.initial.get().must(),
                        ActiveCoroutineBody::Slot,
                        false,
                    )?;

                    let finish_body = || -> Result<(), EmissionFailure> {
                        if self.terminated_.get() {
                            return Ok(());
                        }
                        if let Some(return_void) = facts.return_void.node() {
                            self.coroutine_return_call(return_void)
                        } else {
                            self.terminate(&make_instruction(
                                Opcode::Unreachable,
                                self.result_type_,
                            ))
                        }
                    };
                    let function_try = self.function().must().body.borrow().must().try_block.get();
                    let source_enclosing = if let Some(try_block) = function_try {
                        self.begin_try(try_block)?
                    } else {
                        usize::MAX
                    };
                    {
                        let _lexical = LexicalScope::new(self, true)?;
                        for statement in body.get().items.iter() {
                            self.statement(statement)?;
                        }
                        finish_body()?;
                        self.leave_scope_block(0, body)?;
                    }
                    if function_try.is_some() {
                        self.end_try(source_enclosing, None)?;
                        finish_body()?;
                    }
                    if exceptions {
                        self.end_try(enclosing, Some(facts))?;
                        self.jump(self.coroutine_final_suspend_.get())?;
                    }
                    Ok(())
                });
        actor_result?;

        self.place(self.coroutine_final_suspend_.get())?;
        let place = self.coroutine_place(self_value, frame.resume)?;
        let zero = self.integer(pointer, 0)?;
        self.store(pointer, &zero, &place)?;
        self.lower_coroutine_implicit_await(
            facts.r#final.get().must(),
            ActiveCoroutineBody::Direct(&mut context),
            true,
        )?;
        self.jump(destroy_frame)?;

        let mut ret = make_instruction(Opcode::Return, pointer);
        ret.ops[0] = self.integer(pointer, 0)?.value;
        self.place(suspend)?;
        self.terminate(&ret)?;
        self.place(invalid)?;
        self.terminate(&make_instruction(Opcode::Unreachable, self.result_type_))?;

        self.place(destroy_frame)?;
        let promise_address = self.address_of(&promise)?;
        self.destroy(
            facts.promise.get().must().base.r#type.get().must(),
            promise_address,
            location,
            false,
        )?;
        for parameter in frame.parameters.iter().rev() {
            if parameter.r#type.unqualified_type().class_entity().is_some() {
                let place = self.coroutine_place(self_value, parameter.offset)?;
                self.destroy(parameter.r#type, place.storage, location, false)?;
            }
        }
        let allocation_place = self.coroutine_place(self_value, frame.raw_allocation)?;
        let allocation = self.load(pointer, &allocation_place)?.value;
        let size = self.builder_.integer(0)?;
        self.free_coroutine_frame(facts, allocation, size)?;
        self.terminate(&ret)?;
        self.place_late_blocks()?;
        self.builder_.with_attached_body(self.program_, || {
            self.lowering_.state_forward_boundaries(symbol)
        })?;
        if exceptions {
            reconnect_coroutine_exception_regions(
                symbol,
                self.program_,
                &self.builder_,
                &mut context,
            )?;
            self.builder_.with_body_mut(|function| {
                let last = function.blocks[resume_or_destroy as usize].last;
                let branch = &mut function.instructions[last as usize];
                branch.ops[1] = Value::block(resume_suspended);
                branch.ops[2] = Value::block(destroy_suspended);
            });
        }
        self.place(resume_suspended)?;
        self.dispatch_coroutine(&context, invalid, true)?;
        self.place(destroy_suspended)?;
        self.dispatch_coroutine(&context, invalid, false)?;
        relocate_coroutine_storage(self.program_, &self.builder_, frame)?;
        if self.program_.has_debug() {
            self.program_.with_debug_mut(|debug| {
                if (self.debug_function_ as usize) < debug.functions.len() {
                    debug.functions[self.debug_function_ as usize]
                        .locals
                        .clear();
                }
            });
        }
        let bytes = frame.allocation_bytes(self.lowering_)?;
        self.builder_.set_literal_low(size.index as usize, bytes);
        if !self.lowering_.streaming() {
            self.builder_.finish();
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn lower_coroutine(
        &self,
        facts: &'u CoroutineFacts,
        body: Node<'u, CompoundStmt>,
    ) -> Result<(), EmissionFailure> {
        let mut layout =
            CoroutineFrameLayout::new(self.lowering_, self.function(), facts, body.base_.location)?;
        let actor = self.coroutine_entry(b".actor", true)?;
        let resume = self.coroutine_entry(b".resume", false)?;
        let destroy_entry = self.coroutine_entry(b".destroy", false)?;
        let pointer = self.program_.pointer_type();
        let word = Type::scalar(TypeKind::U32);
        let void_type = Type::scalar(TypeKind::Void);
        let resume_detail = self.program_.symbol(resume as usize).detail;
        let resume_signature = self.program_.function_signature(resume_detail as usize);

        self.build_coroutine_entry(
            resume,
            CoroutineAction::Resume,
            actor,
            resume_signature,
            facts,
            (pointer, void_type),
        )?;
        self.build_coroutine_entry(
            destroy_entry,
            CoroutineAction::Destroy,
            actor,
            resume_signature,
            facts,
            (pointer, void_type),
        )?;
        {
            let worker_scope =
                FunctionLoweringScope::new(self.lowering_, actor, None, EntryVariant::Complete)?;
            let worker = worker_scope.lowering();
            worker.function_.set(self.function());
            worker.lower_coroutine_actor(actor, &mut layout, facts, body)?;
        }
        for entry in [actor, resume, destroy_entry] {
            self.lowering_.release_definition(entry)?;
            let counters = self.lowering_.counters_mut();
            #[cfg(not(feature = "telemetry-off"))]
            {
                counters
                    .functions
                    .set(counters.functions.get().wrapping_add(1));
            }
            #[cfg(feature = "telemetry-off")]
            {
                {
                    let mut counter = counters.functions.get();
                    counter.pre_increment();
                    counters.functions.set(counter);
                }
            }
        }

        let bytes = layout.allocation_bytes(self.lowering_)?;
        if let Some(object) = facts.object.get() {
            self.bind_coroutine_storage(&object.base, Value::slot(self.this_slot_.get()))?;
        }
        let allocation = self.allocate_coroutine_frame(facts, bytes, body.base_.location)?;
        let mut ret = make_instruction(Opcode::Return, self.result_type_);
        if let Some(failed_expr) = facts.return_on_allocation_failure.node() {
            let failed = self.new_block(BlockKind::IfThen)?;
            let allocated = self.new_block(BlockKind::IfElse)?;
            let zero = self.integer(pointer, 0)?;
            let test = self.compare(
                ComparePredicate::Eq,
                pointer,
                &RValue {
                    value: allocation,
                    r#type: pointer,
                },
                &zero,
            )?;
            self.branch(&test, failed, allocated)?;
            self.place(failed)?;
            ret.ops[0] = self.prepare_coroutine_result(failed_expr, None)?;
            self.terminate(&ret)?;
            self.place(allocated)?;
        }
        let mut frame = allocation;
        if layout.over_aligned(self.lowering_) {
            let address = AbiWordType(self.program_.target());
            let mask = layout.alignment() - 1;
            let base = self.copy(
                address,
                &RValue {
                    value: allocation,
                    r#type: pointer,
                },
            )?;
            let addend = self.integer(address, mask)?;
            let rounded = self.binary(BinaryOp::Add, address, &base, &addend, 0)?;
            let keep = self.integer(address, !mask)?;
            let aligned = self.binary(BinaryOp::And, address, &rounded, &keep, 0)?;
            frame = self.copy(pointer, &aligned)?.value;
        }
        let save_pointer = |offset, value| -> Result<(), EmissionFailure> {
            let place = self.coroutine_place(frame, offset)?;
            self.store(
                pointer,
                &RValue {
                    value,
                    r#type: pointer,
                },
                &place,
            )
        };
        save_pointer(layout.raw_allocation, allocation)?;
        save_pointer(layout.resume, Value::symbol(resume))?;
        save_pointer(layout.destroy, Value::symbol(destroy_entry))?;
        let mut startup = CoroutineStartup::default();
        if self.lowering_.exceptions() {
            let byte = Type::scalar(TypeKind::U8);
            let place = self.coroutine_place(frame, layout.initial_resumed)?;
            let zero = self.integer(byte, 0)?;
            self.store(byte, &zero, &place)?;
            startup.landing = self.new_block(BlockKind::ConstructionCleanup)?;
            startup.completed = self.generated_slot(SlotKind::Plain, word)?;
            let mut completed: Place = crate::compat::zeroed::zeroed();
            completed.storage = Value::slot(startup.completed);
            let zero = self.integer(word, 0)?;
            self.store(word, &zero, &completed)?;
            self.emit_marker(Opcode::EhCleanup, startup.landing)?;
        }

        let mut next_copy = 0;
        for parameter in &layout.parameters {
            let target = self.coroutine_place(frame, parameter.offset)?;
            let ty = parameter.r#type;
            if facts
                .object
                .get()
                .is_some_and(|object| ptr::eq(parameter.entity.get(), &object.base))
            {
                let mut source: Place = crate::compat::zeroed::zeroed();
                source.storage = Value::slot(self.this_slot_.get());
                let value = self.load(pointer, &source)?;
                self.store(pointer, &value, &target)?;
            } else if ty.unqualified_type().class_entity().is_some() {
                let selected = &facts.parameter_copies.as_slice()[next_copy];
                next_copy += 1;
                self.construct(
                    ty,
                    target.storage,
                    selected.initializer.get(),
                    selected.constructor.get(),
                    EntryVariant::Complete,
                    body.base_.location,
                )?;
                self.remember_coroutine_object(&mut startup, ty, Value::none(), parameter.offset)?;
            } else if ty.is_reference() {
                let incoming = self.variable_place(
                    Some(parameter.entity),
                    ty.element_type(),
                    body.base_.location,
                )?;
                let address = self.address_of(&incoming)?;
                self.store(
                    pointer,
                    &RValue {
                        value: address,
                        r#type: pointer,
                    },
                    &target,
                )?;
            } else {
                let storage = self.lowering_.storage_type(ty)?;
                let source =
                    self.variable_place(Some(parameter.entity), Some(ty), body.base_.location)?;
                let value = self.load(storage, &source)?;
                self.store(storage, &value, &target)?;
            }
            self.bind_coroutine_storage(parameter.entity.get(), target.storage)?;
        }

        let promise = self.coroutine_place(frame, layout.promise)?;
        let promise_entity = facts.promise.get().must();
        self.bind_coroutine_storage(&promise_entity.base, promise.storage)?;
        let promise_type = promise_entity.base.r#type.get().must();
        self.construct(
            promise_type,
            promise.storage,
            facts.promise_initializer.ref_node(),
            promise_entity.constructor.get(),
            EntryVariant::Complete,
            body.base_.location,
        )?;
        self.remember_coroutine_object(&mut startup, promise_type, Value::none(), layout.promise)?;
        ret.ops[0] =
            self.prepare_coroutine_result(facts.return_object.node().must(), Some(&mut startup))?;
        let first = self.arguments_.len();
        self.arguments_.push(frame)?;
        let start = self.integer(word, CoroutineAction::Start as u32 as u64)?;
        self.arguments_.push(start.value)?;
        let next = RValue {
            value: self.emit_call(
                pointer,
                Value::symbol(actor),
                first,
                kNoId,
                self.lowering_.exceptions(),
                false,
            )?,
            r#type: pointer,
        };
        if startup.landing != kNoId {
            self.emit_marker(Opcode::EhEnd, kNoId)?;
        }
        if facts.resume_transfer.get() || facts.initial.get().must().transfer.get().is_some() {
            self.transfer_resumed_coroutine(pointer, void_type, next, resume_signature)?;
        }
        self.terminate(&ret)?;
        self.unwind_coroutine_startup(&startup, &layout, frame, bytes, |size| {
            self.free_coroutine_frame(facts, allocation, size)
        })?;
        self.place_late_blocks()?;
        self.place_terminate_landing()?;
        if !self.lowering_.streaming() {
            self.builder_.finish();
        }
        Ok(())
    }

    fn transfer_resumed_coroutine(
        &self,
        pointer: Type,
        void_type: Type,
        next: RValue,
        resume_signature: u32,
    ) -> Result<(), EmissionFailure> {
        let transfer = self.new_block(BlockKind::IfThen)?;
        let done = self.new_block(BlockKind::IfEnd)?;
        let zero = self.integer(pointer, 0)?;
        let test = self.compare(ComparePredicate::Ne, pointer, &next, &zero)?;
        self.branch(&test, transfer, done)?;
        self.place(transfer)?;
        let target_place = self.coroutine_place(next.value, 0)?;
        let target = self.load(pointer, &target_place)?.value;
        let next_argument = self.arguments_.len();
        self.arguments_.push(next.value)?;
        self.emit_call(
            void_type,
            target,
            next_argument,
            resume_signature,
            self.lowering_.exceptions(),
            false,
        )?;
        self.jump(done)?;
        self.place(done)?;

        Ok(())
    }

    fn build_coroutine_entry(
        &self,
        entry: u32,
        action: CoroutineAction,
        actor: u32,
        resume_signature: u32,
        facts: &'u CoroutineFacts,
        (pointer, void_type): (Type, Type),
    ) -> Result<(), EmissionFailure> {
        self.program_
            .with_temporary_builder(entry, |thunk| -> Result<(), EmissionFailure> {
                let start = thunk.add_block(self.lowering_.entry_name(), BlockKind::Plain)?;
                thunk.place_block(start)?;
                thunk.set_insertion_block(start);
                let args = [
                    Value::temp(thunk.parameter(0)),
                    thunk.integer(action as u32 as i64)?,
                ];
                let next =
                    Value::temp(thunk.call(pointer, Value::symbol(actor), &args, kNoId, 0, 0)?);
                if action == CoroutineAction::Resume && facts.resume_transfer.get() {
                    let transfer = thunk.add_block(0, BlockKind::IfThen)?;
                    let done = thunk.add_block(0, BlockKind::IfEnd)?;
                    let boolean = Type::scalar(TypeKind::I64);
                    let mut nonnull = make_instruction(Opcode::Compare, pointer);
                    nonnull.sub = ComparePredicate::Ne.0;
                    nonnull.ops[0] = next;
                    nonnull.ops[1] = thunk.integer(0)?;
                    let condition = thunk.append_value(nonnull, boolean, 0)?;
                    thunk.branch(Value::temp(condition), transfer, done)?;
                    thunk.place_block(transfer)?;
                    thunk.set_insertion_block(transfer);
                    let target = Value::temp(thunk.load(pointer, next, 0)?);
                    thunk.call(
                        void_type,
                        target,
                        std::slice::from_ref(&next),
                        resume_signature,
                        0,
                        0,
                    )?;
                    let last = thunk.last_instruction(transfer);
                    thunk.body_mut().instructions[last as usize].sub = kTailCall;
                    thunk.ret(void_type, Value::none())?;
                    thunk.place_block(done)?;
                    thunk.set_insertion_block(done);
                }
                thunk.ret(void_type, Value::none())?;
                if !self.lowering_.streaming() {
                    thunk.finish();
                }
                Ok(())
            })
    }

    #[inline(never)]
    pub(super) fn lower_coroutine_invoker(
        &self,
        call: &'u FunctionEntity,
    ) -> Result<(), EmissionFailure> {
        let first = self.arguments_.len();
        let mut parameter = 0;
        if self.lowering_.indirect_result_function(call)? {
            self.arguments_
                .push(Value::temp(self.builder_.parameter(parameter)))?;
            parameter += 1;
        }
        let closure = self.lowering_.storage_type(
            call.base
                .owner
                .get()
                .must()
                .entity
                .get()
                .must()
                .r#type
                .get()
                .must(),
        )?;
        let mut object: Place = crate::compat::zeroed::zeroed();
        object.storage = Value::slot(self.generated_slot(SlotKind::Plain, closure)?);
        let receiver = self.address_of(&object)?;
        self.arguments_.push(receiver)?;
        let parameter_count = self.builder_.parameter_count();
        while parameter < parameter_count {
            self.arguments_
                .push(Value::temp(self.builder_.parameter(parameter)))?;
            parameter += 1;
        }
        let mut signature = kNoId;
        let target = self.member_callee(call, receiver, false, &mut signature)?;
        let throws = self.call_may_throw(Some(call))?;
        let result = self.emit_call(self.result_type_, target, first, signature, throws, false)?;
        let mut ret = make_instruction(Opcode::Return, self.result_type_);
        if self.result_type_.kind() != TypeKind::Void {
            ret.ops[0] = result;
        }
        self.terminate(&ret)?;
        if !self.lowering_.streaming() {
            self.builder_.finish();
        }
        Ok(())
    }
}
