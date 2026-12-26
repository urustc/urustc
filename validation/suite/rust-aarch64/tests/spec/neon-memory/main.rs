//! Loads and stores of several vectors, of a lane and of all lanes, and the lookups in tables
//! of one to four vectors.
#![feature(stdarch_neon_f16, f16)]

use std::arch::aarch64::*;

#[path = "../neon/check.rs"]
mod check;

const BYTES: [u8; 64] = {
    let mut bytes = [0; 64];
    let mut at = 0;
    while at < 64 {
        bytes[at] = (at as u8).wrapping_mul(37) ^ 0x5a;
        at += 1;
    }
    bytes
};

/// Prints what each load from `BYTES` gives.
macro_rules! load {
    ($($name:ident $(::<$lane:literal>)? ($of:ty $(, $before:ty)?);)*) => { $({
        let mut state = 5;
        let from = BYTES.as_ptr().add(1).cast::<$of>();
        let _ = &mut state;
        let value = $name $(::<$lane>)? (from $(, check::value::<$before>(&mut state))?);
        check::show(stringify!($name), value);
    })* };
}

/// Prints the memory around what each store wrote.
macro_rules! store {
    ($($name:ident $(::<$lane:literal>)? ($of:ty, $value:ty);)*) => { $({
        let mut state = 9;
        let mut memory = [0u8; 72];
        let to = memory.as_mut_ptr().add(3).cast::<$of>();
        $name $(::<$lane>)? (to, check::value::<$value>(&mut state));
        let last = memory.iter().rposition(|byte| *byte != 0).unwrap();
        assert_eq!(memory[..3], [0; 3]);
        println!("{} {:x?}", stringify!($name), &memory[3..=last]);
    })* };
}

unsafe fn loads() {
    unsafe {
        load! {
            vld1_u8(u8);
            vld1q_s16(i16);
            vld1q_f64(f64);
            vld1_s8_x2(i8);
            vld1q_u16_x3(u16);
            vld1q_s32_x4(i32);
            vld2_u8(u8);
            vld2q_s16(i16);
            vld2_f64(f64);
            vld3_u16(u16);
            vld3q_u8(u8);
            vld3q_s64(i64);
            vld4_s8(i8);
            vld4q_f32(f32);
            vld4_u64(u64);
            vld1_dup_u8(u8);
            vld1q_dup_s32(i32);
            vld1q_dup_f64(f64);
            vld2_dup_s16(i16);
            vld2q_dup_u8(u8);
            vld3_dup_f32(f32);
            vld3q_dup_s64(i64);
            vld4_dup_u8(u8);
            vld4q_dup_u16(u16);
            vld1_lane_u8::<5>(u8, uint8x8_t);
            vld1q_lane_s64::<1>(i64, int64x2_t);
            vld2_lane_s8::<7>(i8, int8x8x2_t);
            vld2q_lane_u32::<2>(u32, uint32x4x2_t);
            vld3_lane_u16::<1>(u16, uint16x4x3_t);
            vld3q_lane_f64::<0>(f64, float64x2x3_t);
            vld4_lane_s32::<1>(i32, int32x2x4_t);
            vld4q_lane_s8::<15>(i8, int8x16x4_t);
        }
    }
}

unsafe fn stores() {
    unsafe {
        store! {
            vst1_u16(u16, uint16x4_t);
            vst1q_s8(i8, int8x16_t);
            vst1_s16_x2(i16, int16x4x2_t);
            vst1q_u8_x3(u8, uint8x16x3_t);
            vst1q_f32_x4(f32, float32x4x4_t);
            vst2_s8(i8, int8x8x2_t);
            vst2q_f64(f64, float64x2x2_t);
            vst3_u32(u32, uint32x2x3_t);
            vst3q_s16(i16, int16x8x3_t);
            vst3_s64(i64, int64x1x3_t);
            vst4_u8(u8, uint8x8x4_t);
            vst4q_u32(u32, uint32x4x4_t);
            vst1_lane_u8::<6>(u8, uint8x8_t);
            vst1q_lane_f32::<3>(f32, float32x4_t);
            vst2_lane_u16::<2>(u16, uint16x4x2_t);
            vst2q_lane_s64::<1>(i64, int64x2x2_t);
            vst3_lane_f32::<0>(f32, float32x2x3_t);
            vst3q_lane_u16::<7>(u16, uint16x8x3_t);
            vst4_lane_s8::<4>(i8, int8x8x4_t);
            vst4q_lane_u64::<0>(u64, uint64x2x4_t);
        }
    }
}

/// An index past the table gives zero, or with `tbx` leaves the byte.
#[target_feature(enable = "neon")]
fn tables(mut state: u64) {
    check::check! { state;
        vtbl1_u8(uint8x8_t, uint8x8_t) -> uint8x8_t;
        vtbl4_s8(int8x8x4_t, int8x8_t) -> int8x8_t;
        vtbx3_u8(uint8x8_t, uint8x8x3_t, uint8x8_t) -> uint8x8_t;
    }
    let places = [
        0, 15, 16, 31, 32, 47, 48, 63, 64, 128, 255, 1, 17, 33, 49, 7,
    ];
    let (every, four) = unsafe { (vld1q_u8(places.as_ptr()), vld1q_u8_x4(BYTES.as_ptr())) };
    let (two, three) = (
        uint8x16x2_t(four.0, four.1),
        uint8x16x3_t(four.0, four.1, four.2),
    );
    let before = vdupq_n_u8(0xee);
    check::show("vqtbl1q_u8", vqtbl1q_u8(four.0, every));
    check::show("vqtbl2q_u8", vqtbl2q_u8(two, every));
    check::show("vqtbl3q_u8", vqtbl3q_u8(three, every));
    check::show("vqtbl4q_u8", vqtbl4q_u8(four, every));
    check::show("vqtbl2_u8", vqtbl2_u8(two, vget_low_u8(every)));
    check::show("vqtbx1q_u8", vqtbx1q_u8(before, four.0, every));
    check::show("vqtbx2q_u8", vqtbx2q_u8(before, two, every));
    check::show("vqtbx3q_u8", vqtbx3q_u8(before, three, every));
    check::show("vqtbx4q_u8", vqtbx4q_u8(before, four, every));
}

#[target_feature(enable = "neon,fp16")]
unsafe fn halves() {
    unsafe {
        load! {
            vld1q_f16(f16);
            vld2_f16(f16);
            vld4q_dup_f16(f16);
            vld3q_lane_f16::<5>(f16, float16x8x3_t);
        }
        store! {
            vst2q_f16(f16, float16x8x2_t);
            vst4_lane_f16::<3>(f16, float16x4x4_t);
        }
    }
}

fn main() {
    unsafe {
        loads();
        stores();
        tables(3);
        halves();
    }
}
