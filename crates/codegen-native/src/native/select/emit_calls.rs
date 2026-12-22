//! System V entry, calls, returns and variadic state.
use super::analysis_cpp::{resolve_temp, visit_resolved_operands};
use super::call_abi_cpp::{Error, classify_call, classify_i386_call};
use super::call_abi_h::{CallLayout, CallLayoutCache, call_argument_types};
use super::function_selector_h::Selecting;
use super::lowir_program_h::{FunctionBody, Parameter, Program, Signature, SymbolKind};
use super::lowir_types_h::TypeKind;
use crate::compat::indexed::{DenseSlice, DenseSliceMut, IndexSpace};
use crate::compat::node::Must as _;
use crate::compat::vector;
// The emitter alone assembles an input from the active selected body. The
// owner bridge can borrow its cached layout and dispatch only to the prepared
// emission, which does not reset the cache.
pub(super) struct PreparedCall<'a> {
    id: u32,
    body: &'a FunctionBody,
    inst: &'a Instruction,
    sig: &'a Signature,
    param_slice: &'a [Parameter],
}

impl<'a> PreparedCall<'a> {
    pub(super) fn key(&self) -> (u32, &'a Signature) {
        (self.id, self.sig)
    }
}

#[inline(always)]
pub(super) fn mark_narrow_bits(observed: &mut [u8], mut bits: u64) {
    while bits != 0 {
        let p = bits.trailing_zeros() as usize;
        observed[p] = 1;
        bits &= bits - 1;
    }
}

fn result_classes(sig: Option<&Signature>) -> u8 {
    match sig {
        None => 0,
        Some(sig) => sig.boundary.result_classes,
    }
}
fn argument_facts(
    program: &Program,
    body: &FunctionBody,
    inst: u32,
    argument: u32,
    sig: Option<&Signature>,
) -> u8 {
    if let Some(sig) = sig
        && argument < sig.parameter_count
    {
        return program.parameter_list(sig)[argument as usize]
            .metadata
            .classes;
    }
    let table = &body.argument_facts;
    // Original std::lower_bound, including its comparison order.
    let mut first = 0usize;
    let mut count = table.len();
    while count > 0 {
        let step = count / 2;
        let it = first + step;
        if table[it].call < inst {
            first = it + 1;
            count -= step + 1;
        } else {
            count = step;
        }
    }
    for entry in &table[first..] {
        if entry.call != inst {
            break;
        }
        if entry.argument == argument && entry.classes != 0 {
            return entry.classes;
        }
    }
    0
}

struct ArgumentTables<'a> {
    types: &'a [Type],
    classes: &'a mut Vec<u8>,
    i386: &'a bool,
    regparm: &'a u8,
}

fn classify_arguments(
    program: &Program,
    body: &FunctionBody,
    inst: u32,
    sig: Option<&Signature>,
    tables: ArgumentTables<'_>,
    layout: &mut CallLayout,
) -> Result<(), Error> {
    let count = tables.types.len() as u32;
    crate::compat::cpp_try!(vector::resize(tables.classes, count as usize, 0));
    for (a, (&ty, cls)) in tables
        .types
        .iter()
        .zip(tables.classes[..tables.types.len()].iter_mut())
        .enumerate()
    {
        *cls = if ty.is_object() || ty.kind() == TypeKind::I128 {
            argument_facts(program, body, inst, a as u32, sig)
        } else {
            0
        };
    }
    let result = body.instructions[inst as usize].r#type;
    if *tables.i386 {
        classify_i386_call(
            tables.types,
            count,
            result,
            if sig.is_some_and(|sig| sig.boundary.arity == CAM_FIXED) {
                *tables.regparm
            } else {
                0
            },
            layout,
        )
    } else {
        classify_call(
            tables.types,
            Some(tables.classes),
            count,
            sig.map_or(0, |sig| sig.parameter_count),
            result,
            result_classes(sig),
            layout,
        )
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn classify_scratch_arguments_parts(
    program: &Program,
    body: &FunctionBody,
    inst: u32,
    sig: Option<&Signature>,
    arg_types: &[Type],
    arg_classes: &mut Vec<u8>,
    i386: bool,
    regparm: u8,
    call_layouts: &mut CallLayoutCache,
) -> Result<(), Error> {
    classify_arguments(
        program,
        body,
        inst,
        sig,
        ArgumentTables {
            types: arg_types,
            classes: arg_classes,
            i386: &i386,
            regparm: &regparm,
        },
        &mut call_layouts.scratch,
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn emission_layout_index_parts(
    program: &Program,
    body: &FunctionBody,
    inst: u32,
    sig: Option<&Signature>,
    typed: bool,
    arg_types: &mut Vec<Type>,
    arg_classes: &mut Vec<u8>,
    i386: bool,
    regparm: u8,
    call_layouts: &mut CallLayoutCache,
) -> Result<u32, Error> {
    if let Some(known) = call_layouts.known_index(inst) {
        return Ok(known);
    }
    if !typed {
        let sig = sig.must();
        let params = if sig.parameter_count == 0 {
            &[]
        } else {
            program.parameter_list(sig)
        };
        crate::compat::cpp_try!(call_argument_types(
            body,
            &body.instructions[inst as usize],
            sig,
            params,
            arg_types,
        ));
    }
    let index = crate::compat::cpp_try!(call_layouts.add_index(inst));
    crate::compat::cpp_try!(classify_arguments(
        program,
        body,
        inst,
        sig,
        ArgumentTables {
            types: arg_types,
            classes: arg_classes,
            i386: &i386,
            regparm: &regparm,
        },
        call_layouts.at_mut(index),
    ));
    Ok(index)
}

impl<'q> Selecting<'q> {
    pub fn argument_facts(&self, inst: u32, argument: u32, sig: Option<&Signature>) -> u8 {
        argument_facts(self.program(), self.body(), inst, argument, sig)
    }

    /// The cache keeps each published layout at its original address.
    pub fn emission_layout(
        &mut self,
        inst: u32,
        sig: Option<&Signature>,
        typed: bool,
    ) -> Result<*const CallLayout, Error> {
        let index = crate::compat::cpp_try!(self.emission_layout_index(inst, sig, typed));
        Ok(self.state_.call_layouts_.layouts[index as usize].as_ptr())
    }

    /// Find or publish a cache row before classifying it, in source order.
    /// On a cache miss, typed=false requires the caller's signature.
    pub(super) fn emission_layout_index(
        &mut self,
        inst: u32,
        sig: Option<&Signature>,
        typed: bool,
    ) -> Result<u32, Error> {
        let program = self.program();
        let body = self.body();
        let state = &mut *self.state_;
        emission_layout_index_parts(
            program,
            body,
            inst,
            sig,
            typed,
            &mut state.arg_types_,
            &mut state.arg_classes_,
            state.i386_,
            state.regparm_,
            &mut state.call_layouts_,
        )
    }

    pub(super) fn emission_stack_align(
        &mut self,
        inst: u32,
        sig: &Signature,
    ) -> Result<u32, Error> {
        let index = self.emission_layout_index(inst, Some(sig), false)?;
        Ok(self.state_.call_layouts_.at(index).stack_align)
    }
}

use super::allocation_cpp::Error as EmitError;
use super::call_abi_cpp::{value_align, value_bytes};
use super::call_abi_h::{ArgClass, ArgPart, part_type};
use super::internal_error_h::InternalError;
use super::ir_symbol_model_h::*;
use super::lowir_instruction_h::{Instruction, Value, kNoId};
use super::lowir_model_h::float_rank;
use super::lowir_types_h::{BinaryOp, ConvertOp, Opcode, Type, UnaryOp, ValueKind};
use super::mir_h::*;
use super::selector_facts_h::*;
use super::type_kinds_h::{canonical_bits, narrow_integer, register_bytes};

fn move_type(ty: Type) -> TypeKind {
    if ty.is_pointer() {
        return TypeKind::Ptr;
    }
    if ty.is_object() || ty.kind() == TypeKind::I128 {
        return TypeKind::I64;
    }
    ty.kind()
}
fn narrow_bits(kind: TypeKind) -> u32 {
    match kind {
        TypeKind::I8 | TypeKind::U8 => 8,
        TypeKind::I16 | TypeKind::U16 => 16,
        TypeKind::I32 | TypeKind::U32 => 32,
        _ => 0,
    }
}
impl<'q> Selecting<'q> {
    // The source's layout argument is always the entry layout, so the
    // function writes that member.
    pub fn classify_signature(&mut self, sig: &Signature) -> Result<(), Error> {
        let params = if sig.parameter_count == 0 {
            &[]
        } else {
            self.program().parameter_list(sig)
        };
        self.state_.arg_types_.clear();
        self.state_.arg_classes_.clear();
        for param in params {
            crate::compat::cpp_try!(vector::push(&mut self.state_.arg_types_, param.r#type));
            crate::compat::cpp_try!(vector::push(
                &mut self.state_.arg_classes_,
                param.metadata.classes,
            ));
        }
        if self.state_.i386_ {
            classify_i386_call(
                &self.state_.arg_types_,
                sig.parameter_count,
                sig.result,
                if sig.boundary.arity == CAM_VARIADIC {
                    0
                } else {
                    self.state_.regparm_
                },
                &mut self.state_.entry_layout_,
            )
        } else {
            classify_call(
                &self.state_.arg_types_,
                Some(&self.state_.arg_classes_),
                sig.parameter_count,
                sig.parameter_count,
                sig.result,
                result_classes(Some(sig)),
                &mut self.state_.entry_layout_,
            )
        }
    }
    pub fn small_mask(&self, inst: &Instruction) -> bool {
        {
            let bits = narrow_bits(inst.r#type.kind());
            let mut k = 0;
            while k < 2 && bits != 0 {
                let v = self.resolve(inst.ops[k]);
                if v.kind == ValueKind::Integer {
                    let mask = self.literal(v).low as i64;
                    return mask >= 0 && mask < (1i64 << (bits - 1));
                }
                k += 1;
            }
            false
        }
    }
}
struct ArgumentSource {
    ty: Type,
    value_type: TypeKind,
    src: Operand,
    src_type: TypeKind,
    address: bool,
    i386_pair: bool,
}
impl<'q> Selecting<'q> {
    pub fn stage_call_arguments(
        &mut self,
        inst: &Instruction,
        sig: &Signature,
        params: &[Parameter],
        layout_index: u32,
        arg_mask: &mut u32,
        (late, late_mask, narrow_mask): (&mut Vec<(Reg, u32)>, &mut u32, &mut u32),
    ) -> Result<(), EmitError> {
        let (sret, xmms, layout_args_buf, layout_parts_buf) = {
            let layout = self.state_.call_layouts_.at_mut(layout_index);
            (
                layout.sret,
                layout.xmms,
                std::mem::take(&mut layout.args),
                std::mem::take(&mut layout.parts),
            )
        };
        let arg_types_buf = std::mem::take(&mut self.state_.arg_types_);
        let stage_res: Result<(), EmitError> = (|| {
            let body = self.body();
            let raw_args = if inst.extra_count != 0 {
                let start = inst.extra_first as usize;
                &body.operands[start..start + inst.extra_count as usize]
            } else {
                &[]
            };
            let n = raw_args.len();
            let args_slice = &layout_args_buf[..n];
            let types_slice = &arg_types_buf[..n];
            let parts_slice = layout_parts_buf.as_slice();
            for (a, ((&raw_arg, &arg), &ty)) in raw_args
                .iter()
                .zip(args_slice.iter())
                .zip(types_slice.iter())
                .enumerate()
            {
                let v = self.resolve(raw_arg);
                if ty.kind() == TypeKind::I128
                    && crate::compat::cpp_try!(self.stage_wide_parts_with_parts(
                        v,
                        parts_slice,
                        &arg,
                        arg_mask,
                        late,
                        late_mask
                    ))
                {
                    continue;
                }
                let i386_pair = self.i386_pair(ty);
                let memory_value = ty.is_object()
                    || ty.kind() == TypeKind::F80
                    || ty.kind() == TypeKind::I128
                    || i386_pair;
                let src;
                let mut address = false;
                let value_type = move_type(ty);
                let mut src_type = TypeKind::Void;
                if memory_value {
                    src = crate::compat::cpp_try!(self.memory_value_operand(v, ty));
                } else if v.kind == ValueKind::Slot {
                    src = self.frame_home_operand(self.state_.slot_offset_[v.index as usize], 0);
                    // params.len() is sig.parameter_count.
                    address = params
                        .get(a)
                        .is_some_and(|param| param.metadata.pass != PPM_DIRECT);
                } else if let Some(param) = params.get(a)
                    && param.metadata.pass == PPM_BY_ADDRESS
                    && raw_arg.kind == ValueKind::Temp
                    && !body.temps[raw_arg.index as usize].r#type.is_pointer()
                {
                    let passed = &body.temps[raw_arg.index as usize];
                    let scalar = passed.r#type;
                    let bytes = (crate::compat::cpp_try!(value_bytes(scalar)) as u64 + 7) & !7u64;
                    let scalar_align = crate::compat::cpp_try!(value_align(scalar));
                    let align = if scalar_align < 8 { 8 } else { scalar_align };
                    let storage = Operand::make_frame(crate::compat::cpp_try!(
                        self.frame_alloc(if bytes == 0 { 8 } else { bytes }, align)
                    ));
                    crate::compat::cpp_try!(self.add_binding(
                        BindingKind::Temp,
                        passed.name,
                        storage.disp,
                        scalar,
                    ));
                    let from = if v.kind == ValueKind::Temp {
                        crate::compat::cpp_try!(self.temp_location_default(v.index))
                    } else {
                        crate::compat::cpp_try!(self.rm_operand(v, scalar, kNoReg))
                    };
                    if scalar.is_object() {
                        let mir = crate::compat::cpp_try!(self.emit2(
                            Op::CopyBytes,
                            TypeKind::Void,
                            storage,
                            from,
                        ));
                        mir.aux = crate::compat::cpp_try!(value_bytes(scalar));
                        mir.aux2 = crate::compat::cpp_try!(value_align(scalar));
                    } else if scalar.kind() == TypeKind::F80 {
                        crate::compat::cpp_try!(
                            self.emit2(Op::FMov, TypeKind::F80, storage, from,)
                        );
                    } else if scalar.kind() == TypeKind::I128 {
                        crate::compat::cpp_try!(self.emit2(
                            Op::Wide,
                            TypeKind::I128,
                            storage,
                            from,
                        ))
                        .sub = WideOp::Move.0;
                    } else {
                        let mut store = Move {
                            dst: storage,
                            src: from,
                            r#type: move_type(scalar),
                            ..Move::default()
                        };
                        if from.kind == OperandKind::Mem && v.kind == ValueKind::Temp {
                            let vt = body.temps[v.index as usize].r#type;
                            if crate::compat::cpp_try!(value_bytes(vt))
                                < crate::compat::cpp_try!(value_bytes(scalar))
                            {
                                store.src_type = move_type(vt);
                            }
                        }
                        crate::compat::cpp_try!(self.emit_move(store));
                    }
                    src = storage;
                    address = true;
                } else if v.kind == ValueKind::Temp {
                    let vt = self.state_.temps_[v.index as usize];
                    if vt.flags & TF_LAZY != 0 && vt.addr != kNoId {
                        let expr = self.state_.addrs_[vt.addr as usize];
                        if expr.kind == AddrKind::Temp
                            && arg.cls != ArgClass::Memory
                            && crate::compat::cpp_try!(self.temp_location_default(expr.base)).kind
                                != OperandKind::Reg
                        {
                            let reg = parts_slice[arg.first_part as usize].reg;
                            crate::compat::cpp_try!(vector::push(late, (reg, vt.addr)));
                            *late_mask |= 1u32 << reg;
                            *arg_mask |= 1u32 << reg;
                            continue;
                        }
                        src = crate::compat::cpp_try!(self.lazy_operand(
                            expr,
                            if arg.cls == ArgClass::Memory {
                                self.state_.select_scratch_
                            } else {
                                kNoReg
                            },
                            kNoReg,
                        ));
                        address = true;
                    } else {
                        src = crate::compat::cpp_try!(self.temp_location_default(v.index));
                        if src.kind == OperandKind::Mem && !memory_value {
                            src_type = move_type(body.temps[v.index as usize].r#type);
                        }
                    }
                } else {
                    src = crate::compat::cpp_try!(self.rm_operand(
                        v,
                        ty,
                        self.state_.select_scratch_
                    ));
                }
                if arg.cls == ArgClass::Memory {
                    crate::compat::cpp_try!(self.stage_stack_argument(
                        parts_slice[arg.first_part as usize],
                        ArgumentSource {
                            ty,
                            value_type,
                            src,
                            src_type,
                            address,
                            i386_pair
                        }
                    ));
                    continue;
                }
                let halved = if ty.is_object() {
                    crate::compat::cpp_try!(self.halved_eightbytes(v, inst))
                } else {
                    0
                };
                crate::compat::cpp_try!(self.stage_register_argument(
                    arg,
                    parts_slice,
                    ArgumentSource {
                        ty,
                        value_type,
                        src,
                        src_type,
                        address,
                        i386_pair
                    },
                    memory_value,
                    halved,
                    (arg_mask, narrow_mask)
                ));
            }
            crate::compat::algorithm::stable_partition(&mut self.state_.moves_, |m| {
                !(m.dst.kind == OperandKind::Reg && is_xmm(m.dst.reg))
            });
            if sret {
                let home = crate::compat::cpp_try!(self.home_of(inst.result));
                let m = Move {
                    dst: Operand::make_reg(RDI),
                    src: self.frame_home_operand(home, 0),
                    address: true,
                    ..Move::default()
                };
                *arg_mask |= 1u32 << RDI;
                crate::compat::cpp_try!(vector::push(&mut self.state_.moves_, m));
            }
            if !self.state_.i386_ && sig.boundary.arity == CAM_VARIADIC {
                let m = Move {
                    dst: Operand::make_reg(RAX),
                    src: Operand::make_imm(xmms as i64, 0),
                    ..Move::default()
                };
                crate::compat::cpp_try!(vector::push(&mut self.state_.moves_, m));
                *arg_mask |= 1u32 << RAX;
                if self.state_.eh_model_ == EhModel::Host {
                    *narrow_mask |= 1u32 << RAX;
                }
            }
            Ok(())
        })();
        self.state_.arg_types_ = arg_types_buf;
        {
            let layout = self.state_.call_layouts_.at_mut(layout_index);
            layout.args = layout_args_buf;
            layout.parts = layout_parts_buf;
        }
        stage_res
    }

    fn stage_register_argument(
        &mut self,
        arg: super::call_abi_h::ArgLayout,
        parts_slice: &[ArgPart],
        ArgumentSource {
            ty,
            value_type,
            src,
            src_type,
            address,
            i386_pair,
        }: ArgumentSource,
        memory_value: bool,
        halved: u32,
        (arg_mask, narrow_mask): (&mut u32, &mut u32),
    ) -> Result<(), EmitError> {
        if arg.part_count != 0 {
            let s = &mut *self.state_;
            let narrow = s.eh_model_ == EhModel::Host
                && !memory_value
                && !address
                && super::type_kinds_h::narrow_integer(ty.kind());
            let first = arg.first_part as usize;
            for &part in &parts_slice[first..first + arg.part_count as usize] {
                let mut m = Move {
                    dst: Operand::make_reg(part.reg),
                    r#type: if memory_value {
                        part_type(&part)
                    } else {
                        value_type
                    },
                    src_type,
                    address,
                    ..Move::default()
                };
                if part.size > 16 {
                    m.vector_load_bytes = part.size as u8;
                    m.r#type = TypeKind::V128;
                }
                if memory_value && src.kind == OperandKind::Imm {
                    let bits = if i386_pair {
                        i64::from(((src.imm as u64) >> (8 * part.offset)) as i32)
                    } else if part.offset == 0 {
                        src.imm
                    } else {
                        src.imm_high
                    };
                    m.src = Operand::make_imm(bits, 0);
                    if is_xmm(part.reg) {
                        let literal = super::lowir_instruction_h::Literal {
                            low: bits as u64,
                            high: 0,
                        };
                        m.src = Operand::make_fimm(m.r#type, &literal);
                    }
                } else if i386_pair && src.is_reg() {
                    m.src = if part.offset == 0 {
                        src
                    } else {
                        Operand::make_imm(0, 0)
                    };
                } else if memory_value {
                    m.src = src.displaced(part.offset as i32);
                    let halves = if part.size == 8
                        && part.offset % 8 == 0
                        && src.kind == OperandKind::Mem
                        && src.reg == kFrame
                    {
                        (halved >> (part.offset / 8)) & 5
                    } else {
                        0
                    };
                    if halves & 4 != 0 {
                        m.r#type = if is_xmm(part.reg) {
                            TypeKind::F32
                        } else {
                            TypeKind::U32
                        };
                    } else if halves != 0 && is_xmm(part.reg) {
                        m.r#type = TypeKind::F32;
                        crate::compat::cpp_try!(vector::push(
                            &mut s.joined_halves_,
                            (part.reg, m.src.displaced(4))
                        ));
                    }
                } else {
                    m.src = src;
                }
                *arg_mask |= 1u32 << part.reg;
                if narrow && part.reg < 16 {
                    *narrow_mask |= 1u32 << part.reg;
                }
                crate::compat::cpp_try!(vector::push(&mut s.moves_, m));
            }
        }

        Ok(())
    }

    fn stage_stack_argument(
        &mut self,
        part: ArgPart,
        ArgumentSource {
            ty,
            value_type,
            src,
            src_type,
            address,
            i386_pair,
        }: ArgumentSource,
    ) -> Result<(), EmitError> {
        let slot = Operand::make_mem(RSP, part.stack, kNoReg, 1);
        if i386_pair {
            crate::compat::cpp_try!(self.copy_i386_pair(slot, src));
        } else if ty.is_object() {
            let mir =
                crate::compat::cpp_try!(self.emit2(Op::CopyBytes, TypeKind::Void, slot, src,));
            mir.aux = part.size;
            mir.aux2 = 8;
        } else if ty.kind() == TypeKind::F80 {
            crate::compat::cpp_try!(self.emit2(Op::FMov, TypeKind::F80, slot, src,));
        } else if ty.kind() == TypeKind::I128 {
            crate::compat::cpp_try!(self.emit2(Op::Wide, TypeKind::I128, slot, src,)).sub =
                WideOp::Move.0;
        } else {
            let m = Move {
                dst: slot,
                src,
                r#type: value_type,
                src_type,
                address,
                extend_register: false,
                vector_load_bytes: 0,
            };
            if !address && (src.kind == OperandKind::Imm || src.kind == OperandKind::Symbol) {
                crate::compat::cpp_try!(vector::push(&mut self.state_.stack_constants_, m,));
            } else {
                crate::compat::cpp_try!(self.emit_move(m));
            }
        }

        Ok(())
    }
}
impl<'q> Selecting<'q> {
    fn store_call_result(
        &mut self,
        result: ArgClass,
        parts: &[ArgPart],
        home: Operand,
    ) -> Result<(), EmitError> {
        if matches!(result, ArgClass::X87 | ArgClass::X87Pair) {
            crate::compat::cpp_try!(self.emit1(Op::FStp, TypeKind::F80, home));
            if result == ArgClass::X87Pair {
                crate::compat::cpp_try!(self.emit1(Op::FStp, TypeKind::F80, home.displaced(16)));
            }
            return Ok(());
        }
        for part in parts {
            let to = home.displaced(part.offset as i32);
            if part.size > 16 {
                crate::compat::cpp_try!(self.assembly_transfer(part.reg, to, true, part.size));
            } else if is_xmm(part.reg) {
                crate::compat::cpp_try!(self.emit2(
                    Op::FMov,
                    part_type(part),
                    to,
                    Operand::make_reg(part.reg)
                ));
            } else {
                crate::compat::cpp_try!(self.emit2(
                    Op::Store,
                    TypeKind::I64,
                    to,
                    Operand::make_reg(part.reg)
                ));
            }
        }
        Ok(())
    }

    pub fn emit_call(&mut self, id: u32) -> Result<(), EmitError> {
        let body = self.body();
        let inst = &body.instructions[id as usize];
        if inst.ops[0].kind == ValueKind::Symbol && self.program().trap_function(inst.ops[0].index)
        {
            crate::compat::cpp_try!(self.emit(Op::Trap, TypeKind::Void));
            return Ok(());
        }
        let Some(sig) = self.program().call_signature(inst) else {
            return Err(crate::compat::cpp_try!(InternalError::from_cstr(
                c"indirect call without a signature",
                InternalError::kNoLocation,
            ))
            .into());
        };
        if crate::compat::cpp_try!(self.emit_unused_fixed_memcpy(inst)) {
            return Ok(());
        }
        let param_slice = if sig.parameter_count == 0 {
            &[]
        } else {
            self.program().parameter_list(sig)
        };
        crate::compat::cpp_try!(call_argument_types(
            body,
            inst,
            sig,
            param_slice,
            &mut self.state_.arg_types_,
        ));
        self.emit_with_cached_layout(PreparedCall {
            id,
            body,
            inst,
            sig,
            param_slice,
        })
    }

    pub(super) fn emit_prepared_call(
        &mut self,
        call: PreparedCall<'_>,
        layout_index: u32,
    ) -> Result<(), EmitError> {
        let PreparedCall {
            id,
            body,
            inst,
            sig,
            param_slice,
        } = call;
        let (raw_stack_bytes, stack_align, layout_result, layout_result_parts) = {
            let layout = self.state_.call_layouts_.at(layout_index);
            (
                layout.stack_bytes,
                layout.stack_align,
                layout.result,
                layout.result_parts(),
            )
        };
        let stack_alignment = u32::from(self.state_.stack_alignment_);
        let stack_bytes = raw_stack_bytes
            .wrapping_add(stack_alignment)
            .wrapping_sub(1)
            & !stack_alignment.wrapping_sub(1);
        let rsp = Operand::make_reg(RSP);
        let saved_rsp = if stack_align > 16 {
            Operand::make_frame(crate::compat::cpp_try!(self.frame_alloc(8, 8)))
        } else {
            Operand::default()
        };
        if stack_align > 16 {
            crate::compat::cpp_try!(self.emit2(Op::Store, TypeKind::I64, saved_rsp, rsp,));
        }
        if stack_bytes != 0 {
            crate::compat::cpp_try!(self.emit2(
                Op::Sub,
                TypeKind::I64,
                rsp,
                Operand::make_imm(stack_bytes as i64, 0),
            ));
        }
        if stack_align > 16 {
            crate::compat::cpp_try!(self.emit2(
                Op::And,
                TypeKind::I64,
                rsp,
                Operand::make_imm(-(stack_align as i64), 0),
            ));
        }
        self.state_.moves_.clear();
        self.state_.stack_constants_.clear();
        self.state_.joined_halves_.clear();
        let mut arg_mask = 0u32;
        let mut late = Vec::new();
        let mut late_mask = 0u32;
        let mut narrow_mask = 0u32;
        crate::compat::cpp_try!(self.stage_call_arguments(
            inst,
            sig,
            param_slice,
            layout_index,
            &mut arg_mask,
            (&mut late, &mut late_mask, &mut narrow_mask),
        ));
        let variadic = sig.boundary.arity == CAM_VARIADIC;
        let callee = self.resolve(inst.ops[0]);
        let mut cell = kNoId;
        let mut cell_offset = 0i32;
        if callee.kind == ValueKind::Symbol
            && super::lowir_program_h::is_global_kind(
                (&self.program().symbols)[callee.index as usize].kind,
            )
        {
            cell = callee.index;
        } else if callee.kind == ValueKind::Temp {
            let addr = self.state_.temps_[callee.index as usize].addr;
            if addr != kNoId {
                let expr = self.state_.addrs_[addr as usize];
                if expr.kind == AddrKind::Symbol
                    && expr.index == kNoId
                    && address_names_call_cell(self.program(), expr.base)
                {
                    cell = expr.base;
                    cell_offset = expr.disp as i32;
                }
            }
        }
        let target =
            crate::compat::cpp_try!(self.prepare_call_target(callee, cell, cell_offset, late_mask));
        let scratch_target = target.uses_reg(self.state_.emit_scratch_);
        if scratch_target && !self.state_.stack_constants_.is_empty() {
            let consts_buf = std::mem::take(&mut self.state_.stack_constants_);
            let res: Result<(), EmitError> = (|| {
                for &m in &consts_buf {
                    crate::compat::cpp_try!(self.emit_move(m));
                }
                Ok(())
            })();
            self.state_.stack_constants_ = consts_buf;
            crate::compat::cpp_try!(res);
        }
        crate::compat::cpp_try!(self.parallel_moves(None));
        for &(reg, addr) in &late {
            let expr = self.state_.addrs_[addr as usize];
            let from = crate::compat::cpp_try!(self.temp_location_default(expr.base));
            crate::compat::cpp_try!(self.load_into(reg, from, TypeKind::Ptr));
            crate::compat::cpp_try!(self.emit2(
                Op::Lea,
                TypeKind::Ptr,
                Operand::make_reg(reg),
                Operand::make_mem(reg, expr.disp as i32, kNoReg, 1),
            ));
        }
        crate::compat::cpp_try!(self.finish_call_arguments(scratch_target));
        if cell == kNoId
            && !variadic
            && crate::compat::cpp_try!(self.emit_fixed_memcpy(inst, callee, sig, layout_index))
        {
            return Ok(());
        }
        if self.state_.eh_model_ == EhModel::Course
            && callee.kind == ValueKind::Symbol
            && cell == kNoId
            && !variadic
            && inst.extra_count == 3
            && let [p0, p1, p2] = param_slice
            && p0.r#type.is_pointer()
            && p1.r#type.is_pointer()
            && p2.r#type.kind() == TypeKind::I64
            && p0.metadata.pass == PPM_DIRECT
            && p1.metadata.pass == PPM_DIRECT
            && p2.metadata.pass == PPM_DIRECT
            && sig.result.is_pointer()
            && (inst.result == kNoId || {
                let t = self.state_.temps_[inst.result as usize];
                t.flags & TF_DEAD != 0 || t.uses == 0
            })
            && self.program().builtin_memcpy(callee.index)
        {
            crate::compat::cpp_try!(self.emit(Op::CopyBytes, TypeKind::Void)).flags =
                MF_COPY_DYNAMIC.0;
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.stats().dynamic_copies = self.stats().dynamic_copies.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.stats().dynamic_copies.pre_increment();
            }
            return Ok(());
        }
        let program = self.program();
        let tail = inst.sub == super::lowir_instruction_h::kTailCall;
        if tail && (stack_bytes != 0 || variadic) {
            return Err(crate::compat::cpp_try!(InternalError::from_cstr(
                c"required tail call uses a stack argument",
                InternalError::kNoLocation,
            ))
            .into());
        }
        let host_eh = self.state_.eh_model_ == EhModel::Host;
        let eh_site = if host_eh {
            self.state_.eh_.eh_sites_[id as usize]
        } else {
            0
        };
        let call_index = self.output().insts.len();
        let call = crate::compat::cpp_try!(self.emit1(
            if tail { Op::TailJump } else { Op::Call },
            TypeKind::Void,
            target,
        ));
        call.aux = arg_mask;
        call.sub = pack_narrow_arguments(narrow_mask);
        call.aux2 = raw_stack_bytes;
        call.flags |= boundary_flags(sig) | cold_call_flags(program, &callee, cell);
        let not_noreturn = call.flags & MF_NORETURN.0 == 0;
        if host_eh {
            call.eh = eh_site;
        }
        if self.state_.level_ >= 1
            && self.state_.eh_model_ == EhModel::Course
            && self.state_.sse2_
            && cell == kNoId
            && callee.kind == ValueKind::Symbol
            && !variadic
            && inst.extra_count == 1
            && let [p0] = param_slice
            && p0.r#type.is_pointer()
            && p0.metadata.pass == PPM_DIRECT
            && sig.result.kind() == TypeKind::I64
            && not_noreturn
            && raw_stack_bytes == 0
            && program.strlen_function(callee.index)
            && super::machine_builtin_contract_h::valid_builtin_boundary(
                sig,
                param_slice,
                inst.extra_count,
                super::lowir_model_h::storage_bytes(program.pointer_type()) as u32,
                super::machine_builtin_contract_h::BuiltinContract::StringLength,
            )
        {
            (&mut self.out().insts)[call_index].flags |= MF_STRLEN_PREFIX.0;
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.stats().strlen_prefixes = self.stats().strlen_prefixes.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.stats().strlen_prefixes.pre_increment();
            }
        }
        if stack_align > 16 {
            crate::compat::cpp_try!(self.emit2(Op::Load, TypeKind::I64, rsp, saved_rsp,));
        } else if stack_bytes != 0 {
            crate::compat::cpp_try!(self.emit2(
                Op::Add,
                TypeKind::I64,
                rsp,
                Operand::make_imm(stack_bytes as i64, 0),
            ));
        }
        self.receive_call_result(
            inst,
            id,
            body,
            layout_index,
            (layout_result, layout_result_parts),
            arg_mask,
        )
    }

    fn receive_call_result(
        &mut self,
        inst: &Instruction,
        id: u32,
        body: &FunctionBody,
        layout_index: u32,
        (layout_result, layout_result_parts): (ArgClass, u32),
        arg_mask: u32,
    ) -> Result<(), EmitError> {
        if crate::compat::cpp_try!(self.receive_incoming_words(inst, layout_index)) {
            return Ok(());
        }
        let result_temp = (inst.result != kNoId).then(|| self.state_.temps_[inst.result as usize]);
        let Some(t) = result_temp.filter(|t| t.flags & TF_DEAD == 0 && t.uses != 0) else {
            if layout_result == ArgClass::X87 || layout_result == ArgClass::X87Pair {
                crate::compat::cpp_try!(self.emit(Op::FStp, TypeKind::F80));
            }
            if layout_result == ArgClass::X87Pair {
                crate::compat::cpp_try!(self.emit(Op::FStp, TypeKind::F80));
            }
            return Ok(());
        };
        let kind = inst.r#type.kind();
        if layout_result == ArgClass::Memory {
            return Ok(());
        }
        if t.cls == VClass::Memory {
            // The call classifier initializes this prefix of the stable layout.
            let mut parts_buf = [ArgPart {
                reg: 0,
                stack: 0,
                offset: 0,
                size: 0,
            }; 2];
            let parts_len = {
                let slice = self
                    .state_
                    .call_layouts_
                    .at(layout_index)
                    .result_parts_slice();
                let len = slice.len();
                parts_buf[..len].copy_from_slice(slice);
                len
            };
            let parts = &parts_buf[..parts_len];
            let copy = if t.uses == 1 && t.user != kNoId {
                Some(&body.instructions[t.user as usize])
            } else {
                None
            };
            let mut adjacent = copy.is_some()
                && self.state_.inst_block_[t.user as usize] == self.state_.block_
                && self.state_.pos_[t.user as usize] > self.state_.pos_[id as usize];
            if adjacent {
                IndexSpace::with2(
                    body.instructions.len(),
                    self.state_.temps_.len(),
                    |insts, temps| {
                        let body_insts = insts.slice(&body.instructions);
                        let temp_info = temps.slice(&self.state_.temps_);
                        let mut i = inst.next;
                        while adjacent && i != t.user {
                            let Some(cur) = insts.next_link(i) else {
                                adjacent = false;
                                break;
                            };
                            let cur_inst = &body_insts[cur];
                            adjacent = (cur_inst.op == Opcode::Addr
                                || cur_inst.op == Opcode::Index)
                                && temp_info[temps.expect(cur_inst.result)].flags
                                    & (TF_LAZY | TF_DEAD)
                                    != 0;
                            // The source update reads next even when this round rejects.
                            i = cur_inst.next;
                        }
                    },
                );
            }
            if adjacent
                && let Some(copy) = copy
                && copy.op == Opcode::CopyObject
                && self.resolve(copy.ops[0]) == Value::temp(inst.result)
                && copy.immediate as u64 == crate::compat::cpp_try!(value_bytes(inst.r#type)) as u64
                && crate::compat::cpp_try!(value_bytes(inst.r#type))
                    == 8u32.wrapping_mul(layout_result_parts)
                && layout_result != ArgClass::X87
                && layout_result != ArgClass::X87Pair
                && self.resolve(copy.ops[1]) != Value::temp(inst.result)
            {
                crate::compat::cpp_try!(self.release_dying(self.state_.position_));
                self.retire_dying();
                let dst = crate::compat::cpp_try!(
                    self.address_operand(copy.ops[1], self.state_.select_scratch_)
                );
                if dst.kind == OperandKind::Mem {
                    crate::compat::cpp_try!(self.store_call_result(layout_result, parts, dst));
                    self.state_.temps_[inst.result as usize].flags |= TF_STORED;
                    return Ok(());
                }
            }
            let home = crate::compat::cpp_try!(self.memory_result(inst));
            crate::compat::cpp_try!(self.store_call_result(layout_result, parts, home));
            return Ok(());
        }
        if t.cls == VClass::Xmm {
            let d = crate::compat::cpp_try!(self.result_reg(inst, XMM0, kNoReg, 0));
            crate::compat::cpp_try!(self.load_into(d, Operand::make_reg(XMM0), kind));
            crate::compat::cpp_try!(self.finish_result(inst, d));
            return Ok(());
        }
        let general =
            ((1u32 << R8) | (1u32 << R9) | (1u32 << RDI) | (1u32 << RSI)) & !self.state_.excluded_;
        let caller_saved = self.state_.caller_saved_gprs_ & self.state_.allocatable_gprs_;
        if t.greg == kNoReg
            && t.flags & TF_GLOBAL == 0
            && t.forbid & caller_saved != caller_saved
            && general & !arg_mask == 0
            && t.uses == 1
            && t.user != kNoId
            && body.instructions[t.user as usize].op == Opcode::Binary
        {
            crate::compat::cpp_try!(self.normalize(RAX, kind));
            self.state_.temps_[inst.result as usize].flags |= TF_HOMED;
            crate::compat::cpp_try!(self.finish_result(inst, RAX));
            return Ok(());
        }
        let mut terminal = false;
        if t.uses == 1
            && t.user != kNoId
            && self.state_.inst_block_[t.user as usize] == self.state_.block_
            && self.state_.pos_[t.user as usize] == self.state_.position_.wrapping_add(1)
        {
            let user = &body.instructions[t.user as usize];
            let this_value = Value::temp(inst.result);
            let stored = user.op == Opcode::Store
                && user.r#type == inst.r#type
                && self.resolve(user.ops[0]) == this_value
                && self.resolve(user.ops[1]) != this_value;
            terminal = stored || (user.op == Opcode::Return && user.r#type == inst.r#type);
        }
        let d = crate::compat::cpp_try!(self.result_reg(inst, RAX, kNoReg, 0));
        crate::compat::cpp_try!(self.load_into(d, Operand::make_reg(RAX), TypeKind::I64));
        let mut byte_tested = false;
        if register_bytes(kind) == 1
            && t.uses == 1
            && t.user != kNoId
            && t.flags & (TF_GLOBAL | TF_HOMED) == 0
            && d != self.state_.select_scratch_
            && d != self.state_.emit_scratch_
        {
            let user = &body.instructions[t.user as usize];
            byte_tested = (user.op == Opcode::Branch
                && (self.state_.level_ >= 1
                    || register_bytes(self.type_of(user.ops[0]).kind()) == 1))
                || (user.op == Opcode::Compare && register_bytes(user.r#type.kind()) == 1);
        }
        if !terminal
            && !byte_tested
            && !(self.state_.level_ >= 1 && self.state_.byte_only_[inst.result as usize] != 0)
        {
            crate::compat::cpp_try!(self.normalize_result(inst, d, kind));
        }
        crate::compat::cpp_try!(self.finish_result(inst, d));
        Ok(())
    }

    fn prepare_call_target(
        &mut self,
        callee: Value,
        cell: u32,
        cell_offset: i32,
        late_mask: u32,
    ) -> Result<Operand, EmitError> {
        let mut target;
        if cell != kNoId && self.symbol_access(cell) != SymbolAccess::Direct {
            let m = Move {
                dst: Operand::make_reg(self.state_.emit_scratch_),
                src: self.symbol_operand(cell, cell_offset),
                ..Move::default()
            };
            crate::compat::cpp_try!(vector::push(&mut self.state_.moves_, m));
            target = Operand::make_mem(self.state_.emit_scratch_, 0, kNoReg, 1);
        } else if cell != kNoId {
            target = Operand::make_symbol_mem(cell, cell_offset);
        } else if callee.kind == ValueKind::Symbol {
            target = Operand::make_symbol(callee.index, 0);
        } else {
            target = crate::compat::cpp_try!(self.rm_operand(
                callee,
                Type::scalar(TypeKind::Ptr),
                self.state_.select_scratch_,
            ));
            let mut overwritten = false;
            for m in &self.state_.moves_ {
                if target.uses_reg(m.dst.reg) {
                    overwritten = true;
                }
            }
            for r in 0..16 {
                if late_mask & (1u32 << r) != 0 && target.uses_reg(r) {
                    overwritten = true;
                }
            }
            if target.kind == OperandKind::Imm || target.kind == OperandKind::Symbol || overwritten
            {
                let m = Move {
                    dst: Operand::make_reg(self.state_.emit_scratch_),
                    src: target,
                    ..Move::default()
                };
                crate::compat::cpp_try!(vector::push(&mut self.state_.moves_, m));
                target = Operand::make_reg(self.state_.emit_scratch_);
            }
        }

        Ok(target)
    }

    pub fn emit_return(&mut self, inst: &Instruction) -> Result<(), EmitError> {
        let out = self.output();
        if let Some(last_block) = out.blocks.last()
            && out.insts.len() > last_block.first as usize
            && let Some(last_inst) = out.insts.last()
            && last_inst.opcode() == Op::TailJump
        {
            return Ok(());
        }
        let ty = inst.r#type;
        let kind = ty.kind();
        if ty.is_void() {
            crate::compat::cpp_try!(self.emit(Op::Ret, TypeKind::Void));
            return Ok(());
        }
        let v = self.resolve(inst.ops[0]);
        let body = self.body();
        if v.kind == ValueKind::Temp
            && ty.is_float()
            && body.temps[v.index as usize].r#type.is_float()
            && body.temps[v.index as usize].r#type.kind() != kind
        {
            let from = body.temps[v.index as usize].r#type.kind();
            let conv = if float_rank(kind) > float_rank(from) {
                ConvKind::FPExt
            } else {
                ConvKind::FPTrunc
            };
            self.state_.needs_scratch_area_ = true;
            if kind == TypeKind::F80 {
                let home = Operand::make_frame(crate::compat::cpp_try!(self.frame_alloc(16, 16)));
                let src = crate::compat::cpp_try!(self.temp_location_default(v.index));
                let mir = crate::compat::cpp_try!(self.emit2(Op::Convert, from, home, src));
                mir.type2 = kind;
                mir.sub = conv.0;
                crate::compat::cpp_try!(self.emit1(Op::FRet, kind, home));
                return Ok(());
            }
            let src = crate::compat::cpp_try!(self.temp_location_default(v.index));
            let mir = crate::compat::cpp_try!(self.emit2(
                Op::Convert,
                from,
                Operand::make_reg(XMM0),
                src,
            ));
            mir.type2 = kind;
            mir.sub = conv.0;
            crate::compat::cpp_try!(self.emit1(Op::Ret, kind, Operand::make_reg(XMM0),));
            return Ok(());
        }
        if kind == TypeKind::F80 {
            let src = crate::compat::cpp_try!(self.rm_operand(v, ty, self.state_.select_scratch_));
            crate::compat::cpp_try!(self.emit1(Op::FRet, kind, src));
            return Ok(());
        }
        if self.i386_pair(ty) {
            let src = crate::compat::cpp_try!(self.memory_value_operand(v, ty));
            let low = Operand::make_reg(RAX);
            let high = Operand::make_reg(RDX);
            if src.is_mem() {
                crate::compat::cpp_try!(self.emit2(Op::Load, TypeKind::I32, low, src));
                crate::compat::cpp_try!(self.emit2(
                    Op::Load,
                    TypeKind::I32,
                    high,
                    src.displaced(4)
                ));
            } else {
                crate::compat::cpp_try!(self.load_into(RAX, src, TypeKind::I32));
                let upper = if src.is_imm() {
                    (src.imm as u64) >> 32
                } else {
                    0
                };
                crate::compat::cpp_try!(self.load_into(
                    RDX,
                    Operand::make_imm(i64::from(upper as i32), 0),
                    TypeKind::I32
                ));
            }
            crate::compat::cpp_try!(self.emit(Op::Ret, TypeKind::Void));
            return Ok(());
        }
        if kind == TypeKind::I128 && crate::compat::cpp_try!(self.return_wide_parts(v)) {
            return Ok(());
        }
        if ty.is_object() || kind == TypeKind::I128 {
            let src = crate::compat::cpp_try!(self.memory_value_operand(v, ty));
            let bytes = crate::compat::cpp_try!(value_bytes(ty));
            let layout = &self.state_.entry_layout_;
            if layout.result == ArgClass::Mixed
                && layout.result_parts() == 1
                && layout.result_parts_slice()[0].size > 16
            {
                crate::compat::cpp_try!(self.assembly_transfer(XMM0, src, false, bytes));
                return self.emit(Op::Ret, TypeKind::Void).map(|_| ());
            }
            if ty.is_object() && self.state_.entry_layout_.result == ArgClass::X87Pair {
                crate::compat::cpp_try!(self.emit2(
                    Op::FRet,
                    TypeKind::F80,
                    src,
                    src.displaced(16),
                ));
                return Ok(());
            }
            if bytes > 16
                || (ty.is_object() && self.state_.entry_layout_.result == ArgClass::Memory)
            {
                crate::compat::cpp_try!(self.emit2(
                    Op::Load,
                    TypeKind::Ptr,
                    Operand::make_reg(RAX),
                    Operand::make_frame(self.state_.sret_home_),
                ));
                let copy = crate::compat::cpp_try!(self.emit2(
                    Op::CopyBytes,
                    TypeKind::Void,
                    Operand::make_reg(RAX),
                    src,
                ));
                copy.aux = bytes;
                copy.aux2 = crate::compat::cpp_try!(value_align(ty));
                crate::compat::cpp_try!(self.emit1(
                    Op::Ret,
                    TypeKind::Void,
                    Operand::make_reg(RAX),
                ));
                return Ok(());
            }
            if ty.is_object() && self.state_.entry_layout_.result == ArgClass::X87 {
                if src.kind == OperandKind::Imm {
                    let literal = super::lowir_instruction_h::Literal {
                        low: src.imm as u64,
                        high: src.imm_high as u64,
                    };
                    crate::compat::cpp_try!(self.emit1(
                        Op::FRet,
                        TypeKind::F80,
                        Operand::make_fimm(TypeKind::F80, &literal),
                    ));
                } else {
                    crate::compat::cpp_try!(self.emit1(Op::FRet, TypeKind::F80, src));
                }
                return Ok(());
            }
            if ty.is_object() && self.state_.entry_layout_.result == ArgClass::Mixed {
                let halved = if src.kind == OperandKind::Mem {
                    crate::compat::cpp_try!(self.halved_eightbytes(v, inst))
                } else {
                    0
                };
                crate::compat::cpp_try!(self.emit_mixed_return_parts(src, halved, bytes));
                crate::compat::cpp_try!(self.emit(Op::Ret, TypeKind::Void));
                return Ok(());
            }
            if src.kind == OperandKind::Imm {
                crate::compat::cpp_try!(self.emit2(
                    Op::Mov,
                    TypeKind::Void,
                    Operand::make_reg(RAX),
                    Operand::make_imm(src.imm, 0),
                ));
                crate::compat::cpp_try!(self.emit2(
                    Op::Mov,
                    TypeKind::Void,
                    Operand::make_reg(RDX),
                    Operand::make_imm(src.imm_high, 0),
                ));
            } else {
                crate::compat::cpp_try!(self.emit2(
                    Op::Load,
                    TypeKind::I64,
                    Operand::make_reg(RAX),
                    src,
                ));
                if bytes > 8 {
                    crate::compat::cpp_try!(self.emit2(
                        Op::Load,
                        TypeKind::I64,
                        Operand::make_reg(RDX),
                        src.displaced(8),
                    ));
                }
            }
            crate::compat::cpp_try!(self.emit(Op::Ret, TypeKind::Void));
            return Ok(());
        }
        let src = crate::compat::cpp_try!(self.rm_operand(v, ty, self.state_.select_scratch_));
        if ty.is_float() || ty.is_vector() {
            if src.kind == OperandKind::Reg {
                crate::compat::cpp_try!(self.emit1(Op::Ret, kind, src));
                return Ok(());
            }
            crate::compat::cpp_try!(self.load_into(XMM0, src, kind));
            crate::compat::cpp_try!(self.emit1(Op::Ret, kind, Operand::make_reg(XMM0),));
            return Ok(());
        }
        let from = if v.kind == ValueKind::Temp {
            register_bytes(body.temps[v.index as usize].r#type.kind())
        } else {
            0
        };
        if self.state_.level_ >= 1
            && src.kind == OperandKind::Reg
            && v.kind == ValueKind::Temp
            && narrow_integer(kind)
            && (from < register_bytes(kind)
                || (kind == TypeKind::I1 && from != register_bytes(kind)))
            && (v.index as usize >= self.state_.fits_.len()
                || self.state_.fits_[v.index as usize] as u32 > canonical_bits(kind))
        {
            crate::compat::cpp_try!(self.load_into(RAX, src, TypeKind::I64));
            crate::compat::cpp_try!(self.normalize(RAX, kind));
            crate::compat::cpp_try!(self.emit1(Op::Ret, kind, Operand::make_reg(RAX)));
            return Ok(());
        }
        if src.kind == OperandKind::Reg {
            crate::compat::cpp_try!(self.emit1(Op::Ret, kind, src));
            return Ok(());
        }
        if src.kind == OperandKind::Mem {
            crate::compat::cpp_try!(self.emit2(
                Op::Load,
                move_type(ty),
                Operand::make_reg(RAX),
                src,
            ));
        } else {
            crate::compat::cpp_try!(self.load_into(RAX, src, TypeKind::I64));
        }
        crate::compat::cpp_try!(self.emit1(Op::Ret, kind, Operand::make_reg(RAX)));
        Ok(())
    }

    fn emit_mixed_return_parts(
        &mut self,
        src: Operand,
        halved: u32,
        bytes: u32,
    ) -> Result<(), EmitError> {
        let mut held = [[kNoReg; 2]; 2];
        let mut k = 0;
        while k < self.state_.entry_layout_.result_parts()
            && k < 2
            && self.state_.level_ >= 1
            && src.kind == OperandKind::Mem
        {
            let part = self.state_.entry_layout_.result_parts_slice()[k as usize];
            let from = src.displaced(part.offset as i32);
            let state = if part.offset.is_multiple_of(8) && part.size == 8 {
                (halved >> (part.offset / 8)) & 5
            } else {
                0
            };
            if is_xmm(part.reg) && state & 4 == 0 && part.size <= 8 {
                held[k as usize][0] =
                    self.stored_xmm(&from, if state != 0 || part.size <= 4 { 4 } else { 8 });
                held[k as usize][1] = if state != 0 {
                    self.stored_xmm(&from.displaced(4), 4)
                } else {
                    held[k as usize][0]
                };
                for before in 0..k {
                    let reg = self.state_.entry_layout_.result_parts_slice()[before as usize].reg;
                    if held[k as usize][0] == reg || held[k as usize][1] == reg {
                        held[k as usize][0] = kNoReg;
                    }
                }
                if held[k as usize][0] == kNoReg || held[k as usize][1] == kNoReg {
                    held[k as usize] = [kNoReg; 2];
                }
            }
            k += 1;
        }
        for k in 0..self.state_.entry_layout_.result_parts() {
            let part = self.state_.entry_layout_.result_parts_slice()[k as usize];
            let to = Operand::make_reg(part.reg);
            let from = if src.kind == OperandKind::Mem {
                src.displaced(part.offset as i32)
            } else {
                src
            };
            let halves = part.offset.is_multiple_of(8)
                && part.size == 8
                && (halved >> (part.offset / 8)) & 1 != 0;
            let upper_zero = halves && (halved >> (part.offset / 8)) & 4 != 0;
            if upper_zero {
                crate::compat::cpp_try!(self.emit2(
                    if is_xmm(part.reg) { Op::FMov } else { Op::Load },
                    if is_xmm(part.reg) {
                        TypeKind::F32
                    } else {
                        TypeKind::U32
                    },
                    to,
                    from
                ));
            } else if k < 2 && held[k as usize][0] != kNoReg {
                let mut upper = held[k as usize][1];
                if halves && upper == part.reg && held[k as usize][0] != part.reg {
                    crate::compat::cpp_try!(self.emit2(
                        Op::FMov,
                        TypeKind::F32,
                        Operand::make_reg(XMM15),
                        Operand::make_reg(upper)
                    ));
                    upper = XMM15;
                }
                if held[k as usize][0] != part.reg {
                    crate::compat::cpp_try!(self.emit2(
                        Op::FMov,
                        if halves {
                            TypeKind::F32
                        } else {
                            part_type(&part)
                        },
                        to,
                        Operand::make_reg(held[k as usize][0])
                    ));
                }
                if halves {
                    crate::compat::cpp_try!(self.emit3(
                        Op::Vector,
                        TypeKind::V128,
                        to,
                        to,
                        Operand::make_reg(upper)
                    ))
                    .sub = super::lowir_types_h::VectorOp::Unpcklps.0;
                }
            } else if halves && is_xmm(part.reg) {
                crate::compat::cpp_try!(self.emit2(Op::FMov, TypeKind::F32, to, from));
                crate::compat::cpp_try!(self.emit2(
                    Op::FMov,
                    TypeKind::F32,
                    Operand::make_reg(XMM15),
                    from.displaced(4)
                ));
                crate::compat::cpp_try!(self.emit3(
                    Op::Vector,
                    TypeKind::V128,
                    to,
                    to,
                    Operand::make_reg(XMM15)
                ))
                .sub = super::lowir_types_h::VectorOp::Unpcklps.0;
            } else if src.kind == OperandKind::Imm {
                let literal = super::lowir_instruction_h::Literal {
                    low: if part.offset == 0 {
                        src.imm as u64
                    } else {
                        src.imm_high as u64
                    },
                    high: 0,
                };
                if is_xmm(part.reg) {
                    crate::compat::cpp_try!(self.emit2(
                        Op::FMov,
                        part_type(&part),
                        to,
                        Operand::make_fimm(part_type(&part), &literal)
                    ));
                } else {
                    crate::compat::cpp_try!(self.emit2(
                        Op::Mov,
                        TypeKind::Void,
                        to,
                        Operand::make_imm(literal.low as i64, 0)
                    ));
                }
            } else if is_xmm(part.reg) {
                crate::compat::cpp_try!(self.emit2(
                    Op::FMov,
                    part_type(&part),
                    to,
                    src.displaced(part.offset as i32)
                ));
            } else {
                let remaining = bytes.wrapping_sub(part.offset);
                let width = if self.state_.level_ < 1 || remaining > 4 {
                    TypeKind::I64
                } else if remaining == 1 {
                    TypeKind::U8
                } else if remaining == 2 {
                    TypeKind::U16
                } else {
                    TypeKind::U32
                };
                crate::compat::cpp_try!(self.emit2(
                    Op::Load,
                    width,
                    to,
                    src.displaced(part.offset as i32)
                ));
            }
        }

        Ok(())
    }

    pub fn emit_va_start(&mut self, inst: &Instruction) -> Result<(), EmitError> {
        {
            if !self.output().variadic {
                return Err(crate::compat::cpp_try!(InternalError::from_cstr(
                    c"va_start outside a variadic function",
                    InternalError::kNoLocation,
                ))
                .into());
            }
            let list = crate::compat::cpp_try!(
                self.address_operand(inst.ops[0], self.state_.select_scratch_)
            );
            if self.state_.i386_ {
                let cursor = Operand::make_reg(self.state_.emit_scratch_);
                crate::compat::cpp_try!(self.emit2(
                    Op::Lea,
                    TypeKind::Ptr,
                    cursor,
                    Operand::make_frame(8u32.wrapping_add(self.state_.named_stack_) as i32),
                ));
                crate::compat::cpp_try!(self.emit2(Op::Store, TypeKind::Ptr, list, cursor));
                return Ok(());
            }
            let area = self.state_.va_save_area_;
            let gprs = self.state_.named_gprs_;
            let xmms = self.state_.named_xmms_;
            let stack = self.state_.named_stack_;
            let mir = crate::compat::cpp_try!(self.emit2(
                Op::VaStart,
                TypeKind::Void,
                list,
                Operand::make_frame(area),
            ));
            mir.aux =
                8u32.wrapping_mul(gprs) | (48u32.wrapping_add(16u32.wrapping_mul(xmms)) << 16);
            mir.aux2 = 16u32.wrapping_add(stack);
            Ok(())
        }
    }
    pub fn emit_va_arg_object(
        &mut self,
        inst: &Instruction,
        mut classes: u8,
        list: Operand,
    ) -> Result<(), EmitError> {
        {
            let ty = inst.r#type;
            let bytes = crate::compat::cpp_try!(value_bytes(ty));
            let mut align = crate::compat::cpp_try!(value_align(ty));
            if ty.kind() == TypeKind::F80 {
                classes = OC_STATED.0 | OC_X87.0;
            } else if ty.kind() == TypeKind::I128 && classes != 0 {
                align = 8;
            }
            if classes == 0 {
                classes = if bytes > 16 {
                    OC_STATED.0 | OC_MEMORY.0
                } else {
                    OC_STATED.0
                        | EB_INTEGER.0
                        | if bytes > 8 {
                            EB_INTEGER.0 << 2
                        } else {
                            EB_NONE.0
                        }
                };
            }
            if bytes > 16 || classes & (OC_MEMORY.0 | OC_X87.0 | OC_COMPLEX_X87.0) != 0 {
                classes = OC_STATED.0 | OC_MEMORY.0;
            }
            let home = crate::compat::cpp_try!(self.memory_result(inst));
            let mir = crate::compat::cpp_try!(self.emit2(Op::VaArg, TypeKind::Obj, home, list));
            mir.sub = classes;
            mir.aux = bytes;
            mir.aux2 = if align < 8 { 8 } else { align };
            Ok(())
        }
    }
}

impl<'q> Selecting<'q> {
    pub fn wide_parts(&self, v: Value) -> Option<WordPair> {
        if self.state_.wide_parts_.is_empty() {
            return None;
        }
        let v = self.resolve(v);
        if v.kind != ValueKind::Temp
            || v.index as usize >= self.state_.wide_parts_.len()
            || self.state_.wide_parts_[v.index as usize].lo.kind == ValueKind::None
        {
            return None;
        }
        Some(self.state_.wide_parts_[v.index as usize])
    }

    pub fn find_wide_parts(&mut self) -> Result<(), EmitError> {
        {
            if self.state_.level_ < 1 {
                return Ok(());
            }
            let body = self.body();
            let mut any = false;
            self.for_each_inst(|_, id, _| {
                let inst = &body.instructions[id as usize];
                any = any
                    || (inst.result != kNoId
                        && ((inst.r#type.kind() == TypeKind::I128
                            && (inst.op == Opcode::Convert
                                || inst.op == Opcode::Binary
                                || inst.op == Opcode::Copy))
                            || (inst.op == Opcode::Convert
                                && inst.r#type.kind() == TypeKind::I64
                                && super::lowir_instruction_h::convert_source_type(inst).kind()
                                    == TypeKind::I128)));
                Ok::<_, EmitError>(())
            })?;
            if !any {
                return Ok(());
            }
            vector::assign(
                &mut self.state_.wide_parts_,
                body.temps.len(),
                WordPair::default(),
            )?;
            self.find_incoming_words()?;
            let word = |this: &mut Self, n: u64| {
                this.add_literal(super::lowir_instruction_h::Literal {
                    low: n,
                    high: if n >> 63 != 0 { u64::MAX } else { 0 },
                })
            };
            let zero = word(self, 0)?;
            let get = |this: &mut Self, v: Value| -> Result<WordPair, EmitError> {
                let v = this.resolve(v);
                if v.kind == ValueKind::Integer {
                    let bits = this.literal(v);
                    return Ok(WordPair {
                        lo: word(this, bits.low)?,
                        hi: word(this, bits.high)?,
                    });
                }
                Ok(if v.kind == ValueKind::Temp {
                    this.state_.wide_parts_[v.index as usize]
                } else {
                    WordPair::default()
                })
            };
            let is_zero =
                |this: &Self, v: Value| v.kind == ValueKind::Integer && this.literal(v).low == 0;
            let combine = |this: &mut Self, a: Value, b: Value| -> Result<Value, EmitError> {
                if a == b || is_zero(this, b) {
                    return Ok(a);
                }
                if is_zero(this, a) {
                    return Ok(b);
                }
                if a.kind == ValueKind::Integer && b.kind == ValueKind::Integer {
                    return Ok(word(this, this.literal(a).low | this.literal(b).low)?);
                }
                Ok(Value::none())
            };
            self.for_each_inst(|this, id, _| {
                let inst = &body.instructions[id as usize];
                if inst.result == kNoId
                    || inst.r#type.kind() != TypeKind::I128
                    || this.state_.marks_[id as usize] & IM_DEAD != 0
                {
                    return Ok::<_, EmitError>(());
                }
                let mut out = WordPair::default();
                if inst.op == Opcode::Copy {
                    out = get(this, inst.ops[0])?;
                } else if inst.op == Opcode::Convert
                    && ConvertOp(inst.sub) == ConvertOp::ZExt
                    && super::lowir_instruction_h::convert_source_type(inst).kind() == TypeKind::I64
                {
                    out = WordPair {
                        lo: this.resolve(inst.ops[0]),
                        hi: zero,
                    };
                } else if inst.op == Opcode::Binary {
                    let a = get(this, inst.ops[0])?;
                    let op = BinaryOp(inst.sub);
                    let shift = this.resolve(inst.ops[1]);
                    if a.lo.kind != ValueKind::None
                        && shift.kind == ValueKind::Integer
                        && this.literal(shift).low == 64
                        && this.literal(shift).high == 0
                    {
                        if op == BinaryOp::Shl {
                            out = WordPair { lo: zero, hi: a.lo };
                        } else if op == BinaryOp::UShr {
                            out = WordPair { lo: a.hi, hi: zero };
                        }
                    }
                    if op == BinaryOp::Or {
                        let b = get(this, inst.ops[1])?;
                        if a.lo.kind != ValueKind::None && b.lo.kind != ValueKind::None {
                            out = WordPair {
                                lo: combine(this, a.lo, b.lo)?,
                                hi: combine(this, a.hi, b.hi)?,
                            };
                            if out.lo.kind == ValueKind::None || out.hi.kind == ValueKind::None {
                                out = WordPair::default();
                            }
                        }
                    }
                }
                if this.state_.incoming_words_.is_empty()
                    || (this.state_.incoming_words_[inst.result as usize].lo.kind
                        == ValueKind::None
                        && this.state_.incoming_words_[inst.result as usize].hi.kind
                            == ValueKind::None)
                {
                    this.state_.wide_parts_[inst.result as usize] = out;
                }
                Ok(())
            })?;
            Ok(())
        }
    }

    pub fn wide_word_move(&mut self, value: Value, dst: Operand) -> Result<Move, EmitError> {
        {
            let value = self.resolve(value);
            let mut m = Move {
                dst,
                r#type: TypeKind::I64,
                ..Move::default()
            };
            if value.kind == ValueKind::Temp {
                let t = self.state_.temps_[value.index as usize];
                if t.flags & TF_LAZY != 0 && t.addr != kNoId {
                    m.src = self.lazy_operand(
                        self.state_.addrs_[t.addr as usize],
                        if dst.kind == OperandKind::Mem {
                            self.state_.emit_scratch_
                        } else {
                            kNoReg
                        },
                        kNoReg,
                    )?;
                    m.address = true;
                } else {
                    m.src = self.temp_location_default(value.index)?;
                    if m.src.kind == OperandKind::Mem {
                        m.src_type = self.type_of(value).kind();
                    }
                    if m.src.kind == OperandKind::Reg
                        && self.type_of(value).is_integer()
                        && value_bytes(self.type_of(value))? < 8
                    {
                        m.src_type = self.type_of(value).kind();
                        m.extend_register = true;
                    }
                }
            } else {
                m.src = self.rm_operand(value, Type::scalar(TypeKind::I64), kNoReg)?;
            }
            Ok(m)
        }
    }

    fn stage_wide_parts_with_parts(
        &mut self,
        value: Value,
        layout_parts: &[ArgPart],
        arg: &super::call_abi_h::ArgLayout,
        mask: &mut u32,
        late: &mut Vec<(Reg, u32)>,
        late_mask: &mut u32,
    ) -> Result<bool, EmitError> {
        let Some(parts) = self.wide_parts(value) else {
            return Ok(false);
        };
        let values = [parts.lo, parts.hi];
        if arg.cls == ArgClass::Memory {
            let part = layout_parts[arg.first_part as usize];
            for (k, &val) in values.iter().enumerate() {
                let m = self.wide_word_move(
                    val,
                    Operand::make_mem(RSP, part.stack.wrapping_add(8 * k as i32), kNoReg, 1),
                )?;
                if !m.address
                    && (m.src.kind == OperandKind::Imm || m.src.kind == OperandKind::Symbol)
                {
                    vector::push(&mut self.state_.stack_constants_, m)?;
                } else {
                    self.emit_move(m)?;
                }
            }
        } else if arg.part_count != 0 {
            let first = arg.first_part as usize;
            for &part in &layout_parts[first..first + arg.part_count as usize] {
                let word = self.resolve(values[part.offset as usize / 8]);
                let mut deferred = false;
                if word.kind == ValueKind::Temp {
                    let wt = self.state_.temps_[word.index as usize];
                    if wt.flags & TF_LAZY != 0 && wt.addr != kNoId {
                        let expr = self.state_.addrs_[wt.addr as usize];
                        if expr.kind == AddrKind::Temp
                            && self
                                .temp_location(expr.base, self.state_.select_scratch_)?
                                .kind
                                != OperandKind::Reg
                        {
                            vector::push(late, (part.reg, wt.addr))?;
                            *late_mask |= 1u32 << part.reg;
                            deferred = true;
                        }
                    }
                }
                if !deferred {
                    let m = self.wide_word_move(word, Operand::make_reg(part.reg))?;
                    vector::push(&mut self.state_.moves_, m)?;
                }
                *mask |= 1u32 << part.reg;
            }
        }
        Ok(true)
    }

    pub fn stage_wide_parts(
        &mut self,
        value: Value,
        layout_index: u32,
        arg: &super::call_abi_h::ArgLayout,
        mask: &mut u32,
        late: &mut Vec<(Reg, u32)>,
        late_mask: &mut u32,
    ) -> Result<bool, EmitError> {
        let parts_buf = std::mem::take(&mut self.state_.call_layouts_.at_mut(layout_index).parts);
        let res = self.stage_wide_parts_with_parts(value, &parts_buf, arg, mask, late, late_mask);
        self.state_.call_layouts_.at_mut(layout_index).parts = parts_buf;
        res
    }

    pub fn return_wide_parts(&mut self, value: Value) -> Result<bool, EmitError> {
        {
            let Some(parts) = self.wide_parts(value) else {
                return Ok(false);
            };
            self.state_.moves_.clear();
            let mut late = Vec::new();
            let words = [parts.lo, parts.hi];
            let regs = [RAX, RDX];
            for k in 0..2 {
                let word = self.resolve(words[k]);
                if word.kind == ValueKind::Temp
                    && self.state_.temps_[word.index as usize].flags & TF_LAZY != 0
                    && self.state_.temps_[word.index as usize].addr != kNoId
                {
                    let addr = self.state_.temps_[word.index as usize].addr;
                    let expr = self.state_.addrs_[addr as usize];
                    if expr.kind == AddrKind::Temp
                        && self
                            .temp_location(expr.base, self.state_.select_scratch_)?
                            .kind
                            != OperandKind::Reg
                    {
                        vector::push(&mut late, (regs[k], addr))?;
                        continue;
                    }
                }
                let m = self.wide_word_move(word, Operand::make_reg(regs[k]))?;
                vector::push(&mut self.state_.moves_, m)?;
            }
            self.parallel_moves(None)?;
            for (reg, addr) in late {
                self.materialize_address(reg, self.state_.addrs_[addr as usize], true)?;
            }
            self.emit(Op::Ret, TypeKind::Void)?;
            Ok(true)
        }
    }

    pub fn store_wide_parts(&mut self, inst: &Instruction) -> Result<bool, EmitError> {
        if inst.flags & super::lowir_model_h::IF_VOLATILE.0 != 0 {
            return Ok(false);
        }
        {
            let Some(parts) = self.wide_parts(inst.ops[0]) else {
                return Ok(false);
            };
            let dst = self.address_operand(inst.ops[1], self.state_.select_scratch_)?;
            let m = self.wide_word_move(parts.lo, dst)?;
            self.emit_move(m)?;
            let m = self.wide_word_move(parts.hi, dst.displaced(8))?;
            self.emit_move(m)?;
            Ok(true)
        }
    }

    pub fn find_incoming_words(&mut self) -> Result<(), EmitError> {
        {
            let body = self.body();
            let share = self.state_.level_ == 1
                && !self.state_.i386_
                && self.state_.eh_model_ == EhModel::Host
                && self.program().target == super::target_h::Target::Linux
                && self.program().debug.is_null()
                && body.code_labels.is_empty();
            self.for_each_inst(|this, id, _| {
                let inst = &body.instructions[id as usize];
                if this.state_.marks_[id as usize] & IM_DEAD != 0
                    || inst.result == kNoId
                    || this.state_.temps_[inst.result as usize].flags & TF_ALIAS != 0
                    || inst.op != Opcode::Convert
                    || inst.r#type.kind() != TypeKind::I64
                    || super::lowir_instruction_h::convert_source_type(inst).kind()
                        != TypeKind::I128
                    || ConvertOp(inst.sub) != ConvertOp::Trunc
                {
                    return Ok::<_, EmitError>(());
                }
                let mut root = this.resolve(inst.ops[0]);
                let mut half = 0;
                if root.kind == ValueKind::Temp && root.index >= body.parameter_count {
                    let def = &body.instructions[body.temps[root.index as usize].def as usize];
                    if def.op == Opcode::Binary
                        && BinaryOp(def.sub) == BinaryOp::UShr
                        && def.r#type.kind() == TypeKind::I128
                    {
                        let shift = this.resolve(def.ops[1]);
                        if shift.kind != ValueKind::Integer
                            || this.literal(shift).low != 64
                            || this.literal(shift).high != 0
                        {
                            return Ok(());
                        }
                        root = this.resolve(def.ops[0]);
                        half = 1;
                    }
                }
                if root.kind != ValueKind::Temp
                    || body.temps[root.index as usize].r#type.kind() != TypeKind::I128
                {
                    return Ok(());
                }
                if root.index >= body.parameter_count {
                    let def = body.temps[root.index as usize].def;
                    if def == kNoId
                        || body.instructions[def as usize].op != Opcode::Call
                        || this.state_.marks_[def as usize] & IM_DEAD != 0
                    {
                        return Ok(());
                    }
                }
                if this.state_.incoming_words_.is_empty() {
                    vector::assign(
                        &mut this.state_.incoming_words_,
                        body.temps.len(),
                        WordPair::default(),
                    )?;
                    vector::assign(&mut this.state_.incoming_origin_, body.temps.len(), kNoId)?;
                }
                let pair = &mut this.state_.incoming_words_[root.index as usize];
                let part = if half == 0 {
                    &mut pair.lo
                } else {
                    &mut pair.hi
                };
                if part.kind != ValueKind::None {
                    // A parameter word is defined at entry, even when the
                    // first projection was in a conditional block. Share
                    // the existing virtual word with other projections.
                    if share && root.index < body.parameter_count && part.kind == ValueKind::Temp {
                        this.state_.alias_[inst.result as usize] = *part;
                        this.state_.temps_[inst.result as usize].flags |= TF_ALIAS;
                    }
                    return Ok(());
                }
                *part = Value::temp(inst.result);
                this.state_.incoming_origin_[inst.result as usize] =
                    root.index.wrapping_mul(2).wrapping_add(half);
                this.state_.marks_[id as usize] |= IM_DEAD;
                Ok(())
            })?;
            for root in 0..self.state_.incoming_words_.len() {
                let pair = self.state_.incoming_words_[root];
                if pair.lo.kind != ValueKind::None && pair.hi.kind != ValueKind::None {
                    self.state_.wide_parts_[root] = pair;
                }
            }
            Ok(())
        }
    }

    pub fn place_incoming_words(&mut self) {
        {
            let body = self.body();
            let loops = !self.state_.blocks_.is_empty() && self.state_.blocks_[0].preds != 0;
            for root in 0..self.state_.incoming_words_.len() {
                let pair = self.state_.incoming_words_[root];
                for v in [pair.lo, pair.hi] {
                    if v.kind != ValueKind::Temp {
                        continue;
                    }
                    let t = &mut self.state_.temps_[v.index as usize];
                    let param = root < body.parameter_count as usize;
                    let def = if param { kNoId } else { body.temps[root].def };
                    t.block = if param {
                        0
                    } else {
                        self.state_.inst_block_[def as usize]
                    };
                    t.def = if param {
                        -1
                    } else {
                        self.state_.pos_[def as usize]
                    };
                    t.flags |= TF_DEFINED;
                    if param {
                        t.flags |= TF_PARAM;
                    }
                    if param && loops {
                        t.flags |= TF_GLOBAL;
                    }
                }
            }
        }
    }

    pub fn bind_incoming_words(&mut self) -> Result<(), EmitError> {
        let mut p = 0;
        while p < self.body().parameter_count && (p as usize) < self.state_.incoming_words_.len() {
            let pair = self.state_.incoming_words_[p as usize];
            for v in [pair.lo, pair.hi] {
                if v.kind != ValueKind::Temp {
                    continue;
                }
                let t = self.state_.temps_[v.index as usize];
                let reg = self.incoming_reg(v.index);
                if t.uses != 0
                    && t.greg == kNoReg
                    && t.last >= 0
                    && reg != kNoReg
                    && t.forbid & (1u32 << reg) == 0
                    && (self.state_.pinned_ | self.state_.occupied_) & (1u32 << reg) == 0
                {
                    self.bind(v.index, reg)?;
                }
            }
            p += 1;
        }
        Ok(())
    }

    pub fn stage_incoming_words(&mut self, root: u32, incoming: u32) -> Result<(), EmitError> {
        if root as usize >= self.state_.incoming_words_.len() {
            return Ok(());
        }
        let pair = self.state_.incoming_words_[root as usize];
        let parts = [pair.lo, pair.hi];
        let arg = self.state_.entry_layout_.args[root as usize];
        for (half, part_entry) in parts.iter().enumerate() {
            let v = *part_entry;
            if v.kind != ValueKind::Temp || self.state_.temps_[v.index as usize].uses == 0 {
                continue;
            }
            let t = self.state_.temps_[v.index as usize];
            let reg = self.incoming_reg(v.index);
            let defaults = Move::default();
            let mut m = Move {
                src: if reg == kNoReg {
                    Operand::make_frame(
                        16i32
                            .wrapping_add(
                                self.state_.entry_layout_.parts[arg.first_part as usize].stack,
                            )
                            .wrapping_add(half as i32 * 8),
                    )
                } else {
                    Operand::make_reg(reg)
                },
                ..defaults
            };
            if t.greg != kNoReg {
                m.dst = Operand::make_reg(t.greg);
            } else if t.flags & TF_GLOBAL != 0 {
                let home = self.home_of(v.index)?;
                m.dst = self.frame_home_operand(home, 0);
            } else if reg != kNoReg && t.reg == reg {
                continue;
            } else {
                let target = self.allocate(v.index, incoming, kNoReg, kNoReg);
                if target != kNoReg {
                    self.bind(v.index, target)?;
                    m.dst = Operand::make_reg(target);
                } else {
                    let home = self.home_of(v.index)?;
                    m.dst = self.frame_home_operand(home, 0);
                    self.state_.temps_[v.index as usize].flags |= TF_HOMED;
                }
            }
            vector::push(&mut self.state_.moves_, m)?;
        }
        Ok(())
    }

    pub fn receive_incoming_words(
        &mut self,
        inst: &Instruction,
        _layout_index: u32,
    ) -> Result<bool, EmitError> {
        if inst.result as usize >= self.state_.incoming_words_.len() {
            return Ok(false);
        }
        let pair = self.state_.incoming_words_[inst.result as usize];
        if pair.lo.kind == ValueKind::None && pair.hi.kind == ValueKind::None {
            return Ok(false);
        }
        {
            if self.state_.temps_[inst.result as usize].uses != 0 {
                let home = self.memory_result(inst)?;
                self.emit2(Op::Store, TypeKind::I64, home, Operand::make_reg(RAX))?;
                self.emit2(
                    Op::Store,
                    TypeKind::I64,
                    home.displaced(8),
                    Operand::make_reg(RDX),
                )?;
            }
            self.state_.moves_.clear();
            let parts = [pair.lo, pair.hi];
            let regs = [RAX, RDX];
            let mut assigned = 0;
            for v in [pair.lo, pair.hi] {
                if v.kind == ValueKind::Temp && self.state_.temps_[v.index as usize].greg != kNoReg
                {
                    assigned |= 1u32 << self.state_.temps_[v.index as usize].greg;
                }
            }
            let mut finish = Vec::new();
            let body = self.body();
            for half in 0..2 {
                let v = parts[half];
                if v.kind != ValueKind::Temp || self.state_.temps_[v.index as usize].uses == 0 {
                    continue;
                }
                let def = &body.instructions[body.temps[v.index as usize].def as usize];
                let dst =
                    self.result_reg(def, regs[half], kNoReg, assigned | (1u32 << regs[1 - half]))?;
                let defaults = Move::default();
                let mut m = Move {
                    src: Operand::make_reg(regs[half]),
                    ..defaults
                };
                if self.state_.temps_[v.index as usize].flags & TF_HOMED != 0 {
                    let home = self.home_of(v.index)?;
                    m.dst = self.frame_home_operand(home, 0);
                } else {
                    m.dst = Operand::make_reg(dst);
                    assigned |= 1u32 << dst;
                    vector::push(&mut finish, (v.index, dst))?;
                }
                vector::push(&mut self.state_.moves_, m)?;
            }
            self.parallel_moves(None)?;
            for (temp, reg) in finish {
                self.finish_result(
                    &body.instructions[body.temps[temp as usize].def as usize],
                    reg,
                )?;
            }
            Ok(true)
        }
    }

    pub fn finish_call_arguments(&mut self, scratch_target: bool) -> Result<(), EmitError> {
        if !self.state_.joined_halves_.is_empty() {
            let joined_buf = std::mem::take(&mut self.state_.joined_halves_);
            let res: Result<(), EmitError> = (|| {
                for &(reg, upper) in &joined_buf {
                    self.emit2(Op::FMov, TypeKind::F32, Operand::make_reg(XMM15), upper)?;
                    self.emit3(
                        Op::Vector,
                        TypeKind::V128,
                        Operand::make_reg(reg),
                        Operand::make_reg(reg),
                        Operand::make_reg(XMM15),
                    )?
                    .sub = super::lowir_types_h::VectorOp::Unpcklps.0;
                }
                Ok(())
            })();
            self.state_.joined_halves_ = joined_buf;
            crate::compat::cpp_try!(res);
        }
        if !scratch_target && !self.state_.stack_constants_.is_empty() {
            let consts_buf = std::mem::take(&mut self.state_.stack_constants_);
            let scratch = self.state_.emit_scratch_;
            let res: Result<(), EmitError> = (|| {
                for &m in &consts_buf {
                    self.emit2(Op::Mov, TypeKind::Void, Operand::make_reg(scratch), m.src)?;
                    self.emit2(Op::Store, m.r#type, m.dst, Operand::make_reg(scratch))?;
                }
                Ok(())
            })();
            self.state_.stack_constants_ = consts_buf;
            crate::compat::cpp_try!(res);
        }
        Ok(())
    }
}

fn boundary_flags(sig: &Signature) -> u16 {
    (if sig.boundary.arity == CAM_VARIADIC {
        MF_VARIADIC.0
    } else {
        0
    }) | (if sig.boundary.unwind == CUM_NO {
        MF_UNWIND_NO.0
    } else {
        0
    }) | (if sig.boundary.returns == CRM_NORETURN {
        MF_NORETURN.0
    } else {
        0
    })
}

// A folded relocation can yield `addr @import` for a weak function. An
// opaque declaration, even one sized like a pointer, does not establish
// a pointer cell. Only a declared `ptr` warrants an implicit load there.
fn address_names_call_cell(program: &Program, base: u32) -> bool {
    let symbol = &program.symbols[base as usize];
    symbol.kind == SymbolKind::GlobalDefinition
        || (symbol.kind == SymbolKind::GlobalDeclaration
            && program.globals[symbol.detail as usize].r#type.is_pointer())
}

fn cold_call_flags(program: &super::lowir_program_h::Program, callee: &Value, cell: u32) -> u16 {
    if callee.kind == ValueKind::Symbol
        && cell == kNoId
        && program.symbols[callee.index as usize].metadata.facts.flags
            & super::lowir_model_h::SF_COLD.0
            != 0
    {
        MF_COLD.0
    } else {
        0
    }
}

impl<'q> Selecting<'q> {
    pub fn halved_eightbytes(&self, object: Value, reader: &Instruction) -> Result<u32, EmitError> {
        if self.state_.level_ < 1 || object.kind != ValueKind::Slot {
            return Ok(0);
        }
        {
            let body = self.body();
            let mut quarter = [0u8; 4];
            let mut i =
                body.blocks[self.state_.blocks_[self.state_.block_ as usize].id as usize].first;
            while i != kNoId && !std::ptr::eq(&body.instructions[i as usize], reader) {
                let inst = &body.instructions[i as usize];
                if self.state_.marks_[i as usize] & IM_DEAD == 0 {
                    let quiet = inst.op == Opcode::Const
                        || inst.op == Opcode::Copy
                        || inst.op == Opcode::Phi
                        || inst.op == Opcode::Addr
                        || inst.op == Opcode::Load
                        || inst.op == Opcode::Index
                        || inst.op == Opcode::Unary
                        || inst.op == Opcode::Binary
                        || inst.op == Opcode::Compare
                        || inst.op == Opcode::Select
                        || inst.op == Opcode::Convert
                        || inst.op == Opcode::Vector;
                    if !quiet {
                        let mut slot = kNoId;
                        let mut offset = 0i64;
                        if inst.op == Opcode::Store
                            && inst.flags & super::lowir_model_h::IF_VOLATILE.0 == 0
                        {
                            let at = self.resolve(inst.ops[1]);
                            if at.kind == ValueKind::Slot {
                                slot = at.index;
                            } else if at.kind == ValueKind::Temp
                                && self.state_.temps_[at.index as usize].addr != kNoId
                            {
                                let expr = self.state_.addrs_
                                    [self.state_.temps_[at.index as usize].addr as usize];
                                if expr.kind == AddrKind::Frame && expr.index == kNoId {
                                    slot = expr.base;
                                    offset = expr.disp;
                                }
                            }
                        }
                        if slot == kNoId {
                            quarter = [0; 4];
                        } else if slot == object.index {
                            let end = offset.wrapping_add(i64::from(value_bytes(inst.r#type)?));
                            for (q, quarter_entry) in quarter.iter_mut().enumerate() {
                                if offset < 4 * q as i64 + 4 && end > 4 * q as i64 {
                                    *quarter_entry = 0;
                                }
                            }
                            if end.wrapping_sub(offset) == 4
                                && (0..16).contains(&offset)
                                && offset % 4 == 0
                            {
                                let stored = self.resolve(inst.ops[0]);
                                let zero = stored.kind == ValueKind::Integer
                                    && self.literal(stored).low == 0
                                    && self.literal(stored).high == 0;
                                quarter[offset as usize / 4] = if zero { 2 } else { 1 };
                            }
                        }
                    }
                }
                i = inst.next;
            }
            let mut halved = 0;
            for k in 0..2 {
                if quarter[2 * k] != 0 && quarter[2 * k + 1] != 0 {
                    halved |= (1u32 << k)
                        | if quarter[2 * k + 1] == 2 {
                            4u32 << k
                        } else {
                            0
                        };
                }
            }
            Ok(halved)
        }
    }

    pub fn stored_xmm(&self, home: &Operand, bytes: u32) -> Reg {
        let frame = |op: &Operand| {
            op.kind == OperandKind::Mem
                && op.reg == kFrame
                && op.index == kNoReg
                && op.symbol == kNoId
        };
        if !frame(home) {
            return kNoReg;
        }
        {
            let out = self.output();
            let insts = &out.insts;
            let first = out.blocks.last().must().first as usize;
            let mut written = 0;
            let start = first.max(insts.len().saturating_sub(48));
            if start < insts.len() {
                for mir in insts[start..].iter().rev() {
                    let op = mir.opcode();
                    if op != Op::Nop && mir.nops != 0 {
                        let floating = (mir.r#type == TypeKind::F32 || mir.r#type == TypeKind::F64)
                            && mir.flags & MF_VOLATILE.0 == 0
                            && (op == Op::FMov
                                || op == Op::FAdd
                                || op == Op::FSub
                                || op == Op::FMul
                                || op == Op::FDiv);
                        if !floating && !super::mir_facts_cpp::simple_inst(mir) {
                            return kNoReg;
                        }
                        let to = &mir.ops[0];
                        if to.kind == OperandKind::Reg && is_xmm(to.reg) {
                            written |= 1u32 << (to.reg - XMM0);
                        }
                        if to.kind == OperandKind::Mem
                            && op != Op::Cmp
                            && op != Op::Test
                            && op != Op::Bt
                        {
                            if !frame(to) {
                                return kNoReg;
                            }
                            let width = if mir.r#type == TypeKind::F32 { 4 } else { 8 };
                            if to.disp < home.disp.wrapping_add(bytes as i32)
                                && home.disp < to.disp.wrapping_add(width)
                            {
                                let value = &mir.ops[1];
                                let whole = op == Op::FMov
                                    && floating
                                    && to.disp == home.disp
                                    && width as u32 == bytes
                                    && value.kind == OperandKind::Reg
                                    && is_xmm(value.reg)
                                    && value.reg < XMM0 + 14
                                    && written & (1u32 << (value.reg - XMM0)) == 0;
                                return if whole { value.reg } else { kNoReg };
                            }
                        }
                    }
                }
            }
            kNoReg
        }
    }
}

#[path = "emit_calls/parameters.rs"]
mod parameters;
