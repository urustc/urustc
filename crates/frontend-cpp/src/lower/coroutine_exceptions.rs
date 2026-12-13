//! Translation of dev/src/lower/coroutine_exceptions.cpp.
#![forbid(unsafe_code)]
use super::{
    coroutine_frame_h::{
        CoroutineBody, CoroutineFrameLayout, CoroutineStartup, CoroutineSuspension, StartupObject,
    },
    function_lowering_cpp::EmissionFailure,
    function_lowering_h::{BodyBuilderSlot, Cleanup, FunctionLowering, Place},
    lowir_builder_cpp::make_instruction,
    lowir_instruction_h::{BlockId, SymbolId, Value, kNoId},
    lowir_local_kinds_h::BlockKind,
    lowir_types_h::{ComparePredicate, Opcode, Type, TypeKind, ValueKind},
    machine_exception_analysis_h::Error as AnalysisError,
    machine_exception_layout_h::{ExceptionLayout, analyze_exception_layout},
    member_pointer_representation_cpp::AbiWordType,
    program_lowering_h::ProgramHandle,
    semantic_types_h::Type as SemanticType,
    symbol_lowering_cpp::SymbolFailure,
    target_model_h::is_wasm,
};
use crate::compat::{BadAlloc, vector};

pub(super) enum CoroutineFrameField {
    InitialResumed,
    Resume,
    State,
}

/// The active actor and its source operands remain with their owner. Each
/// demand is made at its original point and no actor loan spans emissions.
pub(super) struct CoroutineExceptionDemands<
    Field,
    Rethrow,
    Unhandled,
    Count,
    Destroy,
    Push,
    Begin,
    Discard,
    Cleanup,
> {
    pub field: Field,
    pub rethrow: Rethrow,
    pub unhandled: Unhandled,
    pub count: Count,
    pub destroy: Destroy,
    pub push: Push,
    pub begin: Begin,
    pub discard: Discard,
    pub cleanup: Cleanup,
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub(super) fn remember_coroutine_object(
        &self,
        startup: &mut CoroutineStartup<'u>,
        ty: &'u SemanticType,
        address: Value,
        offset: u64,
    ) -> Result<(), EmissionFailure> {
        if startup.landing == kNoId {
            return Ok(());
        }
        if !Self::needs_destruction(ty) {
            return Ok(());
        }
        vector::push(
            &mut startup.objects,
            StartupObject {
                storage: address,
                r#type: ty,
                offset,
            },
        )?;
        let word = Type::scalar(TypeKind::U32);
        let mut completed: Place = crate::compat::zeroed::zeroed();
        completed.storage = Value::slot(startup.completed);
        let count = self.integer(word, startup.objects.len() as u64)?;
        self.store(word, &count, &completed)
    }

    #[inline(never)]
    pub(super) fn unwind_coroutine_startup(
        &self,
        startup: &CoroutineStartup<'u>,
        layout: &CoroutineFrameLayout<'u>,
        frame: Value,
        bytes: u64,
        free_frame: impl FnOnce(Value) -> Result<(), EmissionFailure>,
    ) -> Result<(), EmissionFailure> {
        if startup.landing == kNoId {
            return Ok(());
        }
        let byte = Type::scalar(TypeKind::U8);
        let word = Type::scalar(TypeKind::U32);
        let destroy = self.new_block(BlockKind::IfThen)?;
        let propagate = self.new_block(BlockKind::IfEnd)?;
        self.place(startup.landing)?;
        let started_place = self.coroutine_place(frame, layout.initial_resumed)?;
        let started = self.load(byte, &started_place)?;
        let zero = self.integer(byte, 0)?;
        let test = self.compare(ComparePredicate::Eq, byte, &started, &zero)?;
        self.branch(&test, destroy, propagate)?;
        self.place(destroy)?;
        let mut completed: Place = crate::compat::zeroed::zeroed();
        completed.storage = Value::slot(startup.completed);
        let count = self.load(word, &completed)?;
        for i in (0..startup.objects.len()).rev() {
            let action = self.new_block(BlockKind::IfThen)?;
            let done = self.new_block(BlockKind::IfEnd)?;
            let number = self.integer(word, (i + 1) as u64)?;
            let test = self.compare(ComparePredicate::Ge, word, &count, &number)?;
            self.branch(&test, action, done)?;
            self.place(action)?;
            let mut cleanup: Cleanup<'u> = crate::compat::zeroed::zeroed();
            let object = &startup.objects[i];
            cleanup.storage = if object.storage.is(ValueKind::None) {
                self.coroutine_place(frame, object.offset)?.storage
            } else {
                object.storage
            };
            cleanup.r#type = Some(object.r#type);
            self.destroy_local(&cleanup, kNoId, true)?;
            self.jump(done)?;
            self.place(done)?;
        }
        let bytes = self
            .integer(AbiWordType(self.program_.target()), bytes)?
            .value;
        free_frame(bytes)?;
        self.jump(propagate)?;
        self.place(propagate)?;
        self.emit_resume(false)
    }

    #[inline(never)]
    pub(super) fn lower_coroutine_exception<Call: Copy>(
        &self,
        demands: CoroutineExceptionDemands<
            impl Fn(CoroutineFrameField) -> (Value, u64),
            impl FnOnce() -> Result<(), EmissionFailure>,
            impl FnOnce() -> Result<(Call, bool), EmissionFailure>,
            impl FnOnce() -> usize,
            impl FnOnce() -> BlockId,
            impl FnOnce(CoroutineSuspension) -> Result<(), BadAlloc>,
            impl FnOnce(Call) -> Result<bool, EmissionFailure>,
            impl FnOnce(Call) -> Result<(), EmissionFailure>,
            impl FnOnce(usize) -> Result<(), EmissionFailure>,
        >,
    ) -> Result<(), EmissionFailure> {
        let place_field = |field| {
            let (address, offset) = (demands.field)(field);
            self.coroutine_place(address, offset)
        };
        let byte = Type::scalar(TypeKind::U8);
        let handle = self.new_block(BlockKind::IfThen)?;
        let propagate = self.new_block(BlockKind::IfElse)?;
        let started_place = place_field(CoroutineFrameField::InitialResumed)?;
        let started = self.load(byte, &started_place)?;
        let zero = self.integer(byte, 0)?;
        let test = self.compare(ComparePredicate::Ne, byte, &started, &zero)?;
        self.branch(&test, handle, propagate)?;
        self.place(propagate)?;
        (demands.rethrow)()?;
        self.place(handle)?;
        let (call, throwing) = (demands.unhandled)()?;
        if throwing {
            let pointer = self.program_.pointer_type();
            let resume = place_field(CoroutineFrameField::Resume)?;
            let zero = self.integer(pointer, 0)?;
            self.store(pointer, &zero, &resume)?;
            let word = Type::scalar(TypeKind::U32);
            let state = place_field(CoroutineFrameField::State)?;
            let number = self.integer(word, (demands.count)() as u64)?;
            self.store(word, &number, &state)?;
            let destroy = (demands.destroy)();
            (demands.push)(CoroutineSuspension {
                resume: kNoId,
                destroy,
                suspended: kNoId,
                r#final: true,
                transfer: Value::none(),
            })?;
        }
        let first = self.cleanups_.len();
        let region = (demands.begin)(call)?;
        (demands.discard)(call)?;
        (demands.cleanup)(first)?;
        self.end_full_expression(region)
    }
}

impl From<AnalysisError> for EmissionFailure {
    fn from(error: AnalysisError) -> Self {
        match error {
            AnalysisError::Allocation(error) => error.into(),
            AnalysisError::String(error) => SymbolFailure::from(error).into(),
            AnalysisError::Exception(error) => SymbolFailure::Exception(error).into(),
        }
    }
}

#[inline(never)]
pub(super) fn reconnect_coroutine_exception_regions(
    symbol: SymbolId,
    program: &ProgramHandle<'_>,
    builder: &BodyBuilderSlot,
    frame: &mut CoroutineBody,
) -> Result<(), EmissionFailure> {
    // Attach the body briefly for analyze_exception_layout, then detach back
    // into `builder` so the loop edits the detached body cleanly while reading
    // program metadata.
    let mut regions = ExceptionLayout::default();
    builder.with_attached_body(program, || {
        program
            .with_program(|p| analyze_exception_layout(p, symbol, &mut regions, is_wasm(p.target)))
    })?;
    let void_type = Type::scalar(TypeKind::Void);
    let pointer_type = program.pointer_type();
    let mut stack = Vec::new();
    for point in &mut frame.suspensions {
        if point.suspended == kNoId {
            continue;
        }
        let reached = program.with_program(|p| {
            regions.analysis.suspended_regions(
                p,
                symbol,
                regions.layout_of[point.suspended as usize],
                &mut stack,
            )
        })?;
        let last = builder.last_instruction(point.suspended);
        let (mut transfer, operand) = if reached && !point.transfer.is(ValueKind::None) {
            (
                make_instruction(Opcode::Return, pointer_type),
                point.transfer,
            )
        } else {
            (
                make_instruction(Opcode::Jump, void_type),
                Value::block(frame.suspend),
            )
        };
        transfer.ops[0] = operand;
        builder.set_instruction(last as usize, transfer);
        if !reached {
            point.destroy = kNoId;
            point.resume = kNoId;
            continue;
        }
        let mut after = kNoId;
        for _ in &stack {
            after = builder.insert_after(
                point.suspended,
                after,
                make_instruction(Opcode::EhEnd, void_type),
            )?;
        }
        let reopen = |target| -> Result<BlockId, EmissionFailure> {
            if stack.is_empty() {
                return Ok(target);
            }
            let entry = builder.add_block(0, BlockKind::IfThen)?;
            builder.place_block(entry)?;
            builder.set_insertion_block(entry);
            for &(op, landing) in stack.iter().rev() {
                let mut mark = make_instruction(op, void_type);
                mark.ops[0] = Value::block(landing);
                builder.append(mark)?;
            }
            builder.with_builder_mut(|b| b.jump(target))?;
            Ok(entry)
        };
        point.resume = if point.r#final {
            kNoId
        } else {
            reopen(point.resume)?
        };
        point.destroy = reopen(point.destroy)?;
    }
    Ok(())
}
