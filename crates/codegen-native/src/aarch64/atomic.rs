//! Translation of dev/src/aarch64/atomic.cpp.
use super::aarch64_error_h::AArch64Error;
use super::aarch64_mir_h::{Fixup, Op};
use super::aarch64_selector_h::Selector;
use super::allocation_cpp::Error;
use super::lowir_instruction_h::{Instruction, kNoId};
use super::lowir_types_h::{MemoryOrder, Opcode, storage_bytes};
use crate::compat::{byte_string::ByteString, vector};

impl Selector<'_> {
    pub(super) fn atomic(&mut self, inst: &Instruction) -> Result<(), Error> {
        if inst.op == Opcode::AtomicSignalFence {
            return Ok(());
        }
        if inst.op == Opcode::AtomicThreadFence {
            if inst.order != MemoryOrder::Relaxed {
                self.out_.emit(Op::Dmb, 0, 0, 0, 0)?;
            }
            return Ok(());
        }
        let bytes = storage_bytes(inst.r#type) as u32;
        if bytes > 8 {
            return Err(AArch64Error::new(&ByteString::from_bytes(
                b"unsupported wide AArch64 atomic access",
            )?)?
            .into());
        }
        let size = (match bytes {
            1 => 0,
            2 => 1,
            4 => 2,
            _ => 3,
        }) << 30;
        let acquire = matches!(
            inst.order,
            MemoryOrder::Acquire | MemoryOrder::Consume | MemoryOrder::AcqRel | MemoryOrder::SeqCst
        );
        let release = matches!(
            inst.order,
            MemoryOrder::Release | MemoryOrder::AcqRel | MemoryOrder::SeqCst
        );
        self.address(10, inst.ops[usize::from(inst.op == Opcode::AtomicStore)])?;
        if inst.op == Opcode::AtomicLoad {
            if acquire {
                self.out_.emit(Op::Ldar, 9, 10, 0, size)?;
            } else {
                self.access(false, 9, 10, 0, bytes)?;
            }
            return self.save(9, inst.result, false);
        }
        if inst.op == Opcode::AtomicStore {
            self.value(11, inst.ops[0], inst.r#type)?;
            if release {
                self.out_.emit(Op::Stlr, 11, 10, 0, size)?;
            } else {
                self.access(true, 11, 10, 0, bytes)?;
            }
            return Ok(());
        }
        let compare = inst.op == Opcode::AtomicCompareExchange;
        self.value(11, inst.ops[if compare { 2 } else { 1 }], inst.r#type)?;
        if compare {
            self.address(17, inst.ops[1])?;
            self.access(false, 17, 17, 0, bytes)?;
        }
        let retry = self.out_.labels.len() as u32;
        let failed = retry + 1;
        let done = retry + 2;
        vector::resize(&mut self.out_.labels, (done + 1) as usize, 0)?;
        self.out_.bind(retry);
        self.out_.emit(
            Op::Ldxr,
            9,
            10,
            0,
            size | if acquire || compare { 0x8000 } else { 0 },
        )?;
        if compare {
            self.out_.emit(Op::Subs, 31, 9, 17, 0)?;
            self.out_.reference(Op::BCond, Fixup::Block, failed, 1, 0)?;
        }
        let add = inst.op == Opcode::AtomicAddFetch;
        if add {
            self.out_.emit(Op::Add, 15, 9, 11, 0)?;
        }
        self.out_.emit(
            Op::Stxr,
            if add { 15 } else { 11 },
            10,
            16,
            size | if release { 0x8000 } else { 0 },
        )?;
        self.out_.reference(Op::Cbnz, Fixup::Block, retry, 16, 0)?;
        if compare {
            self.constant(9, 1)?;
            self.out_.reference(Op::B, Fixup::Block, done, 0, 0)?;
            self.out_.bind(failed);
            self.out_.emit(Op::Clrex, 0, 0, 0, 0)?;
            self.address(17, inst.ops[1])?;
            self.access(true, 9, 17, 0, bytes)?;
            self.constant(9, 0)?;
            self.out_.bind(done);
        }
        if inst.result != kNoId {
            self.save(if add { 15 } else { 9 }, inst.result, false)?;
        }
        Ok(())
    }
}
