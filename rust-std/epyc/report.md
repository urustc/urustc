# Building Rust’s standard library

Measured compiler: urustc at `e37f23a84`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 1.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O3` | 2.20× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `0afb8a876` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 4.81 | 10.35 | 0.47 | 3.69 | 10.22 | 0.36 | 417 | 1,197 | 0.35 | 1,248 | 186 | 6.70 |
| std | 2.56 | 5.23 | 0.49 | 1.52 | 5.20 | 0.29 | 134 | 446 | 0.30 | 745 | 327 | 2.28 |
| test | 1.52 | 3.45 | 0.44 | 0.77 | 3.44 | 0.22 | 93 | 276 | 0.34 | 577 | 327 | 1.76 |
| proc_macro | 1.03 | 2.83 | 0.36 | 0.63 | 2.82 | 0.23 | 87 | 285 | 0.30 | 407 | 205 | 1.99 |
| alloc | 0.79 | 2.03 | 0.39 | 0.60 | 2.01 | 0.30 | 89 | 347 | 0.26 | 134 | 38 | 3.56 |
| libc | 0.28 | 0.50 | 0.55 | 0.22 | 0.50 | 0.44 | 76 | 258 | 0.29 | 152 | 1 | 123.80 |
| rustc_demangle | 0.27 | 0.50 | 0.55 | 0.20 | 0.49 | 0.41 | 53 | 175 | 0.30 | 46 | 33 | 1.39 |
| getopts | 0.21 | 0.40 | 0.52 | 0.13 | 0.40 | 0.33 | 57 | 185 | 0.31 | 64 | 27 | 2.36 |
| hashbrown | 0.13 | 0.40 | 0.33 | 0.13 | 0.40 | 0.34 | 55 | 213 | 0.26 | 12 | 1 | 9.85 |
| std_detect | 0.05 | 0.09 | 0.59 | 0.05 | 0.09 | 0.60 | 51 | 163 | 0.31 | 13 | 4 | 3.45 |
| rustc_literal_escaper | 0.05 | 0.05 | 0.95 | 0.05 | 0.05 | 0.98 | 46 | 153 | 0.30 | 8 | 0 | - |
| panic_unwind | 0.02 | 0.03 | 0.74 | 0.03 | 0.03 | 0.85 | 43 | 145 | 0.30 | 2 | 1 | 2.33 |
| unwind | 0.02 | 0.02 | 0.93 | 0.02 | 0.02 | 1.00 | 43 | 135 | 0.32 | 1 | 0 | - |
| panic_abort | 0.02 | 0.02 | 0.89 | 0.02 | 0.02 | 0.94 | 42 | 127 | 0.33 | 0 | 0 | 0.95 |
| rustc_std_workspace_std | 0.02 | 0.02 | 1.07 | 0.02 | 0.02 | 1.15 | 42 | 114 | 0.37 | 0 | 0 | - |
| rustc_std_workspace_core | 0.01 | 0.01 | 0.86 | 0.01 | 0.01 | 0.91 | 37 | 115 | 0.32 | 0 | 0 | - |
| cfg_if | 0.01 | 0.01 | 0.89 | 0.01 | 0.01 | 0.92 | 36 | 111 | 0.33 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.01 | 0.01 | 0.90 | 0.01 | 0.01 | 0.94 | 36 | 112 | 0.33 | 0 | 0 | - |
| **All** | 11.82 | 25.97 | 0.46 | 8.13 | 25.75 | 0.32 | 417 | 1,197 | 0.35 | 3,409 | 1,150 | 2.96 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.01 CPU s), `urustc_allocator` (urustc, 0.02 CPU s), `urustc_proc_macro_server` (urustc, 0.84 CPU s), `client` (rustc, 0.01 CPU s), `compiler_builtins` (rustc, 1.32 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51965126388) · [Results](results.json)
