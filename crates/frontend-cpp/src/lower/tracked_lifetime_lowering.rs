//! Translation of tracked_lifetime_lowering.cpp: guarded temporary lifetime owner.
#![forbid(unsafe_code)]

use super::aggregates_h::IsAggregateClass;
use super::ast_expressions_h::{
    BinaryExpr, BracedInitList, CallExpr, CastExpr, ConditionalExpr, Expr, ExprKind,
    FunctionalCastExpr, MemberExpr, NewExpr, SubscriptExpr, UnaryExpr,
};
use super::ast_types_h::InitializerKind;
use super::expression_facts_h::{ValueCategory, kFolded, kOperatorCall, kUserConverted};
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{
    CallMark, ChainBlock, ChainKind, FunctionLowering, TrackedLifetimes,
};
use super::lowir_instruction_h::{BlockId, InstId, Instruction, Value, kNoId};
use super::lowir_local_kinds_h::BlockKind;
use super::lowir_types_h::ValueKind as IrValueKind;
use super::semantic_types_h::Type as SemanticType;
use super::token_kind_h::TokenKind;
use crate::ast_expressions_h::WithoutParentheses;
use crate::compat::cpp_try;
use crate::compat::node::{Must as _, Node};
use std::ptr;

fn BuiltinLogical(e: Node<'_, Expr>) -> bool {
    if e.kind != ExprKind::Binary {
        return false;
    }
    let binary = e.cast::<BinaryExpr>();
    (binary.op == TokenKind::OP_LAND || binary.op == TokenKind::OP_LOR)
        && e.get()
            .facts
            .get()
            .is_none_or(|facts| facts.flags() & (kOperatorCall | kUserConverted) == 0)
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn branch_temporaries(
        &self,
        expr: Option<Node<'u, Expr>>,
        depth: u32,
    ) -> Result<bool, EmissionFailure> {
        let Some(expr) = expr else { return Ok(false) };
        if depth > 64 {
            return Ok(false);
        }
        let e = WithoutParentheses(expr);
        match e.kind {
            ExprKind::Conditional => {
                let choice = e.cast::<ConditionalExpr>();
                let object = e
                    .get()
                    .facts
                    .get()
                    .filter(|facts| facts.category() == ValueCategory::PRValue)
                    .and_then(|facts| facts.r#type.get())
                    .filter(|ty| ty.unqualified_type().class_entity().is_some());
                Ok(
                    cpp_try!(self.operand_temporaries(choice.get().then_expr.get(), object))
                        || cpp_try!(self.operand_temporaries(choice.get().else_expr.get(), object))
                        || cpp_try!(self.branch_temporaries(
                            choice.get().condition.get(),
                            depth.wrapping_add(1)
                        )),
                )
            }
            ExprKind::Binary | ExprKind::Assign => {
                let binary = e.cast::<BinaryExpr>();
                if (binary.op == TokenKind::OP_LAND || binary.op == TokenKind::OP_LOR)
                    && cpp_try!(self.creates_temporaries(
                        binary.get().right.get(),
                        None,
                        false,
                        None,
                    ))
                {
                    return Ok(true);
                }
                Ok(cpp_try!(
                    self.branch_temporaries(binary.get().left.get(), depth.wrapping_add(1))
                ) || cpp_try!(
                    self.branch_temporaries(binary.get().right.get(), depth.wrapping_add(1))
                ))
            }
            ExprKind::Unary => self.branch_temporaries(
                e.cast::<UnaryExpr>().get().operand.get(),
                depth.wrapping_add(1),
            ),
            ExprKind::Cast => self.branch_temporaries(
                e.cast::<CastExpr>().get().operand.get(),
                depth.wrapping_add(1),
            ),
            ExprKind::Call => {
                let call = e.cast::<CallExpr>().get();
                for i in 0..call.arguments.len() {
                    if cpp_try!(self.branch_temporaries(
                        call.arguments.get(i).must().get(),
                        depth.wrapping_add(1),
                    )) {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            _ => Ok(false),
        }
    }

    fn operand_temporaries(
        &self,
        operand: Option<Node<'u, Expr>>,
        object: Option<&'u SemanticType>,
    ) -> Result<bool, EmissionFailure> {
        let e = operand.map(WithoutParentheses);
        let entity = object.and_then(|ty| ty.unqualified_type().class_entity());
        let list: Option<&'u BracedInitList> = match e {
            Some(e) if e.kind == ExprKind::BracedInit => Some(e.cast::<BracedInitList>().get()),
            Some(e) if e.kind == ExprKind::FunctionalCast => {
                let cast = e.cast::<FunctionalCastExpr>().get();
                if let Some(braced) = cast.braced.get() {
                    Some(braced.get())
                } else {
                    cast.aggregate.get()
                }
            }
            _ => None,
        };
        let Some(list) = list else {
            return self.creates_temporaries(operand, None, false, object);
        };
        if !entity.is_some_and(IsAggregateClass) {
            return self.creates_temporaries(operand, None, false, object);
        }
        for i in 0..list.elements.len() {
            let element = list.elements.get(i).must().get();
            let item = WithoutParentheses(element.must());
            let ty = item.get().facts.get().and_then(|facts| facts.r#type.get());
            let made = if item.kind == ExprKind::BracedInit {
                cpp_try!(self.creates_temporaries(element, None, false, None))
            } else {
                cpp_try!(self.creates_temporaries(element, None, false, ty))
            };
            if made {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn guarded_temporaries(
        &self,
        expr: Option<Node<'u, Expr>>,
        root: bool,
        depth: u32,
    ) -> Result<bool, EmissionFailure> {
        let Some(expr) = expr else { return Ok(false) };
        if depth > 64 {
            return Ok(false);
        }
        let e = WithoutParentheses(expr);
        let Some(facts) = e.get().facts.get() else {
            return Ok(false);
        };
        if facts.flags() & kFolded != 0 {
            return Ok(false);
        }
        match e.kind {
            ExprKind::Conditional => {
                let choice = e.cast::<ConditionalExpr>();
                let prvalue = facts.category() == ValueCategory::PRValue;
                let object = if prvalue {
                    facts
                        .r#type
                        .get()
                        .filter(|ty| ty.unqualified_type().class_entity().is_some())
                } else {
                    None
                };
                if root
                    && let Some(result_root) = self.result_root_.get()
                    && (!prvalue
                        || facts
                            .r#type
                            .get()
                            .must()
                            .unqualified_type()
                            .class_entity()
                            .is_some_and(|cls| ptr::eq(cls, result_root)))
                {
                    return Ok(cpp_try!(self.guarded_temporaries(
                        choice.get().condition.get(),
                        false,
                        depth.wrapping_add(1),
                    )) || cpp_try!(self.guarded_temporaries(
                        choice.get().then_expr.get(),
                        true,
                        depth.wrapping_add(1),
                    )) || cpp_try!(self.guarded_temporaries(
                        choice.get().else_expr.get(),
                        true,
                        depth.wrapping_add(1),
                    )));
                }
                let guarded = !prvalue || object.is_some() || !root;
                if guarded
                    && (cpp_try!(self.operand_temporaries(choice.get().then_expr.get(), object))
                        || cpp_try!(self.operand_temporaries(choice.get().else_expr.get(), object)))
                {
                    return Ok(true);
                }
                Ok(cpp_try!(self.guarded_temporaries(
                    choice.get().condition.get(),
                    false,
                    depth.wrapping_add(1),
                )) || cpp_try!(self.guarded_temporaries(
                    choice.get().then_expr.get(),
                    false,
                    depth.wrapping_add(1),
                )) || cpp_try!(self.guarded_temporaries(
                    choice.get().else_expr.get(),
                    false,
                    depth.wrapping_add(1),
                )))
            }
            ExprKind::Binary | ExprKind::Assign => {
                let binary = e.cast::<BinaryExpr>();
                let mut value = false;
                if BuiltinLogical(e)
                    && !root
                    && !cpp_try!(self.literal_truth(binary.get().left.get().must(), &mut value))
                    && cpp_try!(self.creates_temporaries(
                        binary.get().right.get(),
                        None,
                        false,
                        None,
                    ))
                {
                    return Ok(true);
                }
                Ok(cpp_try!(self.guarded_temporaries(
                    binary.get().left.get(),
                    false,
                    depth.wrapping_add(1),
                )) || cpp_try!(self.guarded_temporaries(
                    binary.get().right.get(),
                    false,
                    depth.wrapping_add(1),
                )))
            }
            ExprKind::Unary | ExprKind::Postfix => self.guarded_temporaries(
                e.cast::<UnaryExpr>().get().operand.get(),
                false,
                depth.wrapping_add(1),
            ),
            ExprKind::Cast => self.guarded_temporaries(
                e.cast::<CastExpr>().get().operand.get(),
                false,
                depth.wrapping_add(1),
            ),
            ExprKind::Member => self.guarded_temporaries(
                e.cast::<MemberExpr>().get().base.node(),
                false,
                depth.wrapping_add(1),
            ),
            ExprKind::Subscript => {
                let sub = e.cast::<SubscriptExpr>().get();
                Ok(cpp_try!(
                    self.guarded_temporaries(sub.base.get(), false, depth.wrapping_add(1),)
                ) || cpp_try!(self.guarded_temporaries(
                    sub.index.get(),
                    false,
                    depth.wrapping_add(1),
                )))
            }
            ExprKind::Call => {
                let call = e.cast::<CallExpr>().get();
                if cpp_try!(self.guarded_temporaries(
                    call.callee.node(),
                    false,
                    depth.wrapping_add(1),
                )) {
                    return Ok(true);
                }
                for i in 0..call.arguments.len() {
                    if cpp_try!(self.guarded_temporaries(
                        call.arguments.get(i).must().get(),
                        false,
                        depth.wrapping_add(1),
                    )) {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            ExprKind::FunctionalCast => {
                let cast = e.cast::<FunctionalCastExpr>().get();
                for i in 0..cast.arguments.len() {
                    if cpp_try!(self.guarded_temporaries(
                        cast.arguments.get(i).must().get(),
                        false,
                        depth.wrapping_add(1),
                    )) {
                        return Ok(true);
                    }
                }
                self.guarded_temporaries(
                    cast.braced.get().map(Node::upcast),
                    false,
                    depth.wrapping_add(1),
                )
            }
            ExprKind::BracedInit => {
                let list = e.cast::<BracedInitList>().get();
                for i in 0..list.elements.len() {
                    if cpp_try!(self.guarded_temporaries(
                        list.elements.get(i).must().get(),
                        false,
                        depth.wrapping_add(1),
                    )) {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            ExprKind::New => {
                let allocation = e.cast::<NewExpr>();
                let mut made = false;
                if let Some(init) = allocation.get().initializer.get() {
                    let init = init.get();
                    if init.kind == InitializerKind::Parenthesized {
                        for i in 0..init.arguments.len() {
                            made = made
                                || cpp_try!(self.creates_temporaries(
                                    init.arguments.get(i).must().get(),
                                    None,
                                    false,
                                    None,
                                ));
                        }
                    } else {
                        let target = if facts.flags() & kFolded != 0 {
                            None
                        } else {
                            facts.target()
                        };
                        made = cpp_try!(self.creates_temporaries(
                            init.expression.get(),
                            None,
                            false,
                            target,
                        ));
                    }
                }
                Ok(made
                    && allocation.count.is_null()
                    && cpp_try!(self.tests_allocation(allocation)))
            }
            _ => Ok(false),
        }
    }

    #[inline(never)]
    pub fn begin_tracking(
        &self,
        exprs: &[Option<Node<'u, Expr>>],
        root: bool,
        discarded: bool,
    ) -> Result<(), EmissionFailure> {
        if !self.full_expression_.get()
            || self.tracked_.get().active
            || self.element_scopes_.get() != 0
            || self.static_initializer_.get()
            || self.lowering_.platform_exception_lifetimes()
            || self.body_unwind_target() != kNoId
            || self.lowering_.unit_graph().nontrivial_destructors.get() == 0
        {
            return Ok(());
        }
        let mut found = false;
        let mut i = 0;
        while i < exprs.len() && !found {
            found = cpp_try!(self.guarded_temporaries(exprs[i], root, 0));
            i += 1;
        }
        if !found {
            return Ok(());
        }
        let stored = TrackedLifetimes {
            active: true,
            made: false,
            construction: false,
            block: self.segment_block_.get(),
            after: self.segment_after_.get(),
            first_reset: kNoId,
            head: kNoId,
            floor: self.cleanups_.len(),
            markers: self.tracked_markers_.len(),
        };
        self.tracked_.set(stored);
        if discarded && self.chain_empty() {
            cpp_try!(self.open_region(true, true));
        }
        Ok(())
    }

    #[inline(always)]
    pub fn full_root(&self, expr: Option<Node<'u, Expr>>) -> Option<Node<'u, Expr>> {
        let saved = self.choice_root_.get();
        self.choice_root_.set(expr.map(WithoutParentheses));
        saved
    }

    pub fn branch_local(&self, expr: Node<'u, Expr>) -> bool {
        !self.tracked_.get().active
            && self
                .choice_root_
                .get()
                .is_some_and(|root| ptr::eq(WithoutParentheses(expr).as_ptr(), root.as_ptr()))
    }

    pub fn begin_guard_scope(&self) -> Result<(), EmissionFailure> {
        let previous = self.guard_scopes_.get();
        self.guard_scopes_
            .set(self.guard_scopes_.get().wrapping_add(1));
        if previous != 0 {
            return Ok(());
        }
        if self.terminated_.get() {
            let block = crate::compat::cpp_try!(self.new_block(BlockKind::Unreachable));
            crate::compat::cpp_try!(self.place(block));
        }
        {
            let stored = self.builder_.insertion_block();
            self.guard_block_.set(stored);
        }
        {
            let stored = self.builder_.last_instruction(self.guard_block_.get());
            self.guard_after_.set(stored);
        }
        Ok(())
    }

    #[inline(never)]
    pub fn track_reset(&self, clear: &Instruction) -> Result<(), EmissionFailure> {
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.lowering_
                .counters_
                .instructions
                .set(self.lowering_.counters_.instructions.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.lowering_.counters_.instructions.get();
                counter.pre_increment();
                self.lowering_.counters_.instructions.set(counter);
            }
        }
        let id = crate::compat::cpp_try!(self.builder_.insert_after(
            self.tracked_.get().block,
            self.tracked_.get().after,
            *clear,
        ));
        if self.tracked_.get().first_reset != kNoId {
            return Ok(());
        }
        {
            let mut value = self.tracked_.get();
            value.first_reset = id;
            self.tracked_.set(value);
        }
        // The source lambda rewrites the referenced position in place; here it
        // returns the position, unchanged unless it moved.
        let moved = |block: BlockId, after: InstId| -> InstId {
            if block == self.tracked_.get().block && after == self.tracked_.get().after {
                id
            } else {
                after
            }
        };
        self.segment_after_
            .set(moved(self.segment_block_.get(), self.segment_after_.get()));
        self.construction_after_.set(moved(
            self.construction_block_.get(),
            self.construction_after_.get(),
        ));
        self.guard_after_
            .set(moved(self.guard_block_.get(), self.guard_after_.get()));
        self.declared_start_after_.set(moved(
            self.declared_start_block_.get(),
            self.declared_start_after_.get(),
        ));
        let mut i = 0;
        while i < self.call_marks_.len() {
            let mut mark = self.call_marks_.at(i);
            mark.after = moved(mark.block, mark.after);
            self.call_marks_.set_at(i, mark);
            i += 1;
        }
        Ok(())
    }

    pub fn tracked_target(&self) -> Result<BlockId, EmissionFailure> {
        if self.tracked_.get().made {
            return Ok(self.tracked_.get().head);
        }
        if self.tracked_.get().head == kNoId {
            {
                let stored =
                    crate::compat::cpp_try!(self.new_block(BlockKind::ConditionalCleanupLanding));
                let mut value = self.tracked_.get();
                value.head = stored;
                self.tracked_.set(value);
            }
        }
        Ok(self.tracked_.get().head)
    }

    pub fn tracked_storage(&self, address: Value) -> Value {
        if !address.is(IrValueKind::Temp) {
            return address;
        }
        self.builder_.tracked_storage_address(address)
    }

    pub fn note_region(&self, marker: InstId) -> Result<(), EmissionFailure> {
        if !self.tracked_.get().active
            || self.tracked_.get().made
            || self.tracked_.get().head == kNoId
            || marker == kNoId
        {
            return Ok(());
        }
        let target = self.builder_.tracking_marker_target(marker);
        if target.is(IrValueKind::Block) && target.index == self.tracked_.get().head {
            crate::compat::cpp_try!(self.tracked_markers_.push(marker));
        }
        Ok(())
    }

    pub fn earliest_mark(&self) -> Option<CallMark> {
        if self.terminated_.get() {
            return None;
        }
        let block = self.builder_.insertion_block();
        for i in 0..self.call_marks_.len() {
            let mark = self.call_marks_.at(i);
            if mark.block == block && !mark.declared {
                return Some(mark);
            }
        }
        None
    }

    #[inline(never)]
    pub fn finish_tracking(&self) -> Result<(), EmissionFailure> {
        if !self.tracked_.get().active || self.tracked_.get().made {
            return Ok(());
        }
        {
            let mut value = self.tracked_.get();
            value.made = true;
            self.tracked_.set(value);
        }
        let count = self.cleanups_.len();
        let mut made: Vec<ChainBlock<'u>> = Vec::new();
        let head;
        if self.eh_contexts_.is_empty() {
            let mark = self.late_blocks_.len();
            head = crate::compat::cpp_try!(self.chain_entry(ChainKind::Conditional, None, count));
            crate::compat::cpp_try!(self.late_blocks_.assign_tail_to(mark, &mut made));
            self.late_blocks_.truncate(mark);
        } else {
            crate::compat::cpp_try!(self.save_chain_memos());
            let context = self.eh_contexts_.len() - 1;
            let stack = self.eh_contexts_.at(context).stack;
            self.eh_stack_count_
                .set(self.eh_stack_count_.get().wrapping_add(1));
            {
                let stored = self.eh_stack_count_.get();
                let mut updated = self.eh_contexts_.at(context);
                updated.stack = stored;
                self.eh_contexts_.set_at(context, updated);
            }
            let mark = self.chain_blocks_.len();
            head = crate::compat::cpp_try!(self.region_landing(count));
            crate::compat::cpp_try!(self.chain_blocks_.assign_tail_to(mark, &mut made));
            self.chain_blocks_.truncate(mark);
            {
                let mut updated = self.eh_contexts_.at(context);
                updated.stack = stack;
                self.eh_contexts_.set_at(context, updated);
            }
            self.restore_chain_memos();
            if !made.is_empty() {
                made.rotate_right(1);
            }
        }
        for block in &mut made {
            if block.cleanup.guarded {
                block.cleanup.storage = self.tracked_storage(block.cleanup.storage);
            }
        }
        for i in self.tracked_.get().floor..self.cleanups_.len() {
            if self.cleanups_.at(i).guarded
                && !self.cleanups_.at(i).temporary
                && !self.cleanups_.at(i).branched
            {
                {
                    let stored = self.cleanups_.at(i).made_at;
                    let mut updated = self.cleanups_.at(i);
                    updated.storage = stored;
                    self.cleanups_.set_at(i, updated);
                }
            }
        }
        for i in self.tracked_.get().markers..self.tracked_markers_.len() {
            self.builder_
                .set_tracking_marker_target(self.tracked_markers_.at(i), Value::block(head));
        }
        self.tracked_markers_.truncate(self.tracked_.get().markers);
        {
            let mut value = self.tracked_.get();
            value.head = head;
            self.tracked_.set(value);
        }
        self.place_tracked(&made)
    }

    fn place_tracked(&self, made: &[ChainBlock<'u>]) -> Result<(), EmissionFailure> {
        let block = self.builder_.insertion_block();
        let terminated = self.terminated_.get();
        let open = self.region_open_.get();
        let segment = self.region_segment_.get();
        let mut deferred = Vec::new();
        let mut lexical = Vec::new();
        let mut terminates = Vec::new();
        self.deferred_.swap(&mut deferred);
        self.lexical_pending_.swap(&mut lexical);
        self.pending_terminates_.swap(&mut terminates);
        self.region_open_.set(false);
        self.region_segment_.set(false);
        self.terminated_.set(true);
        let before = self.builder_.tracking_layout_len();
        crate::compat::cpp_try!(self.place_blocks(made));
        if !self.pending_terminates_.is_empty() {
            crate::compat::cpp_try!(self.place_terminates());
        }
        let mut at = before;
        loop {
            at = at.wrapping_sub(1);
            if at == usize::MAX
                || self.builder_.tracking_layout_block(at) == self.tracked_.get().block
            {
                break;
            }
        }
        if at != usize::MAX {
            self.builder_.rotate_tracking_layout(at + 1, before);
        }
        self.deferred_.swap(&mut deferred);
        self.lexical_pending_.swap(&mut lexical);
        self.pending_terminates_.swap(&mut terminates);
        self.region_open_.set(open);
        self.region_segment_.set(segment);
        self.terminated_.set(terminated);
        self.builder_.set_insertion_block(block);
        Ok(())
    }

    pub fn end_tracking(&self) -> Result<(), EmissionFailure> {
        if !self.tracked_.get().active {
            return Ok(());
        }
        crate::compat::cpp_try!(self.finish_tracking());
        for i in self.tracked_.get().floor..self.cleanups_.len() {
            let mut cleanup = self.cleanups_.at(i);
            if !cleanup.guarded || cleanup.temporary {
                continue;
            }
            cleanup.guarded = cleanup.branched;
            cleanup.unwind = kNoId;
            cleanup.shared_return = kNoId;
            cleanup.conditional = kNoId;
            cleanup.eh_marked = 0;
            cleanup.eh_unmarked = 0;
            cleanup.lexical = 0;
            self.cleanups_.set_at(i, cleanup);
        }
        {
            let mut value = self.tracked_.get();
            value.active = false;
            self.tracked_.set(value);
        }
        {
            let mut value = self.tracked_.get();
            value.made = false;
            self.tracked_.set(value);
        }
        Ok(())
    }
}
