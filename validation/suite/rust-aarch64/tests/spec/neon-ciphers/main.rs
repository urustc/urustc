//! Steps of AES, SHA-1, SHA-2, SHA-3, SM3 and SM4.
#![feature(stdarch_neon_sm4)]

use std::arch::aarch64::*;

#[path = "../neon/check.rs"]
mod check;

#[target_feature(enable = "neon,aes")]
unsafe fn aes(mut state: u64) {
    check::check! { state;
        vaesdq_u8(uint8x16_t, uint8x16_t) -> uint8x16_t;
        vaeseq_u8(uint8x16_t, uint8x16_t) -> uint8x16_t;
        vaesimcq_u8(uint8x16_t) -> uint8x16_t;
        vaesmcq_u8(uint8x16_t) -> uint8x16_t;
        vmull_p64(u64, u64) -> u128;
    }
}

#[target_feature(enable = "neon,sha2")]
unsafe fn sha2(mut state: u64) {
    check::check! { state;
        vsha1cq_u32(uint32x4_t, u32, uint32x4_t) -> uint32x4_t;
        vsha1h_u32(u32) -> u32;
        vsha1mq_u32(uint32x4_t, u32, uint32x4_t) -> uint32x4_t;
        vsha1pq_u32(uint32x4_t, u32, uint32x4_t) -> uint32x4_t;
        vsha1su0q_u32(uint32x4_t, uint32x4_t, uint32x4_t) -> uint32x4_t;
        vsha1su1q_u32(uint32x4_t, uint32x4_t) -> uint32x4_t;
        vsha256hq_u32(uint32x4_t, uint32x4_t, uint32x4_t) -> uint32x4_t;
        vsha256h2q_u32(uint32x4_t, uint32x4_t, uint32x4_t) -> uint32x4_t;
        vsha256su0q_u32(uint32x4_t, uint32x4_t) -> uint32x4_t;
        vsha256su1q_u32(uint32x4_t, uint32x4_t, uint32x4_t) -> uint32x4_t;
    }
}

#[target_feature(enable = "neon,sha3")]
unsafe fn sha3(mut state: u64) {
    check::check! { state;
        vbcaxq_s8(int8x16_t, int8x16_t, int8x16_t) -> int8x16_t;
        vbcaxq_s16(int16x8_t, int16x8_t, int16x8_t) -> int16x8_t;
        vbcaxq_u8(uint8x16_t, uint8x16_t, uint8x16_t) -> uint8x16_t;
        vbcaxq_u16(uint16x8_t, uint16x8_t, uint16x8_t) -> uint16x8_t;
        veor3q_s8(int8x16_t, int8x16_t, int8x16_t) -> int8x16_t;
        veor3q_s16(int16x8_t, int16x8_t, int16x8_t) -> int16x8_t;
        veor3q_u8(uint8x16_t, uint8x16_t, uint8x16_t) -> uint8x16_t;
        veor3q_u16(uint16x8_t, uint16x8_t, uint16x8_t) -> uint16x8_t;
        vrax1q_u64(uint64x2_t, uint64x2_t) -> uint64x2_t;
        vsha512hq_u64(uint64x2_t, uint64x2_t, uint64x2_t) -> uint64x2_t;
        vsha512h2q_u64(uint64x2_t, uint64x2_t, uint64x2_t) -> uint64x2_t;
        vsha512su0q_u64(uint64x2_t, uint64x2_t) -> uint64x2_t;
        vsha512su1q_u64(uint64x2_t, uint64x2_t, uint64x2_t) -> uint64x2_t;
        vxarq_u64::<63>(uint64x2_t, uint64x2_t) -> uint64x2_t;
    }
}

#[target_feature(enable = "neon,sm4")]
unsafe fn sm4(mut state: u64) {
    check::check! { state;
        vsm3partw1q_u32(uint32x4_t, uint32x4_t, uint32x4_t) -> uint32x4_t;
        vsm3partw2q_u32(uint32x4_t, uint32x4_t, uint32x4_t) -> uint32x4_t;
        vsm3ss1q_u32(uint32x4_t, uint32x4_t, uint32x4_t) -> uint32x4_t;
        vsm3tt1aq_u32::<0>(uint32x4_t, uint32x4_t, uint32x4_t) -> uint32x4_t;
        vsm3tt1bq_u32::<3>(uint32x4_t, uint32x4_t, uint32x4_t) -> uint32x4_t;
        vsm3tt2aq_u32::<1>(uint32x4_t, uint32x4_t, uint32x4_t) -> uint32x4_t;
        vsm3tt2bq_u32::<0>(uint32x4_t, uint32x4_t, uint32x4_t) -> uint32x4_t;
        vsm4eq_u32(uint32x4_t, uint32x4_t) -> uint32x4_t;
        vsm4ekeyq_u32(uint32x4_t, uint32x4_t) -> uint32x4_t;
    }
}

fn main() {
    unsafe {
        aes(1);
        sha2(2);
        sha3(3);
        sm4(4);
    }
}
