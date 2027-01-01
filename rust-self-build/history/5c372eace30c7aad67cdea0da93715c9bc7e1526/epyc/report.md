# Building urustc with rustc and with urustc

Measured compiler: urustc at `5c372eace`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 2.49× |
| Compiling at `-O3` | 2.31× |
| CPU time of parallel builds at `-O0` | 2.96× |
| Elapsed time of parallel builds at `-O0` | 3.48× |
| CPU time of parallel builds at `-O3` | 2.99× |
| Elapsed time of parallel builds at `-O3` | 3.10× |
| Generated code at `-O3` | 1.01× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `b694319b6` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.901× | 2.486× | -14.3% |
| Compiling at `-O3` | 2.283× | 2.312× | +1.3% |
| CPU time of parallel builds at `-O0` | 3.870× | 2.956× | -23.6% |
| Elapsed time of parallel builds at `-O0` | 3.647× | 3.484× | -4.5% |
| CPU time of parallel builds at `-O3` | 3.091× | 2.988× | -3.3% |
| Elapsed time of parallel builds at `-O3` | 2.991× | 3.101× | +3.7% |
| Generated code at `-O3` | 1.014× | 1.009× | -0.5% |
| Standard library, CPU s | 47.4 | 46.1 | -2.8% |
| Build at `-O0`, CPU s | 97.7 | 102.0 | +4.3% |
| Build at `-O3`, CPU s | 339.4 | 335.1 | -1.3% |

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 102.0 | 1.00× | 29.7 | 1.00× |
| **rustc, 16 units** | **301.4** | **2.96×** | **103.5** | **3.48×** |
| rustc, 16 units and the parallel frontend | 328.7 | 3.22× | 104.4 | 3.51× |

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 335.1 | 1.00× | 88.8 | 1.00× |
| **rustc, 16 units** | **1001.5** | **2.99×** | **275.3** | **3.10×** |
| rustc, 16 units and the parallel frontend | 1030.5 | 3.07× | 275.5 | 3.10× |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 253.5 | 102.0 | 2.49× | 136.5 | 29.7 | 4.59× |
| `-O3` | 775.0 | 335.1 | 2.31× | 388.3 | 88.8 | 4.37× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 46.1 CPU s, 14.4 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 336.674 | 332.811 | 1.01× |
| 2 | 339.937 | 337.900 | 1.01× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.984. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.19.0 lib | 23.75 | 67.02 | 0.35 | 1,331 | 3,622 |
| urc_frontend_cpp 0.19.0 lib | 15.93 | 112.98 | 0.14 | 819 | 6,662 |
| urc_lowir_opt 0.19.0 lib | 6.22 | 17.18 | 0.36 | 398 | 1,174 |
| urc_codegen_native 0.19.0 lib | 5.58 | 19.81 | 0.28 | 384 | 1,124 |
| urc_driver 0.19.0 lib | 3.38 | 9.53 | 0.36 | 235 | 666 |
| urc_codegen_wasm 0.19.0 lib | 1.71 | 4.15 | 0.41 | 125 | 420 |
| cppgm 0.19.0 bin | 1.57 | 1.83 | 0.86 | 755 | 1,026 |
| urc 0.19.0 bin | 1.54 | 1.81 | 0.85 | 754 | 1,029 |
| urustc 0.19.0 bin | 1.44 | 1.66 | 0.87 | 832 | 729 |
| lowir2native 0.19.0 bin | 1.42 | 1.35 | 1.05 | 681 | 558 |
| lowiropt 0.19.0 bin | 1.31 | 1.22 | 1.07 | 646 | 530 |
| lowir 0.19.0 bin | 1.30 | 1.17 | 1.10 | 620 | 501 |
| all 28 shared units | 76.14 | 254.88 | 0.30 | 1,331 | 6,662 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| posttoken 0.19.0 bin | 1.27 | 1.14 | 1.11 | 628 | 517 |
| lowir 0.19.0 bin | 1.30 | 1.17 | 1.10 | 620 | 501 |
| pptoken 0.19.0 bin | 1.28 | 1.16 | 1.10 | 627 | 511 |
| preproc 0.19.0 bin | 1.29 | 1.18 | 1.10 | 634 | 524 |
| abimangle 0.19.0 bin | 1.28 | 1.18 | 1.09 | 626 | 512 |
| ppexpr 0.19.0 bin | 1.29 | 1.20 | 1.07 | 630 | 509 |
| lowiropt 0.19.0 bin | 1.31 | 1.22 | 1.07 | 646 | 530 |
| lowir2native 0.19.0 bin | 1.42 | 1.35 | 1.05 | 681 | 558 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.19.0 lib | 124.90 | 377.98 | 0.33 | 1,425 | 4,301 |
| urc_frontend_cpp 0.19.0 lib | 50.76 | 131.37 | 0.39 | 896 | 2,609 |
| urc_lowir_opt 0.19.0 lib | 37.20 | 108.89 | 0.34 | 429 | 1,330 |
| urc_codegen_native 0.19.0 lib | 33.76 | 86.00 | 0.39 | 417 | 1,235 |
| urc_driver 0.19.0 lib | 15.93 | 43.19 | 0.37 | 270 | 769 |
| urc_codegen_wasm 0.19.0 lib | 7.40 | 18.04 | 0.41 | 135 | 448 |
| urc_lowir 0.19.0 lib | 3.33 | 10.30 | 0.32 | 118 | 387 |
| urc_asm 0.19.0 lib | 1.56 | 3.40 | 0.46 | 85 | 289 |
| urc_machine 0.19.0 lib | 1.47 | 3.35 | 0.44 | 82 | 278 |
| urc_memory 0.19.0 lib | 1.06 | 3.08 | 0.35 | 111 | 407 |
| urc_backend 0.19.0 lib | 0.70 | 1.46 | 0.48 | 75 | 251 |
| urc_common 0.19.0 lib | 0.66 | 1.45 | 0.45 | 80 | 274 |
| all 28 shared units | 283.87 | 793.01 | 0.36 | 1,425 | 4,301 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| pptoken 0.19.0 bin | 0.31 | 0.19 | 1.62 | 255 | 248 |
| posttoken 0.19.0 bin | 0.32 | 0.20 | 1.58 | 256 | 247 |
| lowir 0.19.0 bin | 0.31 | 0.20 | 1.54 | 255 | 248 |
| ppexpr 0.19.0 bin | 0.31 | 0.20 | 1.54 | 254 | 248 |
| lowiropt 0.19.0 bin | 0.33 | 0.23 | 1.48 | 260 | 248 |
| abimangle 0.19.0 bin | 0.31 | 0.21 | 1.46 | 255 | 249 |
| lowir2native 0.19.0 bin | 0.36 | 0.25 | 1.46 | 274 | 249 |
| urc 0.19.0 bin | 0.39 | 0.27 | 1.42 | 289 | 248 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53194760150) · [Results](results.json)
