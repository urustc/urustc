//! Source-order translation of dev/src/lower/cleanup_lowering.cpp.
#![forbid(unsafe_code)]
use super::ast_declarations_h::{Decl, SimpleDecl};
use super::ast_expressions_h::{
    BinaryExpr, BracedInitList, CallExpr, CastExpr, ConditionalExpr, DeleteExpr, Expr, ExprKind,
    FunctionalCastExpr, MemberExpr, NewExpr, ParenExpr, SubscriptExpr, TypeTraitExpr, UnaryExpr,
};
use super::ast_statements_h::*;
use super::ast_types_h::{Initializer, InitializerKind};
use super::conversions_h::{ClassOf, ClassOfRef};
use super::entity_records_h::{EntityKind, VariableEntity};
use super::expression_facts_h::*;
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{
    ArrayBase, CallTemporaries, ChainAction, ChainBlock, ChainKind, Cleanup, ElementHandler,
    ElementKey, ElementScope, ElementSlot, FunctionLowering, HiddenBase, ThrowScanItem,
};
use super::function_records_h::{FunctionEntity, Intrinsic};
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::BlockKind;
use super::lowir_types_h::{Opcode, Type, TypeKind, ValueKind};
use super::pointer_map_h::PointerMap;
use super::semantic_types_h::{Type as SemanticType, TypeKind as SemanticKind};
use super::token_kind_h::TokenKind;
use super::vtable_records_h::VirtualBaseCount;
use crate::compat::node::{Must as _, Node, RefNode};
use crate::compat::vector;

fn array_copy_source<'u>(initializer: &'u Initializer) -> Option<Node<'u, Expr>> {
    if initializer.kind == InitializerKind::Parenthesized {
        return initializer.arguments.get(0).must().get();
    }
    let source = initializer.expression.get().must();
    if source.kind == ExprKind::BracedInit {
        source
            .cast::<BracedInitList>()
            .get()
            .elements
            .get(0)
            .must()
            .get()
    } else {
        Some(source)
    }
}

fn CoroutineEvaluations<'u>(
    expression: Node<'u, super::ast_expressions_h::CoroutineExpr>,
    facts: Option<&'u ExprFacts>,
    work: &crate::compat::reentrant::Slot<Vec<ThrowScanItem<'u>>>,
) -> Result<(), crate::compat::BadAlloc> {
    let Some(facts) = facts else {
        return Ok(());
    };
    if expression.operation == TokenKind::KW_CO_RETURN {
        if let Some(operand) = expression.get().operand.get()
            && let Some(op_facts) = operand.get().facts.get()
            && super::conversions_h::IsVoid(op_facts.r#type.get().must())
        {
            crate::compat::cpp_try!(work.push(ThrowScanItem::Expr(Some(operand))));
        }
        crate::compat::cpp_try!(work.push(ThrowScanItem::Expr(facts.replacement())));
        return Ok(());
    }
    let Some(r#await) = facts.coroutine_await() else {
        return Ok(());
    };
    crate::compat::cpp_try!(work.push(ThrowScanItem::Expr(r#await.resume.get())));
    let suspend = r#await.transfer.get().or_else(|| r#await.suspend.get());
    crate::compat::cpp_try!(work.push(ThrowScanItem::Expr(suspend)));
    crate::compat::cpp_try!(work.push(ThrowScanItem::Expr(r#await.ready.get())));
    work.push(ThrowScanItem::Expr(r#await.source.get()))
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn emit_marker(&self, op: Opcode, target: BlockId) -> Result<(), EmissionFailure> {
        let mut inst = make_instruction(op, Type::scalar(TypeKind::Void));
        if target != kNoId {
            inst.ops[0] = Value::block(target);
        }
        crate::compat::cpp_try!(self.emit(&inst));
        self.markers_.set(self.markers_.get().wrapping_add(1));
        Ok(())
    }

    #[inline(never)]
    pub fn paused_call_region(&self, op: Opcode) -> Result<(), EmissionFailure> {
        if (op != Opcode::Branch && op != Opcode::Jump)
            || !self.region_segment_.get()
            || self.region_open_.get()
            || !self.full_expression_.get()
            || self.explicit_regions_.get() != 0
            || self.static_initializer_.get()
            || self.tracked_region()
            || self.terminated_.get()
            || self.chain_empty()
        {
            return Ok(());
        }
        let block = self.builder_.insertion_block();
        for at in 0..self.call_marks_.len() {
            let mark = self.call_marks_.at(at);
            if mark.block != block
                || mark.declared
                || mark.regioned
                || mark.depth != self.cleanups_.len()
            {
                continue;
            }
            let marked = self.builder_.with_body(|body| {
                let mut marked = false;
                let mut i = if mark.after == kNoId {
                    body.blocks[block as usize].first
                } else {
                    body.instructions[mark.after as usize].next
                };
                while i != kNoId && !marked {
                    let op = body.instructions[i as usize].op;
                    marked = op == Opcode::EhTry || op == Opcode::EhEnd || op == Opcode::EhCleanup;
                    i = body.instructions[i as usize].next;
                }
                marked
            });
            if marked {
                return Ok(());
            }
            let entry = if self.eh_contexts_.is_empty() {
                crate::compat::cpp_try!(self.unwind_entry(self.cleanups_.len()))
            } else {
                crate::compat::cpp_try!(self.region_landing(self.cleanups_.len()))
            };
            let mut inst = make_instruction(Opcode::EhTry, Type::scalar(TypeKind::Void));
            inst.ops[0] = Value::block(entry);
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.lowering_
                    .counters_
                    .instructions
                    .set(self.lowering_.counters_.instructions.get().wrapping_add(1));
            }
            #[cfg(feature = "telemetry-off")]
            {
                let mut counter = self.lowering_.counters_.instructions.get();
                counter.pre_increment();
                self.lowering_.counters_.instructions.set(counter);
            }
            crate::compat::cpp_try!(self.builder_.insert_after(mark.block, mark.after, inst));
            self.region_open_.set(true);
            self.eager_pending_.set(false);
            self.region_depth_.set(self.cleanups_.len());
            self.region_entry_.set(entry);
            self.regions_opened_
                .set(self.regions_opened_.get().wrapping_add(1));
            self.open_serial_.set(self.regions_opened_.get());
            for at in 0..self.call_marks_.len() {
                let mut paused = self.call_marks_.at(at);
                paused.regioned = paused.regioned || paused.block == block;
                self.call_marks_.set_at(at, paused);
            }
            return Ok(());
        }
        Ok(())
    }

    #[inline(never)]
    pub fn close_region(&self) -> Result<(), EmissionFailure> {
        self.eager_pending_.set(false);
        self.stale_region_.set(false);
        if !self.region_open_.get() {
            return Ok(());
        }
        self.region_open_.set(false);
        if self.drop_empty_region() {
            self.dropped_chains_.set(self.chain_blocks_.len());
        } else {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
            let reused = self.dropped_chains_.get() != 0
                && self.chain_blocks_.len() == self.dropped_chains_.get();
            self.dropped_chains_.set(0);
            if !self.chain_blocks_.is_empty() && !reused && !self.defer_landings_.get() {
                let next = crate::compat::cpp_try!(self.new_block(self.region_end_kind_.get()));
                crate::compat::cpp_try!(self.jump(next));
                crate::compat::cpp_try!(self.place_chain_blocks());
                crate::compat::cpp_try!(self.place(next));
            }
        }
        if self.construction_.get() && !self.full_expression_.get() && !self.terminated_.get() {
            let stored = self.builder_.insertion_block();
            self.construction_block_.set(stored);
            let stored = self
                .builder_
                .last_instruction(self.construction_block_.get());
            self.construction_after_.set(stored);
        }
        if self.full_expression_.get() && !self.terminated_.get() {
            let block = self.builder_.insertion_block();
            for at in 0..self.call_marks_.len() {
                let mut mark = self.call_marks_.at(at);
                if mark.block == block {
                    mark.after = self.builder_.last_instruction(block);
                    self.call_marks_.set_at(at, mark);
                }
            }
        }
        Ok(())
    }

    pub fn drop_empty_region(&self) -> bool {
        if self.terminated_.get() || self.tracked_.get().active {
            return false;
        }
        let block = self.builder_.insertion_block();
        let entry = self.region_entry_.get();
        let Some((last, previous)) = self.builder_.with_body_mut(|body| {
            let last = body.blocks[block as usize].last;
            if last == kNoId
                || body.instructions[last as usize].op != Opcode::EhTry
                || !body.instructions[last as usize].ops[0].is(ValueKind::Block)
                || body.instructions[last as usize].ops[0].index != entry
            {
                return None;
            }
            let mut previous = kNoId;
            let mut i = body.blocks[block as usize].first;
            while i != last {
                previous = i;
                i = body.instructions[i as usize].next;
            }
            if previous == kNoId {
                body.blocks[block as usize].first = kNoId;
            } else {
                body.instructions[previous as usize].next = kNoId;
            }
            body.blocks[block as usize].last = previous;
            Some((last, previous))
        }) else {
            return false;
        };
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.lowering_
                .counters_
                .instructions
                .set(self.lowering_.counters_.instructions.get().wrapping_sub(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            let mut counter = self.lowering_.counters_.instructions.get();
            counter.pre_decrement();
            self.lowering_.counters_.instructions.set(counter);
        }
        for slot in [
            &self.declared_start_after_,
            &self.guard_after_,
            &self.construction_after_,
            &self.segment_after_,
        ] {
            if slot.get() == last {
                slot.set(previous);
            }
        }
        let mut tracked = self.tracked_.get();
        if tracked.after == last {
            tracked.after = previous;
        }
        if tracked.first_reset == last {
            tracked.first_reset = previous;
        }
        self.tracked_.set(tracked);
        for at in 0..self.call_marks_.len() {
            let mut mark = self.call_marks_.at(at);
            if mark.after == last {
                mark.after = previous;
                self.call_marks_.set_at(at, mark);
            }
        }
        true
    }

    pub fn place_chain_blocks(&self) -> Result<(), EmissionFailure> {
        while !self.chain_blocks_.is_empty() {
            let mut blocks = Vec::new();
            self.chain_spare_.swap(&mut blocks);
            self.chain_blocks_.swap(&mut blocks);
            crate::compat::cpp_try!(self.place_blocks(&blocks));
            blocks.clear();
            if self.chain_spare_.capacity() < blocks.capacity() {
                self.chain_spare_.swap(&mut blocks);
            }
        }
        Ok(())
    }

    #[inline(never)]
    pub fn place_terminates(&self) -> Result<(), EmissionFailure> {
        let mut blocks = Vec::new();
        self.pending_terminates_.swap(&mut blocks);
        let pointer = self.program_.pointer_type();
        for made in &blocks {
            crate::compat::cpp_try!(self.builder_.place_block(made.block));
            self.builder_.set_insertion_block(made.block);
            self.terminated_.set(false);
            let mut catch_all = make_instruction(Opcode::EhCatchAll, Type::scalar(TypeKind::Void));
            catch_all.immediate = made.selector as i64;
            catch_all.flags |= super::lowir_types_h::IF_SELECTOR.0;
            crate::compat::cpp_try!(self.emit(&catch_all));
            let exception = crate::compat::cpp_try!(
                self.emit_value(make_instruction(Opcode::Exception, pointer), pointer)
            );
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.lowering_
                    .counters_
                    .instructions
                    .set(self.lowering_.counters_.instructions.get().wrapping_add(1));
            }
            #[cfg(feature = "telemetry-off")]
            {
                let mut counter = self.lowering_.counters_.instructions.get();
                counter.pre_increment();
                self.lowering_.counters_.instructions.set(counter);
            }
            let target = crate::compat::cpp_try!(self.lowering_.terminate_helper());
            crate::compat::cpp_try!(self.builder_.call(
                Type::scalar(TypeKind::Void),
                Value::symbol(target),
                std::slice::from_ref(&exception),
                kNoId,
                0,
                0,
            ));
            crate::compat::cpp_try!(self.terminate(&make_instruction(
                Opcode::Unreachable,
                Type::scalar(TypeKind::Void),
            )));
        }
        Ok(())
    }

    #[inline(never)]
    pub fn place_blocks(&self, blocks: &[ChainBlock<'u>]) -> Result<(), EmissionFailure> {
        self.explicit_regions_
            .set(self.explicit_regions_.get().wrapping_add(1));
        for block in blocks {
            crate::compat::cpp_try!(self.place(block.block));
            if block.action != ChainAction::None {
                crate::compat::cpp_try!(self.place_eh_block(block));
                continue;
            }
            if !block.terminal {
                crate::compat::cpp_try!(self.destroy_local(
                    &block.cleanup,
                    block.below,
                    block.unwinding
                ));
                crate::compat::cpp_try!(self.jump(block.tail));
                continue;
            }
            if block.unwinding {
                crate::compat::cpp_try!(self.emit_resume(true));
                continue;
            }
            let mut inst = make_instruction(Opcode::Return, self.result_type_);
            if !self.result_type_.is_void() {
                inst.ops[0] = Value::slot(self.return_slot_.get());
            }
            crate::compat::cpp_try!(self.terminate(&inst));
        }
        self.explicit_regions_
            .set(self.explicit_regions_.get().wrapping_sub(1));
        Ok(())
    }

    pub fn emit_resume(&self, outside_tries: bool) -> Result<(), EmissionFailure> {
        if !self.lowering_.object_mode()
            || self.terminate_landing_.get() == kNoId
            || self.unexpected_specification_.get().is_some()
            || (!outside_tries && self.innermost_try().is_some())
        {
            crate::compat::cpp_try!(self.terminate(&make_instruction(
                Opcode::Resume,
                Type::scalar(TypeKind::Void),
            )));
            return Ok(());
        }
        self.emit_terminate()
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn place_late_blocks(&self) -> Result<(), EmissionFailure> {
        let mut blocks = Vec::new();
        self.late_blocks_.swap(&mut blocks);
        crate::compat::cpp_try!(self.place_blocks(&blocks));
        if !self.pending_terminates_.is_empty() && self.terminated_.get() {
            crate::compat::cpp_try!(self.place_terminates());
        }
        Ok(())
    }

    pub fn cleanup_terminate(&self, mut shared: bool) -> Result<BlockId, EmissionFailure> {
        shared = shared
            && !self.lowering_.object_mode()
            && self.program_.exception_abi() != super::lowir_model_h::ExceptionAbi::Cxx;
        if shared && self.lexical_terminate_.get() != kNoId {
            return Ok(self.lexical_terminate_.get());
        }
        let block = crate::compat::cpp_try!(self.new_block(BlockKind::LexicalCleanupTerminate));
        // C++ increments the selector while forming the push argument: retain
        // that mutation even if vector growth fails.
        self.selector_count_
            .set(self.selector_count_.get().wrapping_add(1));
        crate::compat::cpp_try!(self.pending_terminates_.push(
            super::function_lowering_h::TerminateBlock {
                block,
                selector: self.selector_count_.get(),
            },
        ));
        if shared {
            self.lexical_terminate_.set(block);
        }
        crate::compat::cpp_try!(self.lowering_.terminate_helper());
        Ok(block)
    }

    #[inline(never)]
    pub fn emit_terminate(&self) -> Result<(), EmissionFailure> {
        let pointer = self.program_.pointer_type();
        let mut catch_all = make_instruction(Opcode::EhCatchAll, Type::scalar(TypeKind::Void));
        catch_all.immediate = 1;
        catch_all.flags |= super::lowir_types_h::IF_SELECTOR.0;
        crate::compat::cpp_try!(self.emit(&catch_all));
        if self.exception_slot_.get() == kNoId {
            let stored = crate::compat::cpp_try!(self.generated_slot(
                super::lowir_local_kinds_h::SlotKind::FunctionException,
                pointer,
            ));
            self.exception_slot_.set(stored);
        }
        let mut slot: super::function_lowering_h::Place = crate::compat::zeroed::zeroed();
        slot.storage = Value::slot(self.exception_slot_.get());
        let exception = super::function_lowering_h::RValue {
            value: crate::compat::cpp_try!(
                self.emit_value(make_instruction(Opcode::Exception, pointer), pointer)
            ),
            r#type: pointer,
        };
        crate::compat::cpp_try!(self.store(pointer, &exception, &slot));
        let argument = crate::compat::cpp_try!(self.load(pointer, &slot)).value;
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.lowering_
                .counters_
                .instructions
                .set(self.lowering_.counters_.instructions.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            let mut counter = self.lowering_.counters_.instructions.get();
            counter.pre_increment();
            self.lowering_.counters_.instructions.set(counter);
        }
        let target = crate::compat::cpp_try!(self.lowering_.terminate_helper());
        crate::compat::cpp_try!(self.builder_.call(
            Type::scalar(TypeKind::Void),
            Value::symbol(target),
            std::slice::from_ref(&argument),
            kNoId,
            0,
            0,
        ));
        self.guard_returns_.set(false);
        crate::compat::cpp_try!(self.zero_return(true));
        self.guard_returns_.set(true);
        Ok(())
    }

    #[inline(never)]
    pub fn zero_result(&self) -> Result<Value, EmissionFailure> {
        if self.result_type_.is_float() {
            let bits = crate::compat::cpp_try!(super::lowir_literals_h::float_literal(
                self.result_type_.kind(),
                crate::compat::long_double::LongDouble::from_words(0, 0),
            ));
            return Ok(crate::compat::cpp_try!(self.floating(self.result_type_, &bits)).value);
        }
        Ok(crate::compat::cpp_try!(self.integer(self.result_type_, 0)).value)
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn chain_terminal_kind(kind: ChainKind) -> BlockKind {
        if kind == ChainKind::Return {
            BlockKind::ReturnCleanupTerminal
        } else if kind == ChainKind::Conditional {
            BlockKind::ConditionalCleanupResume
        } else {
            BlockKind::CleanupResume
        }
    }

    pub fn unwind_block_kind(cleanup: &Cleanup<'u>) -> BlockKind {
        if cleanup.member || cleanup.counted || cleanup.deallocator.is_some() {
            return BlockKind::ConstructionCleanup;
        }
        if cleanup.guarded {
            BlockKind::ConditionalCleanupDispatch
        } else {
            BlockKind::CleanupAction
        }
    }

    #[inline(never)]
    pub fn chain_entry(
        &self,
        kind: ChainKind,
        terminal: Option<&mut BlockId>,
        count: usize,
    ) -> Result<BlockId, EmissionFailure> {
        fn owner_terminal<'r, 'p, 'a, 'u>(
            owner: &'r FunctionLowering<'p, 'a, 'u>,
            kind: ChainKind,
        ) -> &'r crate::compat::reentrant::Slot<BlockId> {
            match kind {
                ChainKind::Unwind => &owner.resume_block_,
                ChainKind::Conditional => &owner.conditional_resume_,
                ChainKind::Return => &owner.return_terminal_,
            }
        }
        let unwinding = kind != ChainKind::Return;
        let mut terminal_block = match terminal.as_deref() {
            Some(slot) => *slot,
            None => owner_terminal(self, kind).get(),
        };
        if terminal_block == kNoId {
            terminal_block =
                crate::compat::cpp_try!(self.new_block(Self::chain_terminal_kind(kind)));
            match terminal {
                Some(slot) => *slot = terminal_block,
                None => owner_terminal(self, kind).set(terminal_block),
            }
            let mut block: ChainBlock<'u> = crate::compat::zeroed::zeroed();
            block.block = terminal_block;
            block.terminal = true;
            block.unwinding = unwinding;
            block.cleanup.unwind = kNoId;
            block.cleanup.shared_return = kNoId;
            block.cleanup.conditional = kNoId;
            block.tail = kNoId;
            block.below = kNoId;
            crate::compat::cpp_try!(
                if kind == ChainKind::Conditional {
                    &self.late_blocks_
                } else {
                    &self.chain_blocks_
                }
                .push(block)
            );
        }
        fn node<'r, 'u>(cleanup: &'r mut Cleanup<'u>, kind: ChainKind) -> &'r mut BlockId {
            match kind {
                ChainKind::Unwind => &mut cleanup.unwind,
                ChainKind::Conditional => &mut cleanup.conditional,
                ChainKind::Return => &mut cleanup.shared_return,
            }
        }
        fn node_of(cleanup: Cleanup<'_>, kind: ChainKind) -> BlockId {
            match kind {
                ChainKind::Unwind => cleanup.unwind,
                ChainKind::Conditional => cleanup.conditional,
                ChainKind::Return => cleanup.shared_return,
            }
        }
        let floor = if kind != ChainKind::Unwind {
            0
        } else {
            self.segment_floor_.get().min(count)
        };
        let mut first = count;
        while first > floor && node_of(self.cleanups_.at(first - 1), kind) == kNoId {
            first -= 1;
        }
        let mut tail = if first == floor {
            terminal_block
        } else {
            node_of(self.cleanups_.at(first - 1), kind)
        };
        let made = if kind == ChainKind::Conditional {
            self.late_blocks_.len()
        } else {
            self.chain_blocks_.len()
        };
        for i in first..count {
            if !unwinding && self.cleanups_.at(i).result {
                self.cleanups_.update_at(i, |element| {
                    *node(element, kind) = tail;
                });
                continue;
            }
            let block = crate::compat::cpp_try!(self.new_block(if kind == ChainKind::Return {
                BlockKind::ReturnCleanupAction
            } else if kind == ChainKind::Conditional {
                BlockKind::ConditionalCleanupDispatch
            } else {
                Self::unwind_block_kind(&self.cleanups_.at(i))
            }));
            let below = if unwinding {
                kNoId
            } else {
                crate::compat::cpp_try!(self.destruction_handler(i, usize::MAX))
            };
            let mut pending: ChainBlock<'u> = crate::compat::zeroed::zeroed();
            pending.block = block;
            pending.unwinding = unwinding;
            pending.cleanup = self.cleanups_.at(i);
            pending.tail = tail;
            pending.below = below;
            crate::compat::cpp_try!(
                if kind == ChainKind::Conditional {
                    &self.late_blocks_
                } else {
                    &self.chain_blocks_
                }
                .push(pending)
            );
            self.cleanups_.update_at(i, |element| {
                *node(element, kind) = block;
            });
            tail = block;
        }
        if self.tracked_.get().active
            && self.tracked_.get().construction
            && kind == ChainKind::Unwind
        {
            self.chain_blocks_.reverse_tail(made);
        }
        Ok(tail)
    }

    #[inline(never)]
    pub fn unwind_entry(&self, count: usize) -> Result<BlockId, EmissionFailure> {
        if self.body_unwind_target() != kNoId {
            let mut terminal = crate::compat::cpp_try!(self.body_terminal(1));
            let entry = crate::compat::cpp_try!(self.chain_entry(
                if count > 8 {
                    ChainKind::Conditional
                } else {
                    ChainKind::Unwind
                },
                Some(&mut terminal),
                count,
            ));
            if self.landing_dispatch_.len() <= entry as usize {
                crate::compat::cpp_try!(
                    self.landing_dispatch_
                        .resize(entry.wrapping_add(1) as usize, 0)
                );
            }
            if self.landing_dispatch_.at(entry as usize) == 0 {
                let mut dispatch: ChainBlock<'u> = crate::compat::zeroed::zeroed();
                dispatch.block =
                    crate::compat::cpp_try!(self.new_block(BlockKind::CallUnwindDispatch));
                dispatch.unwinding = true;
                dispatch.action = ChainAction::Dispatch;
                dispatch.tail = entry;
                crate::compat::cpp_try!(self.chain_blocks_.push(dispatch));
                let stored = dispatch.block.wrapping_add(1);
                self.landing_dispatch_.set_at(entry as usize, stored);
            }
            return Ok(self.landing_dispatch_.at(entry as usize) - 1);
        }
        if count > 8 {
            self.chain_entry(ChainKind::Conditional, None, count)
        } else {
            self.chain_entry(ChainKind::Unwind, None, count)
        }
    }

    pub fn return_entry(&self) -> Result<BlockId, EmissionFailure> {
        if !self.eh_contexts_.is_empty() {
            return Ok(crate::compat::cpp_try!(self.context_return_entry()));
        }
        self.chain_entry(ChainKind::Return, None, self.cleanups_.len())
    }

    pub(super) fn cleanup_destructor_may_throw(
        &self,
        depth: usize,
    ) -> Result<bool, EmissionFailure> {
        self.destructor_may_throw(self.cleanups_.at(depth).object_type())
    }

    pub fn destructor_may_throw(&self, ty: &'u SemanticType) -> Result<bool, EmissionFailure> {
        Ok(Self::needs_destruction(ty)
            && crate::compat::cpp_try!(
                self.call_may_throw(Self::object_class(ty).must().destructor.get())
            ))
    }

    pub fn call_may_throw(
        &self,
        function: Option<&'u FunctionEntity>,
    ) -> Result<bool, EmissionFailure> {
        Ok(self.lowering_.exceptions()
            && if let Some(function) = function {
                function.builtin.get() == super::function_records_h::BuiltinFunction::None
                    && ((self.hidden_eh_.get() && !function.destructor.get())
                        || !crate::compat::cpp_try!(self.lowering_.function_nothrow(function)))
            } else {
                false
            })
    }

    pub fn destruction_handler(
        &self,
        depth: usize,
        contexts: usize,
    ) -> Result<BlockId, EmissionFailure> {
        if (depth == 0 && !self.returning_result_.get())
            || !crate::compat::cpp_try!(
                self.destructor_may_throw(self.cleanups_.at(depth).object_type())
            )
        {
            return Ok(kNoId);
        }
        if contexts >= self.eh_contexts_.len() {
            return if self.returning_result_.get() {
                self.result_landing(depth)
            } else if self.eh_contexts_.is_empty() {
                self.unwind_entry(depth)
            } else {
                self.region_landing(depth)
            };
        }
        let mut inner = Vec::new();
        crate::compat::cpp_try!(self.eh_contexts_.copy_tail_to(contexts, &mut inner));
        let innermost = self.innermost_try_.get();
        self.eh_contexts_.truncate(contexts);
        self.innermost_try_.set(usize::MAX);
        let mut c = contexts;
        loop {
            let previous = c;
            c = c.wrapping_sub(1);
            if !(previous > 0 && self.innermost_try_.get() == usize::MAX) {
                break;
            }
            if self.eh_contexts_.at(c).is_try {
                self.innermost_try_.set(c);
            }
        }
        let entry = if self.returning_result_.get() {
            crate::compat::cpp_try!(self.result_landing(depth))
        } else if self.eh_contexts_.is_empty() {
            crate::compat::cpp_try!(self.unwind_entry(depth))
        } else {
            crate::compat::cpp_try!(self.region_landing(depth))
        };
        crate::compat::cpp_try!(self.eh_contexts_.insert_copy(&inner));
        self.innermost_try_.set(innermost);
        Ok(entry)
    }
}

fn WithoutParentheses<'a>(mut expr: Node<'a, Expr>) -> Node<'a, Expr> {
    loop {
        if let Some(paren) = expr.downcast::<ParenExpr>() {
            expr = paren.get().inner.get();
        } else if expr.kind == ExprKind::Binary
            && let Some(facts) = expr.get().facts.get()
            && facts.flags() & (kRewrittenComparison | kUserConverted | kImmediateValue)
                == kRewrittenComparison
        {
            expr = facts.replacement().must();
        } else {
            break;
        }
    }
    expr
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn destroyed_temporary(ty: &SemanticType) -> bool {
        Self::needs_destruction(ty)
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub(super) fn CallResult(e: Node<'u, Expr>, facts: &'u ExprFacts) -> bool {
        if facts.flags() & (kOperatorCall | kUserLiteral) != 0 {
            return true;
        }
        if e.kind != ExprKind::Call || facts.flags() & (kIntrinsic | kPseudoDestructor) != 0 {
            return false;
        }
        facts
            .entity
            .get_as::<FunctionEntity>()
            .is_none_or(|function| !function.constructor.get())
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn begin_full_expression(
        &self,
        expr: Option<Node<'u, Expr>>,
        discarded: bool,
        throws: bool,
    ) -> Result<bool, EmissionFailure> {
        let context = self.hidden_context_.get();
        self.hidden_context_.set(false);
        if self.full_expression_.get() || expr.is_none() {
            return Ok(false);
        }
        let temporaries = self.forced_temporaries_.get()
            || crate::compat::cpp_try!(self.creates_temporaries(expr, None, false, None));
        if self.cleanups_.len() <= self.region_floor() && !temporaries {
            return Ok(false);
        }
        self.segment_temporaries_.set(temporaries);
        let stored =
            temporaries && (context || crate::compat::cpp_try!(self.branch_temporaries(expr, 0)));
        self.hidden_eh_.set(stored);
        let throwing = throws || crate::compat::cpp_try!(self.may_throw(expr));
        if throwing || self.forced_temporaries_.get() {
            if !throwing {
                self.hidden_eh_.set(false);
            }
            crate::compat::cpp_try!(self.begin_segment());
            if temporaries {
                crate::compat::cpp_try!(self.begin_tracking(&[expr], true, discarded));
            }
            return Ok(true);
        }
        self.hidden_eh_.set(false);
        let mut calls = CallTemporaries {
            root: discarded,
            member_template: false,
            throwing_destructor: false,
        };
        if !temporaries
            || !crate::compat::cpp_try!(self.creates_temporaries(
                expr,
                Some(&mut calls),
                false,
                None,
            ))
            || calls.throwing_destructor
        {
            return Ok(false);
        }
        crate::compat::cpp_try!(self.begin_segment());
        self.nothrow_segment_.set(true);
        let stored = if calls.member_template {
            0
        } else {
            self.cleanups_.len()
        };
        self.segment_floor_.set(stored);
        crate::compat::cpp_try!(self.begin_tracking(&[expr], true, discarded));
        Ok(true)
    }

    pub fn begin_segment(&self) -> Result<bool, EmissionFailure> {
        if self.terminated_.get() {
            let block = crate::compat::cpp_try!(self.new_block(BlockKind::Unreachable));
            crate::compat::cpp_try!(self.place(block));
        }
        self.full_expression_.set(true);
        self.region_segment_.set(true);
        self.eager_pending_.set(true);
        let stored = self.builder_.insertion_block();
        self.segment_block_.set(stored);
        let stored = self.builder_.last_instruction(self.segment_block_.get());
        self.segment_after_.set(stored);
        Ok(true)
    }

    pub(super) fn move_expression_region_start(&self) {
        let block = self.builder_.insertion_block();
        let after = self.builder_.last_instruction(block);
        let mut i = 0;
        while i < self.call_marks_.len() {
            let mut mark = self.call_marks_.at(i);
            mark.block = block;
            mark.after = after;
            self.call_marks_.set_at(i, mark);
            i += 1;
        }
        self.segment_block_.set(block);
        self.construction_block_.set(block);
        self.segment_after_.set(after);
        self.construction_after_.set(after);
        self.eager_pending_.set(false);
    }

    pub fn end_full_expression(&self, began: bool) -> Result<(), EmissionFailure> {
        if !began {
            return Ok(());
        }
        crate::compat::cpp_try!(self.end_tracking());
        crate::compat::cpp_try!(self.close_region());
        self.drop_segment_floor();
        self.full_expression_.set(false);
        self.region_segment_.set(false);
        self.eager_pending_.set(false);
        self.nothrow_segment_.set(false);
        self.segment_temporaries_.set(false);
        self.deferred_region_.set(false);
        self.hidden_eh_.set(false);
        self.split_block_.set(kNoId);
        Ok(())
    }

    pub fn drop_segment_floor(&self) {
        if self.segment_floor_.get() == 0 {
            return;
        }
        for i in self.segment_floor_.get()..self.cleanups_.len() {
            self.cleanups_.update_at(i, |updated| {
                updated.unwind = kNoId;
            });
        }
        self.segment_floor_.set(0);
    }

    pub fn before_throwing_call(&self) -> Result<(), EmissionFailure> {
        if self.stale_region_.get() && self.region_open_.get() {
            crate::compat::cpp_try!(self.close_region());
            crate::compat::cpp_try!(self.open_region(false, true));
        }
        self.stale_region_.set(false);
        if !self.region_open_.get() && self.call_marks_.last().is_some_and(|mark| mark.regioned) {
            return self.open_region(false, true);
        }
        if self.nothrow_segment_.get() && self.segment_floor_.get() != 0 {
            self.drop_segment_floor();
            if self.region_open_.get() && self.explicit_regions_.get() == 0 {
                crate::compat::cpp_try!(self.close_region());
                crate::compat::cpp_try!(self.open_region(false, true));
                return Ok(());
            }
        }
        self.open_region(false, false)
    }

    pub fn temporary_region(&self, zeroed: bool, branched: bool) -> Result<(), EmissionFailure> {
        if !self.full_expression_.get() || self.region_open_.get() {
            return Ok(());
        }
        if self.tracked_region() {
            if self.earliest_mark().is_some() {
                crate::compat::cpp_try!(self.open_region(true, false));
            } else if self.scope_extension_.get().is_some() && !branched {
                self.deferred_region_.set(true);
            } else if !branched {
                crate::compat::cpp_try!(self.open_region(true, false));
            }
            return Ok(());
        }
        if self.eager_pending_.get() && !self.nothrow_segment_.get() && !self.cleanups_.is_empty() {
            if !crate::compat::cpp_try!(self.pending_mark_region()) {
                self.deferred_region_.set(true);
            }
            return Ok(());
        }
        if self.eager_pending_.get() {
            crate::compat::cpp_try!(self.open_region(true, false));
        } else if (self.cleanups_.is_empty()
            || (self.hidden_eh_.get() && zeroed)
            || self.aggregate_members_.get() != usize::MAX)
            && self.split_block_.get() != self.builder_.insertion_block()
        {
            crate::compat::cpp_try!(self.open_region(true, true));
        }
        Ok(())
    }

    pub fn pending_mark_region(&self) -> Result<bool, EmissionFailure> {
        for at in 0..self.call_marks_.len() {
            let pending = self.call_marks_.at(at);
            if pending.block == self.segment_block_.get() && !pending.declared {
                let entry = if self.tracked_region() {
                    crate::compat::cpp_try!(self.tracked_target())
                } else if self.eh_contexts_.is_empty() {
                    crate::compat::cpp_try!(self.unwind_entry(self.cleanups_.len()))
                } else {
                    crate::compat::cpp_try!(self.region_landing(self.cleanups_.len()))
                };
                let mut inst = make_instruction(Opcode::EhTry, Type::scalar(TypeKind::Void));
                inst.ops[0] = Value::block(entry);
                #[cfg(not(feature = "telemetry-off"))]
                {
                    self.lowering_
                        .counters_
                        .instructions
                        .set(self.lowering_.counters_.instructions.get().wrapping_add(1));
                }
                #[cfg(feature = "telemetry-off")]
                {
                    let mut counter = self.lowering_.counters_.instructions.get();
                    counter.pre_increment();
                    self.lowering_.counters_.instructions.set(counter);
                }
                let marker = crate::compat::cpp_try!(self.builder_.insert_after(
                    pending.block,
                    pending.after,
                    inst,
                ));
                crate::compat::cpp_try!(self.note_region(marker));
                self.region_depth_.set(self.cleanups_.len());
                self.region_entry_.set(entry);
                self.eager_pending_.set(false);
                self.deferred_region_.set(false);
                self.region_open_.set(true);
                self.regions_opened_
                    .set(self.regions_opened_.get().wrapping_add(1));
                self.open_serial_.set(self.regions_opened_.get());
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub fn open_deferred_region(&self) -> Result<(), EmissionFailure> {
        if !self.deferred_region_.get() {
            return Ok(());
        }
        self.deferred_region_.set(false);
        if !self.full_expression_.get() || self.region_open_.get() {
            return Ok(());
        }
        self.eager_pending_.set(false);
        self.open_region(true, true)
    }

    pub fn region_event(&self) -> Result<(), EmissionFailure> {
        if self.tracked_.get().active && self.deferred_region_.get() {
            return self.open_deferred_region();
        }
        if !self.full_expression_.get()
            || self.region_open_.get()
            || self.guarded_branches_.get() != 0
            || self.reopened_choices_.get() != 0
            || self.explicit_regions_.get() != 0
            || self.tracked_.get().active
        {
            return Ok(());
        }
        if self.deferred_region_.get() {
            return self.open_deferred_region();
        }
        if self.eager_pending_.get()
            && !self.nothrow_segment_.get()
            && self.segment_temporaries_.get()
            && !self.cleanups_.is_empty()
        {
            if !crate::compat::cpp_try!(self.pending_mark_region()) {
                self.eager_pending_.set(false);
                crate::compat::cpp_try!(self.open_region(true, true));
            }
            return Ok(());
        }
        if self.nothrow_segment_.get() && self.eager_pending_.get() {
            crate::compat::cpp_try!(self.open_region(true, false));
        } else if self.nothrow_segment_.get()
            || self.split_block_.get() == self.builder_.insertion_block()
        {
            crate::compat::cpp_try!(self.open_region(false, true));
        }
        Ok(())
    }

    pub fn temporary_done(&self, list: bool) -> Result<(), EmissionFailure> {
        if self.tracked_.get().active
            && list
            && self.full_expression_.get()
            && self.explicit_regions_.get() == 0
            && self.tracked_region()
        {
            crate::compat::cpp_try!(self.close_region());
            crate::compat::cpp_try!(self.open_region(true, true));
            return Ok(());
        }
        if !self.full_expression_.get()
            || !self.region_open_.get()
            || self.guarded_branches_.get() != 0
            || self.reopened_choices_.get() != 0
            || self.explicit_regions_.get() != 0
            || self.tracked_.get().active
        {
            return Ok(());
        }
        let mut i = self.segment_floor_.get();
        while i < self.cleanups_.len() && !list {
            if self.cleanups_.at(i).temporary {
                return Ok(());
            }
            i += 1;
        }
        crate::compat::cpp_try!(self.close_region());
        crate::compat::cpp_try!(self.open_region(false, true));
        if !self.region_open_.get() {
            let stored = self.builder_.insertion_block();
            self.split_block_.set(stored);
        }
        Ok(())
    }

    #[inline(never)]
    pub fn begin_call(&self, throws: bool) -> Result<(), EmissionFailure> {
        self.declaring_.set(false);
        let eager = self.eager_call_.get();
        self.eager_call_.set(false);
        if !throws || !self.full_expression_.get() {
            return Ok(());
        }
        if self.terminated_.get() {
            let block = crate::compat::cpp_try!(self.new_block(BlockKind::Unreachable));
            crate::compat::cpp_try!(self.place(block));
        }
        let block = self.builder_.insertion_block();
        crate::compat::cpp_try!(self.call_marks_.push(super::function_lowering_h::CallMark {
            block,
            after: self.builder_.last_instruction(block),
            declared: self.declared_construction_.get(),
            depth: self.cleanups_.len(),
            regioned: false,
        }));
        if eager
            && self.hidden_eh_.get()
            && self.eager_pending_.get()
            && !self.region_open_.get()
            && !self.declared_construction_.get()
        {
            crate::compat::cpp_try!(self.open_region(true, true));
        }
        Ok(())
    }

    pub fn end_call(&self, throws: bool) {
        if throws && self.full_expression_.get() && !self.call_marks_.is_empty() {
            self.call_marks_.pop();
        }
    }

    pub fn split_region(&self) -> Result<(), EmissionFailure> {
        if self.region_open_.get() {
            crate::compat::cpp_try!(self.close_region());
            crate::compat::cpp_try!(self.open_region(false, true));
            return Ok(());
        }
        self.eager_pending_.set(false);
        let stored = self.builder_.insertion_block();
        self.split_block_.set(stored);
        Ok(())
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn emit_call(
        &self,
        result: Type,
        callee: Value,
        base: usize,
        signature: SignatureId,
        throws: bool,
        elision: bool,
    ) -> Result<Value, EmissionFailure> {
        use super::function_lowering_h::{Place, RValue};
        use super::lowir_local_kinds_h::SlotKind;
        let transient = throws
            && !self.full_expression_.get()
            && !self.construction_.get()
            && !self.region_open_.get();
        let uncovered = !throws
            && !self.region_open_.get()
            && self.eager_pending_.get()
            && self.call_marks_.is_empty()
            && !self.segment_temporaries_.get();
        if throws {
            crate::compat::cpp_try!(self.before_throwing_call());
        } else {
            crate::compat::cpp_try!(self.region_event());
        }
        let tracked_call = !throws
            && self.tracked_region()
            && self.full_expression_.get()
            && self.explicit_regions_.get() == 0
            && !self.destroying_.get();
        if tracked_call && !self.region_open_.get() {
            crate::compat::cpp_try!(self.open_region(true, true));
        }
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.lowering_
                .counters_
                .instructions
                .set(self.lowering_.counters_.instructions.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            let mut counter = self.lowering_.counters_.instructions.get();
            counter.pre_increment();
            self.lowering_.counters_.instructions.set(counter);
        }
        if self.terminated_.get() {
            let unreachable = crate::compat::cpp_try!(self.new_block(BlockKind::Unreachable));
            crate::compat::cpp_try!(self.place(unreachable));
        }
        let speculated = callee == self.speculated_callee_.get()
            && !self.speculated_target_.get().is(ValueKind::None)
            && !elision
            && !result.is_object();
        let temp = if speculated {
            crate::compat::cpp_try!(self.speculative_call(
                result,
                callee,
                self.speculated_target_.get(),
                base,
                signature,
            ))
        } else {
            let called = self.arguments_.with_range(base.., |args| {
                self.builder_.call(
                    result,
                    callee,
                    args,
                    signature,
                    0,
                    if elision {
                        u16::from(super::lowir_types_h::IF_COPY_ELISION.0)
                    } else {
                        0
                    },
                )
            });
            crate::compat::cpp_try!(called)
        };
        self.speculated_target_.set(Value::none());
        if self
            .variadic_facts_
            .last()
            .is_some_and(|entry| entry.0 >= base)
        {
            let call = {
                let block = self.builder_.insertion_block();
                self.builder_.last_instruction(block)
            };
            while let Some((index, value)) = self.variadic_facts_.last() {
                if index < base {
                    break;
                }
                if index < self.arguments_.len() {
                    let kind = (value >> 8) as u8;
                    let argument = (index - base) as u32;
                    let fact = if kind & 0x80 != 0 {
                        super::lowir_program_h::ArgumentFacts::with_shape(
                            call,
                            argument,
                            value as u8,
                            super::ir_symbol_model_h::AggregateShape {
                                element: super::ir_symbol_model_h::AggregateElement(kind & 0x7f),
                                count: (value >> 16) as u16,
                                reserved: 0,
                            },
                        )
                    } else {
                        super::lowir_program_h::ArgumentFacts::new(
                            call,
                            argument,
                            value as u8,
                            TypeKind(kind),
                        )
                    };
                    crate::compat::cpp_try!(
                        self.builder_
                            .with_body_mut(|body| { vector::push(&mut body.argument_facts, fact) })
                    );
                }
                self.variadic_facts_.pop();
            }
        }
        self.arguments_.truncate(base);
        if transient {
            crate::compat::cpp_try!(self.close_region());
        }
        if temp == kNoId {
            return Ok(Value::none());
        }
        let value = RValue {
            value: Value::temp(temp),
            r#type: result,
        };
        if (!self.full_expression_.get() && !(self.construction_.get() && self.region_open_.get()))
            || uncovered
            || tracked_call
            || result.is_void()
            || result.kind() == TypeKind::Obj
        {
            return Ok(value.value);
        }
        let mut spill: Place = crate::compat::zeroed::zeroed();
        spill.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::Call, result)
        ));
        crate::compat::cpp_try!(self.store(result, &value, &spill));
        Ok(crate::compat::cpp_try!(self.load(result, &spill)).value)
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn destruction_order(
        &self,
        out: &mut Vec<super::function_lowering_h::Subobject<'u>>,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        use super::function_lowering_h::Subobject;
        let entity = self
            .function()
            .must()
            .base
            .owner
            .get()
            .must()
            .entity
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type()
            .class_entity()
            .must();
        let first = self.member_scratch_.len();
        let mut member = if entity.key.get() == TokenKind::KW_UNION {
            None
        } else {
            entity.members.get()
        };
        while let Some(current) = member {
            crate::compat::cpp_try!(self.member_scratch_.push(current));
            member = current.next.get();
        }
        let mut i = self.member_scratch_.len();
        while i > first {
            i -= 1;
            let member = self.member_scratch_.at(i);
            let ty = member.variable.get().must().r#type.get().must();
            if !Self::needs_destruction(ty) {
                continue;
            }
            if ty.kind != SemanticKind::Array {
                crate::compat::cpp_try!(vector::push(
                    out,
                    Subobject {
                        base: None,
                        member: Some(member),
                        element: -1,
                        deallocation: false,
                    },
                ));
                continue;
            }
            let mut count = 1u64;
            let mut element = ty;
            while element.kind == SemanticKind::Array {
                count = count.wrapping_mul(element.bound);
                element = element.array_element().must();
            }
            if count > 8 {
                crate::compat::cpp_try!(vector::push(
                    out,
                    Subobject {
                        base: None,
                        member: Some(member),
                        element: -1,
                        deallocation: false,
                    },
                ));
                continue;
            }
            let mut k = ty.bound;
            while k != 0 {
                k -= 1;
                crate::compat::cpp_try!(vector::push(
                    out,
                    Subobject {
                        base: None,
                        member: Some(member),
                        element: k as i64,
                        deallocation: false,
                    },
                ));
            }
        }
        self.member_scratch_.truncate(first);
        let bases = out.len();
        if !self.base_entry_ {
            crate::compat::cpp_try!(self.virtual_base_order(entity));
            for i in 0..self.virtual_order_.len() {
                let base = self.virtual_order_.at(i);
                let ty = base.entity().r#type.get().must();
                if Self::needs_destruction(ty) {
                    crate::compat::cpp_try!(vector::push(
                        out,
                        Subobject {
                            base: Some(base),
                            member: None,
                            element: -1,
                            deallocation: false,
                        },
                    ));
                }
            }
        }
        let mut base = entity.bases.get();
        while let Some(current) = base {
            if !current.is_virtual.get()
                && Self::needs_destruction(current.entity().r#type.get().must())
            {
                crate::compat::cpp_try!(vector::push(
                    out,
                    Subobject {
                        base: Some(current),
                        member: None,
                        element: -1,
                        deallocation: false,
                    },
                ));
            }
            base = current.next.get();
        }
        out[bases..].reverse();
        let _ = location;
        Ok(())
    }

    pub fn destructor_regions(&self, location: u32) -> Result<bool, EmissionFailure> {
        self.subobjects_.clear();
        let mut out = Vec::new();
        self.subobjects_.swap(&mut out);
        let result = self.destruction_order(&mut out, location);
        self.subobjects_.swap(&mut out);
        crate::compat::cpp_try!(result);
        Ok(!self.subobjects_.is_empty())
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn temporary_alive(
        &self,
        object: Value,
        ty: &'u SemanticType,
        saved_elements: u32,
    ) -> Result<bool, EmissionFailure> {
        let registered = self.unreachable_operands_.get() == 0;
        let stored = self
            .temporaries_made_
            .get()
            .wrapping_add(u32::from(registered));
        self.temporaries_made_.set(stored);
        if registered {
            let mut cleanup: Cleanup<'u> = crate::compat::zeroed::zeroed();
            cleanup.storage = object;
            cleanup.r#type = Some(ty);
            cleanup.unwind = kNoId;
            cleanup.shared_return = kNoId;
            cleanup.conditional = kNoId;
            cleanup.temporary = true;
            cleanup.flag = kNoId;
            cleanup.saved_elements = saved_elements;
            crate::compat::cpp_try!(self.cleanups_.push(cleanup));
        }
        if (self.guarded_branches_.get() != 0 || self.tracked_.get().active) && registered {
            let u8 = Type::scalar(TypeKind::U8);
            let flag = crate::compat::cpp_try!(
                self.generated_slot(super::lowir_local_kinds_h::SlotKind::Lifetime, u8)
            );
            let mut clear = make_instruction(Opcode::Store, u8);
            clear.ops[0] = crate::compat::cpp_try!(self.integer(u8, 0)).value;
            clear.ops[1] = Value::slot(flag);
            if self.tracked_.get().active {
                crate::compat::cpp_try!(self.track_reset(&clear));
            } else {
                #[cfg(not(feature = "telemetry-off"))]
                {
                    self.lowering_
                        .counters_
                        .instructions
                        .set(self.lowering_.counters_.instructions.get().wrapping_add(1));
                }
                #[cfg(feature = "telemetry-off")]
                {
                    let mut counter = self.lowering_.counters_.instructions.get();
                    counter.pre_increment();
                    self.lowering_.counters_.instructions.set(counter);
                }
                let stored = crate::compat::cpp_try!(self.builder_.insert_after(
                    self.guard_block_.get(),
                    self.guard_after_.get(),
                    clear,
                ));
                self.guard_after_.set(stored);
            }
            let mut set: super::function_lowering_h::Place = crate::compat::zeroed::zeroed();
            set.storage = Value::slot(flag);
            let one = crate::compat::cpp_try!(self.integer(u8, 1));
            crate::compat::cpp_try!(self.store(u8, &one, &set));
            let at_index = self.cleanups_.len() - 1;
            let branched = self.guarded_branches_.get() != 0;
            self.cleanups_.update_at(at_index, |updated| {
                updated.guarded = true;
                updated.flag = flag;
                updated.branched = branched;
            });
            if self.tracked_.get().active {
                let tracked = self.tracked_storage(object);
                self.cleanups_.update_at(at_index, |updated| {
                    updated.made_at = object;
                    updated.storage = tracked;
                });
            }
        }
        if self.element_scopes_.get() != 0
            && registered
            && self.guarded_branches_.get() == 0
            && !self.static_initializer_.get()
        {
            let k = self.element_handlers_.len();
            let mut prefix = true;
            let mut j = 0;
            while j < k && prefix {
                prefix = self.element_handlers_.at(j).shared;
                j += 1;
            }
            let shared = self.element_sharing_.get()
                && self.element_scopes_.get() == 1
                && prefix
                && k < self.element_shared_.len()
                && self.element_shared_.at(k).cleanup.storage == object
                && self
                    .element_shared_
                    .at(k)
                    .cleanup
                    .r#type
                    .is_some_and(|t| std::ptr::eq(t, ty));
            let handler = if shared {
                self.element_shared_.at(k).block
            } else {
                crate::compat::cpp_try!(self.new_block(BlockKind::CleanupAction))
            };
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhTry, handler));
            let cleanup = self.cleanups_.last().must();
            crate::compat::cpp_try!(self.element_handlers_.push(ElementHandler {
                cleanup,
                block: handler,
                shared,
            }));
        }
        if self.tracked_.get().active && registered && self.explicit_regions_.get() == 0 {
            crate::compat::cpp_try!(self.close_region());
            crate::compat::cpp_try!(self.open_region(true, true));
            return Ok(registered);
        }
        if !self.region_open_.get() || self.explicit_regions_.get() != 0 {
            return Ok(registered);
        }
        crate::compat::cpp_try!(self.close_region());
        crate::compat::cpp_try!(self.open_region(false, true));
        if !self.region_open_.get() {
            let stored = self.builder_.insertion_block();
            self.split_block_.set(stored);
        }
        Ok(registered)
    }
}

#[path = "cleanup_lowering/exception_paths.rs"]
mod exception_paths;
use exception_paths::MemberTemplateSpecialization;
#[path = "cleanup_lowering/object_lifetime.rs"]
mod object_lifetime;
use object_lifetime::NonInlineDestructor;
