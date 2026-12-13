//! Translation of dev/src/native/link/routine_builder.h.
use super::lowir_builder_h::BodyBuilder;
use super::lowir_instruction_h::*;
use super::lowir_program_h::{FunctionBody, Program};
use super::lowir_records_h::SignatureId;
use super::lowir_types_h::{BinaryOp, ComparePredicate, TypeKind};
use crate::compat::{BadAlloc, nullable_owned::NullableOwned};
use std::convert::Infallible;

pub type Kind = TypeKind;

#[derive(Clone, Copy)]
pub struct DataWord {
    pub symbol: SymbolId,
    pub value: i64,
}

/// The program being written, exclusively lent for 'a. An active routine
/// gives the metadata writer and body editor disjoint loans.
pub struct RuntimeProgram<'a> {
    pub(super) program_: &'a mut Program,
}
impl<'a> RuntimeProgram<'a> {
    pub fn new(program: &'a mut Program) -> Self {
        Self { program_: program }
    }
}

/// Owns the original live body allocation while the runtime builder edits
/// it. The runtime surface may grow metadata and declare other functions,
/// but cannot reset the selected definition. Restore before the next body
/// or compilation demand, including early failure.
pub struct RuntimeRoutine<'s> {
    pub(super) program: &'s mut Program,
    pub(super) body: NullableOwned<FunctionBody>,
    pub(super) definition: usize,
    pub(super) signature: SignatureId,
}

impl Drop for RuntimeRoutine<'_> {
    fn drop(&mut self) {
        self.program.functions[self.definition].body = std::mem::take(&mut self.body);
    }
}

pub struct RoutineBuilder<'a> {
    pub(super) builder_: BodyBuilder<'a>,
}
impl Drop for RoutineBuilder<'_> {
    fn drop(&mut self) {
        self.builder_.finish();
    }
}
impl RoutineBuilder<'_> {
    pub fn copy_deleted(_other: &Self, deleted: Infallible) -> Self {
        match deleted {}
    }
    pub fn assign_deleted(&mut self, _other: &Self, deleted: Infallible) -> &mut Self {
        match deleted {}
    }
    pub fn param(&self, index: u32) -> Value {
        Value::temp(index)
    }
    pub fn integer(&mut self, value: i64) -> Result<Value, BadAlloc> {
        self.builder_.integer(value)
    }
    pub fn add(&mut self, kind: Kind, a: Value, b: Value) -> Result<Value, BadAlloc> {
        self.binary(BinaryOp::Add, kind, a, b)
    }
    pub fn equal(&mut self, kind: Kind, a: Value, b: Value) -> Result<Value, BadAlloc> {
        self.compare(ComparePredicate::Eq, kind, a, b)
    }
    pub fn jump(&mut self, target: BlockId) -> Result<(), BadAlloc> {
        self.builder_.jump(target)
    }
    pub fn branch(
        &mut self,
        condition: Value,
        if_true: BlockId,
        if_false: BlockId,
    ) -> Result<(), BadAlloc> {
        self.builder_.branch(condition, if_true, if_false)
    }
}
