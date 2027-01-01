# Building urustc on Arm64 with rustc and with urustc

Measured compiler: urustc at `5c372eace`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Arm Neoverse V3 (implementer 0x41, part 0xd84, r0p1). Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `0a580a34d4801234f4c61721e0cd6b8c031aee81b9309304026504624b769103`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 4.92× |
| Compiling at `-O3` | 3.23× |
| CPU time of parallel builds at `-O0` | 5.55× |
| Elapsed time of parallel builds at `-O0` | 5.52× |
| CPU time of parallel builds at `-O3` | 3.37× |
| Elapsed time of parallel builds at `-O3` | 3.16× |
| Generated code at `-O3` | 0.96× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `f24d6f61b` on Arm Neoverse V3 (implementer 0x41, part 0xd84, r0p1). Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 5.017× | 4.916× | -2.0% |
| Compiling at `-O3` | 3.239× | 3.226× | -0.4% |
| CPU time of parallel builds at `-O0` | 5.596× | 5.553× | -0.8% |
| Elapsed time of parallel builds at `-O0` | 4.997× | 5.518× | +10.4% |
| CPU time of parallel builds at `-O3` | 3.457× | 3.367× | -2.6% |
| Elapsed time of parallel builds at `-O3` | 3.227× | 3.156× | -2.2% |
| Generated code at `-O3` | 0.957× | 0.964× | +0.8% |
| Standard library, CPU s | 18.2 | 18.5 | +1.6% |
| Build at `-O0`, CPU s | 37.3 | 37.6 | +0.8% |
| Build at `-O3`, CPU s | 132.4 | 141.0 | +6.5% |

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 37.6 | 1.00× | 12.3 | 1.00× |
| rustc, 16 units | 197.2 | 5.24× | 70.5 | 5.74× |
| **rustc, 16 units and the parallel frontend** | **208.8** | **5.55×** | **67.8** | **5.52×** |

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 141.0 | 1.00× | 41.2 | 1.00× |
| **rustc, 16 units** | **474.9** | **3.37×** | **129.9** | **3.16×** |
| rustc, 16 units and the parallel frontend | 492.5 | 3.49× | 149.0 | 3.62× |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 184.8 | 37.6 | 4.92× | 120.8 | 12.3 | 9.83× |
| `-O3` | 454.9 | 141.0 | 3.23× | 258.2 | 41.2 | 6.27× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 18.5 CPU s, 5.8 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 138.198 | 143.305 | 0.96× |
| 2 | 137.389 | 142.585 | 0.96× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.998. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.19.0 lib | 11.27 | 41.20 | 0.27 | 1,587 | 3,627 |
| urc_frontend_cpp 0.19.0 lib | 7.11 | 112.51 | 0.06 | 859 | 6,492 |
| urc_lowir_opt 0.19.0 lib | 2.85 | 10.08 | 0.28 | 452 | 1,169 |
| urc_codegen_native 0.19.0 lib | 2.68 | 8.95 | 0.30 | 428 | 1,107 |
| urc_driver 0.19.0 lib | 1.18 | 4.17 | 0.28 | 247 | 682 |
| urc 0.19.0 bin | 0.88 | 1.26 | 0.70 | 905 | 1,055 |
| cppgm 0.19.0 bin | 0.87 | 1.29 | 0.68 | 914 | 1,051 |
| urustc 0.19.0 bin | 0.87 | 1.08 | 0.81 | 1,047 | 734 |
| lowir2native 0.19.0 bin | 0.73 | 0.82 | 0.89 | 785 | 552 |
| lowiropt 0.19.0 bin | 0.68 | 0.74 | 0.92 | 723 | 507 |
| ppexpr 0.19.0 bin | 0.64 | 0.66 | 0.97 | 699 | 501 |
| preproc 0.19.0 bin | 0.64 | 0.72 | 0.88 | 720 | 507 |
| all 28 shared units | 35.48 | 193.17 | 0.18 | 1,587 | 6,492 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| ppexpr 0.19.0 bin | 0.64 | 0.66 | 0.97 | 699 | 501 |
| posttoken 0.19.0 bin | 0.63 | 0.66 | 0.96 | 702 | 497 |
| lowir 0.19.0 bin | 0.63 | 0.66 | 0.95 | 680 | 496 |
| cargo_urc 0.19.0 bin | 0.62 | 0.67 | 0.93 | 711 | 501 |
| lowiropt 0.19.0 bin | 0.68 | 0.74 | 0.92 | 723 | 507 |
| pptoken 0.19.0 bin | 0.60 | 0.65 | 0.92 | 704 | 494 |
| lowir2native 0.19.0 bin | 0.73 | 0.82 | 0.89 | 785 | 552 |
| abimangle 0.19.0 bin | 0.60 | 0.67 | 0.89 | 707 | 498 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.19.0 lib | 65.70 | 251.21 | 0.26 | 1,468 | 5,046 |
| urc_frontend_cpp 0.19.0 lib | 22.16 | 67.44 | 0.33 | 909 | 2,562 |
| urc_lowir_opt 0.19.0 lib | 15.52 | 50.49 | 0.31 | 439 | 1,332 |
| urc_codegen_native 0.19.0 lib | 13.30 | 39.10 | 0.34 | 424 | 1,210 |
| urc_driver 0.19.0 lib | 6.52 | 18.55 | 0.35 | 276 | 752 |
| urc_codegen_wasm 0.19.0 lib | 2.86 | 7.74 | 0.37 | 135 | 473 |
| urc_lowir 0.19.0 lib | 1.63 | 4.98 | 0.33 | 116 | 396 |
| urc_asm 0.19.0 lib | 0.80 | 2.05 | 0.39 | 83 | 260 |
| urc_memory 0.19.0 lib | 0.54 | 1.69 | 0.32 | 115 | 397 |
| urc_machine 0.19.0 lib | 0.52 | 1.45 | 0.36 | 78 | 246 |
| urc_common 0.19.0 lib | 0.33 | 0.89 | 0.37 | 76 | 246 |
| urustc 0.19.0 bin | 0.28 | 0.30 | 0.93 | 322 | 245 |
| all 28 shared units | 132.43 | 448.68 | 0.30 | 1,468 | 5,046 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| abimangle 0.19.0 bin | 0.14 | 0.10 | 1.35 | 248 | 217 |
| lowir 0.19.0 bin | 0.14 | 0.10 | 1.34 | 245 | 212 |
| pptoken 0.19.0 bin | 0.14 | 0.10 | 1.32 | 248 | 216 |
| ppexpr 0.19.0 bin | 0.14 | 0.11 | 1.32 | 248 | 212 |
| posttoken 0.19.0 bin | 0.14 | 0.10 | 1.30 | 246 | 209 |
| lowiropt 0.19.0 bin | 0.15 | 0.12 | 1.27 | 251 | 216 |
| lowir2native 0.19.0 bin | 0.17 | 0.14 | 1.24 | 263 | 214 |
| preproc 0.19.0 bin | 0.13 | 0.11 | 1.20 | 294 | 205 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53194760150) · [Results](results.json)
