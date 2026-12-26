//! `f16` and `f128` at runtime. x86-64 computes neither: a value is an
//! object of its bits, and an operation calls a function of the compiler
//! runtime or the C library ([`SOFT_KERNELS`]), as rustc's does on this
//! target. Such a function takes and gives its values as C does, an `f16`
//! in the low part of a vector register and an `f128` in a whole one.
//!
//! - An `f16` operation is its `f32` operation: each operand is extended,
//!   which is exact, and the result rounded to `f16`. The two roundings
//!   of a sum, difference, product, quotient or square root are one,
//!   since `f32` has more than twice the digits of `f16`, and an integer
//!   that `f32` rounds is past the greatest `f16`. A fused multiply-add
//!   goes by `f64`, which holds every sum whose rounding could differ. An
//!   `f64` or `f128` is rounded to `f16` at once.
//! - An `f128` operation is its function. A comparison's answers with an
//!   integer that is on the operator's side of zero when the comparison
//!   holds, which it does not for a NaN (but `!=`).
//! - A sign change, `fabs` and `copysign` work on the bits.

use super::aggr::Repr;
use super::arith::Real;
use super::func::Frame;
use super::{LResult, Lower, UNSUPPORTED};
use crate::bodies::Rvalue;
use crate::configuration::Platform;
use crate::literal::{FloatTy, IntTy};
use crate::lowered::{
    BinOp, CallAbi, Classes, ConvOp, Element, Function, Inst, ObjAbi, Operand, Pred, SOFT_KERNELS,
    SYM_SOFT, Soft, Sym, Ty,
};
use crate::names::NONE;
use crate::syntax::BinOp as Op;
use crate::types::CastKind;
use crate::types::ty::{self, TyId};

/// The bits of `f128`'s one, and of a step of its exponent.
const QUAD_ONE: u128 = 0x3fff << 112;
const QUAD_STEP: u128 = 1 << 112;

/// An operation's result: its scalar, or its object's slot.
type Computed = (Option<Operand>, u32);

/// The boundary of a soft float: its size, and its classes, which x86-64's
/// convention asks for, or its shape.
fn boundary(platform: Platform, soft: Soft) -> Option<ObjAbi> {
    let classes = platform == Platform::X86_64Linux;
    let (size, classes) = match soft {
        Soft::Half if classes => (2, Classes::of(&[Classes::SSE])),
        Soft::Half => (2, Classes::shape(Element::F16, 1)),
        Soft::Quad if classes => (16, Classes::of(&[Classes::SSE, Classes::SSEUP])),
        Soft::Quad => (16, Classes::shape(Element::F128, 1)),
        Soft::Native(_) => return None,
    };
    Some(ObjAbi {
        size,
        align: size as u32,
        classes,
    })
}

/// The kernel of `f128` operator `op`; a comparison's tells its operands'
/// order from zero by `op`'s own predicate.
fn quad_operator(op: Op) -> Option<(&'static str, Option<Pred>)> {
    Some(match op {
        Op::Add => ("__addtf3", None),
        Op::Sub => ("__subtf3", None),
        Op::Mul => ("__multf3", None),
        Op::Div => ("__divtf3", None),
        Op::Rem => ("fmodf128", None),
        Op::Eq => ("__eqtf2", Some(Pred::Eq)),
        Op::Ne => ("__eqtf2", Some(Pred::Ne)),
        Op::Lt => ("__lttf2", Some(Pred::Lt)),
        Op::Le => ("__letf2", Some(Pred::Le)),
        Op::Gt => ("__gttf2", Some(Pred::Gt)),
        Op::Ge => ("__getf2", Some(Pred::Ge)),
        _ => return None,
    })
}

impl Lower<'_> {
    /// The operator or cast `rvalue`, to type `t`, when an operand or the
    /// result is an `f16` or `f128`.
    pub(super) fn soft_operation(
        &mut self,
        frame: Frame,
        (t, rvalue): (TyId, Rvalue),
        node: u32,
    ) -> LResult<Option<Computed>> {
        let (Rvalue::Unary { operand: a, .. }
        | Rvalue::Binary { left: a, .. }
        | Rvalue::Cast { value: a, .. }) = rvalue
        else {
            return Ok(None);
        };
        let from = self.b.values[frame.values + a as usize].ty;
        if super::wide_float_ty(from).is_none() && super::wide_float_ty(t).is_none() {
            return Ok(None);
        }
        let computed = match rvalue {
            Rvalue::Unary { negate: true, .. } => {
                let slot = self.soft_slot(frame, a, node)?;
                let (bits, sign) = self.soft_bits(from, slot);
                let sign = self.p.int(sign);
                let flipped = self.bin(BinOp::Xor, soft_word(from), bits, sign);
                Some(self.soft_store(from, flipped))
            }
            Rvalue::Binary { op, right, .. } => {
                let a = self.soft_argument(frame, a, node)?;
                let b = self.soft_argument(frame, right, node)?;
                self.soft_binary(from, op, a, b)
            }
            Rvalue::Cast { kind, .. } => self.soft_cast(frame, (from, t), (kind, a), node)?,
            _ => None,
        };
        match computed {
            Some(computed) => Ok(Some(computed)),
            None => Err(self.error(frame, node, UNSUPPORTED)),
        }
    }

    /// The slot of `f16` or `f128` value `value`.
    fn soft_slot(&self, frame: Frame, value: u32, node: u32) -> LResult<u32> {
        match self.f.val_slots[value as usize] {
            NONE => Err(self.error(frame, node, UNSUPPORTED)),
            slot => Ok(slot),
        }
    }

    /// `f16` or `f128` value `value` as a function's argument.
    pub(super) fn soft_argument(
        &mut self,
        frame: Frame,
        value: u32,
        node: u32,
    ) -> LResult<Operand> {
        let slot = self.soft_slot(frame, value, node)?;
        let ty = self.b.values[frame.values + value as usize].ty;
        Ok(Operand::Slot(self.plain_slot(ty, slot)))
    }

    /// The bits of the `t` in `slot`, and its sign bit.
    fn soft_bits(&mut self, t: TyId, slot: u32) -> (Operand, u128) {
        let word = soft_word(t);
        let ptr = self.slot_addr(slot);
        let bits = self.load_ptr(word, ptr);
        (bits, if word == Ty::U16 { 1 << 15 } else { 1 << 127 })
    }

    /// A `t` of the given bits.
    pub(super) fn soft_store(&mut self, t: TyId, bits: Operand) -> Computed {
        let word = soft_word(t);
        let size = if word == Ty::U16 { 2 } else { 16 };
        let slot = self.obj_slot(size, size as u32);
        self.store(word, bits, slot);
        (None, slot)
    }

    /// Operator `op` of arguments `a` and `b`, two `t`s.
    pub(super) fn soft_binary(
        &mut self,
        t: TyId,
        op: Op,
        a: Operand,
        b: Operand,
    ) -> Option<Computed> {
        if ty::as_float(t) == Some(FloatTy::F16) {
            let (a, b) = (self.half_to_single(a), self.half_to_single(b));
            let single = |operand| (ty::F32, Ty::F32, operand);
            let result = self.scalar_op(op, single(a), single(b))?;
            return Some(match op.is_comparison() {
                true => (Some(result), NONE),
                false => self.soft_call("__truncsfhf2", &[result]),
            });
        }
        let (name, pred) = quad_operator(op)?;
        let Some(pred) = pred else {
            return Some(self.soft_call(name, &[a, b]));
        };
        let truth = self.quad_order(name, pred, a, b);
        Some((
            Some(self.convert(ConvOp::Trunc, Ty::I1, Ty::I64, truth)),
            NONE,
        ))
    }

    /// Whether comparison `name` of two `f128`s holds.
    fn quad_order(&mut self, name: &str, pred: Pred, a: Operand, b: Operand) -> Operand {
        let order = self.soft_scalar(name, &[a, b]);
        self.cmp(pred, Ty::I32, order, Operand::Int(0))
    }

    /// Whether `pred` holds of `f128`s `a` and `b`, in a word.
    pub(super) fn quad_compare(&mut self, pred: Pred, a: Operand, b: Operand) -> Operand {
        let name = match pred {
            Pred::Ge => "__getf2",
            Pred::Le => "__letf2",
            _ => "__eqtf2",
        };
        self.quad_order(name, pred, a, b)
    }

    /// The `f128` zero, or plus or minus `2^power`.
    pub(super) fn quad_bound(&mut self, power: Option<u32>, negative: bool) -> Operand {
        let bits = power.map_or(0, |power| QUAD_ONE + u128::from(power) * QUAD_STEP);
        Operand::Slot(self.wide_float_slot(ty::F128, bits | u128::from(negative) << 127))
    }

    /// `f128` `a`, within the bounds of the type, as an integer.
    pub(super) fn quad_to_int(&mut self, signed: bool, to: Ty, a: Operand) -> Operand {
        let name = if signed { "__fixtfti" } else { "__fixunstfti" };
        let whole = self.soft_scalar(name, &[a]);
        self.resize(Ty::I128, signed, to, whole)
    }

    /// `f16` or `f128` value `value` as a type that converts: an `f16` as
    /// its `f32`.
    pub(super) fn soft_real(
        &mut self,
        frame: Frame,
        (t, value): (TyId, u32),
        node: u32,
    ) -> LResult<Real> {
        let argument = self.soft_argument(frame, value, node)?;
        Ok(match ty::as_float(t) {
            Some(FloatTy::F16) => Real::Native(Ty::F32, self.half_to_single(argument)),
            _ => Real::Quad(argument),
        })
    }

    pub(super) fn half_to_single(&mut self, a: Operand) -> Operand {
        self.soft_scalar("__extendhfsf2", &[a])
    }

    /// The cast of value `value` between `f16` or `f128` and another
    /// number type.
    fn soft_cast(
        &mut self,
        frame: Frame,
        (from, to): (TyId, TyId),
        (kind, value): (CastKind, u32),
        node: u32,
    ) -> LResult<Option<Computed>> {
        if from == to {
            return Ok(Some((None, self.soft_slot(frame, value, node)?)));
        }
        Ok(match super::wide_float_ty(from) {
            Some(FloatTy::F16) => {
                let half = self.soft_argument(frame, value, node)?;
                let single = self.half_to_single(half);
                match (ty::as_float(to), ty::as_int(to)) {
                    (Some(FloatTy::F32), _) => Some((Some(single), NONE)),
                    (Some(FloatTy::F64), _) => {
                        let double = self.convert(ConvOp::FpExt, Ty::F64, Ty::F32, single);
                        Some((Some(double), NONE))
                    }
                    (Some(_), _) => Some(self.soft_call("__extendsftf2", &[single])),
                    (_, Some(int)) => self.soft_saturate(Real::Native(Ty::F32, single), (int, to)),
                    _ => None,
                }
            }
            Some(_) => {
                let quad = self.soft_argument(frame, value, node)?;
                match (ty::as_float(to), ty::as_int(to)) {
                    (Some(FloatTy::F16), _) => Some(self.soft_call("__trunctfhf2", &[quad])),
                    (Some(FloatTy::F32), _) => Some(self.soft_call("__trunctfsf2", &[quad])),
                    (Some(_), _) => Some(self.soft_call("__trunctfdf2", &[quad])),
                    (_, Some(int)) => self.soft_saturate(Real::Quad(quad), (int, to)),
                    _ => None,
                }
            }
            None => {
                let operand = self.operand(frame, value, node)?;
                let Some(Repr::Scalar(scalar)) = self.repr(from) else {
                    return Ok(None);
                };
                let half = ty::as_float(to) == Some(FloatTy::F16);
                let signed = ty::as_int(from).is_some_and(IntTy::is_signed);
                Some(match (kind, scalar, half) {
                    (CastKind::IntegerToFloat, _, true) => {
                        let op = if signed {
                            ConvOp::SiToFp
                        } else {
                            ConvOp::UiToFp
                        };
                        let single = self.convert(op, Ty::F32, scalar, operand);
                        self.soft_call("__truncsfhf2", &[single])
                    }
                    (CastKind::IntegerToFloat, _, false) => {
                        let name = if signed {
                            "__floattitf"
                        } else {
                            "__floatuntitf"
                        };
                        let whole = self.resize(scalar, signed, Ty::I128, operand);
                        self.soft_call(name, &[whole])
                    }
                    (_, Ty::F32, true) => self.soft_call("__truncsfhf2", &[operand]),
                    (_, Ty::F32, false) => self.soft_call("__extendsftf2", &[operand]),
                    (_, Ty::F64, true) => self.soft_call("__truncdfhf2", &[operand]),
                    (_, Ty::F64, false) => self.soft_call("__extenddftf2", &[operand]),
                    _ => return Ok(None),
                })
            }
        })
    }

    fn soft_saturate(&mut self, value: Real, (int, to): (IntTy, TyId)) -> Option<Computed> {
        let Some(Repr::Scalar(scalar)) = self.repr(to) else {
            return None;
        };
        Some((Some(self.saturate(value, int, scalar)), NONE))
    }

    /// Float intrinsic `name` over `f16` or `f128` values `args`: the type
    /// ends the name of all but `fabs`, whose type argument it is.
    pub(super) fn soft_intrinsic_call(
        &mut self,
        frame: Frame,
        (name, targs): (&str, &[TyId]),
        args: &[u32],
        node: u32,
    ) -> LResult<Option<Computed>> {
        let (stem, t) = match (name, targs) {
            ("fabs", &[t]) if super::wide_float_ty(t).is_some() => (name, t),
            _ => match (name.strip_suffix("f16"), name.strip_suffix("f128")) {
                (Some(stem), _) => (stem, ty::F16),
                (_, Some(stem)) => (stem, ty::F128),
                _ => return Ok(None),
            },
        };
        if let ("fabs" | "copysign", &[x, ref rest @ ..]) = (stem, args) {
            let word = soft_word(t);
            let x = self.soft_slot(frame, x, node)?;
            let (bits, sign) = self.soft_bits(t, x);
            let magnitude = self.p.int(sign - 1);
            let mut bits = self.bin(BinOp::And, word, bits, magnitude);
            if let &[y] = rest {
                let y = self.soft_slot(frame, y, node)?;
                let (other, _) = self.soft_bits(t, y);
                let sign = self.p.int(sign);
                let other = self.bin(BinOp::And, word, other, sign);
                bits = self.bin(BinOp::Or, word, bits, other);
            }
            return Ok(Some(self.soft_store(t, bits)));
        }
        // The exponent of `powi` is an integer.
        let count = if stem == "powi" { 1 } else { args.len() };
        let mut floats = Vec::with_capacity(args.len());
        for &arg in args.iter().take(count) {
            floats.push(self.soft_argument(frame, arg, node)?);
        }
        if let ("fmuladd", &[x, y, z]) = (stem, &floats[..]) {
            let product = self.soft_binary(t, Op::Mul, x, y);
            return Ok(product
                .and_then(|(_, product)| self.soft_binary(t, Op::Add, Operand::Slot(product), z)));
        }
        let exponent = match (stem, args) {
            ("powi", &[_, n]) => Some(self.operand(frame, n, node)?),
            _ => None,
        };
        if t == ty::F128 {
            let mut operands = floats;
            operands.extend(exponent);
            let kernel = match stem {
                "powi" => "__powitf2".to_owned(),
                "round_ties_even_" => "roundevenf128".to_owned(),
                _ => name.to_owned(),
            };
            let known = SOFT_KERNELS.iter().any(|k| k.0 == kernel);
            return Ok(known.then(|| self.soft_call(&kernel, &operands)));
        }
        Ok(self.half_function(stem, floats, exponent))
    }

    /// Function `stem` of `f16`s `halves`, and the `exponent` of `powi`.
    pub(super) fn half_function(
        &mut self,
        stem: &str,
        halves: Vec<Operand>,
        exponent: Option<Operand>,
    ) -> Option<Computed> {
        let mut singles: Vec<Operand> = (halves.into_iter())
            .map(|half| self.half_to_single(half))
            .collect();
        if stem == "fma" {
            for single in &mut singles {
                *single = self.convert(ConvOp::FpExt, Ty::F64, Ty::F32, *single);
            }
            let double = self.float_kernel_call("fmaf64", &singles)?;
            return Some(self.soft_call("__truncdfhf2", &[double]));
        }
        singles.extend(exponent);
        let single = self.float_kernel_call(&format!("{stem}f32"), &singles)?;
        Some(self.soft_call("__truncsfhf2", &[single]))
    }

    /// The scalar that runtime function `name` gives.
    fn soft_scalar(&mut self, name: &str, args: &[Operand]) -> Operand {
        self.soft_call(name, args)
            .0
            .expect("a function of a scalar")
    }

    /// A call of runtime function `name` ([`SOFT_KERNELS`]): an `f16` or
    /// `f128` argument is its slot, passed whole.
    pub(super) fn soft_call(&mut self, name: &str, args: &[Operand]) -> Computed {
        let k = (SOFT_KERNELS.iter().position(|k| k.0 == name)).expect("a function of the table");
        let sym = SYM_SOFT + k as u32;
        self.demand_proc(sym);
        self.p.args.extend_from_slice(args);
        let call = self.call_site(Operand::Sym(sym), args.len() as u32, u32::MAX, false);
        let result = SOFT_KERNELS[k].2;
        let Some(abi) = boundary(self.platform, result) else {
            let Soft::Native(ret) = result else {
                unreachable!("a soft float has a boundary");
            };
            let dst = self.temp();
            self.emit(Inst::Call { dst, ret, call });
            return (Some(Operand::Temp(dst)), NONE);
        };
        let tails = self.p.tails.len() as u32;
        let facts = CallAbi {
            ret: Some(abi),
            objs: self.p.abi_objs.len() as u32,
            variadic: false,
            fixed: args.len() as u32,
            tails: (tails, tails),
        };
        self.p.call_abis.push((call, facts));
        let out = self.obj_slot(abi.size, abi.align);
        let dst = self.f.c_objs;
        self.f.c_objs += 1;
        self.emit(Inst::Call {
            dst,
            ret: Ty::Obj,
            call,
        });
        let at = self.slot_addr(out);
        let obj = self.p.objs.len() as u32;
        self.p.objs.push((abi.size, abi.align));
        self.emit(Inst::CopyObj {
            obj,
            src: Operand::Obj(dst),
            dst: at,
        });
        (None, out)
    }

    /// Demands runtime function `sym`, which is declared unless a
    /// compatible declaration already took its name.
    pub(super) fn demand_soft(&mut self, sym: Sym) {
        let bit = 1u64 << (sym - SYM_SOFT);
        if self.demand.soft & bit != 0 {
            return;
        }
        self.demand.soft |= bit;
        let (name, params, result) = SOFT_KERNELS[(sym - SYM_SOFT) as usize];
        let mut key = Vec::with_capacity(4 * (params.len() + 1) + 2);
        let member = |soft: Soft, key: &mut Vec<u64>| match (boundary(self.platform, soft), soft) {
            (Some(abi), _) => key.extend([
                Ty::Obj as u64,
                abi.size,
                u64::from(abi.align),
                u64::from(abi.classes.0),
            ]),
            (None, Soft::Native(ty)) => key.push(ty as u64),
            (None, _) => {}
        };
        params.iter().for_each(|&param| member(param, &mut key));
        key.push(u64::MAX);
        member(result, &mut key);
        key.push(0);
        if self.link_c_function(name, key, sym) {
            self.demand.queue.push_back(sym);
        }
    }

    /// Runtime function `sym`'s declaration.
    pub(super) fn soft_kernel(&mut self, sym: Sym) {
        let (_, params, result) = SOFT_KERNELS[(sym - SYM_SOFT) as usize];
        let (at, objs) = (self.p.types.len() as u32, self.p.abi_objs.len() as u32);
        for &param in params {
            match (boundary(self.platform, param), param) {
                (Some(abi), _) => {
                    self.p.types.push(Ty::Obj);
                    self.p.abi_objs.push(abi);
                }
                (None, Soft::Native(ty)) => self.p.types.push(ty),
                (None, _) => {}
            }
        }
        let ret = match result {
            Soft::Native(ty) => ty,
            _ => Ty::Obj,
        };
        self.p.functions.push(Function {
            sym,
            params: at,
            param_count: params.len() as u32,
            slots: at + params.len() as u32,
            slot_count: 0,
            ret,
            objs: self.p.objs.len() as u32,
            noreturn: false,
            entry: false,
            blocks: self.p.blocks.len() as u32,
            blocks_end: self.p.blocks.len() as u32,
            declare: true,
            abi: u32::MAX,
            weak: false,
        });
        self.record_fn_abi(objs, boundary(self.platform, result), false);
    }
}

/// The integer type of an `f16`'s or `f128`'s bits.
fn soft_word(t: TyId) -> Ty {
    match ty::as_float(t) {
        Some(FloatTy::F16) => Ty::U16,
        _ => Ty::I128,
    }
}
