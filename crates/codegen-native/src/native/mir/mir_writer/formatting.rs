use crate::backend_cpp::SelectedMir;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::long_double::{self, LongDouble};
use crate::compat::stdio;
use crate::file_handle_h::FileHandle;
use crate::ir_symbol_model_h::{GSM_DEFAULT, spelling_GlobalStorageMode};
use crate::lowir_instruction_h::{Constant, Literal, SymbolId, kNoId};
use crate::lowir_literals_h::{append_float_literal, float_value};
use crate::lowir_program_h::Program;
use crate::lowir_types_h::*;
use crate::mir_h::sigil;
use crate::mir_h::*;
use crate::mir_writer_h::MirWriter;
use crate::target_h::{Target, target_name};
use std::cmp::Ordering;
use std::ffi::CStr;

fn append_int(out: &mut ByteString, value: i64) -> Result<(), StringError> {
    let mut buffer = [0u8; 32];
    stdio::signed_decimal(&mut buffer, value);
    out.append(CStr::from_bytes_until_nul(&buffer).unwrap().to_bytes())
}

fn extension_name(kind: TypeKind) -> &'static CStr {
    match kind {
        TypeKind::I8 | TypeKind::U8 => c"i8",
        TypeKind::I16 | TypeKind::U16 => c"i16",
        TypeKind::I1 => c"i1",
        _ => c"i32",
    }
}

fn typed(op: Op) -> bool {
    matches!(
        op,
        Op::Load
            | Op::Store
            | Op::Cmp
            | Op::Test
            | Op::Bt
            | Op::FMov
            | Op::FAdd
            | Op::FSub
            | Op::FMul
            | Op::FDiv
            | Op::FNeg
            | Op::FAbs
            | Op::FCmp
            | Op::FRet
            | Op::FStp
            | Op::LockXadd
            | Op::LockAdd
            | Op::Xchg
            | Op::LockCmpxchg
            | Op::LockCmpxchg16b
            | Op::VaArg
    )
}

// The caller must supply an initialized Inst.op, as the MIR producer does.
fn word_divide(inst: &Inst) -> bool {
    let op = inst.opcode();
    (op == Op::Cqo || op == Op::Idiv || op == Op::Div) && inst.r#type == TypeKind::I32
}

pub fn append_mir_float(
    out: &mut ByteString,
    kind: TypeKind,
    low: u64,
    high: u64,
) -> Result<(), StringError> {
    let bits = Literal { low, high };
    if LongDouble::PRECISION == 53 && kind == TypeKind::F80 {
        return append_float_literal(out, kind, &bits, false, false);
    }
    let value = crate::compat::cpp_try!(float_value(kind, &bits));
    if value.compare(value).is_none() {
        if value.is_sign_negative() {
            crate::compat::cpp_try!(out.push_back(b'-'));
        }
        crate::compat::cpp_try!(
            out.append(spelling_NamedLiteral(NamedLiteral::QuietNaN).to_bytes())
        );
        return Ok(());
    }
    if value.is_infinite() {
        if value.compare(LongDouble::ZERO) == Some(Ordering::Less) {
            crate::compat::cpp_try!(out.push_back(b'-'));
        }
        crate::compat::cpp_try!(
            out.append(spelling_NamedLiteral(NamedLiteral::Infinity).to_bytes())
        );
        return Ok(());
    }
    let mut buffer = [0u8; 64];
    let max_digits = if kind == TypeKind::F32 {
        9
    } else if kind == TypeKind::F64 {
        17
    } else {
        21
    };
    for digits in 1..=max_digits {
        long_double::format_extended_precision(&mut buffer, value, digits);
        let text = CStr::from_bytes_until_nul(&buffer).unwrap();
        let same = if kind == TypeKind::F32 {
            long_double::scan_float_value(text).0 == value.to_float()
        } else if kind == TypeKind::F64 {
            long_double::scan_double_value(text).0 == value.to_double()
        } else {
            long_double::scan_long_double(text).0.compare(value) == Some(Ordering::Equal)
        };
        if same {
            break;
        }
    }
    let text = CStr::from_bytes_until_nul(&buffer).unwrap().to_bytes();
    crate::compat::cpp_try!(out.append(text));
    if !text.iter().any(|&c| c == b'.' || c == b'e') {
        crate::compat::cpp_try!(out.append(b".0"));
    }
    out.append(float_suffix(kind).to_bytes())
}

impl<'a> MirWriter<'a> {
    /// The backend never sends data to a disabled writer. The borrowed
    /// handle stays open through destructor flushing and is not closed here.
    pub fn new(program: &'a Program, file: &'a mut FileHandle) -> Self {
        Self {
            program_: program,
            file_: file,
            text_: ByteString::new(),
            ok_: true,
        }
    }
}
impl Drop for MirWriter<'_> {
    fn drop(&mut self) {
        self.finish();
    }
}
impl MirWriter<'_> {
    pub fn finish(&mut self) -> bool {
        if !self.text_.is_empty() {
            // Always attempt this write even after a previous error.
            if self.file_.write(self.text_.as_bytes()) != self.text_.len() {
                self.ok_ = false;
            }
            self.text_.erase_suffix(0);
        }
        self.ok_
    }
    fn flush_if_large(&mut self) {
        if self.text_.len() >= (1u32 << 20) as usize {
            self.finish();
        }
    }
    fn r#type(&mut self, t: Type) -> Result<(), StringError> {
        if t.is_object() {
            let mut buffer = [0u8; 48];
            stdio::object_type_text(&mut buffer, t.bytes(), 1u32 << t.align_log2());
            crate::compat::cpp_try!(
                self.text_
                    .append(CStr::from_bytes_until_nul(&buffer).unwrap().to_bytes())
            );
            return Ok(());
        }
        self.text_.append(spelling_TypeKind(t.kind()).to_bytes())
    }
    fn reg(&mut self, r: Reg) -> Result<(), StringError> {
        let name = register_spelling(if r == kFrame { RBP } else { r });
        self.text_.append(name.unwrap_or(c"?").to_bytes())
    }
    fn symbol(&mut self, sym: u32) -> Result<(), StringError> {
        crate::compat::cpp_try!(self.text_.push_back(b'@'));
        self.text_.append(
            self.program_
                .spelling_cstr(self.program_.symbols[sym as usize].name)
                .to_bytes(),
        )
    }
    fn block_name(&mut self, function: &Function, block: &Block) -> Result<(), StringError> {
        crate::compat::cpp_try!(self.text_.push_back(b'^'));
        if block.name != 0 {
            crate::compat::cpp_try!(
                self.text_
                    .append(self.program_.spelling_cstr(block.name).to_bytes())
            );
        } else if block.edge_from == kNoId {
            crate::compat::cpp_try!(self.text_.append(b"switch."));
            // Both pointers are into the same live vector. Integer subtraction
            // observes the source element index without manufacturing a borrow.
            crate::compat::cpp_try!(append_int(
                &mut self.text_,
                ((std::ptr::from_ref(block).addr() - function.blocks.as_ptr().addr())
                    / std::mem::size_of::<Block>()) as i64,
            ));
        } else {
            crate::compat::cpp_try!(
                self.text_
                    .append(self.program_.spelling_cstr(block.edge_from).to_bytes())
            );
            crate::compat::cpp_try!(self.text_.push_back(b'~'));
            crate::compat::cpp_try!(
                self.text_
                    .append(self.program_.spelling_cstr(block.edge_to).to_bytes())
            );
        }
        Ok(())
    }
    fn label(&mut self, function: &Function, block: u32) -> Result<(), StringError> {
        if (block as usize) < function.blocks.len() {
            crate::compat::cpp_try!(self.block_name(function, &function.blocks[block as usize]));
        } else {
            crate::compat::cpp_try!(self.text_.append(b"^?"));
        }
        Ok(())
    }
    fn operand(&mut self, function: Option<&Function>, op: &Operand) -> Result<(), StringError> {
        match op.kind {
            OperandKind::None => {}
            OperandKind::Reg => crate::compat::cpp_try!(self.reg(op.reg)),
            OperandKind::Imm => {
                if op.imm_high != if op.imm < 0 { -1 } else { 0 } {
                    let mut buffer = [0u8; 48];
                    stdio::wide_hexadecimal(&mut buffer, op.imm_high as u64, op.imm as u64);
                    crate::compat::cpp_try!(
                        self.text_
                            .append(CStr::from_bytes_until_nul(&buffer).unwrap().to_bytes())
                    );
                } else {
                    crate::compat::cpp_try!(append_int(&mut self.text_, op.imm));
                }
            }
            OperandKind::FImm => crate::compat::cpp_try!(append_mir_float(
                &mut self.text_,
                op.r#type,
                op.imm as u64,
                op.imm_high as u64,
            )),
            OperandKind::Symbol => {
                crate::compat::cpp_try!(self.symbol(op.symbol));
                if op.access != SymbolAccess::Direct {
                    crate::compat::cpp_try!(self.text_.push_back(b'@'));
                    crate::compat::cpp_try!(
                        self.text_
                            .append(spelling_SymbolAccess(op.access).to_bytes())
                    );
                }
                if op.disp != 0 {
                    crate::compat::cpp_try!(self.text_.push_back(if op.disp > 0 {
                        b'+'
                    } else {
                        b'-'
                    }));
                    crate::compat::cpp_try!(append_int(
                        &mut self.text_,
                        if op.disp > 0 {
                            op.disp as i64
                        } else {
                            -(op.disp as i64)
                        },
                    ));
                }
            }
            OperandKind::Label => {
                if let Some(function) = function {
                    crate::compat::cpp_try!(self.label(function, op.symbol));
                }
            }
            OperandKind::Mem => {
                if op.symbol != kNoId && op.index == kNoReg {
                    crate::compat::cpp_try!(self.symbol(op.symbol));
                    if op.disp != 0 {
                        crate::compat::cpp_try!(self.text_.push_back(if op.disp > 0 {
                            b'+'
                        } else {
                            b'-'
                        }));
                        crate::compat::cpp_try!(append_int(
                            &mut self.text_,
                            if op.disp > 0 {
                                op.disp as i64
                            } else {
                                -(op.disp as i64)
                            },
                        ));
                    }
                    return Ok(());
                }
                crate::compat::cpp_try!(self.text_.push_back(b'['));
                if op.symbol != kNoId {
                    crate::compat::cpp_try!(self.symbol(op.symbol));
                } else if op.reg != kNoReg {
                    crate::compat::cpp_try!(self.reg(op.reg));
                }
                if op.index != kNoReg {
                    if op.reg != kNoReg || op.symbol != kNoId {
                        crate::compat::cpp_try!(self.text_.push_back(b'+'));
                    }
                    crate::compat::cpp_try!(self.reg(op.index));
                    if op.scale != 1 {
                        crate::compat::cpp_try!(self.text_.push_back(b'*'));
                        crate::compat::cpp_try!(append_int(&mut self.text_, op.scale as i64,));
                    }
                }
                if op.reg == kNoReg && op.index == kNoReg {
                    crate::compat::cpp_try!(append_int(&mut self.text_, op.disp as i64));
                } else if op.disp != 0 {
                    crate::compat::cpp_try!(self.text_.push_back(if op.disp > 0 {
                        b'+'
                    } else {
                        b'-'
                    }));
                    crate::compat::cpp_try!(append_int(
                        &mut self.text_,
                        if op.disp > 0 {
                            op.disp as i64
                        } else {
                            -(op.disp as i64)
                        },
                    ));
                }
                crate::compat::cpp_try!(self.text_.push_back(b']'));
            }
            _ => {}
        }
        Ok(())
    }
    fn call_facts(&mut self, inst: &Inst) -> Result<(), StringError> {
        crate::compat::cpp_try!(self.text_.append(b" [args=("));
        let mut first = true;
        for r in 0..32 {
            if inst.aux & (1u32 << r) == 0 {
                continue;
            }
            if !first {
                crate::compat::cpp_try!(self.text_.push_back(b','));
            }
            first = false;
            crate::compat::cpp_try!(self.reg(r as Reg));
        }
        crate::compat::cpp_try!(self.text_.push_back(b')'));
        if inst.aux2 != 0 {
            crate::compat::cpp_try!(self.text_.append(b", stack="));
            crate::compat::cpp_try!(append_int(
                &mut self.text_,
                (inst.aux2.wrapping_add(15) & !15u32) as i64,
            ));
        }
        for fact in [MF_VARIADIC, MF_UNWIND_NO, MF_NORETURN, MF_STRLEN_PREFIX] {
            if inst.flags & fact.0 != 0 {
                crate::compat::cpp_try!(self.text_.append(b", "));
                crate::compat::cpp_try!(
                    self.text_
                        .append(call_fact_spelling(fact).unwrap().to_bytes())
                );
            }
        }
        self.text_.push_back(b']')
    }
    // SAFETY contract is supplied by function(): every reached Inst.op is
    // initialized by the MIR producer; function and its arrays remain shared.
    fn instruction(&mut self, function: &Function, inst: &Inst) -> Result<(), StringError> {
        let op = inst.opcode();
        if op == Op::Nop {
            return Ok(());
        }
        crate::compat::cpp_try!(self.text_.append(b"    "));
        match op {
            Op::Setcc | Op::Jcc | Op::Cmov => {
                crate::compat::cpp_try!(self.text_.append(spelling_Op(op).to_bytes()));
                crate::compat::cpp_try!(
                    self.text_
                        .append(spelling_Cond(Cond(inst.sub & 15)).to_bytes())
                );
            }
            Op::Sext | Op::Zext => {
                crate::compat::cpp_try!(self.text_.append(spelling_Op(op).to_bytes()));
                crate::compat::cpp_try!(self.text_.push_back(b'.'));
                crate::compat::cpp_try!(self.text_.append(extension_name(inst.r#type).to_bytes()));
            }
            Op::FSetcc => {
                if inst.flags & MF_SIGNALING_COMPARE.0 != 0 {
                    crate::compat::cpp_try!(
                        self.text_
                            .append(spelling_Opcode(Opcode::FenvCompareSignal).to_bytes())
                    );
                    crate::compat::cpp_try!(self.text_.push_back(b'.'));
                } else {
                    crate::compat::cpp_try!(self.text_.append(spelling_Op(op).to_bytes()));
                }
                crate::compat::cpp_try!(
                    self.text_.append(
                        spelling_ComparePredicate(ComparePredicate(inst.sub % 10)).to_bytes(),
                    )
                );
                crate::compat::cpp_try!(self.text_.push_back(b'.'));
                crate::compat::cpp_try!(
                    self.text_.append(spelling_TypeKind(inst.r#type).to_bytes())
                );
            }
            Op::Vector => {
                crate::compat::cpp_try!(self.text_.append(spelling_Op(op).to_bytes()));
                crate::compat::cpp_try!(self.text_.push_back(b'.'));
                crate::compat::cpp_try!(
                    self.text_
                        .append(spelling_VectorOp(VectorOp(inst.sub)).to_bytes())
                );
            }
            Op::Convert => {
                crate::compat::cpp_try!(
                    self.text_
                        .append(spelling_ConvKind(ConvKind(inst.sub % 6)).to_bytes())
                );
                crate::compat::cpp_try!(self.text_.push_back(b'.'));
                crate::compat::cpp_try!(
                    self.text_.append(spelling_TypeKind(inst.r#type).to_bytes())
                );
                crate::compat::cpp_try!(self.text_.push_back(b'.'));
                crate::compat::cpp_try!(
                    self.text_.append(spelling_TypeKind(inst.type2).to_bytes())
                );
            }
            Op::Wide => {
                crate::compat::cpp_try!(
                    self.text_.append(
                        if inst.flags & MF_VOLATILE.0 != 0 {
                            spelling_Opcode(if inst.aux == 0 {
                                Opcode::AtomicLoad
                            } else {
                                Opcode(inst.aux as u8)
                            })
                        } else {
                            spelling_WideOp(WideOp(inst.sub % kWideOpCount as u8))
                        }
                        .to_bytes(),
                    )
                );
                crate::compat::cpp_try!(self.text_.append(b".i128"));
            }
            Op::WideSetcc => {
                crate::compat::cpp_try!(self.text_.append(spelling_Op(op).to_bytes()));
                crate::compat::cpp_try!(self.text_.push_back(b'.'));
                crate::compat::cpp_try!(
                    self.text_.append(
                        spelling_ComparePredicate(ComparePredicate(inst.sub % 10)).to_bytes(),
                    )
                );
                crate::compat::cpp_try!(self.text_.append(b".i128"));
            }
            Op::WideCmpBranch => {
                crate::compat::cpp_try!(self.text_.append(spelling_Op(op).to_bytes()));
                crate::compat::cpp_try!(self.text_.push_back(b'.'));
                crate::compat::cpp_try!(
                    self.text_.append(
                        spelling_ComparePredicate(ComparePredicate(inst.sub % 10)).to_bytes(),
                    )
                );
                crate::compat::cpp_try!(self.text_.append(b".i128"));
            }
            _ => {
                crate::compat::cpp_try!(self.text_.append(spelling_Op(op).to_bytes()));
                if typed(op)
                    || word_divide(inst)
                    || ((op == Op::Add
                        || op == Op::Sub
                        || op == Op::And
                        || op == Op::Or
                        || op == Op::Xor
                        || op == Op::Adc
                        || op == Op::Sbb
                        || op == Op::Imul
                        || op == Op::Shl
                        || op == Op::Shr
                        || op == Op::Sar
                        || op == Op::Rol
                        || op == Op::Ror
                        || op == Op::Lea)
                        && inst.r#type != TypeKind::I64
                        && inst.r#type != TypeKind::Ptr
                        && inst.r#type != TypeKind::Void)
                    || ((op == Op::Bswap || op == Op::Bsf || op == Op::Bsr || op == Op::Popcnt)
                        && inst.r#type != TypeKind::I64)
                {
                    crate::compat::cpp_try!(self.text_.push_back(b'.'));
                    crate::compat::cpp_try!(
                        self.text_.append(spelling_TypeKind(inst.r#type).to_bytes())
                    );
                }
            }
        }
        if op == Op::CopyBytes || op == Op::ZeroBytes {
            if inst.flags & MF_COPY_DYNAMIC.0 != 0 {
                crate::compat::cpp_try!(self.text_.append(b"_dynamic"));
            } else {
                crate::compat::cpp_try!(self.text_.push_back(b' '));
                crate::compat::cpp_try!(append_int(&mut self.text_, inst.aux as i64));
                crate::compat::cpp_try!(self.text_.push_back(b'x'));
                crate::compat::cpp_try!(append_int(&mut self.text_, inst.aux2 as i64));
            }
            for k in 0..inst.nops {
                crate::compat::cpp_try!(self.text_.append(b", "));
                crate::compat::cpp_try!(self.operand(Some(function), &inst.ops[k as usize]));
            }
        } else if op == Op::LockCmpxchg16b {
            crate::compat::cpp_try!(self.text_.push_back(b' '));
            crate::compat::cpp_try!(self.reg(inst.aux as Reg));
            for k in 0..inst.nops {
                crate::compat::cpp_try!(self.text_.append(b", "));
                crate::compat::cpp_try!(self.operand(Some(function), &inst.ops[k as usize]));
            }
        } else {
            for k in 0..inst.nops {
                crate::compat::cpp_try!(self.text_.append(if k == 0 {
                    if op == Op::Call && inst.ops[0].kind != OperandKind::Symbol {
                        b" *"
                    } else {
                        b" "
                    }
                } else {
                    b", "
                }));
                crate::compat::cpp_try!(self.operand(Some(function), &inst.ops[k as usize]));
            }
        }
        if op == Op::Vector {
            let shape = shape_of(VectorOp(inst.sub));
            if shape == VectorShape::BinaryImmediate || shape == VectorShape::UnaryImmediate {
                crate::compat::cpp_try!(self.text_.append(b", "));
                crate::compat::cpp_try!(append_int(&mut self.text_, inst.aux as i64));
            } else if shape == VectorShape::Fused && inst.aux == kFusedAccumulates {
                crate::compat::cpp_try!(self.text_.append(b", accumulates"));
            }
        } else if op == Op::Call {
            crate::compat::cpp_try!(self.call_facts(inst));
        } else if op == Op::EhPush || op == Op::EhCatch || op == Op::EhSelect || op == Op::CatchAll
        {
            crate::compat::cpp_try!(self.text_.append(if inst.nops == 0 { b" " } else { b", " }));
            crate::compat::cpp_try!(append_int(&mut self.text_, inst.aux as i64));
        } else if op == Op::WideCmpBranch {
            crate::compat::cpp_try!(self.text_.append(b", "));
            crate::compat::cpp_try!(self.label(function, inst.aux));
        } else if op == Op::JumpTable {
            crate::compat::cpp_try!(self.text_.append(b", ["));
            for k in 0..inst.aux2 {
                if k != 0 {
                    crate::compat::cpp_try!(self.text_.append(b", "));
                }
                crate::compat::cpp_try!(self.label(
                    function,
                    function.jump_targets[inst.aux.wrapping_add(k) as usize],
                ));
            }
            crate::compat::cpp_try!(self.text_.push_back(b']'));
        }
        if inst.location != 0 && (inst.location as usize) <= function.locations.len() {
            let loc = &function.locations[(inst.location - 1) as usize];
            crate::compat::cpp_try!(self.text_.append(b" !dbg("));
            crate::compat::cpp_try!(
                self.text_
                    .append(self.program_.spelling_cstr(loc.file).to_bytes())
            );
            crate::compat::cpp_try!(self.text_.append(b", "));
            crate::compat::cpp_try!(append_int(&mut self.text_, loc.line as i64));
            crate::compat::cpp_try!(self.text_.append(b", "));
            crate::compat::cpp_try!(append_int(&mut self.text_, loc.column as i64));
            crate::compat::cpp_try!(self.text_.push_back(b')'));
        }
        self.text_.push_back(b'\n')
    }
    pub fn header(&mut self, startup: &Startup, target: Target) -> Result<(), StringError> {
        crate::compat::cpp_try!(self.text_.append(b"machine_ir x86_64 "));
        crate::compat::cpp_try!(self.text_.append(target_name(target).to_bytes()));
        crate::compat::cpp_try!(self.text_.push_back(b'\n'));
        if startup.entry == kNoId {
            return Ok(());
        }
        crate::compat::cpp_try!(self.text_.append(b"\nstartup\n"));
        for &function in &startup.constructors {
            crate::compat::cpp_try!(self.text_.append(b"    call "));
            crate::compat::cpp_try!(self.symbol(function));
            crate::compat::cpp_try!(self.text_.append(b" [args=()]\n"));
        }
        if startup.init != kNoId {
            crate::compat::cpp_try!(self.text_.append(b"    call "));
            crate::compat::cpp_try!(self.symbol(startup.init));
            crate::compat::cpp_try!(self.text_.append(b" [args=()]\n"));
        }
        crate::compat::cpp_try!(self.text_.append(b"    call "));
        crate::compat::cpp_try!(self.symbol(startup.entry));
        crate::compat::cpp_try!(self.text_.append(if startup.entry_params >= 2 {
            b" [args=(rsi,rdi)]\n"
        } else if startup.entry_params == 1 {
            b" [args=(rdi)]\n"
        } else {
            b" [args=()]\n"
        }));
        if startup.fini != kNoId || startup.atexit != kNoId || !startup.destructors.is_empty() {
            crate::compat::cpp_try!(self.text_.append(b"    mov r12, rax\n"));
            if startup.atexit != kNoId {
                crate::compat::cpp_try!(self.text_.append(b"    atexit_drain\n"));
            }
            if startup.fini != kNoId {
                crate::compat::cpp_try!(self.text_.append(b"    call "));
                crate::compat::cpp_try!(self.symbol(startup.fini));
                crate::compat::cpp_try!(self.text_.append(b" [args=()]\n"));
            }
            for &function in &startup.destructors {
                crate::compat::cpp_try!(self.text_.append(b"    call "));
                crate::compat::cpp_try!(self.symbol(function));
                crate::compat::cpp_try!(self.text_.append(b" [args=()]\n"));
            }
            crate::compat::cpp_try!(self.text_.append(b"    mov rdi, r12\n    exit\n"));
        } else {
            crate::compat::cpp_try!(self.text_.append(b"    mov rdi, rax\n    exit\n"));
        }
        Ok(())
    }
    pub fn global(&mut self, sym: SymbolId) -> Result<(), StringError> {
        let s = &self.program_.symbols[sym as usize];
        let g = &self.program_.globals[s.detail as usize];
        crate::compat::cpp_try!(self.text_.append(b"\nglobal "));
        crate::compat::cpp_try!(self.symbol(sym));
        if s.metadata.facts.storage != GSM_DEFAULT {
            crate::compat::cpp_try!(self.text_.push_back(b' '));
            crate::compat::cpp_try!(
                self.text_
                    .append(spelling_GlobalStorageMode(s.metadata.facts.storage).to_bytes())
            );
        }
        crate::compat::cpp_try!(self.text_.push_back(b'\n'));
        let constant = |text: &mut ByteString, t: Type, c: &Constant| -> Result<(), StringError> {
            if c.kind == ValueKind::Float {
                crate::compat::cpp_try!(append_mir_float(
                    text,
                    c.float_kind,
                    c.bits.low,
                    c.bits.high,
                ));
            } else if t.kind() == TypeKind::I128
                && c.bits.high as i64 != if (c.bits.low as i64) < 0 { -1 } else { 0 }
            {
                let mut buffer = [0u8; 48];
                stdio::wide_hexadecimal(&mut buffer, c.bits.high, c.bits.low);
                crate::compat::cpp_try!(
                    text.append(CStr::from_bytes_until_nul(&buffer).unwrap().to_bytes())
                );
            } else {
                crate::compat::cpp_try!(append_int(text, c.bits.low as i64));
            }
            Ok(())
        };
        if g.init == GlobalInit::Data {
            crate::compat::cpp_try!(self.text_.append(b"  storage data\n"));
            for i in 0..g.item_count {
                let item = &self.program_.data_items[g.first_item.wrapping_add(i) as usize];
                crate::compat::cpp_try!(self.text_.append(b"  item "));
                if item.kind == DataItemKind::Zero {
                    crate::compat::cpp_try!(self.text_.append(b"zero "));
                    crate::compat::cpp_try!(append_int(&mut self.text_, item.amount));
                } else if item.has_address() {
                    crate::compat::cpp_try!(self.text_.append(b"ptr addr "));
                    if item.kind == DataItemKind::UnalignedAddress {
                        crate::compat::cpp_try!(
                            self.text_
                                .append(spelling_Keyword(Keyword::Unaligned).to_bytes())
                        );
                        crate::compat::cpp_try!(self.text_.push_back(b' '));
                    }
                    crate::compat::cpp_try!(self.symbol(item.address));
                    if item.amount != 0 {
                        crate::compat::cpp_try!(self.text_.push_back(if item.amount > 0 {
                            b'+'
                        } else {
                            b'-'
                        }));
                        crate::compat::cpp_try!(append_int(
                            &mut self.text_,
                            if item.amount > 0 {
                                item.amount
                            } else {
                                -item.amount
                            },
                        ));
                    }
                } else {
                    crate::compat::cpp_try!(self.r#type(item.r#type));
                    crate::compat::cpp_try!(self.text_.push_back(b' '));
                    crate::compat::cpp_try!(
                        constant(&mut self.text_, item.r#type, &item.constant,)
                    );
                }
                crate::compat::cpp_try!(self.text_.push_back(b'\n'));
            }
            self.flush_if_large();
            return Ok(());
        }
        crate::compat::cpp_try!(self.text_.append(b"  storage scalar "));
        if g.typed {
            crate::compat::cpp_try!(self.r#type(g.r#type));
        } else {
            crate::compat::cpp_try!(
                self.text_
                    .append(spelling_TypeKind(TypeKind::Ptr).to_bytes())
            );
        }
        crate::compat::cpp_try!(self.text_.push_back(b'\n'));
        crate::compat::cpp_try!(self.text_.append(b"  init "));
        if g.init == GlobalInit::Address {
            crate::compat::cpp_try!(self.text_.append(b"addr "));
            crate::compat::cpp_try!(self.symbol(g.address));
            if g.addend != 0 {
                crate::compat::cpp_try!(self.text_.push_back(if g.addend > 0 {
                    b'+'
                } else {
                    b'-'
                }));
                crate::compat::cpp_try!(append_int(
                    &mut self.text_,
                    if g.addend > 0 { g.addend } else { -g.addend },
                ));
            }
        } else {
            crate::compat::cpp_try!(self.r#type(g.r#type));
            crate::compat::cpp_try!(self.text_.push_back(b' '));
            if g.init == GlobalInit::Constant {
                crate::compat::cpp_try!(constant(&mut self.text_, g.r#type, &g.constant));
            } else {
                crate::compat::cpp_try!(self.text_.append(if g.r#type.is_float() {
                    b"0.0"
                } else {
                    b"0"
                }));
            }
        }
        crate::compat::cpp_try!(self.text_.push_back(b'\n'));
        self.flush_if_large();
        Ok(())
    }
    pub(super) fn function(&mut self, selected: &SelectedMir<'_>) -> Result<(), StringError> {
        let f = selected.function();
        crate::compat::cpp_try!(self.text_.append(b"\nfunction "));
        crate::compat::cpp_try!(self.symbol(f.symbol));
        crate::compat::cpp_try!(self.text_.append(b"\n  abi\n"));
        for p in 0..f.params.len() {
            let param = &f.params[p];
            for k in 0..param.part_count {
                let part = &f.parts[param.first_part.wrapping_add(k) as usize];
                crate::compat::cpp_try!(self.text_.append(b"    param %"));
                crate::compat::cpp_try!(
                    self.text_
                        .append(self.program_.spelling_cstr(param.name).to_bytes())
                );
                crate::compat::cpp_try!(self.text_.append(b" -> "));
                if part.reg == kNoReg {
                    crate::compat::cpp_try!(self.text_.append(b"[rbp+"));
                    crate::compat::cpp_try!(append_int(&mut self.text_, part.stack as i64,));
                    crate::compat::cpp_try!(self.text_.push_back(b']'));
                } else {
                    crate::compat::cpp_try!(self.reg(part.reg));
                }
                crate::compat::cpp_try!(self.text_.append(b" : "));
                if part.reg == kNoReg || param.part_count == 1 {
                    crate::compat::cpp_try!(self.r#type(selected.parameter_type(p)));
                } else {
                    crate::compat::cpp_try!(self.text_.append(b"i64"));
                }
                crate::compat::cpp_try!(self.text_.push_back(b'\n'));
            }
        }
        crate::compat::cpp_try!(self.text_.append(b"    return "));
        let return_type = selected.return_type();
        crate::compat::cpp_try!(self.r#type(return_type));
        crate::compat::cpp_try!(self.text_.append(b" -> "));
        let rk = return_type.kind();
        if return_type.is_void() {
            crate::compat::cpp_try!(
                self.text_
                    .append(spelling_TypeKind(TypeKind::Void).to_bytes())
            );
        } else if rk == TypeKind::F32 || rk == TypeKind::F64 {
            crate::compat::cpp_try!(self.reg(XMM0));
        } else if rk == TypeKind::F80 {
            crate::compat::cpp_try!(self.reg(kSt0));
        } else if return_type.is_object() && return_type.bytes() > 16 {
            crate::compat::cpp_try!(self.text_.push_back(b'['));
            crate::compat::cpp_try!(self.reg(RAX));
            crate::compat::cpp_try!(self.text_.push_back(b']'));
        } else {
            crate::compat::cpp_try!(self.reg(RAX));
        }
        crate::compat::cpp_try!(self.text_.append(b"\n  frame\n    stack_size "));
        crate::compat::cpp_try!(append_int(&mut self.text_, f.stack_size as i64));
        crate::compat::cpp_try!(self.text_.append(b"\n    scratch_bytes "));
        crate::compat::cpp_try!(append_int(&mut self.text_, f.scratch_bytes as i64));
        crate::compat::cpp_try!(self.text_.append(if f.omit_frame_pointer {
            b"\n    frame_pointer omit"
        } else {
            b"\n    frame_pointer keep"
        }));
        crate::compat::cpp_try!(self.text_.append(if f.duplicate_epilogues {
            b"\n    epilogues duplicated\n"
        } else {
            b"\n    epilogues shared\n"
        }));
        if f.aligned_base != 0 {
            crate::compat::cpp_try!(self.text_.append(b"    aligned_base "));
            crate::compat::cpp_try!(append_int(&mut self.text_, f.aligned_base as i64));
            crate::compat::cpp_try!(self.text_.append(b" r12 = rbp"));
            crate::compat::cpp_try!(append_int(&mut self.text_, f.aligned_disp as i64));
            crate::compat::cpp_try!(self.text_.push_back(b'\n'));
        }
        if f.preserve_mask != 0 {
            crate::compat::cpp_try!(self.text_.append(b"    preserve"));
            let order: [Reg; 6] = [RBX, R12, R13, R14, R15, RBP];
            for ordered_id in order.iter() {
                if f.preserve_mask & (1u32 << *ordered_id) != 0 {
                    crate::compat::cpp_try!(self.text_.push_back(b' '));
                    crate::compat::cpp_try!(self.reg(*ordered_id));
                }
            }
            crate::compat::cpp_try!(self.text_.push_back(b'\n'));
        }
        for b in 0..f.bindings.len() {
            let binding = &f.bindings[b];
            crate::compat::cpp_try!(self.text_.append(b"    "));
            crate::compat::cpp_try!(
                self.text_
                    .append(spelling_BindingKind(binding.kind).to_bytes())
            );
            crate::compat::cpp_try!(self.text_.push_back(b' '));
            crate::compat::cpp_try!(self.text_.push_back(sigil(binding.kind) as u8));
            let name = if let Some(label) = binding.label {
                label.as_c_str()
            } else {
                self.program_.spelling_cstr(binding.name)
            };
            crate::compat::cpp_try!(self.text_.append(name.to_bytes()));
            crate::compat::cpp_try!(self.text_.append(b" -> [rbp"));
            if binding.offset >= 0 {
                crate::compat::cpp_try!(self.text_.push_back(b'+'));
            }
            crate::compat::cpp_try!(append_int(&mut self.text_, binding.offset as i64));
            crate::compat::cpp_try!(self.text_.append(b"] : "));
            crate::compat::cpp_try!(self.r#type(binding.r#type));
            crate::compat::cpp_try!(self.text_.push_back(b'\n'));
        }
        for b in 0..f.blocks.len() {
            let block = &f.blocks[b];
            crate::compat::cpp_try!(self.text_.append(b"\n  block "));
            crate::compat::cpp_try!(self.block_name(f, block));
            crate::compat::cpp_try!(self.text_.push_back(b'\n'));
            for i in 0..block.count {
                crate::compat::cpp_try!(
                    self.instruction(f, &f.insts[block.first.wrapping_add(i) as usize])
                );
            }
        }
        self.flush_if_large();
        Ok(())
    }
}
