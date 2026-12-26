//! Vectors of halves, which need the feature `fp16`.
#![feature(f16, stdarch_neon_f16, stdarch_neon_fcma)]

use std::arch::aarch64::*;

#[path = "../neon/check.rs"]
mod check;

// Only the low halves: some versions of QEMU set the bits above a negative one.
#[target_feature(enable = "neon,fp16")]
fn vcvth_n_s32_low(value: f16) -> i16 {
    vcvth_n_s32_f16::<16>(value) as i16
}
#[target_feature(enable = "neon,fp16")]
fn vcvth_n_s64_low(value: f16) -> i16 {
    vcvth_n_s64_f16::<8>(value) as i16
}

#[target_feature(enable = "neon,fp16,fhm,fcma")]
unsafe fn fp16(mut state: u64) {
    check::check! { state;
        vabd_f16(float16x4_t, float16x4_t) -> float16x4_t;
        vabdq_f16(float16x8_t, float16x8_t) -> float16x8_t;
        vcage_f16(float16x4_t, float16x4_t) -> uint16x4_t;
        vcageq_f16(float16x8_t, float16x8_t) -> uint16x8_t;
        vcageh_f16(f16, f16) -> u16;
        vcagt_f16(float16x4_t, float16x4_t) -> uint16x4_t;
        vcagtq_f16(float16x8_t, float16x8_t) -> uint16x8_t;
        vcagth_f16(f16, f16) -> u16;
        vpadd_f16(float16x4_t, float16x4_t) -> float16x4_t;
        vcvta_s16_f16(float16x4_t) -> int16x4_t;
        vcvtaq_s16_f16(float16x8_t) -> int16x8_t;
        vcvtah_s16_f16(f16) -> i16;
        vcvta_u16_f16(float16x4_t) -> uint16x4_t;
        vcvtaq_u16_f16(float16x8_t) -> uint16x8_t;
        vcvtah_u16_f16(f16) -> u16;
        vcvtm_s16_f16(float16x4_t) -> int16x4_t;
        vcvtmq_s16_f16(float16x8_t) -> int16x8_t;
        vcvtmh_s16_f16(f16) -> i16;
        vcvtm_u16_f16(float16x4_t) -> uint16x4_t;
        vcvtmq_u16_f16(float16x8_t) -> uint16x8_t;
        vcvtmh_u16_f16(f16) -> u16;
        vcvtn_s16_f16(float16x4_t) -> int16x4_t;
        vcvtnq_s16_f16(float16x8_t) -> int16x8_t;
        vcvtnh_s16_f16(f16) -> i16;
        vcvtn_u16_f16(float16x4_t) -> uint16x4_t;
        vcvtnq_u16_f16(float16x8_t) -> uint16x8_t;
        vcvtnh_u16_f16(f16) -> u16;
        vcvtp_s16_f16(float16x4_t) -> int16x4_t;
        vcvtpq_s16_f16(float16x8_t) -> int16x8_t;
        vcvtph_s16_f16(f16) -> i16;
        vcvtp_u16_f16(float16x4_t) -> uint16x4_t;
        vcvtpq_u16_f16(float16x8_t) -> uint16x8_t;
        vcvtph_u16_f16(f16) -> u16;
        vmax_f16(float16x4_t, float16x4_t) -> float16x4_t;
        vmaxq_f16(float16x8_t, float16x8_t) -> float16x8_t;
        vmaxh_f16(f16, f16) -> f16;
        vmaxnm_f16(float16x4_t, float16x4_t) -> float16x4_t;
        vmaxnmq_f16(float16x8_t, float16x8_t) -> float16x8_t;
        vmaxnmh_f16(f16, f16) -> f16;
        vpmaxnm_f16(float16x4_t, float16x4_t) -> float16x4_t;
        vpmaxnmq_f16(float16x8_t, float16x8_t) -> float16x8_t;
        vmaxnmv_f16(float16x4_t) -> f16;
        vmaxnmvq_f16(float16x8_t) -> f16;
        vpmax_f16(float16x4_t, float16x4_t) -> float16x4_t;
        vpmaxq_f16(float16x8_t, float16x8_t) -> float16x8_t;
        vmaxv_f16(float16x4_t) -> f16;
        vmaxvq_f16(float16x8_t) -> f16;
        vmin_f16(float16x4_t, float16x4_t) -> float16x4_t;
        vminq_f16(float16x8_t, float16x8_t) -> float16x8_t;
        vminh_f16(f16, f16) -> f16;
        vminnm_f16(float16x4_t, float16x4_t) -> float16x4_t;
        vminnmq_f16(float16x8_t, float16x8_t) -> float16x8_t;
        vminnmh_f16(f16, f16) -> f16;
        vpminnm_f16(float16x4_t, float16x4_t) -> float16x4_t;
        vpminnmq_f16(float16x8_t, float16x8_t) -> float16x8_t;
        vminnmv_f16(float16x4_t) -> f16;
        vminnmvq_f16(float16x8_t) -> f16;
        vpmin_f16(float16x4_t, float16x4_t) -> float16x4_t;
        vpminq_f16(float16x8_t, float16x8_t) -> float16x8_t;
        vminv_f16(float16x4_t) -> f16;
        vminvq_f16(float16x8_t) -> f16;
        vfmlal_low_f16(float32x2_t, float16x4_t, float16x4_t) -> float32x2_t;
        vfmlalq_low_f16(float32x4_t, float16x8_t, float16x8_t) -> float32x4_t;
        vfmlal_high_f16(float32x2_t, float16x4_t, float16x4_t) -> float32x2_t;
        vfmlalq_high_f16(float32x4_t, float16x8_t, float16x8_t) -> float32x4_t;
        vfmlsl_low_f16(float32x2_t, float16x4_t, float16x4_t) -> float32x2_t;
        vfmlslq_low_f16(float32x4_t, float16x8_t, float16x8_t) -> float32x4_t;
        vfmlsl_high_f16(float32x2_t, float16x4_t, float16x4_t) -> float32x2_t;
        vfmlslq_high_f16(float32x4_t, float16x8_t, float16x8_t) -> float32x4_t;
        vmulx_f16(float16x4_t, float16x4_t) -> float16x4_t;
        vmulxq_f16(float16x8_t, float16x8_t) -> float16x8_t;
        vmulxh_f16(f16, f16) -> f16;
        vrecpe_f16(float16x4_t) -> float16x4_t;
        vrecpeq_f16(float16x8_t) -> float16x8_t;
        vrecpeh_f16(f16) -> f16;
        vrecps_f16(float16x4_t, float16x4_t) -> float16x4_t;
        vrecpsq_f16(float16x8_t, float16x8_t) -> float16x8_t;
        vrecpsh_f16(f16, f16) -> f16;
        vrecpxh_f16(f16) -> f16;
        vrsqrte_f16(float16x4_t) -> float16x4_t;
        vrsqrteq_f16(float16x8_t) -> float16x8_t;
        vrsqrteh_f16(f16) -> f16;
        vrsqrts_f16(float16x4_t, float16x4_t) -> float16x4_t;
        vrsqrtsq_f16(float16x8_t, float16x8_t) -> float16x8_t;
        vrsqrtsh_f16(f16, f16) -> f16;
        vcadd_rot270_f16(float16x4_t, float16x4_t) -> float16x4_t;
        vcaddq_rot270_f16(float16x8_t, float16x8_t) -> float16x8_t;
        vcadd_rot90_f16(float16x4_t, float16x4_t) -> float16x4_t;
        vcaddq_rot90_f16(float16x8_t, float16x8_t) -> float16x8_t;
        vcvt_n_s16_f16::<8>(float16x4_t) -> int16x4_t;
        vcvtq_n_s16_f16::<1>(float16x8_t) -> int16x8_t;
        vcvth_n_s32_low(f16) -> i16;
        vcvth_n_s64_low(f16) -> i16;
        vcvt_n_u16_f16::<1>(float16x4_t) -> uint16x4_t;
        vcvtq_n_u16_f16::<16>(float16x8_t) -> uint16x8_t;
        vcvth_n_u32_f16::<8>(f16) -> u32;
        vcvth_n_u64_f16::<1>(f16) -> u64;
        vcvt_n_f16_s16::<16>(int16x4_t) -> float16x4_t;
        vcvtq_n_f16_s16::<8>(int16x8_t) -> float16x8_t;
        vcvth_n_f16_s32::<1>(i32) -> f16;
        vcvth_n_f16_s64::<16>(i64) -> f16;
        vcvt_n_f16_u16::<8>(uint16x4_t) -> float16x4_t;
        vcvtq_n_f16_u16::<1>(uint16x8_t) -> float16x8_t;
        vcvth_n_f16_u32::<16>(u32) -> f16;
        vcvth_n_f16_u64::<8>(u64) -> f16;
        vadd_f16(float16x4_t, float16x4_t) -> float16x4_t;
        vmulq_f16(float16x8_t, float16x8_t) -> float16x8_t;
        vdiv_f16(float16x4_t, float16x4_t) -> float16x4_t;
        vsqrtq_f16(float16x8_t) -> float16x8_t;
        vfmaq_f16(float16x8_t, float16x8_t, float16x8_t) -> float16x8_t;
        vrndq_f16(float16x8_t) -> float16x8_t;
        vcvtq_f16_s16(int16x8_t) -> float16x8_t;
        vcvt_u16_f16(float16x4_t) -> uint16x4_t;
        vcgtq_f16(float16x8_t, float16x8_t) -> uint16x8_t;
        vmul_lane_f16::<0>(float16x4_t, float16x4_t) -> float16x4_t;
        vaddh_f16(f16, f16) -> f16;
        vdivh_f16(f16, f16) -> f16;
        vcvth_s64_f16(f16) -> i64;
        vcvth_f16_u32(u32) -> f16;
    }
}

fn main() {
    unsafe {
        fp16(1);
    }
}
