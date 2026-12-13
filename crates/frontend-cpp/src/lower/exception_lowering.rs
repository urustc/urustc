//! Source-order translation of dev/src/lower/exception_lowering.cpp.
#![forbid(unsafe_code)]
use super::ast_expressions_h::{Expr, ThrowExpr};
use super::ast_statements_h::{Handler, TryStmt};
use super::coroutine_records_h::CoroutineFacts;
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{
    ChainAction, ChainBlock, ChainMemo, ClauseSet, Cleanup, ConversionContext, EhContext,
    EhElement, FunctionLowering, Place, RValue,
};
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::{BlockId, SymbolId, Value, kNoId};
use super::lowir_local_kinds_h::BlockKind;
use super::lowir_types_h::{IF_SELECTOR, Opcode, Type, TypeKind};
use super::program_lowering_h::{EntryVariant, RuntimeFunction};
use super::semantic_types_h::{Type as SemanticType, TypeKind as SemanticKind};
use crate::ast_expressions_h::WithoutParentheses;
use crate::compat::derived::GraphRef;
use crate::compat::node::{Must as _, Node};
use crate::compat::{BadAlloc, vector};
use std::ffi::c_void;

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub(super) fn innermost_try(&self) -> Option<usize> {
        let index = self.innermost_try_.get();
        if index != usize::MAX {
            Some(index)
        } else {
            None
        }
    }

    pub(super) fn function_try_subobjects_at(&self, context: usize) -> bool {
        context == 0
            && self.function_try_block()
            && ((self.function().must().constructor.get() && self.constructor_region_.get())
                || (self.function().must().destructor.get() && self.destructor_region_.get()))
    }

    pub(super) fn region_floor(&self) -> usize {
        if let Some(attempt) = self.innermost_try() {
            self.eh_contexts_.at(attempt).floor
        } else {
            0
        }
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn nested_throw_exit(&self) -> Result<(), EmissionFailure> {
        if self
            .eh_contexts_
            .last()
            .is_some_and(|context| context.is_try)
        {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
        }
        let segment = self.region_segment_.get();
        self.region_segment_.set(false);
        crate::compat::cpp_try!(self.zero_return(true));
        self.region_segment_.set(segment);
        self.region_open_.set(false);
        self.eager_pending_.set(false);
        Ok(())
    }

    pub fn noreturn_exit(&self) -> Result<(), EmissionFailure> {
        if self.region_open_.get() {
            self.region_open_.set(false);
            self.eager_pending_.set(false);
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
        }
        let mut c = self.eh_contexts_.len();
        loop {
            let previous = c;
            c = c.wrapping_sub(1);
            if previous == 0 || !self.eh_contexts_.at(c).is_try {
                break;
            }
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
        }
        self.zero_return(true)
    }

    #[inline(never)]
    pub fn zero_return(&self, fallback: bool) -> Result<(), EmissionFailure> {
        let mut inst = make_instruction(Opcode::Return, self.result_type_);
        if self.result_type_.kind() == TypeKind::Obj {
            if self.region_segment_.get() {
                crate::compat::cpp_try!(self.close_region());
            }
            if !fallback && self.return_slot_.get() == kNoId {
                let stored = crate::compat::cpp_try!(self.generated_slot(
                    super::lowir_local_kinds_h::SlotKind::Retobj,
                    self.result_type_,
                ));
                self.return_slot_.set(stored);
            }
            let slot = if fallback { 0 } else { self.return_slot_.get() };
            let mut zero = make_instruction(Opcode::ZeroInit, Type::scalar(TypeKind::Void));
            zero.ops[0] = Value::slot(slot);
            zero.immediate = self.result_type_.bytes() as i64;
            zero.sub = self.result_type_.align_log2() as u8;
            let zeroed = crate::compat::cpp_try!(self.emit(&zero));
            inst.ops[0] = Value::slot(slot);
            crate::compat::cpp_try!(self.terminate(&inst));
            if fallback {
                crate::compat::cpp_try!(self.fallback_patches_.push(
                    super::function_lowering_h::FallbackPatch {
                        zero: zeroed,
                        ret: {
                            let block = self.builder_.insertion_block();
                            self.builder_.last_instruction(block)
                        },
                    },
                ));
            }
            return Ok(());
        }
        if !self.result_type_.is_void() {
            inst.ops[0] = crate::compat::cpp_try!(self.zero_result());
        }
        self.terminate(&inst)
    }

    pub fn patch_fallback_slots(&self) -> Result<(), EmissionFailure> {
        for i in 0..self.fallback_patches_.len() {
            let patch = self.fallback_patches_.at(i);
            let slot = Value::slot(crate::compat::cpp_try!(self.generated_slot(
                super::lowir_local_kinds_h::SlotKind::Retobj,
                self.result_type_,
            )));
            self.builder_.with_body_mut(|body| {
                body.instructions[patch.zero as usize].ops[0] = slot;
                body.instructions[patch.ret as usize].ops[0] = slot;
            });
        }
        self.fallback_patches_.clear();
        Ok(())
    }
}

static COROUTINE_TRY_KEY: u8 = 0;
static COROUTINE_HANDLER_KEY: u8 = 0;

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    fn handler_selector_key(&self, key: *const c_void) -> Result<u32, BadAlloc> {
        let mut found = self.handler_selectors_.find(key);
        if found == super::pointer_map_h::PointerMap::kMissing {
            self.selector_count_
                .set(self.selector_count_.get().wrapping_add(1));
            found = self.selector_count_.get();
            crate::compat::cpp_try!(self.handler_selectors_.set(key, found));
        }
        Ok(found)
    }

    pub fn handler_selector(&self, handler: &Handler) -> Result<u32, BadAlloc> {
        self.handler_selector_key(std::ptr::from_ref(handler).cast())
    }

    pub fn handler_type_information(
        &self,
        ty: &'u SemanticType,
    ) -> Result<SymbolId, EmissionFailure> {
        Ok(crate::compat::cpp_try!(
            self.lowering_.exception_type_information(ty)
        ))
    }

    fn emit_clauses(&self, stmt: Option<Node<'u, TryStmt>>) -> Result<bool, EmissionFailure> {
        let Some(stmt) = stmt else {
            let mut inst = make_instruction(Opcode::EhCatchAll, Type::scalar(TypeKind::Void));
            inst.immediate = crate::compat::cpp_try!(
                self.handler_selector_key(std::ptr::from_ref(&COROUTINE_HANDLER_KEY).cast())
            ) as i64;
            inst.flags |= IF_SELECTOR.0;
            crate::compat::cpp_try!(self.emit(&inst));
            return Ok(true);
        };
        for handler in stmt.get().handlers.iter() {
            let exception = &handler.exception;
            let all = exception.ellipsis || exception.r#type.is_null();
            let mut inst = make_instruction(
                if all {
                    Opcode::EhCatchAll
                } else {
                    Opcode::EhCatch
                },
                Type::scalar(TypeKind::Void),
            );
            inst.immediate = crate::compat::cpp_try!(self.handler_selector(handler)) as i64;
            inst.flags |= IF_SELECTOR.0;
            if !all {
                let ty = exception.r#type.get().must();
                let caught = if ty.is_reference() {
                    ty.element_type().must()
                } else {
                    ty
                };
                inst.ops[0] = Value::symbol(crate::compat::cpp_try!(
                    self.handler_type_information(caught.unqualified_type())
                ));
            }
            crate::compat::cpp_try!(self.emit(&inst));
            if all {
                return Ok(true);
            }
        }
        Ok(false)
    }

    #[inline(never)]
    pub(super) fn emit_try_clauses(
        &self,
        statement: Option<Node<'u, TryStmt>>,
        chain_first: u32,
        chain_count: u32,
    ) -> Result<(), EmissionFailure> {
        if crate::compat::cpp_try!(self.emit_clauses(statement)) {
            return Ok(());
        }
        for i in 0..chain_count {
            let outer = self
                .clause_chains_
                .at(chain_first.wrapping_add(i) as usize)
                .statement;
            if crate::compat::cpp_try!(self.emit_clauses(outer)) {
                return Ok(());
            }
        }
        Ok(())
    }

    pub fn catches_all(stmt: Option<Node<'_, TryStmt>>) -> bool {
        let Some(stmt) = stmt else {
            return true;
        };
        for handler in stmt.get().handlers.iter() {
            let exception = &handler.exception;
            if exception.ellipsis || exception.r#type.is_null() {
                return true;
            }
        }
        false
    }

    pub fn begin_function_try(&self) -> Result<usize, EmissionFailure> {
        let function = self.function().must();
        self.rethrow_handlers_
            .set(function.constructor.get() || function.destructor.get());
        self.begin_try(function.body.borrow().must().try_block.get().must())
    }

    #[inline(never)]
    pub fn begin_try(&self, stmt: Node<'u, TryStmt>) -> Result<usize, EmissionFailure> {
        self.begin_try_impl(Some(stmt))
    }

    #[inline(never)]
    pub(super) fn begin_coroutine_try(&self) -> Result<usize, EmissionFailure> {
        self.begin_try_impl(None)
    }

    fn begin_try_impl(&self, stmt: Option<Node<'u, TryStmt>>) -> Result<usize, EmissionFailure> {
        let floor = self.cleanups_.len();
        let dispatch = crate::compat::cpp_try!(self.new_block(BlockKind::CatchDispatch));
        let entry = crate::compat::cpp_try!(self.new_block(BlockKind::CatchEntry));
        let end = crate::compat::cpp_try!(self.new_block(BlockKind::TryEnd));
        self.eh_stack_count_
            .set(self.eh_stack_count_.get().wrapping_add(1));
        let stack = self.eh_stack_count_.get();
        let mut context = EhContext {
            is_try: true,
            catch_unwind_throws: false,
            floor,
            statement: stmt,
            dispatch,
            entry,
            end,
            chain: [0, 0],
            landing: kNoId,
            stack,
            chain_stack: 0,
            lexical: 0,
            lexical_stack: 0,
            chain_first: self.clause_chains_.len() as u32,
            chain_count: 0,
            unwinds: self.cleanups_.len() > self.region_floor()
                || self.eh_contexts_.len()
                    > if self.innermost_try_.get() != usize::MAX {
                        self.innermost_try_.get().wrapping_add(1)
                    } else {
                        0
                    }
                || (self.body_target_.get() != kNoId
                    && self.eh_contexts_.len() >= self.body_depth_.get()),
            end_throws: false,
            return_exit: 0,
            key: match stmt {
                Some(stmt) => stmt.as_ptr().cast(),
                None => std::ptr::from_ref(&COROUTINE_TRY_KEY).cast(),
            },
        };
        if !Self::catches_all(stmt) {
            let mut c = self.eh_contexts_.len();
            while c != 0 {
                c -= 1;
                let outer = self.eh_contexts_.at(c);
                if !outer.is_try {
                    continue;
                }
                crate::compat::cpp_try!(self.clause_chains_.push(ClauseSet {
                    statement: outer.statement,
                }));
                context.chain_count = context.chain_count.wrapping_add(1);
                if Self::catches_all(outer.statement) {
                    break;
                }
            }
        }
        crate::compat::cpp_try!(self.emit_marker(Opcode::EhTry, context.dispatch));
        let enclosing = self.innermost_try_.get();
        crate::compat::cpp_try!(self.save_chain_memos());
        crate::compat::cpp_try!(self.eh_contexts_.push(context));
        self.innermost_try_.set(self.eh_contexts_.len() - 1);
        Ok(enclosing)
    }

    #[inline(never)]
    pub fn save_chain_memos(&self) -> Result<(), BadAlloc> {
        crate::compat::cpp_try!(self.chain_memo_marks_.push(self.chain_memos_.len()));
        crate::compat::cpp_try!(self.chain_memos_.push(ChainMemo {
            blocks: [self.eh_resume_block_.get(), 0],
            stack: self.eh_resume_stack_.get(),
            lexical: self.lexical_resume_.get(),
            lexical_stack: self.lexical_resume_stack_.get(),
        }));
        let mut i = 0;
        while i < self.cleanups_.len() {
            let cleanup = self.cleanups_.at(i);
            crate::compat::cpp_try!(self.chain_memos_.push(ChainMemo {
                blocks: [cleanup.eh_marked, cleanup.eh_unmarked],
                stack: cleanup.eh_stack,
                lexical: cleanup.lexical,
                lexical_stack: cleanup.lexical_stack,
            }));
            i += 1;
        }
        let mut i = 0;
        while i < self.eh_contexts_.len() {
            let context = self.eh_contexts_.at(i);
            crate::compat::cpp_try!(self.chain_memos_.push(ChainMemo {
                blocks: [context.chain[0], context.chain[1]],
                stack: context.chain_stack,
                lexical: context.lexical,
                lexical_stack: context.lexical_stack,
            }));
            i += 1;
        }
        self.chain_memos_.push(ChainMemo {
            blocks: [self.cleanups_.len() as u32, 0],
            stack: 0,
            lexical: 0,
            lexical_stack: 0,
        })
    }

    pub fn restore_chain_memos(&self) {
        let mark = self.chain_memo_marks_.pop().must();
        let objects = self.chain_memos_.last().must().blocks[0] as usize;
        self.eh_resume_block_
            .set(self.chain_memos_.at(mark).blocks[0]);
        self.eh_resume_stack_.set(self.chain_memos_.at(mark).stack);
        self.lexical_resume_.set(self.chain_memos_.at(mark).lexical);
        self.lexical_resume_stack_
            .set(self.chain_memos_.at(mark).lexical_stack);
        let mut i = 0;
        while i < objects && i < self.cleanups_.len() {
            let memo = self.chain_memos_.at(mark + 1 + i);
            self.cleanups_.update_at(i, |updated| {
                updated.eh_marked = memo.blocks[0];
                updated.eh_unmarked = memo.blocks[1];
                updated.eh_stack = memo.stack;
                updated.lexical = memo.lexical;
                updated.lexical_stack = memo.lexical_stack;
            });
            i += 1;
        }
        let mut c = 0;
        while c < self.eh_contexts_.len() && mark + 1 + objects + c < self.chain_memos_.len() - 1 {
            let memo = self.chain_memos_.at(mark + 1 + objects + c);
            self.eh_contexts_.update_at(c, |updated| {
                updated.chain[0] = memo.blocks[0];
                updated.chain[1] = memo.blocks[1];
                updated.chain_stack = memo.stack;
                updated.lexical = memo.lexical;
                updated.lexical_stack = memo.lexical_stack;
            });
            c += 1;
        }
        self.chain_memos_.truncate(mark);
    }

    pub fn landing_try(&self, attempt: &mut EhContext<'u>) -> bool {
        if self.region_open_.get()
            || self.eh_contexts_.is_empty()
            || !self.eh_contexts_.last().must().is_try
        {
            return false;
        }
        *attempt = self.eh_contexts_.last().must();
        true
    }

    pub fn landing_dispatch(&self, attempt: &EhContext<'u>) -> Result<(), EmissionFailure> {
        crate::compat::cpp_try!(self.emit_try_clauses(
            attempt.statement,
            attempt.chain_first,
            attempt.chain_count,
        ));
        self.emit_marker(Opcode::EhCleanup, kNoId)
    }

    pub fn landing_exit(&self, attempt: &EhContext<'u>) -> Result<(), EmissionFailure> {
        crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
        if self.function_try_subobjects() {
            return self.terminate(&make_instruction(
                Opcode::Resume,
                Type::scalar(TypeKind::Void),
            ));
        }
        crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
        self.jump(attempt.entry)
    }

    #[inline(never)]
    pub fn call_end_catch(&self, unwinding: bool) -> Result<(), EmissionFailure> {
        if unwinding {
            let target = crate::compat::cpp_try!(self.cleanup_terminate(true));
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhTry, target));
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
        let target =
            crate::compat::cpp_try!(self.lowering_.runtime_function(RuntimeFunction::EndCatch));
        crate::compat::cpp_try!(self.builder_.call(
            Type::scalar(TypeKind::Void),
            Value::symbol(target),
            &[],
            kNoId,
            0,
            0,
        ));
        if unwinding {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
        }
        Ok(())
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn eh_unwind_entry(&self, count: usize) -> Result<BlockId, EmissionFailure> {
        let attempt = self.innermost_try();
        let floor = match attempt {
            Some(index) => self.eh_contexts_.at(index).floor,
            None => 0,
        };
        let first_handler = match attempt {
            Some(index) => index.wrapping_add(1),
            None => 0,
        };
        let marker = 1;
        let stack = self.eh_contexts_.last().must().stack;
        let read_node = |element: EhElement| -> BlockId {
            if element.context != usize::MAX {
                self.eh_contexts_.update_at(element.context, |context| {
                    if context.chain_stack != stack {
                        context.chain[0] = 0;
                        context.chain[1] = 0;
                        context.chain_stack = stack;
                    }
                    context.chain[element.key as usize]
                })
            } else {
                self.cleanups_.update_at(element.object, |cleanup| {
                    if cleanup.eh_stack != stack {
                        cleanup.eh_marked = 0;
                        cleanup.eh_unmarked = 0;
                        cleanup.eh_stack = stack;
                    }
                    if element.key != 0 {
                        cleanup.eh_marked
                    } else {
                        cleanup.eh_unmarked
                    }
                })
            }
        };
        let write_node = |element: EhElement, block: BlockId| {
            if element.context != usize::MAX {
                self.eh_contexts_.update_at(element.context, |context| {
                    if context.chain_stack != stack {
                        context.chain[0] = 0;
                        context.chain[1] = 0;
                        context.chain_stack = stack;
                    }
                    context.chain[element.key as usize] = block;
                });
            } else {
                self.cleanups_.update_at(element.object, |cleanup| {
                    if cleanup.eh_stack != stack {
                        cleanup.eh_marked = 0;
                        cleanup.eh_unmarked = 0;
                        cleanup.eh_stack = stack;
                    }
                    if element.key != 0 {
                        cleanup.eh_marked = block;
                    } else {
                        cleanup.eh_unmarked = block;
                    }
                });
            }
        };
        self.eh_elements_.clear();
        let mut key = marker;
        let mut handler = self.eh_contexts_.len();
        let mut tail = 0;
        let mut i = count.wrapping_add(1);
        loop {
            let previous = i;
            i = i.wrapping_sub(1);
            if !(previous > floor && tail == 0) {
                break;
            }
            if i < count {
                let element = EhElement {
                    object: i,
                    context: usize::MAX,
                    key,
                };
                tail = read_node(element);
                if tail == 0 {
                    crate::compat::cpp_try!(self.eh_elements_.push(element));
                }
            }
            while tail == 0
                && handler > first_handler
                && self.eh_contexts_.at(handler - 1).floor == i
            {
                let element = EhElement {
                    object: usize::MAX,
                    context: handler - 1,
                    key,
                };
                tail = read_node(element);
                if tail == 0 {
                    crate::compat::cpp_try!(self.eh_elements_.push(element));
                }
                key = 0;
                handler -= 1;
            }
        }
        if tail == 0 {
            if self.body_unwind_target() != kNoId {
                tail = crate::compat::cpp_try!(self.body_terminal(key));
            } else if let Some(attempt_index) = attempt {
                if self.eh_contexts_.at(attempt_index).chain_stack != stack {
                    self.eh_contexts_.update_at(attempt_index, |updated| {
                        updated.chain[0] = 0;
                        updated.chain[1] = 0;
                        updated.chain_stack = stack;
                    });
                }
                let mut made = self.eh_contexts_.at(attempt_index).chain[key as usize];
                if made == 0 {
                    made = crate::compat::cpp_try!(self.new_block(BlockKind::CleanupResume));
                    self.eh_contexts_.update_at(attempt_index, |updated| {
                        updated.chain[key as usize] = made;
                    });
                    let mut block: ChainBlock<'u> = crate::compat::zeroed::zeroed();
                    block.block = made;
                    block.terminal = true;
                    block.unwinding = true;
                    block.action = ChainAction::TryEntry;
                    block.pops = key.wrapping_add(1) as u32;
                    block.tail = self.eh_contexts_.at(attempt_index).entry;
                    if self.function_try_subobjects() {
                        block.pops = key as u32;
                        block.tail = kNoId;
                    }
                    crate::compat::cpp_try!(self.chain_blocks_.push(block));
                }
                tail = made;
            } else {
                if self.eh_resume_block_.get() == kNoId || self.eh_resume_stack_.get() != stack {
                    let stored = crate::compat::cpp_try!(self.new_block(BlockKind::CleanupResume));
                    self.eh_resume_block_.set(stored);
                    self.eh_resume_stack_.set(stack);
                    let mut block: ChainBlock<'u> = crate::compat::zeroed::zeroed();
                    block.block = self.eh_resume_block_.get();
                    block.terminal = true;
                    block.unwinding = true;
                    crate::compat::cpp_try!(self.chain_blocks_.push(block));
                }
                tail = self.eh_resume_block_.get();
            }
        }
        let mut e = self.eh_elements_.len();
        while e != 0 {
            e -= 1;
            let element = self.eh_elements_.at(e);
            let block = crate::compat::cpp_try!(self.new_block(if element.context == usize::MAX {
                Self::unwind_block_kind(&self.cleanups_.at(element.object))
            } else {
                BlockKind::CleanupAction
            }));
            let mut made: ChainBlock<'u> = crate::compat::zeroed::zeroed();
            made.block = block;
            made.unwinding = true;
            made.tail = tail;
            made.below = kNoId;
            if element.context != usize::MAX {
                made.action = ChainAction::HandlerExit;
                made.catch_unwind_throws =
                    self.eh_contexts_.at(element.context).catch_unwind_throws;
                made.pops = if element.key != 0 { 2 } else { 1 };
            } else {
                made.cleanup = self.cleanups_.at(element.object);
            }
            crate::compat::cpp_try!(self.chain_blocks_.push(made));
            write_node(element, block);
            tail = block;
        }
        Ok(tail)
    }

    #[inline(never)]
    pub fn region_landing(&self, count: usize) -> Result<BlockId, EmissionFailure> {
        let entry = crate::compat::cpp_try!(self.eh_unwind_entry(count));
        let attempt = self.innermost_try();
        if self.landing_dispatch_.len() <= entry as usize {
            crate::compat::cpp_try!(
                self.landing_dispatch_
                    .resize(entry.wrapping_add(1) as usize, 0)
            );
        }
        if self.landing_dispatch_.at(entry as usize) != 0 {
            return Ok(self.landing_dispatch_.at(entry as usize) - 1);
        }
        let dispatch = crate::compat::cpp_try!(self.new_block(BlockKind::CallUnwindDispatch));
        let mut block: ChainBlock<'u> = crate::compat::zeroed::zeroed();
        block.block = dispatch;
        block.unwinding = true;
        block.action = ChainAction::Dispatch;
        block.tail = entry;
        if let Some(attempt_index) = attempt {
            let attempt = self.eh_contexts_.at(attempt_index);
            block.has_try = true;
            block.statement = attempt.statement;
            block.chain_first = attempt.chain_first;
            block.chain_count = attempt.chain_count;
        }
        crate::compat::cpp_try!(self.chain_blocks_.push(block));
        let stored = dispatch.wrapping_add(1);
        self.landing_dispatch_.set_at(entry as usize, stored);
        Ok(dispatch)
    }

    #[inline(never)]
    pub fn result_landing(&self, depth: usize) -> Result<BlockId, EmissionFailure> {
        let contexts = !self.eh_contexts_.is_empty();
        let mut destroy: ChainBlock<'u> = crate::compat::zeroed::zeroed();
        destroy.block = crate::compat::cpp_try!(self.new_block(BlockKind::CleanupAction));
        destroy.unwinding = true;
        destroy.cleanup = self.returned_result_.get();
        destroy.tail = if contexts {
            crate::compat::cpp_try!(self.eh_unwind_entry(depth))
        } else {
            crate::compat::cpp_try!(self.unwind_entry(depth))
        };
        destroy.below = kNoId;
        crate::compat::cpp_try!(self.chain_blocks_.push(destroy));
        let attempt = if contexts { self.innermost_try() } else { None };
        let Some(attempt_index) = attempt else {
            return Ok(destroy.block);
        };
        let attempt = self.eh_contexts_.at(attempt_index);
        let mut dispatch: ChainBlock<'u> = crate::compat::zeroed::zeroed();
        dispatch.block = crate::compat::cpp_try!(self.new_block(BlockKind::CallUnwindDispatch));
        dispatch.unwinding = true;
        dispatch.action = ChainAction::Dispatch;
        dispatch.tail = destroy.block;
        dispatch.has_try = true;
        dispatch.statement = attempt.statement;
        dispatch.chain_first = attempt.chain_first;
        dispatch.chain_count = attempt.chain_count;
        crate::compat::cpp_try!(self.chain_blocks_.push(dispatch));
        Ok(dispatch.block)
    }

    #[inline(never)]
    pub fn place_eh_block(&self, block: &ChainBlock<'u>) -> Result<(), EmissionFailure> {
        match block.action {
            ChainAction::TryEntry => {
                for _ in 0..block.pops {
                    crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
                }
                if block.tail == kNoId {
                    crate::compat::cpp_try!(self.terminate(&make_instruction(
                        Opcode::Resume,
                        Type::scalar(TypeKind::Void),
                    )));
                } else {
                    crate::compat::cpp_try!(self.jump(block.tail));
                }
            }
            ChainAction::HandlerExit => {
                for _ in 1..block.pops {
                    crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
                }
                crate::compat::cpp_try!(self.call_end_catch(block.catch_unwind_throws));
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
                crate::compat::cpp_try!(self.jump(block.tail));
            }
            ChainAction::LexicalHandlerExit
            | ChainAction::LexicalTryEntry
            | ChainAction::LexicalDispatch
            | ChainAction::BodyEntry => {
                crate::compat::cpp_try!(self.place_lexical_block(block))
            }
            ChainAction::ReturnExit | ChainAction::ReturnObject => {
                crate::compat::cpp_try!(self.place_return_block(block))
            }
            ChainAction::Dispatch => {
                if block.has_try {
                    crate::compat::cpp_try!(self.emit_try_clauses(
                        block.statement,
                        block.chain_first,
                        block.chain_count,
                    ));
                }
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhCleanup, kNoId));
                crate::compat::cpp_try!(self.jump(block.tail));
            }
            _ => {}
        }
        Ok(())
    }

    pub fn throwing_end_catch(&self, contexts: usize, count: usize) -> Result<(), EmissionFailure> {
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
        let floor = if self.innermost_try_.get() != usize::MAX {
            self.eh_contexts_.at(self.innermost_try_.get()).floor
        } else {
            0
        };
        let mut entry = kNoId;
        if count > floor {
            entry = if self.eh_contexts_.is_empty() {
                crate::compat::cpp_try!(self.unwind_entry(count))
            } else {
                crate::compat::cpp_try!(self.region_landing(count))
            };
        }
        crate::compat::cpp_try!(self.eh_contexts_.insert_copy(&inner));
        self.innermost_try_.set(innermost);
        if entry != kNoId {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhTry, entry));
        }
        crate::compat::cpp_try!(self.call_end_catch(false));
        if entry != kNoId {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
        }
        Ok(())
    }

    pub fn exit_context(&self, index: usize) -> Result<(), EmissionFailure> {
        crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
        if self.eh_contexts_.at(index).is_try {
            return Ok(());
        }
        if self.eh_contexts_.at(index).end_throws {
            return self.throwing_end_catch(index, self.eh_contexts_.at(index).floor);
        }
        self.call_end_catch(false)
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn throw_statement(
        &self,
        operand: Option<Node<'u, Expr>>,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        crate::compat::cpp_try!(self.throw_object(operand, location, true));
        self.noreturn_exit()
    }

    pub fn throw_expression(&self, expr: Node<'u, ThrowExpr>) -> Result<(), EmissionFailure> {
        self.throw_object(expr.get().operand.get(), expr.base_.location, false)
    }

    pub fn throw_object(
        &self,
        operand: Option<Node<'u, Expr>>,
        location: u32,
        statement: bool,
    ) -> Result<(), EmissionFailure> {
        let pointer = self.program_.pointer_type();
        let void_type = Type::scalar(TypeKind::Void);
        let nested = !statement && self.full_expression_.get();
        let expression = !statement;
        let Some(operand) = operand else {
            if statement
                && !self.full_expression_.get()
                && !self.region_open_.get()
                && !self.chain_empty()
            {
                crate::compat::cpp_try!(
                    self.generated_slot(super::lowir_local_kinds_h::SlotKind::ThrowAlloc, pointer)
                );
            }
            if nested {
                crate::compat::cpp_try!(self.begin_call(true));
            }
            let base = self.arguments_.len();
            let callee = Value::symbol(crate::compat::cpp_try!(
                self.lowering_.runtime_function(RuntimeFunction::Rethrow)
            ));
            crate::compat::cpp_try!(self.emit_call(void_type, callee, base, kNoId, true, false));
            if nested {
                self.end_call(true);
            }
            if expression {
                crate::compat::cpp_try!(self.nested_throw_exit());
            }
            return Ok(());
        };
        let inner = WithoutParentheses(operand);
        let facts = inner.get().facts.get().must();
        let conversion = facts.conversion.borrow();
        let mut ty = if let Some(result) = conversion.and_then(|c| c.result.borrow()) {
            result.unqualified_type()
        } else {
            facts.r#type.get().must().unqualified_type()
        };
        if ty.kind == SemanticKind::Array {
            ty = crate::compat::cpp_try!(
                self.lowering_
                    .unit_graph()
                    .types
                    .pointer(ty.element_type().must())
            );
        } else if ty.kind == SemanticKind::Function {
            ty = crate::compat::cpp_try!(self.lowering_.unit_graph().types.pointer(ty));
        }
        if nested {
            crate::compat::cpp_try!(self.begin_call(true));
        }
        let mut base = self.arguments_.len();
        let size = crate::compat::cpp_try!(self.lowering_.size_of(ty, location));
        let size = crate::compat::cpp_try!(self.integer(Type::scalar(TypeKind::I64), size));
        crate::compat::cpp_try!(self.arguments_.push(size.value));
        let object;
        if expression {
            if nested {
                crate::compat::cpp_try!(
                    self.generated_slot(super::lowir_local_kinds_h::SlotKind::ThrowAlloc, pointer)
                );
            }
            if nested {
                crate::compat::cpp_try!(self.before_throwing_call());
            }
            if self.terminated_.get() {
                let block = crate::compat::cpp_try!(self.new_block(BlockKind::Unreachable));
                crate::compat::cpp_try!(self.place(block));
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
            let callee = Value::symbol(crate::compat::cpp_try!(
                self.lowering_
                    .runtime_function(RuntimeFunction::AllocateException)
            ));
            object = Value::temp(crate::compat::cpp_try!(
                self.arguments_.with_range(base..base + 1, |args| self
                    .builder_
                    .call(pointer, callee, args, kNoId, 0, 0),)
            ));
            self.arguments_.truncate(base);
        } else {
            object = crate::compat::cpp_try!(self.throw_allocation(base, statement));
        }
        if nested {
            self.end_call(true);
        }
        crate::compat::cpp_try!(self.exception_object(operand, ty, object, statement, location));
        if nested {
            crate::compat::cpp_try!(self.begin_call(true));
        } else if statement && !self.full_expression_.get() {
            crate::compat::cpp_try!(self.open_region(false, false));
        }
        base = self.arguments_.len();
        crate::compat::cpp_try!(self.arguments_.push(object));
        let information = crate::compat::cpp_try!(self.lowering_.exception_type_information(ty));
        let address = crate::compat::cpp_try!(self.address_of_symbol(information));
        crate::compat::cpp_try!(self.arguments_.push(address));
        crate::compat::cpp_try!(self.lowering_.thrown_type(ty));
        if let Some(entity) = Self::object_class(ty)
            && let Some(destructor) = entity.destructor.get()
            && !destructor.trivial.get()
        {
            crate::compat::cpp_try!(self.lowering_.demand(destructor, EntryVariant::Complete));
            let symbol = crate::compat::cpp_try!(
                self.lowering_
                    .entry_symbol(destructor, EntryVariant::Complete)
            );
            let address = crate::compat::cpp_try!(self.address_of_symbol(symbol));
            crate::compat::cpp_try!(self.arguments_.push(address));
        } else {
            let zero = crate::compat::cpp_try!(self.integer(pointer, 0));
            crate::compat::cpp_try!(self.arguments_.push(zero.value));
        }
        let callee = Value::symbol(crate::compat::cpp_try!(
            self.lowering_.runtime_function(RuntimeFunction::Throw)
        ));
        crate::compat::cpp_try!(self.emit_call(void_type, callee, base, kNoId, true, false));
        if nested {
            self.end_call(true);
        }
        if expression {
            crate::compat::cpp_try!(self.nested_throw_exit());
        }
        Ok(())
    }

    pub fn exception_object(
        &self,
        thrown: Node<'u, Expr>,
        ty: &'u SemanticType,
        object: Value,
        statement: bool,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let first = self.cleanups_.len();
        let began = statement
            && crate::compat::cpp_try!(self.begin_full_expression(Some(thrown), false, false));
        let saved = if statement {
            self.full_root(Some(thrown))
        } else {
            None
        };
        if Self::object_class(ty).is_some() {
            let conversion = WithoutParentheses(thrown)
                .get()
                .facts
                .get()
                .must()
                .conversion
                .borrow();
            crate::compat::cpp_try!(self.initialize_from(thrown, conversion, object, location));
        } else {
            let mut place: Place = crate::compat::zeroed::zeroed();
            place.storage = object;
            let value =
                crate::compat::cpp_try!(self.operand(thrown, ConversionContext::Initialization));
            let value = crate::compat::cpp_try!(self.fit(&value, ty));
            let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
            crate::compat::cpp_try!(self.store(storage, &value, &place));
        }
        if !statement {
            return Ok(());
        }
        self.choice_root_.set(saved);
        crate::compat::cpp_try!(self.destroy_temporaries(first, true, None));
        crate::compat::cpp_try!(self.end_full_expression(began));
        Ok(())
    }

    pub fn throw_allocation(&self, base: usize, statement: bool) -> Result<Value, EmissionFailure> {
        let pointer = self.program_.pointer_type();
        let callee = Value::symbol(crate::compat::cpp_try!(
            self.lowering_
                .runtime_function(RuntimeFunction::AllocateException)
        ));
        let region = statement
            && !self.full_expression_.get()
            && !self.region_open_.get()
            && !self.chain_empty();
        if !region {
            return self.emit_call(pointer, callee, base, kNoId, true, false);
        }
        crate::compat::cpp_try!(self.open_region(false, false));
        let value = RValue {
            value: crate::compat::cpp_try!(
                self.emit_call(pointer, callee, base, kNoId, true, false)
            ),
            r#type: pointer,
        };
        let mut spill: Place = crate::compat::zeroed::zeroed();
        spill.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(super::lowir_local_kinds_h::SlotKind::ThrowAlloc, pointer)
        ));
        crate::compat::cpp_try!(self.store(pointer, &value, &spill));
        self.region_end_kind_.set(BlockKind::ThrowAllocUnwindEnd);
        crate::compat::cpp_try!(self.close_region());
        self.region_end_kind_.set(BlockKind::CallUnwindEnd);
        Ok(crate::compat::cpp_try!(self.load(pointer, &spill)).value)
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn try_statement(&self, stmt: Node<'u, TryStmt>) -> Result<(), EmissionFailure> {
        let enclosing = crate::compat::cpp_try!(self.begin_try(stmt));
        crate::compat::cpp_try!(self.compound(stmt.get().body.get().must()));
        self.end_try(enclosing, None)
    }

    #[inline(never)]
    pub fn end_try(
        &self,
        enclosing: usize,
        coroutine: Option<&'u CoroutineFacts>,
    ) -> Result<(), EmissionFailure> {
        let context = self.eh_contexts_.last().must();
        let stmt = context.statement;
        if !self.terminated_.get() {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
            crate::compat::cpp_try!(self.jump(context.end));
        }
        self.eh_contexts_.pop();
        self.restore_chain_memos();
        self.innermost_try_.set(enclosing);
        crate::compat::cpp_try!(self.place(context.dispatch));
        crate::compat::cpp_try!(self.emit_try_clauses(
            context.statement,
            context.chain_first,
            context.chain_count,
        ));
        if context.unwinds && !Self::catches_all(stmt) {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhCleanup, kNoId));
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
        }
        crate::compat::cpp_try!(self.jump(context.entry));
        crate::compat::cpp_try!(self.place(context.entry));
        let emit_case = |written: Option<&'u Handler>| -> Result<(), EmissionFailure> {
            let pointer = self.program_.pointer_type();
            let i32 = Type::scalar(TypeKind::I32);
            let exception = RValue {
                value: crate::compat::cpp_try!(
                    self.emit_value(make_instruction(Opcode::Exception, pointer), pointer)
                ),
                r#type: pointer,
            };
            let selector = RValue {
                value: crate::compat::cpp_try!(self.emit_value(
                    make_instruction(Opcode::ExceptionSelector, i32),
                    Type::scalar(TypeKind::I64),
                )),
                r#type: i32,
            };
            let body = crate::compat::cpp_try!(self.new_block(BlockKind::CatchBody));
            let next = crate::compat::cpp_try!(self.new_block(BlockKind::CatchNext));
            let landing = crate::compat::cpp_try!(self.new_block(BlockKind::CatchCleanup));
            let number = match written {
                Some(written) => crate::compat::cpp_try!(self.handler_selector(written)),
                None => crate::compat::cpp_try!(
                    self.handler_selector_key(std::ptr::from_ref(&COROUTINE_HANDLER_KEY).cast())
                ),
            };
            let number = crate::compat::cpp_try!(self.integer(i32, number as u64));
            let test = crate::compat::cpp_try!(self.compare(
                super::lowir_types_h::ComparePredicate::Eq,
                i32,
                &selector,
                &number,
            ));
            crate::compat::cpp_try!(self.branch(&test, body, next));
            crate::compat::cpp_try!(self.place(body));
            crate::compat::cpp_try!(
                self.handler(stmt, written, &exception, landing, &context, coroutine)
            );
            crate::compat::cpp_try!(self.place(landing));
            crate::compat::cpp_try!(self.handler_landing(&context));
            crate::compat::cpp_try!(self.place(next));
            Ok(())
        };
        if let Some(stmt_node) = stmt {
            for written in stmt_node.get().handlers.iter() {
                crate::compat::cpp_try!(emit_case(Some(written)));
            }
        } else {
            crate::compat::cpp_try!(emit_case(None));
        }
        crate::compat::cpp_try!(self.unmatched(&context));
        self.place(context.end)
    }

    #[inline(never)]
    pub fn handler(
        &self,
        stmt: Option<Node<'u, TryStmt>>,
        written: Option<&'u Handler>,
        exception: &RValue,
        landing: BlockId,
        attempt: &EhContext<'u>,
        coroutine: Option<&'u CoroutineFacts>,
    ) -> Result<(), EmissionFailure> {
        let pointer = self.program_.pointer_type();
        let base = self.arguments_.len();
        crate::compat::cpp_try!(self.arguments_.push(exception.value));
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
        let callee =
            crate::compat::cpp_try!(self.lowering_.runtime_function(RuntimeFunction::BeginCatch));
        let caught = RValue {
            value: Value::temp(crate::compat::cpp_try!(self.arguments_.with_range(
                base..base + 1,
                |args| {
                    self.builder_
                        .call(pointer, Value::symbol(callee), args, kNoId, 0, 0)
                },
            ))),
            r#type: pointer,
        };
        self.arguments_.truncate(base);
        let variable = written
            .and_then(|written| written.exception.declared.get())
            .and_then(|binding| binding.entity.handle())
            .map(|entity| entity.cast::<super::entity_records_h::VariableEntity>());
        let mut record: Place = crate::compat::zeroed::zeroed();
        if variable.is_some() {
            record.storage = Value::slot(crate::compat::cpp_try!(
                self.generated_slot(super::lowir_local_kinds_h::SlotKind::Catch, pointer)
            ));
            crate::compat::cpp_try!(self.store(pointer, &caught, &record));
        }
        crate::compat::cpp_try!(self.emit_marker(Opcode::EhCleanup, landing));
        self.eh_stack_count_
            .set(self.eh_stack_count_.get().wrapping_add(1));
        let stack = self.eh_stack_count_.get();
        let ty = written.and_then(|written| {
            let declaration = &written.exception;
            if declaration.ellipsis {
                None
            } else {
                declaration.r#type.get().map(|ty| {
                    if ty.is_reference() {
                        ty.element_type().must()
                    } else {
                        ty
                    }
                })
            }
        });
        let end_throws = match ty {
            Some(ty) => crate::compat::cpp_try!(self.destructor_may_throw(ty)),
            None => false,
        };
        let catch_unwind_throws =
            ty.is_none_or(|ty| super::conversions_h::ClassOfRef(ty).is_some());
        let context = EhContext {
            is_try: false,
            catch_unwind_throws,
            floor: self.cleanups_.len(),
            statement: stmt,
            dispatch: attempt.dispatch,
            entry: attempt.entry,
            end: attempt.end,
            chain: [0, 0],
            landing,
            stack,
            chain_stack: 0,
            lexical: 0,
            lexical_stack: 0,
            chain_first: 0,
            chain_count: 0,
            unwinds: false,
            end_throws,
            return_exit: 0,
            key: match written {
                Some(written) => std::ptr::from_ref(written).cast(),
                None => std::ptr::from_ref(&COROUTINE_HANDLER_KEY).cast(),
            },
        };
        if let Some(ty) = ty {
            crate::compat::cpp_try!(self.lowering_.caught_type(ty));
        }
        crate::compat::cpp_try!(self.save_chain_memos());
        crate::compat::cpp_try!(self.eh_contexts_.push(context));
        let depth = self.cleanups_.len();
        if let Some(variable) = variable {
            crate::compat::cpp_try!(self.catch_variable(
                variable,
                &caught,
                &record,
                written.must().body.get().must().base_.location,
            ));
        }
        if let Some(facts) = coroutine {
            use super::coroutine_exceptions_cpp::{CoroutineExceptionDemands, CoroutineFrameField};
            crate::compat::cpp_try!(self.lower_coroutine_exception(CoroutineExceptionDemands {
                field: |field| {
                    self.coroutine_body_
                        .with_top_mut(|body| {
                            let offset = match field {
                                CoroutineFrameField::InitialResumed => body.initial_resumed_offset,
                                CoroutineFrameField::Resume => body.resume_offset,
                                CoroutineFrameField::State => body.state_offset,
                            };
                            (body.address, offset)
                        })
                        .must()
                },
                rethrow: || {
                    self.throw_statement(
                        None,
                        facts.initial.get().must().source.get().must().location,
                    )
                },
                unhandled: || {
                    let call = facts.unhandled_exception.node().must();
                    Ok((call, self.may_throw(Some(call))?))
                },
                count: || {
                    self.coroutine_body_
                        .with_top_mut(|body| body.suspensions.len())
                        .must()
                },
                destroy: || {
                    self.coroutine_body_
                        .with_top_mut(|body| body.destroy)
                        .must()
                },
                push: |point| {
                    self.coroutine_body_
                        .with_top_mut(|body| vector::push(&mut body.suspensions, point))
                        .must()
                },
                begin: |call| self.begin_full_expression(Some(call), true, false),
                discard: |call| self.discard(call),
                cleanup: |first| self.destroy_temporaries(first, true, None),
            }));
        } else {
            crate::compat::cpp_try!(self.compound(written.must().body.get().must()));
        }
        crate::compat::cpp_try!(self.leave_scope(depth));
        if !self.terminated_.get()
            && self.rethrow_handlers_.get()
            && let Some(stmt) = stmt
            && self
                .function()
                .must()
                .body
                .borrow()
                .must()
                .try_block
                .get()
                .is_some_and(|try_block| std::ptr::eq(stmt.as_ptr(), try_block.as_ptr()))
        {
            crate::compat::cpp_try!(
                self.throw_statement(None, written.must().body.get().must().base_.location)
            );
        }
        if !self.terminated_.get() && context.end_throws {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
            crate::compat::cpp_try!(
                self.throwing_end_catch(self.eh_contexts_.len() - 1, self.cleanups_.len())
            );
            crate::compat::cpp_try!(self.jump(attempt.end));
            if !self.chain_blocks_.is_empty() {
                crate::compat::cpp_try!(self.place_chain_blocks());
            }
        } else if !self.terminated_.get() {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
            crate::compat::cpp_try!(self.call_end_catch(false));
            crate::compat::cpp_try!(self.jump(attempt.end));
        }
        self.eh_contexts_.pop();
        self.restore_chain_memos();
        Ok(())
    }

    pub fn catch_variable(
        &self,
        variable: GraphRef<'u, super::entity_records_h::VariableEntity>,
        caught: &RValue,
        record: &Place,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let ty = variable.get().base.r#type.get().must();
        let reference = ty.is_reference();
        let mut local = super::function_lowering_h::Local {
            slot: 0,
            reference,
            captured: false,
            address: crate::compat::zeroed::zeroed(),
            depth: 0,
        };
        let storage = if reference {
            self.program_.pointer_type()
        } else {
            crate::compat::cpp_try!(self.lowering_.storage_type(ty))
        };
        let name = if let Some(ident) = variable.base.name.borrow() {
            crate::compat::cpp_try!(self.lowering_.intern_bytes(ident.spelling_bytes()))
        } else {
            0
        };
        local.slot = crate::compat::cpp_try!(self.new_slot(name, storage));
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = Value::slot(local.slot);
        crate::compat::cpp_try!(
            self.local_index_
                .set(variable.as_ptr().cast(), self.locals_.len() as u32)
        );
        crate::compat::cpp_try!(self.locals_.push(local));
        let index = self.locals_.len() - 1;
        if reference && ty.element_type().must().unqualified_type().kind == SemanticKind::Pointer {
            let pointer = self.program_.pointer_type();
            crate::compat::cpp_try!(self.store(pointer, caught, record));
            let address = RValue {
                value: crate::compat::cpp_try!(self.address_of(record)),
                r#type: pointer,
            };
            crate::compat::cpp_try!(self.store(storage, &address, &place));
            return Ok(());
        }
        if reference || ty.unqualified_type().kind == SemanticKind::Pointer {
            crate::compat::cpp_try!(self.store(storage, caught, &place));
            return Ok(());
        }
        let entity = Self::object_class(ty);
        if entity.is_none() {
            let mut object: Place = crate::compat::zeroed::zeroed();
            object.storage = caught.value;
            let value = crate::compat::cpp_try!(self.load(storage, &object));
            crate::compat::cpp_try!(self.store(storage, &value, &place));
            return Ok(());
        }
        let first = self.cleanups_.len();
        let host = self.lowering_.platform_exception_lifetimes();
        if let Some(constructor) = variable.get().constructor.get() {
            if crate::compat::cpp_try!(self.call_may_throw(Some(constructor))) && host {
                let guard =
                    crate::compat::cpp_try!(self.new_block(BlockKind::LexicalCleanupTerminate));
                let next = crate::compat::cpp_try!(self.new_block(BlockKind::CallUnwindEnd));
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhTry, guard));
                self.region_open_.set(true);
                let stored = self.explicit_regions_.get().wrapping_add(u32::from(host));
                self.explicit_regions_.set(stored);
                let address = crate::compat::cpp_try!(self.address_of(&place));
                crate::compat::cpp_try!(self.construct_from(
                    constructor,
                    address,
                    caught.value,
                    location,
                ));
                let stored = self.explicit_regions_.get().wrapping_sub(u32::from(host));
                self.explicit_regions_.set(stored);
                self.region_open_.set(false);
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
                crate::compat::cpp_try!(self.jump(next));
                crate::compat::cpp_try!(self.place(guard));
                crate::compat::cpp_try!(self.emit_terminate());
                crate::compat::cpp_try!(self.place(next));
            } else {
                self.explicit_regions_
                    .set(self.explicit_regions_.get().wrapping_add(1));
                let address = crate::compat::cpp_try!(self.address_of(&place));
                crate::compat::cpp_try!(self.construct_from(
                    constructor,
                    address,
                    caught.value,
                    location,
                ));
                self.explicit_regions_
                    .set(self.explicit_regions_.get().wrapping_sub(1));
            }
        }
        if host {
            crate::compat::cpp_try!(self.destroy_temporaries(first, true, None));
        }
        if Self::needs_destruction(ty) {
            let mut cleanup: Cleanup<'u> = crate::compat::zeroed::zeroed();
            cleanup.storage = place.storage;
            cleanup.r#type = Some(ty);
            cleanup.variable = Some(variable.upcast());
            cleanup.unwind = kNoId;
            cleanup.shared_return = kNoId;
            cleanup.conditional = kNoId;
            cleanup.temporary = false;
            crate::compat::cpp_try!(self.cleanups_.push(cleanup));
        }
        let stored = self.cleanups_.len();
        self.locals_.update_at(index, |updated| {
            updated.depth = stored;
        });
        Ok(())
    }

    pub fn handler_landing(&self, attempt: &EhContext<'u>) -> Result<(), EmissionFailure> {
        if let Some(outer_index) = self.innermost_try() {
            let outer = self.eh_contexts_.at(outer_index);
            crate::compat::cpp_try!(self.emit_try_clauses(
                outer.statement,
                outer.chain_first,
                outer.chain_count,
            ));
        }
        if self.body_target_.get() != kNoId {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhCleanup, kNoId));
        }
        crate::compat::cpp_try!(self.call_end_catch(attempt.catch_unwind_throws));
        crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
        self.leave_contexts(0)
    }

    pub fn unmatched(&self, attempt: &EhContext<'u>) -> Result<(), EmissionFailure> {
        if Self::catches_all(attempt.statement) {
            let mut c = 0;
            while c < self.eh_contexts_.len() {
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
                c += 1;
            }
            crate::compat::cpp_try!(self.emit_resume(true));
            return Ok(());
        }
        self.leave_contexts(0)
    }

    pub fn leave_contexts(&self, mut extra: u32) -> Result<(), EmissionFailure> {
        let mut top = self.cleanups_.len();
        let mut c = self.eh_contexts_.len();
        while c > 0 && !self.eh_contexts_.at(c - 1).is_try {
            let index = c - 1;
            let mut i = top;
            while i > self.eh_contexts_.at(index).floor {
                i -= 1;
                let cleanup = self.cleanups_.at(i);
                crate::compat::cpp_try!(self.destroy_local(&cleanup, kNoId, true));
            }
            top = self.eh_contexts_.at(index).floor;
            while extra > 0 {
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
                extra -= 1;
            }
            crate::compat::cpp_try!(
                self.call_end_catch(self.eh_contexts_.at(index).catch_unwind_throws)
            );
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
            c -= 1;
        }
        let floor = if c > 0 {
            self.eh_contexts_.at(c - 1).floor
        } else {
            0
        };
        let mut i = top;
        while i > floor {
            i -= 1;
            let cleanup = self.cleanups_.at(i);
            crate::compat::cpp_try!(self.destroy_local(&cleanup, kNoId, true));
        }
        let body = self.body_unwind_target();
        if body != kNoId {
            while extra > 0 {
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
                extra -= 1;
            }
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
            crate::compat::cpp_try!(self.jump(body));
            return Ok(());
        }
        if c == 0 {
            while extra > 0 {
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
                extra -= 1;
            }
            crate::compat::cpp_try!(self.emit_resume(false));
            return Ok(());
        }
        if self.function_try_subobjects_at(c - 1) {
            while extra > 0 {
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
                extra -= 1;
            }
            crate::compat::cpp_try!(self.terminate(&make_instruction(
                Opcode::Resume,
                Type::scalar(TypeKind::Void),
            )));
            return Ok(());
        }
        let mut pops = extra.wrapping_add(1);
        while pops > 0 {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
            pops -= 1;
        }
        self.jump(self.eh_contexts_.at(c - 1).entry)
    }
}
