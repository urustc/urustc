use super::aarch64_error_h::AArch64Error;
use super::aarch64_mir_h::{Fixup, Op};
use super::aarch64_selector_h::Selector;
use super::allocation_cpp::Error;
use super::lowir_instruction_h::{Instruction, Value, kNoId};
use super::lowir_types_h::{MemoryOrder, Opcode, TypeKind, storage_bytes};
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
        let acquire = matches!(
            inst.order,
            MemoryOrder::Acquire | MemoryOrder::Consume | MemoryOrder::AcqRel | MemoryOrder::SeqCst
        );
        let release = matches!(
            inst.order,
            MemoryOrder::Release | MemoryOrder::AcqRel | MemoryOrder::SeqCst
        );
        self.address(10, inst.ops[usize::from(inst.op == Opcode::AtomicStore)])?;
        if bytes > 8 {
            return self.wide_atomic(inst, acquire, release);
        }
        let size = (match bytes {
            1 => 0,
            2 => 1,
            4 => 2,
            _ => 3,
        }) << 30;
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

    /// An operation on the sixteen bytes at `x10`, by exclusive pairs. A
    /// load of a pair is one access only when a store of the pair follows it
    /// and succeeds. A load, and a comparison that fails, therefore store
    /// what they read.
    fn wide_atomic(
        &mut self,
        inst: &Instruction,
        acquire: bool,
        release: bool,
    ) -> Result<(), Error> {
        let load = inst.op == Opcode::AtomicLoad;
        let add = inst.op == Opcode::AtomicAddFetch;
        let compare = inst.op == Opcode::AtomicCompareExchange;
        if inst.r#type.kind() != TypeKind::I128 {
            return Err(AArch64Error::new(&ByteString::from_bytes(
                b"unsupported AArch64 atomic type",
            )?)?
            .into());
        }
        if !load {
            let operand = match inst.op {
                Opcode::AtomicStore => 0,
                Opcode::AtomicCompareExchange => 2,
                _ => 1,
            };
            self.pair(inst.ops[operand], 9, 11)?;
        }
        if compare {
            // All six scratch registers are in use between the accesses.
            if self.general_regs_only_ {
                return Err(AArch64Error::new(&ByteString::from_bytes(
                    b"a 16-byte atomic comparison needs vector registers",
                )?)?
                .into());
            }
            self.out_.emit(Op::FmovDX, 16, 9, 0, 0)?;
            self.out_.emit(Op::FmovDX, 17, 11, 0, 0)?;
            self.pair_at(inst.ops[1], 9, 11)?;
        }
        let retry = self.out_.labels.len() as u32;
        let failed = retry + 1;
        let done = retry + 2;
        vector::resize(&mut self.out_.labels, (done + 1) as usize, 0)?;
        let acquires = if acquire { 0x8000 } else { 0 };
        let releases = if release { 0x8000 } else { 0 };
        self.out_.bind(retry);
        self.out_.emit(Op::Ldxp, 15, 10, 0, (16 << 10) | acquires)?;
        if compare {
            self.out_.emit(Op::Subs, 31, 15, 9, 0)?;
            self.out_.emit(Op::Ccmp, 0, 16, 11, 0)?;
            self.out_.reference(Op::BCond, Fixup::Block, failed, 1, 0)?;
            self.out_.emit(Op::FmovXD, 15, 16, 0, 0)?;
            self.out_.emit(Op::FmovXD, 16, 17, 0, 0)?;
        }
        if add {
            self.out_.emit(Op::Adds, 15, 15, 9, 0)?;
            self.out_.emit(Op::Adc, 16, 16, 11, 0)?;
        }
        let (low, high) = if load || add || compare {
            (15, 16)
        } else {
            (9, 11)
        };
        self.out_
            .emit(Op::Stxp, low, 10, 17, (high << 10) | releases)?;
        self.out_.reference(Op::CbnzW, Fixup::Block, retry, 17, 0)?;
        if compare {
            self.constant(9, 1)?;
            self.out_.reference(Op::B, Fixup::Block, done, 0, 0)?;
            self.out_.bind(failed);
            self.out_
                .emit(Op::Stxp, 15, 10, 17, (16 << 10) | releases)?;
            self.out_.reference(Op::CbnzW, Fixup::Block, retry, 17, 0)?;
            self.address(17, inst.ops[1])?;
            self.access(true, 15, 17, 0, 8)?;
            self.access(true, 16, 17, 8, 8)?;
            self.constant(9, 0)?;
            self.out_.bind(done);
            if inst.result != kNoId {
                self.save(9, inst.result, false)?;
            }
        } else if inst.result != kNoId {
            self.save_pair(inst.result, 15, 16)?;
        }
        Ok(())
    }

    /// The two words at the address that `pointer` holds.
    fn pair_at(&mut self, pointer: Value, low: u32, high: u32) -> Result<(), Error> {
        self.address(16, pointer)?;
        self.access(false, low, 16, 0, 8)?;
        self.access(false, high, 16, 8, 8)
    }
}
