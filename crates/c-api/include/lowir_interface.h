#pragma once

/* urustc retains the complete ABI 2–5 construction and compilation API. */
#include "lowir_abi5.h"
#undef CPPGM_LOWIR_ABI_VERSION
#define CPPGM_LOWIR_ABI_VERSION 8u

#ifdef __cplusplus
extern "C" {
#endif

enum CppgmCompileFlags
{
	CPPGM_COMPILE_FUNCTION_SECTIONS = 1,
	CPPGM_COMPILE_DATA_SECTIONS = 2
};

/* Since ABI 7, for x86-64 targets. CPPGM_OP_VECTOR takes these operations with
 * three v128 operands and gives a * b + c in each lane, rounded once. The
 * scalar CPPGM_OP_FUSED_MULTIPLY_ADD, which ABI 5 has for AArch64, takes x86-64
 * targets too.
 *
 * Not every x86-64 processor has FMA3. Reach such an instruction only after a
 * test for it. The optimizer does not move it ahead of a branch. */
enum
{
	CPPGM_SHAPE_FUSED = 10,
	CPPGM_VECTOR_FMADDPS = 214,
	CPPGM_VECTOR_FMADDPD = 215
};

/* Since ABI 8, for AArch64 targets. The CppgmAggregateElement of a 16-bit
 * floating-point value: an object of two bytes, or a record of up to four,
 * with this element crosses a call in vector registers. */
enum
{
	CPPGM_ELEMENT_F16 = 17
};

/* Since ABI 8, for AArch64 and WebAssembly targets. CPPGM_OP_UNARY takes these
 * operations on an f32 or f64 and gives an integral value of the same type:
 * the next one down, the next one up, the next one toward zero, or the nearest
 * one with a half going to the even neighbor. */
enum
{
	CPPGM_UNARY_FLOOR = 9,
	CPPGM_UNARY_CEIL = 10,
	CPPGM_UNARY_TRUNCATE = 11,
	CPPGM_UNARY_NEAREST = 12
};

/* Since ABI 6. Same ownership, error and single-use rules as cppgm_lowir_compile.
 * With flags == 0 the two calls are equivalent on every target. Linux x86-64
 * and AArch64 accept any combination of CppgmCompileFlags. Other targets
 * require zero. Unknown bits are errors.
 *
 * The flags place ordinary functions and globals in separate ELF input
 * sections for --gc-sections. Explicit section assignments, aliases and
 * COMDAT groups retain their semantics. AArch64 already separates globals. */
CPPGM_LOWIR_API int cppgm_lowir_compile_with_flags(
	CppgmLowir* module, uint32_t level, uint32_t pic, uint32_t flags);

#ifdef __cplusplus
}
#endif
