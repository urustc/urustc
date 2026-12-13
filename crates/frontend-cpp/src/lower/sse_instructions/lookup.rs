//! Translation of dev/src/lower/sse_instructions.cpp.
#![forbid(unsafe_code)]
use super::gnu_builtins_h::VectorLanewiseOp;
use super::lowir_model_h::VectorOp;
use super::sse_instructions_h::{SseForm, SseInstruction};

fn Offset(base: VectorOp, step: u32) -> VectorOp {
    VectorOp((u32::from(base.0).wrapping_add(step)) as u8)
}

fn WidthIndex(bytes: u32) -> u32 {
    if bytes == 1 {
        0
    } else if bytes == 2 {
        1
    } else {
        2
    }
}

fn FloatForm(base: VectorOp, form: &SseForm) -> VectorOp {
    Offset(
        base,
        (if form.lane_bytes == 8 { 1 } else { 0 }) + (if form.scalar { 2 } else { 0 }),
    )
}

fn CompareForm(operation: VectorLanewiseOp, form: &SseForm, out: &mut SseInstruction) -> bool {
    let predicate: u32;
    match operation {
        VectorLanewiseOp::CompareEq => predicate = 0,
        VectorLanewiseOp::CompareLt => predicate = 1,
        VectorLanewiseOp::CompareLe => predicate = 2,
        VectorLanewiseOp::CompareUnordered => predicate = 3,
        VectorLanewiseOp::CompareNe => predicate = 4,
        VectorLanewiseOp::CompareNotLt => predicate = 5,
        VectorLanewiseOp::CompareNotLe => predicate = 6,
        VectorLanewiseOp::CompareOrdered => predicate = 7,
        VectorLanewiseOp::CompareGt => {
            predicate = 1;
            out.swapped = true;
        }
        VectorLanewiseOp::CompareGe => {
            predicate = 2;
            out.swapped = true;
        }
        VectorLanewiseOp::CompareNotGt => {
            predicate = 5;
            out.swapped = true;
        }
        VectorLanewiseOp::CompareNotGe => {
            predicate = 6;
            out.swapped = true;
        }
        _ => return false,
    }
    if form.scalar && out.swapped {
        return false;
    }
    out.op = FloatForm(VectorOp::Cmpps, form);
    out.immediate = predicate as i32;
    true
}

fn ConvertForm(operation: VectorLanewiseOp, form: &SseForm, out: &mut SseInstruction) -> bool {
    if !form.vector_result {
        return false;
    }
    let from_float = form.source_floating;
    if operation == VectorLanewiseOp::ConvertLow {
        if !form.floating || !from_float || !form.second_vector {
            return false;
        }
        out.op = if form.lane_bytes == 4 {
            VectorOp::Cvtsd2ss
        } else {
            VectorOp::Cvtss2sd
        };
        return true;
    }
    if operation == VectorLanewiseOp::ConvertNearest {
        out.op = if form.source_bytes == 4 {
            VectorOp::Cvtps2dq
        } else {
            VectorOp::Cvtpd2dq
        };
        return !form.floating && from_float;
    }
    if form.floating && !from_float {
        out.op = if form.lane_bytes == 4 {
            VectorOp::Cvtdq2ps
        } else {
            VectorOp::Cvtdq2pd
        };
    } else if form.floating {
        out.op = if form.lane_bytes == 4 {
            VectorOp::Cvtpd2ps
        } else {
            VectorOp::Cvtps2pd
        };
    } else {
        out.op = VectorOp::Cvttpd2dq;
    }
    true
}

fn ExtendForm(operation: VectorLanewiseOp, form: &SseForm, out: &mut SseInstruction) -> bool {
    let base = if operation == VectorLanewiseOp::Extend {
        VectorOp::Pmovsxbw
    } else {
        VectorOp::Pmovzxbw
    };
    if form.source_bytes == 1 {
        out.op = Offset(
            base,
            if form.lane_bytes == 2 {
                0
            } else if form.lane_bytes == 4 {
                1
            } else {
                2
            },
        );
    } else if form.source_bytes == 2 {
        out.op = Offset(base, if form.lane_bytes == 4 { 3 } else { 4 });
    } else {
        out.op = Offset(base, 5);
    }
    true
}

fn MoveForm(operation: VectorLanewiseOp, form: &SseForm, out: &mut SseInstruction) -> bool {
    match operation {
        VectorLanewiseOp::MoveScalar => {
            out.op = if form.lane_bytes == 4 {
                VectorOp::Movss
            } else {
                VectorOp::Movsd
            };
            true
        }
        VectorLanewiseOp::MoveHighToLow => {
            out.op = VectorOp::Movhlps;
            true
        }
        VectorLanewiseOp::MoveLowToHigh => {
            out.op = VectorOp::Movlhps;
            true
        }
        VectorLanewiseOp::UnpackLow => {
            out.op = if form.lane_bytes == 4 {
                VectorOp::Unpcklps
            } else {
                VectorOp::Unpcklpd
            };
            true
        }
        VectorLanewiseOp::UnpackHigh => {
            out.op = if form.lane_bytes == 4 {
                VectorOp::Unpckhps
            } else {
                VectorOp::Unpckhpd
            };
            true
        }
        VectorLanewiseOp::DuplicateOdd => {
            out.op = VectorOp::Movshdup;
            true
        }
        VectorLanewiseOp::DuplicateEven => {
            out.op = VectorOp::Movsldup;
            true
        }
        _ => false,
    }
}

fn IntegerForm(operation: VectorLanewiseOp, form: &SseForm, out: &mut SseInstruction) -> bool {
    let width = WidthIndex(form.lane_bytes);
    match operation {
        VectorLanewiseOp::AddSaturate => {
            out.op = Offset(VectorOp::Paddsb, width);
            true
        }
        VectorLanewiseOp::AddSaturateUnsigned => {
            out.op = Offset(VectorOp::Paddusb, width);
            true
        }
        VectorLanewiseOp::SubSaturate => {
            out.op = Offset(VectorOp::Psubsb, width);
            true
        }
        VectorLanewiseOp::SubSaturateUnsigned => {
            out.op = Offset(VectorOp::Psubusb, width);
            true
        }
        VectorLanewiseOp::Average => {
            out.op = Offset(VectorOp::Pavgb, width);
            true
        }
        VectorLanewiseOp::MulHigh => {
            out.op = VectorOp::Pmulhw;
            true
        }
        VectorLanewiseOp::MulHighUnsigned => {
            out.op = VectorOp::Pmulhuw;
            true
        }
        VectorLanewiseOp::MulHighRound => {
            out.op = VectorOp::Pmulhrsw;
            true
        }
        VectorLanewiseOp::MulWide => {
            out.op = VectorOp::Pmuldq;
            true
        }
        VectorLanewiseOp::MulWideUnsigned => {
            out.op = VectorOp::Pmuludq;
            true
        }
        VectorLanewiseOp::MulAdd => {
            out.op = VectorOp::Pmaddwd;
            true
        }
        VectorLanewiseOp::MulAddBytes => {
            out.op = VectorOp::Pmaddubsw;
            true
        }
        VectorLanewiseOp::SumAbsoluteDifference => {
            out.op = VectorOp::Psadbw;
            true
        }
        VectorLanewiseOp::MaxSigned => {
            out.op = Offset(VectorOp::Pmaxsb, width);
            true
        }
        VectorLanewiseOp::MaxUnsigned => {
            out.op = Offset(VectorOp::Pmaxub, width);
            true
        }
        VectorLanewiseOp::MinSigned => {
            out.op = Offset(VectorOp::Pminsb, width);
            true
        }
        VectorLanewiseOp::MinUnsigned => {
            out.op = Offset(VectorOp::Pminub, width);
            true
        }
        VectorLanewiseOp::MinPosition => {
            out.op = VectorOp::Phminposuw;
            !form.floating && form.lane_bytes == 2
        }
        VectorLanewiseOp::Abs => {
            out.op = Offset(VectorOp::Pabsb, width);
            true
        }
        VectorLanewiseOp::Sign => {
            out.op = Offset(VectorOp::Psignb, width);
            true
        }
        VectorLanewiseOp::ByteShuffle => {
            out.op = VectorOp::Pshufb;
            true
        }
        _ => false,
    }
}

fn ShiftForm(operation: VectorLanewiseOp, form: &SseForm, out: &mut SseInstruction) -> bool {
    let width = if form.lane_bytes == 2 {
        0
    } else if form.lane_bytes == 4 {
        1
    } else {
        2
    };
    if operation == VectorLanewiseOp::ShiftRightArithmetic && form.lane_bytes == 8 {
        return false;
    }
    out.op = Offset(
        if operation == VectorLanewiseOp::ShiftLeft {
            VectorOp::Psllw
        } else if operation == VectorLanewiseOp::ShiftRightLogical {
            VectorOp::Psrlw
        } else {
            VectorOp::Psraw
        },
        width,
    );
    true
}

fn HorizontalForm(operation: VectorLanewiseOp, form: &SseForm, out: &mut SseInstruction) -> bool {
    let wide = form.lane_bytes == 4;
    match operation {
        VectorLanewiseOp::HorizontalAdd => {
            out.op = if form.floating {
                if wide {
                    VectorOp::Haddps
                } else {
                    VectorOp::Haddpd
                }
            } else if wide {
                VectorOp::Phaddd
            } else {
                VectorOp::Phaddw
            };
            true
        }
        VectorLanewiseOp::HorizontalSub => {
            out.op = if form.floating {
                if wide {
                    VectorOp::Hsubps
                } else {
                    VectorOp::Hsubpd
                }
            } else if wide {
                VectorOp::Phsubd
            } else {
                VectorOp::Phsubw
            };
            true
        }
        VectorLanewiseOp::HorizontalAddSaturate => {
            out.op = VectorOp::Phaddsw;
            true
        }
        _ => {
            out.op = VectorOp::Phsubsw;
            true
        }
    }
}

#[inline(never)]
pub fn SseInstructionOf(
    operation: VectorLanewiseOp,
    form: &SseForm,
    out: &mut SseInstruction,
) -> bool {
    match operation {
        VectorLanewiseOp::Add => {
            out.op = FloatForm(VectorOp::Addps, form);
            form.floating
        }
        VectorLanewiseOp::Sub => {
            out.op = FloatForm(VectorOp::Subps, form);
            form.floating
        }
        VectorLanewiseOp::Mul => {
            out.op = FloatForm(VectorOp::Mulps, form);
            form.floating
        }
        VectorLanewiseOp::Div => {
            out.op = FloatForm(VectorOp::Divps, form);
            form.floating
        }
        VectorLanewiseOp::Min => {
            out.op = FloatForm(VectorOp::Minps, form);
            form.floating
        }
        VectorLanewiseOp::Max => {
            out.op = FloatForm(VectorOp::Maxps, form);
            form.floating
        }
        VectorLanewiseOp::Sqrt => {
            out.op = if form.scalar {
                if form.lane_bytes == 8 {
                    VectorOp::Sqrtsd
                } else {
                    VectorOp::Sqrtss
                }
            } else if form.lane_bytes == 8 {
                VectorOp::Sqrtpd
            } else {
                VectorOp::Sqrtps
            };
            out.repeated = form.scalar;
            true
        }
        VectorLanewiseOp::Reciprocal => {
            out.op = if form.scalar {
                VectorOp::Rcpss
            } else {
                VectorOp::Rcpps
            };
            out.repeated = form.scalar;
            true
        }
        VectorLanewiseOp::ReciprocalSqrt => {
            out.op = if form.scalar {
                VectorOp::Rsqrtss
            } else {
                VectorOp::Rsqrtps
            };
            out.repeated = form.scalar;
            true
        }
        VectorLanewiseOp::And => {
            out.op = Offset(VectorOp::Andps, if form.lane_bytes == 8 { 1 } else { 0 });
            form.floating
        }
        VectorLanewiseOp::AndNot => {
            out.op = if form.floating {
                Offset(VectorOp::Andnps, if form.lane_bytes == 8 { 1 } else { 0 })
            } else {
                VectorOp::Pandn
            };
            true
        }
        VectorLanewiseOp::Or => {
            out.op = Offset(VectorOp::Orps, if form.lane_bytes == 8 { 1 } else { 0 });
            form.floating
        }
        VectorLanewiseOp::Xor => {
            out.op = Offset(VectorOp::Xorps, if form.lane_bytes == 8 { 1 } else { 0 });
            form.floating
        }
        VectorLanewiseOp::CompareEq
        | VectorLanewiseOp::CompareLt
        | VectorLanewiseOp::CompareLe
        | VectorLanewiseOp::CompareGt
        | VectorLanewiseOp::CompareGe
        | VectorLanewiseOp::CompareNe
        | VectorLanewiseOp::CompareNotLt
        | VectorLanewiseOp::CompareNotLe
        | VectorLanewiseOp::CompareNotGt
        | VectorLanewiseOp::CompareNotGe
        | VectorLanewiseOp::CompareOrdered
        | VectorLanewiseOp::CompareUnordered => CompareForm(operation, form, out),
        VectorLanewiseOp::TestZero => {
            out.op = VectorOp::Ptestz;
            true
        }
        VectorLanewiseOp::TestCarry => {
            out.op = VectorOp::Ptestc;
            true
        }
        VectorLanewiseOp::TestMixed => {
            out.op = VectorOp::Ptestnzc;
            true
        }
        VectorLanewiseOp::Convert
        | VectorLanewiseOp::ConvertNearest
        | VectorLanewiseOp::ConvertLow => ConvertForm(operation, form, out),
        VectorLanewiseOp::Extend | VectorLanewiseOp::ExtendUnsigned => {
            ExtendForm(operation, form, out)
        }
        VectorLanewiseOp::MoveScalar
        | VectorLanewiseOp::MoveHighToLow
        | VectorLanewiseOp::MoveLowToHigh
        | VectorLanewiseOp::UnpackLow
        | VectorLanewiseOp::UnpackHigh
        | VectorLanewiseOp::DuplicateOdd
        | VectorLanewiseOp::DuplicateEven => MoveForm(operation, form, out),
        VectorLanewiseOp::ShiftLeft
        | VectorLanewiseOp::ShiftRightLogical
        | VectorLanewiseOp::ShiftRightArithmetic => ShiftForm(operation, form, out),
        VectorLanewiseOp::HorizontalAdd
        | VectorLanewiseOp::HorizontalSub
        | VectorLanewiseOp::HorizontalAddSaturate
        | VectorLanewiseOp::HorizontalSubSaturate => HorizontalForm(operation, form, out),
        VectorLanewiseOp::AddSub => {
            out.op = if form.lane_bytes == 4 {
                VectorOp::Addsubps
            } else {
                VectorOp::Addsubpd
            };
            true
        }
        VectorLanewiseOp::ByteAlign => {
            out.op = VectorOp::Palignr;
            out.literal_operand = 2;
            true
        }
        VectorLanewiseOp::Blend => {
            out.op = if form.lane_bytes == 2 {
                VectorOp::Pblendw
            } else if form.lane_bytes == 4 {
                VectorOp::Blendps
            } else {
                VectorOp::Blendpd
            };
            out.literal_operand = 2;
            true
        }
        VectorLanewiseOp::BlendVariable => {
            out.op = if form.lane_bytes == 1 {
                VectorOp::Pblendvb
            } else if form.lane_bytes == 4 {
                VectorOp::Blendvps
            } else {
                VectorOp::Blendvpd
            };
            true
        }
        _ => IntegerForm(operation, form, out),
    }
}
