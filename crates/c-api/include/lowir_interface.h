#pragma once

/* urustc retains the complete ABI 2–5 construction and compilation API. */
#include "lowir_abi5.h"
#undef CPPGM_LOWIR_ABI_VERSION
#define CPPGM_LOWIR_ABI_VERSION 6u

#ifdef __cplusplus
extern "C" {
#endif

enum CppgmCompileFlags
{
	CPPGM_COMPILE_FUNCTION_SECTIONS = 1,
	CPPGM_COMPILE_DATA_SECTIONS = 2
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
