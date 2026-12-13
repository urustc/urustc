//! Translation of dev/runtime/aarch64/include/arm_neon.h.

pub type Int8x16 = [i8; 16];
pub type Uint8x16 = [u8; 16];
pub type Uint16x8 = [u16; 8];
pub type Uint64x2 = [u64; 2];
pub type Poly8 = u8;
pub type Poly64 = u64;
pub type Poly128 = u128;
pub type Poly8x16 = [Poly8; 16];
pub type Poly64x2 = [Poly64; 2];

pub fn vld1q_u8(address: &[u8; 16]) -> Uint8x16 {
    *address
}

pub fn vld1q_u64(address: &[u8; 16]) -> Uint64x2 {
    let bits = u128::from_le_bytes(*address);
    [bits as u64, (bits >> 64) as u64]
}

pub fn vst1q_u8(address: &mut [u8; 16], value: Uint8x16) {
    *address = value;
}

pub fn vst1q_u64(address: &mut [u8; 16], value: Uint64x2) {
    let [low, high] = value;
    *address = (u128::from(low) | (u128::from(high) << 64)).to_le_bytes();
}

pub fn vdupq_n_u8(value: u8) -> Uint8x16 {
    [value; 16]
}

pub fn veorq_u8(a: Uint8x16, b: Uint8x16) -> Uint8x16 {
    std::array::from_fn(|lane| a[lane] ^ b[lane])
}

pub fn veorq_u64(a: Uint64x2, b: Uint64x2) -> Uint64x2 {
    std::array::from_fn(|lane| a[lane] ^ b[lane])
}

pub fn vandq_u8(a: Uint8x16, b: Uint8x16) -> Uint8x16 {
    std::array::from_fn(|lane| a[lane] & b[lane])
}

pub fn vreinterpretq_u64_u8(value: Uint8x16) -> Uint64x2 {
    let bits = u128::from_le_bytes(value);
    [bits as u64, (bits >> 64) as u64]
}

pub fn vreinterpretq_p64_u64(value: Uint64x2) -> Poly64x2 {
    value
}

pub fn vreinterpretq_u64_p128(value: Poly128) -> Uint64x2 {
    [value as u64, (value >> 64) as u64]
}

pub fn vmulq_p8(a: Poly8x16, b: Poly8x16) -> Poly8x16 {
    std::array::from_fn(|lane| {
        // PMUL keeps the low eight coefficients of each lane product.
        let mut product = 0;
        for bit in 0..8 {
            if b[lane] & (1 << bit) != 0 {
                product ^= a[lane] << bit;
            }
        }
        product
    })
}

fn polynomial_product(a: Poly64, b: Poly64) -> Poly128 {
    let mut product = 0;
    for bit in 0..64 {
        if b & (1 << bit) != 0 {
            product ^= u128::from(a) << bit;
        }
    }
    product
}

pub fn vmull_p64(a: Poly64, b: Poly64) -> Poly128 {
    let (lhs, rhs): (Poly64x2, Poly64x2) = ([a, 0], [b, 0]);
    polynomial_product(lhs[0], rhs[0])
}

pub fn vmull_high_p64(a: Poly64x2, b: Poly64x2) -> Poly128 {
    polynomial_product(a[1], b[1])
}

pub fn vqtbl1q_u8(table: Uint8x16, indices: Uint8x16) -> Uint8x16 {
    indices.map(|index| table.get(usize::from(index)).copied().unwrap_or(0))
}

pub fn vqtbx1q_u8(mut initial: Uint8x16, table: Uint8x16, indices: Uint8x16) -> Uint8x16 {
    for (lane, index) in initial.iter_mut().zip(indices) {
        if let Some(&value) = table.get(usize::from(index)) {
            *lane = value;
        }
    }
    initial
}

pub fn vrev32q_u16(value: Uint16x8) -> Uint16x8 {
    std::array::from_fn(|lane| value[lane ^ 1])
}

pub fn vceqq_u8(a: Uint8x16, b: Uint8x16) -> Uint8x16 {
    std::array::from_fn(|lane| if a[lane] == b[lane] { u8::MAX } else { 0 })
}

pub fn vminvq_s8(value: Int8x16) -> i8 {
    let [mut result, rest @ ..] = value;
    for lane in rest {
        result = result.min(lane);
    }
    result
}

// The resource header keeps the target-facing GNU vector types, macro
// immediates, inline asm constraints and clobbers in their original spelling.
pub(super) const HEADER: (&str, &[u8]) = (
    "arm_neon.h",
    br###"#ifndef CPPGM_ARM_NEON_H
#define CPPGM_ARM_NEON_H

#include <stdint.h>

// Arm C Language Extensions for little-endian AArch64 Advanced SIMD.
typedef int8_t int8x16_t __attribute__((__vector_size__(16)));
typedef uint8_t uint8x16_t __attribute__((__vector_size__(16)));
typedef uint16_t uint16x8_t __attribute__((__vector_size__(16)));
typedef uint64_t uint64x2_t __attribute__((__vector_size__(16)));
typedef uint8_t poly8_t;
typedef uint64_t poly64_t;
typedef unsigned __int128 poly128_t;
typedef poly8_t poly8x16_t __attribute__((__vector_size__(16)));
typedef poly64_t poly64x2_t __attribute__((__vector_size__(16)));

#define __CPPGM_NEON_INLINE static __inline__ __attribute__((__always_inline__))

__CPPGM_NEON_INLINE uint8x16_t vld1q_u8(const uint8_t* address)
{
	uint8x16_t result;
	__builtin_memcpy(&result, address, sizeof(result));
	return result;
}

__CPPGM_NEON_INLINE uint64x2_t vld1q_u64(const uint64_t* address)
{
	uint64x2_t result;
	__builtin_memcpy(&result, address, sizeof(result));
	return result;
}

__CPPGM_NEON_INLINE void vst1q_u8(uint8_t* address, uint8x16_t value)
{
	__builtin_memcpy(address, &value, sizeof(value));
}

__CPPGM_NEON_INLINE void vst1q_u64(uint64_t* address, uint64x2_t value)
{
	__builtin_memcpy(address, &value, sizeof(value));
}

__CPPGM_NEON_INLINE uint8x16_t vdupq_n_u8(uint8_t value)
{
	uint8x16_t result;
	__asm__("dup %0.16b, %w1" : "=w"(result) : "r"(value));
	return result;
}

__CPPGM_NEON_INLINE uint8x16_t veorq_u8(uint8x16_t a, uint8x16_t b)
{
	return a ^ b;
}
__CPPGM_NEON_INLINE uint64x2_t veorq_u64(uint64x2_t a, uint64x2_t b)
{
	return a ^ b;
}
__CPPGM_NEON_INLINE uint8x16_t vandq_u8(uint8x16_t a, uint8x16_t b)
{
	return a & b;
}

#define vshlq_n_u8(value, shift) ((uint8x16_t)(value) << (shift))
#define vshrq_n_s8(value, shift) ((int8x16_t)(value) >> (shift))
#define vshrq_n_u8(value, shift) ((uint8x16_t)(value) >> (shift))
#define vgetq_lane_u64(value, lane) (((uint64x2_t)(value))[(lane)])

#define vextq_u64(a, b, lane) \
	__extension__({ \
		uint64x2_t __result; \
		__asm__("ext %0.16b, %1.16b, %2.16b, %3" : "=w"(__result) : "w"(a), "w"(b), "i"(8 * (lane))); \
		__result; \
	})

__CPPGM_NEON_INLINE uint64x2_t vreinterpretq_u64_u8(uint8x16_t value)
{
	return (uint64x2_t)value;
}
__CPPGM_NEON_INLINE poly64x2_t vreinterpretq_p64_u64(uint64x2_t value)
{
	return (poly64x2_t)value;
}
__CPPGM_NEON_INLINE uint64x2_t vreinterpretq_u64_p128(poly128_t value)
{
	return (uint64x2_t)value;
}

__CPPGM_NEON_INLINE poly8x16_t vmulq_p8(poly8x16_t a, poly8x16_t b)
{
	poly8x16_t result;
	__asm__("pmul %0.16b, %1.16b, %2.16b" : "=w"(result) : "w"(a), "w"(b));
	return result;
}

__CPPGM_NEON_INLINE poly128_t vmull_p64(poly64_t a, poly64_t b)
{
	const poly64x2_t lhs = { a, 0 }, rhs = { b, 0 };
	poly64x2_t result;
	__asm__("pmull %0.1q, %1.1d, %2.1d" : "=w"(result) : "w"(lhs), "w"(rhs));
	return (poly128_t)result;
}

__CPPGM_NEON_INLINE poly128_t vmull_high_p64(poly64x2_t a, poly64x2_t b)
{
	poly64x2_t result;
	__asm__("pmull2 %0.1q, %1.2d, %2.2d" : "=w"(result) : "w"(a), "w"(b));
	return (poly128_t)result;
}

__CPPGM_NEON_INLINE uint8x16_t vqtbl1q_u8(uint8x16_t table, uint8x16_t indices)
{
	uint8x16_t result;
	__asm__("tbl %0.16b, {%1.16b}, %2.16b" : "=w"(result) : "w"(table), "w"(indices));
	return result;
}

__CPPGM_NEON_INLINE uint8x16_t vqtbx1q_u8(uint8x16_t initial, uint8x16_t table, uint8x16_t indices)
{
	__asm__("tbx %0.16b, {%1.16b}, %2.16b" : "+w"(initial) : "w"(table), "w"(indices));
	return initial;
}

__CPPGM_NEON_INLINE uint16x8_t vrev32q_u16(uint16x8_t value)
{
	uint16x8_t result;
	__asm__("rev32 %0.8h, %1.8h" : "=w"(result) : "w"(value));
	return result;
}

__CPPGM_NEON_INLINE uint8x16_t vceqq_u8(uint8x16_t a, uint8x16_t b)
{
	return (uint8x16_t)(a == b);
}

__CPPGM_NEON_INLINE int8_t vminvq_s8(int8x16_t value)
{
	int8_t result;
	__asm__("sminv b31, %1.16b\nsmov %w0, v31.b[0]" : "=r"(result) : "w"(value) : "v31");
	return result;
}

#undef __CPPGM_NEON_INLINE
#endif
"###,
);
