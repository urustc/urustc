# Building Rust’s standard library

Measured compiler: urustc at `292905280`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O3` | 1.47× |
| CPU time of parallel builds at `-O3` | 2.60× |
| Elapsed time of parallel builds at `-O3` | 2.24× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `b694319b6` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O3` | 1.489× | 1.471× | -1.2% |
| CPU time of parallel builds at `-O3` | 2.638× | 2.601× | -1.4% |
| Elapsed time of parallel builds at `-O3` | 2.183× | 2.237× | +2.5% |
| Standard library, CPU s | 34.8 | 34.8 | +0.1% |
| proc_macro, CPU s | 1.2 | 1.4 | +12.6% |
| rustc_demangle, CPU s | 0.3 | 0.3 | +10.6% |
| hashbrown, CPU s | 0.1 | 0.3 | +75.8% |
| getopts, CPU s | 0.2 | 0.3 | +14.0% |
| rustc_literal_escaper, CPU s | 0.1 | 0.1 | +15.7% |
| panic_unwind, CPU s | 0.0 | 0.0 | +12.2% |
| rustc_std_workspace_std, CPU s | 0.0 | 0.0 | -12.0% |

11 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 19.2 | 1.00× | 7.4 | 1.00× |
| rustc, 16 units | 43.0 | 2.24× | 21.3 | 2.89× |
| **rustc, 16 units and the parallel frontend** | **50.0** | **2.60×** | **16.5** | **2.24×** |

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 7.86 | 10.35 | 0.76 | 3.79 | 10.25 | 0.37 | 498 | 1,134 | 0.44 | 1,271 | 183 | 6.95 |
| std | 3.20 | 4.97 | 0.64 | 1.10 | 4.94 | 0.22 | 178 | 414 | 0.43 | 688 | 345 | 2.00 |
| test | 1.89 | 3.22 | 0.59 | 0.66 | 3.21 | 0.21 | 120 | 260 | 0.46 | 515 | 322 | 1.60 |
| proc_macro | 1.36 | 2.58 | 0.53 | 0.57 | 2.57 | 0.22 | 128 | 274 | 0.47 | 370 | 197 | 1.88 |
| alloc | 1.30 | 2.19 | 0.59 | 0.54 | 2.17 | 0.25 | 133 | 355 | 0.37 | 131 | 42 | 3.13 |
| libc | 0.48 | 0.51 | 0.95 | 0.25 | 0.50 | 0.50 | 101 | 246 | 0.41 | 152 | 1 | 103.98 |
| rustc_demangle | 0.32 | 0.46 | 0.69 | 0.15 | 0.46 | 0.32 | 69 | 164 | 0.42 | 43 | 33 | 1.30 |
| hashbrown | 0.26 | 0.38 | 0.69 | 0.14 | 0.38 | 0.36 | 74 | 201 | 0.37 | 12 | 1 | 9.29 |
| getopts | 0.27 | 0.38 | 0.71 | 0.14 | 0.38 | 0.37 | 72 | 171 | 0.42 | 53 | 27 | 1.95 |
| std_detect | 0.06 | 0.09 | 0.70 | 0.06 | 0.09 | 0.66 | 59 | 152 | 0.39 | 13 | 3 | 4.41 |
| rustc_literal_escaper | 0.06 | 0.05 | 1.32 | 0.06 | 0.05 | 1.14 | 55 | 144 | 0.38 | 8 | 0 | - |
| panic_unwind | 0.03 | 0.03 | 0.92 | 0.03 | 0.03 | 0.95 | 52 | 137 | 0.38 | 2 | 1 | 2.26 |
| unwind | 0.03 | 0.02 | 1.62 | 0.03 | 0.02 | 1.69 | 51 | 128 | 0.40 | 1 | 0 | - |
| panic_abort | 0.02 | 0.02 | 0.93 | 0.02 | 0.02 | 0.97 | 48 | 125 | 0.39 | 0 | 0 | 0.87 |
| rustc_std_workspace_std | 0.02 | 0.02 | 1.21 | 0.02 | 0.02 | 1.25 | 43 | 112 | 0.38 | 0 | 0 | - |
| rustc_std_workspace_core | 0.01 | 0.01 | 0.98 | 0.01 | 0.01 | 1.02 | 37 | 113 | 0.33 | 0 | 0 | - |
| cfg_if | 0.01 | 0.01 | 1.04 | 0.02 | 0.01 | 1.11 | 37 | 108 | 0.35 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.01 | 0.01 | 0.96 | 0.01 | 0.01 | 1.00 | 37 | 109 | 0.34 | 0 | 0 | - |
| **All** | 17.21 | 25.30 | 0.68 | 7.59 | 25.10 | 0.30 | 498 | 1,134 | 0.44 | 3,258 | 1,155 | 2.82 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.06 CPU s), `urustc_allocator` (urustc, 0.02 CPU s), `urustc_proc_macro_server` (urustc, 1.20 CPU s), `client` (rustc, 0.02 CPU s), `compiler_builtins` (rustc, 2.66 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53255742887) · [Results](results.json)
