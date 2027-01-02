# Building Rust’s standard library

Measured compiler: urustc at `034885230`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: INTEL(R) XEON(R) PLATINUM 8573C. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O3` | 1.48× |
| CPU time of parallel builds at `-O3` | 2.63× |
| Elapsed time of parallel builds at `-O3` | 2.31× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `4a37bb15d` on INTEL(R) XEON(R) PLATINUM 8573C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O3` | 1.503× | 1.476× | -1.8% |
| CPU time of parallel builds at `-O3` | 2.694× | 2.631× | -2.3% |
| Elapsed time of parallel builds at `-O3` | 2.338× | 2.313× | -1.1% |
| Standard library, CPU s | 43.3 | 43.9 | +1.4% |

18 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 25.0 | 1.00× | 9.2 | 1.00× |
| rustc, 16 units | 56.3 | 2.25× | 27.0 | 2.94× |
| **rustc, 16 units and the parallel frontend** | **65.8** | **2.63×** | **21.3** | **2.31×** |

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 9.50 | 12.68 | 0.75 | 4.35 | 12.59 | 0.35 | 501 | 1,104 | 0.45 | 1,230 | 183 | 6.72 |
| std | 4.34 | 6.52 | 0.67 | 1.46 | 6.50 | 0.22 | 179 | 415 | 0.43 | 690 | 345 | 2.00 |
| test | 2.67 | 4.42 | 0.60 | 0.91 | 4.41 | 0.21 | 122 | 260 | 0.47 | 518 | 322 | 1.61 |
| proc_macro | 1.86 | 3.59 | 0.52 | 0.76 | 3.58 | 0.21 | 127 | 270 | 0.47 | 367 | 197 | 1.87 |
| alloc | 1.69 | 2.78 | 0.61 | 0.68 | 2.76 | 0.25 | 129 | 350 | 0.37 | 131 | 42 | 3.13 |
| rustc_demangle | 0.43 | 0.63 | 0.68 | 0.20 | 0.63 | 0.31 | 66 | 164 | 0.40 | 43 | 33 | 1.30 |
| libc | 0.60 | 0.61 | 0.98 | 0.31 | 0.61 | 0.51 | 101 | 246 | 0.41 | 152 | 1 | 103.94 |
| getopts | 0.36 | 0.52 | 0.69 | 0.16 | 0.52 | 0.32 | 72 | 171 | 0.42 | 53 | 27 | 1.95 |
| hashbrown | 0.32 | 0.49 | 0.65 | 0.19 | 0.49 | 0.39 | 78 | 201 | 0.39 | 12 | 1 | 9.29 |
| std_detect | 0.07 | 0.11 | 0.63 | 0.07 | 0.11 | 0.60 | 60 | 152 | 0.39 | 13 | 3 | 4.41 |
| rustc_literal_escaper | 0.08 | 0.06 | 1.27 | 0.07 | 0.06 | 1.10 | 55 | 144 | 0.38 | 8 | 0 | - |
| panic_unwind | 0.03 | 0.04 | 0.80 | 0.04 | 0.04 | 1.11 | 52 | 137 | 0.38 | 2 | 1 | 2.26 |
| unwind | 0.03 | 0.02 | 1.42 | 0.03 | 0.02 | 1.50 | 51 | 129 | 0.40 | 1 | 0 | - |
| panic_abort | 0.02 | 0.02 | 0.95 | 0.02 | 0.02 | 1.00 | 49 | 125 | 0.39 | 0 | 0 | 0.87 |
| rustc_std_workspace_std | 0.02 | 0.02 | 1.31 | 0.03 | 0.02 | 1.67 | 42 | 112 | 0.38 | 0 | 0 | - |
| rustc_std_workspace_core | 0.01 | 0.02 | 0.94 | 0.02 | 0.02 | 1.01 | 37 | 113 | 0.33 | 0 | 0 | - |
| cfg_if | 0.02 | 0.01 | 1.07 | 0.02 | 0.01 | 1.13 | 37 | 109 | 0.34 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.01 | 0.01 | 0.97 | 0.01 | 0.01 | 1.04 | 37 | 109 | 0.34 | 0 | 0 | - |
| **All** | 22.06 | 32.56 | 0.68 | 9.31 | 32.38 | 0.29 | 501 | 1,104 | 0.45 | 3,220 | 1,155 | 2.79 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.08 CPU s), `urustc_allocator` (urustc, 0.02 CPU s), `urustc_proc_macro_server` (urustc, 1.69 CPU s), `client` (rustc, 0.02 CPU s), `compiler_builtins` (rustc, 3.03 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53267618561) · [Results](results.json)
