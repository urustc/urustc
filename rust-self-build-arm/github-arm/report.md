# Building urustc on Arm64 with rustc and with urustc

Measured compiler: urustc at `8b8e6589a`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `0a580a34d4801234f4c61721e0cd6b8c031aee81b9309304026504624b769103`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 5.23× |
| Compiling at `-O3` | 3.48× |
| CPU time of parallel builds at `-O0` | 5.74× |
| Elapsed time of parallel builds at `-O0` | 5.65× |
| CPU time of parallel builds at `-O3` | 3.75× |
| Elapsed time of parallel builds at `-O3` | 3.51× |
| Generated code at `-O3` | 0.97× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `4a37bb15d` on Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 5.481× | 5.233× | -4.5% |
| Compiling at `-O3` | 3.518× | 3.482× | -1.0% |
| CPU time of parallel builds at `-O0` | 6.122× | 5.737× | -6.3% |
| Elapsed time of parallel builds at `-O0` | 6.629× | 5.647× | -14.8% |
| CPU time of parallel builds at `-O3` | 3.776× | 3.747× | -0.8% |
| Elapsed time of parallel builds at `-O3` | 3.378× | 3.507× | +3.8% |
| Generated code at `-O3` | 0.964× | 0.966× | +0.2% |
| Standard library, CPU s | 27.8 | 26.5 | -4.7% |
| Build at `-O0`, CPU s | 54.7 | 52.9 | -3.3% |
| Build at `-O3`, CPU s | 186.4 | 185.3 | -0.6% |

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 52.9 | 1.00× | 16.4 | 1.00× |
| rustc, 16 units | 282.8 | 5.35× | 99.4 | 6.08× |
| **rustc, 16 units and the parallel frontend** | **303.4** | **5.74×** | **92.3** | **5.65×** |

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 185.3 | 1.00× | 53.7 | 1.00× |
| **rustc, 16 units** | **694.1** | **3.75×** | **188.2** | **3.51×** |
| rustc, 16 units and the parallel frontend | 718.8 | 3.88× | 188.7 | 3.51× |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 276.8 | 52.9 | 5.23× | 173.0 | 16.4 | 10.58× |
| `-O3` | 645.0 | 185.3 | 3.48× | 362.8 | 53.7 | 6.76× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 26.5 CPU s, 8.4 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 185.877 | 192.518 | 0.97× |
| 2 | 188.750 | 195.134 | 0.97× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 1.001. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.19.1 lib | 15.31 | 63.03 | 0.24 | 1,590 | 3,625 |
| urc_frontend_cpp 0.19.1 lib | 9.70 | 143.68 | 0.07 | 855 | 6,494 |
| urc_lowir_opt 0.19.1 lib | 3.81 | 15.34 | 0.25 | 460 | 1,153 |
| urc_codegen_native 0.19.1 lib | 3.53 | 13.30 | 0.27 | 426 | 1,109 |
| urc_driver 0.19.1 lib | 1.52 | 6.27 | 0.24 | 250 | 684 |
| urustc 0.19.1 bin | 1.07 | 1.34 | 0.80 | 1,057 | 742 |
| urc 0.19.1 bin | 1.00 | 1.55 | 0.64 | 906 | 1,058 |
| cppgm 0.19.1 bin | 0.95 | 1.53 | 0.62 | 909 | 1,056 |
| lowir2native 0.19.1 bin | 0.86 | 1.01 | 0.85 | 785 | 558 |
| lowiropt 0.19.1 bin | 0.77 | 0.87 | 0.89 | 724 | 511 |
| urc_codegen_wasm 0.19.1 lib | 0.73 | 2.84 | 0.26 | 137 | 410 |
| lowir 0.19.1 bin | 0.73 | 0.83 | 0.87 | 680 | 493 |
| all 28 shared units | 46.23 | 263.66 | 0.18 | 1,590 | 6,494 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| pptoken 0.19.1 bin | 0.71 | 0.79 | 0.90 | 699 | 493 |
| lowiropt 0.19.1 bin | 0.77 | 0.87 | 0.89 | 724 | 511 |
| preproc 0.19.1 bin | 0.72 | 0.82 | 0.88 | 714 | 505 |
| lowir 0.19.1 bin | 0.73 | 0.83 | 0.87 | 680 | 493 |
| lowir2native 0.19.1 bin | 0.86 | 1.01 | 0.85 | 785 | 558 |
| ppexpr 0.19.1 bin | 0.72 | 0.85 | 0.85 | 706 | 500 |
| cargo_urc 0.19.1 bin | 0.71 | 0.85 | 0.84 | 710 | 497 |
| abimangle 0.19.1 bin | 0.70 | 0.84 | 0.83 | 707 | 499 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.19.1 lib | 86.58 | 367.96 | 0.24 | 1,465 | 5,057 |
| urc_frontend_cpp 0.19.1 lib | 29.48 | 105.15 | 0.28 | 914 | 2,562 |
| urc_lowir_opt 0.19.1 lib | 20.34 | 77.99 | 0.26 | 438 | 1,326 |
| urc_codegen_native 0.19.1 lib | 17.35 | 59.94 | 0.29 | 424 | 1,210 |
| urc_driver 0.19.1 lib | 8.55 | 29.11 | 0.29 | 279 | 754 |
| urc_codegen_wasm 0.19.1 lib | 3.96 | 13.06 | 0.30 | 140 | 441 |
| urc_lowir 0.19.1 lib | 2.14 | 7.49 | 0.29 | 116 | 375 |
| urc_asm 0.19.1 lib | 1.07 | 3.15 | 0.34 | 84 | 261 |
| urc_memory 0.19.1 lib | 0.75 | 2.82 | 0.27 | 110 | 393 |
| urc_machine 0.19.1 lib | 0.70 | 2.25 | 0.31 | 79 | 250 |
| urc_common 0.19.1 lib | 0.43 | 1.32 | 0.33 | 76 | 242 |
| urustc 0.19.1 bin | 0.36 | 0.42 | 0.84 | 333 | 264 |
| all 28 shared units | 174.58 | 674.80 | 0.26 | 1,465 | 5,057 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| posttoken 0.19.1 bin | 0.17 | 0.14 | 1.23 | 248 | 209 |
| abimangle 0.19.1 bin | 0.18 | 0.15 | 1.23 | 246 | 214 |
| preproc 0.19.1 bin | 0.17 | 0.14 | 1.20 | 248 | 238 |
| lowir 0.19.1 bin | 0.17 | 0.14 | 1.20 | 245 | 215 |
| pptoken 0.19.1 bin | 0.17 | 0.14 | 1.19 | 245 | 208 |
| lowiropt 0.19.1 bin | 0.19 | 0.16 | 1.18 | 251 | 214 |
| ppexpr 0.19.1 bin | 0.17 | 0.14 | 1.17 | 248 | 208 |
| lowir2native 0.19.1 bin | 0.21 | 0.19 | 1.12 | 310 | 214 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53243962393) · [Results](results.json)
