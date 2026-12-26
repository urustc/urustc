//! Floating arithmetic, estimates, comparisons, and conversions with every rounding.

use std::arch::aarch64::*;

#[path = "../neon/check.rs"]
mod check;

#[target_feature(enable = "neon")]
unsafe fn neon(mut state: u64) {
    check::check! { state;
        vabd_f32(float32x2_t, float32x2_t) -> float32x2_t;
        vabdq_f32(float32x4_t, float32x4_t) -> float32x4_t;
        vcage_f32(float32x2_t, float32x2_t) -> uint32x2_t;
        vcageq_f32(float32x4_t, float32x4_t) -> uint32x4_t;
        vcaged_f64(f64, f64) -> u64;
        vcagt_f32(float32x2_t, float32x2_t) -> uint32x2_t;
        vcagtq_f32(float32x4_t, float32x4_t) -> uint32x4_t;
        vcagtd_f64(f64, f64) -> u64;
        vpadd_f32(float32x2_t, float32x2_t) -> float32x2_t;
        vaddv_f32(float32x2_t) -> f32;
        vaddvq_f64(float64x2_t) -> f64;
        vaddvq_f32(float32x4_t) -> f32;
        vcvta_s32_f32(float32x2_t) -> int32x2_t;
        vcvtaq_s32_f32(float32x4_t) -> int32x4_t;
        vcvtas_s32_f32(f32) -> i32;
        vcvta_u32_f32(float32x2_t) -> uint32x2_t;
        vcvtaq_u32_f32(float32x4_t) -> uint32x4_t;
        vcvtas_u32_f32(f32) -> u32;
        vcvtm_s32_f32(float32x2_t) -> int32x2_t;
        vcvtmq_s32_f32(float32x4_t) -> int32x4_t;
        vcvtms_s32_f32(f32) -> i32;
        vcvtm_u32_f32(float32x2_t) -> uint32x2_t;
        vcvtmq_u32_f32(float32x4_t) -> uint32x4_t;
        vcvtms_u32_f32(f32) -> u32;
        vcvtn_s32_f32(float32x2_t) -> int32x2_t;
        vcvtnq_s32_f32(float32x4_t) -> int32x4_t;
        vcvtns_s32_f32(f32) -> i32;
        vcvtn_u32_f32(float32x2_t) -> uint32x2_t;
        vcvtnq_u32_f32(float32x4_t) -> uint32x4_t;
        vcvtns_u32_f32(f32) -> u32;
        vcvtp_s32_f32(float32x2_t) -> int32x2_t;
        vcvtpq_s32_f32(float32x4_t) -> int32x4_t;
        vcvtps_s32_f32(f32) -> i32;
        vcvtp_u32_f32(float32x2_t) -> uint32x2_t;
        vcvtpq_u32_f32(float32x4_t) -> uint32x4_t;
        vcvtps_u32_f32(f32) -> u32;
        vcvtx_f32_f64(float64x2_t) -> float32x2_t;
        vmax_f32(float32x2_t, float32x2_t) -> float32x2_t;
        vmaxq_f32(float32x4_t, float32x4_t) -> float32x4_t;
        vmaxnm_f32(float32x2_t, float32x2_t) -> float32x2_t;
        vmaxnmq_f32(float32x4_t, float32x4_t) -> float32x4_t;
        vpmaxnm_f32(float32x2_t, float32x2_t) -> float32x2_t;
        vpmaxnmq_f32(float32x4_t, float32x4_t) -> float32x4_t;
        vmaxnmvq_f32(float32x4_t) -> f32;
        vmaxnmv_f32(float32x2_t) -> f32;
        vmaxnmvq_f64(float64x2_t) -> f64;
        vpmaxnmqd_f64(float64x2_t) -> f64;
        vpmax_f32(float32x2_t, float32x2_t) -> float32x2_t;
        vpmaxq_f32(float32x4_t, float32x4_t) -> float32x4_t;
        vmaxvq_f32(float32x4_t) -> f32;
        vmaxv_f32(float32x2_t) -> f32;
        vmaxvq_f64(float64x2_t) -> f64;
        vpmaxqd_f64(float64x2_t) -> f64;
        vmin_f32(float32x2_t, float32x2_t) -> float32x2_t;
        vminq_f32(float32x4_t, float32x4_t) -> float32x4_t;
        vminnm_f32(float32x2_t, float32x2_t) -> float32x2_t;
        vminnmq_f32(float32x4_t, float32x4_t) -> float32x4_t;
        vpminnm_f32(float32x2_t, float32x2_t) -> float32x2_t;
        vpminnmq_f32(float32x4_t, float32x4_t) -> float32x4_t;
        vminnmvq_f32(float32x4_t) -> f32;
        vminnmv_f32(float32x2_t) -> f32;
        vminnmvq_f64(float64x2_t) -> f64;
        vpminnmqd_f64(float64x2_t) -> f64;
        vpmin_f32(float32x2_t, float32x2_t) -> float32x2_t;
        vpminq_f32(float32x4_t, float32x4_t) -> float32x4_t;
        vminvq_f32(float32x4_t) -> f32;
        vminv_f32(float32x2_t) -> f32;
        vminvq_f64(float64x2_t) -> f64;
        vpminqd_f64(float64x2_t) -> f64;
        vmulx_f32(float32x2_t, float32x2_t) -> float32x2_t;
        vmulxq_f32(float32x4_t, float32x4_t) -> float32x4_t;
        vmulxd_f64(f64, f64) -> f64;
        vrecpe_f32(float32x2_t) -> float32x2_t;
        vrecpeq_f32(float32x4_t) -> float32x4_t;
        vrecped_f64(f64) -> f64;
        vrecps_f32(float32x2_t, float32x2_t) -> float32x2_t;
        vrecpsq_f32(float32x4_t, float32x4_t) -> float32x4_t;
        vrecpsd_f64(f64, f64) -> f64;
        vrecpxd_f64(f64) -> f64;
        vrsqrte_f32(float32x2_t) -> float32x2_t;
        vrsqrteq_f32(float32x4_t) -> float32x4_t;
        vrsqrted_f64(f64) -> f64;
        vrsqrts_f32(float32x2_t, float32x2_t) -> float32x2_t;
        vrsqrtsq_f32(float32x4_t, float32x4_t) -> float32x4_t;
        vrsqrtsd_f64(f64, f64) -> f64;
        vcvt_n_s64_f64::<64>(float64x1_t) -> int64x1_t;
        vcvtq_n_s64_f64::<32>(float64x2_t) -> int64x2_t;
        vcvts_n_s32_f32::<1>(f32) -> i32;
        vcvt_n_u64_f64::<64>(float64x1_t) -> uint64x1_t;
        vcvtq_n_u64_f64::<32>(float64x2_t) -> uint64x2_t;
        vcvts_n_u32_f32::<1>(f32) -> u32;
        vcvt_n_f64_s64::<64>(int64x1_t) -> float64x1_t;
        vcvtq_n_f64_s64::<32>(int64x2_t) -> float64x2_t;
        vcvts_n_f32_s32::<1>(i32) -> f32;
        vcvt_n_f64_u64::<64>(uint64x1_t) -> float64x1_t;
        vcvtq_n_f64_u64::<32>(uint64x2_t) -> float64x2_t;
        vcvts_n_f32_u32::<1>(u32) -> f32;
        vfma_f32(float32x2_t, float32x2_t, float32x2_t) -> float32x2_t;
        vfmsq_f64(float64x2_t, float64x2_t, float64x2_t) -> float64x2_t;
        vfmaq_laneq_f32::<0>(float32x4_t, float32x4_t, float32x4_t) -> float32x4_t;
        vmla_f32(float32x2_t, float32x2_t, float32x2_t) -> float32x2_t;
        vdivq_f64(float64x2_t, float64x2_t) -> float64x2_t;
        vsqrt_f32(float32x2_t) -> float32x2_t;
        vrndaq_f64(float64x2_t) -> float64x2_t;
        vrndn_f32(float32x2_t) -> float32x2_t;
        vrndiq_f32(float32x4_t) -> float32x4_t;
        vrndxq_f64(float64x2_t) -> float64x2_t;
        vrndm_f32(float32x2_t) -> float32x2_t;
        vrndpq_f32(float32x4_t) -> float32x4_t;
        vcvt_f64_f32(float32x2_t) -> float64x2_t;
        vcvt_f32_f64(float64x2_t) -> float32x2_t;
        vcvtq_s32_f32(float32x4_t) -> int32x4_t;
        vcvtq_u64_f64(float64x2_t) -> uint64x2_t;
        vcvtq_f32_u32(uint32x4_t) -> float32x4_t;
        vcgtzq_f32(float32x4_t) -> uint32x4_t;
        vceqq_f64(float64x2_t, float64x2_t) -> uint64x2_t;
        vclt_f32(float32x2_t, float32x2_t) -> uint32x2_t;
        vnegq_f32(float32x4_t) -> float32x4_t;
        vabs_f64(float64x1_t) -> float64x1_t;
        vmulx_lane_f32::<0>(float32x2_t, float32x2_t) -> float32x2_t;
    }
}

fn main() {
    unsafe {
        neon(1);
    }
}
