//! Translation of dev/src/native/select/operand_roles.h.
use super::lowir_instruction_h::Value;
use super::lowir_types_h::{Opcode, ValueKind};

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperandRole {
    Value,
    Address,
    Storage,
}

pub use super::function_selector_h::for_each_operand;

/// The source operand walk. Readers run on each demand so callbacks may
/// update later operands when the owner lends that capability.
#[inline(always)]
pub fn visit_operands<E>(
    op: Opcode,
    operand: impl Fn(usize) -> Value,
    extra_count: impl Fn() -> u32,
    extra: impl Fn(u32) -> Value,
    mut f: impl FnMut(Value, OperandRole) -> Result<(), E>,
) -> Result<(), E> {
    match op {
        Opcode::Const
        | Opcode::Phi
        | Opcode::Exception
        | Opcode::ExceptionSelector
        | Opcode::AtomicThreadFence
        | Opcode::AtomicSignalFence
        | Opcode::EhTry
        | Opcode::EhCleanup
        | Opcode::EhCatch
        | Opcode::EhFilter
        | Opcode::EhCatchAll
        | Opcode::EhEnd
        | Opcode::Resume
        | Opcode::Jump
        | Opcode::Unreachable => return Ok(()),
        Opcode::Addr => {
            f(operand(0), OperandRole::Value)?;
            return Ok(());
        }
        Opcode::Load => {
            f(operand(0), OperandRole::Storage)?;
            return Ok(());
        }
        Opcode::Store => {
            f(operand(0), OperandRole::Value)?;
            f(operand(1), OperandRole::Storage)?;
            return Ok(());
        }
        Opcode::AtomicLoad | Opcode::VaStart | Opcode::VaArg | Opcode::ZeroInit => {
            f(operand(0), OperandRole::Address)?;
            return Ok(());
        }
        Opcode::Index => {
            f(operand(0), OperandRole::Address)?;
            f(operand(1), OperandRole::Value)?;
            return Ok(());
        }
        Opcode::AtomicAddFetch | Opcode::AtomicExchange => {
            f(operand(0), OperandRole::Address)?;
            f(operand(1), OperandRole::Value)?;
            return Ok(());
        }
        Opcode::AtomicCompareExchange => {
            f(operand(0), OperandRole::Address)?;
            f(operand(1), OperandRole::Address)?;
            f(operand(2), OperandRole::Value)?;
            return Ok(());
        }
        Opcode::AtomicStore => {
            f(operand(0), OperandRole::Value)?;
            f(operand(1), OperandRole::Address)?;
            return Ok(());
        }
        Opcode::CopyObject => {
            f(operand(0), OperandRole::Address)?;
            f(operand(1), OperandRole::Address)?;
            return Ok(());
        }
        Opcode::Asm => {
            let mut k = 0u32;
            while k < extra_count() {
                f(extra(k), OperandRole::Value)?;
                k = k.wrapping_add(1);
            }
            return Ok(());
        }
        Opcode::Call => {
            if operand(0).kind != ValueKind::Symbol {
                f(operand(0), OperandRole::Value)?;
            }
            let mut k = 0u32;
            while k < extra_count() {
                f(extra(k), OperandRole::Value)?;
                k = k.wrapping_add(1);
            }
            return Ok(());
        }
        Opcode::Branch => {
            f(operand(0), OperandRole::Value)?;
            return Ok(());
        }
        Opcode::Switch => {
            f(operand(0), OperandRole::Value)?;
            let mut k = 0u32;
            while k < extra_count() {
                f(extra(k), OperandRole::Value)?;
                k = k.wrapping_add(2);
            }
            return Ok(());
        }
        Opcode::Return => {
            if operand(0).kind != ValueKind::None {
                f(operand(0), OperandRole::Value)?;
            }
            return Ok(());
        }
        _ => {
            for k in 0..3 {
                if operand(k).kind != ValueKind::None && operand(k).kind != ValueKind::Block {
                    f(operand(k), OperandRole::Value)?;
                }
            }
        }
    }
    Ok(())
}
