# Building Rust’s standard library

Measured compiler: urustc at `18b59250a`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 1.

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O3` | 1.96× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `673fb43de` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O3` | 1.949× | 1.959× | +0.5% |
| Standard library, CPU s | 35.9 | 35.8 | -0.3% |
| panic_abort, CPU s | 0.0 | 0.0 | -12.4% |
| rustc_std_workspace_core, CPU s | 0.0 | 0.0 | +17.0% |

16 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 6.70 | 13.39 | 0.50 | 4.70 | 13.28 | 0.35 | 412 | 1,162 | 0.35 | 1,250 | 186 | 6.72 |
| std | 3.62 | 6.43 | 0.56 | 1.92 | 6.40 | 0.30 | 131 | 446 | 0.29 | 743 | 327 | 2.27 |
| test | 2.18 | 4.41 | 0.49 | 1.06 | 4.39 | 0.24 | 90 | 277 | 0.32 | 577 | 327 | 1.76 |
| proc_macro | 1.51 | 3.58 | 0.42 | 0.83 | 3.57 | 0.23 | 87 | 283 | 0.31 | 407 | 205 | 1.99 |
| alloc | 1.14 | 2.44 | 0.47 | 0.83 | 2.42 | 0.34 | 88 | 349 | 0.25 | 134 | 38 | 3.56 |
| libc | 0.42 | 0.63 | 0.66 | 0.31 | 0.63 | 0.49 | 75 | 258 | 0.29 | 152 | 1 | 123.80 |
| rustc_demangle | 0.39 | 0.62 | 0.63 | 0.28 | 0.61 | 0.45 | 53 | 175 | 0.30 | 46 | 33 | 1.40 |
| getopts | 0.30 | 0.52 | 0.59 | 0.19 | 0.51 | 0.36 | 56 | 185 | 0.30 | 64 | 27 | 2.36 |
| hashbrown | 0.20 | 0.50 | 0.39 | 0.20 | 0.49 | 0.40 | 52 | 213 | 0.24 | 12 | 1 | 9.85 |
| std_detect | 0.07 | 0.11 | 0.65 | 0.07 | 0.11 | 0.66 | 50 | 161 | 0.31 | 13 | 4 | 3.45 |
| rustc_literal_escaper | 0.07 | 0.07 | 1.06 | 0.07 | 0.06 | 1.10 | 45 | 153 | 0.29 | 8 | 0 | - |
| panic_unwind | 0.03 | 0.04 | 0.87 | 0.03 | 0.04 | 0.91 | 42 | 145 | 0.29 | 2 | 1 | 2.33 |
| unwind | 0.02 | 0.03 | 0.86 | 0.02 | 0.03 | 0.92 | 42 | 135 | 0.31 | 1 | 0 | - |
| panic_abort | 0.02 | 0.02 | 0.97 | 0.02 | 0.02 | 1.01 | 41 | 127 | 0.33 | 0 | 0 | 0.95 |
| rustc_std_workspace_std | 0.02 | 0.02 | 1.36 | 0.02 | 0.02 | 1.43 | 41 | 114 | 0.36 | 0 | 0 | - |
| rustc_std_workspace_core | 0.02 | 0.02 | 1.32 | 0.02 | 0.02 | 1.37 | 35 | 115 | 0.31 | 0 | 0 | - |
| cfg_if | 0.02 | 0.02 | 1.09 | 0.02 | 0.02 | 1.14 | 35 | 111 | 0.32 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.02 | 0.02 | 1.26 | 0.02 | 0.02 | 1.30 | 35 | 112 | 0.32 | 0 | 0 | - |
| **All** | 16.77 | 32.85 | 0.51 | 10.62 | 32.63 | 0.33 | 412 | 1,162 | 0.35 | 3,411 | 1,150 | 2.96 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.02 CPU s), `urustc_allocator` (urustc, 0.03 CPU s), `urustc_proc_macro_server` (urustc, 1.12 CPU s), `client` (rustc, 0.02 CPU s), `compiler_builtins` (rustc, 1.74 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51864155069) · [Results](results.json)
