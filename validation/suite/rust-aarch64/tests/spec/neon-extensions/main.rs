//! Operations that later versions of the architecture added.
#![feature(
    f16,
    stdarch_neon_f16,
    stdarch_neon_fcma,
    stdarch_neon_ftts,
    stdarch_neon_i8mm
)]

use std::arch::aarch64::*;

#[path = "../neon/check.rs"]
mod check;

#[target_feature(enable = "neon,crc")]
unsafe fn crc(mut state: u64) {
    check::check! { state;
        __crc32b(u32, u8) -> u32;
        __crc32cb(u32, u8) -> u32;
        __crc32ch(u32, u16) -> u32;
        __crc32cw(u32, u32) -> u32;
        __crc32h(u32, u16) -> u32;
        __crc32w(u32, u32) -> u32;
    }
}

#[target_feature(enable = "neon,dotprod")]
unsafe fn dotprod(mut state: u64) {
    check::check! { state;
        vdot_s32(int32x2_t, int8x8_t, int8x8_t) -> int32x2_t;
        vdotq_s32(int32x4_t, int8x16_t, int8x16_t) -> int32x4_t;
        vdot_u32(uint32x2_t, uint8x8_t, uint8x8_t) -> uint32x2_t;
        vdotq_u32(uint32x4_t, uint8x16_t, uint8x16_t) -> uint32x4_t;
        vdotq_lane_s32::<1>(int32x4_t, int8x16_t, int8x8_t) -> int32x4_t;
        vdot_laneq_u32::<1>(uint32x2_t, uint8x8_t, uint8x16_t) -> uint32x2_t;
    }
}

#[target_feature(enable = "neon,i8mm")]
unsafe fn i8mm(mut state: u64) {
    check::check! { state;
        vmmlaq_s32(int32x4_t, int8x16_t, int8x16_t) -> int32x4_t;
        vmmlaq_u32(uint32x4_t, uint8x16_t, uint8x16_t) -> uint32x4_t;
        vusdot_s32(int32x2_t, uint8x8_t, int8x8_t) -> int32x2_t;
        vusdotq_s32(int32x4_t, uint8x16_t, int8x16_t) -> int32x4_t;
        vusmmlaq_s32(int32x4_t, uint8x16_t, int8x16_t) -> int32x4_t;
        vsudotq_laneq_s32::<1>(int32x4_t, int8x16_t, uint8x16_t) -> int32x4_t;
    }
}

#[target_feature(enable = "neon,rdm")]
unsafe fn rdm(mut state: u64) {
    check::check! { state;
        vqrdmlah_s16(int16x4_t, int16x4_t, int16x4_t) -> int16x4_t;
        vqrdmlahq_s16(int16x8_t, int16x8_t, int16x8_t) -> int16x8_t;
        vqrdmlsh_s16(int16x4_t, int16x4_t, int16x4_t) -> int16x4_t;
        vqrdmlshq_s16(int16x8_t, int16x8_t, int16x8_t) -> int16x8_t;
        vqrdmlahs_s32(i32, i32, i32) -> i32;
        vqrdmlshh_s16(i16, i16, i16) -> i16;
        vqrdmlah_lane_s16::<0>(int16x4_t, int16x4_t, int16x4_t) -> int16x4_t;
    }
}

#[target_feature(enable = "neon,fcma")]
unsafe fn fcma(mut state: u64) {
    check::check! { state;
        vcadd_rot270_f32(float32x2_t, float32x2_t) -> float32x2_t;
        vcaddq_rot270_f32(float32x4_t, float32x4_t) -> float32x4_t;
        vcadd_rot90_f32(float32x2_t, float32x2_t) -> float32x2_t;
        vcaddq_rot90_f32(float32x4_t, float32x4_t) -> float32x4_t;
        vcmla_f32(float32x2_t, float32x2_t, float32x2_t) -> float32x2_t;
        vcmlaq_f32(float32x4_t, float32x4_t, float32x4_t) -> float32x4_t;
        vcmla_rot180_f32(float32x2_t, float32x2_t, float32x2_t) -> float32x2_t;
        vcmlaq_rot180_f32(float32x4_t, float32x4_t, float32x4_t) -> float32x4_t;
        vcmla_rot270_f32(float32x2_t, float32x2_t, float32x2_t) -> float32x2_t;
        vcmlaq_rot270_f32(float32x4_t, float32x4_t, float32x4_t) -> float32x4_t;
        vcmla_rot90_f32(float32x2_t, float32x2_t, float32x2_t) -> float32x2_t;
        vcmlaq_rot90_f32(float32x4_t, float32x4_t, float32x4_t) -> float32x4_t;
        vcmlaq_lane_f32::<0>(float32x4_t, float32x4_t, float32x2_t) -> float32x4_t;
    }
}

#[target_feature(enable = "neon,fhm")]
unsafe fn fhm(mut state: u64) {
    check::check! { state;
        vfmlalq_laneq_high_f16::<0>(float32x4_t, float16x8_t, float16x8_t) -> float32x4_t;
    }
}

#[target_feature(enable = "neon,frintts")]
unsafe fn frintts(mut state: u64) {
    check::check! { state;
        vrnd32x_f64(float64x1_t) -> float64x1_t;
        vrnd32z_f64(float64x1_t) -> float64x1_t;
        vrnd64x_f64(float64x1_t) -> float64x1_t;
        vrnd64z_f64(float64x1_t) -> float64x1_t;
        vrnd32x_f32(float32x2_t) -> float32x2_t;
        vrnd32xq_f32(float32x4_t) -> float32x4_t;
        vrnd32z_f32(float32x2_t) -> float32x2_t;
        vrnd32zq_f32(float32x4_t) -> float32x4_t;
        vrnd64x_f32(float32x2_t) -> float32x2_t;
        vrnd64xq_f32(float32x4_t) -> float32x4_t;
        vrnd64z_f32(float32x2_t) -> float32x2_t;
        vrnd64zq_f32(float32x4_t) -> float32x4_t;
    }
}

fn main() {
    unsafe {
        crc(1);
        dotprod(2);
        i8mm(3);
        rdm(4);
        fcma(5);
        fhm(6);
        frintts(7);
    }
}
