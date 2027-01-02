# Building Rust’s standard library

Measured compiler: urustc at `8b8e6589a`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O3` | 1.46× |
| CPU time of parallel builds at `-O3` | 2.66× |
| Elapsed time of parallel builds at `-O3` | 2.28× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `5c372eace` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 24.6 | 1.00× | 9.2 | 1.00× |
| rustc, 16 units | 55.7 | 2.27× | 26.9 | 2.93× |
| **rustc, 16 units and the parallel frontend** | **65.3** | **2.66×** | **20.9** | **2.28×** |

Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, so `-O0` is not measured.

## Crates

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (s) | rustc (s) | Ratio ↓ | urustc (MB) | rustc (MB) | Ratio ↓ | urustc (KB) | rustc (KB) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| core | 9.83 | 12.85 | 0.76 | 4.63 | 12.77 | 0.36 | 504 | 1,102 | 0.46 | 1,271 | 183 | 6.95 |
| std | 4.16 | 6.28 | 0.66 | 1.42 | 6.26 | 0.23 | 178 | 414 | 0.43 | 688 | 345 | 2.00 |
| test | 2.50 | 4.19 | 0.60 | 0.87 | 4.18 | 0.21 | 121 | 260 | 0.47 | 515 | 322 | 1.60 |
| proc_macro | 1.76 | 3.40 | 0.52 | 0.72 | 3.39 | 0.21 | 130 | 271 | 0.48 | 370 | 197 | 1.88 |
| alloc | 1.67 | 2.75 | 0.61 | 0.67 | 2.73 | 0.25 | 134 | 352 | 0.38 | 131 | 42 | 3.13 |
| libc | 0.62 | 0.63 | 0.98 | 0.32 | 0.62 | 0.50 | 101 | 246 | 0.41 | 152 | 1 | 103.98 |
| rustc_demangle | 0.40 | 0.59 | 0.68 | 0.18 | 0.59 | 0.31 | 70 | 164 | 0.43 | 43 | 33 | 1.30 |
| hashbrown | 0.32 | 0.49 | 0.66 | 0.16 | 0.49 | 0.32 | 74 | 201 | 0.37 | 12 | 1 | 9.29 |
| getopts | 0.34 | 0.49 | 0.70 | 0.16 | 0.48 | 0.33 | 72 | 171 | 0.42 | 53 | 27 | 1.95 |
| std_detect | 0.07 | 0.11 | 0.66 | 0.07 | 0.10 | 0.62 | 59 | 154 | 0.38 | 13 | 3 | 4.41 |
| rustc_literal_escaper | 0.08 | 0.06 | 1.29 | 0.06 | 0.06 | 1.10 | 55 | 144 | 0.38 | 8 | 0 | - |
| panic_unwind | 0.03 | 0.03 | 0.83 | 0.03 | 0.03 | 0.87 | 51 | 137 | 0.38 | 2 | 1 | 2.26 |
| unwind | 0.03 | 0.02 | 1.54 | 0.03 | 0.02 | 1.60 | 51 | 129 | 0.40 | 1 | 0 | - |
| panic_abort | 0.02 | 0.02 | 1.11 | 0.02 | 0.02 | 1.15 | 49 | 125 | 0.39 | 0 | 0 | 0.87 |
| rustc_std_workspace_std | 0.02 | 0.02 | 1.32 | 0.02 | 0.02 | 1.33 | 43 | 112 | 0.38 | 0 | 0 | - |
| cfg_if | 0.02 | 0.01 | 1.13 | 0.02 | 0.01 | 1.15 | 37 | 109 | 0.34 | 0 | 0 | - |
| rustc_std_workspace_alloc | 0.01 | 0.01 | 1.01 | 0.01 | 0.01 | 1.05 | 37 | 109 | 0.34 | 0 | 0 | - |
| rustc_std_workspace_core | 0.02 | 0.01 | 1.17 | 0.02 | 0.01 | 1.19 | 37 | 113 | 0.33 | 0 | 0 | - |
| **All** | 21.89 | 31.98 | 0.68 | 9.40 | 31.81 | 0.30 | 504 | 1,102 | 0.46 | 3,258 | 1,155 | 2.82 |

The last columns are the machine code and read-only data in the compiled library. urustc also compiles the functions marked `#[inline]` there, which rustc leaves to the programs that call them.

Not compared, because they are not in both libraries or urustc has its own source: `compiler_builtins` (urustc, 0.08 CPU s), `urustc_allocator` (urustc, 0.02 CPU s), `urustc_proc_macro_server` (urustc, 1.56 CPU s), `client` (rustc, 0.01 CPU s), `compiler_builtins` (rustc, 3.13 CPU s).


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53243962393) · [Results](results.json)
