use super::*;
impl<'a, 'p> Support<'a, 'p> {
    // Support::wide_division()
    pub(super) fn wide_division(&mut self) -> Result<(), StringError> {
        let core = crate::compat::cpp_try!(self.function(
            b"__cppgm_udivmod128",
            Kind::I128,
            &[Kind::I128, Kind::I128, Kind::I64],
            true,
        ));
        {
            let mut body_loan = self.runtime_.routine(core);
            let (_, mut r) = crate::compat::cpp_try!(body_loan.open());
            let n = r.param(0_u32);
            let d = r.param(1_u32);
            let remainder = r.param(2_u32);
            let narrow = crate::compat::cpp_try!(r.block());
            let wide = crate::compat::cpp_try!(r.block());
            let narrow_remainder = crate::compat::cpp_try!(r.block());
            let narrow_quotient = crate::compat::cpp_try!(r.block());
            let arg_10 = crate::compat::cpp_try!(r.integer(64));
            let n_high = crate::compat::cpp_try!(r.binary(BinaryOp::UShr, Kind::I128, n, arg_10));
            let arg_12 = crate::compat::cpp_try!(r.integer(64));
            let arg_13 = crate::compat::cpp_try!(r.binary(BinaryOp::UShr, Kind::I128, d, arg_12));
            let high = crate::compat::cpp_try!(r.binary(BinaryOp::Or, Kind::I128, n_high, arg_13,));
            let arg_15 = crate::compat::cpp_try!(r.integer(0));
            let arg_16 = crate::compat::cpp_try!(r.equal(Kind::I128, high, arg_15));
            crate::compat::cpp_try!(r.branch(arg_16, narrow, wide));
            crate::compat::cpp_try!(r.enter(narrow));
            let n64 =
                crate::compat::cpp_try!(r.convert(ConvertOp::Trunc, Kind::I64, Kind::I128, n,));
            let d64 =
                crate::compat::cpp_try!(r.convert(ConvertOp::Trunc, Kind::I64, Kind::I128, d,));
            crate::compat::cpp_try!(r.branch(remainder, narrow_remainder, narrow_quotient,));
            crate::compat::cpp_try!(r.enter(narrow_remainder));
            let arg_23 = crate::compat::cpp_try!(r.binary(BinaryOp::UMod, Kind::I64, n64, d64));
            let arg_24 =
                crate::compat::cpp_try!(r.convert(ConvertOp::ZExt, Kind::I128, Kind::I64, arg_23,));
            crate::compat::cpp_try!(r.ret(Kind::I128, arg_24));
            crate::compat::cpp_try!(r.enter(narrow_quotient));
            let arg_27 = crate::compat::cpp_try!(r.binary(BinaryOp::UDiv, Kind::I64, n64, d64));
            let arg_28 =
                crate::compat::cpp_try!(r.convert(ConvertOp::ZExt, Kind::I128, Kind::I64, arg_27,));
            crate::compat::cpp_try!(r.ret(Kind::I128, arg_28));
            crate::compat::cpp_try!(r.enter(wide));
            let quotient = crate::compat::cpp_try!(r.local(Kind::I128));
            let rest = crate::compat::cpp_try!(r.local(Kind::I128));
            let bit = crate::compat::cpp_try!(r.local(Kind::I64));
            let arg_34 = crate::compat::cpp_try!(r.integer(0));
            crate::compat::cpp_try!(r.write(Kind::I128, quotient, arg_34));
            let arg_36 = crate::compat::cpp_try!(r.integer(0));
            crate::compat::cpp_try!(r.write(Kind::I128, rest, arg_36));
            let arg_38 = crate::compat::cpp_try!(r.integer(127));
            crate::compat::cpp_try!(r.write(Kind::I64, bit, arg_38));
            let test = crate::compat::cpp_try!(r.block());
            let body = crate::compat::cpp_try!(r.block());
            let subtract = crate::compat::cpp_try!(r.block());
            let next = crate::compat::cpp_try!(r.block());
            let done = crate::compat::cpp_try!(r.block());
            let give_remainder = crate::compat::cpp_try!(r.block());
            let give_quotient = crate::compat::cpp_try!(r.block());
            crate::compat::cpp_try!(r.jump(test));
            crate::compat::cpp_try!(r.enter(test));
            let arg_49 = crate::compat::cpp_try!(r.integer(0));
            let arg_50 = crate::compat::cpp_try!(r.read(Kind::I64, bit));
            let arg_51 =
                crate::compat::cpp_try!(
                    r.compare(ComparePredicate::Lt, Kind::I64, arg_50, arg_49,)
                );
            crate::compat::cpp_try!(r.branch(arg_51, done, body));
            crate::compat::cpp_try!(r.enter(body));
            let i = crate::compat::cpp_try!(r.read(Kind::I64, bit));
            let arg_55 = crate::compat::cpp_try!(r.integer(1));
            let arg_56 = crate::compat::cpp_try!(r.binary(BinaryOp::UShr, Kind::I128, n, i));
            let incoming =
                crate::compat::cpp_try!(r.binary(BinaryOp::And, Kind::I128, arg_56, arg_55,));
            let arg_58 = crate::compat::cpp_try!(r.integer(1));
            let arg_59 = crate::compat::cpp_try!(r.read(Kind::I128, rest));
            let arg_60 =
                crate::compat::cpp_try!(r.binary(BinaryOp::Shl, Kind::I128, arg_59, arg_58,));
            let shifted =
                crate::compat::cpp_try!(r.binary(BinaryOp::Or, Kind::I128, arg_60, incoming,));
            crate::compat::cpp_try!(r.write(Kind::I128, rest, shifted));
            let arg_63 =
                crate::compat::cpp_try!(r.compare(ComparePredicate::Uge, Kind::I128, shifted, d,));
            crate::compat::cpp_try!(r.branch(arg_63, subtract, next));
            crate::compat::cpp_try!(r.enter(subtract));
            let arg_66 = crate::compat::cpp_try!(r.binary(BinaryOp::Sub, Kind::I128, shifted, d));
            crate::compat::cpp_try!(r.write(Kind::I128, rest, arg_66));
            let so_far = crate::compat::cpp_try!(r.read(Kind::I128, quotient));
            let arg_69 = crate::compat::cpp_try!(r.integer(1));
            let arg_70 = crate::compat::cpp_try!(r.binary(BinaryOp::Shl, Kind::I128, arg_69, i));
            let arg_71 =
                crate::compat::cpp_try!(r.binary(BinaryOp::Or, Kind::I128, so_far, arg_70,));
            crate::compat::cpp_try!(r.write(Kind::I128, quotient, arg_71));
            crate::compat::cpp_try!(r.jump(next));
            crate::compat::cpp_try!(r.enter(next));
            let arg_75 = crate::compat::cpp_try!(r.integer(1));
            let arg_76 = crate::compat::cpp_try!(r.binary(BinaryOp::Sub, Kind::I64, i, arg_75));
            crate::compat::cpp_try!(r.write(Kind::I64, bit, arg_76));
            crate::compat::cpp_try!(r.jump(test));
            crate::compat::cpp_try!(r.enter(done));
            crate::compat::cpp_try!(r.branch(remainder, give_remainder, give_quotient));
            crate::compat::cpp_try!(r.enter(give_remainder));
            let arg_82 = crate::compat::cpp_try!(r.read(Kind::I128, rest));
            crate::compat::cpp_try!(r.ret(Kind::I128, arg_82));
            crate::compat::cpp_try!(r.enter(give_quotient));
            let arg_85 = crate::compat::cpp_try!(r.read(Kind::I128, quotient));
            crate::compat::cpp_try!(r.ret(Kind::I128, arg_85));
        }
        let names: [&[u8]; 4] = [b"__divti3", b"__udivti3", b"__modti3", b"__umodti3"];
        for (k, name_entry) in names.iter().enumerate() {
            let is_signed = (k == 0) || (k == 2);
            let remainder = k >= 2;
            let arg_87 = crate::compat::cpp_try!(self.function(
                name_entry,
                Kind::I128,
                &[Kind::I128, Kind::I128],
                true,
            ));
            let mut body_loan = self.runtime_.routine(arg_87);
            let (_, mut r) = crate::compat::cpp_try!(body_loan.open());
            if !is_signed {
                let arg_89 = r.param(0_u32);
                let arg_90 = r.param(1_u32);
                let arg_91 = crate::compat::cpp_try!(r.integer(if remainder { 1 } else { 0 }));
                let arg_92 =
                    crate::compat::cpp_try!(r.call(Kind::I128, core, &[arg_89, arg_90, arg_91],));
                crate::compat::cpp_try!(r.ret(Kind::I128, arg_92));
                continue;
            }
            let mut magnitude = [0; 2];
            let mut negative = [Value::none(); 2];
            for operand in 0usize..2 {
                let arg_94 = crate::compat::cpp_try!(r.local(Kind::I128));
                magnitude[operand] = arg_94;
                let arg_95 = crate::compat::cpp_try!(r.integer(0));
                let arg_96 = r.param((operand) as u32);
                let arg_97 = crate::compat::cpp_try!(r.compare(
                    ComparePredicate::Lt,
                    Kind::I128,
                    arg_96,
                    arg_95,
                ));
                negative[operand] = arg_97;
                let flip = crate::compat::cpp_try!(r.block());
                let keep = crate::compat::cpp_try!(r.block());
                let joined = crate::compat::cpp_try!(r.block());
                crate::compat::cpp_try!(r.branch(negative[operand], flip, keep));
                crate::compat::cpp_try!(r.enter(flip));
                let arg_103 = r.param((operand) as u32);
                let arg_104 = crate::compat::cpp_try!(r.integer(0));
                let arg_105 =
                    crate::compat::cpp_try!(r.binary(BinaryOp::Sub, Kind::I128, arg_104, arg_103,));
                crate::compat::cpp_try!(r.write(Kind::I128, magnitude[operand], arg_105,));
                crate::compat::cpp_try!(r.jump(joined));
                crate::compat::cpp_try!(r.enter(keep));
                let arg_109 = r.param((operand) as u32);
                crate::compat::cpp_try!(r.write(Kind::I128, magnitude[operand], arg_109,));
                crate::compat::cpp_try!(r.jump(joined));
                crate::compat::cpp_try!(r.enter(joined));
            }
            let arg_113 = crate::compat::cpp_try!(r.read(Kind::I128, magnitude[0_usize]));
            let arg_114 = crate::compat::cpp_try!(r.read(Kind::I128, magnitude[1_usize]));
            let arg_115 = crate::compat::cpp_try!(r.integer(if remainder { 1 } else { 0 }));
            let result =
                crate::compat::cpp_try!(r.call(Kind::I128, core, &[arg_113, arg_114, arg_115],));
            let flips = if remainder {
                negative[0_usize]
            } else {
                let arg_117 = crate::compat::cpp_try!(r.binary(
                    BinaryOp::Xor,
                    Kind::I64,
                    negative[0_usize],
                    negative[1_usize],
                ));
                arg_117
            };
            let negate = crate::compat::cpp_try!(r.block());
            let plain = crate::compat::cpp_try!(r.block());
            crate::compat::cpp_try!(r.branch(flips, negate, plain));
            crate::compat::cpp_try!(r.enter(negate));
            let arg_122 = crate::compat::cpp_try!(r.integer(0));
            let arg_123 =
                crate::compat::cpp_try!(r.binary(BinaryOp::Sub, Kind::I128, arg_122, result,));
            crate::compat::cpp_try!(r.ret(Kind::I128, arg_123));
            crate::compat::cpp_try!(r.enter(plain));
            crate::compat::cpp_try!(r.ret(Kind::I128, result));
        }
        Ok(())
    }
    // Support::decompose(RoutineBuilder& r, Kind kind, Value x, Value& significand, Value& top, Value& lowest)
    pub(super) fn decompose(
        &mut self,
        r: &mut RoutineBuilder,
        kind: Kind,
        x: Value,
        significand: &mut Value,
        top: &mut Value,
        lowest: &mut Value,
    ) -> Result<(), StringError> {
        let image = crate::compat::cpp_try!(r.local(kind));
        crate::compat::cpp_try!(r.write(kind, image, x));
        let address = crate::compat::cpp_try!(r.slot_address(image));
        if kind == Kind::F64 {
            let bits = crate::compat::cpp_try!(r.load(Kind::I64, address, 0));
            let arg_5 = crate::compat::cpp_try!(r.integer(0x7ff));
            let arg_6 = crate::compat::cpp_try!(r.integer(52));
            let arg_7 = crate::compat::cpp_try!(r.binary(BinaryOp::UShr, Kind::I64, bits, arg_6));
            let biased = crate::compat::cpp_try!(r.binary(BinaryOp::And, Kind::I64, arg_7, arg_5));
            let arg_9 = crate::compat::cpp_try!(r.integer(1_i64 << 52));
            let arg_10 = crate::compat::cpp_try!(r.integer((1_i64 << 52) - 1));
            let arg_11 = crate::compat::cpp_try!(r.binary(BinaryOp::And, Kind::I64, bits, arg_10));
            let arg_12 = crate::compat::cpp_try!(r.binary(BinaryOp::Or, Kind::I64, arg_11, arg_9));
            *significand = arg_12;
            let arg_13 = crate::compat::cpp_try!(r.integer(1023));
            let arg_14 =
                crate::compat::cpp_try!(r.binary(BinaryOp::Sub, Kind::I64, biased, arg_13,));
            *top = arg_14;
            let arg_15 = crate::compat::cpp_try!(r.integer(52));
            let arg_16 = crate::compat::cpp_try!(r.binary(BinaryOp::Sub, Kind::I64, *top, arg_15));
            *lowest = arg_16;
            return Ok(());
        }
        let arg_17 = crate::compat::cpp_try!(r.load(Kind::I64, address, 0));
        *significand = arg_17;
        let arg_18 = crate::compat::cpp_try!(r.integer(0x7fff));
        let arg_19 = crate::compat::cpp_try!(r.load(Kind::U16, address, 8));
        let arg_20 =
            crate::compat::cpp_try!(r.convert(ConvertOp::ZExt, Kind::I64, Kind::U16, arg_19,));
        let biased = crate::compat::cpp_try!(r.binary(BinaryOp::And, Kind::I64, arg_20, arg_18));
        let arg_22 = crate::compat::cpp_try!(r.integer(16383));
        let arg_23 = crate::compat::cpp_try!(r.binary(BinaryOp::Sub, Kind::I64, biased, arg_22));
        *top = arg_23;
        let arg_24 = crate::compat::cpp_try!(r.integer(63));
        let arg_25 = crate::compat::cpp_try!(r.binary(BinaryOp::Sub, Kind::I64, *top, arg_24));
        *lowest = arg_25;
        Ok(())
    }
    // Support::float_conversion()
    pub(super) fn float_conversion(&mut self) -> Result<(), StringError> {
        let floats = [Kind::F32, Kind::F64, Kind::F80];
        let mut unsigned_to = [0; 3];
        crate::compat::cpp_try!(self.unsigned_to_float(floats, &mut unsigned_to));
        for k in 0usize..3 {
            let f = floats[k];
            let arg_67 = crate::compat::cpp_try!(self.function(
                kFloatConversionSymbols[k].to_bytes(),
                f,
                &[Kind::I128],
                true,
            ));
            let mut body_loan = self.runtime_.routine(arg_67);
            let (_, mut r) = crate::compat::cpp_try!(body_loan.open());
            let v = r.param(0_u32);
            let low =
                crate::compat::cpp_try!(r.convert(ConvertOp::Trunc, Kind::I64, Kind::I128, v,));
            let narrow = crate::compat::cpp_try!(r.block());
            let wide = crate::compat::cpp_try!(r.block());
            let negative = crate::compat::cpp_try!(r.block());
            let positive = crate::compat::cpp_try!(r.block());
            let arg_75 =
                crate::compat::cpp_try!(r.convert(ConvertOp::SExt, Kind::I128, Kind::I64, low,));
            let arg_76 = crate::compat::cpp_try!(r.equal(Kind::I128, arg_75, v));
            crate::compat::cpp_try!(r.branch(arg_76, narrow, wide));
            crate::compat::cpp_try!(r.enter(narrow));
            let arg_79 = crate::compat::cpp_try!(r.convert(ConvertOp::SIToFP, f, Kind::I64, low));
            crate::compat::cpp_try!(r.ret(f, arg_79));
            crate::compat::cpp_try!(r.enter(wide));
            let arg_82 = crate::compat::cpp_try!(r.integer(0));
            let arg_83 =
                crate::compat::cpp_try!(r.compare(ComparePredicate::Lt, Kind::I128, v, arg_82,));
            crate::compat::cpp_try!(r.branch(arg_83, negative, positive));
            crate::compat::cpp_try!(r.enter(negative));
            let arg_86 = crate::compat::cpp_try!(r.integer(0));
            let arg_87 = crate::compat::cpp_try!(r.binary(BinaryOp::Sub, Kind::I128, arg_86, v));
            let magnitude = crate::compat::cpp_try!(r.call(f, unsigned_to[k], &[arg_87]));
            let arg_89 = crate::compat::cpp_try!(r.floating(f, LongDouble::from_double(0.0)));
            let arg_90 = crate::compat::cpp_try!(r.binary(BinaryOp::Sub, f, arg_89, magnitude));
            crate::compat::cpp_try!(r.ret(f, arg_90));
            crate::compat::cpp_try!(r.enter(positive));
            let arg_93 = crate::compat::cpp_try!(r.call(f, unsigned_to[k], &[v]));
            crate::compat::cpp_try!(r.ret(f, arg_93));
        }
        let mut to_unsigned = [0; 3];
        for k in 1usize..3 {
            let f = floats[k];
            let arg_95 = crate::compat::cpp_try!(self.function(
                kFloatConversionSymbols[9 + k].to_bytes(),
                Kind::I128,
                &[f],
                true,
            ));
            to_unsigned[k] = arg_95;
            let mut body_loan = self.runtime_.routine(to_unsigned[k]);
            let (mut runtime, mut r) = crate::compat::cpp_try!(body_loan.open());
            let mut scope = Support::new(&mut runtime);
            let x = r.param(0_u32);
            let small = crate::compat::cpp_try!(r.block());
            let large = crate::compat::cpp_try!(r.block());
            let direct = crate::compat::cpp_try!(r.block());
            let zero = crate::compat::cpp_try!(r.block());
            let shift = crate::compat::cpp_try!(r.block());
            let saturate = crate::compat::cpp_try!(r.block());
            let arg_104 = crate::compat::cpp_try!(
                r.floating(f, LongDouble::from_double(18446744073709551616.0))
            );
            let arg_105 = crate::compat::cpp_try!(r.compare(ComparePredicate::Lt, f, x, arg_104));
            crate::compat::cpp_try!(r.branch(arg_105, small, large));
            crate::compat::cpp_try!(r.enter(small));
            let arg_108 = crate::compat::cpp_try!(r.floating(f, LongDouble::from_double(-1.0)));
            let arg_109 = crate::compat::cpp_try!(r.compare(ComparePredicate::Gt, f, x, arg_108));
            crate::compat::cpp_try!(r.branch(arg_109, direct, zero));
            crate::compat::cpp_try!(r.enter(direct));
            let arg_112 = crate::compat::cpp_try!(r.convert(ConvertOp::FPToUI, Kind::I64, f, x));
            let arg_113 =
                crate::compat::cpp_try!(
                    r.convert(ConvertOp::ZExt, Kind::I128, Kind::I64, arg_112,)
                );
            crate::compat::cpp_try!(r.ret(Kind::I128, arg_113));
            crate::compat::cpp_try!(r.enter(zero));
            let arg_116 = crate::compat::cpp_try!(r.integer(0));
            crate::compat::cpp_try!(r.ret(Kind::I128, arg_116));
            crate::compat::cpp_try!(r.enter(large));
            let mut significand = Value::none();
            let mut top = Value::none();
            let mut lowest = Value::none();
            crate::compat::cpp_try!(scope.decompose(
                &mut r,
                f,
                x,
                &mut significand,
                &mut top,
                &mut lowest,
            ));
            let arg_120 = crate::compat::cpp_try!(r.integer(128));
            let arg_121 =
                crate::compat::cpp_try!(r.compare(ComparePredicate::Lt, Kind::I64, top, arg_120,));
            crate::compat::cpp_try!(r.branch(arg_121, shift, saturate));
            crate::compat::cpp_try!(r.enter(shift));
            let arg_124 = crate::compat::cpp_try!(r.convert(
                ConvertOp::ZExt,
                Kind::I128,
                Kind::I64,
                significand,
            ));
            let arg_125 =
                crate::compat::cpp_try!(r.binary(BinaryOp::Shl, Kind::I128, arg_124, lowest,));
            crate::compat::cpp_try!(r.ret(Kind::I128, arg_125));
            crate::compat::cpp_try!(r.enter(saturate));
            let arg_128 = crate::compat::cpp_try!(r.integer(-1));
            crate::compat::cpp_try!(r.ret(Kind::I128, arg_128));
        }
        let mut to_signed = [0; 3];
        for k in 1usize..3 {
            let f = floats[k];
            let arg_130 = crate::compat::cpp_try!(self.function(
                kFloatConversionSymbols[6 + k].to_bytes(),
                Kind::I128,
                &[f],
                true,
            ));
            to_signed[k] = arg_130;
            let mut body_loan = self.runtime_.routine(to_signed[k]);
            let (_, mut r) = crate::compat::cpp_try!(body_loan.open());
            let x = r.param(0_u32);
            let below = crate::compat::cpp_try!(r.block());
            let small = crate::compat::cpp_try!(r.block());
            let large = crate::compat::cpp_try!(r.block());
            let negative = crate::compat::cpp_try!(r.block());
            let positive = crate::compat::cpp_try!(r.block());
            let arg_138 = crate::compat::cpp_try!(
                r.floating(f, LongDouble::from_double(9223372036854775808.0))
            );
            let arg_139 = crate::compat::cpp_try!(r.compare(ComparePredicate::Lt, f, x, arg_138));
            crate::compat::cpp_try!(r.branch(arg_139, below, large));
            crate::compat::cpp_try!(r.enter(below));
            let arg_142 = crate::compat::cpp_try!(
                r.floating(f, LongDouble::from_double(-9223372036854775808.0))
            );
            let arg_143 = crate::compat::cpp_try!(r.compare(ComparePredicate::Ge, f, x, arg_142));
            crate::compat::cpp_try!(r.branch(arg_143, small, large));
            crate::compat::cpp_try!(r.enter(small));
            let arg_146 = crate::compat::cpp_try!(r.convert(ConvertOp::FPToSI, Kind::I64, f, x));
            let arg_147 =
                crate::compat::cpp_try!(
                    r.convert(ConvertOp::SExt, Kind::I128, Kind::I64, arg_146,)
                );
            crate::compat::cpp_try!(r.ret(Kind::I128, arg_147));
            crate::compat::cpp_try!(r.enter(large));
            let arg_150 = crate::compat::cpp_try!(r.floating(f, LongDouble::from_double(0.0)));
            let arg_151 = crate::compat::cpp_try!(r.compare(ComparePredicate::Lt, f, x, arg_150));
            crate::compat::cpp_try!(r.branch(arg_151, negative, positive));
            crate::compat::cpp_try!(r.enter(negative));
            let arg_154 = crate::compat::cpp_try!(r.floating(f, LongDouble::from_double(0.0)));
            let arg_155 = crate::compat::cpp_try!(r.binary(BinaryOp::Sub, f, arg_154, x));
            let magnitude =
                crate::compat::cpp_try!(r.call(Kind::I128, to_unsigned[k], &[arg_155],));
            let arg_157 = crate::compat::cpp_try!(r.integer(0));
            let arg_158 =
                crate::compat::cpp_try!(r.binary(BinaryOp::Sub, Kind::I128, arg_157, magnitude,));
            crate::compat::cpp_try!(r.ret(Kind::I128, arg_158));
            crate::compat::cpp_try!(r.enter(positive));
            let arg_161 = crate::compat::cpp_try!(r.call(Kind::I128, to_unsigned[k], &[x]));
            crate::compat::cpp_try!(r.ret(Kind::I128, arg_161));
        }
        for is_unsigned in 0usize..2 {
            let arg_163 = crate::compat::cpp_try!(self.function(
                kFloatConversionSymbols[6 + (3 * is_unsigned)].to_bytes(),
                Kind::I128,
                &[Kind::F32],
                true,
            ));
            let mut body_loan = self.runtime_.routine(arg_163);
            let (_, mut r) = crate::compat::cpp_try!(body_loan.open());
            let arg_165 = r.param(0_u32);
            let wide =
                crate::compat::cpp_try!(
                    r.convert(ConvertOp::FPExt, Kind::F64, Kind::F32, arg_165,)
                );
            let arg_167 = crate::compat::cpp_try!(r.call(
                Kind::I128,
                if is_unsigned != 0 {
                    to_unsigned[1_usize]
                } else {
                    to_signed[1_usize]
                },
                &[wide],
            ));
            crate::compat::cpp_try!(r.ret(Kind::I128, arg_167));
        }
        Ok(())
    }

    fn unsigned_to_float(
        &mut self,
        floats: [Kind; 3],
        unsigned_to: &mut [u32; 3],
    ) -> Result<(), StringError> {
        for k in 0usize..3 {
            let f = floats[k];
            let arg_1 = crate::compat::cpp_try!(self.function(
                kFloatConversionSymbols[3 + k].to_bytes(),
                f,
                &[Kind::I128],
                true,
            ));
            unsigned_to[k] = arg_1;
            let mut body_loan = self.runtime_.routine(unsigned_to[k]);
            let (_, mut r) = crate::compat::cpp_try!(body_loan.open());
            let u = r.param(0_u32);
            let low =
                crate::compat::cpp_try!(r.convert(ConvertOp::Trunc, Kind::I64, Kind::I128, u,));
            let arg_5 = crate::compat::cpp_try!(r.integer(64));
            let arg_6 = crate::compat::cpp_try!(r.binary(BinaryOp::UShr, Kind::I128, u, arg_5));
            let high =
                crate::compat::cpp_try!(r.convert(ConvertOp::Trunc, Kind::I64, Kind::I128, arg_6,));
            let narrow = crate::compat::cpp_try!(r.block());
            let wide = crate::compat::cpp_try!(r.block());
            let arg_10 = crate::compat::cpp_try!(r.integer(0));
            let arg_11 = crate::compat::cpp_try!(r.equal(Kind::I64, high, arg_10));
            crate::compat::cpp_try!(r.branch(arg_11, narrow, wide));
            crate::compat::cpp_try!(r.enter(narrow));
            let arg_14 = crate::compat::cpp_try!(r.convert(ConvertOp::UIToFP, f, Kind::I64, low));
            crate::compat::cpp_try!(r.ret(f, arg_14));
            crate::compat::cpp_try!(r.enter(wide));
            if f == Kind::F80 {
                let arg_17 = crate::compat::cpp_try!(
                    r.floating(f, LongDouble::from_double(18446744073709551616.0))
                );
                let arg_18 =
                    crate::compat::cpp_try!(r.convert(ConvertOp::UIToFP, f, Kind::I64, high,));
                let scaled = crate::compat::cpp_try!(r.binary(BinaryOp::Mul, f, arg_18, arg_17));
                let arg_20 =
                    crate::compat::cpp_try!(r.convert(ConvertOp::UIToFP, f, Kind::I64, low,));
                let arg_21 = crate::compat::cpp_try!(r.add(f, scaled, arg_20));
                crate::compat::cpp_try!(r.ret(f, arg_21));
                continue;
            }
            let length = crate::compat::cpp_try!(r.local(Kind::I64));
            let rest = crate::compat::cpp_try!(r.local(Kind::I64));
            let arg_25 = crate::compat::cpp_try!(r.integer(0));
            crate::compat::cpp_try!(r.write(Kind::I64, length, arg_25));
            crate::compat::cpp_try!(r.write(Kind::I64, rest, high));
            let test = crate::compat::cpp_try!(r.block());
            let step = crate::compat::cpp_try!(r.block());
            let done = crate::compat::cpp_try!(r.block());
            crate::compat::cpp_try!(r.jump(test));
            crate::compat::cpp_try!(r.enter(test));
            let arg_33 = crate::compat::cpp_try!(r.integer(0));
            let arg_34 = crate::compat::cpp_try!(r.read(Kind::I64, rest));
            let arg_35 = crate::compat::cpp_try!(r.equal(Kind::I64, arg_34, arg_33));
            crate::compat::cpp_try!(r.branch(arg_35, done, step));
            crate::compat::cpp_try!(r.enter(step));
            let arg_38 = crate::compat::cpp_try!(r.integer(1));
            let arg_39 = crate::compat::cpp_try!(r.read(Kind::I64, rest));
            let arg_40 =
                crate::compat::cpp_try!(r.binary(BinaryOp::UShr, Kind::I64, arg_39, arg_38,));
            crate::compat::cpp_try!(r.write(Kind::I64, rest, arg_40));
            let arg_42 = crate::compat::cpp_try!(r.integer(1));
            let arg_43 = crate::compat::cpp_try!(r.read(Kind::I64, length));
            let arg_44 = crate::compat::cpp_try!(r.add(Kind::I64, arg_43, arg_42));
            crate::compat::cpp_try!(r.write(Kind::I64, length, arg_44));
            crate::compat::cpp_try!(r.jump(test));
            crate::compat::cpp_try!(r.enter(done));
            let s = crate::compat::cpp_try!(r.read(Kind::I64, length));
            let arg_49 = crate::compat::cpp_try!(r.binary(BinaryOp::UShr, Kind::I128, u, s));
            let shifted =
                crate::compat::cpp_try!(
                    r.convert(ConvertOp::Trunc, Kind::I64, Kind::I128, arg_49,)
                );
            let arg_51 = crate::compat::cpp_try!(r.integer(128));
            let arg_52 = crate::compat::cpp_try!(r.binary(BinaryOp::Sub, Kind::I64, arg_51, s));
            let lost = crate::compat::cpp_try!(r.binary(BinaryOp::Shl, Kind::I128, u, arg_52));
            let arg_54 = crate::compat::cpp_try!(r.integer(0));
            let sticky =
                crate::compat::cpp_try!(r.compare(ComparePredicate::Ne, Kind::I128, lost, arg_54,));
            let arg_56 =
                crate::compat::cpp_try!(r.binary(BinaryOp::Or, Kind::I64, shifted, sticky,));
            let rounded =
                crate::compat::cpp_try!(r.convert(ConvertOp::UIToFP, f, Kind::I64, arg_56,));
            let arg_58 = crate::compat::cpp_try!(r.integer(1));
            let arg_59 = crate::compat::cpp_try!(r.binary(BinaryOp::Sub, Kind::I64, s, arg_58));
            let arg_60 = crate::compat::cpp_try!(r.integer(1));
            let arg_61 =
                crate::compat::cpp_try!(r.binary(BinaryOp::Shl, Kind::I64, arg_60, arg_59,));
            let scale =
                crate::compat::cpp_try!(r.convert(ConvertOp::UIToFP, f, Kind::I64, arg_61,));
            let arg_63 = crate::compat::cpp_try!(r.floating(f, LongDouble::from_double(2.0)));
            let arg_64 = crate::compat::cpp_try!(r.binary(BinaryOp::Mul, f, rounded, scale));
            let arg_65 = crate::compat::cpp_try!(r.binary(BinaryOp::Mul, f, arg_64, arg_63));
            crate::compat::cpp_try!(r.ret(f, arg_65));
        }

        Ok(())
    }
}
pub fn support_member_of(name: &[u8]) -> SupportMember {
    for support in kSupportNames {
        if support.name == &name[..name.iter().position(|&c| c == 0).unwrap_or(name.len())] {
            return support.member;
        }
    }
    kSupportMembers
}
pub fn build_support_member(
    program: &mut RuntimeProgram,
    member: SupportMember,
) -> Result<(), StringError> {
    let mut support = Support::new(program);
    match member {
        kAllocation => crate::compat::cpp_try!(support.allocation()),
        kExitHandlers => crate::compat::cpp_try!(support.exit_handlers()),
        kExceptions => crate::compat::cpp_try!(support.exceptions()),
        kDynamicCast => crate::compat::cpp_try!(support.dynamic_cast_member()),
        kBadCast => crate::compat::cpp_try!(support.bad_cast()),
        kWideDivision => crate::compat::cpp_try!(support.wide_division()),
        kFloatConversion => crate::compat::cpp_try!(support.float_conversion()),
        _ => (),
    }
    Ok(())
}
