//! Source-order translation of dev/src/lower/quad_float_comparison.cpp.
#![forbid(unsafe_code)]
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{FunctionLowering, Place, RValue};
use super::function_records_h::Intrinsic;
use super::lowir_instruction_h::Value;
use super::lowir_literals_h::{SpecialFloat, float_literal, special_float};
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_types_h::{BinaryOp, BranchPrediction, ComparePredicate, Type, TypeKind};
use super::target_model_h::is_wasm;
use crate::compat::{cpp_try, long_double::LongDouble, node::Must as _};

const kI32: Type = Type(TypeKind::I32.0 as u64);
const kI64: Type = Type(TypeKind::I64.0 as u64);
const kMagnitude: u64 = 0x7fff_ffff_ffff_ffff;
const kInfinity: u64 = 0x7fff_0000_0000_0000;
const kLeastNormal: u64 = 0x0001_0000_0000_0000;
const kQuietBit: u64 = 0x0000_8000_0000_0000;

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    fn quad_storage(&self, x: &RValue) -> Result<Value, EmissionFailure> {
        let mut storage: Place = crate::compat::zeroed::zeroed();
        storage.storage = Value::slot(cpp_try!(self.generated_slot(SlotKind::SoftFloat, x.r#type)));
        cpp_try!(self.store(x.r#type, x, &storage));
        self.address_of(&storage)
    }

    fn quad_magnitude(
        &self,
        high: &RValue,
        low: Option<&RValue>,
    ) -> Result<RValue, EmissionFailure> {
        let mask = cpp_try!(self.integer(kI64, kMagnitude));
        let magnitude = cpp_try!(self.binary(BinaryOp::And, kI64, high, &mask, 0));
        let Some(low) = low else {
            return Ok(magnitude);
        };
        // Jam a nonzero low word into the high word's least significant bit.
        let zero = cpp_try!(self.integer(kI64, 0));
        let tail = cpp_try!(self.compare(ComparePredicate::Ne, kI64, low, &zero));
        self.binary(BinaryOp::Or, kI64, &magnitude, &tail, 0)
    }

    fn quad_invalid_if(&self, unordered: &RValue) -> Result<(), EmissionFailure> {
        if is_wasm(self.program_.target()) {
            return Ok(());
        }
        let invalid = cpp_try!(self.new_block(BlockKind::IfThen));
        let done = cpp_try!(self.new_block(BlockKind::IfEnd));
        cpp_try!(self.branch_with_prediction(unordered, invalid, done, BranchPrediction::Unlikely));
        cpp_try!(self.place(invalid));
        let f64 = Type::scalar(TypeKind::F64);
        let nan = cpp_try!(self.floating(
            f64,
            &special_float(f64.kind(), SpecialFloat::QuietNaN, false),
        ));
        let zero = cpp_try!(float_literal(f64.kind(), LongDouble::ZERO));
        let zero = cpp_try!(self.floating(f64, &zero));
        cpp_try!(self.compare_signaling(ComparePredicate::Lt, f64, &nan, &zero, true));
        cpp_try!(self.jump(done));
        self.place(done)
    }

    #[inline(never)]
    pub(super) fn quad_compare(
        &self,
        predicate: ComparePredicate,
        left: &RValue,
        right: &RValue,
        signaling: bool,
    ) -> Result<RValue, EmissionFailure> {
        let reverse = predicate == ComparePredicate::Gt || predicate == ComparePredicate::Ge;
        let a = cpp_try!(self.quad_storage(if reverse { right } else { left }));
        let b = cpp_try!(self.quad_storage(if reverse { left } else { right }));
        let ah = cpp_try!(self.lane_bits(a, 8, 1));
        let al = cpp_try!(self.lane_bits(a, 8, 0));
        let bh = cpp_try!(self.lane_bits(b, 8, 1));
        let bl = cpp_try!(self.lane_bits(b, 8, 0));
        let zero = cpp_try!(self.integer(kI64, 0));
        let inf = cpp_try!(self.integer(kI64, kInfinity));
        let am = cpp_try!(self.quad_magnitude(&ah, Some(&al)));
        let bm = cpp_try!(self.quad_magnitude(&bh, Some(&bl)));
        let a_nan = cpp_try!(self.compare(ComparePredicate::Ugt, kI64, &am, &inf));
        let b_nan = cpp_try!(self.compare(ComparePredicate::Ugt, kI64, &bm, &inf));
        let unordered = cpp_try!(self.binary(BinaryOp::Or, kI64, &a_nan, &b_nan, 0));
        if signaling {
            cpp_try!(self.quad_invalid_if(&unordered));
        }

        let either_magnitude = cpp_try!(self.binary(BinaryOp::Or, kI64, &am, &bm, 0));
        let both_zero =
            cpp_try!(self.compare(ComparePredicate::Eq, kI64, &either_magnitude, &zero));
        let inclusive = predicate == ComparePredicate::Le || predicate == ComparePredicate::Ge;

        let relation = if predicate == ComparePredicate::Ne {
            let high = cpp_try!(self.binary(BinaryOp::Xor, kI64, &ah, &bh, 0));
            let low = cpp_try!(self.binary(BinaryOp::Xor, kI64, &al, &bl, 0));
            let different = cpp_try!(self.binary(BinaryOp::Or, kI64, &high, &low, 0));
            cpp_try!(self.compare(ComparePredicate::Ne, kI64, &different, &zero))
        } else {
            // Reverse negative magnitude bits for lexicographic ordering.
            let shift = cpp_try!(self.integer(kI64, 63));
            let mask = cpp_try!(self.integer(kI64, kMagnitude));
            let a_sign = cpp_try!(self.binary(BinaryOp::Shr, kI64, &ah, &shift, 0));
            let b_sign = cpp_try!(self.binary(BinaryOp::Shr, kI64, &bh, &shift, 0));
            let a_mask = cpp_try!(self.binary(BinaryOp::And, kI64, &a_sign, &mask, 0));
            let ak = cpp_try!(self.binary(BinaryOp::Xor, kI64, &ah, &a_mask, 0));
            let b_mask = cpp_try!(self.binary(BinaryOp::And, kI64, &b_sign, &mask, 0));
            let bk = cpp_try!(self.binary(BinaryOp::Xor, kI64, &bh, &b_mask, 0));
            let high_less = cpp_try!(self.compare(ComparePredicate::Lt, kI64, &ak, &bk));
            let high_equal = cpp_try!(self.compare(ComparePredicate::Eq, kI64, &ak, &bk));
            let low_a = cpp_try!(self.binary(BinaryOp::Xor, kI64, &al, &a_sign, 0));
            let low_b = cpp_try!(self.binary(BinaryOp::Xor, kI64, &bl, &b_sign, 0));
            let low_order = cpp_try!(self.compare(
                if inclusive {
                    ComparePredicate::Ule
                } else {
                    ComparePredicate::Ult
                },
                kI64,
                &low_a,
                &low_b,
            ));
            cpp_try!(self.select_value(&high_equal, &low_order, &high_less))
        };
        let inclusive = cpp_try!(self.integer(kI64, u64::from(inclusive)));
        let with_zero = cpp_try!(self.select_value(&both_zero, &inclusive, &relation));
        self.select_value(&unordered, &zero, &with_zero)
    }

    #[inline(never)]
    pub(super) fn quad_classify(
        &self,
        kind: Intrinsic,
        x: &RValue,
        codes: Option<&[RValue; 5]>,
    ) -> Result<RValue, EmissionFailure> {
        let address = cpp_try!(self.quad_storage(x));
        let high = cpp_try!(self.lane_bits(address, 8, 1));
        let zero = cpp_try!(self.integer(kI64, 0));
        let inf = cpp_try!(self.integer(kI64, kInfinity));
        if kind == Intrinsic::SignBit {
            let negative = cpp_try!(self.compare(ComparePredicate::Lt, kI64, &high, &zero));
            return self.truth_i32(&negative);
        }
        if kind == Intrinsic::IsFinite || kind == Intrinsic::IsNormal {
            let magnitude = cpp_try!(self.quad_magnitude(&high, None));
            if kind == Intrinsic::IsFinite {
                let finite = cpp_try!(self.compare(ComparePredicate::Ult, kI64, &magnitude, &inf));
                return self.truth_i32(&finite);
            }
            let least_normal = cpp_try!(self.integer(kI64, kLeastNormal));
            let biased = cpp_try!(self.binary(BinaryOp::Sub, kI64, &magnitude, &least_normal, 0));
            let limit = cpp_try!(self.integer(kI64, kInfinity - kLeastNormal));
            let normal = cpp_try!(self.compare(ComparePredicate::Ult, kI64, &biased, &limit));
            return self.truth_i32(&normal);
        }
        let low = cpp_try!(self.lane_bits(address, 8, 0));
        let magnitude = cpp_try!(self.quad_magnitude(&high, Some(&low)));
        if kind == Intrinsic::IsInf {
            let infinite = cpp_try!(self.compare(ComparePredicate::Eq, kI64, &magnitude, &inf));
            return self.truth_i32(&infinite);
        }
        if kind == Intrinsic::IsInfSign {
            let negative = cpp_try!(self.compare(ComparePredicate::Lt, kI64, &high, &zero));
            let positive_sign = cpp_try!(self.integer(kI32, 1));
            let negative_sign = cpp_try!(self.integer(kI32, (-1i32) as u64));
            let sign = cpp_try!(self.select_value(&negative, &negative_sign, &positive_sign));
            let zero_sign = cpp_try!(self.integer(kI32, 0));
            let infinite = cpp_try!(self.compare(ComparePredicate::Eq, kI64, &magnitude, &inf));
            return self.select_value(&infinite, &sign, &zero_sign);
        }
        let nan = cpp_try!(self.compare(ComparePredicate::Ugt, kI64, &magnitude, &inf));
        if kind == Intrinsic::IsNan {
            return self.truth_i32(&nan);
        }
        if kind == Intrinsic::IsSignaling {
            let mask = cpp_try!(self.integer(kI64, kQuietBit));
            let quiet = cpp_try!(self.binary(BinaryOp::And, kI64, &high, &mask, 0));
            let not_quiet = cpp_try!(self.compare(ComparePredicate::Eq, kI64, &quiet, &zero));
            let signaling = cpp_try!(self.binary(BinaryOp::And, kI64, &nan, &not_quiet, 0));
            return self.truth_i32(&signaling);
        }
        let codes = codes.must();
        let special = cpp_try!(self.select_value(&nan, &codes[0], &codes[1]));
        let nonzero = cpp_try!(self.compare(ComparePredicate::Ne, kI64, &magnitude, &zero));
        let small = cpp_try!(self.select_value(&nonzero, &codes[3], &codes[4]));
        let least_normal = cpp_try!(self.integer(kI64, kLeastNormal));
        let normal = cpp_try!(self.compare(ComparePredicate::Uge, kI64, &magnitude, &least_normal));
        let finite = cpp_try!(self.select_value(&normal, &codes[2], &small));
        let nonfinite = cpp_try!(self.compare(ComparePredicate::Uge, kI64, &magnitude, &inf));
        self.select_value(&nonfinite, &special, &finite)
    }
}
