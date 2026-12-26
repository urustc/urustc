# Building Rust’s standard library

Measured compiler: urustc at `673fb43de`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 1.

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O3` | 1.95× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 6.62 | 13.34 | 0.50 | 4.70 | 13.23 | 0.36 | 412 | 1,162 | 0.35 | 1,250 | 186 | 6.72 |
| std | 3.63 | 6.21 | 0.58 | 1.92 | 6.18 | 0.31 | 131 | 446 | 0.29 | 743 | 327 | 2.27 |
| test | 2.18 | 4.35 | 0.50 | 1.06 | 4.34 | 0.25 | 90 | 277 | 0.32 | 577 | 327 | 1.76 |
| proc_macro | 1.50 | 3.52 | 0.43 | 0.83 | 3.50 | 0.24 | 87 | 283 | 0.31 | 407 | 205 | 1.99 |
| alloc | 1.12 | 2.48 | 0.45 | 0.81 | 2.46 | 0.33 | 88 | 346 | 0.25 | 134 | 38 | 3.56 |
| libc | 0.41 | 0.62 | 0.67 | 0.31 | 0.61 | 0.50 | 75 | 258 | 0.29 | 152 | 1 | 123.80 |
| rustc_demangle | 0.39 | 0.61 | 0.63 | 0.27 | 0.61 | 0.45 | 52 | 173 | 0.30 | 46 | 33 | 1.40 |
| getopts | 0.30 | 0.51 | 0.59 | 0.18 | 0.51 | 0.36 | 56 | 185 | 0.30 | 64 | 27 | 2.36 |
| hashbrown | 0.19 | 0.50 | 0.38 | 0.19 | 0.49 | 0.38 | 52 | 211 | 0.25 | 12 | 1 | 9.85 |
| std_detect | 0.08 | 0.12 | 0.68 | 0.08 | 0.11 | 0.70 | 50 | 161 | 0.31 | 13 | 4 | 3.45 |
| rustc_literal_escaper | 0.07 | 0.07 | 1.08 | 0.07 | 0.06 | 1.11 | 45 | 153 | 0.29 | 8 | 0 | - |
| panic_unwind | 0.03 | 0.04 | 0.89 | 0.03 | 0.04 | 0.93 | 42 | 145 | 0.29 | 2 | 1 | 2.33 |
| unwind | 0.02 | 0.03 | 0.91 | 0.02 | 0.03 | 0.96 | 42 | 135 | 0.31 | 1 | 0 | - |
| panic_abort | 0.02 | 0.02 | 1.11 | 0.02 | 0.02 | 1.16 | 41 | 127 | 0.33 | 0 | 0 | 0.95 |
| rustc_std_workspace_std | 0.03 | 0.02 | 1.53 | 0.03 | 0.02 | 1.60 | 41 | 114 | 0.36 | 0 | 0 | - |
| cfg_if | 0.02 | 0.02 | 1.08 | 0.02 | 0.02 | 1.13 | 35 | 111 | 0.32 | 0 | 0 | - |
| rustc_std_workspace_core | 0.02 | 0.02 | 1.14 | 0.02 | 0.02 | 1.20 | 35 | 115 | 0.30 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.02 | 0.02 | 1.25 | 0.02 | 0.02 | 1.29 | 35 | 111 | 0.32 | 0 | 0 | - |
| **All** | 16.66 | 32.47 | 0.51 | 10.60 | 32.25 | 0.33 | 412 | 1,162 | 0.35 | 3,411 | 1,150 | 2.96 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.02 CPU s), `urustc_allocator` (urustc, 0.03 CPU s), `urustc_proc_macro_server` (urustc, 1.11 CPU s), `client` (rustc, 0.02 CPU s), `compiler_builtins` (rustc, 1.75 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51842999843) · [Results](results.json)
