//! The `llvm.x86.*` intrinsics that LowIR's vector operations state, for
//! vectors of one or two pieces ([`super::simdvector`]). An intrinsic of
//! 256 bits is its operation on each half; the assembly block of
//! [`super::llvmx86`] is left to the others.
//!
//! The core library writes some vendor functions with portable operations
//! that take several steps where the machine has one instruction, which
//! LLVM finds again. A call of one is that instruction ([`LIBRARY`]).

use super::aggr::Repr;
use super::func::Frame;
use super::simdkernel::Lowered;
use super::{LResult, Lower};
use crate::lowered::{Operand, Ty, VecOp};
use crate::names::NONE;
use crate::types::ty::{TyId, TyKind};
use urc_lowir::lowir_types_h::VectorOp;

/// How an intrinsic applies its operation to its vectors.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Use {
    /// To each piece, with a constant argument as the immediate.
    Pieces,
    /// To each piece of the first vector and all of the second, a count.
    Count,
    /// To each piece, the results' low halves side by side.
    Halves,
    /// A comparison of each piece by a predicate of the VEX encoding.
    Compare,
}

/// Each intrinsic's name past `llvm.x86.`, its operation and use.
const NAMED: &[(&str, VectorOp, Use)] = {
    use Use::{Compare, Count, Halves, Pieces};
    &[
        ("sse.min.ps", VectorOp::Minps, Pieces),
        ("sse.min.ss", VectorOp::Minss, Pieces),
        ("sse.max.ps", VectorOp::Maxps, Pieces),
        ("sse.max.ss", VectorOp::Maxss, Pieces),
        ("sse.rcp.ps", VectorOp::Rcpps, Pieces),
        ("sse.rsqrt.ps", VectorOp::Rsqrtps, Pieces),
        ("sse.cmp.ps", VectorOp::Cmpps, Compare),
        ("sse.cmp.ss", VectorOp::Cmpss, Compare),
        ("sse2.min.pd", VectorOp::Minpd, Pieces),
        ("sse2.min.sd", VectorOp::Minsd, Pieces),
        ("sse2.max.pd", VectorOp::Maxpd, Pieces),
        ("sse2.max.sd", VectorOp::Maxsd, Pieces),
        ("sse2.cmp.pd", VectorOp::Cmppd, Compare),
        ("sse2.cmp.sd", VectorOp::Cmpsd, Compare),
        ("sse2.cvtps2dq", VectorOp::Cvtps2dq, Pieces),
        ("sse2.cvttps2dq", VectorOp::Cvttps2dq, Pieces),
        ("sse2.cvtpd2dq", VectorOp::Cvtpd2dq, Pieces),
        ("sse2.cvttpd2dq", VectorOp::Cvttpd2dq, Pieces),
        ("sse2.cvtsd2ss", VectorOp::Cvtsd2ss, Pieces),
        ("sse2.pmadd.wd", VectorOp::Pmaddwd, Pieces),
        ("sse2.psad.bw", VectorOp::Psadbw, Pieces),
        ("sse2.psll.w", VectorOp::Psllw, Count),
        ("sse2.psll.d", VectorOp::Pslld, Count),
        ("sse2.psll.q", VectorOp::Psllq, Count),
        ("sse2.psra.w", VectorOp::Psraw, Count),
        ("sse2.psra.d", VectorOp::Psrad, Count),
        ("sse2.psrl.w", VectorOp::Psrlw, Count),
        ("sse2.psrl.d", VectorOp::Psrld, Count),
        ("sse2.psrl.q", VectorOp::Psrlq, Count),
        ("pclmulqdq", VectorOp::Pclmulqdq, Pieces),
        ("ssse3.pshuf.b.128", VectorOp::Pshufb, Pieces),
        ("ssse3.pmadd.ub.sw.128", VectorOp::Pmaddubsw, Pieces),
        ("ssse3.pmul.hr.sw.128", VectorOp::Pmulhrsw, Pieces),
        ("ssse3.psign.b.128", VectorOp::Psignb, Pieces),
        ("ssse3.psign.w.128", VectorOp::Psignw, Pieces),
        ("ssse3.psign.d.128", VectorOp::Psignd, Pieces),
        ("sse41.dpps", VectorOp::Dpps, Pieces),
        ("sse41.dppd", VectorOp::Dppd, Pieces),
        ("sse41.insertps", VectorOp::Insertps, Pieces),
        ("sse41.phminposuw", VectorOp::Phminposuw, Pieces),
        ("sse41.round.ps", VectorOp::Roundps, Pieces),
        ("sse41.round.pd", VectorOp::Roundpd, Pieces),
        ("sse41.round.ss", VectorOp::Roundss, Pieces),
        ("sse41.round.sd", VectorOp::Roundsd, Pieces),
        ("avx.min.ps.256", VectorOp::Minps, Pieces),
        ("avx.min.pd.256", VectorOp::Minpd, Pieces),
        ("avx.max.ps.256", VectorOp::Maxps, Pieces),
        ("avx.max.pd.256", VectorOp::Maxpd, Pieces),
        ("avx.rcp.ps.256", VectorOp::Rcpps, Pieces),
        ("avx.rsqrt.ps.256", VectorOp::Rsqrtps, Pieces),
        ("avx.cmp.ps.256", VectorOp::Cmpps, Compare),
        ("avx.cmp.pd.256", VectorOp::Cmppd, Compare),
        ("avx.cvt.ps2dq.256", VectorOp::Cvtps2dq, Pieces),
        ("avx.cvtt.ps2dq.256", VectorOp::Cvttps2dq, Pieces),
        ("avx.cvt.pd2dq.256", VectorOp::Cvtpd2dq, Halves),
        ("avx.cvtt.pd2dq.256", VectorOp::Cvttpd2dq, Halves),
        ("avx.dp.ps.256", VectorOp::Dpps, Pieces),
        ("avx.round.ps.256", VectorOp::Roundps, Pieces),
        ("avx.round.pd.256", VectorOp::Roundpd, Pieces),
        ("avx2.pmadd.wd", VectorOp::Pmaddwd, Pieces),
        ("avx2.pmadd.ub.sw", VectorOp::Pmaddubsw, Pieces),
        ("avx2.pmul.hr.sw", VectorOp::Pmulhrsw, Pieces),
        ("avx2.psad.bw", VectorOp::Psadbw, Pieces),
        ("avx2.pshuf.b", VectorOp::Pshufb, Pieces),
        ("avx2.psign.b", VectorOp::Psignb, Pieces),
        ("avx2.psign.w", VectorOp::Psignw, Pieces),
        ("avx2.psign.d", VectorOp::Psignd, Pieces),
        ("avx2.psll.w", VectorOp::Psllw, Count),
        ("avx2.psll.d", VectorOp::Pslld, Count),
        ("avx2.psll.q", VectorOp::Psllq, Count),
        ("avx2.psra.w", VectorOp::Psraw, Count),
        ("avx2.psra.d", VectorOp::Psrad, Count),
        ("avx2.psrl.w", VectorOp::Psrlw, Count),
        ("avx2.psrl.d", VectorOp::Psrld, Count),
        ("avx2.psrl.q", VectorOp::Psrlq, Count),
    ]
};

/// Each vendor function's name past `_mm_` or `_mm256_`, its instruction and
/// use.
const LIBRARY: &[(&str, VectorOp, Use)] = {
    use Use::Pieces;
    &[
        ("mulhi_epi16", VectorOp::Pmulhw, Pieces),
        ("mulhi_epu16", VectorOp::Pmulhuw, Pieces),
        ("mul_epu32", VectorOp::Pmuludq, Pieces),
        ("mul_epi32", VectorOp::Pmuldq, Pieces),
        ("avg_epu8", VectorOp::Pavgb, Pieces),
        ("avg_epu16", VectorOp::Pavgw, Pieces),
        ("packs_epi16", VectorOp::Packsswb, Pieces),
        ("packs_epi32", VectorOp::Packssdw, Pieces),
        ("packus_epi16", VectorOp::Packuswb, Pieces),
        ("packus_epi32", VectorOp::Packusdw, Pieces),
        ("abs_epi8", VectorOp::Pabsb, Pieces),
        ("abs_epi16", VectorOp::Pabsw, Pieces),
        ("abs_epi32", VectorOp::Pabsd, Pieces),
        ("hadd_epi16", VectorOp::Phaddw, Pieces),
        ("hadd_epi32", VectorOp::Phaddd, Pieces),
        ("hadds_epi16", VectorOp::Phaddsw, Pieces),
        ("hsub_epi16", VectorOp::Phsubw, Pieces),
        ("hsub_epi32", VectorOp::Phsubd, Pieces),
        ("hsubs_epi16", VectorOp::Phsubsw, Pieces),
        ("hadd_ps", VectorOp::Haddps, Pieces),
        ("hadd_pd", VectorOp::Haddpd, Pieces),
        ("hsub_ps", VectorOp::Hsubps, Pieces),
        ("hsub_pd", VectorOp::Hsubpd, Pieces),
        ("addsub_ps", VectorOp::Addsubps, Pieces),
        ("addsub_pd", VectorOp::Addsubpd, Pieces),
    ]
};

/// The vendor functions that gather the signs of each piece's lanes, the
/// operation, and the lanes.
const MASKS: &[(&str, VectorOp, u64)] = &[
    ("movemask_epi8", VectorOp::Pmovmskb, 16),
    ("movemask_ps", VectorOp::Movmskps, 4),
    ("movemask_pd", VectorOp::Movmskpd, 2),
];

impl Lower<'_> {
    /// LLVM intrinsic `name` of argument values `values`, of which the
    /// `constants` are known, as vector operations; `None` for one that
    /// has none, or that needs a feature the function does not enable.
    pub(super) fn x86_vector_call(
        &mut self,
        (frame, node): (Frame, u32),
        name: &str,
        constants: &[Option<i64>],
        values: &[u32],
        result: TyId,
    ) -> LResult<Option<Lowered>> {
        let name = name.strip_prefix("llvm.x86.").unwrap_or_default();
        let Some(&(_, op, how)) = NAMED.iter().find(|named| named.0 == name) else {
            return Ok(None);
        };
        let immediate = match VecOp::new(op).takes_immediate() {
            true => constants.iter().flatten().next().map(|&byte| byte as u8),
            false => Some(0),
        };
        let Some(immediate) = immediate else {
            return Ok(None);
        };
        self.vector_use((frame, node), (op, how, immediate), values, result)
    }

    /// A call of core's vendor function `callee` that is one instruction;
    /// `None` for any other callee.
    pub(super) fn library_vector_call(
        &mut self,
        (frame, node): (Frame, u32),
        callee: TyId,
        args: u32,
        result: TyId,
    ) -> LResult<Option<Lowered>> {
        let TyKind::FnItem { def, .. } = self.typed.types.kind(callee) else {
            return Ok(None);
        };
        let name = self.k.name(self.k.defs[def as usize].name);
        let Some(name) = name.strip_prefix("_mm") else {
            return Ok(None);
        };
        let name = name.strip_prefix("256").unwrap_or(name);
        let Some(name) = name.strip_prefix('_') else {
            return Ok(None);
        };
        let mask = MASKS.iter().find(|named| named.0 == name);
        let named = LIBRARY.iter().find(|named| named.0 == name);
        if mask.is_none() && named.is_none() || !self.whole_graph() || !self.is_core(def) {
            return Ok(None);
        }
        let count = self.b.args[args as usize] as usize;
        let values: Vec<u32> = (0..count)
            .map(|at| self.b.args[args as usize + 1 + at])
            .collect();
        if let Some(&(_, op, how)) = named {
            return self.vector_use((frame, node), (op, how, 0), &values, result);
        }
        let (Some(&(_, op, lanes)), Some(Repr::Scalar(to)), Some(of)) = (
            mask,
            self.repr(result),
            self.pieces(self.val(frame, values[0]).0),
        ) else {
            return Ok(None);
        };
        let base = self.object_address(frame, values[0], node)?;
        let bits = self.piece_masks((op, lanes), of.count, |this, k| this.piece_at(base, k));
        Ok(Some((Some(self.resize(Ty::I64, false, to, bits)), NONE)))
    }

    /// Operation `op` with `immediate`, applied to `values` as `how` says;
    /// `None` when the function does not enable its feature.
    fn vector_use(
        &mut self,
        (frame, node): (Frame, u32),
        (op, how, immediate): (VectorOp, Use, u8),
        values: &[u32],
        result: TyId,
    ) -> LResult<Option<Lowered>> {
        let (Some(of), true) = (self.pieces(result), self.has(op)) else {
            return Ok(None);
        };
        let op = VecOp::with(op, immediate);
        let lowest = matches!(op.op, VectorOp::Cmpss | VectorOp::Cmpsd);
        // An exchange would keep the other operand's upper lanes.
        if how == Use::Compare && lowest && immediate & 15 > 7 {
            return Ok(None);
        }
        let mut vectors = [Operand::Null; 2];
        for (vector, &v) in vectors.iter_mut().zip(&values[..op.arity()]) {
            *vector = self.object_address(frame, v, node)?;
        }
        Ok(Some(self.vector_map(of, |this, k| {
            let read = |this: &mut Self, at: usize, k: u64| match vectors[at] {
                Operand::Null => Operand::Null,
                base => this.piece_at(base, k),
            };
            match how {
                Use::Halves => {
                    let halves = [2 * k, 2 * k + 1].map(|k| {
                        let x = read(this, 0, k);
                        this.vector_of(op, x)
                    });
                    this.vector(VecOp::new(VectorOp::Punpcklqdq), halves[0], halves[1])
                }
                Use::Pieces | Use::Count => {
                    let a = read(this, 0, k);
                    let b = read(this, 1, if how == Use::Count { 0 } else { k });
                    this.vector(op, a, b)
                }
                Use::Compare => {
                    let (a, b) = (read(this, 0, k), read(this, 1, k));
                    this.vector_compare(op.op, immediate, a, b)
                }
            }
        })))
    }

    /// The comparison `op` by VEX predicate `predicate`: the instruction
    /// itself has the first eight. (The other sixteen of the 32 differ in
    /// which NaNs signal, not in the result.)
    fn vector_compare(&mut self, op: VectorOp, predicate: u8, a: Operand, b: Operand) -> Operand {
        const EQUAL: u8 = 0;
        const LESS: u8 = 1;
        const LESS_OR_EQUAL: u8 = 2;
        const UNORDERED: u8 = 3;
        const NOT_EQUAL: u8 = 4;
        const NOT_LESS: u8 = 5;
        const NOT_LESS_OR_EQUAL: u8 = 6;
        const ORDERED: u8 = 7;
        let by = |predicate| VecOp::with(op, predicate);
        let both = |this: &mut Self, first, second, join| {
            let (x, y) = (this.vector(by(first), a, b), this.vector(by(second), a, b));
            this.vector(VecOp::new(join), x, y)
        };
        match predicate & 15 {
            // Equal or unordered.
            8 => both(self, EQUAL, UNORDERED, VectorOp::Por),
            // Not greater or equal, and not greater.
            9 => self.vector(by(NOT_LESS_OR_EQUAL), b, a),
            10 => self.vector(by(NOT_LESS), b, a),
            // Never.
            11 => self.vector_of(VecOp::new(VectorOp::Pzero), Operand::Null),
            // Neither equal nor unordered.
            12 => both(self, NOT_EQUAL, ORDERED, VectorOp::Pand),
            13 => self.vector(by(LESS_OR_EQUAL), b, a),
            14 => self.vector(by(LESS), b, a),
            // Always.
            15 => {
                let zero = self.vector_of(VecOp::new(VectorOp::Pzero), Operand::Null);
                self.vector(VecOp::new(VectorOp::Pcmpeqd), zero, zero)
            }
            first => self.vector(by(first), a, b),
        }
    }
}
