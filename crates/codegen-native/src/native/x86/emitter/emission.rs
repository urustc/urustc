use crate::asm_model_h::RegisterBank;
use crate::assembler_h::{
    Assembler, AssemblerCore, CodeFixup, CodeSink, CodeTarget, RM, fits_i8, fits_i32,
    fits_operation, kNoLabel,
};
use crate::backend_error_h::BackendError;
use crate::code_location_h::CodeLocation;
use crate::compat::BadAlloc;
use crate::compat::byte_string::StringError;
use crate::compat::indexed::IndexSpace;
use crate::compat::node::Must as _;
use crate::compat::{algorithm, sort, vector};
use crate::emitter_h::{
    EmitStats, Emitting, FlagsRun, FunctionEmitter, IndirectBranch, RuntimeSymbols, UnwindFacts,
    X86CodeOptions,
    function_emitter::{Carry, PendingTable},
    unwind_facts,
};
use crate::image_h::{Image, Section};
use crate::internal_error_h::InternalError;
use crate::lowir_instruction_h::kNoId;
use crate::lowir_model_h::{EB_SSE, OC_MEMORY, eightbyte_class};
use crate::lowir_types_h::TypeKind;
use crate::mir_h::{
    BindingKind, EhModel, Function, Inst, MF_FRAMELESS, MF_STRLEN_PREFIX, MF_UNWIND_NO, Op,
    Operand, OperandKind, SymbolAccess, WideOp,
};
use crate::native_asm_encoding_h::encode_assembly;
use crate::native_asm_inline_module_h::InlineModuleLocation;
use crate::native_asm_mask_forms_h::encode_assembly_mask_transfer;
use crate::native_asm_vex_forms_h::encode_assembly_vector_transfer;
use crate::operand_h::kFrame;
use crate::registers_h::*;
use crate::target_h::{Target, kCodeLayoutBytes};
use crate::type_kinds_h::{narrow_integer, register_bytes};
use std::ops::{Deref, DerefMut};

impl<'a> Assembler<'a> {
    /// The assembler writing `code`, which it borrows exclusively for `'a`.
    #[inline(always)]
    pub fn over(code: &'a mut Vec<u8>) -> Self {
        Self::with_sink(CodeTarget::Bytes(code))
    }
}

impl<S: CodeSink> AssemblerCore<S> {
    #[inline(always)]
    pub fn code(&mut self) -> &mut Vec<u8> {
        self.code_.code_mut()
    }
    #[inline(always)]
    pub fn size(&self) -> u32 {
        self.code_.code().len() as u32
    }
}

/// An assembler writing the code vector inside an owner, with the owner
/// itself reachable between assembler demands (C++ `Assembler a(image.text())`
/// beside further uses of `image`). The owner is borrowed inside the
/// assembler's `CodeTarget::Image`, so `owner` and `owner_fixups` borrow the
/// whole value exclusively and disjointly from `fixups_`.
pub struct OwnerAssembler<'a> {
    asm_: Assembler<'a>,
}
impl OwnerAssembler<'_> {
    /// The owner, between assembler demands.
    #[inline(always)]
    pub fn owner(&mut self) -> &mut Image {
        match &mut self.asm_.code_ {
            CodeTarget::Image(image) => image,
            CodeTarget::Bytes(_) => panic!("OwnerAssembler: the assembler was exchanged"),
        }
    }
    /// The owner beside the assembler's fixup list, which it does not own.
    #[inline(always)]
    pub fn owner_fixups(&mut self) -> (&mut Image, &mut Vec<CodeFixup>) {
        match &mut self.asm_.code_ {
            CodeTarget::Image(image) => (image, &mut self.asm_.fixups_),
            CodeTarget::Bytes(_) => panic!("OwnerAssembler: the assembler was exchanged"),
        }
    }
}
impl<'a> Deref for OwnerAssembler<'a> {
    type Target = Assembler<'a>;
    #[inline(always)]
    fn deref(&self) -> &Assembler<'a> {
        &self.asm_
    }
}
impl DerefMut for OwnerAssembler<'_> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.asm_
    }
}

impl<'a> OwnerAssembler<'a> {
    #[inline(always)]
    pub fn new(owner: &'a mut Image) -> Self {
        Self {
            asm_: AssemblerCore::with_sink(CodeTarget::Image(owner)),
        }
    }
}

// Typed propagation replaces the C++ exception channel without changing the
// point of message allocation, partial emission, or enclosing cleanup.
// Result carries the zero-sized marker; the thrown object is the kind.
crate::compat::thrown_exception! {
    #[derive(Debug)]
    pub enum Error as ErrorKind {
        Allocation(BadAlloc),
        Backend(BackendError),
        Internal(InternalError),
        String(StringError),
    }
}

impl From<BadAlloc> for Error {
    fn from(error: BadAlloc) -> Self {
        Self::Allocation(error)
    }
}
impl From<BackendError> for Error {
    fn from(error: BackendError) -> Self {
        Self::Backend(error)
    }
}
impl From<InternalError> for Error {
    fn from(error: InternalError) -> Self {
        Self::Internal(error)
    }
}
impl From<StringError> for Error {
    fn from(error: StringError) -> Self {
        match error {
            StringError::Allocation(error) => Self::Allocation(error),
            error => Self::String(error),
        }
    }
}

pub(crate) fn signed_load(kind: TypeKind) -> bool {
    kind == TypeKind::I8
        || kind == TypeKind::I16
        || kind == TypeKind::I32
        || kind == TypeKind::I64
        || kind == TypeKind::Ptr
        || kind == TypeKind::I128
}

pub(crate) fn narrowed(value: i64, bytes: u32) -> Result<i64, Error> {
    if !fits_operation(value, bytes) {
        return Err(crate::compat::cpp_try!(InternalError::from_cstr(
            c"immediate does not fit its instruction encoding",
            InternalError::kNoLocation,
        ))
        .into());
    }
    Ok(value)
}

fn sse_value(kind: TypeKind) -> bool {
    matches!(kind, TypeKind::F32 | TypeKind::F64 | TypeKind::V128)
}

fn sse_operation(function: &Function, inst: &Inst) -> bool {
    if sse_value(inst.r#type) || sse_value(inst.type2) {
        return true;
    }
    match inst.opcode() {
        Op::ReadMxcsr | Op::WriteMxcsr | Op::Vector => return true,
        Op::Call | Op::TailJump => return inst.aux >> XMM0 != 0,
        Op::Asm => {
            let assembly = function.assembly.get().must();
            let plan = assembly
                .plans
                .get(inst.ops[0].imm as u32 as usize)
                .and_then(|p| p.get())
                .must();
            return plan.transfer_bytes != 0;
        }
        Op::VaArg => {
            if inst.r#type == TypeKind::I128 {
                return true;
            }
            if inst.r#type == TypeKind::Obj && inst.sub & OC_MEMORY.0 == 0 {
                return eightbyte_class(inst.sub, 0) == EB_SSE
                    || eightbyte_class(inst.sub, 1) == EB_SSE;
            }
        }
        _ => {}
    }
    for operand in &inst.ops[..usize::from(inst.nops).min(3)] {
        if operand.kind == OperandKind::Reg && is_xmm(operand.reg) {
            return true;
        }
    }
    false
}

fn check_float_options(function: &Function, options: X86CodeOptions) -> Result<(), Error> {
    if !options.sse2 {
        for part in &function.parts {
            if is_xmm(part.reg) {
                return Err(BackendError::from_cstr(
                    c"an x86 parameter requires SSE2 in the native backend",
                )?
                .into());
            }
        }
    }
    for inst in &function.insts {
        if !options.x87_return && matches!(inst.opcode(), Op::FRet | Op::FStp) {
            return Err(BackendError::from_cstr(
                c"an x86 return requires the x87 return convention",
            )?
            .into());
        }
        if !options.x87 && (inst.r#type == TypeKind::F80 || inst.type2 == TypeKind::F80) {
            return Err(BackendError::from_cstr(c"an x86 operation requires x87")?.into());
        }
        if !options.sse2 && sse_operation(function, inst) {
            return Err(BackendError::from_cstr(
                c"an x86 operation requires SSE2 in the native backend",
            )?
            .into());
        }
    }
    Ok(())
}

impl Deref for Emitting<'_> {
    type Target = FunctionEmitter;
    #[inline(always)]
    fn deref(&self) -> &FunctionEmitter {
        self.emitter_
    }
}
impl DerefMut for Emitting<'_> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut FunctionEmitter {
        self.emitter_
    }
}
impl Drop for Emitting<'_> {
    #[inline(always)]
    fn drop(&mut self) {
        self.emitter_.asm_.fixups_ = std::mem::take(&mut self.asm_.fixups_);
        self.emitter_.asm_.label_pos_ = std::mem::take(&mut self.asm_.label_pos_);
        self.emitter_.asm_.label_refs_ = std::mem::take(&mut self.asm_.label_refs_);
        self.emitter_.asm_.strings_ = std::mem::take(&mut self.asm_.strings_);
        self.emitter_.asm_.record_strings_ = self.asm_.record_strings_;
        self.emitter_.asm_.word_mode_ = self.asm_.word_mode_;
    }
}

impl<'q> Emitting<'q> {
    /// The emission view of emitter for function, writing image with the
    /// runtime symbols runtime and the statistics stats.
    #[inline(always)]
    pub fn begin(
        emitter: &'q mut FunctionEmitter,
        function: &'q Function,
        image: &'q mut Image,
        runtime: &'q RuntimeSymbols,
        stats: &'q mut EmitStats,
    ) -> Self {
        let asm_ = AssemblerCore {
            code_: image,
            fixups_: std::mem::take(&mut emitter.asm_.fixups_),
            label_pos_: std::mem::take(&mut emitter.asm_.label_pos_),
            label_refs_: std::mem::take(&mut emitter.asm_.label_refs_),
            strings_: std::mem::take(&mut emitter.asm_.strings_),
            record_strings_: emitter.asm_.record_strings_,
            word_mode_: emitter.asm_.word_mode_,
        };
        emitter.flags_run_ = FlagsRun::default();
        Self {
            asm_,
            emitter_: emitter,
            function_: function,
            runtime_: runtime,
            stats_: stats,
        }
    }

    /// The Function being emitted.
    #[inline(always)]
    pub(crate) fn function(&self) -> &'q Function {
        self.function_
    }

    /// The runtime symbols.
    #[inline(always)]
    pub(crate) fn runtime(&self) -> &'q RuntimeSymbols {
        self.runtime_
    }

    /// The Image.
    #[inline(always)]
    pub(crate) fn image(&mut self) -> &mut Image {
        &mut *self.asm_.code_
    }

    /// The Image, for reading.
    #[inline(always)]
    pub(crate) fn image_ref(&self) -> &Image {
        &*self.asm_.code_
    }

    /// The Image with the assembler's fixup list, for publishing fixups.
    #[inline(always)]
    pub(crate) fn image_fixups(&mut self) -> (&mut Image, &mut Vec<CodeFixup>) {
        (&mut *self.asm_.code_, &mut self.asm_.fixups_)
    }

    /// The emitter statistics.
    #[inline(always)]
    pub(crate) fn stats(&mut self) -> &mut EmitStats {
        &mut *self.stats_
    }
}
impl Drop for FunctionEmitter {
    fn drop(&mut self) {
        // C++ reverse declaration order; taking empty buffers allocates nothing.
        drop(std::mem::take(&mut self.label_block_));
        drop(std::mem::take(&mut self.rodata_tables_));
        drop(std::mem::take(&mut self.table_syms_));
        drop(std::mem::take(&mut self.hot_to_cold_fixups_));
        drop(std::mem::take(&mut self.cold_block_offsets_));
        drop(std::mem::take(&mut self.hot_block_offsets_));
        drop(std::mem::take(&mut self.cold_unwind_));
        drop(std::mem::take(&mut self.tables_));
        drop(std::mem::take(&mut self.chain_));
        drop(std::mem::take(&mut self.chain_end_));
        drop(std::mem::take(&mut self.next_emitted_));
        drop(std::mem::take(&mut self.temp_homes_));
        drop(std::mem::take(&mut self.carries_));
        drop(std::mem::take(&mut self.loop_bytes_));
        drop(std::mem::take(&mut self.loop_barriers_));
        drop(std::mem::take(&mut self.loop_counted_));
        drop(std::mem::take(&mut self.loop_limit_));
        drop(std::mem::take(&mut self.relax_pads_));
        drop(std::mem::take(&mut self.loop_padded_));
        drop(std::mem::take(&mut self.loop_last_));
        drop(std::mem::take(&mut self.loop_near_));
        drop(std::mem::take(&mut self.loop_heads_));
        drop(std::mem::take(&mut self.block_start_));
        drop(std::mem::take(&mut self.relax_saved_));
        drop(std::mem::take(&mut self.relax_target_));
        drop(std::mem::take(&mut self.branch_conditional_));
        drop(std::mem::take(&mut self.branch_label_));
        drop(std::mem::take(&mut self.branch_offset_));
        drop(std::mem::take(&mut self.short_));
        drop(std::mem::take(&mut self.unwind_));
        drop(std::mem::take(&mut self.labels_));
        drop(std::mem::take(&mut self.asm_));
        drop(std::mem::take(&mut self.inline_modules_));
        drop(std::mem::take(&mut self.locations_));
    }
}

impl Default for FunctionEmitter {
    fn default() -> Self {
        Self::new()
    }
}

impl FunctionEmitter {
    pub fn new() -> Self {
        Self {
            locations_: Vec::new(),
            inline_modules_: Vec::new(),
            asm_: AssemblerCore::detached(),
            labels_: Vec::new(),
            epilogue_: 0,
            base_: 0,
            eh_model_: EhModel::Course,
            red_zone_: true,
            code_options_: X86CodeOptions::default(),
            unwind_: UnwindFacts::default(),
            terminal_: 0,
            dynamic_stack_: false,
            omit_fp_: false,
            v128_int_domain_: false,
            calls_out_: false,
            flags_run_: FlagsRun::default(),
            save_shift_: 0,
            frame_top_: 0,
            rsp_shift_: 0,
            terminal_used_: false,
            short_: Vec::new(),
            branch_offset_: Vec::new(),
            branch_label_: Vec::new(),
            branch_conditional_: Vec::new(),
            relax_target_: Vec::new(),
            relax_saved_: Vec::new(),
            relax_pass_: false,
            block_start_: Vec::new(),
            loop_heads_: Vec::new(),
            loop_near_: Vec::new(),
            loop_last_: Vec::new(),
            loop_padded_: Vec::new(),
            relax_pads_: Vec::new(),
            loop_limit_: Vec::new(),
            loop_counted_: Vec::new(),
            loop_barriers_: Vec::new(),
            loop_bytes_: Vec::new(),
            code_window_: 1,
            current_: 0,
            bulk_: kNoReg,
            block_first_: 0,
            inst_index_: 0,
            carries_: Vec::new(),
            temp_homes_: Vec::new(),
            pending_copy_: kNoReg,
            scratch_imm_reg_: kNoReg,
            scratch_imm_val_: 0,
            next_emitted_: Vec::new(),
            chain_end_: Vec::new(),
            chain_: Vec::new(),
            tables_: Vec::new(),
            split_cold_for_fn_: false,
            split_active_: false,
            split_cold_pass_: false,
            rodata_tables_active_: false,
            split_block_: kNoId,
            hot_local_sym_: kNoId,
            cold_sym_: kNoId,
            cold_start_: 0,
            cold_end_: 0,
            cold_unwind_: UnwindFacts::default(),
            hot_block_offsets_: Vec::new(),
            cold_block_offsets_: Vec::new(),
            hot_to_cold_fixups_: Vec::new(),
            table_syms_: Vec::new(),
            table_cursor_: 0,
            rodata_tables_: Vec::new(),
            label_block_: Vec::new(),
        }
    }

    pub fn frame_base(&self) -> i32 {
        if self.omit_fp_ {
            -16 - self.save_shift_
        } else {
            -16
        }
    }
}

impl<'q> Emitting<'q> {
    pub(crate) fn operand_bytes(&self, kind: TypeKind) -> u32 {
        if self.i386() && matches!(kind, TypeKind::Ptr | TypeKind::I64 | TypeKind::Void) {
            4
        } else {
            register_bytes(kind)
        }
    }

    fn generated_assembly(
        &mut self,
        plan: &crate::native_asm_binding_h::AssemblyPlan,
        exit_frame: &RM,
        positions: Option<&mut Vec<u32>>,
    ) -> Result<(), Error> {
        let mode = self.asm_.word_mode();
        self.asm_.set_word_mode(64);
        self.asm_
            .with_target(|asm| encode_assembly(asm, &plan.instructions, exit_frame, positions))?;
        self.asm_.set_word_mode(mode);
        Ok(())
    }

    pub(crate) fn rm(&self, op: &Operand) -> Result<RM, Error> {
        match op.kind {
            OperandKind::Reg => Ok(RM::r(op.reg)),
            OperandKind::Mem => {
                if op.symbol != kNoId {
                    if op.index == kNoReg {
                        return Ok(RM::rip(op.symbol, op.disp));
                    }
                    let mut address = RM::m(kNoReg, op.disp, op.index, op.scale);
                    address.symbol = op.symbol;
                    address.absolute_symbol = true;
                    return Ok(address);
                }
                if op.reg == kFrame {
                    return Ok(if self.omit_fp_ {
                        RM::m(RSP, self.rsp_disp(op.disp), op.index, op.scale)
                    } else {
                        RM::m(RBP, op.disp, op.index, op.scale)
                    });
                }
                Ok(RM::m(op.reg, op.disp, op.index, op.scale))
            }
            _ => Err(crate::compat::cpp_try!(InternalError::from_cstr(
                c"operand is not a register or memory location",
                InternalError::kNoLocation,
            ))
            .into()),
        }
    }

    pub(crate) fn scratch_rm(&self) -> Result<RM, Error> {
        if self.function().scratch_bytes == 0 {
            return Err(crate::compat::cpp_try!(InternalError::from_cstr(
                c"a function without a scratch area uses it",
                InternalError::kNoLocation,
            ))
            .into());
        }
        Ok(self.frame_rm(self.function().scratch_offset))
    }
    pub(crate) fn frame_rm(&self, disp: i32) -> RM {
        if self.omit_fp_ {
            RM::m(RSP, self.rsp_disp(disp), kNoReg, 1)
        } else {
            RM::m(RBP, disp, kNoReg, 1)
        }
    }
    pub(crate) fn rsp_disp(&self, disp: i32) -> i32 {
        disp + self.frame_top_ - 16 + self.rsp_shift_ - if disp <= 0 { self.save_shift_ } else { 0 }
    }
    pub(crate) fn scratch(&self, inst: &Inst, avoid: Reg) -> Result<Reg, Error> {
        let ops = &inst.ops[..usize::from(inst.nops).min(3)];
        for candidate in [self.emit_scratch(), self.select_scratch()] {
            if candidate == avoid {
                continue;
            }
            if !ops.iter().any(|op| op.uses_reg(candidate)) {
                return Ok(candidate);
            }
        }
        Err(crate::compat::cpp_try!(InternalError::from_cstr(
            c"no emitter scratch register",
            InternalError::kNoLocation,
        ))
        .into())
    }
    pub(crate) fn move_imm(&mut self, dst: Reg, value: i64, keep_flags: bool) -> Result<(), Error> {
        if value == 0 && keep_flags {
            crate::compat::cpp_try!(self.asm_.op_plus(0, false, 0xb8, dst));
            crate::compat::cpp_try!(self.asm_.imm(0, 4));
            return Ok(());
        }
        crate::compat::cpp_try!(self.asm_.mov_ri(dst, value));
        Ok(())
    }
    pub(crate) fn load_scratch_imm(&mut self, dst: Reg, value: i64) -> Result<(), Error> {
        let hold = !self.i386() && self.function().wide_bulk && dst == R11;
        if hold && self.emitter_.scratch_imm_reg_ == R11 && self.emitter_.scratch_imm_val_ == value
        {
            return Ok(());
        }
        crate::compat::cpp_try!(self.asm_.mov_ri(dst, value));
        if hold {
            self.emitter_.scratch_imm_reg_ = R11;
            self.emitter_.scratch_imm_val_ = value;
        }
        Ok(())
    }
    pub(crate) fn constant_rm(&mut self, fimm: &Operand) -> Result<RM, Error> {
        let mut bytes = [0u8; 16];
        let mut size = 8;
        if fimm.r#type == TypeKind::F32 {
            size = 4;
            bytes[..4].copy_from_slice(&fimm.imm.to_ne_bytes()[..4]);
        } else if fimm.r#type == TypeKind::F80 {
            size = 16;
            bytes[..8].copy_from_slice(&fimm.imm.to_ne_bytes());
            bytes[8..10].copy_from_slice(&fimm.imm_high.to_ne_bytes()[..2]);
        } else {
            bytes[..8].copy_from_slice(&fimm.imm.to_ne_bytes());
        }
        let symbol = crate::compat::cpp_try!(self.image().constant(&bytes, size, size));
        Ok(RM::rip(symbol, 0))
    }
    pub(crate) fn address_into(&mut self, dst: Reg, op: &Operand) -> Result<(), Error> {
        if op.kind == OperandKind::Reg {
            crate::compat::cpp_try!(self.asm_.mov_rr(dst, op.reg));
        } else {
            let location = crate::compat::cpp_try!(self.rm(op));
            crate::compat::cpp_try!(self.asm_.lea(dst, &location));
        }
        Ok(())
    }
}

const kLoopPad: u32 = 10;
const kNoChainEnd: u32 = 0xffff_fffd;
const kWindowBytes: u32 = 32;
const kWindowLoop: i32 = 64;

pub(crate) fn windows_touched(position: u64, bytes: i32) -> u32 {
    (position % kWindowBytes as u64)
        .wrapping_add(bytes as u64)
        .wrapping_add(kWindowBytes as u64)
        .wrapping_sub(1)
        .wrapping_div(kWindowBytes as u64) as u32
}

pub(crate) fn crosses_line(position: u64, bytes: i32) -> bool {
    (position % kCodeLayoutBytes as u64).wrapping_add(bytes as u64) > kCodeLayoutBytes as u64
}

#[inline(always)]
fn loop_pad_for_bytes(bytes: i32, at: u64) -> u32 {
    let to32 = ((kWindowBytes as u64 - at % kWindowBytes as u64) % kWindowBytes as u64) as u32;
    if bytes != 0 && bytes <= kWindowBytes as i32 {
        return if windows_touched(at, bytes) == 1 {
            0
        } else {
            to32
        };
    }
    if bytes != 0 {
        return if crosses_line(at, bytes) {
            (kCodeLayoutBytes as u64 - at % kCodeLayoutBytes as u64) as u32
        } else {
            0
        };
    }
    let to16 = ((16 - at % 16) % 16) as u32;
    if to16 <= kLoopPad { to16 } else { to16 - 8 }
}

impl<'q> Emitting<'q> {
    pub(crate) fn find_loop_heads(&mut self, function: &Function) -> Result<(), Error> {
        self.loop_heads_.clear();
        self.loop_last_.clear();
        self.loop_near_.clear();
        self.loop_padded_.clear();
        if !function.align_loops {
            return Ok(());
        }
        IndexSpace::with2(
            self.emitter_.branch_offset_.len(),
            function.blocks.len(),
            |brs, blks| -> Result<(), Error> {
                let mut heads = Vec::new();
                {
                    let branch_offsets = brs.slice(&self.emitter_.branch_offset_);
                    let relax_targets = brs.slice(&self.emitter_.relax_target_);
                    for i in brs.iter() {
                        let target = relax_targets[i];
                        if target >= 0 && target <= branch_offsets[i] {
                            vector::push(&mut heads, (target, i.raw().wrapping_add(1)))?;
                        }
                    }
                }
                let f_blocks = blks.slice(&function.blocks);
                {
                    let chain_end = blks.slice(&self.emitter_.chain_end_);
                    let block_start = blks.slice(&self.emitter_.block_start_);
                    for label in &function.code_labels {
                        let b = blks.get(label.block).must();
                        let ce = chain_end[b];
                        if !f_blocks[b].fallen_into && (ce == label.block || ce == kNoChainEnd) {
                            vector::push(&mut heads, (block_start[b], 0))?;
                        }
                    }
                }
                sort::sort(&mut heads, |a, b| a < b);
                let heads_s = heads.as_slice();
                let mut k = 0usize;
                while let Some(&hk) = heads_s.get(k) {
                    let mut end = k + 1;
                    let mut near_val = hk.1;
                    while let Some(&he) = heads_s.get(end) {
                        if he.0 != hk.0 {
                            break;
                        }
                        if near_val == 0 {
                            near_val = he.1;
                        }
                        end += 1;
                    }
                    let near = if near_val == 0 { kNoId } else { near_val - 1 };
                    vector::push(&mut self.emitter_.loop_heads_, hk.0)?;
                    vector::push(&mut self.emitter_.loop_near_, near)?;
                    vector::push(&mut self.emitter_.loop_last_, near)?;
                    k = end;
                }
                let heads_len = self.emitter_.loop_heads_.len();
                vector::assign(&mut self.emitter_.loop_limit_, heads_len, 0)?;
                vector::assign(&mut self.emitter_.loop_counted_, heads_len, 0)?;
                IndexSpace::with(heads_len, |hds| -> Result<(), Error> {
                    {
                        let loop_heads = hds.slice(&self.emitter_.loop_heads_);
                        let loop_heads_s = loop_heads.as_slice();
                        let chain_end = blks.slice(&self.emitter_.chain_end_);
                        let block_start = blks.slice(&self.emitter_.block_start_);
                        let mut loop_counted = hds.slice_mut(&mut self.emitter_.loop_counted_);
                        let mut loop_limit = hds.slice_mut(&mut self.emitter_.loop_limit_);
                        let leaf_uncounted = !function.o3_layout
                            || (function.eh.landings.is_empty()
                                && !function
                                    .insts
                                    .iter()
                                    .any(|i| matches!(i.opcode(), Op::Call | Op::TailJump)));
                        let allow_uncounted = function.placement_valid
                            && function.code_labels.is_empty()
                            && leaf_uncounted;
                        let block_limit =
                            if self.emitter_.split_active_ && !self.emitter_.split_cold_pass_ {
                                self.emitter_.split_block_
                            } else {
                                blks.len_u32()
                            };
                        for b in blks.range(0, block_limit) {
                            let block = &f_blocks[b];
                            let ce = chain_end[b];
                            if !block.r#loop
                                || block.fallen_into
                                || (ce != b.raw() && ce != kNoChainEnd)
                            {
                                continue;
                            }
                            let start = block_start[b];
                            let head = algorithm::lower_bound(loop_heads_s, &start, &|a, b| a < b);
                            if let Some(h) = hds.get(head as u32)
                                && loop_heads[h] == start
                            {
                                loop_counted[h] |= u8::from(block.counted);
                                if block.counted || allow_uncounted {
                                    loop_limit[h] = kWindowLoop as u8;
                                }
                            }
                        }
                    }
                    {
                        let mut loop_last = hds.slice_mut(&mut self.emitter_.loop_last_);
                        let mut head_it = hds.iter();
                        for (k, &(pos, br)) in heads_s.iter().enumerate() {
                            if heads_s.get(k + 1).is_none_or(|next| next.0 != pos) {
                                let h = head_it.next().must();
                                loop_last[h] = if br == 0 { kNoId } else { br - 1 };
                            }
                        }
                    }
                    vector::assign(&mut self.emitter_.loop_padded_, heads_len, 0)?;
                    {
                        let loop_heads = hds.slice(&self.emitter_.loop_heads_);
                        let loop_heads_s = loop_heads.as_slice();
                        let chain_end = blks.slice(&self.emitter_.chain_end_);
                        let block_start = blks.slice(&self.emitter_.block_start_);
                        let mut loop_padded = hds.slice_mut(&mut self.emitter_.loop_padded_);
                        let block_limit =
                            if self.emitter_.split_active_ && !self.emitter_.split_cold_pass_ {
                                self.emitter_.split_block_
                            } else {
                                blks.len_u32()
                            };
                        for b in blks.range(0, block_limit) {
                            let ce = chain_end[b];
                            if f_blocks[b].fallen_into
                                || (function.o3_layout
                                    && !f_blocks[b].r#loop
                                    && function.code_labels.is_empty())
                                || (ce != b.raw() && ce != kNoChainEnd)
                            {
                                continue;
                            }
                            let start = block_start[b];
                            let head = algorithm::lower_bound(loop_heads_s, &start, &|a, b| a < b);
                            if let Some(h) = hds.get(head as u32)
                                && loop_heads[h] == start
                            {
                                loop_padded[h] = 1;
                            }
                        }
                    }
                    Ok(())
                })
            },
        )
    }

    pub(crate) fn measure_short_loops(&mut self, function: &Function) -> Result<bool, Error> {
        self.code_window_ = 1;
        let branches = self.emitter_.short_.len();
        let heads_len = self.emitter_.loop_heads_.len();
        let word16 = i32::from(self.asm_.word_mode() == 16);
        IndexSpace::with2(branches, heads_len, |brs, hds| -> Result<bool, Error> {
            {
                let base_save = 3 + i64::from(word16);
                let mut saved = self.emitter_.relax_saved_.first().copied().must();
                let short_d = brs.slice(&self.emitter_.short_);
                let cond_d = brs.slice(&self.emitter_.branch_conditional_);
                let mut saved_next = brs.slice_mut(self.emitter_.relax_saved_.get_mut(1..).must());
                for i in brs.iter() {
                    if short_d[i] != 0 {
                        saved += base_save + i64::from(cond_d[i]);
                    }
                    saved_next[i] = saved;
                }
            }
            vector::assign(&mut self.emitter_.loop_bytes_, heads_len, 0)?;
            let mut any = false;
            let mut code_window = self.emitter_.code_window_;
            {
                let loop_heads = hds.slice(&self.emitter_.loop_heads_);
                let loop_limit = hds.slice(&self.emitter_.loop_limit_);
                let loop_padded = hds.slice(&self.emitter_.loop_padded_);
                let loop_near = hds.slice(&self.emitter_.loop_near_);
                let loop_last = hds.slice(&self.emitter_.loop_last_);
                let loop_counted = hds.slice(&self.emitter_.loop_counted_);
                let mut loop_bytes = hds.slice_mut(&mut self.emitter_.loop_bytes_);
                let branch_offset = brs.slice(&self.emitter_.branch_offset_);
                let branch_offset_s = branch_offset.as_slice();
                let short_d = brs.slice(&self.emitter_.short_);
                let cond_d = brs.slice(&self.emitter_.branch_conditional_);
                let relax_saved_all = self.emitter_.relax_saved_.as_slice();
                let relax_saved_br = brs.slice(relax_saved_all);
                let loop_barriers = self.emitter_.loop_barriers_.as_slice();
                let heads_end = hds.len_u32();
                for k in hds.iter() {
                    let limit = loop_limit[k];
                    if limit == 0 {
                        continue;
                    }
                    let head_pos = loop_heads[k];
                    let before = algorithm::lower_bound(branch_offset_s, &head_pos, &|a, b| a < b);
                    let saved_at_before = relax_saved_all.get(before).copied().must();
                    let counted = loop_counted[k];
                    let span = |last: u32| -> i32 {
                        if last == kNoId {
                            return 0;
                        }
                        let last_idx = brs.get(last).must();
                        let last_off = branch_offset[last_idx];
                        for inner in hds.range(k.raw() + 1, heads_end) {
                            if loop_heads[inner] > last_off {
                                break;
                            }
                            let inner_near = loop_near[inner];
                            if loop_padded[inner] != 0
                                || inner_near == kNoId
                                || branch_offset[brs.get(inner_near).must()] <= last_off
                                || last_off - head_pos > 2 * kWindowLoop
                            {
                                return 0;
                            }
                        }
                        let barrier =
                            algorithm::lower_bound(loop_barriers, &head_pos, &|a, b| a < b);
                        if counted == 0
                            && loop_barriers.get(barrier).is_some_and(|&b| b <= last_off)
                        {
                            return 0;
                        }
                        let length = if short_d[last_idx] != 0 {
                            2
                        } else {
                            5 + i32::from(cond_d[last_idx]) + word16
                        };
                        let bytes = (last_off + length) as i64
                            - relax_saved_br[last_idx]
                            - (head_pos as i64 - saved_at_before);
                        if bytes <= limit as i64 {
                            bytes as i32
                        } else {
                            0
                        }
                    };
                    let mut bytes = span(loop_last[k]);
                    if bytes == 0 && function.placement_valid {
                        bytes = span(loop_near[k]);
                    }
                    loop_bytes[k] = bytes;
                    if bytes > kWindowBytes as i32 {
                        code_window = kCodeLayoutBytes;
                    }
                    any = any || bytes != 0;
                }
            }
            self.emitter_.code_window_ = code_window;
            Ok(any)
        })
    }

    pub(crate) fn loop_pad(&self, head: usize, at: u64) -> u32 {
        loop_pad_for_bytes(self.emitter_.loop_bytes_.get(head).copied().must(), at)
    }

    pub(crate) fn relax_branches(&mut self, function: &Function) -> Result<(), Error> {
        let branches = self.emitter_.branch_offset_.len();
        let heads = self.emitter_.loop_heads_.len();
        IndexSpace::with2(branches, heads, |brs, hds| -> Result<(), Error> {
            {
                let mut short_d = brs.slice_mut(&mut self.emitter_.short_);
                let relax_target = brs.slice(&self.emitter_.relax_target_);
                for i in brs.iter() {
                    short_d[i] = u8::from(relax_target[i] >= 0);
                }
            }
            let mut changed = true;
            while changed {
                changed = false;
                let mut base = self.emitter_.base_;
                if self.measure_short_loops(function)? {
                    let alignment = kWindowBytes.max(self.emitter_.code_window_) as u64;
                    base = base.wrapping_add(alignment - 1) / alignment * alignment;
                }
                vector::assign(&mut self.emitter_.relax_pads_, 1, 0)?;
                {
                    let loop_heads = hds.slice(&self.emitter_.loop_heads_);
                    let loop_padded = hds.slice(&self.emitter_.loop_padded_);
                    let loop_bytes = hds.slice(&self.emitter_.loop_bytes_);
                    let branch_offset_s = self.emitter_.branch_offset_.as_slice();
                    let relax_saved_all = self.emitter_.relax_saved_.as_slice();
                    let self_base = self.emitter_.base_;
                    let mut pad = 0i64;
                    for k in hds.iter() {
                        let head_pos = loop_heads[k];
                        let saved = relax_saved_all
                            .get(algorithm::lower_bound(
                                branch_offset_s,
                                &head_pos,
                                &|a, b| a < b,
                            ))
                            .copied()
                            .must();
                        let at = base.wrapping_add(
                            (head_pos as i64 - self_base as i64 - saved + pad) as u64,
                        );
                        if loop_padded[k] != 0 {
                            pad += loop_pad_for_bytes(loop_bytes[k], at) as i64;
                        }
                        vector::push(&mut self.emitter_.relax_pads_, pad)?;
                    }
                }
                {
                    let mut short_d = brs.slice_mut(&mut self.emitter_.short_);
                    let relax_target = brs.slice(&self.emitter_.relax_target_);
                    let branch_offset = brs.slice(&self.emitter_.branch_offset_);
                    let branch_offset_s = branch_offset.as_slice();
                    let relax_saved_all = self.emitter_.relax_saved_.as_slice();
                    let relax_saved_br = brs.slice(relax_saved_all);
                    let loop_heads_s = self.emitter_.loop_heads_.as_slice();
                    let relax_pads_s = self.emitter_.relax_pads_.as_slice();
                    let has_heads = !loop_heads_s.is_empty();
                    for i in brs.iter() {
                        if short_d[i] == 0 {
                            continue;
                        }
                        let target = relax_target[i];
                        let offset = branch_offset[i];
                        let offset_pads = if has_heads {
                            relax_pads_s
                                .get(algorithm::upper_bound(loop_heads_s, &offset, &|a, b| a < b))
                                .copied()
                                .must()
                        } else {
                            0
                        };
                        let end = offset as i64 - relax_saved_br[i] + offset_pads + 2;
                        let target_saved = relax_saved_all
                            .get(algorithm::lower_bound(branch_offset_s, &target, &|a, b| {
                                a < b
                            }))
                            .copied()
                            .must();
                        let target_pads = if has_heads {
                            relax_pads_s
                                .get(algorithm::upper_bound(loop_heads_s, &target, &|a, b| a < b))
                                .copied()
                                .must()
                        } else {
                            0
                        };
                        if fits_i8(target as i64 - target_saved + target_pads - end) {
                            continue;
                        }
                        short_d[i] = 0;
                        changed = true;
                    }
                }
            }
            Ok(())
        })
    }

    pub(crate) fn loop_barrier(&mut self) -> Result<(), Error> {
        if !self.relax_pass_ && self.function().align_loops {
            let size = self.asm_.size() as i32;
            vector::push(&mut self.loop_barriers_, size)?;
        }
        Ok(())
    }
}

impl<'q> Emitting<'q> {
    pub(crate) fn branch(
        &mut self,
        cond: Cond,
        conditional: bool,
        label: u32,
    ) -> Result<(), Error> {
        if self.split_active_ {
            let blk = self
                .emitter_
                .label_block_
                .get(label as usize)
                .copied()
                .unwrap_or(kNoId);
            if !self.split_cold_pass_ && blk != kNoId && blk >= self.split_block_ {
                let cold_sym = self.cold_sym_;
                if conditional {
                    crate::compat::cpp_try!(self.asm_.jcc_symbol_offset(cond, cold_sym, 0));
                } else {
                    crate::compat::cpp_try!(self.asm_.jmp_symbol_offset(cold_sym, 0));
                }
                let fixup_idx = self.asm_.fixups().len() - 1;
                crate::compat::cpp_try!(vector::push(
                    &mut self.emitter_.hot_to_cold_fixups_,
                    (fixup_idx, blk),
                ));
                return Ok(());
            }
            if self.split_cold_pass_ && blk != kNoId && blk < self.split_block_ {
                let hot_sym = self.hot_local_sym_;
                let addend = self
                    .emitter_
                    .hot_block_offsets_
                    .get(blk as usize)
                    .copied()
                    .must() as i64;
                if conditional {
                    crate::compat::cpp_try!(self.asm_.jcc_symbol_offset(cond, hot_sym, addend));
                } else {
                    crate::compat::cpp_try!(self.asm_.jmp_symbol_offset(hot_sym, addend));
                }
                return Ok(());
            }
        }
        let site = self.current_;
        self.current_ = self.current_.wrapping_add(1);
        if !self.relax_pass_ {
            let size = self.asm_.size() as i32;
            crate::compat::cpp_try!(vector::push(&mut self.branch_offset_, size));
            crate::compat::cpp_try!(vector::push(&mut self.branch_label_, label));
            crate::compat::cpp_try!(vector::push(
                &mut self.branch_conditional_,
                if conditional { 1 } else { 0 },
            ));
        } else if let Some(slot) = self.emitter_.branch_offset_.get_mut(site as usize) {
            *slot = self.asm_.size() as i32;
        }
        let use_short = self.emitter_.relax_pass_
            && self
                .emitter_
                .short_
                .get(site as usize)
                .is_some_and(|&v| v != 0);
        if conditional {
            if use_short {
                crate::compat::cpp_try!(self.asm_.jcc_short(cond, label));
            } else {
                crate::compat::cpp_try!(self.asm_.jcc(cond, label));
            }
        } else if use_short {
            crate::compat::cpp_try!(self.asm_.jmp_short(label));
        } else {
            crate::compat::cpp_try!(self.asm_.jmp(label));
        }
        Ok(())
    }
}

const kCarryWindow: u32 = 64;

impl Emitting<'_> {
    /// Whether an instruction behind `index` reads the flags before one sets
    /// them. The instructions of a function ask in turn, so a long run that
    /// leaves the flags alone is looked through once.
    pub(crate) fn flags_read_after(&mut self, function: &Function, index: u32) -> bool {
        let start = index.wrapping_add(1) as usize;
        let known = self.emitter_.flags_run_;
        if (known.from..known.to).contains(&start) {
            return known.read;
        }
        let rest = function.insts.get(start..).unwrap_or_default();
        let decides = |inst: &Inst| flags_decided(inst).is_some();
        let run = rest.iter().position(decides).unwrap_or(rest.len());
        let read = rest.get(run).and_then(flags_decided).unwrap_or(false);
        self.emitter_.flags_run_ = FlagsRun {
            from: start,
            to: start + run + 1,
            read,
        };
        read
    }
}

/// Whether `inst` reads the flags, or `None` where it leaves them alone.
fn flags_decided(inst: &Inst) -> Option<bool> {
    match inst.opcode() {
        Op::Mov | Op::Load | Op::Store | Op::Lea | Op::Movzx | Op::Sext | Op::Nop => None,
        Op::Zext => (inst.r#type == TypeKind::I1).then_some(false),
        Op::Asm if inst.sub & 1 != 0 => Some(true),
        Op::Asm => (inst.sub & 2 != 0).then_some(false),
        Op::Cmov | Op::Setcc | Op::Jcc | Op::Adc | Op::Sbb => Some(true),
        _ => Some(false),
    }
}

#[inline(always)]
pub(crate) fn plain_inst(inst: &Inst) -> bool {
    match inst.opcode() {
        Op::Mov
        | Op::Load
        | Op::Lea
        | Op::Add
        | Op::Sub
        | Op::And
        | Op::Or
        | Op::Xor
        | Op::Imul
        | Op::Neg
        | Op::Not
        | Op::Shl
        | Op::Shr
        | Op::Sar
        | Op::Rol
        | Op::Ror
        | Op::Setcc
        | Op::Movzx
        | Op::Sext
        | Op::Zext
        | Op::Cmp
        | Op::Store
        | Op::Nop => {}
        _ => return false,
    }
    for op in &inst.ops[..usize::from(inst.nops).min(3)] {
        if (op.kind == OperandKind::Mem && op.symbol != kNoId)
            || op.kind == OperandKind::Symbol
            || (op.kind == OperandKind::Imm && !fits_i32(op.imm))
            || (op.kind == OperandKind::Reg && is_xmm(op.reg))
        {
            return false;
        }
    }
    true
}
pub(crate) fn written_gpr(inst: &Inst) -> Reg {
    let op = inst.opcode();
    if op == Op::Store
        || op == Op::Cmp
        || op == Op::Test
        || op == Op::Bt
        || inst.ops[0].kind != OperandKind::Reg
    {
        return kNoReg;
    }
    inst.ops[0].reg
}
pub(crate) fn calls_out(function: &Function, target: Target) -> bool {
    if !function.assembly.is_null() {
        for inst in &function.insts {
            if inst.opcode() == Op::Asm && inst.sub & 4 != 0 {
                return true;
            }
        }
    }
    for inst in &function.insts {
        let op = inst.opcode();
        if op == Op::Call
            || op == Op::EhCatch
            || op == Op::Resume
            || op == Op::Throw
            || (op == Op::Wide
                && (WideOp(inst.sub) == WideOp::Div
                    || WideOp(inst.sub) == WideOp::UDiv
                    || WideOp(inst.sub) == WideOp::Mod
                    || WideOp(inst.sub) == WideOp::UMod))
            || (op == Op::Convert
                && (inst.r#type == TypeKind::I128 || inst.type2 == TypeKind::I128))
        {
            return true;
        }
        if target == Target::MacOS {
            for op in &inst.ops[..usize::from(inst.nops).min(3)] {
                if op.kind == OperandKind::Symbol
                    && (op.access == SymbolAccess::TlsLocal
                        || op.access == SymbolAccess::TlsInitial)
                {
                    return true;
                }
            }
        }
    }
    false
}
pub(crate) fn frameless_body(function: &Function) -> bool {
    if function.scratch_bytes != 0 || function.aligned_base != 0 {
        return false;
    }
    for inst in &function.insts {
        for op in &inst.ops[..usize::from(inst.nops).min(3)] {
            if op.kind == OperandKind::Mem
                && op.symbol == kNoId
                && (op.reg == kFrame || op.reg == RSP || op.index == RSP)
            {
                return false;
            }
        }
    }
    true
}
pub(crate) fn frame_slot(op: &Operand, offset: &mut i32) -> bool {
    if op.kind != OperandKind::Mem || op.reg != kFrame || op.index != kNoReg || op.symbol != kNoId {
        return false;
    }
    *offset = op.disp;
    true
}
pub(crate) fn reload_of(inst: &Inst, offset: i32) -> bool {
    let mut at = 0;
    (inst.opcode() == Op::Load)
        && (inst.r#type == TypeKind::I64
            || inst.r#type == TypeKind::Ptr
            || inst.r#type == TypeKind::U32)
        && frame_slot(&inst.ops[1], &mut at)
        && at == offset
}
impl<'q> Emitting<'q> {
    pub(crate) fn carried_reload(&mut self, inst: &Inst) -> Result<bool, Error> {
        let mut offset = 0;
        if inst.opcode() != Op::Load
            || (inst.r#type != TypeKind::I64
                && inst.r#type != TypeKind::Ptr
                && inst.r#type != TypeKind::U32)
            || !frame_slot(&inst.ops[1], &mut offset)
        {
            return Ok(false);
        }
        let mut found = None;
        for &carry in &self.emitter_.carries_ {
            if carry.offset == offset {
                found = Some(carry.reg);
                break;
            }
        }
        let Some(carry_reg) = found else {
            return Ok(false);
        };
        // A low-word reload zero-extends even when both registers match.
        if inst.r#type == TypeKind::U32 {
            crate::compat::cpp_try!(self.asm_.mov_load(
                inst.ops[0].reg,
                &RM::r(carry_reg),
                4,
                false,
            ));
        } else {
            crate::compat::cpp_try!(self.asm_.mov_rr(inst.ops[0].reg, carry_reg));
        }
        if !self.relax_pass_ {
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.stats().scratch_carried_reloads =
                    self.stats().scratch_carried_reloads.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.stats().scratch_carried_reloads.pre_increment();
            }
        }
        Ok(true)
    }
    pub(crate) fn drop_carries(&mut self, reg: Reg, offset: i32) {
        let carries = &mut self.emitter_.carries_;
        let mut k = 0;
        while let Some(&carry) = carries.get(k) {
            if carry.reg == reg || carry.offset == offset {
                let last = carries.pop().must();
                if let Some(slot) = carries.get_mut(k) {
                    *slot = last;
                }
            } else {
                k += 1;
            }
        }
    }
    pub(crate) fn track_carries(&mut self, inst: &Inst, after: &[Inst]) -> Result<(), Error> {
        if !plain_inst(inst) {
            self.emitter_.carries_.clear();
            return Ok(());
        }
        let mut offset = 0;
        let home_store = inst.opcode() == Op::Store
            && (inst.r#type == TypeKind::I64 || inst.r#type == TypeKind::Ptr)
            && inst.ops[1].kind == OperandKind::Reg
            && frame_slot(&inst.ops[0], &mut offset)
            && algorithm::binary_search(&self.emitter_.temp_homes_, &offset);
        if !home_store {
            if !self.emitter_.carries_.is_empty() {
                let mut stored = 0;
                let store = inst.opcode() == Op::Store && frame_slot(&inst.ops[0], &mut stored);
                self.drop_carries(written_gpr(inst), if store { stored } else { i32::MIN });
            }
            return Ok(());
        }
        let source = inst.ops[1].reg;
        self.drop_carries(kNoReg, offset);
        let mut source_written = false;
        let scratch = self.emit_scratch();
        let mut scratch_used = source == scratch;
        for carry in &self.emitter_.carries_ {
            scratch_used = scratch_used || carry.reg == scratch;
        }
        let limit = after.len().min((kCarryWindow - 1) as usize);
        for next in &after[..limit] {
            if reload_of(next, offset) {
                let mut carry = Carry {
                    offset,
                    reg: source,
                };
                if source_written {
                    if scratch_used {
                        return Ok(());
                    }
                    carry.reg = scratch;
                    self.emitter_.pending_copy_ = source;
                }
                crate::compat::cpp_try!(vector::push(&mut self.emitter_.carries_, carry));
                return Ok(());
            }
            let mut stored = 0;
            if !plain_inst(next)
                || (next.opcode() == Op::Store
                    && frame_slot(&next.ops[0], &mut stored)
                    && stored == offset)
            {
                return Ok(());
            }
            if written_gpr(next) == source {
                source_written = true;
            }
            for op in &next.ops[..usize::from(next.nops).min(3)] {
                scratch_used = scratch_used || op.uses_reg(scratch);
            }
        }
        Ok(())
    }
    pub(crate) fn code_location(&mut self, function: &Function, inst: &Inst) -> Result<(), Error> {
        let here = function
            .locations
            .get(inst.location.wrapping_sub(1) as usize)
            .copied()
            .must();
        let offset = (self.asm_.size() as u64).wrapping_sub(self.base_) as u32;
        if let Some(last) = self.locations_.last_mut() {
            if last.offset == offset {
                last.location = here;
                return Ok(());
            }
            if last.location.file == here.file
                && last.location.line == here.line
                && last.location.column == here.column
                && last.location.scope == here.scope
            {
                return Ok(());
            }
        }
        crate::compat::cpp_try!(vector::push(
            &mut self.locations_,
            CodeLocation {
                offset,
                location: here,
            },
        ));
        Ok(())
    }
}

fn has_unsplit_ops(function: &Function) -> bool {
    for inst in &function.insts {
        if matches!(
            inst.opcode(),
            Op::EhPush
                | Op::EhPop
                | Op::Throw
                | Op::Resume
                | Op::Landing
                | Op::IndirectJump
                | Op::StackAlloc
                | Op::StackSave
                | Op::StackRestore
        ) {
            return true;
        }
    }
    false
}

fn block_starts_with_prologue(function: &Function, b: usize) -> bool {
    let block = &function.blocks[b];
    block.count != 0 && function.insts[block.first as usize].opcode() == Op::Prologue
}

fn shrink_wrap_split_valid(function: &Function, split: u32) -> bool {
    if !function.omit_frame_pointer {
        return false;
    }
    let split_idx = split as usize;
    let mut hot_has_prologue = false;
    for b in 0..split_idx {
        let block = &function.blocks[b];
        for i in block.first..block.first.wrapping_add(block.count) {
            if function.insts[i as usize].opcode() == Op::Prologue {
                hot_has_prologue = true;
            }
        }
    }
    for b in split_idx..function.blocks.len() {
        let block = &function.blocks[b];
        for i in block.first..block.first.wrapping_add(block.count) {
            let inst = &function.insts[i as usize];
            let op = inst.opcode();
            if op == Op::Prologue && i != block.first {
                return false;
            }
            if matches!(op, Op::Ret | Op::TailJump) && inst.flags & MF_FRAMELESS.0 != 0 {
                return false;
            }
        }
    }
    block_starts_with_prologue(function, split_idx) || hot_has_prologue
}

impl<'q> Emitting<'q> {
    pub fn emit(&mut self, function: &Function) -> Result<(), Error> {
        {
            if !self.code_options_.sse2 || !self.code_options_.x87 || !self.code_options_.x87_return
            {
                check_float_options(function, self.code_options_)?;
            }
            // Emitting::begin has set function_ to function.
            self.bulk_ = kNoReg;
            self.split_active_ = false;
            self.split_cold_pass_ = false;
            self.rodata_tables_active_ = false;
            self.split_block_ = kNoId;
            self.hot_local_sym_ = kNoId;
            self.cold_sym_ = kNoId;
            self.cold_start_ = 0;
            self.cold_end_ = 0;
            self.cold_unwind_ = UnwindFacts::default();
            self.hot_block_offsets_.clear();
            self.cold_block_offsets_.clear();
            self.hot_to_cold_fixups_.clear();
            self.table_syms_.clear();
            self.table_cursor_ = 0;
            self.rodata_tables_.clear();
            let target = self.image_ref().target;
            self.calls_out_ = function.omit_frame_pointer && calls_out(function, target);
            let mut assembly_alignment = 1;
            if let Some(assembly) = function.assembly.get() {
                for plan in &assembly.plans {
                    let plan = plan.get().must();
                    if let Some(module) = &plan.module {
                        assembly_alignment = assembly_alignment.max(module.main().align as u32);
                    } else {
                        for inst in &plan.instructions {
                            assembly_alignment = assembly_alignment.max(inst.alignment);
                        }
                    }
                }
            }
            let code_alignment =
                (if self.asm_.word_mode() == 16 { 1 } else { 16 }).max(assembly_alignment);
            let base = {
                let text = &mut self.image().text_;
                while !text.len().is_multiple_of(code_alignment as usize) {
                    crate::compat::cpp_try!(vector::push(text, 0xcc));
                }
                text.len() as u64
            };
            self.base_ = base;
            crate::compat::cpp_try!(self.image().define(function.symbol, Section::Text, base));
            self.image().align_code(function.symbol, code_alignment, 1);
            let use_rodata_tables = self.code_options_.rodata_jump_tables
                && self.split_cold_for_fn_
                && !self.i386()
                && !self.code_options_.kernel_model;
            self.rodata_tables_active_ = use_rodata_tables;
            let split = function.cold_split_block;
            let do_split = self.code_options_.split_cold_blocks
                && self.split_cold_for_fn_
                && use_rodata_tables
                && !function.cold
                && split != kNoId
                && split > 0
                && (split as usize) < function.blocks.len()
                && (!function.shrink_wrapped || shrink_wrap_split_valid(function, split))
                && !function.eh_records_pushed
                && function.eh.landings.is_empty()
                && function.eh.tables.landings.is_empty()
                && function.eh.tables.map.is_empty()
                && function.code_labels.is_empty()
                && function.assembly.is_null()
                && function.locations.is_empty()
                && !has_unsplit_ops(function);
            if do_split || (use_rodata_tables && !function.jump_targets.is_empty()) {
                let hot_local = crate::compat::cpp_try!(self.image().add_symbol());
                self.hot_local_sym_ = hot_local;
                crate::compat::cpp_try!(self.image().define(hot_local, Section::Text, base));
            }
            if do_split {
                let cold_sym = crate::compat::cpp_try!(self.image().add_symbol());
                self.cold_sym_ = cold_sym;
                self.split_active_ = true;
                self.split_cold_pass_ = false;
                self.split_block_ = split;
            }
            self.short_.clear();
            self.branch_offset_.clear();
            self.branch_label_.clear();
            self.branch_conditional_.clear();
            self.relax_pass_ = false;
            crate::compat::cpp_try!(self.encode(function));
            let branches = self.branch_offset_.len();
            crate::compat::cpp_try!(vector::assign(&mut self.short_, branches, 0));
            crate::compat::cpp_try!(vector::resize(&mut self.relax_target_, branches, 0));
            IndexSpace::with(branches, |brs| {
                let branch_labels = brs.slice(&self.emitter_.branch_label_);
                let mut relax_targets = brs.slice_mut(&mut self.emitter_.relax_target_);
                for i in brs.iter() {
                    relax_targets[i] = self.asm_.label_position(branch_labels[i]);
                }
            });
            if assembly_alignment <= 1 {
                crate::compat::cpp_try!(self.find_loop_heads(function));
            } else {
                self.loop_heads_.clear();
                self.loop_padded_.clear();
            }
            crate::compat::cpp_try!(vector::assign(&mut self.relax_saved_, branches + 1, 0,));
            let mut shortened = false;
            if assembly_alignment <= 1
                && (function.branches_laid_out || !self.loop_heads_.is_empty())
            {
                self.relax_branches(function)?;
                shortened = self.short_.contains(&1);
            } else if assembly_alignment <= 1 {
                IndexSpace::with(branches, |brs| {
                    let relax_targets = brs.slice(&self.emitter_.relax_target_);
                    let branch_offsets = brs.slice(&self.emitter_.branch_offset_);
                    let mut short_d = brs.slice_mut(&mut self.emitter_.short_);
                    for i in brs.iter() {
                        let target = relax_targets[i];
                        if target >= 0 && fits_i8(target as i64 - (branch_offsets[i] + 2) as i64) {
                            short_d[i] = 1;
                            shortened = true;
                        }
                    }
                });
            }
            if shortened || !self.loop_heads_.is_empty() {
                let base = self.base_ as usize;
                crate::compat::cpp_try!(vector::resize(&mut self.image().text_, base, 0));
                if crate::compat::cpp_try!(self.measure_short_loops(function)) {
                    let alignment = kWindowBytes.max(self.code_window_);
                    let base = {
                        let text = &mut self.image().text_;
                        while !text.len().is_multiple_of(alignment as usize) {
                            crate::compat::cpp_try!(vector::push(text, 0xcc));
                        }
                        text.len() as u64
                    };
                    self.base_ = base;
                    crate::compat::cpp_try!(self.image().define(
                        function.symbol,
                        Section::Text,
                        base,
                    ));
                    let hot_local = self.hot_local_sym_;
                    if hot_local != kNoId {
                        crate::compat::cpp_try!(self.image().define(
                            hot_local,
                            Section::Text,
                            base,
                        ));
                    }
                    let window = self.code_window_;
                    self.image().align_code(function.symbol, alignment, window);
                }
                self.asm_.fixups().clear();
                self.hot_to_cold_fixups_.clear();
                self.relax_pass_ = true;
                crate::compat::cpp_try!(self.encode(function));
            }
            if !self.asm_.resolve_labels() {
                return Err(crate::compat::cpp_try!(InternalError::from_cstr(
                    c"branch out of range",
                    InternalError::kNoLocation,
                ))
                .into());
            }
            for module in &mut self.emitter_.inline_modules_ {
                module.offset = self.asm_.label_position(module.offset) as u32;
            }
            for label in &function.code_labels {
                let label_id = self
                    .emitter_
                    .labels_
                    .get(label.block as usize)
                    .copied()
                    .must();
                let position = self.asm_.label_position(label_id) as u64;
                crate::compat::cpp_try!(self.image().define(label.symbol, Section::Text, position));
            }
            let hot_start = self.base_;
            let hot_end = self.image_ref().text_.len() as u64;
            let hot_fixups_base = self.image_ref().code_fixups().len();
            let (mut short_count, mut long_count) = self.finish_fragment()?;
            if do_split || (use_rodata_tables && !function.jump_targets.is_empty()) {
                let hot_blocks = if do_split {
                    split as usize
                } else {
                    function.blocks.len()
                };
                crate::compat::cpp_try!(vector::resize(
                    &mut self.emitter_.hot_block_offsets_,
                    hot_blocks,
                    0,
                ));
                for b in 0..hot_blocks {
                    let lbl = self.emitter_.labels_[b];
                    self.emitter_.hot_block_offsets_[b] =
                        (self.asm_.label_position(lbl) as u64).wrapping_sub(hot_start);
                }
            }
            self.collect_rodata_tables(use_rodata_tables)?;
            if do_split {
                let (short, long) = self.emit_cold_fragment(
                    function,
                    split,
                    hot_start,
                    hot_end,
                    hot_fixups_base,
                    use_rodata_tables,
                )?;
                short_count = short_count.wrapping_add(short);
                long_count = long_count.wrapping_add(long);
            }
            self.emit_rodata_tables(function)?;
            let code_bytes = (self.image_ref().text_.len() as u64).wrapping_sub(self.base_);
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.stats().code_bytes = self.stats().code_bytes.wrapping_add(code_bytes);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.stats().code_bytes.add_value(code_bytes);
            }
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.stats().short_branches = self.stats().short_branches.wrapping_add(short_count);
                self.stats().long_branches = self.stats().long_branches.wrapping_add(long_count);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.stats().short_branches.add_value(short_count);
                self.stats().long_branches.add_value(long_count);
            }
            Ok(())
        }
    }
    fn collect_rodata_tables(&mut self, use_rodata_tables: bool) -> Result<(), Error> {
        if use_rodata_tables && !self.emitter_.tables_.is_empty() {
            for i in 0..self.emitter_.tables_.len() {
                let pending = self.emitter_.tables_[i];
                crate::compat::cpp_try!(vector::push(&mut self.emitter_.rodata_tables_, pending));
            }
        }

        Ok(())
    }
    fn emit_cold_fragment(
        &mut self,
        function: &Function,
        split: u32,
        hot_start: u64,
        hot_end: u64,
        hot_fixups_base: usize,
        use_rodata_tables: bool,
    ) -> Result<(u64, u64), Error> {
        let mut hot_unwind = std::mem::take(&mut self.emitter_.unwind_);
        let cold_starts_prologue =
            function.shrink_wrapped && block_starts_with_prologue(function, split as usize);
        let mut cold_unwind = UnwindFacts::default();
        cold_unwind.frameless = hot_unwind.frameless;
        cold_unwind.reserve = hot_unwind.reserve;
        if function.shrink_wrapped && hot_unwind.prologues.is_empty() {
            hot_unwind.reserve = 0;
        }
        if !cold_starts_prologue {
            cold_unwind.cold_entry = true;
            for &save in &hot_unwind.saves {
                crate::compat::cpp_try!(vector::push(
                    &mut cold_unwind.saves,
                    unwind_facts::Save {
                        end: 0,
                        reg: save.reg,
                        offset: save.offset,
                    },
                ));
            }
        }
        self.emitter_.unwind_ = cold_unwind;

        let cold_start = hot_end;
        self.cold_start_ = cold_start;
        self.base_ = cold_start;
        let cold_sym = self.cold_sym_;
        crate::compat::cpp_try!(self.image().define(cold_sym, Section::Text, cold_start));
        self.image().align_code(cold_sym, 1, 1);

        self.split_cold_pass_ = true;
        self.short_.clear();
        self.branch_offset_.clear();
        self.branch_label_.clear();
        self.branch_conditional_.clear();
        self.loop_heads_.clear();
        self.loop_padded_.clear();
        self.relax_pass_ = false;
        crate::compat::cpp_try!(self.encode(function));

        let cold_branches = self.branch_offset_.len();
        crate::compat::cpp_try!(vector::assign(&mut self.short_, cold_branches, 0));
        crate::compat::cpp_try!(vector::resize(&mut self.relax_target_, cold_branches, 0));
        let mut cold_shortened = false;
        IndexSpace::with(cold_branches, |brs| {
            let branch_labels = brs.slice(&self.emitter_.branch_label_);
            let branch_offsets = brs.slice(&self.emitter_.branch_offset_);
            let mut relax_targets = brs.slice_mut(&mut self.emitter_.relax_target_);
            let mut short_d = brs.slice_mut(&mut self.emitter_.short_);
            for i in brs.iter() {
                let target = self.asm_.label_position(branch_labels[i]);
                relax_targets[i] = target;
                if target >= 0 && fits_i8(target as i64 - (branch_offsets[i] + 2) as i64) {
                    short_d[i] = 1;
                    cold_shortened = true;
                }
            }
        });
        if cold_shortened {
            crate::compat::cpp_try!(vector::resize(
                &mut self.image().text_,
                cold_start as usize,
                0,
            ));
            self.asm_.fixups().clear();
            self.relax_pass_ = true;
            crate::compat::cpp_try!(self.encode(function));
        }
        if !self.asm_.resolve_labels() {
            return Err(crate::compat::cpp_try!(InternalError::from_cstr(
                c"branch out of range",
                InternalError::kNoLocation,
            ))
            .into());
        }
        let counts = self.finish_fragment()?;
        self.cold_end_ = self.image_ref().text_.len() as u64;
        let cold_blocks = function.blocks.len() - split as usize;
        crate::compat::cpp_try!(vector::resize(
            &mut self.emitter_.cold_block_offsets_,
            cold_blocks,
            0,
        ));
        for b in split as usize..function.blocks.len() {
            let lbl = self.emitter_.labels_[b];
            self.emitter_.cold_block_offsets_[b - split as usize] =
                (self.asm_.label_position(lbl) as u64).wrapping_sub(cold_start);
        }
        self.collect_rodata_tables(use_rodata_tables)?;
        for i in 0..self.emitter_.hot_to_cold_fixups_.len() {
            let (local_idx, blk) = self.emitter_.hot_to_cold_fixups_[i];
            let target_off =
                self.emitter_.cold_block_offsets_[blk as usize - split as usize] as i64;
            self.image().code_fixups_[hot_fixups_base + local_idx].addend = target_off;
        }
        self.emitter_.cold_unwind_ = std::mem::replace(&mut self.emitter_.unwind_, hot_unwind);
        self.base_ = hot_start;
        self.split_cold_pass_ = false;

        Ok(counts)
    }
    fn emit_rodata_tables(&mut self, function: &Function) -> Result<(), Error> {
        if !self.emitter_.rodata_tables_.is_empty() {
            let hot_sym = self.hot_local_sym_;
            let cold_sym = self.cold_sym_;
            let is_split = self.split_active_;
            let split_blk = self.split_block_;
            let owner = function.symbol;
            for t_idx in 0..self.emitter_.rodata_tables_.len() {
                let pending = self.emitter_.rodata_tables_[t_idx];
                let table_off = {
                    let rodata = &mut self.image().rodata_;
                    while !rodata.len().is_multiple_of(4) {
                        crate::compat::cpp_try!(vector::push(rodata, 0));
                    }
                    let off = rodata.len() as u64;
                    let new_len = rodata.len() + (pending.count as usize) * 4;
                    crate::compat::cpp_try!(vector::resize(rodata, new_len, 0));
                    off
                };
                crate::compat::cpp_try!(self.image().define(
                    pending.label,
                    Section::Rodata,
                    table_off,
                ));
                let start = pending.first as usize;
                let end = start.wrapping_add(pending.count as usize);
                for k in 0..(end - start) {
                    let target_block = function.jump_targets[start + k];
                    let (target_sym, blk_off) = if is_split && target_block >= split_blk {
                        (
                            cold_sym,
                            self.emitter_.cold_block_offsets_[(target_block - split_blk) as usize],
                        )
                    } else {
                        (
                            hot_sym,
                            self.emitter_.hot_block_offsets_[target_block as usize],
                        )
                    };
                    crate::compat::cpp_try!(self.image().add_rodata_pc32_fixup(
                        crate::image_h::RodataPc32Fixup {
                            rodata_offset: table_off.wrapping_add((k as u64) * 4),
                            target: target_sym,
                            addend: (blk_off as i64).wrapping_add((k as i64) * 4),
                            owner,
                        },
                    ));
                }
            }
        }

        Ok(())
    }
    fn finish_fragment(&mut self) -> Result<(u64, u64), Error> {
        let (image, fixups) = self.image_fixups();
        crate::compat::cpp_try!(image.add_code_fixups(fixups, 0));
        let fixup_count = self.asm_.fixups().len() as u64;
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.stats().fixups = self.stats().fixups.wrapping_add(fixup_count);
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.stats().fixups.add_value(fixup_count);
        }
        self.asm_.fixups().clear();
        let mut short_count = 0u64;
        let mut long_count = 0u64;
        for &is_short in &self.emitter_.short_ {
            if is_short != 0 {
                short_count = short_count.wrapping_add(1);
            } else {
                long_count = long_count.wrapping_add(1);
            }
        }

        Ok((short_count, long_count))
    }
}

/// A view of the ABI fields published by a completed selector call. Its
/// borrow ends before the backend lends the function to the selector again.
pub(super) struct SelectedMir<'a>(&'a Function);

impl<'a> SelectedMir<'a> {
    #[inline(always)]
    pub(super) fn select(
        selector: &mut super::selector_h::Selector,
        program: &super::lowir_program_h::Program,
        symbol: u32,
        mir: &'a mut Function,
    ) -> Result<Self, super::allocation_cpp::Error> {
        crate::compat::cpp_try!(selector.select(program, symbol, mir, 0));
        Ok(Self(mir))
    }

    pub(super) fn function(&self) -> &'a Function {
        self.0
    }

    pub(super) fn parameter_type(&self, index: usize) -> super::lowir_types_h::Type {
        self.0.params.get(index).must().r#type
    }

    pub(super) fn return_type(&self) -> super::lowir_types_h::Type {
        self.0.return_type
    }
}

/// Output owners lent exclusively from the standalone backend.
pub(super) struct BackendFunctionEmitter<'a> {
    inner: FunctionEmitter,
    image: &'a mut Image,
    runtime: &'a RuntimeSymbols,
    stats: &'a mut EmitStats,
}

impl<'a> BackendFunctionEmitter<'a> {
    pub(super) fn new(
        image: &'a mut Image,
        runtime: &'a RuntimeSymbols,
        stats: &'a mut EmitStats,
    ) -> Self {
        Self {
            inner: FunctionEmitter::new(),
            image,
            runtime,
            stats,
        }
    }

    #[inline(always)]
    pub(super) fn emit(&mut self, function: &Function) -> Result<(), Error> {
        let mut view = Emitting::begin(
            &mut self.inner,
            function,
            self.image,
            self.runtime,
            self.stats,
        );
        view.emit(function)
    }

    pub(super) fn inline_modules(&self) -> &[InlineModuleLocation] {
        self.inner.inline_modules()
    }
}

#[path = "emission/instructions.rs"]
mod instructions;
