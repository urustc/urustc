//! Declared intrinsics on the typer's constant machine: a source core's
//! `#[rustc_intrinsic]` functions a constant evaluation calls
//! (`uN::BITS`' `Self::MAX.count_ones()` reaches `ctpop`).
//!
//! The reference executes a fixed set natively over the call's type
//! arguments (under the caller's environment, [`super::consttype`]),
//! whether or not the declaration has a fallback body:
//!
//! - bit counts `ctpop`, `ctlz`, `cttz` (the type's width for zero) and
//!   `ctlz_nonzero`/`cttz_nonzero` (zero is the fault "a nonzero bit
//!   count was executed on zero"); a non-integer operand is the fault
//!   "source bit count execution requires a closed integer type";
//!   `bswap`, `bitreverse`;
//! - `add`/`sub`/`mul_with_overflow` (the wrapped value and the flag),
//!   `wrapping_*`, `saturating_add`/`_sub`;
//! - `unchecked_add`/`_sub`/`_mul`/`_div`/`_rem` with the operators'
//!   faults (`MIN % -1` is the signed division fault, `MIN / -1` an
//!   overflow); `exact_div` takes the remainder first (its faults), then
//!   a nonzero remainder is "`exact_div` requires a zero remainder";
//!   `unchecked_shl`/`_shr` with the shift fault for an amount at or past
//!   the width (or negative);
//! - `ub_checks()` and `overflow_checks()` are true,
//!   `is_val_statically_known(_)` false (core's `checked_ilog`, rustc's
//!   CTFE too); `assume(false)` is
//!   the fault "`assume` was executed with a false condition";
//! - `const_eval_select(args, called_in_const, _)` calls the compile-time
//!   function on the tuple's elements
//!   ([`super::constframe`]'s `call_value`);
//! - `size_of`/`align_of` by the constant layouts
//!   ([`super::constlayout`]); `offset_of::<T>(variant, field)` the
//!   field's offset in them (a field past the variant's is the fault
//!   "source offset_of field ordinal is out of bounds");
//! - `transmute`/`transmute_unchecked` through a byte image of equal
//!   sizes (else "source transmute requires equal source and destination
//!   sizes" at a checked call, the fault "constant reinterpretation
//!   requires equal source and destination sizes" for an unchecked one);
//!   an invalid read is a fault ("constant union scalar read has invalid
//!   bool representation", ...);
//! - `assert_inhabited::<T>()` (an uninhabited `T` is the fault
//!   "attempted to instantiate an uninhabited type"),
//!   `assert_zero_valid::<T>()` and `assert_mem_uninitialized_valid` by
//!   rustc's lax rule ([`super::constlayout`]'s `init_valid`; an invalid
//!   `T` is the fault "source intrinsic constant execution is not
//!   implemented", the reference's for `&u8` and `Void`; the reference
//!   accepts only scalars and their products, rustc also pointers and
//!   enums with a zero discriminant);
//! - `write_bytes::<T>(dst, byte, count)` through a pointer into the
//!   machine's storage ([`super::constmem`]);
//! - `simd_splat::<V, T>(value)`: the vector of `V`'s lanes each
//!   `value` (stdarch's `Simd::<T, N>::ZERO`);
//! - the `f32`/`f64` kernels of core's `const fn` float methods (`abs`,
//!   `copysign`, `min` and `max` since Rust 1.85, the rounding methods
//!   since 1.90, `mul_add` since 1.94), [`float_kernel`]'s, shared with
//!   lowering's constant machine.
//!
//! Any other declared intrinsic (`rotate_left`, `black_box`, ..., also
//! those whose fallback body core writes) is the fault "source intrinsic
//! constant execution is not implemented". Faults are placed at the root
//! of the body executing the call, as the machine's own are.

use super::constlayout::{
    DANGLING, INVALID_BOOL, INVALID_CHAR, INVALID_DISCR, Image, LErr, NICHE_PROFILE, PATTERN_RANGE,
    SYMBOLIC, UNINIT,
};
use super::consttype::MTy;
use super::discr::{
    EResult, Eval, NOT_CONSTANT, SHIFT, Stop, Value, fits, int_arith, mask, signed,
};
use super::ty::List;
use crate::configuration::Platform;
use crate::literal::{FloatTy, IntTy};
use crate::syntax::{BinOp, NodeId};

pub(super) const NOT_IMPLEMENTED: &str = "source intrinsic constant execution is not implemented";
pub(super) const NONZERO: &str = "a nonzero bit count was executed on zero";
pub(super) const CLOSED_INT: &str = "source bit count execution requires a closed integer type";
pub(super) const EXACT: &str = "`exact_div` requires a zero remainder";
pub(super) const ASSUME: &str = "`assume` was executed with a false condition";
/// `assert_inhabited` of an uninhabited type.
pub(super) const UNINHABITED: &str = "attempted to instantiate an uninhabited type";
/// `disjoint_bitor` whose operands share a set bit.
pub(super) const DISJOINT_BITOR: &str = "constant disjoint bitor operands overlap";
/// A field ordinal past its variant's (`offset_of::<T>(variant, field)`).
pub(super) const FIELD_BOUNDS: &str = "source offset_of field ordinal is out of bounds";
const TRANSMUTE_SIZES: &str = "source transmute requires equal source and destination sizes";
/// An unchecked reinterpretation between sizes, a fault.
const REINTERPRET: &str = "constant reinterpretation requires equal source and destination sizes";
/// The most bytes a transmuted value may have.
const MAX_BYTES: u64 = 1 << 16;

/// Whether `message` is one of the intrinsics' faults (placed at the
/// executing body's root).
pub(super) fn is_fault(message: &str) -> bool {
    matches!(
        message,
        NOT_IMPLEMENTED
            | NONZERO
            | CLOSED_INT
            | EXACT
            | ASSUME
            | UNINHABITED
            | DISJOINT_BITOR
            | FIELD_BOUNDS
            | REINTERPRET
            | UNINIT
            | INVALID_BOOL
            | INVALID_CHAR
            | INVALID_DISCR
            | PATTERN_RANGE
            | DANGLING
            | SYMBOLIC
            | super::constmem::EXPIRED
            | super::constmem::SHARED_UNALIGNED
            | super::constmem::MUTABLE_UNALIGNED
    )
}

impl Eval<'_, '_> {
    /// The value of a call of declared intrinsic `def` with type arguments
    /// `targs`, or `None` when `def` is not one. A provider's
    /// `const_eval_select` is one too, bodiless or written with a fallback
    /// body, as in a template ([`Eval::imported_eval_select`]; a source
    /// core review: a client's direct call ran the fallback's template).
    pub(super) fn call_intrinsic(
        &self,
        file: u32,
        node: NodeId,
        def: u32,
        targs: List,
        args: &[NodeId],
        depth: u32,
    ) -> Option<EResult<Value>> {
        if !self.declared_intrinsic(def) && !self.imported_eval_select(def) {
            return None;
        }
        Some(self.run_intrinsic(file, node, def, targs, args, depth))
    }

    /// Whether `def` is a source core's declared intrinsic, memoized per
    /// evaluation.
    pub(super) fn declared_intrinsic(&self, def: u32) -> bool {
        let k = self.cx.k;
        if !k.no_core || k.defs[def as usize].kind != crate::names::DefKind::Function {
            return false;
        }
        if let Some(&known) = self.machine.borrow().intrinsics.get(&def) {
            return known;
        }
        // An imported core's, as its provider declared it.
        let declared = match k.imported.contains(def) {
            true => self.imported_intrinsic(def),
            false => crate::sysroot::intrinsics::is_declared(k, def, |name| {
                self.cx.has_attr_word(def, name)
            }),
        };
        self.machine.borrow_mut().intrinsics.insert(def, declared);
        declared
    }

    /// The elements of `const_eval_select`'s argument tuple value `tuple`.
    pub(super) fn select_elements(&self, tuple: Value) -> Option<Vec<Value>> {
        match tuple {
            Value::Tuple(first, len) => Some((first..first + len).map(|at| self.get(at)).collect()),
            Value::Unit => Some(Vec::new()),
            _ => None,
        }
    }

    /// Whether imported `def` is a declared intrinsic of its provider.
    fn imported_intrinsic(&self, def: u32) -> bool {
        matches!(
            self.cx.k.imported.decl(def),
            Some((_, crate::metadata::Decl::Function { intrinsic, fallback_intrinsic, .. }))
                if intrinsic || fallback_intrinsic
        )
    }

    /// Whether imported function `def` is its provider's declared
    /// `const_eval_select`, bodiless or written with a fallback body: a
    /// call runs the compile-time function, never the template of the
    /// fallback.
    pub(super) fn imported_eval_select(&self, def: u32) -> bool {
        let k = self.cx.k;
        k.name(k.defs[def as usize].name) == "const_eval_select" && self.imported_intrinsic(def)
    }

    fn run_intrinsic(
        &self,
        file: u32,
        node: NodeId,
        def: u32,
        targs: List,
        args: &[NodeId],
        depth: u32,
    ) -> EResult<Value> {
        let mut values = Vec::with_capacity(args.len());
        for &arg in args {
            values.push(self.expr(file, arg, depth)?);
        }
        self.intrinsic_value((file, node), def, targs, &values, depth)
    }

    /// Declared intrinsic `def` of type arguments `targs`, under the
    /// caller's environment, on evaluated arguments `values`.
    pub(super) fn intrinsic_value(
        &self,
        (file, node): (u32, NodeId),
        def: u32,
        targs: List,
        values: &[Value],
        depth: u32,
    ) -> EResult<Value> {
        let cx = self.cx;
        let targs: Vec<MTy> = (cx.out.types.list(targs).iter())
            .map(|&t| self.here(t))
            .collect();
        self.step()?;
        let name = cx.k.name(cx.k.defs[def as usize].name);
        let fault = |message: &'static str| Err(self.error(file, node, message));
        match (name, values) {
            ("ctpop" | "ctlz" | "cttz" | "ctlz_nonzero" | "cttz_nonzero", &[v]) => {
                let Value::Int(bits, int) = v else {
                    return fault(CLOSED_INT);
                };
                let width = int.bits(self.cx.platform());
                let bits = bits & mask(int, self.cx.platform());
                let count = match name {
                    "ctpop" => bits.count_ones(),
                    _ if bits == 0 && name.ends_with("_nonzero") => return fault(NONZERO),
                    _ if bits == 0 => width,
                    "ctlz" | "ctlz_nonzero" => bits.leading_zeros() - (128 - width),
                    _ => bits.trailing_zeros(),
                };
                Ok(Value::Int(u128::from(count), IntTy::U32))
            }
            ("bswap" | "bitreverse", &[Value::Int(bits, int)]) => {
                let shift = 128 - int.bits(self.cx.platform());
                let bits = bits & mask(int, self.cx.platform());
                let out = if name == "bswap" {
                    bits.swap_bytes()
                } else {
                    bits.reverse_bits()
                };
                Ok(Value::Int(out >> shift, int))
            }
            ("rotate_left" | "rotate_right", &[Value::Int(bits, int), Value::Int(shift, by)]) => {
                Ok(Value::Int(
                    bit_rotate(
                        name == "rotate_left",
                        bits,
                        shift & mask(by, self.cx.platform()),
                        int,
                        self.cx.platform(),
                    ),
                    int,
                ))
            }
            (
                "unchecked_funnel_shl" | "unchecked_funnel_shr",
                &[Value::Int(a, int), Value::Int(b, _), Value::Int(shift, by)],
            ) => funnel_shift(
                name == "unchecked_funnel_shl",
                (a, b),
                (shift, by),
                int,
                self.cx.platform(),
            )
            .map(|bits| Value::Int(bits, int))
            .or_else(fault),
            ("disjoint_bitor", &[Value::Int(a, int), Value::Int(b, _)]) => {
                let m = mask(int, self.cx.platform());
                if a & b & m != 0 {
                    return fault(DISJOINT_BITOR);
                }
                Ok(Value::Int((a | b) & m, int))
            }
            (
                "add_with_overflow" | "sub_with_overflow" | "mul_with_overflow",
                &[Value::Int(a, int), Value::Int(b, _)],
            ) => {
                let (bits, overflow) = overflowing(op_of(name), a, b, int, self.cx.platform());
                let first = self.push_all(&[Value::Int(bits, int), Value::Bool(overflow)]);
                Ok(Value::Tuple(first, 2))
            }
            (
                "wrapping_add" | "wrapping_sub" | "wrapping_mul",
                &[Value::Int(a, int), Value::Int(b, _)],
            ) => Ok(Value::Int(
                overflowing(op_of(name), a, b, int, self.cx.platform()).0,
                int,
            )),
            ("saturating_add" | "saturating_sub", &[Value::Int(a, int), Value::Int(b, _)]) => {
                let op = op_of(name);
                let (bits, overflow) = overflowing(op, a, b, int, self.cx.platform());
                Ok(Value::Int(
                    if overflow {
                        saturated(op, b, int, self.cx.platform())
                    } else {
                        bits
                    },
                    int,
                ))
            }
            (
                "unchecked_add" | "unchecked_sub" | "unchecked_mul" | "unchecked_div"
                | "unchecked_rem",
                &[Value::Int(a, int), Value::Int(b, _)],
            ) => int_arith(op_of(name), a, b, int, self.cx.platform())
                .map(|bits| Value::Int(bits, int))
                .or_else(fault),
            ("exact_div", &[Value::Int(a, int), Value::Int(b, _)]) => {
                let rem = int_arith(BinOp::Rem, a, b, int, self.cx.platform())
                    .map_err(|m| self.error(file, node, m))?;
                if rem != 0 {
                    return fault(EXACT);
                }
                int_arith(BinOp::Div, a, b, int, self.cx.platform())
                    .map(|bits| Value::Int(bits, int))
                    .or_else(fault)
            }
            ("unchecked_shl" | "unchecked_shr", &[Value::Int(a, int), Value::Int(amount, by)]) => {
                let amount = if by.is_signed() {
                    signed(amount, by, self.cx.platform())
                } else {
                    (amount & mask(by, self.cx.platform())) as i128
                };
                if amount < 0 || amount >= i128::from(int.bits(self.cx.platform())) {
                    return fault(SHIFT);
                }
                let amount = amount as u32;
                let bits = match (name, int.is_signed()) {
                    ("unchecked_shl", _) => a << amount,
                    (_, true) => (signed(a, int, self.cx.platform()) >> amount) as u128,
                    (_, false) => (a & mask(int, self.cx.platform())) >> amount,
                };
                Ok(Value::Int(bits & mask(int, self.cx.platform()), int))
            }
            ("ub_checks" | "overflow_checks", []) => Ok(Value::Bool(true)),
            // rustc's compile-time evaluation knows no value statically.
            ("is_val_statically_known", &[_]) => Ok(Value::Bool(false)),
            // The compile-time function on the tuple's elements.
            ("const_eval_select", &[tuple, Value::Fn(in_const), _]) => {
                let Some(elements) = self.select_elements(tuple) else {
                    return Err(self.error(file, node, NOT_CONSTANT));
                };
                self.call_value(file, node, in_const, &elements, depth)
            }
            ("assume", &[Value::Bool(holds)]) => match holds {
                true => Ok(Value::Unit),
                false => fault(ASSUME),
            },
            ("size_of" | "align_of", []) if targs.len() == 1 => match self.layout(targs[0], 0) {
                Ok(lay) => Ok(Value::Int(
                    u128::from(if name == "size_of" {
                        lay.size
                    } else {
                        lay.align
                    }),
                    IntTy::Usize,
                )),
                Err(error) => Err(self.layout_error(file, node, error, false)),
            },
            // `builtin # offset_of`'s step called directly.
            ("offset_of", &[Value::Int(variant, _), Value::Int(field, _)]) if targs.len() == 1 => {
                let (Ok(variant), Ok(field)) = (u32::try_from(variant), u32::try_from(field))
                else {
                    return fault(FIELD_BOUNDS);
                };
                match self.field_offset(targs[0], variant, field) {
                    Ok(offset) => Ok(Value::Int(u128::from(offset), IntTy::Usize)),
                    Err(error) => Err(self.layout_error(file, node, error, false)),
                }
            }
            ("transmute" | "transmute_unchecked", &[v]) if targs.len() == 2 => {
                self.transmute(file, node, name == "transmute", (targs[0], targs[1]), v)
            }
            ("ptr_metadata", &[v]) if targs.len() == 2 => self
                .ptr_metadata(targs[0], v)
                .map_or_else(|| fault(NOT_CONSTANT), Ok),
            ("aggregate_raw_ptr", &[data, meta]) if targs.len() == 3 => {
                if let Some(value) = self.aggregate_thin((targs[1], targs[0]), data) {
                    Ok(value)
                } else {
                    match self.aggregate_slice(targs[0], data, meta) {
                        Ok(Some(value)) => Ok(value),
                        Ok(None) => fault(NOT_IMPLEMENTED),
                        Err(LErr::Stop(Stop::Need(dep))) => Err(Stop::Need(dep)),
                        Err(_) => fault(NOT_IMPLEMENTED),
                    }
                }
            }
            ("offset" | "arith_offset", &[ptr, count]) if (1..=2).contains(&targs.len()) => {
                let wrapped = name == "arith_offset";
                let pointee = if wrapped {
                    Some(targs[0])
                } else {
                    self.pointee_ty(targs[0])
                };
                match pointee {
                    Some(p) => self
                        .ptr_offset(wrapped, p, ptr, count)
                        .map_err(|msg| self.error(file, node, msg)),
                    None => fault(NOT_IMPLEMENTED),
                }
            }
            ("assert_inhabited", []) if targs.len() == 1 => match self.inhabited(targs[0], 0) {
                Ok(true) => Ok(Value::Unit),
                Ok(false) => fault(UNINHABITED),
                Err(error) => Err(self.layout_error(file, node, error, false)),
            },
            ("assert_zero_valid" | "assert_mem_uninitialized_valid", []) if targs.len() == 1 => {
                let fill = u8::from(name != "assert_zero_valid");
                let valid = self
                    .inhabited(targs[0], 0)
                    .and_then(|inhabited| match inhabited {
                        true => self.init_valid(targs[0], fill, 0),
                        false => Ok(false),
                    });
                match valid {
                    Ok(true) => Ok(Value::Unit),
                    Ok(false) => fault(NOT_IMPLEMENTED),
                    Err(error) => Err(self.layout_error(file, node, error, false)),
                }
            }
            ("write_bytes", &[dst, Value::Int(byte, _), Value::Int(count, _)])
                if targs.len() == 1 =>
            {
                let count =
                    u64::try_from(count).map_err(|_| self.error(file, node, NOT_CONSTANT))?;
                self.write_bytes(file, node, (dst, targs[0]), byte as u8, count)
            }
            // `mem::replace`'s read and write.
            ("read_via_copy", &[v]) if targs.len() == 1 => match v {
                Value::Mut(p) => self
                    .load(file, node, p, targs[0])
                    .and_then(|v| self.owned(file, node, v)),
                Value::Ref(at) => match self.slice_ptr_cell(at) {
                    Some(cell) => Ok(self.get(cell)),
                    None => fault(super::constval::OUT_OF_BOUNDS),
                },
                _ => fault(NOT_IMPLEMENTED),
            },
            ("write_via_move", &[Value::Mut(p), v]) if targs.len() == 1 => {
                let place = self.pointee(file, node, p)?;
                self.store_place(file, node, place, targs[0], v)?;
                Ok(Value::Unit)
            }
            ("simd_splat", &[v]) if targs.len() == 2 => self
                .simd_splat(targs[0], v)
                .map_or_else(|| fault(NOT_CONSTANT), Ok),
            // core's `const fn` float methods.
            (_, &[a, b]) if let Some(op) = algebraic(name) => self.combine(file, node, op, a, b),
            (_, &[Value::Float(_, float @ (FloatTy::F32 | FloatTy::F64)), ..]) => {
                let wide = float == FloatTy::F64;
                let bits = values.iter().map(|v| match *v {
                    Value::Float(x, f) if f == float && wide => Some(u128::from(x.to_bits())),
                    Value::Float(x, f) if f == float => Some(u128::from((x as f32).to_bits())),
                    _ => None,
                });
                match bits
                    .collect::<Option<Vec<u128>>>()
                    .and_then(|args| float_kernel(name, wide, &args))
                {
                    Some(r) if wide => Ok(Value::Float(f64::from_bits(r as u64), float)),
                    Some(r) => Ok(Value::Float(f64::from(f32::from_bits(r as u32)), float)),
                    None => fault(NOT_IMPLEMENTED),
                }
            }
            _ => fault(NOT_IMPLEMENTED),
        }
    }

    /// `builtin # offset_of` expression `node`: its steps' field offsets
    /// in the constant layouts ([`super::offsetof`]), summed.
    pub(super) fn offset_of(&self, file: u32, node: NodeId) -> EResult<Value> {
        let types = &self.cx.out.types;
        let mut total = 0u64;
        for &(_, fact) in self.cx.facts_at(file, node) {
            let super::Fact::OffsetStep {
                callee,
                variant,
                field,
            } = fact
            else {
                continue;
            };
            let super::ty::TyKind::FnItem { targs, .. } = types.kind(callee) else {
                return Err(self.error(file, node, NOT_CONSTANT));
            };
            let &[container] = types.list(targs) else {
                return Err(self.error(file, node, NOT_CONSTANT));
            };
            self.step()?;
            let offset = self
                .field_offset(self.here(container), variant, field)
                .map_err(|e| self.layout_error(file, node, e, false))?;
            total = total
                .checked_add(offset)
                .ok_or_else(|| self.error(file, node, NOT_CONSTANT))?;
        }
        Ok(Value::Int(u128::from(total), IntTy::Usize))
    }

    /// `transmute::<src, dst>(value)`: `value`'s image of `src`'s
    /// constant layout read as `dst` ([`super::constlayout`]).
    fn transmute(
        &self,
        file: u32,
        node: NodeId,
        checked: bool,
        (src, dst): (MTy, MTy),
        value: Value,
    ) -> EResult<Value> {
        if let Some(value) = self.pointer_transmute((src, dst), value) {
            return Ok(value);
        }
        if let Value::Ref(at) = value
            && let Some(reinterpreted) = self.ref_value_transmute(file, node, (src, dst), at)?
        {
            return Ok(reinterpreted);
        }
        // A checked transmute's layouts are its typing's (their errors
        // at the call).
        let fail = |error: LErr| Err(self.layout_error(file, node, error, checked));
        let (from, to) = match (self.layout(src, 0), self.layout(dst, 0)) {
            (Ok(from), Ok(to)) => (from.size, to.size),
            (Err(error), _) | (_, Err(error)) => return fail(error),
        };
        if from != to {
            return fail(LErr::Fail(if checked {
                TRANSMUTE_SIZES
            } else {
                REINTERPRET
            }));
        }
        if from > MAX_BYTES {
            return fail(LErr::Fail(NOT_CONSTANT));
        }
        let mut image = Image::new(from, self.cx.platform());
        if let Err(error) = self.encode(value, src, &mut image, 0, 0) {
            return fail(error);
        }
        self.decode(dst, &image, 0, 0).or_else(fail)
    }

    /// `ptr_metadata::<P, M>(ptr)` (core's `ptr::metadata`) of a pointer
    /// to `pointee`: a slice's or string's length, `()` for a thin
    /// pointee; `None` for another (an object's vtable) or a referent
    /// this machine does not hold.
    fn ptr_metadata(&self, pointee: MTy, value: Value) -> Option<Value> {
        let m = self.resolve(pointee)?;
        let types = &self.cx.out.types;
        if !matches!(types.kind(m.ty), super::ty::TyKind::Slice(_)) && m.ty != super::ty::STR {
            return self
                .is_thin(m)
                .then(|| Value::Tuple(self.push(Value::Unit), 0));
        }
        let Value::Ref(at) = value else {
            return None;
        };
        match self.get(at) {
            Value::Str(_, len) | Value::Array(_, len) => {
                Some(Value::Int(u128::from(len), IntTy::Usize))
            }
            Value::Repeat(_, count) => Some(Value::Int(u128::from(count), IntTy::Usize)),
            _ => None,
        }
    }

    /// `aggregate_raw_ptr::<P, D, M>(data, meta)` (core's
    /// `ptr::from_raw_parts`) for a thin `P`, of data pointer type `src`:
    /// the data pointer, opaque as it was (`ptr::null_mut()`'s address;
    /// the constant machine computes addresses, [`Value::Ptr`]) or the
    /// same referent for the same closed pointee. `None` for a wide
    /// pointer or another pointee.
    fn aggregate_thin(&self, (src, dst): (MTy, MTy), data: Value) -> Option<Value> {
        let m = self.resolve(dst)?;
        let super::ty::TyKind::Pointer { pointee, .. } = self.cx.out.types.kind(m.ty) else {
            return None;
        };
        if !self.is_thin(MTy {
            ty: pointee,
            env: m.env,
        }) {
            return None;
        }
        match data {
            Value::Ptr | Value::Address(_) => Some(data),
            _ => self.pointer_transmute((src, dst), data),
        }
    }

    /// Preserves a `Value::Ref` pointer across a cast from `from` to `to`:
    /// same pointee keeps `at` (and any `SlicePtr` metadata), casting a
    /// slice, array or `str` pointer to its element pointer produces an
    /// `Elements` `SlicePtr` at byte offset 0 without expanding bytes, and
    /// reinterpreting an immutable pointer inside the constant machine
    /// retargets the underlying allocation at its byte offset as read-only
    /// storage.
    pub(super) fn cast_ref_ptr(&self, from: MTy, to: MTy, at: u32) -> Result<Option<Value>, LErr> {
        let Some(from_p) = self.pointee_ty(from).and_then(|p| self.resolve(p)) else {
            return Ok(None);
        };
        let Some(to_p) = self.pointee_ty(to).and_then(|p| self.resolve(p)) else {
            return Ok(None);
        };
        if self.same_ty(from_p, to_p, 0) {
            return Ok(Some(Value::Ref(at)));
        }
        let types = &self.cx.out.types;
        let elem = match types.kind(from_p.ty) {
            super::ty::TyKind::Slice(e)
            | super::ty::TyKind::Array { elem: e, .. }
            | super::ty::TyKind::ArrayN { elem: e, .. } => Some(MTy {
                ty: e,
                env: from_p.env,
            }),
            _ if from_p.ty == super::ty::STR => Some(MTy::closed(super::ty::U8)),
            _ => None,
        };
        if let Some(elem) = elem
            && self.same_ty(elem, to_p, 0)
        {
            return self.slice_elem_ptr(at, from_p, to_p);
        }
        // Transparent single-field DST wrapper casts (`&[T::ULE] as *const ZeroSlice<T>`
        // and back).
        let mark = self.env_mark();
        if let Some((variant, field)) = self.transparent_single_field(to_p)
            && self.same_ty(from_p, field, 0)
        {
            self.env_release(mark);
            return Ok(Some(Value::Ref(self.push(Value::Adt(variant, at)))));
        }
        self.env_release(mark);
        let mark = self.env_mark();
        if let Some((variant, field)) = self.transparent_single_field(from_p)
            && self.same_ty(field, to_p, 0)
            && let Value::Adt(v, inner) = self.get(at)
            && v == variant
        {
            self.env_release(mark);
            return Ok(Some(Value::Ref(inner)));
        }
        self.env_release(mark);
        // Reinterpreting an immutable pointer (`&[u8; N] as *const [u8; N] as
        // *const [AsciiByte; N]`, `self.bytes.as_ptr() as *const [u8; N]`, or
        // `bytes.as_ptr() as *const T::ULE`): retarget the underlying
        // allocation at its byte offset as read-only storage so a dereference
        // or `from_raw_parts` decodes `to_p` from its byte image.
        if let Some(sp) = self.arena.borrow().slice_ptrs.get(&at).copied() {
            if sp.byte_offset < 0 {
                return Ok(None);
            }
            if sp.view == super::discr::PtrView::Elements && sp.origin_ty != crate::names::NONE {
                let p = super::constmem::Pointer {
                    at: sp.origin,
                    serial: crate::names::NONE,
                    ty: sp.origin_ty,
                    env: sp.origin_env,
                    align: 0,
                    readonly: true,
                    offset: sp.byte_offset as u64,
                };
                return Ok(Some(Value::Mut(p)));
            }
            if self.machine.borrow().active()
                && let Some(cell) = self.slice_ptr_cell(at)
            {
                let p = super::constmem::Pointer {
                    readonly: true,
                    ..self.pointer_to(super::constmem::Place::plain(
                        super::constframe::Slot::Arena(cell),
                    ))
                };
                return Ok(Some(Value::Mut(self.retarget(p, from_p, to_p))));
            }
            return Ok(None);
        }
        if self.machine.borrow().active() && !matches!(self.get(at), Value::Str(..)) {
            let p = super::constmem::Pointer {
                readonly: true,
                ..self.pointer_to(super::constmem::Place::plain(
                    super::constframe::Slot::Arena(at),
                ))
            };
            return Ok(Some(Value::Mut(self.retarget(p, from_p, to_p))));
        }
        Ok(None)
    }

    /// If `m` resolves to a `#[repr(transparent)]` single-field struct,
    /// returns `(variant, field_type)` (the caller must release `env_mark`).
    fn transparent_single_field(&self, m: MTy) -> Option<(u32, MTy)> {
        let m = self.resolve(m)?;
        let super::ty::TyKind::Adt { def, targs, .. } = self.cx.out.types.kind(m.ty) else {
            return None;
        };
        let adts = &self.cx.out.records;
        let adt = adts.adts[self.adt_index(def).ok()? as usize];
        if adt.is_enum || adt.is_union || !adt.repr.transparent {
            return None;
        }
        let variant = adt.first;
        let fields = adts.variant_fields(variant);
        if fields.len() != 1 {
            return None;
        }
        let env = self.push_env(targs, m.env);
        Some((
            variant,
            MTy {
                ty: fields[0].ty,
                env,
            },
        ))
    }

    /// Creates a thin `Elements` pointer at byte offset 0 into immutable
    /// array, repeat or `str` referent `at`, without expanding strings or
    /// repeats into per-byte arena values.
    fn slice_elem_ptr(&self, at: u32, from_p: MTy, elem_ty: MTy) -> Result<Option<Value>, LErr> {
        let Some(cell) = self.slice_ptr_cell(at) else {
            return Ok(None);
        };
        let count = match self.get(cell) {
            Value::Array(_, len) | Value::Str(_, len) => u64::from(len),
            Value::Repeat(_, count) => count,
            _ => return Ok(None),
        };
        let elem_size = self.layout(elem_ty, 0)?.size;
        let Some(alloc_bytes) = count.checked_mul(elem_size) else {
            return Ok(None);
        };
        let (origin_ty, origin_env) =
            if self.machine.borrow().active() || from_p.env != crate::names::NONE {
                let kept = self.kept(from_p);
                (kept.ty, kept.env)
            } else if !self.cx.out.types.has_params(from_p.ty) {
                (from_p.ty, crate::names::NONE)
            } else {
                (crate::names::NONE, crate::names::NONE)
            };
        let slot = self.push(Value::Ptr);
        self.arena.borrow_mut().slice_ptrs.insert(
            slot,
            super::discr::SlicePtr {
                origin: cell,
                byte_offset: 0,
                alloc_bytes,
                elem_size,
                origin_ty,
                origin_env,
                view: super::discr::PtrView::Elements,
            },
        );
        Ok(Some(Value::Ref(slot)))
    }

    /// Resolves `at` for dereferencing a `Value::Ref(at)`: returns `at`
    /// itself for ordinary references, or the element's arena slot for a
    /// `SlicePtr` when in bounds (resolving a single byte lazily for `Str`).
    pub(super) fn slice_ptr_cell(&self, at: u32) -> Option<u32> {
        let Some(sp) = self.arena.borrow().slice_ptrs.get(&at).copied() else {
            return Some(at);
        };
        if sp.elem_size == 0 {
            return match sp.view {
                super::discr::PtrView::Single => Some(sp.origin),
                super::discr::PtrView::Elements => match self.get(sp.origin) {
                    Value::Array(first, len) if len > 0 => Some(first),
                    Value::Repeat(elem, _) => Some(elem),
                    _ => Some(self.push(Value::Unit)),
                },
            };
        }
        if sp.byte_offset < 0 {
            return None;
        }
        let off = sp.byte_offset as u64;
        if off
            .checked_add(sp.elem_size)
            .is_none_or(|e| e > sp.alloc_bytes)
            || !off.is_multiple_of(sp.elem_size)
        {
            return None;
        }
        let idx = off / sp.elem_size;
        match sp.view {
            super::discr::PtrView::Single => (idx == 0).then_some(sp.origin),
            super::discr::PtrView::Elements => match self.get(sp.origin) {
                Value::Array(first, len) if idx < u64::from(len) => Some(first + idx as u32),
                Value::Repeat(elem, count) if idx < count => Some(elem),
                Value::Str(start, len) if idx < u64::from(len) => {
                    let byte = self.arena.borrow().bytes[(u64::from(start) + idx) as usize];
                    Some(self.push(Value::Int(u128::from(byte), IntTy::U8)))
                }
                _ => None,
            },
        }
    }

    /// The `SlicePtr` view of immutable thin pointer `value` for pointee type
    /// `pointee` (with byte size `elem_size`): an existing `SlicePtr`, or a
    /// `Single` pointer to the whole value stored in `at`.
    fn slice_ptr_of(&self, value: Value, elem_size: u64) -> Option<super::discr::SlicePtr> {
        let Value::Ref(at) = value else {
            return None;
        };
        if let Some(&sp) = self.arena.borrow().slice_ptrs.get(&at) {
            return Some(sp);
        }
        Some(super::discr::SlicePtr {
            origin: at,
            byte_offset: 0,
            alloc_bytes: elem_size,
            elem_size,
            origin_ty: crate::names::NONE,
            origin_env: crate::names::NONE,
            view: super::discr::PtrView::Single,
        })
    }

    /// `intrinsics::offset` (checked, `!wrapped`) and `intrinsics::arith_offset`
    /// (wrapping, `wrapped`) on an immutable thin pointer to `pointee`.
    fn ptr_offset(
        &self,
        wrapped: bool,
        pointee: MTy,
        ptr: Value,
        count: Value,
    ) -> Result<Value, &'static str> {
        let Value::Int(bits, by) = count else {
            return Err(NOT_IMPLEMENTED);
        };
        let step = if by.is_signed() {
            signed(bits, by, self.cx.platform())
        } else {
            (bits & mask(by, self.cx.platform())) as i128
        };
        if step == 0 {
            return Ok(ptr);
        }
        let elem_size = self.layout(pointee, 0).map_err(|_| NOT_IMPLEMENTED)?.size;
        let sp = self.slice_ptr_of(ptr, elem_size).ok_or(NOT_IMPLEMENTED)?;
        let next = if elem_size == 0 {
            if !wrapped && i64::try_from(step).is_err() {
                return Err(super::constval::OUT_OF_BOUNDS);
            }
            sp.byte_offset
        } else if wrapped {
            let delta = (step as i64).wrapping_mul(elem_size as i64);
            sp.byte_offset.wrapping_add(delta)
        } else {
            let delta = step
                .checked_mul(i128::from(elem_size))
                .ok_or(super::constval::OUT_OF_BOUNDS)?;
            let _ = i64::try_from(delta).map_err(|_| super::constval::OUT_OF_BOUNDS)?;
            let next = i128::from(sp.byte_offset)
                .checked_add(delta)
                .ok_or(super::constval::OUT_OF_BOUNDS)?;
            if next < 0 || next > i128::from(sp.alloc_bytes) {
                return Err(super::constval::OUT_OF_BOUNDS);
            }
            next as i64
        };
        let slot = self.push(Value::Ptr);
        self.arena.borrow_mut().slice_ptrs.insert(
            slot,
            super::discr::SlicePtr {
                byte_offset: next,
                ..sp
            },
        );
        Ok(Value::Ref(slot))
    }

    /// A zero-sized value cell of type `elem_ty` for ZST `from_raw_parts`.
    fn zst_elem_cell(&self, data: Value, elem_ty: MTy) -> Option<u32> {
        if let Value::Ref(at) = data {
            if let Some(sp) = self.arena.borrow().slice_ptrs.get(&at).copied() {
                match sp.view {
                    super::discr::PtrView::Single => return Some(sp.origin),
                    super::discr::PtrView::Elements => match self.get(sp.origin) {
                        Value::Array(first, len) if len > 0 => return Some(first),
                        Value::Repeat(elem, _) => return Some(elem),
                        _ => {}
                    },
                }
            } else {
                return Some(at);
            }
        }
        let val = self
            .decode(elem_ty, &Image::new(0, self.cx.platform()), 0, 0)
            .ok()?;
        Some(self.push(val))
    }

    /// `aggregate_raw_ptr::<*const [T] | *const str, *const T, usize>(data, meta)`.
    fn aggregate_slice(&self, dst: MTy, data: Value, meta: Value) -> Result<Option<Value>, LErr> {
        let Some(m) = self.resolve(dst) else {
            return Ok(None);
        };
        let super::ty::TyKind::Pointer { pointee, .. } = self.cx.out.types.kind(m.ty) else {
            return Ok(None);
        };
        let Some(pointee) = self.resolve(MTy {
            ty: pointee,
            env: m.env,
        }) else {
            return Ok(None);
        };
        let is_str = pointee.ty == super::ty::STR;
        let elem_ty = if is_str {
            MTy::closed(super::ty::U8)
        } else if let super::ty::TyKind::Slice(e) = self.cx.out.types.kind(pointee.ty) {
            MTy {
                ty: e,
                env: pointee.env,
            }
        } else {
            return Ok(None);
        };
        let Value::Int(count, _) = meta else {
            return Ok(None);
        };
        let Ok(count) = u64::try_from(count) else {
            return Ok(None);
        };
        if count == 0 {
            return Ok(match data {
                Value::Address(0) => None,
                Value::Ref(_) | Value::Ptr | Value::Mut(_) | Value::Address(_) => {
                    let empty = if is_str {
                        Value::Str(0, 0)
                    } else {
                        Value::Array(0, 0)
                    };
                    Some(Value::Ref(self.push(empty)))
                }
                _ => None,
            });
        }
        let elem_size = self.layout(elem_ty, 0)?.size;
        if elem_size == 0 {
            return Ok(match data {
                Value::Address(0) => None,
                Value::Ref(_) | Value::Ptr | Value::Mut(_) | Value::Address(_) => {
                    let Some(cell) = self.zst_elem_cell(data, elem_ty) else {
                        return Ok(None);
                    };
                    Some(Value::Ref(self.push(Value::Repeat(cell, count))))
                }
                _ => None,
            });
        }
        let Some(need_bytes) = count.checked_mul(elem_size) else {
            return Ok(None);
        };
        if let Value::Mut(p) = data {
            let slot = match p.serial {
                crate::names::NONE => super::constframe::Slot::Arena(p.at),
                serial => {
                    if self.local_serial(p.at) != Some(serial) {
                        return Ok(None);
                    }
                    super::constframe::Slot::Local(p.at)
                }
            };
            return self.reinterpret_slice(
                self.read(slot),
                MTy {
                    ty: p.ty,
                    env: p.env,
                },
                p.offset,
                (elem_ty, elem_size, count, need_bytes, is_str),
            );
        }
        let Some(sp) = self.slice_ptr_of(data, elem_size) else {
            return Ok(None);
        };
        if sp.byte_offset < 0 {
            return Ok(None);
        }
        let start_byte = sp.byte_offset as u64;
        if start_byte
            .checked_add(need_bytes)
            .is_none_or(|end| end > sp.alloc_bytes)
            || !start_byte.is_multiple_of(elem_size)
        {
            return Ok(None);
        }
        let elem_off = start_byte / elem_size;
        let referent = match sp.view {
            super::discr::PtrView::Single => {
                if elem_off != 0 || count != 1 {
                    return Ok(None);
                }
                if !is_str {
                    Value::Array(sp.origin, 1)
                } else {
                    let Value::Int(b, _) = self.get(sp.origin) else {
                        return Ok(None);
                    };
                    let mut arena = self.arena.borrow_mut();
                    let Ok(start) = u32::try_from(arena.bytes.len()) else {
                        return Ok(None);
                    };
                    if start.checked_add(1).is_none() {
                        return Ok(None);
                    }
                    arena.bytes.push(b as u8);
                    Value::Str(start, 1)
                }
            }
            super::discr::PtrView::Elements if sp.elem_size != elem_size => {
                if sp.origin_ty == crate::names::NONE {
                    return Ok(None);
                }
                return self.reinterpret_slice(
                    self.get(sp.origin),
                    MTy {
                        ty: sp.origin_ty,
                        env: sp.origin_env,
                    },
                    start_byte,
                    (elem_ty, elem_size, count, need_bytes, is_str),
                );
            }
            super::discr::PtrView::Elements => match self.get(sp.origin) {
                Value::Str(s, len) if elem_size == 1 => {
                    if elem_off
                        .checked_add(count)
                        .is_none_or(|e| e > u64::from(len))
                    {
                        return Ok(None);
                    }
                    let Some(start) = u64::from(s)
                        .checked_add(elem_off)
                        .and_then(|v| u32::try_from(v).ok())
                    else {
                        return Ok(None);
                    };
                    let Ok(len) = u32::try_from(count) else {
                        return Ok(None);
                    };
                    Value::Str(start, len)
                }
                Value::Array(first, len) => {
                    if elem_off
                        .checked_add(count)
                        .is_none_or(|e| e > u64::from(len))
                    {
                        return Ok(None);
                    }
                    let (Ok(off), Ok(len)) = (u32::try_from(elem_off), u32::try_from(count)) else {
                        return Ok(None);
                    };
                    let Some(first) = first.checked_add(off) else {
                        return Ok(None);
                    };
                    if !is_str {
                        Value::Array(first, len)
                    } else {
                        let Some(s) = self.materialize_array_str(first, len) else {
                            return Ok(None);
                        };
                        s
                    }
                }
                Value::Repeat(elem, orig) => {
                    if elem_off.checked_add(count).is_none_or(|e| e > orig) {
                        return Ok(None);
                    }
                    if !is_str {
                        Value::Repeat(elem, count)
                    } else {
                        let Some(s) = self.materialize_repeat_str(elem, count) else {
                            return Ok(None);
                        };
                        s
                    }
                }
                _ => return Ok(None),
            },
        };
        Ok(Some(Value::Ref(self.push(referent))))
    }

    /// Decodes a reinterpreted slice (`bytes.as_ptr() as *const T::ULE`) of
    /// `count` elements of `elem_ty` (each `elem_size` bytes, `need_bytes`
    /// total) from `storage` starting at byte `offset`.
    fn reinterpret_slice(
        &self,
        storage_val: Value,
        storage: MTy,
        offset: u64,
        (elem_ty, elem_size, count, need_bytes, is_str): (MTy, u64, u64, u64, bool),
    ) -> Result<Option<Value>, LErr> {
        if need_bytes > MAX_BYTES {
            return Ok(None);
        }
        let Ok(len) = u32::try_from(count) else {
            return Ok(None);
        };
        let image = self.slice_storage_image(storage_val, storage, offset, need_bytes)?;
        let referent = if is_str {
            if elem_size != 1 {
                return Ok(None);
            }
            let Some(bytes) = image.raw_bytes(offset, need_bytes) else {
                return Ok(None);
            };
            let mut arena = self.arena.borrow_mut();
            let Ok(start) = u32::try_from(arena.bytes.len()) else {
                return Ok(None);
            };
            if start.checked_add(len).is_none() {
                return Ok(None);
            }
            arena.bytes.extend_from_slice(bytes);
            Value::Str(start, len)
        } else {
            let mut items = Vec::with_capacity(len as usize);
            for i in 0..count {
                let Some(at) = i.checked_mul(elem_size).and_then(|d| offset.checked_add(d)) else {
                    return Ok(None);
                };
                items.push(self.decode(elem_ty, &image, at, 0)?);
            }
            Value::Array(self.push_all(&items), len)
        };
        Ok(Some(Value::Ref(self.push(referent))))
    }

    /// Reinterprets the referent of an immutable thin reference transmuted
    /// between distinct equal-sized pointee types (`&[AsciiByte; N]` to
    /// `&[u8; N]` in `tinystr`), propagating layout dependencies (`Stop::Need`)
    /// and falling back to pointer-image transmutation when encoding does not
    /// apply.
    fn ref_value_transmute(
        &self,
        file: u32,
        node: NodeId,
        (src, dst): (MTy, MTy),
        at: u32,
    ) -> EResult<Option<Value>> {
        use super::ty::TyKind;
        let types = &self.cx.out.types;
        let shared_pointee = |m: MTy| {
            let r = self.resolve(m)?;
            match types.kind(r.ty) {
                TyKind::Reference {
                    mutable: false,
                    referent,
                    ..
                } => self.resolve(MTy {
                    ty: referent,
                    env: r.env,
                }),
                _ => None,
            }
        };
        let (Some(from_p), Some(to_p)) = (shared_pointee(src), shared_pointee(dst)) else {
            return Ok(None);
        };
        if self.same_ty(from_p, to_p, 0) || !self.is_thin(from_p) || !self.is_thin(to_p) {
            return Ok(None);
        }
        let (from_size, to_size) = match (self.layout(from_p, 0), self.layout(to_p, 0)) {
            (Ok(a), Ok(b)) => (a.size, b.size),
            (Err(LErr::Stop(Stop::Need(dep))), _) | (_, Err(LErr::Stop(Stop::Need(dep)))) => {
                return Err(Stop::Need(dep));
            }
            _ => return Ok(None),
        };
        if from_size != to_size || from_size > MAX_BYTES {
            return Ok(None);
        }
        let Some(cell) = self.slice_ptr_cell(at) else {
            return Ok(None);
        };
        match self.reinterpret_read(file, node, self.get(cell), from_p, to_p) {
            Ok(decoded) => Ok(Some(Value::Ref(self.push(decoded)))),
            Err(Stop::Need(dep)) => Err(Stop::Need(dep)),
            Err(Stop::Fail(_) | Stop::Flow(_)) => Ok(None),
        }
    }

    /// Materializes `len` byte values from `arena.values[first..first+len]`
    /// directly into `arena.bytes` as a `Value::Str`, checking bounds and
    /// budget before writing.
    fn materialize_array_str(&self, first: u32, len: u32) -> Option<Value> {
        if u64::from(len) > MAX_BYTES {
            return None;
        }
        let end = first.checked_add(len)?;
        let mut arena = self.arena.borrow_mut();
        if (end as usize) > arena.values.len() {
            return None;
        }
        let start = u32::try_from(arena.bytes.len()).ok()?;
        let _ = start.checked_add(len)?;
        if !arena.values[first as usize..end as usize]
            .iter()
            .all(|v| matches!(v, Value::Int(..)))
        {
            return None;
        }
        arena.bytes.reserve(len as usize);
        for i in first as usize..end as usize {
            if let Value::Int(b, _) = arena.values[i] {
                arena.bytes.push(b as u8);
            }
        }
        Some(Value::Str(start, len))
    }

    /// Materializes `count` repetitions of byte cell `elem` directly into
    /// `arena.bytes` as a `Value::Str`, checking length, sum and budget
    /// before allocating.
    fn materialize_repeat_str(&self, elem: u32, count: u64) -> Option<Value> {
        if count > MAX_BYTES {
            return None;
        }
        let len = u32::try_from(count).ok()?;
        let Value::Int(b, _) = self.get(elem) else {
            return None;
        };
        let mut arena = self.arena.borrow_mut();
        let start = u32::try_from(arena.bytes.len()).ok()?;
        let new_len = start.checked_add(len)? as usize;
        arena.bytes.resize(new_len, b as u8);
        Some(Value::Str(start, len))
    }

    /// A reference or raw pointer reinterpreted as another to a referent
    /// this machine holds as a value, without its byte image: the same
    /// value for the same closed pointee, a string's bytes as a `[u8]`
    /// slice and back (core's `str::as_bytes`, `from_utf8_unchecked`);
    /// `None` for another.
    fn pointer_transmute(&self, (src, dst): (MTy, MTy), value: Value) -> Option<Value> {
        use super::ty::TyKind;
        // Transparent single-field wrappers around pointers (`NonNull<T>`,
        // `Unique<T>`, `ZeroSlice<T>`).
        let mark = self.env_mark();
        if let Some((variant, field)) = self.transparent_single_field(dst) {
            let out = self
                .pointer_transmute((src, field), value)
                .map(|inner| Value::Adt(variant, self.push(inner)));
            self.env_release(mark);
            if out.is_some() {
                return out;
            }
        } else {
            self.env_release(mark);
        }
        let mark = self.env_mark();
        if let Value::Adt(v, first) = value
            && let Some((variant, field)) = self.transparent_single_field(src)
            && v == variant
        {
            let out = self.pointer_transmute((field, dst), self.get(first));
            self.env_release(mark);
            if out.is_some() {
                return out;
            }
        } else {
            self.env_release(mark);
        }
        let Value::Ref(at) = value else {
            return None;
        };
        let types = &self.cx.out.types;
        let pointee = |m: MTy| {
            let resolved = self.resolve(m)?;
            match types.kind(resolved.ty) {
                TyKind::Reference { referent: ty, .. } | TyKind::Pointer { pointee: ty, .. } => {
                    self.resolve(MTy {
                        ty,
                        env: resolved.env,
                    })
                }
                _ => None,
            }
        };
        let (from, to) = (pointee(src)?, pointee(dst)?);
        if self.same_ty(from, to, 0) {
            return Some(value);
        }
        if let Some(&other) = self.arena.borrow().reinterpreted.get(&at) {
            return Some(Value::Ref(other));
        }
        let bytes = |m: MTy| match types.kind(m.ty) {
            TyKind::Slice(elem) => self
                .resolve(MTy {
                    ty: elem,
                    env: m.env,
                })
                .is_some_and(|e| e.ty == super::ty::U8),
            _ => false,
        };
        let referent = match self.get(at) {
            Value::Str(..) if from.ty == super::ty::STR && bytes(to) => return Some(value),
            Value::Str(..) if bytes(from) && to.ty == super::ty::STR => return Some(value),
            Value::Array(first, len) if bytes(from) && to.ty == super::ty::STR => {
                self.materialize_array_str(first, len)?
            }
            Value::Repeat(elem, count) if bytes(from) && to.ty == super::ty::STR => {
                self.materialize_repeat_str(elem, count)?
            }
            _ => return None,
        };
        let other = self.push(referent);
        self.arena.borrow_mut().reinterpreted.insert(at, other);
        Some(Value::Ref(other))
    }

    /// `simd_splat::<vector, _>(value)`: a vector whose lanes are each
    /// `value`; `None` for a type that is not a `repr(simd)` struct of an
    /// array.
    fn simd_splat(&self, vector: MTy, value: Value) -> Option<Value> {
        let types = &self.cx.out.types;
        let m = self.resolve(vector)?;
        let super::ty::TyKind::Adt { def, targs, .. } = types.kind(m.ty) else {
            return None;
        };
        let adts = &self.cx.out.records;
        let adt = adts.adts[self.adt_index(def).ok()? as usize];
        let variant = adts.variants[adt.first as usize];
        if !adt.repr.simd || adt.is_enum || variant.count != 1 {
            return None;
        }
        let mark = self.env_mark();
        let env = self.push_env(targs, m.env);
        let lanes = self
            .resolve(MTy {
                ty: adts.fields[variant.first as usize].ty,
                env,
            })
            .and_then(|field| self.array_lanes(field));
        self.env_release(mark);
        let element = self.push(value);
        Some(Value::Adt(
            adt.first,
            self.push(Value::Repeat(element, lanes?)),
        ))
    }

    /// A layout's or an image's failure: the solver's stop, a layout
    /// profile's at the crate root (outside a checked transmute's
    /// typing), any other at the call (a fault moves to its body's root).
    pub(super) fn layout_error(&self, file: u32, node: NodeId, error: LErr, at_call: bool) -> Stop {
        match error {
            LErr::Stop(stop) => stop,
            LErr::Fail(NICHE_PROFILE) if !at_call => {
                Stop::Fail(super::TypeError::new(0, 0, NICHE_PROFILE))
            }
            LErr::Fail(message) => self.error(file, node, message),
        }
    }
}

/// The operator of algebraic float intrinsic `name` (`fadd_algebraic`).
pub(crate) fn algebraic(name: &str) -> Option<BinOp> {
    Some(match name.strip_suffix("_algebraic")? {
        "fadd" => BinOp::Add,
        "fsub" => BinOp::Sub,
        "fmul" => BinOp::Mul,
        "fdiv" => BinOp::Div,
        "frem" => BinOp::Rem,
        _ => return None,
    })
}

/// The binary operator of an arithmetic intrinsic. Float intrinsic `name`
/// (`floorf64`, `round_ties_even_f32`, `fabs`, ...) over `f64` (`wide`) or
/// `f32` argument bits `args`: the result's bits as rustc's interpreter
/// computes them, or `None` for another intrinsic. The rounding kernels
/// and the fused `fma` are exact, a NaN result is the preferred quiet NaN
/// (`adjust_nan`), `fabs` and `copysign` are bitwise, and
/// `minimum_number_nsz`/`maximum_number_nsz` of equal operands (`0.0` and
/// `-0.0`) give the left one.
pub(crate) fn float_kernel(name: &str, wide: bool, args: &[u128]) -> Option<u128> {
    let kernel = match name {
        "fabs" => name,
        _ => name.strip_suffix(if wide { "f64" } else { "f32" })?,
    };
    let kernel = kernel.strip_suffix('_').unwrap_or(kernel);
    let sign = if wide { 1u128 << 63 } else { 1u128 << 31 };
    match (kernel, args) {
        ("fabs", &[x]) => return Some(x & !sign),
        ("copysign", &[x, y]) => return Some((x & !sign) | (y & sign)),
        _ => {}
    }
    if wide {
        let a: Vec<f64> = args.iter().map(|&x| f64::from_bits(x as u64)).collect();
        let r = match (kernel, a.as_slice()) {
            ("floor", &[x]) => x.floor(),
            ("ceil", &[x]) => x.ceil(),
            ("trunc", &[x]) => x.trunc(),
            ("round", &[x]) => x.round(),
            ("round_ties_even", &[x]) => x.round_ties_even(),
            ("fma", &[x, y, z]) => x.mul_add(y, z),
            ("maximum_number_nsz", &[x, y]) => {
                if x == y {
                    x
                } else {
                    x.max(y)
                }
            }
            ("minimum_number_nsz", &[x, y]) => {
                if x == y {
                    x
                } else {
                    x.min(y)
                }
            }
            _ => return None,
        };
        Some(u128::from(if r.is_nan() { f64::NAN } else { r }.to_bits()))
    } else {
        let a: Vec<f32> = args.iter().map(|&x| f32::from_bits(x as u32)).collect();
        let r = match (kernel, a.as_slice()) {
            ("floor", &[x]) => x.floor(),
            ("ceil", &[x]) => x.ceil(),
            ("trunc", &[x]) => x.trunc(),
            ("round", &[x]) => x.round(),
            ("round_ties_even", &[x]) => x.round_ties_even(),
            ("fma", &[x, y, z]) => x.mul_add(y, z),
            ("maximum_number_nsz", &[x, y]) => {
                if x == y {
                    x
                } else {
                    x.max(y)
                }
            }
            ("minimum_number_nsz", &[x, y]) => {
                if x == y {
                    x
                } else {
                    x.min(y)
                }
            }
            _ => return None,
        };
        // The quiet NaN's bits as a literal: the pinned backend's `-O1`
        // folds an `f32` constant's `to_bits` to the low word of its
        // `f64` form (the stage 1: `f32::NAN.to_bits()` is 0).
        Some(u128::from(if r.is_nan() {
            super::F32_QUIET_NAN
        } else {
            r.to_bits()
        }))
    }
}

/// Bit rotation (`rotate_left` when `left`, else `rotate_right`) of `bits`
/// by `shift` modulo `int`'s width.
fn bit_rotate(left: bool, bits: u128, shift: u128, int: IntTy, on: Platform) -> u128 {
    let width = u128::from(int.bits(on));
    let s = if left {
        shift % width
    } else {
        (width - shift % width) % width
    };
    let x = bits & mask(int, on);
    if s == 0 {
        x
    } else {
        ((x << s) | (x >> (width - s))) & mask(int, on)
    }
}

/// Funnel shift (`unchecked_funnel_shl` when `left`, else `shr`).
fn funnel_shift(
    left: bool,
    (a, b): (u128, u128),
    (shift, by): (u128, IntTy),
    int: IntTy,
    on: Platform,
) -> Result<u128, &'static str> {
    let amount = if by.is_signed() {
        signed(shift, by, on)
    } else {
        (shift & mask(by, on)) as i128
    };
    let width = u128::from(int.bits(on));
    if amount < 0 || amount >= width as i128 {
        return Err(SHIFT);
    }
    let s = amount as u128;
    let m = mask(int, on);
    let (a, b) = (a & m, b & m);
    let out = if s == 0 {
        if left { a } else { b }
    } else if left {
        (a << s) | (b >> (width - s))
    } else {
        (a << (width - s)) | (b >> s)
    };
    Ok(out & m)
}

fn op_of(name: &str) -> BinOp {
    let op = name.split('_').find_map(|word| match word {
        "add" => Some(BinOp::Add),
        "sub" => Some(BinOp::Sub),
        "mul" => Some(BinOp::Mul),
        "div" => Some(BinOp::Div),
        "rem" => Some(BinOp::Rem),
        _ => None,
    });
    op.expect("an arithmetic intrinsic's name")
}

/// `a op b` in `int` wrapped to its width, and whether the mathematical
/// result overflowed it.
fn overflowing(op: BinOp, a: u128, b: u128, int: IntTy, on: Platform) -> (u128, bool) {
    let m = mask(int, on);
    if int.is_signed() {
        let (x, y) = (signed(a, int, on), signed(b, int, on));
        let (n, wrapped) = match op {
            BinOp::Add => x.overflowing_add(y),
            BinOp::Sub => x.overflowing_sub(y),
            _ => x.overflowing_mul(y),
        };
        (n as u128 & m, wrapped || !fits(n, int, on))
    } else {
        let (a, b) = (a & m, b & m);
        let (n, wrapped) = match op {
            BinOp::Add => a.overflowing_add(b),
            BinOp::Sub => a.overflowing_sub(b),
            _ => a.overflowing_mul(b),
        };
        (n & m, wrapped || n > m)
    }
}

/// The bound a saturating `op` with right operand `b` reaches.
fn saturated(op: BinOp, b: u128, int: IntTy, on: Platform) -> u128 {
    let m = mask(int, on);
    if !int.is_signed() {
        return if op == BinOp::Add { m } else { 0 };
    }
    let (min, max) = (1u128 << (int.bits(on) - 1), m >> 1);
    let up = (signed(b, int, on) > 0) == (op == BinOp::Add);
    if up { max } else { min }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operators() {
        assert_eq!(op_of("add_with_overflow"), BinOp::Add);
        assert_eq!(op_of("wrapping_sub"), BinOp::Sub);
        assert_eq!(op_of("unchecked_rem"), BinOp::Rem);
        assert_eq!(op_of("mul_with_overflow"), BinOp::Mul);
    }

    #[test]
    fn overflowing_arithmetic() {
        let overflowing = |op, a, b, int| overflowing(op, a, b, int, Platform::default());
        let saturated = |op, b, int| saturated(op, b, int, Platform::default());
        assert_eq!(overflowing(BinOp::Add, 250, 10, IntTy::U8), (4, true));
        assert_eq!(overflowing(BinOp::Sub, 1, 2, IntTy::U8), (255, true));
        assert_eq!(overflowing(BinOp::Mul, 0x80, 0xff, IntTy::I8), (0x80, true));
        assert_eq!(overflowing(BinOp::Add, 0x7f, 1, IntTy::I8), (0x80, true));
        assert_eq!(overflowing(BinOp::Add, 1, 2, IntTy::U128), (3, false));
        assert_eq!(
            overflowing(BinOp::Add, u128::MAX, 1, IntTy::U128),
            (0, true)
        );
        assert_eq!(saturated(BinOp::Add, 0x9c, IntTy::I8), 0x80);
        assert_eq!(saturated(BinOp::Sub, 0x9c, IntTy::I8), 0x7f);
        assert_eq!(saturated(BinOp::Sub, 10, IntTy::U8), 0);
    }

    #[test]
    fn the_target_decides_where_usize_wraps() {
        let top = u128::from(u32::MAX);
        for (on, sum, least) in [
            (Platform::X86_64Linux, (top + 1, false), 1 << 63),
            (Platform::Wasm32Wasi, (0, true), 1 << 31),
        ] {
            assert_eq!(overflowing(BinOp::Add, top, 1, IntTy::Usize, on), sum);
            assert_eq!(saturated(BinOp::Sub, 1, IntTy::Isize, on), least);
        }
    }

    /// rustc's interpreter rules (probes `const-float/*`).
    #[test]
    fn float_kernels() {
        let d = |x: f64| u128::from(x.to_bits());
        let f = |x: f32| u128::from(x.to_bits());
        assert_eq!(float_kernel("floorf64", true, &[d(-2.5)]), Some(d(-3.0)));
        assert_eq!(
            float_kernel("round_ties_even_f64", true, &[d(2.5)]),
            Some(d(2.0))
        );
        assert_eq!(float_kernel("roundf32", false, &[f(-2.5)]), Some(f(-3.0)));
        assert_eq!(float_kernel("ceilf64", true, &[d(-0.5)]), Some(d(-0.0)));
        // Fused: the exact product's low bits survive the add.
        assert_eq!(
            float_kernel("fmaf64", true, &[d(0.1), d(10.0), d(-1.0)]),
            Some(d(5.551115123125783e-17))
        );
        // A NaN result is the preferred NaN; `fabs` and `copysign` keep payloads.
        assert_eq!(
            float_kernel("truncf64", true, &[0x7ff0_0000_0000_0001]),
            Some(d(f64::NAN))
        );
        assert_eq!(
            float_kernel("fabs", true, &[0xfff8_0000_0000_0123]),
            Some(0x7ff8_0000_0000_0123)
        );
        assert_eq!(
            float_kernel("fabs", false, &[0xffc0_0042]),
            Some(0x7fc0_0042)
        );
        assert_eq!(
            float_kernel("copysignf64", true, &[d(1.0), 0xfff8_0000_0000_0123]),
            Some(d(-1.0))
        );
        // Equal operands give the left one; a NaN operand the other.
        assert_eq!(
            float_kernel("maximum_number_nsz_f32", false, &[f(0.0), f(-0.0)]),
            Some(f(0.0))
        );
        assert_eq!(
            float_kernel("minimum_number_nsz_f64", true, &[d(f64::NAN), d(-1.0)]),
            Some(d(-1.0))
        );
        assert_eq!(float_kernel("floorf32", true, &[d(1.5)]), None);
        assert_eq!(float_kernel("sqrtf64", true, &[d(4.0)]), None);
    }
}
