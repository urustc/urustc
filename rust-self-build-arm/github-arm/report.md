# Building urustc on Arm64 with rustc and with urustc

Measured compiler: urustc at `034885230`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Arm Neoverse V3 (implementer 0x41, part 0xd84, r0p1). Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `0a580a34d4801234f4c61721e0cd6b8c031aee81b9309304026504624b769103`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 4.64× |
| Compiling at `-O3` | 3.16× |
| CPU time of parallel builds at `-O0` | 4.65× |
| Elapsed time of parallel builds at `-O0` | 5.35× |
| CPU time of parallel builds at `-O3` | 3.47× |
| Elapsed time of parallel builds at `-O3` | 3.12× |
| Generated code at `-O3` | 0.96× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `5c372eace` on Arm Neoverse V3 (implementer 0x41, part 0xd84, r0p1). Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 4.916× | 4.637× | -5.7% |
| Compiling at `-O3` | 3.226× | 3.159× | -2.1% |
| CPU time of parallel builds at `-O0` | 5.553× | 4.647× | -16.3% |
| Elapsed time of parallel builds at `-O0` | 5.518× | 5.347× | -3.1% |
| CPU time of parallel builds at `-O3` | 3.367× | 3.470× | +3.0% |
| Elapsed time of parallel builds at `-O3` | 3.156× | 3.119× | -1.2% |
| Generated code at `-O3` | 0.964× | 0.960× | -0.4% |
| Standard library, CPU s | 18.5 | 18.0 | -2.8% |
| Build at `-O0`, CPU s | 37.6 | 37.5 | -0.2% |
| Build at `-O3`, CPU s | 141.0 | 136.5 | -3.2% |

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 37.5 | 1.00× | 11.9 | 1.00× |
| **rustc, 16 units** | **174.4** | **4.65×** | **63.7** | **5.35×** |
| rustc, 16 units and the parallel frontend | 188.3 | 5.02× | 75.1 | 6.30× |

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 136.5 | 1.00× | 39.8 | 1.00× |
| rustc, 16 units | 456.5 | 3.34× | 124.8 | 3.13× |
| **rustc, 16 units and the parallel frontend** | **473.7** | **3.47×** | **124.2** | **3.12×** |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 174.1 | 37.5 | 4.64× | 112.0 | 11.9 | 9.39× |
| `-O3` | 431.2 | 136.5 | 3.16× | 244.0 | 39.8 | 6.13× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 18.0 CPU s, 5.7 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 134.904 | 140.324 | 0.96× |
| 2 | 134.660 | 140.493 | 0.96× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.999. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.19.2 lib | 10.29 | 37.24 | 0.28 | 1,590 | 3,636 |
| urc_frontend_cpp 0.19.2 lib | 6.44 | 95.46 | 0.07 | 859 | 6,491 |
| urc_lowir_opt 0.19.2 lib | 2.61 | 9.37 | 0.28 | 453 | 1,211 |
| urc_codegen_native 0.19.2 lib | 2.41 | 8.37 | 0.29 | 426 | 1,109 |
| urc_driver 0.19.2 lib | 1.06 | 3.73 | 0.28 | 248 | 683 |
| urustc 0.19.2 bin | 0.81 | 1.00 | 0.82 | 1,054 | 734 |
| cppgm 0.19.2 bin | 0.80 | 1.20 | 0.67 | 914 | 1,059 |
| urc 0.19.2 bin | 0.80 | 1.21 | 0.66 | 923 | 1,048 |
| lowir2native 0.19.2 bin | 0.69 | 0.71 | 0.97 | 780 | 559 |
| lowiropt 0.19.2 bin | 0.62 | 0.65 | 0.95 | 734 | 510 |
| abimangle 0.19.2 bin | 0.58 | 0.67 | 0.87 | 706 | 500 |
| preproc 0.19.2 bin | 0.57 | 0.63 | 0.92 | 715 | 500 |
| all 28 shared units | 32.39 | 169.26 | 0.19 | 1,590 | 6,491 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| lowir2native 0.19.2 bin | 0.69 | 0.71 | 0.97 | 780 | 559 |
| lowir 0.19.2 bin | 0.56 | 0.58 | 0.96 | 688 | 489 |
| lowiropt 0.19.2 bin | 0.62 | 0.65 | 0.95 | 734 | 510 |
| cargo_urc 0.19.2 bin | 0.57 | 0.61 | 0.94 | 711 | 493 |
| posttoken 0.19.2 bin | 0.56 | 0.61 | 0.92 | 701 | 549 |
| preproc 0.19.2 bin | 0.57 | 0.63 | 0.92 | 715 | 500 |
| pptoken 0.19.2 bin | 0.56 | 0.63 | 0.89 | 699 | 495 |
| ppexpr 0.19.2 bin | 0.57 | 0.65 | 0.87 | 706 | 496 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.19.2 lib | 64.36 | 238.69 | 0.27 | 1,468 | 5,062 |
| urc_frontend_cpp 0.19.2 lib | 21.54 | 66.33 | 0.32 | 904 | 2,560 |
| urc_lowir_opt 0.19.2 lib | 15.21 | 49.95 | 0.30 | 436 | 1,341 |
| urc_codegen_native 0.19.2 lib | 13.06 | 38.27 | 0.34 | 424 | 1,213 |
| urc_driver 0.19.2 lib | 6.43 | 18.27 | 0.35 | 274 | 747 |
| urc_codegen_wasm 0.19.2 lib | 2.93 | 8.06 | 0.36 | 141 | 477 |
| urc_lowir 0.19.2 lib | 1.58 | 4.78 | 0.33 | 117 | 386 |
| urc_asm 0.19.2 lib | 0.81 | 2.02 | 0.40 | 84 | 256 |
| urc_machine 0.19.2 lib | 0.51 | 1.43 | 0.36 | 78 | 248 |
| urc_memory 0.19.2 lib | 0.50 | 1.62 | 0.31 | 113 | 396 |
| urc_common 0.19.2 lib | 0.32 | 0.84 | 0.38 | 76 | 246 |
| urustc 0.19.2 bin | 0.27 | 0.27 | 1.00 | 326 | 245 |
| all 28 shared units | 129.68 | 433.17 | 0.30 | 1,468 | 5,062 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| posttoken 0.19.2 bin | 0.13 | 0.09 | 1.46 | 247 | 222 |
| ppexpr 0.19.2 bin | 0.13 | 0.09 | 1.45 | 247 | 211 |
| pptoken 0.19.2 bin | 0.13 | 0.09 | 1.42 | 249 | 208 |
| lowir 0.19.2 bin | 0.13 | 0.09 | 1.40 | 246 | 216 |
| abimangle 0.19.2 bin | 0.13 | 0.09 | 1.37 | 247 | 215 |
| preproc 0.19.2 bin | 0.13 | 0.10 | 1.34 | 248 | 212 |
| lowiropt 0.19.2 bin | 0.14 | 0.11 | 1.27 | 251 | 210 |
| lowir2native 0.19.2 bin | 0.16 | 0.13 | 1.25 | 263 | 213 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53267618561) · [Results](results.json)
