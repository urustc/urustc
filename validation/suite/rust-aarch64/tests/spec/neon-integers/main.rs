//! Integer arithmetic: halving, saturating, doubling, polynomial, pairwise and across.

use std::arch::aarch64::*;

#[path = "../neon/check.rs"]
mod check;

#[target_feature(enable = "neon")]
unsafe fn neon(mut state: u64) {
    check::check! { state;
        vabsd_s64(i64) -> i64;
        vpadd_s8(int8x8_t, int8x8_t) -> int8x8_t;
        vcls_s8(int8x8_t) -> int8x8_t;
        vclsq_s8(int8x16_t) -> int8x16_t;
        vmul_p8(poly8x8_t, poly8x8_t) -> poly8x8_t;
        vmulq_p8(poly8x16_t, poly8x16_t) -> poly8x16_t;
        vmull_p8(poly8x8_t, poly8x8_t) -> poly16x8_t;
        vraddhn_s16(int16x8_t, int16x8_t) -> int8x8_t;
        vrsubhn_s16(int16x8_t, int16x8_t) -> int8x8_t;
        vabd_s8(int8x8_t, int8x8_t) -> int8x8_t;
        vabdq_s8(int8x16_t, int8x16_t) -> int8x16_t;
        vpaddl_s8(int8x8_t) -> int16x4_t;
        vpaddlq_s8(int8x16_t) -> int16x8_t;
        vpaddl_s32(int32x2_t) -> int64x1_t;
        vaddlv_s16(int16x4_t) -> i32;
        vaddlvq_s16(int16x8_t) -> i32;
        vaddlvq_s8(int8x16_t) -> i16;
        vaddlv_s8(int8x8_t) -> i16;
        vaddlv_s32(int32x2_t) -> i64;
        vqmovnd_s64(i64) -> i32;
        vqmovnd_u64(u64) -> u32;
        vhadd_s8(int8x8_t, int8x8_t) -> int8x8_t;
        vhaddq_s8(int8x16_t, int8x16_t) -> int8x16_t;
        vhsub_s16(int16x4_t, int16x4_t) -> int16x4_t;
        vhsubq_s16(int16x8_t, int16x8_t) -> int16x8_t;
        vpmax_s8(int8x8_t, int8x8_t) -> int8x8_t;
        vpmaxq_s8(int8x16_t, int8x16_t) -> int8x16_t;
        vpmin_s8(int8x8_t, int8x8_t) -> int8x8_t;
        vpminq_s8(int8x16_t, int8x16_t) -> int8x16_t;
        vqabs_s8(int8x8_t) -> int8x8_t;
        vqabsq_s8(int8x16_t) -> int8x16_t;
        vqabss_s32(i32) -> i32;
        vqadds_s32(i32, i32) -> i32;
        vqdmulh_s16(int16x4_t, int16x4_t) -> int16x4_t;
        vqdmulhq_s16(int16x8_t, int16x8_t) -> int16x8_t;
        vqdmull_s16(int16x4_t, int16x4_t) -> int32x4_t;
        vqdmulls_s32(i32, i32) -> i64;
        vqneg_s8(int8x8_t) -> int8x8_t;
        vqnegq_s8(int8x16_t) -> int8x16_t;
        vqrdmulh_s16(int16x4_t, int16x4_t) -> int16x4_t;
        vqrdmulhq_s16(int16x8_t, int16x8_t) -> int16x8_t;
        vqsubs_s32(i32, i32) -> i32;
        vqmovn_s16(int16x8_t) -> int8x8_t;
        vqmovun_s16(int16x8_t) -> uint8x8_t;
        vrhadd_s8(int8x8_t, int8x8_t) -> int8x8_t;
        vrhaddq_s8(int8x16_t, int8x16_t) -> int8x16_t;
        vuqadd_s8(int8x8_t, uint8x8_t) -> int8x8_t;
        vuqaddq_s8(int8x16_t, uint8x16_t) -> int8x16_t;
        vuqaddd_s64(i64, u64) -> i64;
        vabd_u8(uint8x8_t, uint8x8_t) -> uint8x8_t;
        vabdq_u8(uint8x16_t, uint8x16_t) -> uint8x16_t;
        vpaddl_u8(uint8x8_t) -> uint16x4_t;
        vpaddlq_u8(uint8x16_t) -> uint16x8_t;
        vpaddl_u32(uint32x2_t) -> uint64x1_t;
        vaddlv_u16(uint16x4_t) -> u32;
        vaddlvq_u16(uint16x8_t) -> u32;
        vaddlvq_u8(uint8x16_t) -> u16;
        vaddlv_u8(uint8x8_t) -> u16;
        vaddlv_u32(uint32x2_t) -> u64;
        vhadd_u8(uint8x8_t, uint8x8_t) -> uint8x8_t;
        vhaddq_u8(uint8x16_t, uint8x16_t) -> uint8x16_t;
        vhsub_u8(uint8x8_t, uint8x8_t) -> uint8x8_t;
        vhsubq_u8(uint8x16_t, uint8x16_t) -> uint8x16_t;
        vpmax_u8(uint8x8_t, uint8x8_t) -> uint8x8_t;
        vpmaxq_u8(uint8x16_t, uint8x16_t) -> uint8x16_t;
        vpmin_u8(uint8x8_t, uint8x8_t) -> uint8x8_t;
        vpminq_u8(uint8x16_t, uint8x16_t) -> uint8x16_t;
        vqadds_u32(u32, u32) -> u32;
        vqsubs_u32(u32, u32) -> u32;
        vqmovn_u16(uint16x8_t) -> uint8x8_t;
        vrecpe_u32(uint32x2_t) -> uint32x2_t;
        vrecpeq_u32(uint32x4_t) -> uint32x4_t;
        vrhadd_u8(uint8x8_t, uint8x8_t) -> uint8x8_t;
        vrhaddq_u8(uint8x16_t, uint8x16_t) -> uint8x16_t;
        vrsqrte_u32(uint32x2_t) -> uint32x2_t;
        vrsqrteq_u32(uint32x4_t) -> uint32x4_t;
        vsqadd_u8(uint8x8_t, int8x8_t) -> uint8x8_t;
        vsqaddq_u8(uint8x16_t, int8x16_t) -> uint8x16_t;
        vsqaddd_u64(u64, i64) -> u64;
        vqadd_s8(int8x8_t, int8x8_t) -> int8x8_t;
        vqaddq_u16(uint16x8_t, uint16x8_t) -> uint16x8_t;
        vqsub_u8(uint8x8_t, uint8x8_t) -> uint8x8_t;
        vqsubq_s64(int64x2_t, int64x2_t) -> int64x2_t;
        vaddhn_s16(int16x8_t, int16x8_t) -> int8x8_t;
        vsubhn_u32(uint32x4_t, uint32x4_t) -> uint16x4_t;
        vmull_s8(int8x8_t, int8x8_t) -> int16x8_t;
        vmull_high_u16(uint16x8_t, uint16x8_t) -> uint32x4_t;
        vqdmull_lane_s16::<0>(int16x4_t, int16x4_t) -> int32x4_t;
        vqdmlal_s32(int64x2_t, int32x2_t, int32x2_t) -> int64x2_t;
        vqdmlsls_s32(i64, i32, i32) -> i64;
        vcnt_u8(uint8x8_t) -> uint8x8_t;
        vclzq_s16(int16x8_t) -> int16x8_t;
        vrbitq_u8(uint8x16_t) -> uint8x16_t;
        vrev64_u8(uint8x8_t) -> uint8x8_t;
        vmaxvq_s8(int8x16_t) -> i8;
        vminv_u16(uint16x4_t) -> u16;
        vaddvq_u32(uint32x4_t) -> u32;
        vmaxq_s16(int16x8_t, int16x8_t) -> int16x8_t;
        vminq_u32(uint32x4_t, uint32x4_t) -> uint32x4_t;
        vzip1q_s8(int8x16_t, int8x16_t) -> int8x16_t;
        vuzp2_u8(uint8x8_t, uint8x8_t) -> uint8x8_t;
        vtrnq_s16(int16x8_t, int16x8_t) -> int16x8x2_t;
        vextq_u8::<0>(uint8x16_t, uint8x16_t) -> uint8x16_t;
        vbslq_u32(uint32x4_t, uint32x4_t, uint32x4_t) -> uint32x4_t;
    }
}

fn main() {
    unsafe {
        neon(1);
    }
}
