#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code
)]
//! Target headers and sources, grouped by runtime and include directory.
#[path = "aarch64/include/arm_neon.rs"]
pub mod arm_neon_h;

#[path = "rust/allocator.rs"]
pub mod rust_allocator;
/// The server that a procedural macro crate links to become a host. It expects
/// the frontend's wire format as its module `wire`.
pub const RUST_MACRO_SERVER: &str = include_str!("rust/macro_server.rs");
/// Its module `reads`, which notes what macros read.
pub use urc_common::compat::MACRO_READS as RUST_MACRO_READS;
/// The stand-in for the crate of the compiler's helper functions.
pub const RUST_COMPILER_BUILTINS: &str = include_str!("rust/compiler_builtins.rs");

#[path = "wasm-freestanding/include/float.rs"]
mod float_h;
#[path = "wasm-freestanding/include/stdint.rs"]
mod freestanding_stdint_h;
#[path = "wasm-freestanding/include/limits.rs"]
mod limits_h;
#[path = "wasm-freestanding/include/__cppgm_search_result.rs"]
mod search_result_h;
#[path = "wasm-freestanding/include/stdarg.rs"]
mod stdarg_h;
#[path = "wasm-freestanding/include/stdbit.rs"]
mod stdbit_h;
#[path = "wasm-freestanding/include/stddef.rs"]
mod stddef_h;
#[path = "wasm-freestanding/include/stdlib.rs"]
mod stdlib_h;
#[path = "wasm-freestanding/include/string.rs"]
mod string_h;

#[path = "wasi-c23/include/assert.rs"]
mod assert_h;
#[path = "wasi-c23/include/complex.rs"]
mod complex_h;
#[path = "wasi-c23/include/fenv.rs"]
mod fenv_h;
#[path = "wasi-c23/include/inttypes.rs"]
mod inttypes_h;
#[path = "wasi-c23/include/math.rs"]
mod math_h;
#[path = "wasi-c23/include/setjmp.rs"]
mod setjmp_h;
#[path = "wasi-c23/include/stdatomic.rs"]
mod stdatomic_h;
#[path = "wasi-c23/include/stdio.rs"]
mod stdio_h;
#[path = "wasi-c23/include/tgmath.rs"]
mod tgmath_h;
#[path = "wasi-c23/include/time.rs"]
mod time_h;
#[path = "wasi-c23/include/uchar.rs"]
mod uchar_h;
#[path = "wasi-c23/include/stdint.rs"]
mod wasi_stdint_h;
#[path = "wasi-c23/include/wchar.rs"]
mod wchar_h;

#[path = "wasi-c23/stdio/floatscan.rs"]
mod floatscan_h;
#[path = "wasi-c23/stdio/integer_width.rs"]
pub mod integer_width_h;
#[path = "wasi-c23/stdio/printf_arguments.rs"]
pub mod printf_arguments_h;
#[path = "wasi-c23/stdio/scanf_arguments.rs"]
pub mod scanf_arguments_h;
#[path = "wasi-c23/stdio/shgetc.rs"]
mod shgetc_h;
#[path = "wasi-c23/stdio/stdio_impl.rs"]
mod stdio_impl_h;
#[path = "wasi-c23/stdio/variadic.rs"]
mod variadic_h;

#[path = "wasi-c23/core_math_wasi.rs"]
mod core_math_wasi_h;
#[path = "wasi-c23/math_binary128.rs"]
mod math_binary128_h;
#[path = "wasi-c23/math_error.rs"]
pub mod math_error_h;
#[path = "wasi-c23/math_float_round.rs"]
pub mod math_float_round_h;
#[path = "wasi-c23/math_sdk_exp_data.rs"]
mod math_sdk_exp_data_h;
#[path = "wasi-c23/math_sdk_power.rs"]
pub mod math_sdk_power_h;
#[path = "wasi-c23/tgamma128_data.rs"]
mod tgamma128_data_h;

pub const AARCH64: &[(&str, &[u8])] = &[arm_neon_h::HEADER];

pub const WASM_FREESTANDING: &[(&str, &[u8])] = &[
    search_result_h::HEADER,
    float_h::HEADER,
    limits_h::HEADER,
    stdarg_h::HEADER,
    stdbit_h::HEADER,
    stddef_h::HEADER,
    freestanding_stdint_h::HEADER,
    stdlib_h::HEADER,
    string_h::HEADER,
];

pub const WASI_C23: &[(&str, &[u8])] = &[
    search_result_h::HEADER,
    float_h::HEADER,
    limits_h::HEADER,
    stdarg_h::HEADER,
    stdbit_h::HEADER,
    stddef_h::HEADER,
    stdlib_h::HEADER,
    string_h::HEADER,
    assert_h::HEADER,
    complex_h::HEADER,
    fenv_h::HEADER,
    inttypes_h::HEADER,
    math_h::HEADER,
    setjmp_h::HEADER,
    stdatomic_h::HEADER,
    wasi_stdint_h::HEADER,
    stdio_h::HEADER,
    tgmath_h::HEADER,
    time_h::HEADER,
    uchar_h::HEADER,
    wchar_h::HEADER,
];

pub const WASI_C23_STDIO: &[(&str, &[u8])] = &[
    floatscan_h::HEADER,
    integer_width_h::HEADER,
    printf_arguments_h::HEADER,
    scanf_arguments_h::HEADER,
    shgetc_h::HEADER,
    stdio_impl_h::HEADER,
    variadic_h::HEADER,
];

pub const WASI_C23_MATH: &[(&str, &[u8])] = &[
    core_math_wasi_h::HEADER,
    math_binary128_h::HEADER,
    math_error_h::HEADER,
    math_float_round_h::HEADER,
    math_sdk_exp_data_h::HEADER,
    math_sdk_power_h::HEADER,
    tgamma128_data_h::HEADER,
];

use urc_common::{binary128_h, compat};
