# Building Rust’s standard library

Measured compiler: urustc at `0afb8a876`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 1.

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O3` | 2.10× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `18b59250a` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 4.73 | 9.88 | 0.48 | 3.27 | 9.79 | 0.33 | 417 | 1,194 | 0.35 | 1,250 | 186 | 6.72 |
| std | 2.70 | 5.12 | 0.53 | 1.42 | 5.09 | 0.28 | 134 | 446 | 0.30 | 743 | 327 | 2.27 |
| test | 1.67 | 3.67 | 0.46 | 0.82 | 3.66 | 0.22 | 90 | 277 | 0.33 | 577 | 327 | 1.76 |
| proc_macro | 1.14 | 3.02 | 0.38 | 0.64 | 3.01 | 0.21 | 89 | 284 | 0.31 | 407 | 205 | 1.99 |
| alloc | 0.79 | 1.93 | 0.41 | 0.57 | 1.91 | 0.30 | 89 | 347 | 0.26 | 134 | 38 | 3.56 |
| rustc_demangle | 0.30 | 0.50 | 0.59 | 0.21 | 0.50 | 0.43 | 55 | 175 | 0.31 | 46 | 33 | 1.40 |
| libc | 0.30 | 0.43 | 0.69 | 0.22 | 0.43 | 0.51 | 75 | 258 | 0.29 | 152 | 1 | 123.80 |
| getopts | 0.22 | 0.43 | 0.53 | 0.14 | 0.42 | 0.32 | 57 | 185 | 0.31 | 64 | 27 | 2.36 |
| hashbrown | 0.14 | 0.38 | 0.36 | 0.14 | 0.38 | 0.36 | 53 | 213 | 0.25 | 12 | 1 | 9.85 |
| std_detect | 0.05 | 0.09 | 0.54 | 0.05 | 0.08 | 0.54 | 50 | 163 | 0.31 | 13 | 4 | 3.45 |
| rustc_literal_escaper | 0.05 | 0.05 | 0.88 | 0.05 | 0.05 | 0.91 | 45 | 153 | 0.29 | 8 | 0 | - |
| panic_unwind | 0.02 | 0.03 | 0.77 | 0.02 | 0.03 | 0.81 | 42 | 145 | 0.29 | 2 | 1 | 2.33 |
| unwind | 0.02 | 0.02 | 0.97 | 0.02 | 0.02 | 1.02 | 42 | 135 | 0.31 | 1 | 0 | - |
| panic_abort | 0.01 | 0.02 | 0.89 | 0.01 | 0.02 | 0.94 | 42 | 127 | 0.33 | 0 | 0 | 0.95 |
| rustc_std_workspace_std | 0.01 | 0.01 | 1.05 | 0.01 | 0.01 | 1.14 | 41 | 114 | 0.36 | 0 | 0 | - |
| rustc_std_workspace_core | 0.01 | 0.01 | 0.83 | 0.01 | 0.01 | 0.97 | 36 | 116 | 0.31 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.01 | 0.01 | 0.79 | 0.01 | 0.01 | 0.83 | 36 | 112 | 0.32 | 0 | 0 | - |
| cfg_if | 0.01 | 0.01 | 0.97 | 0.01 | 0.01 | 1.02 | 36 | 111 | 0.32 | 0 | 0 | - |
| **All** | 12.18 | 25.60 | 0.48 | 7.61 | 25.43 | 0.30 | 417 | 1,194 | 0.35 | 3,411 | 1,150 | 2.96 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.01 CPU s), `urustc_allocator` (urustc, 0.02 CPU s), `urustc_proc_macro_server` (urustc, 0.92 CPU s), `client` (rustc, 0.01 CPU s), `compiler_builtins` (rustc, 1.32 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51878710923) · [Results](results.json)
