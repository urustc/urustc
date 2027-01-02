# Building urustc on Arm64 with rustc and with urustc

Measured compiler: urustc at `292905280`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `0a580a34d4801234f4c61721e0cd6b8c031aee81b9309304026504624b769103`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 5.11× |
| Compiling at `-O3` | 3.52× |
| CPU time of parallel builds at `-O0` | 6.10× |
| Elapsed time of parallel builds at `-O0` | 6.39× |
| CPU time of parallel builds at `-O3` | 3.90× |
| Elapsed time of parallel builds at `-O3` | 3.53× |
| Generated code at `-O3` | 0.95× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `8b8e6589a` on Arm Neoverse N2 (implementer 0x41, part 0xd49, r0p0). Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 5.233× | 5.114× | -2.3% |
| Compiling at `-O3` | 3.482× | 3.520× | +1.1% |
| CPU time of parallel builds at `-O0` | 5.737× | 6.099× | +6.3% |
| Elapsed time of parallel builds at `-O0` | 5.647× | 6.394× | +13.2% |
| CPU time of parallel builds at `-O3` | 3.747× | 3.896× | +4.0% |
| Elapsed time of parallel builds at `-O3` | 3.507× | 3.529× | +0.6% |
| Generated code at `-O3` | 0.966× | 0.953× | -1.4% |
| Standard library, CPU s | 26.5 | 25.5 | -3.8% |
| Build at `-O0`, CPU s | 52.9 | 52.5 | -0.8% |
| Build at `-O3`, CPU s | 185.3 | 188.9 | +2.0% |

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 52.5 | 1.00× | 16.2 | 1.00× |
| rustc, 16 units | 284.9 | 5.43× | 104.6 | 6.45× |
| **rustc, 16 units and the parallel frontend** | **320.1** | **6.10×** | **103.7** | **6.39×** |

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 188.9 | 1.00× | 54.9 | 1.00× |
| rustc, 16 units | 715.3 | 3.79× | 196.8 | 3.58× |
| **rustc, 16 units and the parallel frontend** | **736.2** | **3.90×** | **193.7** | **3.53×** |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 268.4 | 52.5 | 5.11× | 165.8 | 16.2 | 10.22× |
| `-O3` | 665.1 | 188.9 | 3.52× | 375.1 | 54.9 | 6.83× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 25.5 CPU s, 7.9 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 188.305 | 197.195 | 0.95× |
| 2 | 186.538 | 196.047 | 0.95× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 1.013. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.19.1 lib | 16.13 | 69.02 | 0.23 | 1,589 | 3,626 |
| urc_frontend_cpp 0.19.1 lib | 10.18 | 162.21 | 0.06 | 859 | 6,493 |
| urc_lowir_opt 0.19.1 lib | 4.09 | 16.53 | 0.25 | 453 | 1,152 |
| urc_codegen_native 0.19.1 lib | 3.70 | 14.55 | 0.25 | 424 | 1,130 |
| urc_driver 0.19.1 lib | 1.62 | 6.59 | 0.25 | 246 | 673 |
| urustc 0.19.1 bin | 1.03 | 1.46 | 0.70 | 1,064 | 733 |
| cppgm 0.19.1 bin | 1.02 | 1.66 | 0.62 | 908 | 1,060 |
| urc 0.19.1 bin | 1.02 | 1.66 | 0.61 | 906 | 1,096 |
| lowir2native 0.19.1 bin | 0.88 | 0.96 | 0.92 | 786 | 552 |
| lowiropt 0.19.1 bin | 0.80 | 0.94 | 0.85 | 728 | 510 |
| urc_codegen_wasm 0.19.1 lib | 0.77 | 3.08 | 0.25 | 138 | 409 |
| preproc 0.19.1 bin | 0.74 | 0.82 | 0.90 | 714 | 506 |
| all 28 shared units | 48.35 | 292.33 | 0.17 | 1,589 | 6,493 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| lowir2native 0.19.1 bin | 0.88 | 0.96 | 0.92 | 786 | 552 |
| preproc 0.19.1 bin | 0.74 | 0.82 | 0.90 | 714 | 506 |
| posttoken 0.19.1 bin | 0.71 | 0.83 | 0.86 | 701 | 504 |
| lowiropt 0.19.1 bin | 0.80 | 0.94 | 0.85 | 728 | 510 |
| abimangle 0.19.1 bin | 0.73 | 0.87 | 0.84 | 706 | 505 |
| lowir 0.19.1 bin | 0.73 | 0.86 | 0.84 | 682 | 497 |
| pptoken 0.19.1 bin | 0.71 | 0.87 | 0.82 | 745 | 497 |
| ppexpr 0.19.1 bin | 0.71 | 0.88 | 0.81 | 705 | 506 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.19.1 lib | 87.55 | 369.95 | 0.24 | 1,464 | 5,029 |
| urc_frontend_cpp 0.19.1 lib | 30.05 | 102.93 | 0.29 | 910 | 2,560 |
| urc_lowir_opt 0.19.1 lib | 20.42 | 76.02 | 0.27 | 439 | 1,325 |
| urc_codegen_native 0.19.1 lib | 17.57 | 58.30 | 0.30 | 421 | 1,211 |
| urc_driver 0.19.1 lib | 8.72 | 28.70 | 0.30 | 278 | 755 |
| urc_codegen_wasm 0.19.1 lib | 3.98 | 12.52 | 0.32 | 141 | 440 |
| urc_lowir 0.19.1 lib | 2.17 | 7.61 | 0.29 | 116 | 374 |
| urc_asm 0.19.1 lib | 1.07 | 3.22 | 0.33 | 84 | 261 |
| urc_memory 0.19.1 lib | 0.75 | 2.91 | 0.26 | 111 | 396 |
| urc_machine 0.19.1 lib | 0.70 | 2.22 | 0.31 | 79 | 249 |
| urc_common 0.19.1 lib | 0.44 | 1.37 | 0.32 | 76 | 245 |
| urc_backend 0.19.1 lib | 0.35 | 1.01 | 0.35 | 74 | 222 |
| all 28 shared units | 176.69 | 670.27 | 0.26 | 1,464 | 5,029 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| posttoken 0.19.1 bin | 0.17 | 0.14 | 1.28 | 247 | 214 |
| abimangle 0.19.1 bin | 0.17 | 0.14 | 1.25 | 248 | 240 |
| lowir 0.19.1 bin | 0.18 | 0.14 | 1.25 | 248 | 214 |
| pptoken 0.19.1 bin | 0.17 | 0.14 | 1.23 | 247 | 214 |
| preproc 0.19.1 bin | 0.17 | 0.14 | 1.23 | 247 | 211 |
| lowir2native 0.19.1 bin | 0.21 | 0.18 | 1.15 | 264 | 214 |
| ppexpr 0.19.1 bin | 0.17 | 0.15 | 1.13 | 247 | 213 |
| lowiropt 0.19.1 bin | 0.19 | 0.16 | 1.13 | 252 | 213 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53255742887) · [Results](results.json)
