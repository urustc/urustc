//! Machine vector operations for portable SIMD intrinsics. A vector of
//! 16, 32 or 64 bytes is one, two or four *pieces* of sixteen bytes, and a
//! `simd_*` intrinsic over it is, for each piece, the operations below
//! (LowIR's `vector`) where the machine has them with the lanes' meaning
//! of [`super::simdintrinsic`]:
//!
//! - arithmetic, comparisons and bitwise operations of two vectors: the
//!   operation of the lanes' type ([`Form`]);
//! - `simd_fma` and `simd_relaxed_fma` in a function that enables `fma`:
//!   LowIR's fused operation;
//! - `simd_neg`, `simd_fabs`, `simd_fsqrt` and the roundings to an integer;
//! - `simd_shl` and `simd_shr` by one count for all lanes, a count vector
//!   that `splat` makes;
//! - `simd_select` by a mask of lanes the same size, each all ones or
//!   zero: the bitwise choice;
//! - `simd_bitmask` into an integer: the pieces' sign bits;
//! - `simd_splat`, `simd_extract` of a known lane, and the shuffles and
//!   conversions of [`super::simdshuffle`].
//!
//! An operation that not every x86-64 processor has is used only in a
//! function that enables its feature. An operand's piece is loaded whole
//! from its value's slot, and a result's piece is stored whole to a slot of
//! the result's type. Every other intrinsic and shape expands lane by lane.

use super::Lower;
use super::aggr::Repr;
use super::func::Frame;
use super::simdkernel::Lowered;
use crate::bodies::Rvalue;
use crate::lowered::{BinOp, Inst, Operand, Ty, VecOp};
use crate::names::NONE;
use crate::types::ty::TyId;
use urc_lowir::lowir_types_h::{VectorOp, vector_is_baseline};

/// A piece's bytes.
pub(super) const PIECE: u64 = 16;

/// The lanes of a vector of whole pieces: integers of a power of two
/// bytes, or floats.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Lane {
    Int { size: u8, signed: bool },
    Single,
    Double,
}

impl Lane {
    /// The lane's size as a power of two bytes.
    pub(super) fn size(self) -> u8 {
        match self {
            Lane::Int { size, .. } => size,
            Lane::Single => 2,
            Lane::Double => 3,
        }
    }

    pub(super) fn is_float(self) -> bool {
        !matches!(self, Lane::Int { .. })
    }
}

/// A vector type of whole pieces.
#[derive(Clone, Copy)]
pub(super) struct Pieces {
    pub(super) lane: Lane,
    pub(super) count: u64,
    align: u32,
}

/// The operations that compute one piece from two.
#[derive(Clone, Copy)]
enum Form {
    /// The operation, of `b` and `a` where `exchanged`, and every bit of
    /// its result inverted where `opposite`.
    One {
        op: VecOp,
        exchanged: bool,
        opposite: bool,
    },
    /// The signed comparison of the lanes with their sign bits flipped,
    /// which orders them as unsigned.
    Unsigned {
        size: u8,
        exchanged: bool,
        opposite: bool,
    },
    /// Equality of eight-byte lanes by their halves.
    Halves { opposite: bool },
    /// Products of four-byte lanes, the even and the odd ones apart.
    Products,
}

/// The operation for lanes of `1 << size` bytes of a family that begins
/// with `first`, its operation for the shortest lanes.
fn sized(first: VectorOp, size: u8) -> VecOp {
    VecOp::new(VectorOp(first.0 + size))
}

impl Lower<'_> {
    /// SIMD intrinsic `name` over `targs` with argument values `args` and
    /// result type `result` in machine vector operations; `None` for a call
    /// that expands lane by lane.
    pub(super) fn simd_vector_call(
        &mut self,
        frame: Frame,
        name: &str,
        (targs, result): (&[TyId], TyId),
        args: &[u32],
    ) -> Option<Lowered> {
        let t = *targs.first()?;
        if name == "simd_extract" {
            return self.vector_extract(t, args);
        }
        if args.iter().any(|&v| self.f.val_slots[v as usize] == NONE) {
            return None;
        }
        let from = self.pieces(t)?;
        match (name, args) {
            ("simd_bitmask", &[v]) => self.vector_bitmask(from, result, v),
            ("simd_select", &[mask, a, b]) => {
                let of = self.pieces(*targs.get(1)?)?;
                let whole = from.lane.size() == of.lane.size() && !from.lane.is_float();
                (whole && from.count == of.count).then(|| {
                    self.vector_map(of, |this, k| {
                        let mask = this.piece(mask, k);
                        let (a, b) = (this.piece(a, k), this.piece(b, k));
                        this.vector_choice(mask, a, b)
                    })
                })
            }
            ("simd_cast" | "simd_as", &[v]) => {
                let to = self.pieces(result)?;
                self.vector_cast(name == "simd_as", (from, to), v)
            }
            ("simd_fma" | "simd_relaxed_fma", &[a, b, c]) if self.enables("fma") => {
                let double = match from.lane {
                    Lane::Single => false,
                    Lane::Double => true,
                    Lane::Int { .. } => return None,
                };
                Some(self.vector_map(from, |this, k| {
                    let operands = [a, b, c].map(|v| this.piece(v, k));
                    this.fused(Ty::V128, double, operands)
                }))
            }
            ("simd_shl" | "simd_shr", &[a, b]) => self.vector_shift(frame, name, from, (a, b)),
            (_, &[v]) => self.vector_unary(name, from, v),
            (_, &[a, b]) => {
                let form = self.vector_form(name, from.lane)?;
                let compared = matches!(
                    name,
                    "simd_eq" | "simd_ne" | "simd_lt" | "simd_le" | "simd_gt" | "simd_ge"
                );
                let to = match compared {
                    true => self.pieces(result)?,
                    false => from,
                };
                if (to.lane.size(), to.count) != (from.lane.size(), from.count) {
                    return None;
                }
                Some(self.vector_map(to, |this, k| {
                    let (a, b) = (this.piece(a, k), this.piece(b, k));
                    this.vector_binary(form, a, b)
                }))
            }
            _ => None,
        }
    }

    /// The vector type `t` as pieces; `None` for one that does not fill
    /// them.
    pub(super) fn pieces(&self, t: TyId) -> Option<Pieces> {
        let lanes = self.lanes(t)?;
        let signed = lanes.signed;
        let lane = match (lanes.ty, lanes.size) {
            (Ty::I8 | Ty::U8, 1) => Lane::Int { size: 0, signed },
            (Ty::I16 | Ty::U16, 2) => Lane::Int { size: 1, signed },
            (Ty::I32 | Ty::U32, 4) => Lane::Int { size: 2, signed },
            (Ty::I64, 8) => Lane::Int { size: 3, signed },
            (Ty::F32, 4) => Lane::Single,
            (Ty::F64, 8) => Lane::Double,
            _ => return None,
        };
        let bytes = lanes.size * lanes.count;
        let Repr::Obj { size, align, .. } = self.repr(t)? else {
            return None;
        };
        (size == bytes && matches!(bytes, 16 | 32 | 64)).then_some(Pieces {
            lane,
            count: bytes / PIECE,
            align,
        })
    }

    /// Whether the function may use `op`.
    pub(super) fn has(&self, op: VectorOp) -> bool {
        vector_is_baseline(op)
            || match op {
                VectorOp::Pcmpgtq => self.enables("sse4.2"),
                VectorOp::Pshufb => self.enables("ssse3"),
                _ => self.enables("sse4.1"),
            }
    }

    /// Piece `k` of the vector in value `v`'s slot.
    pub(super) fn piece(&mut self, v: u32, k: u64) -> Operand {
        let slot = self.f.val_slots[v as usize];
        if k == 0 {
            return self.load(Ty::V128, slot);
        }
        let base = self.slot_addr(slot);
        self.piece_at(base, k)
    }

    /// Piece `k` of the vector at address `base`.
    pub(super) fn piece_at(&mut self, base: Operand, k: u64) -> Operand {
        let at = match k {
            0 => base,
            _ => self.piece_addr(base, k),
        };
        self.load_ptr(Ty::V128, at)
    }

    fn piece_addr(&mut self, base: Operand, k: u64) -> Operand {
        let dst = self.temp();
        let offset = self.p.int(u128::from(k * PIECE));
        self.emit(Inst::Index { dst, base, offset });
        Operand::Temp(dst)
    }

    /// A vector of type `of` whose piece `k` is `f` of `k`.
    pub(super) fn vector_map(
        &mut self,
        of: Pieces,
        mut f: impl FnMut(&mut Self, u64) -> Operand,
    ) -> Lowered {
        let slot = self.obj_slot(of.count * PIECE, of.align);
        for k in 0..of.count {
            let value = f(self, k);
            if k == 0 {
                self.store(Ty::V128, value, slot);
                continue;
            }
            let base = self.slot_addr(slot);
            let ptr = self.piece_addr(base, k);
            self.emit(Inst::StorePtr {
                ty: Ty::V128,
                value,
                ptr,
            });
        }
        (None, slot)
    }

    pub(super) fn vector(&mut self, op: VecOp, a: Operand, b: Operand) -> Operand {
        let dst = self.temp();
        self.emit(Inst::Vector { dst, op, a, b });
        Operand::Temp(dst)
    }

    pub(super) fn vector_of(&mut self, op: VecOp, a: Operand) -> Operand {
        self.vector(op, a, Operand::Null)
    }

    /// The fused multiply-add of `operands`, scalars of type `ty` or
    /// `v128`s of `f64` (`double`) or `f32` lanes.
    pub(super) fn fused(&mut self, ty: Ty, double: bool, operands: [Operand; 3]) -> Operand {
        let args = self.p.args.len() as u32;
        self.p.args.extend_from_slice(&operands);
        let dst = self.temp();
        self.emit(Inst::Fused {
            dst,
            ty,
            double,
            args,
        });
        Operand::Temp(dst)
    }

    /// `a`'s bits where `mask`'s are set, else `b`'s.
    fn vector_choice(&mut self, mask: Operand, a: Operand, b: Operand) -> Operand {
        let a = self.vector(VecOp::new(VectorOp::Pand), a, mask);
        let b = self.vector(VecOp::new(VectorOp::Pandn), mask, b);
        self.vector(VecOp::new(VectorOp::Por), a, b)
    }

    /// Every bit of `a` inverted.
    fn vector_not(&mut self, a: Operand) -> Operand {
        let ones = self.vector(VecOp::new(VectorOp::Pcmpeqd), a, a);
        self.vector(VecOp::new(VectorOp::Pxor), a, ones)
    }

    /// The operations of binary intrinsic `name` on lanes `lane`.
    fn vector_form(&self, name: &str, lane: Lane) -> Option<Form> {
        let form = |op, exchanged, opposite| {
            Some(Form::One {
                op,
                exchanged,
                opposite,
            })
        };
        let bits = match name {
            "simd_and" => Some(VectorOp::Pand),
            "simd_or" => Some(VectorOp::Por),
            "simd_xor" => Some(VectorOp::Pxor),
            _ => None,
        };
        match (bits, lane) {
            (Some(op), Lane::Int { .. }) => form(VecOp::new(op), false, false),
            (_, Lane::Int { size, signed }) => self.integer_form(name, size, signed),
            (_, Lane::Single | Lane::Double) => {
                let double = u8::from(lane == Lane::Double);
                let of = |first| Some(sized(first, double));
                let compare =
                    |predicate| VecOp::with(VectorOp(VectorOp::Cmpps.0 + double), predicate);
                let op = match name {
                    "simd_add" => of(VectorOp::Addps),
                    "simd_sub" => of(VectorOp::Subps),
                    "simd_mul" => of(VectorOp::Mulps),
                    "simd_div" => of(VectorOp::Divps),
                    _ => None,
                };
                // The ordered comparisons, and the unordered `ne`.
                match (op, name) {
                    (Some(op), _) => form(op, false, false),
                    (_, "simd_eq") => form(compare(0), false, false),
                    (_, "simd_lt") => form(compare(1), false, false),
                    (_, "simd_le") => form(compare(2), false, false),
                    (_, "simd_ne") => form(compare(4), false, false),
                    (_, "simd_gt") => form(compare(1), true, false),
                    (_, "simd_ge") => form(compare(2), true, false),
                    _ => None,
                }
            }
        }
    }

    /// [`Lower::vector_form`] for integer lanes of `1 << size` bytes, past
    /// the bitwise operations.
    fn integer_form(&self, name: &str, size: u8, signed: bool) -> Option<Form> {
        let form = |op: VecOp, exchanged, opposite| {
            self.has(op.op).then_some(Form::One {
                op,
                exchanged,
                opposite,
            })
        };
        let plain = |op| form(VecOp::new(op), false, false);
        let ordered = |exchanged, opposite| match signed {
            true => form(sized(VectorOp::Pcmpgtb, size), exchanged, opposite),
            false if size < 3 || self.has(VectorOp::Pcmpgtq) => Some(Form::Unsigned {
                size,
                exchanged,
                opposite,
            }),
            false => None,
        };
        let equal = sized(VectorOp::Pcmpeqb, size);
        match name {
            "simd_add" => form(sized(VectorOp::Paddb, size), false, false),
            "simd_sub" => form(sized(VectorOp::Psubb, size), false, false),
            "simd_mul" => match size {
                1 => plain(VectorOp::Pmullw),
                2 => plain(VectorOp::Pmulld).or(Some(Form::Products)),
                _ => None,
            },
            "simd_eq" | "simd_ne" => {
                let opposite = name == "simd_ne";
                form(equal, false, opposite).or(Some(Form::Halves { opposite }))
            }
            "simd_gt" => ordered(false, false),
            "simd_le" => ordered(false, true),
            "simd_lt" => ordered(true, false),
            "simd_ge" => ordered(true, true),
            "simd_saturating_add" | "simd_saturating_sub" if size < 2 => {
                let first = match (name == "simd_saturating_add", signed) {
                    (true, true) => VectorOp::Paddsb,
                    (true, false) => VectorOp::Paddusb,
                    (false, true) => VectorOp::Psubsb,
                    (false, false) => VectorOp::Psubusb,
                };
                form(sized(first, size), false, false)
            }
            "simd_imax" | "simd_imin" if size < 3 => {
                let first = match (name == "simd_imax", signed) {
                    (true, true) => VectorOp::Pmaxsb,
                    (true, false) => VectorOp::Pmaxub,
                    (false, true) => VectorOp::Pminsb,
                    (false, false) => VectorOp::Pminub,
                };
                form(sized(first, size), false, false)
            }
            _ => None,
        }
    }

    fn vector_binary(&mut self, form: Form, a: Operand, b: Operand) -> Operand {
        match form {
            Form::One {
                op,
                exchanged,
                opposite,
            } => {
                let (a, b) = if exchanged { (b, a) } else { (a, b) };
                let value = self.vector(op, a, b);
                match opposite {
                    true => self.vector_not(value),
                    false => value,
                }
            }
            Form::Unsigned {
                size,
                exchanged,
                opposite,
            } => {
                let signs = self.vector_constant(size, 1 << ((8 << size) - 1));
                let flip = VecOp::new(VectorOp::Pxor);
                let (a, b) = (self.vector(flip, a, signs), self.vector(flip, b, signs));
                let op = sized(VectorOp::Pcmpgtb, size);
                let signed = Form::One {
                    op,
                    exchanged,
                    opposite,
                };
                self.vector_binary(signed, a, b)
            }
            Form::Halves { opposite } => {
                let halves = self.vector(VecOp::new(VectorOp::Pcmpeqd), a, b);
                let exchanged = self.vector_of(VecOp::with(VectorOp::Pshufd, 0xb1), halves);
                let value = self.vector(VecOp::new(VectorOp::Pand), halves, exchanged);
                match opposite {
                    true => self.vector_not(value),
                    false => value,
                }
            }
            Form::Products => {
                let product = VecOp::new(VectorOp::Pmuludq);
                let odd = VecOp::with(VectorOp::Psrlqi, 32);
                let even = self.vector(product, a, b);
                let (a, b) = (self.vector_of(odd, a), self.vector_of(odd, b));
                let odd = self.vector(product, a, b);
                let low = VecOp::with(VectorOp::Pshufd, 0b10_00);
                let (even, odd) = (self.vector_of(low, even), self.vector_of(low, odd));
                self.vector(VecOp::new(VectorOp::Punpckldq), even, odd)
            }
        }
    }

    /// Intrinsic `name` of the one vector `v`.
    fn vector_unary(&mut self, name: &str, of: Pieces, v: u32) -> Option<Lowered> {
        let size = of.lane.size();
        let double = u8::from(of.lane == Lane::Double);
        let sign = 1u64 << ((8 << size) - 1);
        // A constant and the operation that applies it to a float.
        let constant = match name {
            "simd_neg" if of.lane.is_float() => Some((sign, VectorOp::Pxor)),
            "simd_fabs" if of.lane.is_float() => Some((sign - 1, VectorOp::Pand)),
            _ => None,
        };
        if let Some((bits, op)) = constant {
            return Some(self.vector_map(of, |this, k| {
                let mask = this.vector_constant(size, bits);
                let x = this.piece(v, k);
                this.vector(VecOp::new(op), x, mask)
            }));
        }
        let rounded = |control| Some(VecOp::with(VectorOp(VectorOp::Roundps.0 + double), control));
        let op = match name {
            "simd_neg" => {
                let op = sized(VectorOp::Psubb, size);
                return Some(self.vector_map(of, |this, k| {
                    let x = this.piece(v, k);
                    let zero = this.vector_of(VecOp::new(VectorOp::Pzero), Operand::Null);
                    this.vector(op, zero, x)
                }));
            }
            _ if !of.lane.is_float() => None,
            "simd_fsqrt" => Some(sized(VectorOp::Sqrtps, double)),
            // The rounding directions, without the inexact exception.
            "simd_round_ties_even" => rounded(8),
            "simd_floor" => rounded(9),
            "simd_ceil" => rounded(10),
            "simd_trunc" => rounded(11),
            _ => None,
        }?;
        self.has(op.op).then(|| {
            self.vector_map(of, |this, k| {
                let x = this.piece(v, k);
                this.vector_of(op, x)
            })
        })
    }

    /// The lanes of `a` shifted by those of `b`, when they are one count.
    fn vector_shift(
        &mut self,
        frame: Frame,
        name: &str,
        of: Pieces,
        (a, b): (u32, u32),
    ) -> Option<Lowered> {
        let Lane::Int { size, signed } = of.lane else {
            return None;
        };
        let first = match (name, signed, size) {
            // Neither bytes nor signed words of eight bytes have shifts.
            (_, _, 0) | ("simd_shr", true, 3) => return None,
            ("simd_shl", ..) => VectorOp::Psllw,
            (_, true, _) => VectorOp::Psraw,
            (_, false, _) => VectorOp::Psrlw,
        };
        let (count, ty) = self.splat_count(frame, b)?;
        let count = self.zero_extended(ty, count);
        let count = self.vector_of(VecOp::new(VectorOp::Fromi64), count);
        let op = sized(first, size - 1);
        Some(self.vector_map(of, |this, k| {
            let x = this.piece(a, k);
            this.vector(op, x, count)
        }))
    }

    /// The scalar in every lane of vector value `v`, when the body makes it
    /// by the library's own `splat` ([`Lower::is_splat`]).
    fn splat_count(&self, frame: Frame, v: u32) -> Option<(Operand, Ty)> {
        let mut at = v;
        for _ in 0..4 {
            match self.b.values[frame.values + at as usize].rvalue {
                Rvalue::Constrain(inner) => at = inner,
                Rvalue::Call { callee, args, .. } if self.b.args[args as usize] == 1 => {
                    let callee = self.b.values[frame.values + callee as usize].rvalue;
                    let (Rvalue::Function(def), arg) = (callee, self.b.args[args as usize + 1])
                    else {
                        return None;
                    };
                    let Some(Repr::Scalar(ty)) = self.repr(self.val(frame, arg).0) else {
                        return None;
                    };
                    let count = self.f.vals[arg as usize]?;
                    return self.is_splat(def).then_some((count, ty));
                }
                _ => return None,
            }
        }
        None
    }

    /// Whether `def` is the core library's `splat`, which repeats its one
    /// argument in each lane.
    fn is_splat(&self, def: u32) -> bool {
        let k = self.k;
        if k.names.get(k.defs[def as usize].name) != "splat" {
            return false;
        }
        let crate_of = |def| k.imported.origin(def).map(|(krate, _)| krate);
        match crate_of(def) {
            Some(krate) => {
                let sized = k.imported.source_role(crate::metadata::LANG_ROLE, "sized");
                sized.and_then(crate_of) == Some(krate)
            }
            None => self.core,
        }
    }

    /// The sign bits of the lanes of mask `v`, the first lane's lowest, as
    /// the integer type `result`.
    fn vector_bitmask(&mut self, of: Pieces, result: TyId, v: u32) -> Option<Lowered> {
        let Some(Repr::Scalar(to)) = self.repr(result) else {
            return None;
        };
        let size = of.lane.size();
        let lanes = PIECE >> size;
        let op = match size {
            0 | 1 => VectorOp::Pmovmskb,
            2 => VectorOp::Movmskps,
            _ => VectorOp::Movmskpd,
        };
        let mut bits = Operand::Int(0);
        for k in 0..of.count {
            let mut x = self.piece(v, k);
            if size == 1 {
                // The words' signs, as the low eight bytes'.
                let zero = self.vector_of(VecOp::new(VectorOp::Pzero), Operand::Null);
                x = self.vector(VecOp::new(VectorOp::Packsswb), x, zero);
            }
            let signs = self.vector_of(VecOp::new(op), x);
            let signs = self.resize(Ty::I32, false, Ty::I64, signs);
            if k == 0 {
                bits = signs;
                continue;
            }
            let place = Operand::Int((k * lanes) as u32);
            let signs = self.bin(BinOp::Shl, Ty::I64, signs, place);
            bits = self.bin(BinOp::Or, Ty::I64, bits, signs);
        }
        Some((Some(self.resize(Ty::I64, false, to, bits)), NONE))
    }

    /// The scalar in lane `args[1]`, a constant, of vector `args[0]`.
    fn vector_extract(&mut self, t: TyId, args: &[u32]) -> Option<Lowered> {
        let &[v, idx] = args else {
            return None;
        };
        let of = self.pieces(t)?;
        let index = self.folded(self.f.vals[idx as usize]?)? as u64;
        let size = of.lane.size();
        let lanes = PIECE >> size;
        // Shorter lanes have no move of their own.
        if self.f.val_slots[v as usize] == NONE || index >= of.count * lanes || size < 2 {
            return None;
        }
        let mut x = self.piece(v, index / lanes);
        let within = (index % lanes) as u8;
        if within != 0 {
            let picks = match size {
                2 => within,
                _ => 0b11_10,
            };
            x = self.vector_of(VecOp::with(VectorOp::Pshufd, picks), x);
        }
        let to = match of.lane {
            Lane::Single => VectorOp::Tof32,
            Lane::Double => VectorOp::Tof64,
            Lane::Int { size: 2, .. } => VectorOp::Toi32,
            Lane::Int { .. } => VectorOp::Toi64,
        };
        let value = self.vector_of(VecOp::new(to), x);
        let ty = self.lanes(t)?.ty;
        let value = match to {
            VectorOp::Toi32 => self.resize(Ty::I32, false, ty, value),
            _ => value,
        };
        Some((Some(value), NONE))
    }

    /// A piece whose lanes of `1 << size` bytes are each `bits`.
    pub(super) fn vector_constant(&mut self, size: u8, bits: u64) -> Operand {
        let lane = 8u32 << size;
        let ones = u128::from(u64::MAX) / ((1u128 << lane) - 1);
        let word = self.p.int(u128::from(bits) * ones);
        self.repeated_word(word)
    }

    /// The word `word`, an `i64`, in both halves.
    fn repeated_word(&mut self, word: Operand) -> Operand {
        let half = self.vector_of(VecOp::new(VectorOp::Fromi64), word);
        self.vector(VecOp::new(VectorOp::Punpcklqdq), half, half)
    }

    /// The slot of a vector of type `t` with `x`, a scalar of type `ty`,
    /// in each lane; `None` when its lanes do not fill whole pieces.
    pub(super) fn simd_vector_splat(&mut self, t: TyId, ty: Ty, x: Operand) -> Option<u32> {
        let of = self.pieces(t)?;
        let lane = 8u32 << of.lane.size();
        // Ones at each lane's low bit.
        let ones = u128::from(u64::MAX) / ((1u128 << lane) - 1);
        let whole = match (of.lane, x) {
            (Lane::Single, _) => {
                let low = self.vector_of(VecOp::new(VectorOp::Fromf32), x);
                self.vector_of(VecOp::with(VectorOp::Pshufd, 0), low)
            }
            (Lane::Double, _) => {
                let low = self.vector_of(VecOp::new(VectorOp::Fromf64), x);
                self.vector(VecOp::new(VectorOp::Unpcklpd), low, low)
            }
            (_, Operand::Int(x)) => {
                let lane = u128::from(x) & ((1u128 << lane) - 1);
                let word = self.p.int(lane * ones);
                self.repeated_word(word)
            }
            _ if lane == 64 => self.repeated_word(x),
            // The lane repeated over a word by a multiplication.
            _ => {
                let word = self.zero_extended(ty, x);
                let ones = self.p.int(ones);
                let word = self.bin(BinOp::Mul, Ty::I64, word, ones);
                self.repeated_word(word)
            }
        };
        Some(self.vector_map(of, |_, _| whole).1)
    }

    /// Integer `x` of type `ty`, no wider than a word, as the `i64` of
    /// its bits.
    fn zero_extended(&mut self, ty: Ty, x: Operand) -> Operand {
        let unsigned = match ty {
            Ty::I8 => Ty::U8,
            Ty::I16 => Ty::U16,
            Ty::I32 => Ty::U32,
            other => other,
        };
        let mut x = x;
        if unsigned != ty {
            let dst = self.temp();
            self.emit(Inst::Copy {
                dst,
                ty: unsigned,
                a: x,
            });
            x = Operand::Temp(dst);
        }
        self.resize(unsigned, false, Ty::I64, x)
    }
}
