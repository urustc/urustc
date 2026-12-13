//! Translation of dev/src/wasm/select_atomics.cpp.
use super::{
    lowir_instruction_h::{Instruction, kNoId},
    lowir_types_h::{MemoryOrder, Opcode, Type, spelling_Opcode, storage_bytes},
    wasm_mir_h::{Error, Op, ValueType, WasmError, atomic_info, block_type, value_type},
    wasm_selector_h::Selector,
};
use crate::compat::byte_string::ByteString;

fn atomic_op(opcode: Opcode, ty: Type) -> Result<Op, Error> {
    let bytes = storage_bytes(ty) as u32;
    let index = match bytes {
        1 => 0,
        2 => 1,
        4 => 2,
        _ => 3,
    };
    if (!ty.is_integer() && !ty.is_pointer()) || bytes > 8 {
        return Err(WasmError::from_literal(
            b"Wasm atomics require an integer or pointer of at most 64 bits",
        )?
        .into());
    }
    static LOAD: [Op; 4] = [
        Op::I32AtomicLoad8U,
        Op::I32AtomicLoad16U,
        Op::I32AtomicLoad,
        Op::I64AtomicLoad,
    ];
    static STORE: [Op; 4] = [
        Op::I32AtomicStore8,
        Op::I32AtomicStore16,
        Op::I32AtomicStore,
        Op::I64AtomicStore,
    ];
    static ADD: [Op; 4] = [
        Op::I32AtomicRmw8AddU,
        Op::I32AtomicRmw16AddU,
        Op::I32AtomicRmwAdd,
        Op::I64AtomicRmwAdd,
    ];
    static EXCHANGE: [Op; 4] = [
        Op::I32AtomicRmw8XchgU,
        Op::I32AtomicRmw16XchgU,
        Op::I32AtomicRmwXchg,
        Op::I64AtomicRmwXchg,
    ];
    static COMPARE: [Op; 4] = [
        Op::I32AtomicRmw8CmpxchgU,
        Op::I32AtomicRmw16CmpxchgU,
        Op::I32AtomicRmwCmpxchg,
        Op::I64AtomicRmwCmpxchg,
    ];
    Ok(match opcode {
        Opcode::AtomicLoad => LOAD[index],
        Opcode::AtomicStore => STORE[index],
        Opcode::AtomicAddFetch => ADD[index],
        Opcode::AtomicExchange => EXCHANGE[index],
        _ => COMPARE[index],
    })
}

impl Selector<'_> {
    pub(super) fn atomic_instruction(&mut self, inst: &Instruction) -> Result<(), Error> {
        if inst.op == Opcode::AtomicSignalFence
            || (inst.op == Opcode::AtomicThreadFence && inst.order == MemoryOrder::Relaxed)
        {
            return Ok(());
        }
        if !self.module_.atomics {
            let mut message = ByteString::from_bytes(spelling_Opcode(inst.op).to_bytes())?;
            message.insert_prefix(b"unsupported operation in this Wasm profile: ")?;
            message.append(b" (atomics disabled by -mno-atomics)")?;
            return Err(WasmError::new(&message)?.into());
        }
        if inst.op == Opcode::AtomicThreadFence {
            self.out_.emit(Op::AtomicFence, &[0])?;
            return Ok(());
        }
        let op = atomic_op(inst.op, inst.r#type)?;
        let align = u64::from(atomic_info(op).alignment);
        if inst.op == Opcode::AtomicCompareExchange {
            let ty = value_type(inst.r#type)?;
            let expected = self.add_local(ty)?;
            let previous = self.add_local(ty)?;
            self.address(inst.ops[1])?;
            self.out_
                .emit(self.memory_op(inst.r#type, false)?, &[0, 0])?;
            self.out_.emit(Op::LocalSet, &[expected.into()])?;
            self.address(inst.ops[0])?;
            self.out_.emit(Op::LocalGet, &[expected.into()])?;
            self.value(inst.ops[2], inst.r#type)?;
            self.out_.emit(op, &[align, 0])?;
            self.normalize(inst.r#type)?;
            self.out_.emit(Op::LocalTee, &[previous.into()])?;
            self.out_.emit(Op::LocalGet, &[expected.into()])?;
            self.out_.emit(
                if ty == ValueType::I64 {
                    Op::I64Eq
                } else {
                    Op::I32Eq
                },
                &[],
            )?;
            // Compare-exchange produces an i64 boolean independent of its stored type.
            self.out_.emit(Op::I64ExtendI32U, &[])?;
            self.out_
                .emit(Op::LocalSet, &[self.locals_[inst.result as usize].into()])?;
            self.out_
                .emit(Op::LocalGet, &[self.locals_[inst.result as usize].into()])?;
            self.out_.emit(Op::I64Eqz, &[])?;
            self.out_.emit(Op::If, &[block_type(ValueType::Void)])?;
            self.address(inst.ops[1])?;
            self.out_.emit(Op::LocalGet, &[previous.into()])?;
            self.out_
                .emit(self.memory_op(inst.r#type, true)?, &[0, 0])?;
            self.out_.emit(Op::End, &[])?;
            return Ok(());
        }
        self.address(inst.ops[usize::from(inst.op == Opcode::AtomicStore)])?;
        if inst.op == Opcode::AtomicStore {
            self.value(inst.ops[0], inst.r#type)?;
            self.out_.emit(op, &[align, 0])?;
            return Ok(());
        }
        let mut delta = kNoId;
        if inst.op != Opcode::AtomicLoad {
            self.value(inst.ops[1], inst.r#type)?;
            if inst.op == Opcode::AtomicAddFetch {
                delta = self.add_local(value_type(inst.r#type)?)?;
                self.out_.emit(Op::LocalTee, &[delta.into()])?;
            }
        }
        self.out_.emit(op, &[align, 0])?;
        if delta != kNoId {
            self.out_.emit(Op::LocalGet, &[delta.into()])?;
            self.out_.emit(
                if value_type(inst.r#type)? == ValueType::I64 {
                    Op::I64Add
                } else {
                    Op::I32Add
                },
                &[],
            )?;
        }
        self.normalize(inst.r#type)?;
        if inst.result != kNoId {
            self.out_
                .emit(Op::LocalSet, &[self.locals_[inst.result as usize].into()])?;
        } else {
            self.out_.emit(Op::Drop, &[])?;
        }
        Ok(())
    }
}
