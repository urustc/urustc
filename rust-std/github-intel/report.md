# Building Rust’s standard library

Measured compiler: urustc at `5c372eace`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O3` | 1.54× |
| CPU time of parallel builds at `-O3` | 2.72× |
| Elapsed time of parallel builds at `-O3` | 2.42× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `f24d6f61b` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O3` | 1.595× | 1.543× | -3.3% |
| CPU time of parallel builds at `-O3` | 2.837× | 2.721× | -4.1% |
| Elapsed time of parallel builds at `-O3` | 2.464× | 2.416× | -1.9% |
| Standard library, CPU s | 30.0 | 30.8 | +2.8% |
| unwind, CPU s | 0.0 | 0.0 | +20.8% |
| rustc_std_workspace_std, CPU s | 0.0 | 0.0 | +12.9% |

16 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 17.6 | 1.00× | 6.4 | 1.00× |
| rustc, 16 units | 40.8 | 2.32× | 19.5 | 3.03× |
| **rustc, 16 units and the parallel frontend** | **47.9** | **2.72×** | **15.5** | **2.42×** |

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 6.70 | 9.48 | 0.71 | 3.03 | 9.38 | 0.32 | 498 | 1,151 | 0.43 | 1,271 | 183 | 6.95 |
| std | 3.05 | 4.75 | 0.64 | 1.03 | 4.73 | 0.22 | 178 | 413 | 0.43 | 688 | 345 | 2.00 |
| test | 1.89 | 3.27 | 0.58 | 0.65 | 3.26 | 0.20 | 120 | 260 | 0.46 | 515 | 322 | 1.60 |
| proc_macro | 1.32 | 2.67 | 0.49 | 0.54 | 2.67 | 0.20 | 120 | 272 | 0.44 | 370 | 197 | 1.88 |
| alloc | 1.19 | 2.04 | 0.58 | 0.47 | 2.03 | 0.23 | 132 | 352 | 0.37 | 131 | 42 | 3.13 |
| rustc_demangle | 0.31 | 0.47 | 0.66 | 0.14 | 0.46 | 0.30 | 69 | 164 | 0.42 | 43 | 33 | 1.30 |
| libc | 0.43 | 0.42 | 1.01 | 0.22 | 0.42 | 0.52 | 101 | 246 | 0.41 | 152 | 1 | 103.98 |
| getopts | 0.26 | 0.38 | 0.68 | 0.12 | 0.38 | 0.32 | 72 | 171 | 0.42 | 53 | 27 | 1.95 |
| hashbrown | 0.24 | 0.36 | 0.68 | 0.12 | 0.36 | 0.33 | 76 | 200 | 0.38 | 12 | 1 | 9.29 |
| std_detect | 0.05 | 0.08 | 0.65 | 0.05 | 0.08 | 0.61 | 58 | 155 | 0.38 | 13 | 3 | 4.41 |
| rustc_literal_escaper | 0.06 | 0.05 | 1.27 | 0.05 | 0.04 | 1.11 | 55 | 144 | 0.38 | 8 | 0 | - |
| panic_unwind | 0.02 | 0.03 | 0.93 | 0.02 | 0.02 | 0.96 | 51 | 137 | 0.37 | 2 | 1 | 2.26 |
| unwind | 0.03 | 0.02 | 1.72 | 0.03 | 0.02 | 1.79 | 51 | 129 | 0.40 | 1 | 0 | - |
| panic_abort | 0.01 | 0.01 | 0.91 | 0.01 | 0.01 | 0.95 | 48 | 126 | 0.39 | 0 | 0 | 0.87 |
| rustc_std_workspace_std | 0.01 | 0.01 | 1.17 | 0.01 | 0.01 | 1.22 | 42 | 112 | 0.38 | 0 | 0 | - |
| rustc_std_workspace_core | 0.01 | 0.01 | 0.93 | 0.01 | 0.01 | 0.97 | 37 | 113 | 0.32 | 0 | 0 | - |
| cfg_if | 0.01 | 0.01 | 1.05 | 0.01 | 0.01 | 1.08 | 37 | 109 | 0.34 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.01 | 0.01 | 0.92 | 0.01 | 0.01 | 0.94 | 37 | 109 | 0.34 | 0 | 0 | - |
| **All** | 15.60 | 24.07 | 0.65 | 6.53 | 23.91 | 0.27 | 498 | 1,151 | 0.43 | 3,258 | 1,155 | 2.82 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.06 CPU s), `urustc_allocator` (urustc, 0.02 CPU s), `urustc_proc_macro_server` (urustc, 1.18 CPU s), `client` (rustc, 0.01 CPU s), `compiler_builtins` (rustc, 2.21 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53194760150) · [Results](results.json)
