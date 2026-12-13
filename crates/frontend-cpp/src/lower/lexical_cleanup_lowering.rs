//! Translation of dev/src/lower/lexical_cleanup_lowering.cpp.
//! Original lexical chains, whole-body queries and deferred/return consumers.
#![forbid(unsafe_code)]

use super::ast_declarations_h::{Decl, SimpleDecl};
use super::ast_expressions_h::Expr;
use super::ast_statements_h::*;
use super::ast_types_h::{Initializer, InitializerKind};
use super::binding_records_h::VariableInitializer;
use super::entity_records_h::{Entity, VariableEntity};
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{ChainAction, ChainBlock, EhElement, FunctionLowering};
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::{BlockId, kNoId};
use super::lowir_local_kinds_h::BlockKind;
use super::lowir_types_h::{Opcode, Type, TypeKind};
use super::semantic_types_h::TypeKind as SemanticKind;
use crate::compat::derived::GraphRef;
use crate::compat::node::{Must as _, Node, OptRef};
use crate::compat::{BadAlloc, vector};

fn reference_operand<'u>(
    binding: GraphRef<'u, Entity>,
    written: &'u OptRef<Initializer>,
) -> Option<Node<'u, Expr>> {
    let init = VariableInitializer(
        Some(binding),
        written.get().map(crate::compat::node::RefNode::get),
    )?;
    if init.kind == InitializerKind::Parenthesized {
        if init.arguments.len() == 1 {
            init.arguments.get(0).must().get()
        } else {
            None
        }
    } else {
        init.expression.get()
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub(super) fn lexical_entry(&self, count: usize) -> Result<BlockId, BadAlloc> {
        let attempt = self.innermost_try_.get();
        let floor = if attempt != usize::MAX {
            self.eh_contexts_.at(attempt).floor
        } else {
            0
        };
        let first_handler = if attempt != usize::MAX {
            self.innermost_try_.get().wrapping_add(1)
        } else {
            0
        };
        let stack = self.eh_contexts_.last().map_or(0, |context| context.stack);
        // Update only the selected cache row. No borrow into either owner
        // remains across a new_block or other emitter demand.
        let node = |element: EhElement| -> BlockId {
            if element.context != usize::MAX {
                let mut context = self.eh_contexts_.at(element.context);
                if context.lexical_stack != stack {
                    context.lexical = 0;
                    context.lexical_stack = stack;
                    self.eh_contexts_.set_at(element.context, context);
                }
                context.lexical
            } else {
                let mut cleanup = self.cleanups_.at(element.object);
                if cleanup.lexical_stack != stack {
                    cleanup.lexical = 0;
                    cleanup.lexical_stack = stack;
                    self.cleanups_.set_at(element.object, cleanup);
                }
                cleanup.lexical
            }
        };
        self.eh_elements_.clear();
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
                    key: 0,
                };
                tail = node(element);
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
                    key: 0,
                };
                tail = node(element);
                if tail == 0 {
                    crate::compat::cpp_try!(self.eh_elements_.push(element));
                }
                handler -= 1;
            }
        }
        if tail == 0 {
            let body = self.body_unwind_target();
            if body != kNoId {
                if self.lexical_resume_.get() == kNoId
                    || self.lexical_resume_stack_.get() != stack
                    || self.lexical_body_.get() != body
                {
                    {
                        let stored =
                            crate::compat::cpp_try!(self.new_block(BlockKind::LexicalUnwind));
                        self.lexical_resume_.set(stored);
                    }
                    self.lexical_resume_stack_.set(stack);
                    self.lexical_body_.set(body);
                    let mut block: ChainBlock<'u> = crate::compat::zeroed::zeroed();
                    block.block = self.lexical_resume_.get();
                    block.terminal = true;
                    block.unwinding = true;
                    block.action = ChainAction::BodyEntry;
                    block.pops = 1;
                    block.tail = body;
                    crate::compat::cpp_try!(self.lexical_pending_.push(block,));
                }
                tail = self.lexical_resume_.get();
            } else if attempt != usize::MAX {
                let element = EhElement {
                    object: usize::MAX,
                    context: self.innermost_try_.get(),
                    key: 0,
                };
                let mut made = node(element);
                if made == 0 {
                    made = crate::compat::cpp_try!(self.new_block(BlockKind::LexicalUnwind));
                    {
                        let mut updated = self.eh_contexts_.at(element.context);
                        updated.lexical = made;
                        self.eh_contexts_.set_at(element.context, updated);
                    }
                    let mut block: ChainBlock<'u> = crate::compat::zeroed::zeroed();
                    block.block = made;
                    block.terminal = true;
                    block.unwinding = true;
                    block.action = ChainAction::LexicalTryEntry;
                    block.tail = self.eh_contexts_.at(self.innermost_try_.get()).entry;
                    crate::compat::cpp_try!(self.lexical_pending_.push(block,));
                }
                tail = made;
            } else {
                if self.lexical_resume_.get() == kNoId
                    || self.lexical_resume_stack_.get() != stack
                    || self.lexical_body_.get() != kNoId
                {
                    {
                        let stored =
                            crate::compat::cpp_try!(self.new_block(BlockKind::LexicalUnwind));
                        self.lexical_resume_.set(stored);
                    }
                    self.lexical_resume_stack_.set(stack);
                    self.lexical_body_.set(kNoId);
                    let mut block: ChainBlock<'u> = crate::compat::zeroed::zeroed();
                    block.block = self.lexical_resume_.get();
                    block.terminal = true;
                    block.unwinding = true;
                    crate::compat::cpp_try!(self.lexical_pending_.push(block,));
                }
                tail = self.lexical_resume_.get();
            }
        }
        let mut e = self.eh_elements_.len();
        while e != 0 {
            e -= 1;
            let element = self.eh_elements_.at(e);
            let block = crate::compat::cpp_try!(self.new_block(BlockKind::LexicalUnwind));
            let mut made: ChainBlock<'u> = crate::compat::zeroed::zeroed();
            made.block = block;
            made.unwinding = true;
            made.tail = tail;
            made.below = kNoId;
            if element.context != usize::MAX {
                made.action = ChainAction::LexicalHandlerExit;
                made.catch_unwind_throws =
                    self.eh_contexts_.at(element.context).catch_unwind_throws;
            } else {
                made.cleanup = self.cleanups_.at(element.object);
            }
            crate::compat::cpp_try!(self.lexical_pending_.push(made));
            // Source node(element) is demanded after the fallible push. Its
            // projection borrow ends before the next builder demand.
            node(element);
            if element.context != usize::MAX {
                {
                    let mut updated = self.eh_contexts_.at(element.context);
                    updated.lexical = block;
                    self.eh_contexts_.set_at(element.context, updated);
                }
            } else {
                {
                    let mut updated = self.cleanups_.at(element.object);
                    updated.lexical = block;
                    self.cleanups_.set_at(element.object, updated);
                }
            }
            tail = block;
        }
        Ok(tail)
    }

    pub(super) fn body_unwind_target(&self) -> BlockId {
        if self.body_target_.get() == kNoId {
            return kNoId;
        }
        if self.innermost_try_.get() != usize::MAX
            && (self.body_depth_.get() == 0 || self.innermost_try_.get() >= self.body_depth_.get())
        {
            return kNoId;
        }
        self.body_target_.get()
    }

    pub(super) fn body_terminal(&self, key: i32) -> Result<BlockId, BadAlloc> {
        let stack = self.eh_contexts_.last().map_or(0, |context| context.stack);
        if self.body_terminal_target_.get() != self.body_target_.get()
            || self.body_terminal_stack_.get() != stack
        {
            {
                let mut terminals = self.body_terminals_.get();
                terminals[1] = kNoId;
                terminals[0] = kNoId;
                self.body_terminals_.set(terminals);
            }
            self.body_terminal_target_.set(self.body_target_.get());
            self.body_terminal_stack_.set(stack);
        }
        if self.body_terminals_.get()[key as usize] == kNoId {
            {
                let stored = crate::compat::cpp_try!(self.new_block(BlockKind::CleanupResume));
                let mut terminals = self.body_terminals_.get();
                terminals[key as usize] = stored;
                self.body_terminals_.set(terminals);
            }
            let mut block: ChainBlock<'u> = crate::compat::zeroed::zeroed();
            block.block = self.body_terminals_.get()[key as usize];
            block.terminal = true;
            block.unwinding = true;
            block.action = ChainAction::BodyEntry;
            block.pops = (key + 1) as u32;
            block.tail = self.body_target_.get();
            crate::compat::cpp_try!(self.chain_blocks_.push(block));
        }
        Ok(self.body_terminals_.get()[key as usize])
    }

    #[inline(never)]
    pub(super) fn context_return_entry(&self) -> Result<BlockId, BadAlloc> {
        #[derive(Clone, Copy)]
        struct Element {
            object: usize,
            context: usize,
        }
        let mut missing = Vec::new();
        let mut tail = kNoId;
        let mut context = self.eh_contexts_.len();
        let mut i = self.cleanups_.len();
        while tail == kNoId {
            while context > 0 && self.eh_contexts_.at(context - 1).floor >= i && tail == kNoId {
                if self.eh_contexts_.at(context - 1).return_exit != 0 {
                    tail = self.eh_contexts_.at(context - 1).return_exit;
                } else {
                    crate::compat::cpp_try!(vector::push(
                        &mut missing,
                        Element {
                            object: usize::MAX,
                            context: context - 1,
                        },
                    ));
                }
                context -= 1;
            }
            if tail != kNoId || i == 0 {
                break;
            }
            if self.cleanups_.at(i - 1).shared_return != kNoId {
                tail = self.cleanups_.at(i - 1).shared_return;
            } else {
                crate::compat::cpp_try!(vector::push(
                    &mut missing,
                    Element {
                        object: i - 1,
                        context: usize::MAX,
                    },
                ));
            }
            i = i.wrapping_sub(1);
        }
        if tail == kNoId {
            if self.return_terminal_.get() == kNoId {
                {
                    let stored =
                        crate::compat::cpp_try!(self.new_block(BlockKind::ReturnCleanupTerminal));
                    self.return_terminal_.set(stored);
                }
                let mut terminal: ChainBlock<'u> = crate::compat::zeroed::zeroed();
                terminal.block = self.return_terminal_.get();
                terminal.terminal = true;
                crate::compat::cpp_try!(self.chain_blocks_.push(terminal));
            }
            tail = self.return_terminal_.get();
        }
        let mut e = missing.len();
        while e != 0 {
            e -= 1;
            let element = missing[e];
            if element.object != usize::MAX && self.cleanups_.at(element.object).result {
                {
                    let mut updated = self.cleanups_.at(element.object);
                    updated.shared_return = tail;
                    self.cleanups_.set_at(element.object, updated);
                }
                continue;
            }
            let mut made: ChainBlock<'u> = crate::compat::zeroed::zeroed();
            made.block = crate::compat::cpp_try!(self.new_block(if element.object != usize::MAX {
                BlockKind::ReturnCleanupAction
            } else {
                BlockKind::ReturnCleanupExit
            }));
            made.tail = tail;
            made.below = kNoId;
            if element.object != usize::MAX {
                made.action = ChainAction::ReturnObject;
                made.pops = element.object as u32;
                made.cleanup = self.cleanups_.at(element.object);
                {
                    let mut updated = self.cleanups_.at(element.object);
                    updated.shared_return = made.block;
                    self.cleanups_.set_at(element.object, updated);
                }
            } else {
                made.action = ChainAction::ReturnExit;
                made.pops = element.context as u32;
                {
                    let mut updated = self.eh_contexts_.at(element.context);
                    updated.return_exit = made.block;
                    self.eh_contexts_.set_at(element.context, updated);
                }
            }
            crate::compat::cpp_try!(self.chain_blocks_.push(made));
            tail = made.block;
        }
        Ok(tail)
    }

    pub fn place_lexical_blocks(&self) -> Result<(), EmissionFailure> {
        let mut blocks = Vec::new();
        self.lexical_pending_.swap(&mut blocks);
        let saved = self.lexical_placing_.get();
        self.lexical_placing_.set(true);
        crate::compat::cpp_try!(self.place_blocks(&blocks));
        self.lexical_placing_.set(saved);
        Ok(())
    }

    #[inline(never)]
    pub fn flush_deferred(&self) -> Result<(), EmissionFailure> {
        let mut blocks = Vec::new();
        self.deferred_.swap(&mut blocks);
        let segment = self.region_segment_.get();
        let stale = self.stale_region_.get();
        let nothrow = self.nothrow_segment_.get();
        self.nothrow_segment_.set(false);
        self.stale_region_.set(false);
        self.region_segment_.set(false);
        self.explicit_regions_
            .set(self.explicit_regions_.get().wrapping_add(1));
        for deferred in &blocks {
            crate::compat::cpp_try!(self.builder_.place_block(deferred.block));
            self.builder_.set_insertion_block(deferred.block);
            self.terminated_.set(false);
            let mut inner = Vec::new();
            let innermost = self.innermost_try_.get();
            if deferred.entry != kNoId && deferred.contexts < self.eh_contexts_.len() {
                crate::compat::cpp_try!(
                    self.eh_contexts_
                        .copy_tail_to(deferred.contexts, &mut inner)
                );
                self.eh_contexts_.truncate(deferred.contexts);
                self.innermost_try_.set(usize::MAX);
                let mut c = deferred.contexts;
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
            }
            if deferred.entry != kNoId {
                crate::compat::cpp_try!(self.open_detached_cleanup(deferred.entry));
            }
            crate::compat::cpp_try!(self.destroy_subobject(&deferred.subobject, 0, true));
            if deferred.tail != kNoId {
                crate::compat::cpp_try!(self.jump(deferred.tail));
            } else if deferred.entry != kNoId {
                crate::compat::cpp_try!(self.close_detached_cleanup(true));
            } else {
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
                let function_try = self.constructor_function_try_block();
                if function_try {
                    crate::compat::cpp_try!(self.terminate(&make_instruction(
                        Opcode::Resume,
                        Type::scalar(TypeKind::Void),
                    )));
                } else {
                    crate::compat::cpp_try!(self.emit_resume(false));
                }
            }
            if !inner.is_empty() {
                crate::compat::cpp_try!(self.eh_contexts_.insert_copy(&inner));
                self.innermost_try_.set(innermost);
            }
        }
        self.explicit_regions_
            .set(self.explicit_regions_.get().wrapping_sub(1));
        self.region_segment_.set(segment);
        self.stale_region_.set(stale);
        self.nothrow_segment_.set(nothrow);
        Ok(())
    }

    pub fn open_detached_cleanup(&self, entry: BlockId) -> Result<(), EmissionFailure> {
        let attempt = self.innermost_try_.get();
        if attempt != usize::MAX {
            // Read this context before emission, leaving no vector borrow.
            let attempt = self.eh_contexts_.at(attempt);
            crate::compat::cpp_try!(self.emit_try_clauses(
                attempt.statement,
                attempt.chain_first,
                attempt.chain_count
            ));
        }
        crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
        crate::compat::cpp_try!(self.jump(entry));
        self.place(entry)
    }

    pub fn close_detached_cleanup(&self, detached: bool) -> Result<(), EmissionFailure> {
        if !detached {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
            crate::compat::cpp_try!(self.emit_resume(false));
            return Ok(());
        }
        let attempt = self.innermost_try_.get();
        if attempt == usize::MAX {
            crate::compat::cpp_try!(self.emit_resume(false));
            return Ok(());
        }
        crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
        // The emit grows only the independent body. Read the retained index
        // here, at the original point after the fallible marker.
        self.jump(self.eh_contexts_.at(attempt).entry)
    }

    #[inline(never)]
    pub fn lexical_handler(
        &self,
        depth: usize,
        contexts: usize,
    ) -> Result<BlockId, EmissionFailure> {
        if !crate::compat::cpp_try!(self.cleanup_destructor_may_throw(depth)) {
            return Ok(kNoId);
        }
        let mut inner = Vec::new();
        let innermost = self.innermost_try_.get();
        if contexts < self.eh_contexts_.len() {
            crate::compat::cpp_try!(self.eh_contexts_.copy_tail_to(contexts, &mut inner));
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
        }
        let attempt = self.innermost_try_.get();
        let floor = if attempt == usize::MAX {
            0
        } else {
            self.eh_contexts_.at(attempt).floor
        };
        let first_handler = if attempt == usize::MAX {
            0
        } else {
            self.innermost_try_.get().wrapping_add(1)
        };
        let mut dispatch = kNoId;
        let returned = self.returning_result_.get();
        if depth > floor
            || self.eh_contexts_.len() > first_handler
            || self.body_unwind_target() != kNoId
            || returned
        {
            let entry = crate::compat::cpp_try!(self.lexical_entry(depth));
            let key = (entry as usize)
                .wrapping_mul(2)
                .wrapping_add(usize::from(returned));
            if self.lexical_dispatch_.len() <= key {
                crate::compat::cpp_try!(self.lexical_dispatch_.resize(key.wrapping_add(1), 0,));
            }
            if self.lexical_dispatch_.at(key) != 0 {
                dispatch = self.lexical_dispatch_.at(key) - 1;
            } else {
                dispatch =
                    crate::compat::cpp_try!(self.new_block(BlockKind::LexicalCleanupDispatch));
                {
                    let stored = dispatch.wrapping_add(1);
                    self.lexical_dispatch_.set_at(key, stored);
                }
                let mut block: ChainBlock<'u> = crate::compat::zeroed::zeroed();
                block.block = dispatch;
                block.unwinding = true;
                block.action = ChainAction::LexicalDispatch;
                block.tail = entry;
                if attempt != usize::MAX {
                    // lexical_entry/new_block do not resize the context vector.
                    let attempt = self.eh_contexts_.at(attempt);
                    block.has_try = true;
                    block.statement = attempt.statement;
                    block.chain_first = attempt.chain_first;
                    block.chain_count = attempt.chain_count;
                }
                if returned {
                    block.cleanup = self.returned_result_.get();
                }
                crate::compat::cpp_try!(self.lexical_pending_.push(block));
            }
        }
        if !inner.is_empty() {
            crate::compat::cpp_try!(self.eh_contexts_.insert_copy(&inner));
            self.innermost_try_.set(innermost);
        }
        Ok(dispatch)
    }

    #[inline(never)]
    pub fn place_lexical_block(&self, block: &ChainBlock<'u>) -> Result<(), EmissionFailure> {
        match block.action {
            ChainAction::LexicalHandlerExit => {
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
                crate::compat::cpp_try!(self.call_end_catch(block.catch_unwind_throws));
                crate::compat::cpp_try!(self.jump(block.tail));
            }
            ChainAction::LexicalTryEntry => {
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
                crate::compat::cpp_try!(self.jump(block.tail));
            }
            ChainAction::BodyEntry => {
                for _ in 0..block.pops {
                    crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
                }
                crate::compat::cpp_try!(self.jump(block.tail));
            }
            ChainAction::LexicalDispatch => {
                if block.has_try {
                    crate::compat::cpp_try!(self.emit_try_clauses(
                        block.statement,
                        block.chain_first,
                        block.chain_count,
                    ));
                }
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhCleanup, kNoId));
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
                if block.cleanup.r#type.is_some() {
                    crate::compat::cpp_try!(self.destroy_local(&block.cleanup, kNoId, true));
                }
                crate::compat::cpp_try!(self.jump(block.tail));
            }
            _ => {}
        }
        Ok(())
    }

    pub fn element_exit(&self) -> Result<(), EmissionFailure> {
        let body = self.body_unwind_target();
        if body == kNoId {
            return self.emit_resume(false);
        }
        crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
        crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
        self.jump(body)
    }

    pub fn place_return_block(&self, block: &ChainBlock<'u>) -> Result<(), EmissionFailure> {
        if block.action == ChainAction::ReturnExit {
            crate::compat::cpp_try!(self.exit_context(block.pops as usize));
            crate::compat::cpp_try!(self.jump(block.tail));
            return Ok(());
        }
        let mut contexts = 0;
        while contexts < self.eh_contexts_.len()
            && self.eh_contexts_.at(contexts).floor <= block.pops as usize
        {
            contexts += 1;
        }
        let handler = crate::compat::cpp_try!(self.lexical_handler(block.pops as usize, contexts));
        crate::compat::cpp_try!(self.destroy_local(&block.cleanup, handler, false));
        self.jump(block.tail)
    }

    #[inline(never)]
    pub fn detached_body(&self) -> Result<bool, EmissionFailure> {
        let function = self.function().must();
        if function.constructor.get()
            && function.copy_kind.get() == super::function_records_h::CopyKind::None
        {
            for init in self.constructor_plan_rows() {
                if let Some(member) = init.member.get()
                    && member.variable.get().must().r#type.get().must().kind == SemanticKind::Array
                    && let Some(constructor) = init.constructor.get()
                    && !constructor.trivial.get()
                    && crate::compat::cpp_try!(self.call_may_throw(Some(constructor)))
                {
                    return Ok(true);
                }
            }
        }
        let Some(body) = self.emitted_compound_body() else {
            return Ok(false);
        };
        self.body_unwinds(body.upcast(), &mut false)
    }

    fn unwind_condition(&self, condition: &'u Condition) -> Result<bool, EmissionFailure> {
        if let Some(declaration) = condition.declaration.get() {
            self.initializer_may_throw(declaration.get().initializer.get())
        } else {
            self.may_throw(condition.expression.get())
        }
    }

    fn simple_declaration_unwinds(
        &self,
        decl: Node<'u, Decl>,
        alive: &mut bool,
    ) -> Result<bool, EmissionFailure> {
        let Some(simple) = decl.downcast::<SimpleDecl>() else {
            return Ok(false);
        };
        for init in simple.get().declarators.iter() {
            if *alive && crate::compat::cpp_try!(self.declarator_may_throw(init)) {
                return Ok(true);
            }
            let Some(binding) = init.declared.get() else {
                continue;
            };
            if binding.kind != super::semantic_graph_h::BindingKind::Variable {
                continue;
            }
            let entity = binding.entity.handle().must();
            let variable = entity.cast::<VariableEntity>();
            if variable.is_extern.get()
                || variable.is_static.get()
                || variable.is_thread_local().get()
            {
                continue;
            }
            let ty = variable.get().base.r#type.get().must();
            if ty.is_reference() {
                let single = reference_operand(entity, &init.initializer);
                *alive = *alive
                    || if let Some(single) = single {
                        let resolved = Self::reference_initializer(single);
                        crate::compat::cpp_try!(self.extends_temporary(resolved))
                    } else {
                        false
                    };
                continue;
            }
            if !Self::needs_destruction(ty) {
                continue;
            }
            if crate::compat::cpp_try!(self.destructor_may_throw(ty)) {
                return Ok(true);
            }
            *alive = *alive
                || ty.kind == SemanticKind::Array
                || !crate::compat::cpp_try!(
                    self.lowering_
                        .destructor_does_nothing(Self::object_class(ty).must(), false)
                );
        }
        Ok(false)
    }

    fn body_unwinds(
        &self,
        stmt: Node<'u, Stmt>,
        alive: &mut bool,
    ) -> Result<bool, EmissionFailure> {
        crate::compat::cpp_try!(self.check_stack(stmt.location));
        match stmt.kind {
            StmtKind::Compound => {
                let mut inner = *alive;
                for item in compound_statements(stmt.cast::<CompoundStmt>()) {
                    if crate::compat::cpp_try!(self.body_unwinds(item, &mut inner)) {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            StmtKind::Ambiguous => self.body_unwinds(AmbiguousStmt::reading(stmt.cast()), alive),
            StmtKind::Try => Ok(true),
            StmtKind::Declaration => {
                let declaration = stmt.cast::<DeclarationStmt>();
                let decl = declaration.get().declaration.get().must();
                self.simple_declaration_unwinds(decl, alive)
            }
            StmtKind::If => {
                let branch = stmt.cast::<IfStmt>();
                if *alive && crate::compat::cpp_try!(self.unwind_condition(&branch.get().condition))
                {
                    return Ok(true);
                }
                let mut then_alive = *alive;
                let mut else_alive = *alive;
                Ok((!LiveThen(branch.get()).is_null()
                    && crate::compat::cpp_try!(
                        self.body_unwinds(branch.get().then_branch.get().must(), &mut then_alive)
                    ))
                    || (!LiveElse(branch.get()).is_null()
                        && crate::compat::cpp_try!(
                            self.body_unwinds(
                                branch.get().else_branch.get().must(),
                                &mut else_alive
                            )
                        )))
            }
            StmtKind::While | StmtKind::Switch => {
                let loop_ = stmt.cast::<ConditionalLoopStmt>();
                if *alive && crate::compat::cpp_try!(self.unwind_condition(&loop_.get().condition))
                {
                    return Ok(true);
                }
                let mut inner = *alive;
                self.body_unwinds(loop_.get().body.get().must(), &mut inner)
            }
            StmtKind::Do => {
                let loop_ = stmt.cast::<DoStmt>();
                let mut inner = *alive;
                Ok(
                    (*alive
                        && crate::compat::cpp_try!(self.may_throw(loop_.get().condition.get())))
                        || crate::compat::cpp_try!(
                            self.body_unwinds(loop_.get().body.get().must(), &mut inner)
                        ),
                )
            }
            StmtKind::For => {
                let loop_ = stmt.cast::<ForStmt>();
                let mut inner = *alive;
                if let Some(declaration) = loop_.get().init_declaration.get() {
                    crate::compat::cpp_try!(self.check_stack(stmt.location));
                    if crate::compat::cpp_try!(
                        self.simple_declaration_unwinds(declaration, &mut inner)
                    ) {
                        return Ok(true);
                    }
                }
                let condition = loop_.get().condition.get();
                if inner
                    && (crate::compat::cpp_try!(self.may_throw(loop_.get().init_expression.get()))
                        || crate::compat::cpp_try!(self.may_throw(loop_.get().iteration.get()))
                        || if let Some(condition) = condition {
                            crate::compat::cpp_try!(self.unwind_condition(condition.get()))
                        } else {
                            false
                        })
                {
                    return Ok(true);
                }
                self.body_unwinds(loop_.get().body.get().must(), &mut inner)
            }
            StmtKind::Case => {
                self.body_unwinds(stmt.cast::<CaseStmt>().get().body.get().must(), alive)
            }
            StmtKind::Default | StmtKind::Labeled => {
                self.body_unwinds(stmt.cast::<LabeledStmt>().get().body.get().must(), alive)
            }
            _ => Ok(*alive && crate::compat::cpp_try!(self.statement_may_throw(stmt))),
        }
    }
}
