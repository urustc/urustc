//! Inline assembly blocks ([`crate::types::asm`]): body IR calls a
//! block's [`crate::bodies::Rvalue::Asm`] callee with its inputs and
//! stores the result tuple's fields to its output places
//! ([`crate::bodies`]' `asm`). Each call lowers to its own backend
//! `assembly` template ([`InlineAsm`], cppgm "Assembly templates") and
//! one `asm` invocation, numbered in first-use order, as the reference
//! emits them (group 30b):
//!
//! - the header: `att` with `att_syntax`, else `intel`; memory `none`
//!   with `nomem`, `read` with `readonly`, else `readwrite`; properties 2
//!   (duplicable) with `pure`, else 1 (an observable effect), plus 4 and
//!   8 (stack, red zone) without `nostack` and 32 with `noreturn` or in
//!   a naked function; state reads 24 (x87 and MXCSR controls) and
//!   writes 7 (flags, x87 and MXCSR status) without `preserves_flags`;
//!   a `global_asm!` block's is `readwrite 1 0 0` ([`super::asmmodule`]);
//! - the arguments, per operand in order: its input value, then its
//!   output's address. A scalar input passes its value, a 128-bit vector
//!   (`v128`) the address of its storage (the input-storage flag). An
//!   output's address is its field of the call's result tuple, whose slot
//!   the block's stores then read;
//! - an operand's access (read 1, write 2) and one register alternative,
//!   written early for `out` and `inout` (rustc's early-clobber outputs),
//!   whose groups are the allocatable general registers for `reg` and
//!   `reg_byte`, `xmm0`..`xmm15` for `xmm_reg`, or an explicit register;
//! - the template's text and uses: a modifier's view ([`modifier_view`]),
//!   else a `reg` or `reg_abcd` operand narrower than 64 bits the 64-bit
//!   one (rustc's default name; target features's reference, `use 0 0 64
//!   0` for a `u16`), else the operand's own (width 0); `reg_abcd`'s
//!   registers are `rax`, `rcx` and `rdx`;
//! - a split `inout` pair's register holds the input's type, written to
//!   the output of the same assembly type; a vector register holds a 32-
//!   or 64-bit scalar, a pointer as `i64` through a slot;
//! - a `const` operand is an `i128` immediate alternative (kind 4, its
//!   value sign- or zero-extended), a `sym` operand a `ptr` symbol
//!   alternative (kind 8: the function's address or the static's data),
//!   each used with form 1; a `label` operand an `i32` with a label
//!   alternative (kind 16), its number from 1 on, used with form 3, and
//!   after all operands comes the output (access 2 and 64) that receives
//!   the number of the label by which control left the block, or 0 at its
//!   end, whose value the body's `match` reads; a discarded output (`out(..) _`) a written
//!   operand without an argument, typed by its register; an `st(i)`,
//!   `mmi` or `tmmi` output a `clobber` line, as are all of them under a
//!   `clobber_abi` (rustc's SysV or Win64 list), whose general, vector
//!   and mask registers no output names are late `i64`, `v128` and `u16`
//!   operands (none with `noreturn`).
//!
//! Outside a whole graph, the typer refuses what this lowering leaves out
//! ([`crate::types::asm`]'s profile: discarded outputs outside a source
//! core, explicit vector and mask registers other than clobbers, comments
//! other than `#`); in one, an operand this lowering cannot express is
//! its error.

mod arm;

use super::aggr::Repr;
use super::func::Frame;
use super::{LResult, Lower, UNSUPPORTED};
use crate::configuration::Platform;
use crate::lowered::{
    AsmDialect, AsmOperand, AsmPiece, AsmRegs, Assembly, InlineAsm, Inst, Operand, Ty, XMM,
};
use crate::names::NONE;
use crate::syntax::{AsmDir, asm_option};
use crate::types::asm::{self as typed_asm, AsmReg, RegClass};
use crate::types::ty::{TyId, TyKind};

/// The general register families' 64-bit names ([`AsmReg::Explicit`]).
const FAMILIES: [&str; 13] = [
    "rax", "rcx", "rdx", "rsi", "rdi", "r8", "r9", "r10", "r11", "r12", "r13", "r14", "r15",
];

/// A template modifier's register view, as the reference writes it:
/// bits and the low bit (`l` 8, `h` 8 from bit 8, `x` 16, `e` 32, `r`
/// 64; a vector register's `x`, `y`, `z` 128, 256, 512), else the
/// operand's own view (0).
fn modifier_view(modifier: u8, vector: bool) -> (u16, u8) {
    match (modifier, vector) {
        (b'x', true) => (128, 0),
        (b'y', true) => (256, 0),
        (b'z', true) => (512, 0),
        (b'l', false) => (8, 0),
        (b'h', false) => (8, 8),
        (b'x', false) => (16, 0),
        (b'e', false) => (32, 0),
        (b'r', false) => (64, 0),
        _ => (0, 0),
    }
}

impl Lower<'_> {
    /// Block `record`'s call of `signature` over `args` at `node`: its
    /// template and invocation. The outputs are the fields of the result
    /// tuple's slot, returned as the call's.
    pub(super) fn asm_call(
        &mut self,
        frame: Frame,
        (signature, record): (TyId, u32),
        args: u32,
        node: u32,
    ) -> LResult<(Option<Operand>, u32)> {
        let TyKind::Function { result, .. } = self.typed.types.kind(signature) else {
            return Err(self.error(frame, node, UNSUPPORTED));
        };
        let Some(block) = self.typed.asms.get(record as usize) else {
            return Err(self.error(frame, node, UNSUPPORTED));
        };
        let (options, block_operands) = (block.options, block.operands.clone());
        let arm = self.platform == Platform::AArch64Linux;
        let out = match self.repr_at(frame, result, node)? {
            Repr::Zero => NONE,
            Repr::Obj { size, align, .. } => self.obj_slot(size, align),
            _ => return Err(self.error(frame, node, UNSUPPORTED)),
        };
        let fields: Vec<TyId> = match self.typed.types.kind(result) {
            TyKind::Tuple(list) => self.typed.types.list(list).to_vec(),
            _ => Vec::new(),
        };
        let mut a = AsmArgs {
            args,
            inputs: self.b.args[args as usize] as usize,
            input: 0,
            output: 0,
            start: self.p.args.len(),
            out,
            result,
            fields,
        };
        let mut operands = Vec::with_capacity(block_operands.len());
        // Each source operand's LowIR operand ([`NONE`] for a clobber-only
        // register's, a `clobber` line), and the clobber lines' bits.
        let mut at = Vec::with_capacity(block_operands.len());
        let mut clobbers = 0u32;
        let mut labels = 0;
        for o in &block_operands {
            if o.dir == AsmDir::Label {
                labels += 1;
                at.push(operands.len() as u32);
                operands.push(AsmOperand {
                    bytes: 16,
                    ty: Some(Ty::I32),
                    input: (self.p.args.len() - a.start) as u32,
                    output: NONE,
                    access: 1,
                    storage: false,
                    early: false,
                    regs: AsmRegs::Label,
                });
                self.p.args.push(Operand::Int(labels));
                continue;
            }
            match o.reg {
                AsmReg::Fixed {
                    class: class @ (RegClass::X87 | RegClass::Mmx | RegClass::Tmm),
                    number,
                } => {
                    clobbers |= 1u32 << (clobber_base(class) + u32::from(number));
                    at.push(NONE);
                    continue;
                }
                // No value of the program is ever in a predicate register.
                AsmReg::Fixed {
                    class: RegClass::Preg,
                    ..
                } => {
                    at.push(NONE);
                    continue;
                }
                _ => {}
            }
            at.push(operands.len() as u32);
            let operand = match o.reg {
                AsmReg::Value => self.asm_value_operand(frame, o, &mut a, node)?,
                _ => self.asm_register_operand(frame, o, &mut a, node)?,
            };
            operands.push(operand);
        }
        // The number of the exit is the last field.
        let exit = match labels {
            0 => None,
            _ => Some((a.fields.len().wrapping_sub(1), Ty::I32)),
        };
        if a.input != a.inputs || a.output + usize::from(exit.is_some()) != a.fields.len() {
            return Err(self.error(frame, node, UNSUPPORTED));
        }
        let has = |bit| options & bit != 0;
        // Control goes on behind a block with labels in any case.
        let never = has(asm_option::NORETURN) && exit.is_none() || has(asm_option::NAKED);
        if !never {
            clobbers |= match arm {
                true => {
                    arm::abi_clobbers(options, &block_operands, &mut operands);
                    0
                }
                false => abi_clobbers(options, &block_operands, &mut operands),
            };
        }
        if let Some((field, ty)) = exit {
            let address = self.asm_field(&a, field);
            operands.push(AsmOperand {
                bytes: 16,
                ty: Some(ty),
                input: NONE,
                output: (self.p.args.len() - a.start) as u32,
                access: 2,
                storage: false,
                early: false,
                regs: AsmRegs::Exit,
            });
            self.p.args.push(address);
        }
        let mut pieces = self.asm_pieces(record, &block_operands, &operands, &at);
        if arm && options & asm_option::MODULE_BLOCKS == 0 {
            self.arm_extensions(&mut pieces);
        }
        let count = (self.p.args.len() - a.start) as u32;
        let flags = has(asm_option::PRESERVES_FLAGS);
        // A module block has an effect and no machine state.
        let global = has(asm_option::GLOBAL);
        self.p.inline_asms.push(InlineAsm {
            dialect: match has(asm_option::ATT_SYNTAX) {
                true => AsmDialect::Att,
                false => AsmDialect::of(self.platform),
            },
            memory: match () {
                _ if has(asm_option::NOMEM) => "none",
                _ if has(asm_option::READONLY) => "read",
                _ => "readwrite",
            },
            properties: match () {
                _ if global => 1,
                _ => {
                    (if has(asm_option::PURE) { 2 } else { 1 })
                        | (if has(asm_option::NOSTACK) { 0 } else { 4 | 8 })
                        | (if never { 32 } else { 0 })
                }
            },
            state_read: if global || arm { 0 } else { 24 },
            state_write: match () {
                _ if global || flags => 0,
                _ if arm => 1,
                _ => 7,
            },
            args: count,
            operands,
            clobbers,
            pieces,
        });
        let asm = self.p.assemblies.len() as u32;
        self.p
            .assemblies
            .push(Assembly::Inline(self.p.inline_asms.len() as u32 - 1));
        self.emit(Inst::AsmCall {
            asm,
            args: a.start as u32,
            count,
        });
        // Only a function that enables AVX may name a wide register for more
        // than a clobber, and only there is it certain that there are any.
        let wide = |o: &typed_asm::AsmOperand| {
            matches!(
                o.reg,
                AsmReg::Class(RegClass::Ymm | RegClass::Zmm)
                    | AsmReg::Fixed {
                        class: RegClass::Ymm | RegClass::Zmm,
                        ..
                    }
            )
        };
        if !never && block_operands.iter().any(wide) && self.enables("avx") {
            self.zero_upper_halves();
        }
        Ok((None, out))
    }

    /// Zeroes the upper halves of the vector registers after a block that
    /// used a wide one, whose results are stored by then. All other vector
    /// instructions of the program are on `xmm` registers in the encoding
    /// that keeps the upper half, and a processor stalls at each of them
    /// while one of the halves is in use.
    pub(super) fn zero_upper_halves(&mut self) {
        self.p.inline_asms.push(InlineAsm {
            dialect: AsmDialect::Intel,
            memory: "none",
            properties: 1,
            state_read: 0,
            state_write: 0,
            args: 0,
            operands: Vec::new(),
            clobbers: 0,
            pieces: vec![AsmPiece::Text("vzeroupper".into())],
        });
        let asm = self.p.assemblies.len() as u32;
        self.p
            .assemblies
            .push(Assembly::Inline(self.p.inline_asms.len() as u32 - 1));
        self.emit(Inst::AsmCall {
            asm,
            args: self.p.args.len() as u32,
            count: 0,
        });
    }

    /// A `const` or `sym` operand: an `i128` immediate, or a function's
    /// or static's symbol, read by the template.
    fn asm_value_operand(
        &mut self,
        frame: Frame,
        o: &typed_asm::AsmOperand,
        a: &mut AsmArgs,
        node: u32,
    ) -> LResult<AsmOperand> {
        let value = match o.symbol {
            NONE if a.input == a.inputs => return Err(self.error(frame, node, UNSUPPORTED)),
            NONE => {
                let arg = self.b.args[a.args as usize + 1 + a.input];
                a.input += 1;
                match o.dir {
                    AsmDir::Const => self.asm_immediate(frame, arg, node)?,
                    _ => Operand::Sym(self.reify_sym(frame, arg, node)?),
                }
            }
            def => self.asm_static(frame, def, node)?,
        };
        let immediate = o.dir == AsmDir::Const;
        let operand = AsmOperand {
            bytes: 16,
            ty: Some(if immediate { Ty::I128 } else { Ty::Ptr }),
            input: (self.p.args.len() - a.start) as u32,
            output: NONE,
            access: 1,
            storage: false,
            early: false,
            regs: if immediate {
                AsmRegs::Immediate
            } else {
                AsmRegs::Symbol
            },
        };
        self.p.args.push(value);
        Ok(operand)
    }

    /// A register operand: its input value, then its output's address
    /// (none for a discarded output, a clobber written early or late).
    fn asm_register_operand(
        &mut self,
        frame: Frame,
        o: &typed_asm::AsmOperand,
        a: &mut AsmArgs,
        node: u32,
    ) -> LResult<AsmOperand> {
        let (reads, writes, early) = match o.dir {
            AsmDir::In => (true, false, false),
            AsmDir::Out => (false, true, true),
            AsmDir::LateOut => (false, true, false),
            AsmDir::InOut => (true, true, true),
            AsmDir::InLateOut => (true, true, false),
            AsmDir::Const | AsmDir::Sym | AsmDir::Label => {
                return Err(self.error(frame, node, UNSUPPORTED));
            }
        };
        let classes = match self.platform {
            Platform::X86_64Linux => operand_regs(o.reg),
            Platform::AArch64Linux => arm::operand_regs(o.reg),
            Platform::Wasm32Wasi => None,
        };
        let Some((regs, vector, clobber)) = classes else {
            return Err(self.error(frame, node, UNSUPPORTED));
        };
        let mut operand = AsmOperand {
            bytes: 16,
            ty: clobber,
            input: NONE,
            output: NONE,
            access: 0,
            storage: false,
            early,
            regs,
        };
        if reads {
            if a.input == a.inputs {
                return Err(self.error(frame, node, UNSUPPORTED));
            }
            let arg = self.b.args[a.args as usize + 1 + a.input];
            a.input += 1;
            let t = self.val(frame, arg).0;
            operand.ty = self.asm_value(frame, t, vector, node)?;
            operand.storage = operand.ty.is_none();
            if operand.storage {
                operand.bytes = self.asm_bytes(frame, t, node)?;
            }
            let value = match operand.ty {
                None => self.object_address(frame, arg, node)?,
                // A pointer in a vector register is its integer, stored
                // and loaded as the reference does.
                Some(Ty::I64) if vector && self.is_pointer(frame, t, node)? => {
                    let pointer = self.operand(frame, arg, node)?;
                    let slot = self.obj_slot(8, 8);
                    self.emit(Inst::Store {
                        ty: Ty::Ptr,
                        value: pointer,
                        slot,
                    });
                    let dst = self.temp();
                    self.emit(Inst::Load {
                        dst,
                        ty: Ty::I64,
                        slot,
                    });
                    Operand::Temp(dst)
                }
                // A float in a general register is its bits, stored and
                // loaded as the reference does (`pw/w7`).
                Some(ty @ (Ty::F32 | Ty::F64)) if !vector => {
                    let float = self.operand(frame, arg, node)?;
                    let bytes = u64::from(ty.bits(self.platform) / 8);
                    let slot = self.obj_slot(bytes, bytes as u32);
                    self.emit(Inst::Store {
                        ty,
                        value: float,
                        slot,
                    });
                    let dst = self.temp();
                    operand.ty = Some(float_bits(ty));
                    self.emit(Inst::Load {
                        dst,
                        ty: float_bits(ty),
                        slot,
                    });
                    Operand::Temp(dst)
                }
                // A byte in a mask register is its `u16` (the
                // reference's zero extension, `asm/r/t5`).
                Some(ty @ (Ty::U8 | Ty::I8)) if matches!(regs, AsmRegs::Kreg) => {
                    let byte = self.operand(frame, arg, node)?;
                    operand.ty = Some(Ty::U16);
                    self.resize(ty, false, Ty::U16, byte)
                }
                Some(_) => self.operand(frame, arg, node)?,
            };
            operand.input = (self.p.args.len() - a.start) as u32;
            operand.access |= 1;
            self.p.args.push(value);
        }
        if writes {
            operand.access |= 2;
        }
        if writes && !o.discarded {
            let Some(&field) = a.fields.get(a.output) else {
                return Err(self.error(frame, node, UNSUPPORTED));
            };
            // A split pair's register holds its input's type, written to
            // the output of the same assembly type
            // (`asm-native/tied-control.rs`: `inout(reg) p => word`).
            let written = self.asm_value(frame, field, vector, node)?;
            // A mask register's byte output would write past its field.
            if matches!(regs, AsmRegs::Kreg) && matches!(written, Some(Ty::U8 | Ty::I8)) {
                return Err(self.error(frame, node, UNSUPPORTED));
            }
            if !reads {
                operand.ty = match written {
                    Some(ty @ (Ty::F32 | Ty::F64)) if !vector => Some(float_bits(ty)),
                    written => written,
                };
                if operand.ty.is_none() {
                    operand.bytes = self.asm_bytes(frame, field, node)?;
                }
            }
            let address = self.asm_field(a, a.output);
            a.output += 1;
            operand.output = (self.p.args.len() - a.start) as u32;
            self.p.args.push(address);
        }
        Ok(operand)
    }

    /// The address of field `field` of the block's result.
    fn asm_field(&mut self, a: &AsmArgs, field: usize) -> Operand {
        let offset = self.typed.layouts.offset(a.result, field as u32);
        let address = self.slot_addr(a.out);
        if offset == 0 {
            return address;
        }
        let dst = self.temp();
        let offset = self.p.int(u128::from(offset));
        self.emit(Inst::Index {
            dst,
            base: address,
            offset,
        });
        Operand::Temp(dst)
    }

    /// Block `record`'s template pieces over `operands`, source operand
    /// `k` being LowIR operand `at[k]`: a modifier's view, else a `reg` or
    /// `reg_abcd` operand narrower than 64 bits the 64-bit one.
    fn asm_pieces(
        &self,
        record: u32,
        block_operands: &[typed_asm::AsmOperand],
        operands: &[AsmOperand],
        at: &[u32],
    ) -> Vec<AsmPiece> {
        self.typed.asms[record as usize]
            .pieces
            .iter()
            .filter_map(|piece| match piece {
                &typed_asm::AsmPiece::Use { operand, modifier }
                    if self.platform == Platform::AArch64Linux =>
                {
                    let reg = block_operands.get(operand as usize).map(|o| o.reg);
                    Some(AsmPiece::Use {
                        operand: at.get(operand as usize).copied().unwrap_or(operand),
                        bits: arm::view(reg, modifier),
                        shift: 0,
                    })
                }
                typed_asm::AsmPiece::Text(text) if text.is_empty() => None,
                typed_asm::AsmPiece::Text(text) => Some(AsmPiece::Text(text.as_str().into())),
                &typed_asm::AsmPiece::Use { operand, modifier } => {
                    let reg = block_operands.get(operand as usize).map(|o| o.reg);
                    let operand = at.get(operand as usize).copied().unwrap_or(operand);
                    let vector = matches!(
                        reg,
                        Some(AsmReg::Class(RegClass::Xmm | RegClass::Ymm | RegClass::Zmm))
                    );
                    let general =
                        matches!(reg, Some(AsmReg::Class(RegClass::Reg | RegClass::RegAbcd)));
                    let narrow = operands
                        .get(operand as usize)
                        .is_some_and(|o| o.ty.is_some_and(|t| !matches!(t, Ty::I64 | Ty::Ptr)));
                    let (bits, shift) = match modifier_view(modifier, vector) {
                        (0, _) if general && narrow => (64, 0),
                        // A `ymm_reg` or `zmm_reg` operand's own view is
                        // its class's width (`asm/r/r12`, `t7`).
                        (0, _) if reg == Some(AsmReg::Class(RegClass::Ymm)) => (256, 0),
                        (0, _) if reg == Some(AsmReg::Class(RegClass::Zmm)) => (512, 0),
                        view => view,
                    };
                    Some(AsmPiece::Use {
                        operand,
                        bits,
                        shift,
                    })
                }
            })
            .collect()
    }

    /// A `const` operand's value `arg` as the reference passes it: an
    /// `i128` immediate, a signed integer's bits sign-extended, an unsigned
    /// one's zero-extended.
    fn asm_immediate(&mut self, frame: Frame, arg: u32, node: u32) -> LResult<Operand> {
        let t = self.val(frame, arg).0;
        let Some(int) = crate::types::ty::as_int(t) else {
            return Err(self.error(frame, node, UNSUPPORTED));
        };
        let bits = match self.operand(frame, arg, node)? {
            Operand::Int(small) => u128::from(small),
            Operand::Lit(at) => self.p.lits[at as usize].bits.get(),
            _ => return Err(self.error(frame, node, UNSUPPORTED)),
        };
        let width = int.bits(self.platform);
        let value = match width {
            128 => bits,
            _ if int.is_signed() => (((bits << (128 - width)) as i128) >> (128 - width)) as u128,
            _ => bits & ((1u128 << width) - 1),
        };
        Ok(self.p.int(value))
    }

    /// A `sym` operand's static `def`: its global, named as a place's
    /// (a foreign static takes its linker name here).
    fn asm_static(&mut self, frame: Frame, def: u32, node: u32) -> LResult<Operand> {
        if self.static_ty(def) == NONE {
            return Err(self.error(frame, node, UNSUPPORTED));
        }
        if self.k.foreign.contains_key(&def) {
            self.link_foreign_static(def)
                .map_err(|message| self.error(frame, node, message))?;
        }
        Ok(Operand::Data(self.def_global(def)?))
    }

    /// Whether operand type `t` lowers to a pointer.
    fn is_pointer(&self, frame: Frame, t: TyId, node: u32) -> LResult<bool> {
        Ok(matches!(
            self.repr_at(frame, t, node)?,
            Repr::Scalar(Ty::Ptr)
        ))
    }

    /// An operand's LowIR value type: a scalar's, or `None` for a 128-bit
    /// vector in an `xmm_reg` (`v128`). A vector register holds a 32- or
    /// 64-bit scalar too, a pointer as `i64` (the reference's `movq`
    /// operands). The bytes of vector type `t` held by storage (16, 32 or
    /// 64).
    fn asm_bytes(&self, frame: Frame, t: TyId, node: u32) -> LResult<u8> {
        let arm = self.platform == Platform::AArch64Linux;
        match self.repr_at(frame, t, node)? {
            Repr::Obj { size, .. } if arm && matches!(size, 2 | 8) => Ok(size as u8),
            Repr::Obj { size, .. } if matches!(size, 16 | 32 | 64) => Ok(size as u8),
            _ => Err(self.error(frame, node, UNSUPPORTED)),
        }
    }

    fn asm_value(&self, frame: Frame, t: TyId, vector: bool, node: u32) -> LResult<Option<Ty>> {
        let arm = self.platform == Platform::AArch64Linux;
        match (self.repr_at(frame, t, node)?, vector) {
            (Repr::Scalar(ty), false) => Ok(Some(ty)),
            (Repr::Scalar(Ty::Ptr), true) => Ok(Some(Ty::I64)),
            (Repr::Scalar(ty), true) if arm => Ok(Some(ty)),
            (Repr::Obj { size: 8, .. }, true) | (Repr::Obj { size: 2, .. }, _) if arm => Ok(None),
            (Repr::Scalar(ty @ (Ty::I32 | Ty::U32 | Ty::I64 | Ty::F32 | Ty::F64)), true) => {
                Ok(Some(ty))
            }
            (
                Repr::Obj {
                    size: 16 | 32 | 64, ..
                },
                true,
            ) => Ok(None),
            _ => Err(self.error(frame, node, UNSUPPORTED)),
        }
    }
}

/// The integer type of a float's bits in a general register (`f32`'s
/// `u32`, `f64`'s `i64`, as the reference writes them).
fn float_bits(ty: Ty) -> Ty {
    match ty {
        Ty::F32 => Ty::U32,
        _ => Ty::I64,
    }
}

/// A block's call arguments as its operands take them: the body's
/// argument list `args` of `inputs` values (`input` taken), the result's
/// `fields` (`output` taken) in slot `out` of type `result`, and the
/// LowIR arguments from `start`.
struct AsmArgs {
    args: u32,
    inputs: usize,
    input: usize,
    output: usize,
    start: usize,
    out: u32,
    result: TyId,
    fields: Vec<TyId>,
}

/// The mask registers' names.
const KREG: [&str; 8] = ["k0", "k1", "k2", "k3", "k4", "k5", "k6", "k7"];

/// A clobber-only class's first bit among an assembly's `clobber` lines
/// ([`InlineAsm::clobbers`]: `st(0)`..`st(7)`, `mm0`..`mm7`,
/// `tmm0`..`tmm7`).
fn clobber_base(class: RegClass) -> u32 {
    match class {
        RegClass::X87 => 0,
        RegClass::Mmx => 8,
        _ => 16,
    }
}

/// Register `reg`'s LowIR groups, whether it is a vector register, and a
/// discarded output's type there (the reference's: a general register
/// at its name's width, `i64` for a class, `u8` for `reg_byte`; `v128`
/// for a vector register; `u16` for a mask register).
fn operand_regs(reg: AsmReg) -> Option<(AsmRegs, bool, Option<Ty>)> {
    Some(match reg {
        AsmReg::Class(RegClass::Reg) => (AsmRegs::General, false, Some(Ty::I64)),
        AsmReg::Class(RegClass::RegByte) => (AsmRegs::General, false, Some(Ty::U8)),
        AsmReg::Class(RegClass::RegAbcd) => (AsmRegs::Abcd, false, Some(Ty::I64)),
        AsmReg::Class(RegClass::Xmm | RegClass::Ymm) => (AsmRegs::Xmm, true, None),
        AsmReg::Class(RegClass::Zmm) => (AsmRegs::Zmm, true, None),
        AsmReg::Class(RegClass::Kreg) => (AsmRegs::Kreg, false, Some(Ty::U16)),
        AsmReg::Explicit { family, bits } => {
            let ty = match bits {
                8 => Ty::U8,
                16 => Ty::U16,
                32 => Ty::U32,
                _ => Ty::I64,
            };
            (
                AsmRegs::Fixed(FAMILIES.get(family as usize)?),
                false,
                Some(ty),
            )
        }
        // (A `ymm` or `zmm` register is its `xmm` one's, which the
        // operand's storage widens.)
        AsmReg::Fixed {
            class: RegClass::Xmm | RegClass::Ymm | RegClass::Zmm,
            number,
        } => (AsmRegs::Fixed(XMM.get(number as usize)?), true, None),
        AsmReg::Fixed {
            class: RegClass::Kreg,
            number,
        } => (
            AsmRegs::Fixed(KREG.get(number as usize)?),
            false,
            Some(Ty::U16),
        ),
        _ => return None,
    })
}

/// `clobber_abi`'s clobbers (rustc's `clobbered_regs`, x86-64), after
/// the block's operands: each register no output of `block` overlaps, a
/// late discarded output (`i64` general registers, `v128` vector
/// registers `xmm0`..`xmm31`, `u16` mask registers), and every `clobber`
/// line's bit. SysV clobbers `rsi` and `rdi`, Win64 not.
fn abi_clobbers(
    options: u16,
    block: &[typed_asm::AsmOperand],
    operands: &mut Vec<AsmOperand>,
) -> u32 {
    if options & asm_option::CLOBBERS == 0 {
        return 0;
    }
    // The units outputs use: general families, `0x100 + n` vector and
    // `0x200 + n` mask registers.
    let used: Vec<u16> = block
        .iter()
        .filter(|o| {
            matches!(
                o.dir,
                AsmDir::Out | AsmDir::LateOut | AsmDir::InOut | AsmDir::InLateOut
            )
        })
        .filter_map(|o| match o.reg {
            AsmReg::Explicit { family, .. } => Some(u16::from(family)),
            AsmReg::Fixed {
                class: RegClass::Xmm | RegClass::Ymm | RegClass::Zmm,
                number,
            } => Some(0x100 + u16::from(number)),
            AsmReg::Fixed {
                class: RegClass::Kreg,
                number,
            } => Some(0x200 + u16::from(number)),
            _ => None,
        })
        .collect();
    let sysv = options & asm_option::CLOBBER_SYSV != 0;
    let general = (0..9u16).filter(|&f| sysv || !matches!(f, 3 | 4));
    let units = general.chain(0x100..0x120).chain(0x200..0x208);
    for unit in units.filter(|u| !used.contains(u)) {
        let (regs, ty) = match unit {
            0x200.. => (
                AsmRegs::Fixed(KREG[usize::from(unit - 0x200)]),
                Some(Ty::U16),
            ),
            0x100.. => (AsmRegs::Fixed(XMM[usize::from(unit - 0x100)]), None),
            _ => (AsmRegs::Fixed(FAMILIES[usize::from(unit)]), Some(Ty::I64)),
        };
        operands.push(AsmOperand {
            bytes: 16,
            ty,
            input: NONE,
            output: NONE,
            access: 2,
            storage: false,
            early: false,
            regs,
        });
    }
    (1u32 << 24) - 1
}
