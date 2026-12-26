//! Shifts by a vector and by a constant, with rounding, saturation and narrowing.

use std::arch::aarch64::*;

#[path = "../neon/check.rs"]
mod check;

#[target_feature(enable = "neon")]
unsafe fn neon(mut state: u64) {
    check::check! { state;
        vqrshl_s8(int8x8_t, int8x8_t) -> int8x8_t;
        vqrshlq_s8(int8x16_t, int8x16_t) -> int8x16_t;
        vqrshld_s64(i64, i64) -> i64;
        vqshl_s8(int8x8_t, int8x8_t) -> int8x8_t;
        vqshlq_s8(int8x16_t, int8x16_t) -> int8x16_t;
        vqshld_s64(i64, i64) -> i64;
        vqshrnd_n_s64::<1>(i64) -> i32;
        vrshl_s8(int8x8_t, int8x8_t) -> int8x8_t;
        vrshlq_s8(int8x16_t, int8x16_t) -> int8x16_t;
        vrshld_s64(i64, i64) -> i64;
        vshl_s8(int8x8_t, int8x8_t) -> int8x8_t;
        vshlq_s8(int8x16_t, int8x16_t) -> int8x16_t;
        vqrshl_u8(uint8x8_t, int8x8_t) -> uint8x8_t;
        vqrshlq_u8(uint8x16_t, int8x16_t) -> uint8x16_t;
        vqrshls_u32(u32, i32) -> u32;
        vqshl_u8(uint8x8_t, int8x8_t) -> uint8x8_t;
        vqshlq_u8(uint8x16_t, int8x16_t) -> uint8x16_t;
        vqshld_u64(u64, i64) -> u64;
        vqshrnd_n_u64::<1>(u64) -> u32;
        vrshl_u8(uint8x8_t, int8x8_t) -> uint8x8_t;
        vrshlq_u8(uint8x16_t, int8x16_t) -> uint8x16_t;
        vrshld_u64(u64, i64) -> u64;
        vshl_u8(uint8x8_t, int8x8_t) -> uint8x8_t;
        vshlq_u8(uint8x16_t, int8x16_t) -> uint8x16_t;
        vshlq_n_s8::<0>(int8x16_t) -> int8x16_t;
        vshr_n_s16::<16>(int16x4_t) -> int16x4_t;
        vshrq_n_u32::<16>(uint32x4_t) -> uint32x4_t;
        vrshr_n_s8::<1>(int8x8_t) -> int8x8_t;
        vrshrq_n_u64::<64>(uint64x2_t) -> uint64x2_t;
        vsra_n_s32::<16>(int32x2_t, int32x2_t) -> int32x2_t;
        vrsraq_n_u16::<1>(uint16x8_t, uint16x8_t) -> uint16x8_t;
        vshll_n_s8::<8>(int8x8_t) -> int16x8_t;
        vshll_n_u16::<8>(uint16x4_t) -> uint32x4_t;
        vshll_high_n_s32::<0>(int32x4_t) -> int64x2_t;
        vqshl_n_s8::<7>(int8x8_t) -> int8x8_t;
        vqshlq_n_u32::<15>(uint32x4_t) -> uint32x4_t;
        vqshlu_n_s8::<0>(int8x8_t) -> uint8x8_t;
        vqshluq_n_s64::<63>(int64x2_t) -> uint64x2_t;
        vshrn_n_s16::<4>(int16x8_t) -> int8x8_t;
        vshrn_high_n_u32::<1>(uint16x4_t, uint32x4_t) -> uint16x8_t;
        vrshrn_n_s16::<8>(int16x8_t) -> int8x8_t;
        vrshrn_n_u64::<16>(uint64x2_t) -> uint32x2_t;
        vqshrn_n_s16::<1>(int16x8_t) -> int8x8_t;
        vqshrn_n_u32::<16>(uint32x4_t) -> uint16x4_t;
        vqshrun_n_s16::<4>(int16x8_t) -> uint8x8_t;
        vqshrun_n_s64::<1>(int64x2_t) -> uint32x2_t;
        vqrshrn_n_s32::<16>(int32x4_t) -> int16x4_t;
        vqrshrn_n_u64::<16>(uint64x2_t) -> uint32x2_t;
        vqrshrun_n_s16::<1>(int16x8_t) -> uint8x8_t;
        vqrshrun_n_s32::<16>(int32x4_t) -> uint16x4_t;
        vqshrns_n_s32::<8>(i32) -> i16;
        vqrshrunh_n_s16::<1>(i16) -> u8;
        vsri_n_s8::<8>(int8x8_t, int8x8_t) -> int8x8_t;
        vsriq_n_u64::<32>(uint64x2_t, uint64x2_t) -> uint64x2_t;
        vsli_n_u16::<0>(uint16x4_t, uint16x4_t) -> uint16x4_t;
        vsliq_n_s32::<31>(int32x4_t, int32x4_t) -> int32x4_t;
        vshld_s64(i64, i64) -> i64;
        vrshrd_n_u64::<1>(u64) -> u64;
    }
}

fn main() {
    unsafe {
        neon(1);
    }
}
