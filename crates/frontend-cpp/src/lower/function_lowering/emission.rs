//! Function definitions, closure captures, emission and initialization entries.
use super::ast_expressions_h::{BracedInitList, Expr, ExprKind, FunctionalCastExpr};
use super::ast_types_h::{Initializer, InitializerKind};
use super::debug_info_h::DebugFailure;
use super::entity_records_h::{ClassEntity, VariableEntity};
use super::expression_facts_h::ValueCategory;
use super::function_lowering_h::{
    AutoInitEdge, AutoInitFlow, AutoInitLocal, ConversionContext, FunctionLowering,
    FunctionLoweringScope, FunctionLoweringState, Local, Place, RValue, StaticTemporaries,
    Subobject,
};
use super::function_records_h::FunctionEntity;
use super::fundamental_type_h::FundamentalType;
use super::lowir_builder_cpp::integer_literal;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_name_table_h::NameId;
use super::lowir_types_h::{
    BinaryOp, BranchPrediction, ComparePredicate, ConvertOp, MemoryOrder, Opcode, Type, TypeKind,
    UnaryOp, ValueKind,
};
use super::member_pointer_representation_cpp::AbiWordType;
use super::program_lowering_cpp::{BaseRouteFailure, ReleaseFailure};
use super::program_lowering_h::{EntryVariant, ProgramLowering, ResultAdjustment, UnitLowering};
use super::semantic_graph_h::ScopeKind;
use super::semantic_types_h::{Type as SemanticType, kAtomic, kVolatile};
use super::semantic_unit_h::ThrowSpecification;
use super::symbol_lowering_cpp::SymbolFailure;
use super::target_model_h::cxx_abi;
use super::token_kind_h::TokenKind;
use crate::compat::derived::GraphRef;
use crate::compat::node::{Must as _, Node, RefNode};
use crate::compat::{BadAlloc, vector};

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn begin_unit(&self) {
        self.local_index_.clear();
        self.locals_.clear();
        self.labels_.clear();
        self.auto_init_flow_.try_borrow_mut().must().reset(None);
        self.auto_init_current_.set(0);
    }

    pub fn block_targeted(&self, block: BlockId) -> Result<bool, BadAlloc> {
        self.builder_.with_body(|body| {
            let mut incoming = Vec::new();
            crate::compat::cpp_try!(vector::resize(&mut incoming, body.blocks.len(), 0u8));
            let mut i = 0;
            while i < self.folded_targets_.len() {
                incoming[self.folded_targets_.at(i) as usize] = 1;
                i += 1;
            }
            let entry = body.layout[0];
            let mark = |target: Value, changed: &mut bool, incoming: &mut [u8]| {
                if target.is(ValueKind::Block) && incoming[target.index as usize] == 0 {
                    incoming[target.index as usize] = 1;
                    *changed = true;
                }
            };
            let mut changed = true;
            while changed {
                changed = false;
                for &at in &body.layout {
                    let source = at == entry || incoming[at as usize] != 0;
                    let mut i = body.blocks[at as usize].first;
                    while i != kNoId {
                        let inst = &body.instructions[i as usize];
                        match inst.op {
                            Opcode::Jump => {
                                if source {
                                    mark(inst.ops[0], &mut changed, &mut incoming);
                                }
                            }
                            Opcode::EhTry | Opcode::EhCleanup => {
                                mark(inst.ops[0], &mut changed, &mut incoming);
                            }
                            Opcode::Branch => {
                                mark(inst.ops[1], &mut changed, &mut incoming);
                                mark(inst.ops[2], &mut changed, &mut incoming);
                            }
                            Opcode::Switch => {
                                mark(inst.ops[1], &mut changed, &mut incoming);
                                let mut e = 1u32;
                                while e < inst.extra_count {
                                    mark(
                                        body.operands[inst.extra_first.wrapping_add(e) as usize],
                                        &mut changed,
                                        &mut incoming,
                                    );
                                    e = e.wrapping_add(2);
                                }
                            }
                            _ => {}
                        }
                        i = body.instructions[i as usize].next;
                    }
                }
            }
            Ok(incoming[block as usize] != 0)
        })
    }

    pub fn new_block(&self, kind: BlockKind) -> Result<BlockId, BadAlloc> {
        let counters = self.lowering_.counters_mut();
        #[cfg(not(feature = "telemetry-off"))]
        {
            counters.blocks.set(counters.blocks.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = counters.blocks.get();
                counter.pre_increment();
                counters.blocks.set(counter);
            }
        }
        self.builder_.add_block(0, kind)
    }

    pub fn mark_untyped(&self, address: Value) -> Result<(), BadAlloc> {
        if address.kind != ValueKind::Temp {
            return Ok(());
        }
        if address.index as usize >= self.untyped_addresses_.len() {
            crate::compat::cpp_try!(
                self.untyped_addresses_
                    .resize(address.index.wrapping_add(1) as usize, 0,)
            );
        }
        self.untyped_addresses_.set_at(address.index as usize, 1);
        Ok(())
    }

    pub fn new_slot(&self, mut name: NameId, r#type: Type) -> Result<SlotId, BadAlloc> {
        if name == 0 {
            name = self.lowering_.unnamed_slot_name();
        }
        let mut kind = SlotKind::Plain;
        if self.lowering_.range_for_name(name) {
            kind = SlotKind::RangeFor;
        } else if !crate::compat::cpp_try!(self.lowering_.claim_slot_name(name, self.slot_scope_,))
        {
            kind = SlotKind::Shadow;
        }
        let counters = self.lowering_.counters_mut();
        #[cfg(not(feature = "telemetry-off"))]
        {
            counters.slots.set(counters.slots.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = counters.slots.get();
                counter.pre_increment();
                counters.slots.set(counter);
            }
        }
        self.builder_.add_slot(name, r#type, kind, 0)
    }

    pub fn generated_slot(&self, kind: SlotKind, r#type: Type) -> Result<SlotId, BadAlloc> {
        let counters = self.lowering_.counters_mut();
        #[cfg(not(feature = "telemetry-off"))]
        {
            counters.slots.set(counters.slots.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = counters.slots.get();
                counter.pre_increment();
                counters.slots.set(counter);
            }
        }
        self.builder_.add_slot(0, r#type, kind, 0)
    }

    pub fn parameter_slot(&self, index: u32, r#type: Type) -> Result<SlotId, BadAlloc> {
        let counters = self.lowering_.counters_mut();
        #[cfg(not(feature = "telemetry-off"))]
        {
            counters.slots.set(counters.slots.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = counters.slots.get();
                counter.pre_increment();
                counters.slots.set(counter);
            }
        }
        if index <= 0xffff {
            self.builder_
                .add_slot(0, r#type, SlotKind::Parameter, index as u16)
        } else {
            self.builder_.add_slot(0, r#type, SlotKind::Arg, 0)
        }
    }

    pub fn integer(&self, r#type: Type, bits: u64) -> Result<RValue, BadAlloc> {
        let value = crate::compat::cpp_try!(self.builder_.literal(
            ValueKind::Integer,
            TypeKind::Void,
            integer_literal(bits as i64),
        ));
        Ok(RValue { value, r#type })
    }

    pub fn integer_bits(&self, r#type: Type, bits: &Literal) -> Result<RValue, BadAlloc> {
        let value = crate::compat::cpp_try!(self.builder_.literal(
            ValueKind::Integer,
            TypeKind::Void,
            *bits,
        ));
        Ok(RValue { value, r#type })
    }

    pub fn floating(&self, r#type: Type, bits: &Literal) -> Result<RValue, BadAlloc> {
        let value = crate::compat::cpp_try!(self.builder_.literal(
            ValueKind::Float,
            r#type.kind(),
            *bits,
        ));
        Ok(RValue { value, r#type })
    }

    pub fn is_integer_literal(&self, value: &RValue, bits: &mut u64) -> bool {
        if value.value.kind != ValueKind::Integer {
            return false;
        }
        *bits = self.builder_.literal_low(value.value.index as usize);
        true
    }

    pub fn qualify(place: &mut Place, r#type: &SemanticType) {
        place.is_volatile = (r#type.cv & kVolatile) != 0;
        place.is_atomic = (r#type.cv & kAtomic) != 0;
        place.byte_object = r#type.kind == super::semantic_types_h::TypeKind::Fundamental
            && r#type.fundamental == FundamentalType::Bool;
        if r#type.kind == super::semantic_types_h::TypeKind::BitInt {
            place.bit_int_width = r#type.bound as u8;
            place.bit_int_signed = r#type.fundamental == FundamentalType::Int;
        }
    }

    pub fn typed_access(&self, r#type: Type, place: &Place) -> bool {
        let k = r#type.kind();
        let byte = k == TypeKind::I8 || k == TypeKind::U8;
        (r#type.is_pointer()
            || ((r#type.is_integer() || r#type.is_float())
                && k != TypeKind::I1
                && (!byte || place.byte_object)))
            && self.lowering_.states_type(k)
    }

    pub fn reference_initializer(single: Node<'u, Expr>) -> Node<'u, Expr> {
        if single.kind != ExprKind::BracedInit
            || single.get().facts.get().must().category() == ValueCategory::PRValue
        {
            return single;
        }
        single.cast::<BracedInitList>().get().elements.as_slice()[0]
            .get()
            .must()
    }

    pub fn union_member(member: Option<GraphRef<'u, VariableEntity>>) -> bool {
        member.is_some_and(|member| Self::through_union(member, None))
    }

    pub fn through_union(
        member: GraphRef<'u, VariableEntity>,
        holder: Option<&'u ClassEntity>,
    ) -> bool {
        use super::entity_records_h::AnonymousFieldOf;
        use super::semantic_graph_h::VisitAnonymousFieldRef;

        if let Some(alias) = AnonymousFieldOf(member) {
            let mut union_path = false;
            let Ok(_) = VisitAnonymousFieldRef(alias, &mut |storage| {
                let ty = storage
                    .base
                    .r#type
                    .get()
                    .must()
                    .unqualified_type()
                    .class_entity()
                    .must();
                union_path |= ty.key.get() == TokenKind::KW_UNION || ty.may_alias.get();
                Ok::<(), std::convert::Infallible>(())
            });
            if union_path {
                return true;
            }
        }
        let mut cls = member
            .get()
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
            .class_entity();
        while let Some(current) = cls {
            if current.key.get() == TokenKind::KW_UNION || current.may_alias.get() {
                return true;
            }
            if holder.is_some_and(|h| std::ptr::eq(current, h))
                || !current.anonymous.get()
                || current.storage.is_null()
                || current
                    .storage
                    .get()
                    .must()
                    .entity
                    .get()
                    .must()
                    .owner
                    .get()
                    .must()
                    .kind
                    != ScopeKind::Class
            {
                return false;
            }
            cls = current
                .storage
                .get()
                .must()
                .entity
                .get()
                .must()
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
                .class_entity();
        }
        false
    }

    pub fn destructor_stores_tables(&self) -> bool {
        self.function()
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
            .must()
            .polymorphic
            .get()
    }
}

// Result carries the zero-sized marker; the thrown object is the kind.
crate::compat::thrown_exception! {
    #[derive(Debug)]
    pub enum EmissionFailure as EmissionFailureKind {
        Internal(super::internal_error_h::InternalError),
        Symbol(SymbolFailure),
        Debug(DebugFailure),
        Release(ReleaseFailure),
        Stream(super::codegen_error::Error),
    }
}
impl From<BadAlloc> for EmissionFailure {
    fn from(e: BadAlloc) -> Self {
        Self::Symbol(e.into())
    }
}
impl From<SymbolFailure> for EmissionFailure {
    fn from(e: SymbolFailure) -> Self {
        Self::Symbol(e)
    }
}
impl From<DebugFailure> for EmissionFailure {
    fn from(e: DebugFailure) -> Self {
        Self::Debug(e)
    }
}
impl From<ReleaseFailure> for EmissionFailure {
    fn from(e: ReleaseFailure) -> Self {
        Self::Release(e)
    }
}
impl From<BaseRouteFailure> for EmissionFailure {
    fn from(e: BaseRouteFailure) -> Self {
        Self::Symbol(e.into())
    }
}
impl From<super::program_lowering_h::LoweringError> for EmissionFailure {
    fn from(e: super::program_lowering_h::LoweringError) -> Self {
        Self::Symbol(e.into())
    }
}
impl From<super::codegen_error::Error> for EmissionFailure {
    fn from(e: super::codegen_error::Error) -> Self {
        Self::Stream(e)
    }
}

impl<'u> FunctionLoweringState<'u> {
    #[inline(always)]
    pub(super) fn new_detached(
        lowering: &UnitLowering<'_, '_, 'u>,
        symbol: SymbolId,
        function: Option<&'u FunctionEntity>,
        variant: EntryVariant,
    ) -> Result<Self, EmissionFailure> {
        let mut builder = crate::compat::cpp_try!(lowering.program_.open_body_builder(symbol));
        let detail = lowering.program_.symbol(symbol as usize).detail;
        let signature = lowering.program_.function_signature(detail as usize);
        let result_type_ = lowering.program_.signature(signature as usize).result;
        let is_main_ = lowering
            .program_
            .symbol(symbol as usize)
            .metadata
            .facts
            .role
            == super::ir_symbol_model_h::SR_ENTRY;
        let slot_scope_ = lowering.new_slot_scope();
        let debug_ = lowering.debug_locations();
        let mut debug_function_ = kNoId;
        let setup = (|| -> Result<(), EmissionFailure> {
            if debug_
                && let Some(function) = function
                && function.definition_location.get() != 0
            {
                let location = crate::compat::cpp_try!(
                    lowering.debug_location(function.definition_location.get() - 1)
                );
                lowering
                    .program_
                    .set_function_location(detail as usize, location);
                builder.set_current_location(location);
            }
            if debug_ {
                debug_function_ = symbol;
                crate::compat::cpp_try!(
                    lowering.demand_source_debug(|debug, lowering| {
                        debug.function(lowering, function)
                    })
                );
            }
            let block =
                crate::compat::cpp_try!(builder.add_block(lowering.entry_name(), BlockKind::Plain));
            crate::compat::cpp_try!(builder.place_block(block));
            builder.set_insertion_block(block);
            Ok(())
        })();
        if let Err(error) = setup {
            lowering
                .program_
                .with_program_mut(|p| builder.reattach_to(p));
            return Err(error);
        }
        let initial = super::function_lowering_h::InitLoweringState {
            landing_dispatch: Vec::new(),
            rethrow_handlers: false,
            selector_count: 0,
            handler_selectors: super::pointer_map_h::PointerMap::new(),
            lexical_body: kNoId,
            lexical_resume_stack: 0,
            lexical_resume: kNoId,
            eh_resume_stack: 0,
            eh_resume_block: kNoId,
            eh_stack_count: 0,
            exception_slot: kNoId,
            terminate_landing: kNoId,
            lexical_terminate: kNoId,
            pending_terminates: Vec::new(),
            return_slot: kNoId,
            return_terminal: kNoId,
            resume_block: kNoId,
            local_static_ordinal: 0,
            terminated: false,
            slot_scope: slot_scope_,
            result_type: result_type_,
            untyped_addresses: Vec::new(),
            debug_scope: 0,
            debug_function: debug_function_,
            debug: debug_,
            c_float_settings: 0,
            builder,
            terminate_wrapped: false,
            lexical_dispatch: Vec::new(),
            folded_targets: Vec::new(),
            lexical_pending: Vec::new(),
        };
        Ok(Self::from_initial_values(
            initial,
            Some(variant),
            is_main_,
            function,
        ))
    }
}

impl<'p, 'a, 'u> FunctionLoweringScope<'p, 'a, 'u> {
    #[inline(never)]
    pub fn new(
        lowering: &'p UnitLowering<'p, 'a, 'u>,
        symbol: SymbolId,
        function: Option<&'u FunctionEntity>,
        variant: EntryVariant,
    ) -> Result<Self, EmissionFailure> {
        Ok(Self {
            lowering_: lowering,
            state_: crate::compat::cpp_try!(FunctionLoweringState::new_detached(
                lowering, symbol, function, variant,
            )),
        })
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn place(&self, block: BlockId) -> Result<(), EmissionFailure> {
        if !self.deferred_.is_empty() && self.terminated_.get() {
            crate::compat::cpp_try!(self.flush_deferred());
        }
        if !self.lexical_pending_.is_empty() && self.terminated_.get() {
            crate::compat::cpp_try!(self.place_lexical_blocks());
        }
        if !self.pending_terminates_.is_empty() && self.terminated_.get() {
            crate::compat::cpp_try!(self.place_terminates());
        }
        crate::compat::cpp_try!(self.builder_.place_block(block));
        self.builder_.set_insertion_block(block);
        self.terminated_.set(false);
        Ok(())
    }
    #[inline(never)]
    pub fn emit(&self, inst: &Instruction) -> Result<InstId, EmissionFailure> {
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
            {
                let mut counter = self.lowering_.counters_.instructions.get();
                counter.pre_increment();
                self.lowering_.counters_.instructions.set(counter);
            }
        }
        Ok(crate::compat::cpp_try!(self.builder_.append(*inst)))
    }
    #[inline(never)]
    pub fn terminate(&self, inst: &Instruction) -> Result<(), EmissionFailure> {
        crate::compat::cpp_try!(self.paused_call_region(inst.op));
        if self.region_segment_.get() {
            crate::compat::cpp_try!(self.close_region());
        }
        if inst.op == Opcode::Return
            && self.terminate_landing_.get() != kNoId
            && self.guard_returns_.get()
        {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
        }
        crate::compat::cpp_try!(self.emit(inst));
        self.terminated_.set(true);
        Ok(())
    }
    #[inline(never)]
    pub fn emit_value(&self, inst: Instruction, r#type: Type) -> Result<Value, EmissionFailure> {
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
            {
                let mut counter = self.lowering_.counters_.instructions.get();
                counter.pre_increment();
                self.lowering_.counters_.instructions.set(counter);
            }
        }
        let result = Value::temp(crate::compat::cpp_try!(
            self.builder_.append_value(inst, r#type, 0)
        ));
        if (inst.op == Opcode::Index || inst.op == Opcode::Copy)
            && self.untyped_address(inst.ops[0])
        {
            crate::compat::cpp_try!(self.mark_untyped(result));
        }
        Ok(result)
    }
    pub fn jump(&self, target: BlockId) -> Result<(), EmissionFailure> {
        let mut inst = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
        inst.ops[0] = Value::block(target);
        self.terminate(&inst)
    }
    pub fn branch(
        &self,
        condition: &RValue,
        if_true: BlockId,
        if_false: BlockId,
    ) -> Result<(), EmissionFailure> {
        self.branch_with_prediction(condition, if_true, if_false, BranchPrediction::None)
    }
    pub fn branch_with_prediction(
        &self,
        condition: &RValue,
        if_true: BlockId,
        if_false: BlockId,
        prediction: BranchPrediction,
    ) -> Result<(), EmissionFailure> {
        let mut inst = make_instruction(Opcode::Branch, Type::scalar(TypeKind::Void));
        inst.sub = prediction.0;
        inst.ops[0] = condition.value;
        inst.ops[1] = Value::block(if_true);
        inst.ops[2] = Value::block(if_false);
        self.terminate(&inst)
    }
    pub fn integer_semantic(
        &self,
        r#type: &'u SemanticType,
        bits: u64,
    ) -> Result<RValue, EmissionFailure> {
        let literal = super::constant_lowering_cpp::IntegralLiteral(Some(r#type), bits);
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(r#type));
        Ok(crate::compat::cpp_try!(
            self.integer_bits(storage, &literal)
        ))
    }
    pub fn constant(&self, r#type: Type, bits: u64) -> Result<RValue, EmissionFailure> {
        let mut inst = make_instruction(Opcode::Const, r#type);
        inst.ops[0] = crate::compat::cpp_try!(self.integer(r#type, bits)).value;
        Ok(RValue {
            value: crate::compat::cpp_try!(self.emit_value(inst, r#type)),
            r#type,
        })
    }
    #[inline(never)]
    pub fn load(&self, r#type: Type, place: &Place) -> Result<RValue, EmissionFailure> {
        let atomic = place.is_atomic && (r#type.is_integer() || r#type.kind() == TypeKind::Ptr);
        let mut bits = Type::scalar(TypeKind::Void);
        if place.is_atomic
            && !atomic
            && Self::atomic_bits(r#type, &mut bits)
            && bits.kind() != TypeKind::I128
        {
            let mut slot: Place = crate::compat::zeroed::zeroed();
            slot.storage = Value::slot(crate::compat::cpp_try!(
                self.generated_slot(SlotKind::AtomicResult, bits)
            ));
            slot.untyped = true;
            let loaded = crate::compat::cpp_try!(self.load(bits, place));
            crate::compat::cpp_try!(self.store(bits, &loaded, &slot));
            let mut view: Place = crate::compat::zeroed::zeroed();
            view.storage = crate::compat::cpp_try!(self.address_of(&slot));
            view.untyped = true;
            return self.load(r#type, &view);
        }
        let mut inst = make_instruction(
            if atomic {
                Opcode::AtomicLoad
            } else {
                Opcode::Load
            },
            r#type,
        );
        inst.ops[0] = place.storage;
        if atomic {
            inst.order = MemoryOrder::SeqCst;
        }
        if place.is_volatile {
            inst.flags |= super::lowir_types_h::IF_VOLATILE.0;
        } else if !atomic
            && !place.untyped
            && self.typed_access(r#type, place)
            && !self.untyped_address(place.storage)
        {
            inst.flags |= super::lowir_types_h::IF_TYPED.0;
        }
        let value = RValue {
            value: crate::compat::cpp_try!(self.emit_value(inst, r#type)),
            r#type,
        };
        if place.bit_int_width != 0 {
            self.normalize_bit_int_width(
                &value,
                u32::from(place.bit_int_width),
                place.bit_int_signed,
            )
        } else {
            Ok(value)
        }
    }
    #[inline(never)]
    pub fn store(
        &self,
        r#type: Type,
        value: &RValue,
        place: &Place,
    ) -> Result<(), EmissionFailure> {
        let atomic = place.is_atomic && (r#type.is_integer() || r#type.kind() == TypeKind::Ptr);
        let mut bits = Type::scalar(TypeKind::Void);
        if place.is_atomic
            && !atomic
            && Self::atomic_bits(r#type, &mut bits)
            && bits.kind() != TypeKind::I128
        {
            let mut slot: Place = crate::compat::zeroed::zeroed();
            slot.storage = Value::slot(crate::compat::cpp_try!(
                self.generated_slot(SlotKind::AtomicArg, r#type)
            ));
            slot.untyped = true;
            crate::compat::cpp_try!(self.store(r#type, value, &slot));
            let mut view: Place = crate::compat::zeroed::zeroed();
            view.storage = crate::compat::cpp_try!(self.address_of(&slot));
            view.untyped = true;
            let loaded = crate::compat::cpp_try!(self.load(bits, &view));
            crate::compat::cpp_try!(self.store(bits, &loaded, place));
            return Ok(());
        }
        let mut inst = make_instruction(
            if atomic {
                Opcode::AtomicStore
            } else {
                Opcode::Store
            },
            r#type,
        );
        inst.ops[0] = value.value;
        inst.ops[1] = place.storage;
        if atomic {
            inst.order = MemoryOrder::SeqCst;
        }
        if place.is_volatile {
            inst.flags |= super::lowir_types_h::IF_VOLATILE.0;
        } else if !atomic
            && !place.untyped
            && self.typed_access(r#type, place)
            && !self.untyped_address(place.storage)
        {
            inst.flags |= super::lowir_types_h::IF_TYPED.0;
        }
        crate::compat::cpp_try!(self.emit(&inst));
        Ok(())
    }
    #[inline(never)]
    pub fn binary(
        &self,
        op: BinaryOp,
        r#type: Type,
        left: &RValue,
        right: &RValue,
        flags: u8,
    ) -> Result<RValue, EmissionFailure> {
        let opcode = if self.fenv_access() && r#type.is_float() {
            Opcode::FenvBinary
        } else {
            Opcode::Binary
        };
        let mut inst = make_instruction(opcode, r#type);
        inst.sub = op.0;
        inst.flags = flags;
        inst.ops[0] = left.value;
        inst.ops[1] = right.value;
        Ok(RValue {
            value: crate::compat::cpp_try!(self.emit_value(inst, r#type)),
            r#type,
        })
    }
    pub fn compare(
        &self,
        predicate: ComparePredicate,
        r#type: Type,
        left: &RValue,
        right: &RValue,
    ) -> Result<RValue, EmissionFailure> {
        self.compare_signaling(predicate, r#type, left, right, false)
    }
    pub(super) fn compare_signaling(
        &self,
        predicate: ComparePredicate,
        r#type: Type,
        left: &RValue,
        right: &RValue,
        signaling: bool,
    ) -> Result<RValue, EmissionFailure> {
        let opcode = if self.fenv_access() && r#type.is_float() {
            if signaling {
                Opcode::FenvCompareSignal
            } else {
                Opcode::FenvCompare
            }
        } else {
            Opcode::Compare
        };
        let mut inst = make_instruction(opcode, r#type);
        inst.sub = predicate.0;
        inst.ops[0] = left.value;
        inst.ops[1] = right.value;
        let r#type = Type::scalar(TypeKind::I64);
        Ok(RValue {
            r#type,
            value: crate::compat::cpp_try!(self.emit_value(inst, r#type)),
        })
    }
    #[inline(never)]
    pub fn unary(&self, op: UnaryOp, operand: &RValue) -> Result<RValue, EmissionFailure> {
        let mut inst = make_instruction(Opcode::Unary, operand.r#type);
        inst.sub = op.0;
        inst.ops[0] = operand.value;
        Ok(RValue {
            value: crate::compat::cpp_try!(self.emit_value(inst, operand.r#type)),
            r#type: operand.r#type,
        })
    }
    pub(super) fn stack_pointer_value(&self, ty: Type) -> Result<RValue, EmissionFailure> {
        let pointer = self.program_.pointer_type();
        let save = make_instruction(Opcode::StackSave, pointer);
        let address = RValue {
            value: crate::compat::cpp_try!(self.emit_value(save, pointer)),
            r#type: pointer,
        };
        if ty.is_pointer() {
            Ok(address)
        } else {
            self.copy(ty, &address)
        }
    }
    pub fn convert_op(
        &self,
        op: ConvertOp,
        to: Type,
        value: &RValue,
    ) -> Result<RValue, EmissionFailure> {
        let opcode = if self.fenv_access() && super::lowir_model_h::is_floating_conversion(op) {
            Opcode::FenvConvert
        } else {
            Opcode::Convert
        };
        let mut inst = make_instruction(opcode, to);
        inst.sub = op.0;
        inst.ops[0] = value.value;
        set_convert_source_type(&mut inst, value.r#type);
        Ok(RValue {
            value: crate::compat::cpp_try!(self.emit_value(inst, to)),
            r#type: to,
        })
    }
    pub fn copy(&self, to: Type, value: &RValue) -> Result<RValue, EmissionFailure> {
        let mut inst = make_instruction(Opcode::Copy, to);
        inst.ops[0] = value.value;
        Ok(RValue {
            value: crate::compat::cpp_try!(self.emit_value(inst, to)),
            r#type: to,
        })
    }
    #[inline(never)]
    pub fn address_of(&self, place: &Place) -> Result<Value, EmissionFailure> {
        if place.storage.kind != ValueKind::Slot && place.storage.kind != ValueKind::Symbol {
            return Ok(place.storage);
        }
        let pointer = self.program_.pointer_type();
        let mut inst = make_instruction(Opcode::Addr, pointer);
        inst.ops[0] = place.storage;
        self.emit_value(inst, pointer)
    }
    pub fn field_address(&self, object: Value, offset: u64) -> Result<Value, EmissionFailure> {
        let offset = crate::compat::cpp_try!(self.integer(Type::scalar(TypeKind::I64), offset));
        Ok(crate::compat::cpp_try!(self.index_with_bounds(
            Type::scalar(TypeKind::I8),
            super::ir_symbol_model_h::IPK_FIELD.0,
            object,
            &offset,
            super::lowir_model_h::IndexBounds::InBounds,
        ))
        .value)
    }

    pub fn index(
        &self,
        element: Type,
        projection: u8,
        base: Value,
        offset: &RValue,
    ) -> Result<RValue, EmissionFailure> {
        self.index_with_bounds(
            element,
            projection,
            base,
            offset,
            super::lowir_model_h::IndexBounds::None,
        )
    }

    pub fn index_with_bounds(
        &self,
        element: Type,
        projection: u8,
        base: Value,
        offset: &RValue,
        bounds: super::lowir_model_h::IndexBounds,
    ) -> Result<RValue, EmissionFailure> {
        let mut inst = make_instruction(Opcode::Index, element);
        inst.sub = projection;
        inst.set_index_bounds(bounds);
        inst.ops[0] = base;
        inst.ops[1] = offset.value;
        let r#type = self.program_.pointer_type();
        Ok(RValue {
            r#type,
            value: crate::compat::cpp_try!(self.emit_value(inst, r#type)),
        })
    }

    #[inline(never)]
    pub fn lower_thunk(
        &self,
        self_symbol: SymbolId,
        target: SymbolId,
        this_index: u32,
        adjustment: i64,
        vcall: i64,
        result: Option<&ResultAdjustment<'u>>,
    ) -> Result<(), EmissionFailure> {
        let detail = self.program_.symbol(self_symbol as usize).detail;
        let signature = self.program_.function_signature(detail as usize);
        let mut i = 0;
        while i < self.program_.signature(signature as usize).parameter_count {
            let mut argument = Value::temp(self.builder_.parameter(i));
            if i == this_index {
                let i8 = Type::scalar(TypeKind::I8);
                let i64 = AbiWordType(self.program_.target());
                if adjustment != 0 || vcall == 0 {
                    let offset = crate::compat::cpp_try!(self.integer(i64, adjustment as u64));
                    argument = crate::compat::cpp_try!(self.index(
                        i8,
                        super::ir_symbol_model_h::IPK_NONE.0,
                        argument,
                        &offset,
                    ))
                    .value;
                }
                if vcall != 0 {
                    let mut vptr: Place = crate::compat::zeroed::zeroed();
                    vptr.storage = argument;
                    let mut offset: Place = crate::compat::zeroed::zeroed();
                    let displacement = crate::compat::cpp_try!(self.integer(i64, vcall as u64));
                    let table =
                        crate::compat::cpp_try!(self.load(self.program_.pointer_type(), &vptr))
                            .value;
                    offset.storage = crate::compat::cpp_try!(self.index(
                        i8,
                        super::ir_symbol_model_h::IPK_NONE.0,
                        table,
                        &displacement,
                    ))
                    .value;
                    let loaded = crate::compat::cpp_try!(self.load(i64, &offset));
                    argument = crate::compat::cpp_try!(self.index(
                        i8,
                        super::ir_symbol_model_h::IPK_NONE.0,
                        argument,
                        &loaded,
                    ))
                    .value;
                }
            }
            crate::compat::cpp_try!(self.arguments_.push(argument));
            i += 1;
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
            {
                let mut counter = self.lowering_.counters_.instructions.get();
                counter.pre_increment();
                self.lowering_.counters_.instructions.set(counter);
            }
        }
        let returns_this = cxx_abi(self.program_.target()).structor_returns_this && {
            let detail = self.program_.symbol(target as usize).detail;
            let signature = self.program_.function_signature(detail as usize);
            self.program_
                .signature(signature as usize)
                .boundary
                .this_return
        };
        let adjusted_this = if returns_this {
            self.arguments_.at(this_index as usize)
        } else {
            Value::none()
        };
        let call_type = if returns_this {
            Type::scalar(TypeKind::Void)
        } else {
            self.result_type_
        };
        let returned = crate::compat::cpp_try!(self.arguments_.with_slice(|args| {
            self.builder_
                .call(call_type, Value::symbol(target), args, kNoId, 0, 0)
        }));
        self.arguments_.clear();
        let mut inst = make_instruction(Opcode::Return, self.result_type_);
        if !self.result_type_.is_void() {
            inst.ops[0] = if returns_this {
                adjusted_this
            } else {
                Value::temp(returned)
            };
        }
        if let Some(result) = result {
            let pointer = self.program_.pointer_type();
            let i64 = AbiWordType(self.program_.target());
            let i8 = Type::scalar(TypeKind::I8);
            let mut value = RValue {
                value: Value::temp(returned),
                r#type: pointer,
            };
            if !result.reference {
                let null_block = crate::compat::cpp_try!(self.new_block(BlockKind::ReturnNull));
                let adjust = crate::compat::cpp_try!(self.new_block(BlockKind::AdjustReturn));
                let zero = crate::compat::cpp_try!(self.integer(pointer, 0));
                let condition = crate::compat::cpp_try!(self.compare(
                    ComparePredicate::Eq,
                    pointer,
                    &value,
                    &zero,
                ));
                crate::compat::cpp_try!(self.branch(&condition, null_block, adjust));
                crate::compat::cpp_try!(self.place(null_block));
                crate::compat::cpp_try!(self.terminate(&inst));
                crate::compat::cpp_try!(self.place(adjust));
            }
            if let Some(via) = result.via {
                let mut vptr: Place = crate::compat::zeroed::zeroed();
                vptr.storage = value.value;
                let mut row: Place = crate::compat::zeroed::zeroed();
                let offset = crate::compat::cpp_try!(
                    self.lowering_
                        .vbase_row_offset(result.from.must(), Some(via))
                );
                let displacement = crate::compat::cpp_try!(self.integer(i64, offset as u64));
                let table = crate::compat::cpp_try!(self.load(pointer, &vptr)).value;
                row.storage = crate::compat::cpp_try!(self.index(
                    i8,
                    super::ir_symbol_model_h::IPK_NONE.0,
                    table,
                    &displacement,
                ))
                .value;
                let loaded = crate::compat::cpp_try!(self.load(i64, &row));
                value = crate::compat::cpp_try!(self.index(
                    i8,
                    super::ir_symbol_model_h::IPK_NONE.0,
                    value.value,
                    &loaded,
                ));
            }
            if result.offset != 0 {
                let offset = crate::compat::cpp_try!(self.integer(i64, result.offset as u64));
                value = crate::compat::cpp_try!(self.index(
                    i8,
                    super::ir_symbol_model_h::IPK_NONE.0,
                    value.value,
                    &offset,
                ));
            }
            inst.ops[0] = value.value;
        }
        crate::compat::cpp_try!(self.terminate(&inst));
        if !self.lowering_.streaming() {
            self.builder_.finish();
        }
        Ok(())
    }

    pub fn check_stack(&self, location: u32) -> Result<(), EmissionFailure> {
        let marker = 0u8;
        if super::stack_budget_h::stack_bytes_used(
            self.lowering_.stack_base(),
            std::ptr::from_ref(&marker) as usize,
        ) > self.lowering_.stack_budget()
        {
            return Err(
                crate::compat::cpp_try!(super::program_lowering_h::LoweringError::new(
                    location,
                    c"constructs nested too deeply",
                ))
                .into(),
            );
        }

        Ok(())
    }

    #[inline(never)]
    pub fn finish_body(&self) -> Result<(), EmissionFailure> {
        crate::compat::cpp_try!(self.finish_body_end());
        if !self.chain_blocks_.is_empty() && self.terminated_.get() {
            crate::compat::cpp_try!(self.place_chain_blocks());
        }
        if !self.lexical_pending_.is_empty() && self.terminated_.get() {
            crate::compat::cpp_try!(self.place_lexical_blocks());
        }
        if !self.pending_terminates_.is_empty() && self.terminated_.get() {
            crate::compat::cpp_try!(self.place_terminates());
        }
        crate::compat::cpp_try!(self.patch_fallback_slots());
        if let Some(function_entity) = self.function()
            && !self.lowering_.code_labels_.is_empty()
        {
            let function = crate::compat::cpp_try!(self.lowering_.function_symbol(function_entity));
            let mut targets = Vec::new();
            for i in 0..self.lowering_.code_labels_.len() {
                let label = self.lowering_.code_labels_.at(i);
                if label.function == function {
                    let block = crate::compat::cpp_try!(self.goto_label(label.label));
                    crate::compat::cpp_try!(self.builder_.with_body_mut(|body| {
                        vector::push(
                            &mut body.code_labels,
                            super::lowir_program_h::CodeLabel {
                                symbol: label.symbol,
                                block,
                            },
                        )
                    }));
                    crate::compat::cpp_try!(vector::push(&mut targets, Value::block(block)));
                }
            }
            if !targets.is_empty() {
                let count = targets.len() as u32;
                let first = crate::compat::cpp_try!(self.builder_.add_operands(&targets));
                self.builder_.with_body_mut(|body| {
                    for inst in &mut body.instructions {
                        if inst.op == Opcode::IndirectJump {
                            inst.extra_first = first;
                            inst.extra_count = count;
                        }
                    }
                });
            }
        }
        let has_auto_init = !self.auto_init_flow_.try_borrow().must().is_null();
        if has_auto_init {
            crate::compat::cpp_try!(self.place_auto_init_edges());
        }
        Ok(())
    }

    pub fn finish_body_end(&self) -> Result<(), EmissionFailure> {
        if self.terminated_.get() {
            crate::compat::cpp_try!(self.flush_deferred());
            return Ok(());
        }
        if self.constructor_region_.get() {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
        }
        if self.result_type_.is_void() {
            crate::compat::cpp_try!(
                self.terminate(&make_instruction(Opcode::Return, self.result_type_))
            );
            crate::compat::cpp_try!(self.flush_deferred());
            return Ok(());
        }
        if !self.is_main_ {
            if let Some(function) = self.function()
                && !function.noreturn().get()
                && self.lowering_.has_analyzer()
                && self.lowering_.analyzer().c_source()
            {
                return self.zero_return(false);
            }
            if !crate::compat::cpp_try!({
                let block = self.builder_.insertion_block();
                self.block_targeted(block)
            }) {
                return self.zero_return(false);
            }
            crate::compat::cpp_try!(self.terminate(&make_instruction(
                Opcode::Unreachable,
                Type::scalar(TypeKind::Void),
            )));
            return Ok(());
        }
        let mut inst = make_instruction(Opcode::Return, self.result_type_);
        inst.ops[0] = crate::compat::cpp_try!(self.integer(self.result_type_, 0)).value;
        crate::compat::cpp_try!(self.terminate(&inst));
        Ok(())
    }

    pub fn finish_initializer(&self) -> Result<(), EmissionFailure> {
        if !self.terminated_.get() {
            crate::compat::cpp_try!(self.terminate(&make_instruction(
                Opcode::Return,
                Type::scalar(TypeKind::Void),
            )));
        }
        if !self.lexical_pending_.is_empty() {
            crate::compat::cpp_try!(self.place_lexical_blocks());
        }
        if !self.pending_terminates_.is_empty() {
            crate::compat::cpp_try!(self.place_terminates());
        }
        if !self.lowering_.streaming() {
            self.builder_.finish();
        }
        Ok(())
    }

    #[inline(never)]
    pub fn lower_thread_local_wrapper(
        &self,
        init: u32,
        global: u32,
    ) -> Result<(), EmissionFailure> {
        if init != kNoId {
            let weak = self.lowering_.program_.symbol(init as usize).kind
                == super::lowir_program_h::SymbolKind::FunctionDeclaration;
            let mut done = kNoId;
            if weak {
                let ptr = self.program_.pointer_type();
                let run = crate::compat::cpp_try!(self.new_block(BlockKind::LocalStaticCtorRun));
                done = crate::compat::cpp_try!(self.new_block(BlockKind::LocalStaticCtorDone));
                let zero = crate::compat::cpp_try!(self.integer(ptr, 0));
                let entry = RValue {
                    value: Value::symbol(init),
                    r#type: ptr,
                };
                let test =
                    crate::compat::cpp_try!(
                        self.compare(ComparePredicate::Ne, ptr, &entry, &zero,)
                    );
                crate::compat::cpp_try!(self.branch(&test, run, done));
                crate::compat::cpp_try!(self.place(run));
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
                {
                    let mut counter = self.lowering_.counters_.instructions.get();
                    counter.pre_increment();
                    self.lowering_.counters_.instructions.set(counter);
                }
            }
            crate::compat::cpp_try!(self.builder_.call(
                Type::scalar(TypeKind::Void),
                Value::symbol(init),
                &[],
                kNoId,
                0,
                0,
            ));
            if weak {
                crate::compat::cpp_try!(self.jump(done));
                crate::compat::cpp_try!(self.place(done));
            }
        }
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = Value::symbol(global);
        let mut inst = make_instruction(Opcode::Return, self.result_type_);
        inst.ops[0] = crate::compat::cpp_try!(self.address_of(&place));
        crate::compat::cpp_try!(self.terminate(&inst));
        if !self.lowering_.streaming() {
            self.builder_.finish();
        }
        Ok(())
    }

    pub fn begin_static_initializer(&self) {
        self.static_initializer_.set(true);
    }

    #[inline(never)]
    pub fn lower_dynamic_initializer(
        &self,
        global: SymbolId,
        variable: &'u VariableEntity,
        initializer: RefNode<'u, Initializer>,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = Value::symbol(global);
        let ty = variable.base.r#type.get().must();
        Self::qualify(&mut place, ty);
        let first = self.cleanups_.len();
        let single = if initializer.kind == InitializerKind::Parenthesized {
            if initializer.arguments.len() == 1 {
                initializer.get().arguments.get(0).must().get()
            } else {
                None
            }
        } else {
            initializer.get().expression.get()
        };
        self.begin_static_initializer();
        let names = self.lowering_.begin_temporary_names(Some(variable), global);
        let saved = self.full_root(single);
        if ty.is_reference() {
            let single = Self::reference_initializer(single.must());
            let persistent = !variable.is_thread_local().get() || self.lowering_.object_mode();
            if persistent {
                crate::compat::cpp_try!(self.extension_path(single));
            }
            let mut address = RValue {
                value: if persistent {
                    crate::compat::cpp_try!(self.static_temporaries_.with_frame(
                        StaticTemporaries {
                            reference: true,
                            made: Vec::new(),
                        },
                        || self.bind_reference(single, ty, ConversionContext::Initialization, true),
                    ))
                } else {
                    crate::compat::cpp_try!(self.bind_reference(
                        single,
                        ty,
                        ConversionContext::Initialization,
                        false,
                    ))
                },
                r#type: Type::scalar(TypeKind::Void),
            };
            self.persistent_path_.clear();
            address.r#type = self.program_.pointer_type();
            crate::compat::cpp_try!(self.store(address.r#type, &address, &place));
        } else {
            crate::compat::cpp_try!(self.initialize_storage(ty, &place, initializer, location));
        }
        self.choice_root_.set(saved);
        self.lowering_.end_temporary_names(&names);
        if !variable.is_thread_local().get() || !ty.is_reference() || self.lowering_.object_mode() {
            crate::compat::cpp_try!(self.destroy_temporaries(first, true, None));
        }
        self.static_initializer_.set(false);
        Ok(())
    }

    #[inline(never)]
    pub fn lower_thread_local_initializer(
        &self,
        global: SymbolId,
        guard: SymbolId,
        variable: &'u VariableEntity,
        initializer: Option<RefNode<'u, Initializer>>,
        location: u32,
        dynamic: bool,
    ) -> Result<(), EmissionFailure> {
        let i64 = Type::scalar(TypeKind::I64);
        let mut flag: Place = crate::compat::zeroed::zeroed();
        flag.storage = Value::symbol(guard);
        let run = if guard != kNoId {
            crate::compat::cpp_try!(self.new_block(BlockKind::LocalStaticCtorRun))
        } else {
            kNoId
        };
        let done = crate::compat::cpp_try!(self.new_block(BlockKind::LocalStaticCtorDone));
        if guard != kNoId {
            let mut reached: Place = crate::compat::zeroed::zeroed();
            reached.storage = crate::compat::cpp_try!(self.address_of(&flag));
            let zero = crate::compat::cpp_try!(self.integer(i64, 0));
            let loaded = crate::compat::cpp_try!(self.load(i64, &reached));
            let test =
                crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, i64, &loaded, &zero,));
            crate::compat::cpp_try!(self.branch(&test, done, run));
            crate::compat::cpp_try!(self.place(run));
        }
        let ty = variable.base.r#type.get().must();
        if !dynamic {
        } else if Self::object_class(ty).is_some() && !ty.is_reference() {
            crate::compat::cpp_try!(self.construct_global(global, variable, initializer, location));
        } else {
            crate::compat::cpp_try!(self.lower_dynamic_initializer(
                global,
                variable,
                initializer.must(),
                location,
            ));
        }
        if Self::needs_destruction(ty) {
            crate::compat::cpp_try!(self.register_destruction(global, ty, location, true));
        }
        if guard != kNoId {
            let one = crate::compat::cpp_try!(self.integer(i64, 1));
            crate::compat::cpp_try!(self.store(i64, &one, &flag));
        }
        crate::compat::cpp_try!(self.jump(done));
        crate::compat::cpp_try!(self.place(done));
        crate::compat::cpp_try!(
            self.terminate(&make_instruction(Opcode::Return, self.result_type_,))
        );
        if !self.lowering_.streaming() {
            self.builder_.finish();
        }
        Ok(())
    }

    #[inline(never)]
    pub fn lower_thread_local_inits(
        &self,
        guard: SymbolId,
        inits: &[SymbolId],
    ) -> Result<(), EmissionFailure> {
        let i8 = Type::scalar(TypeKind::I8);
        let mut flag: Place = crate::compat::zeroed::zeroed();
        flag.storage = Value::symbol(guard);
        let run = crate::compat::cpp_try!(self.new_block(BlockKind::LocalStaticCtorRun));
        let done = crate::compat::cpp_try!(self.new_block(BlockKind::LocalStaticCtorDone));
        let mut reached: Place = crate::compat::zeroed::zeroed();
        reached.storage = crate::compat::cpp_try!(self.address_of(&flag));
        let zero = crate::compat::cpp_try!(self.integer(i8, 0));
        let loaded = crate::compat::cpp_try!(self.load(i8, &reached));
        let test = crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, i8, &loaded, &zero,));
        crate::compat::cpp_try!(self.branch(&test, done, run));
        crate::compat::cpp_try!(self.place(run));
        let one = crate::compat::cpp_try!(self.integer(i8, 1));
        crate::compat::cpp_try!(self.store(i8, &one, &flag));
        for &init in inits {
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
            crate::compat::cpp_try!(self.builder_.call(
                Type::scalar(TypeKind::Void),
                Value::symbol(init),
                &[],
                kNoId,
                0,
                0,
            ));
        }
        crate::compat::cpp_try!(self.jump(done));
        crate::compat::cpp_try!(self.place(done));
        crate::compat::cpp_try!(
            self.terminate(&make_instruction(Opcode::Return, self.result_type_,))
        );
        if !self.lowering_.streaming() {
            self.builder_.finish();
        }
        Ok(())
    }

    #[inline(never)]
    pub fn lower_unordered_initializer(
        &self,
        (global, guard): (SymbolId, SymbolId),
        constructed: SymbolId,
        variable: &'u VariableEntity,
        initializer: Option<RefNode<'u, Initializer>>,
        location: u32,
        (dynamic, registered): (bool, bool),
    ) -> Result<(), EmissionFailure> {
        let i64 = Type::scalar(TypeKind::I64);
        let mut flag: Place = crate::compat::zeroed::zeroed();
        flag.storage = Value::symbol(guard);
        let run = crate::compat::cpp_try!(self.new_block(BlockKind::LocalStaticCtorRun));
        let done = crate::compat::cpp_try!(self.new_block(BlockKind::LocalStaticCtorDone));
        let zero = crate::compat::cpp_try!(self.integer(i64, 0));
        let loaded = crate::compat::cpp_try!(self.load(i64, &flag));
        let test =
            crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, i64, &loaded, &zero,));
        crate::compat::cpp_try!(self.branch(&test, done, run));
        crate::compat::cpp_try!(self.place(run));
        let one = crate::compat::cpp_try!(self.integer(i64, 1));
        crate::compat::cpp_try!(self.store(i64, &one, &flag));
        if dynamic {
            self.lowering_.begin_owned_temporaries(variable);
        }
        let ty = variable.base.r#type.get().must();
        if !dynamic {
        } else if Self::object_class(ty).is_some() && !ty.is_reference() {
            crate::compat::cpp_try!(self.construct_global(global, variable, initializer, location));
        } else {
            crate::compat::cpp_try!(self.lower_dynamic_initializer(
                global,
                variable,
                initializer.must(),
                location,
            ));
        }
        if dynamic {
            crate::compat::cpp_try!(self.lowering_.end_owned_temporaries());
        }
        if constructed != kNoId {
            let i8 = Type::scalar(TypeKind::I8);
            let mut made: Place = crate::compat::zeroed::zeroed();
            made.storage = Value::symbol(constructed);
            let one = crate::compat::cpp_try!(self.integer(i8, 1));
            crate::compat::cpp_try!(self.store(i8, &one, &made));
        }
        if registered {
            crate::compat::cpp_try!(self.register_destruction(global, ty, location, false));
        }
        crate::compat::cpp_try!(self.jump(done));
        crate::compat::cpp_try!(self.place(done));
        Ok(())
    }

    #[inline(never)]
    pub fn lower_forwarder(
        &self,
        self_symbol: SymbolId,
        target: SymbolId,
    ) -> Result<(), EmissionFailure> {
        let program = &self.lowering_.program_;
        let definition = program.symbol(self_symbol as usize).detail;
        let signature = program.function_signature(definition as usize);
        let parameter_count = program.signature(signature as usize).parameter_count;
        for i in 0..parameter_count {
            let argument = Value::temp(self.builder_.parameter(i));
            crate::compat::cpp_try!(self.arguments_.push(argument));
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
            {
                let mut counter = self.lowering_.counters_.instructions.get();
                counter.pre_increment();
                self.lowering_.counters_.instructions.set(counter);
            }
        }
        let result = crate::compat::cpp_try!(self.arguments_.with_slice(|args| {
            self.builder_
                .call(self.result_type_, Value::symbol(target), args, kNoId, 0, 0)
        }));
        self.arguments_.clear();
        let mut inst = make_instruction(Opcode::Return, self.result_type_);
        if !self.result_type_.is_void() {
            inst.ops[0] = Value::temp(result);
        }
        crate::compat::cpp_try!(self.terminate(&inst));
        if !self.lowering_.streaming() {
            self.builder_.finish();
        }
        Ok(())
    }

    #[inline(never)]
    pub fn closure_captures(&self) -> Result<(), EmissionFailure> {
        let function = self.function().must();
        let owner = if function.requires_receiver()
            && let Some(owner_scope) = function.base.owner.get()
        {
            owner_scope
                .entity
                .get()
                .must()
                .r#type
                .get()
                .must()
                .unqualified_type()
                .class_entity()
        } else {
            None
        };
        let facts = owner.and_then(|cls| {
            self.lowering_
                .unit_graph()
                .closure_facts_ref(std::ptr::from_ref(cls))
        });
        let Some(facts) = facts else {
            return Ok(());
        };
        if facts
            .call
            .get()
            .is_none_or(|call| !std::ptr::eq(call, function))
            && (facts.lambda.is_null()
                || function.primary.ptr().cast_const() != facts.call.ptr().cast_const())
        {
            return Ok(());
        }
        if function.explicit_object().get()
            && (!facts.this_member.is_null() || !facts.captures.is_empty())
        {
            let local = self.locals_.at(0);
            if local.reference {
                self.this_slot_.set(local.slot);
            } else {
                let mut place: Place = crate::compat::zeroed::zeroed();
                place.storage = Value::slot(local.slot);
                let pointer = self.program_.pointer_type();
                let address = if local.address.kind == ValueKind::None {
                    self.address_of(&place)?
                } else {
                    local.address
                };
                let slot = self.new_slot(self.lowering_.this_name(), pointer)?;
                self.this_slot_.set(slot);
                place.storage = Value::slot(slot);
                self.store(
                    pointer,
                    &RValue {
                        value: address,
                        r#type: pointer,
                    },
                    &place,
                )?;
            }
        }
        if let Some(this_member) = facts.this_member.get() {
            self.closure_this_.set(true);
            let ty = this_member.base.r#type.get().must();
            let copied = ty.unqualified_type().class_entity().is_some();
            self.closure_this_copied_.set(copied);
            let offset = crate::compat::cpp_try!(self.lowering_.member_offset(this_member, 0));
            self.closure_this_offset_.set(offset);
            let cls = if copied {
                ty.unqualified_type().class_entity()
            } else {
                ty.element_type().must().unqualified_type().class_entity()
            };
            self.closure_this_class_.set(cls);
        }
        for capture in facts.capture_slice() {
            let member = capture.member.get().must();
            let local = Local {
                slot: crate::compat::cpp_try!(self.lowering_.member_offset(member, 0)) as SlotId,
                reference: member.base.r#type.get().must().is_reference(),
                captured: true,
                address: Value::none(),
                depth: 0,
            };
            crate::compat::cpp_try!(
                self.local_index_
                    .set(capture.entity.ptr().cast(), self.locals_.len() as u32)
            );
            crate::compat::cpp_try!(self.locals_.push(local));
        }
        Ok(())
    }

    #[inline(never)]
    pub fn lower_definition(&self) -> Result<(), EmissionFailure> {
        let function_record = self.function().must();
        let body = function_record.body.borrow();
        let mut coroutine = None;
        if let Some(body) = body
            && let Some(compound) = body.body.get()
            && compound.base_.function_body_syntax.get()
                & super::ast_statements_h::kCoroutineOperation
                != 0
        {
            coroutine = self
                .lowering_
                .unit_graph()
                .coroutine_ref(std::ptr::from_ref(function_record));
            if coroutine.is_none()
                && function_record.member.get()
                && function_record.is_static.get()
            {
                let r#type = function_record
                    .base
                    .owner
                    .get()
                    .must()
                    .entity
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must();
                if let Some(cls) = r#type.unqualified_type().class_entity()
                    && let Some(closure) = self
                        .lowering_
                        .unit_graph()
                        .closure_facts_ref(std::ptr::from_ref(cls))
                    && closure
                        .invoker
                        .get()
                        .is_some_and(|invoker| std::ptr::eq(invoker, function_record))
                {
                    return self.lower_coroutine_invoker(closure.call.get().must());
                }
            }
        }
        if function_record.naked().get() {
            return self.lower_naked_definition(body.must().body.get().must());
        }
        let inert_destructor =
            function_record.destructor.get() && {
                let r#type = function_record
                    .base
                    .owner
                    .get()
                    .must()
                    .entity
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must();
                crate::compat::cpp_try!(self.lowering_.destructor_does_nothing(
                    r#type.unqualified_type().class_entity().must(),
                    false,
                ))
            };
        let specification = if self.lowering_.platform_exception_lifetimes() {
            self.lowering_
                .unit_graph()
                .throw_specification_types(&function_record.base)
                .map(|types| ThrowSpecification { types })
        } else {
            None
        };
        if !inert_destructor
            && (specification.is_some()
                || crate::compat::cpp_try!(self.lowering_.function_nothrow(function_record)))
            && (if coroutine.is_some() {
                self.lowering_.exceptions()
            } else {
                crate::compat::cpp_try!(self.definition_may_throw())
            })
            && (!self.deleting_
                || crate::compat::cpp_try!(self.deleting_inlines_body(
                    body.map_or(0, |body| body.body.get().must().base_.location)
                )))
        {
            self.unexpected_specification_.set(specification);
            let stored =
                crate::compat::cpp_try!(self.new_block(BlockKind::FunctionExceptionLanding));
            self.terminate_landing_.set(stored);
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhTry, self.terminate_landing_.get()));
        }
        crate::compat::cpp_try!(self.bind_incoming_parameters(function_record));
        crate::compat::cpp_try!(self.closure_captures());
        if let Some(coroutine) = coroutine {
            return self.lower_coroutine(coroutine, body.must().body.get().must());
        }
        let location = body.map_or(0, |body| body.body.get().must().base_.location);
        if self.result_destination_.get().kind != ValueKind::None
            && let Some(body) = body
            && super::function_records_h::UsesFunctionBody(function_record)
            && body.try_block.is_null()
        {
            let mut single = true;
            // The C++ out-parameter aliases this owner field. Copy it across
            // the recursive receiver borrow, then publish even on failure.
            let mut returned = self.returned_local_.get();
            let result =
                self.returned_local(body.body.get().must().upcast(), &mut returned, &mut single);
            self.returned_local_.set(returned);
            crate::compat::cpp_try!(result);
            if !single {
                self.returned_local_.set(None);
            }
        }
        if function_record.copy_kind.get() != super::function_records_h::CopyKind::None
            && (function_record.implicit.get() || function_record.synthesized.get())
        {
            crate::compat::cpp_try!(self.copy_members_plan(location));
            crate::compat::cpp_try!(self.finish_body());
            crate::compat::cpp_try!(self.place_late_blocks());
            crate::compat::cpp_try!(self.place_terminate_landing());
            if !self.lowering_.streaming() {
                self.builder_.finish();
            }
            return Ok(());
        }
        let mut enclosing_try = usize::MAX;
        let function_try = body.is_some_and(|body| !body.try_block.is_null()) && !self.deleting_;
        if function_try && !function_record.destructor.get() {
            enclosing_try = crate::compat::cpp_try!(self.begin_function_try());
        }
        if function_record.constructor.get() {
            let stored = crate::compat::cpp_try!(self.detached_body());
            self.body_detached_.set(stored);
            crate::compat::cpp_try!(self.initialize_subobjects(location));
        }
        if inert_destructor {
            crate::compat::cpp_try!(self.finish_body());
            if !self.lowering_.streaming() {
                self.builder_.finish();
            }
            return Ok(());
        }
        let calls_complete =
            self.deleting_ && !crate::compat::cpp_try!(self.deleting_inlines_body(location));
        let mut regions = function_record.destructor.get()
            && !calls_complete
            && crate::compat::cpp_try!(self.destructor_regions(location));
        if self.deleting_ {
            if calls_complete {
                self.subobjects_.clear();
            }
            crate::compat::cpp_try!(self.subobjects_.push(Subobject {
                base: None,
                member: None,
                element: -1,
                deallocation: true,
            }));
            regions = true;
        }
        if function_try && function_record.destructor.get() {
            enclosing_try = crate::compat::cpp_try!(self.begin_function_try());
        }
        if regions {
            crate::compat::cpp_try!(self.destructor_body(location, calls_complete));
            if function_try {
                crate::compat::cpp_try!(self.end_try(enclosing_try, None));
            }
            crate::compat::cpp_try!(self.finish_body());
            crate::compat::cpp_try!(self.place_late_blocks());
            crate::compat::cpp_try!(self.place_terminate_landing());
            if !self.lowering_.streaming() {
                self.builder_.finish();
            }
            return Ok(());
        }
        if function_record.destructor.get() && self.destructor_stores_tables() {
            crate::compat::cpp_try!(self.store_vptr(location));
        }
        if let Some(body) = body
            && super::function_records_h::UsesFunctionBody(function_record)
        {
            crate::compat::cpp_try!(self.compound(body.body.get().must()));
        }
        self.body_target_.set(kNoId);
        if function_try
            && self.constructor_region_.get()
            && !self.terminated_.get()
            && self.cleanups_.is_empty()
        {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
            self.constructor_region_.set(false);
        }
        if function_try {
            crate::compat::cpp_try!(self.end_try(enclosing_try, None));
        }
        crate::compat::cpp_try!(self.finish_body());
        crate::compat::cpp_try!(self.place_late_blocks());
        crate::compat::cpp_try!(self.place_terminate_landing());
        if !self.lowering_.streaming() {
            self.builder_.finish();
        }
        Ok(())
    }

    fn bind_incoming_parameters(
        &self,
        function_record: &'u FunctionEntity,
    ) -> Result<(), EmissionFailure> {
        let mut index = 0u32;
        if crate::compat::cpp_try!(self.lowering_.indirect_result_function(function_record)) {
            let stored = Value::temp(self.builder_.parameter(index));
            self.result_destination_.set(stored);
            index = index.wrapping_add(1);
        }
        if function_record.member.get() && !function_record.is_static.get() {
            let pointer = self.program_.pointer_type();
            let stored =
                crate::compat::cpp_try!(self.new_slot(self.lowering_.this_name(), pointer));
            self.this_slot_.set(stored);
            let incoming = RValue {
                value: Value::temp(self.builder_.parameter(index)),
                r#type: pointer,
            };
            let mut place: Place = crate::compat::zeroed::zeroed();
            place.storage = Value::slot(self.this_slot_.get());
            crate::compat::cpp_try!(self.store(pointer, &incoming, &place));
            index = index.wrapping_add(1);
        }
        let implicit_copy = function_record.implicit.get()
            && function_record.copy_kind.get() != super::function_records_h::CopyKind::None
            && function_record
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .param_count()
                == 1;
        let hidden = ProgramLowering::HiddenBaseParameters(
            function_record,
            if self.base_entry_ {
                EntryVariant::Base
            } else if self.deleting_ {
                EntryVariant::Deleting
            } else {
                EntryVariant::Complete
            },
        );
        if hidden {
            let stored = Value::temp(self.builder_.parameter(index));
            self.vtt_param_.set(stored);
            index = index.wrapping_add(1);
        }
        let mut binding = function_record
            .scope
            .get()
            .and_then(|scope| scope.bindings.get());
        let mut parameter_index = 0;
        while let Some(current) = binding {
            if current.kind != super::semantic_graph_h::BindingKind::Parameter {
                binding = current.next.get();
                continue;
            }
            let ty = current.r#type.get().must();
            let reference = ty.is_reference();
            let slot_type = if reference {
                self.program_.pointer_type()
            } else {
                let parameter = if ty.kind == super::semantic_types_h::TypeKind::Array
                    || ty.kind == super::semantic_types_h::TypeKind::Function
                {
                    crate::compat::cpp_try!(
                        self.lowering_.unit_graph().types.adjusted_parameter(ty)
                    )
                } else {
                    ty
                };
                crate::compat::cpp_try!(self.lowering_.storage_type(parameter))
            };
            let slot = if let Some(identifier) = current.name.borrow() {
                let name = crate::compat::cpp_try!(
                    self.lowering_
                        .parameter_name(identifier)
                        .map_err(SymbolFailure::from)
                );
                crate::compat::cpp_try!(self.new_slot(name, slot_type))
            } else if implicit_copy {
                crate::compat::cpp_try!(self.new_slot(self.lowering_.other_name(), slot_type))
            } else {
                crate::compat::cpp_try!(self.parameter_slot(index, slot_type))
            };
            let mut local = Local {
                slot,
                reference,
                captured: false,
                address: Value::none(),
                depth: 0,
            };
            let incoming_temp = self.builder_.parameter(index);
            let mut incoming = RValue {
                value: Value::temp(incoming_temp),
                r#type: self.builder_.temp_type(incoming_temp as usize),
            };
            let mut place: Place = crate::compat::zeroed::zeroed();
            place.storage = Value::slot(local.slot);
            let cls = if local.reference {
                None
            } else {
                ty.unqualified_type().class_entity()
            };
            if ty.transparent_union() {
                place.untyped = true;
                crate::compat::cpp_try!(self.store(incoming.r#type, &incoming, &place));
            } else if let Some(cls) = cls
                && !crate::compat::cpp_try!(self.lowering_.passed_directly(cls))
            {
                local.address = incoming.value;
            } else if let Some(cls) = cls {
                if !cls.empty.get() {
                    let address = crate::compat::cpp_try!(self.address_of(&place));
                    crate::compat::cpp_try!(self.copy_object(Some(ty), incoming.value, address, 0));
                }
            } else {
                if incoming.r#type != slot_type {
                    let signature = function_record.base.r#type.get().must().canonical_type();
                    let abi_type = signature.param_list()[parameter_index];
                    let converted = crate::compat::cpp_try!(self.convert(
                        &incoming,
                        abi_type,
                        ty,
                        ConversionContext::Initialization,
                        false,
                    ));
                    incoming = crate::compat::cpp_try!(self.fit(&converted, ty));
                }
                crate::compat::cpp_try!(self.store(slot_type, &incoming, &place));
            }
            local.depth = self.cleanups_.len();
            crate::compat::cpp_try!(
                self.local_index_
                    .set(current.entity.ptr().cast(), self.locals_.len() as u32)
            );
            crate::compat::cpp_try!(self.locals_.push(local));
            crate::compat::cpp_try!(self.parameter_slots_.push(local.slot));
            index = index.wrapping_add(1);
            parameter_index += 1;
            binding = current.next.get();
        }
        if let Some(scope) = function_record.scope.get()
            && scope.c_definition_parameters()
        {
            let bounds = self
                .lowering_
                .unit_graph()
                .runtime_bounds_ref(std::ptr::from_ref(scope).cast());
            self.evaluate_runtime_bounds(bounds, None, function_record.definition_location.get())?;
        }
        if function_record.scope.is_null()
            && !(self.base_entry_ && function_record.inherits_virtual.get())
        {
            let ty = function_record.base.r#type.get().must().canonical_type();
            for _ in 0..ty.param_count() {
                let incoming_temp = self.builder_.parameter(index);
                let slot_type = self.builder_.temp_type(incoming_temp as usize);
                let slot = if implicit_copy {
                    crate::compat::cpp_try!(self.new_slot(self.lowering_.other_name(), slot_type))
                } else {
                    crate::compat::cpp_try!(self.parameter_slot(index, slot_type))
                };
                let incoming = RValue {
                    value: Value::temp(incoming_temp),
                    r#type: slot_type,
                };
                let mut place: Place = crate::compat::zeroed::zeroed();
                place.storage = Value::slot(slot);
                crate::compat::cpp_try!(self.store(slot_type, &incoming, &place));
                crate::compat::cpp_try!(self.parameter_slots_.push(slot));
                index = index.wrapping_add(1);
            }
        }

        Ok(())
    }

    pub fn destructor_body(
        &self,
        location: u32,
        calls_complete: bool,
    ) -> Result<(), EmissionFailure> {
        let function = self.function().must();
        let body = function.body.borrow();
        self.destructor_region_.set(true);
        let stored = crate::compat::cpp_try!(self.new_block(BlockKind::DestructorCleanup));
        self.destructor_cleanup_.set(stored);
        if self.subobjects_.len() > 8 {
            let i64 = Type::scalar(TypeKind::I64);
            let stored =
                crate::compat::cpp_try!(self.generated_slot(SlotKind::DestructorProgress, i64));
            self.destructor_progress_.set(stored);
            let mut progress: Place = crate::compat::zeroed::zeroed();
            progress.storage = Value::slot(self.destructor_progress_.get());
            let zero = crate::compat::cpp_try!(self.integer(i64, 0));
            crate::compat::cpp_try!(self.store(i64, &zero, &progress));
        }
        crate::compat::cpp_try!(
            self.emit_marker(Opcode::EhCleanup, self.destructor_cleanup_.get())
        );
        let stored = !calls_complete && crate::compat::cpp_try!(self.detached_body());
        self.body_detached_.set(stored);
        if self.body_detached_.get() {
            let stored = crate::compat::cpp_try!(self.new_block(BlockKind::DestructorCleanupEntry));
            self.body_target_.set(stored);
            self.body_depth_.set(self.eh_contexts_.len());
        }
        if calls_complete {
            crate::compat::cpp_try!(self.call_complete_destructor(location));
        } else {
            if self.destructor_stores_tables() {
                crate::compat::cpp_try!(self.store_vptr(location));
            }
            if let Some(body) = body
                && super::function_records_h::UsesFunctionBody(function)
            {
                crate::compat::cpp_try!(self.compound(body.body.get().must()));
            }
        }
        self.body_entry_.set(self.body_target_.get());
        self.body_target_.set(kNoId);
        if !self.terminated_.get() {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
            if self.destructor_epilogue_.get() != kNoId {
                crate::compat::cpp_try!(self.jump(self.destructor_epilogue_.get()));
            }
        }
        if self.destructor_epilogue_.get() != kNoId {
            crate::compat::cpp_try!(self.place(self.destructor_epilogue_.get()));
        }
        crate::compat::cpp_try!(self.destructor_epilogue(location));
        self.destructor_region_.set(false);
        Ok(())
    }

    pub fn lower_temporary_initializer(
        &self,
        global: SymbolId,
        ty: &'u SemanticType,
        expr: Node<'u, Expr>,
        _location: u32,
    ) -> Result<(), EmissionFailure> {
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = Value::symbol(global);
        let mut value =
            crate::compat::cpp_try!(self.operand(expr, ConversionContext::Initialization));
        value = crate::compat::cpp_try!(self.fit(&value, ty));
        let storage_type = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
        self.store(storage_type, &value, &place)
    }

    #[inline(never)]
    pub fn lower_terminate_helper(
        &self,
        begin_catch: SymbolId,
        terminate_function: SymbolId,
    ) -> Result<(), EmissionFailure> {
        let exception = Value::temp(self.builder_.parameter(0));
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
        crate::compat::cpp_try!(self.builder_.call(
            self.program_.pointer_type(),
            Value::symbol(begin_catch),
            std::slice::from_ref(&exception),
            kNoId,
            0,
            0,
        ));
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
        crate::compat::cpp_try!(self.builder_.call(
            Type::scalar(TypeKind::Void),
            Value::symbol(terminate_function),
            &[],
            kNoId,
            0,
            0,
        ));
        crate::compat::cpp_try!(
            self.terminate(&make_instruction(Opcode::Return, self.result_type_))
        );
        if !self.lowering_.streaming() {
            self.builder_.finish();
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn compound_literal(
        &self,
        expr: Node<'u, FunctionalCastExpr>,
    ) -> Result<Place, EmissionFailure> {
        use super::c_compound_literals_cpp::CompoundInitialization as Init;
        self.lower_local_compound(
            expr,
            || {
                let bounds = self
                    .lowering_
                    .unit_graph()
                    .runtime_bounds_ref(expr.as_ptr().cast());
                self.evaluate_runtime_bounds(bounds, None, expr.base_.location)?;
                Ok(())
            },
            || self.lowering_.compound_literal(expr),
            |ty| {
                let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
                let slot = crate::compat::cpp_try!(self.generated_slot(SlotKind::Tmpobj, storage));
                crate::compat::cpp_try!(self.compound_slots_.set(expr.as_ptr().cast(), slot));
                Ok(slot)
            },
            |plan, ty, object, braced, location| {
                match plan {
                    Init::ConstantCopy => {
                        let destination = self.address_of(object)?;
                        let source = Value::symbol(self.lowering_.compound_literal(expr)?);
                        self.copy_object(Some(ty), source, destination, location)?;
                    }
                    Init::Array => crate::compat::cpp_try!(
                        self.aggregate_array_object(ty, object, braced, None, location)
                    ),
                    Init::Record(path) => crate::compat::cpp_try!(
                        self.aggregate_object(ty, &path, braced, true, location)
                    ),
                    Init::Vector => {
                        let value = self.vector_list(ty, braced.must())?;
                        let storage = self.lowering_.storage_type(ty)?;
                        self.store(storage, &value, object)?;
                    }
                    Init::Scalar(first) => {
                        let value = if let Some(first) = first {
                            let operand = crate::compat::cpp_try!(
                                self.operand(first, ConversionContext::Initialization)
                            );
                            crate::compat::cpp_try!(self.fit(&operand, ty))
                        } else {
                            crate::compat::cpp_try!(self.zero_value(ty))
                        };
                        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
                        crate::compat::cpp_try!(self.store_initializer(storage, &value, object));
                    }
                }
                Ok(())
            },
        )
    }
}

/// An automatic initializer's admitted semantic type. Body and flow reads
/// below return copies of original records, never references into vectors
/// across a lowering demand that can grow them.
#[derive(Clone, Copy)]
pub(super) struct AutoInitType<'u>(&'u SemanticType);

impl<'u> AutoInitType<'u> {
    pub(super) fn record(self) -> &'u SemanticType {
        self.0
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub(super) fn auto_init_declared_type(&self, variable: &'u VariableEntity) -> AutoInitType<'u> {
        AutoInitType(variable.base.r#type.get().must())
    }

    pub(super) fn auto_init_type_size(
        &self,
        ty: AutoInitType<'u>,
        location: u32,
    ) -> Result<u64, EmissionFailure> {
        Ok(crate::compat::cpp_try!(
            self.lowering_.size_of(ty.0, location)
        ))
    }

    pub(super) fn auto_init_type_alignment(
        &self,
        ty: AutoInitType<'u>,
        location: u32,
    ) -> Result<u64, EmissionFailure> {
        Ok(crate::compat::cpp_try!(
            self.lowering_.alignment_of(ty.0, location)
        ))
    }

    pub(super) fn auto_init_storage_type(
        &self,
        ty: AutoInitType<'u>,
    ) -> Result<Type, EmissionFailure> {
        Ok(crate::compat::cpp_try!(self.lowering_.storage_type(ty.0)))
    }

    pub(super) fn auto_init_null_member_pointers(
        &self,
        ty: AutoInitType<'u>,
        storage: Value,
    ) -> Result<(), EmissionFailure> {
        self.null_data_member_pointers(ty.0, storage, 0, true)
    }

    pub(super) fn auto_init_zero_value(
        &self,
        ty: AutoInitType<'u>,
    ) -> Result<RValue, EmissionFailure> {
        self.zero_value(ty.0)
    }

    pub(super) fn ensure_auto_init_flow(&self) -> Result<(), BadAlloc> {
        let mut slot = self.auto_init_flow_.try_borrow_mut().must();
        if slot.is_null() {
            slot.reset(Some(crate::compat::cpp_try!(
                crate::compat::owned::Owned::try_new_with(|| Ok::<_, BadAlloc>(
                    AutoInitFlow::default()
                ))
            )));
        }
        Ok(())
    }

    pub(super) fn append_auto_init_local(
        &self,
        ty: AutoInitType<'u>,
        storage: Value,
        bytes: u64,
        alignment: u64,
    ) -> Result<(), BadAlloc> {
        let new_len = {
            let mut slot = self.auto_init_flow_.try_borrow_mut().must();
            let locals = &mut slot.get_mut().must().locals;
            crate::compat::cpp_try!(vector::push(
                locals,
                AutoInitLocal {
                    r#type: ty.0,
                    storage,
                    bytes,
                    alignment,
                    parent: self.auto_init_current_.get(),
                    last_descendant: 0,
                }
            ));
            locals.len() as u32
        };
        self.auto_init_current_.set(new_len);
        Ok(())
    }

    pub(super) fn append_auto_init_edge(
        &self,
        instruction: InstId,
        from: u32,
    ) -> Result<(), BadAlloc> {
        let mut slot = self.auto_init_flow_.try_borrow_mut().must();
        let edges = &mut slot.get_mut().must().edges;
        vector::push(edges, AutoInitEdge { instruction, from })
    }

    pub(super) fn auto_init_local_count(&self) -> usize {
        self.auto_init_flow_
            .try_borrow()
            .must()
            .get()
            .must()
            .locals
            .len()
    }

    pub(super) fn auto_init_local(&self, index: usize) -> AutoInitLocal<'u> {
        self.auto_init_flow_.try_borrow().must().get().must().locals[index]
    }

    pub(super) fn auto_init_local_emission(
        &self,
        index: usize,
    ) -> (AutoInitType<'u>, Value, u64, u64) {
        let local = self.auto_init_local(index);
        (
            AutoInitType(local.r#type),
            local.storage,
            local.bytes,
            local.alignment,
        )
    }

    pub(super) fn set_auto_init_descendant(&self, index: usize, last_descendant: u32) -> u32 {
        let mut slot = self.auto_init_flow_.try_borrow_mut().must();
        let local = &mut slot.get_mut().must().locals[index];
        local.last_descendant = last_descendant;
        local.parent
    }

    pub(super) fn auto_init_labels_empty(&self) -> bool {
        self.auto_init_flow_
            .try_borrow()
            .must()
            .get()
            .must()
            .labels
            .is_empty()
    }

    pub(super) fn auto_init_label(&self, block: BlockId) -> Option<u32> {
        self.auto_init_flow_
            .try_borrow()
            .must()
            .get()
            .must()
            .labels
            .get(block as usize)
            .copied()
    }

    pub(super) fn auto_init_edge_count(&self) -> usize {
        self.auto_init_flow_
            .try_borrow()
            .must()
            .get()
            .must()
            .edges
            .len()
    }

    pub(super) fn auto_init_edge(&self, index: usize) -> AutoInitEdge {
        self.auto_init_flow_.try_borrow().must().get().must().edges[index]
    }

    pub(super) fn auto_init_last_instruction(&self) -> InstId {
        let count = self.builder_.instructions_len();
        (count - 1) as u32
    }

    pub(super) fn auto_init_instruction(&self, id: usize) -> Instruction {
        self.builder_.instruction(id)
    }

    pub(super) fn auto_init_set_inline(&self, id: usize, slot: usize, value: Value) {
        self.builder_.with_body_mut(|body| {
            body.instructions[id].ops[slot] = value;
        });
    }

    pub(super) fn auto_init_extra(&self, index: usize) -> Value {
        self.builder_.with_body(|body| body.operands[index])
    }

    pub(super) fn auto_init_set_extra(&self, index: usize, value: Value) {
        self.builder_.with_body_mut(|body| {
            body.operands[index] = value;
        });
    }

    pub(super) fn auto_init_code_label_count(&self) -> usize {
        self.builder_.with_body(|body| body.code_labels.len())
    }

    pub(super) fn auto_init_code_label_block(&self, index: usize) -> BlockId {
        self.builder_
            .with_body(|body| body.code_labels[index].block)
    }
}
