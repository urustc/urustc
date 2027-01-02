# Building urustc with rustc and with urustc

Measured compiler: urustc at `8b8e6589a`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 2.98× |
| Compiling at `-O3` | 2.52× |
| CPU time of parallel builds at `-O0` | 4.03× |
| Elapsed time of parallel builds at `-O0` | 4.00× |
| CPU time of parallel builds at `-O3` | 3.35× |
| Elapsed time of parallel builds at `-O3` | 3.38× |
| Generated code at `-O3` | 1.00× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `4a37bb15d` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 3.029× | 2.984× | -1.5% |
| Compiling at `-O3` | 2.408× | 2.521× | +4.7% |
| CPU time of parallel builds at `-O0` | 3.833× | 4.030× | +5.1% |
| Elapsed time of parallel builds at `-O0` | 4.147× | 3.997× | -3.6% |
| CPU time of parallel builds at `-O3` | 3.130× | 3.351× | +7.0% |
| Elapsed time of parallel builds at `-O3` | 2.905× | 3.381× | +16.4% |
| Generated code at `-O3` | 0.987× | 1.001× | +1.4% |
| Standard library, CPU s | 28.4 | 32.1 | +12.9% |
| Build at `-O0`, CPU s | 58.7 | 68.2 | +16.0% |
| Build at `-O3`, CPU s | 213.2 | 216.6 | +1.6% |

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 68.2 | 1.00× | 20.2 | 1.00× |
| rustc, 16 units | 243.5 | 3.57× | 85.5 | 4.23× |
| **rustc, 16 units and the parallel frontend** | **274.8** | **4.03×** | **80.8** | **4.00×** |

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 216.6 | 1.00× | 57.5 | 1.00× |
| rustc, 16 units | 753.5 | 3.48× | 204.8 | 3.56× |
| **rustc, 16 units and the parallel frontend** | **725.6** | **3.35×** | **194.3** | **3.38×** |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 203.5 | 68.2 | 2.98× | 117.2 | 20.2 | 5.80× |
| `-O3` | 546.0 | 216.6 | 2.52× | 279.3 | 57.5 | 4.86× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 32.1 CPU s, 9.9 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 231.379 | 233.745 | 0.99× |
| 2 | 230.083 | 227.465 | 1.01× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.997. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.19.1 lib | 15.58 | 46.98 | 0.33 | 1,333 | 3,627 |
| urc_frontend_cpp 0.19.1 lib | 10.85 | 88.05 | 0.12 | 819 | 6,736 |
| urc_codegen_native 0.19.1 lib | 4.89 | 10.91 | 0.45 | 385 | 1,126 |
| urc_lowir_opt 0.19.1 lib | 4.04 | 11.83 | 0.34 | 398 | 1,179 |
| urc_driver 0.19.1 lib | 1.96 | 5.96 | 0.33 | 236 | 688 |
| urc 0.19.1 bin | 1.20 | 1.44 | 0.84 | 757 | 1,028 |
| cppgm 0.19.1 bin | 1.17 | 1.42 | 0.82 | 752 | 1,040 |
| urustc 0.19.1 bin | 1.11 | 1.38 | 0.81 | 824 | 730 |
| urc_codegen_wasm 0.19.1 lib | 1.07 | 2.73 | 0.39 | 130 | 432 |
| lowir2native 0.19.1 bin | 1.06 | 1.06 | 0.99 | 684 | 549 |
| preproc 0.19.1 bin | 0.96 | 0.92 | 1.04 | 636 | 525 |
| lowiropt 0.19.1 bin | 0.96 | 1.00 | 0.96 | 647 | 531 |
| all 28 shared units | 52.57 | 184.83 | 0.28 | 1,333 | 6,736 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| ppexpr 0.19.1 bin | 0.95 | 0.88 | 1.07 | 632 | 513 |
| preproc 0.19.1 bin | 0.96 | 0.92 | 1.04 | 636 | 525 |
| abimangle 0.19.1 bin | 0.92 | 0.91 | 1.00 | 628 | 515 |
| cargo_urc 0.19.1 bin | 0.93 | 0.93 | 1.00 | 635 | 502 |
| lowir2native 0.19.1 bin | 1.06 | 1.06 | 0.99 | 684 | 549 |
| posttoken 0.19.1 bin | 0.93 | 0.96 | 0.98 | 630 | 510 |
| lowir 0.19.1 bin | 0.92 | 0.95 | 0.97 | 629 | 506 |
| pptoken 0.19.1 bin | 0.92 | 0.96 | 0.96 | 629 | 507 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.19.1 lib | 88.22 | 286.82 | 0.31 | 1,422 | 4,304 |
| urc_frontend_cpp 0.19.1 lib | 35.04 | 93.12 | 0.38 | 897 | 2,613 |
| urc_lowir_opt 0.19.1 lib | 25.27 | 74.38 | 0.34 | 429 | 1,329 |
| urc_codegen_native 0.19.1 lib | 22.84 | 58.53 | 0.39 | 418 | 1,238 |
| urc_driver 0.19.1 lib | 9.76 | 27.86 | 0.35 | 273 | 772 |
| urc_codegen_wasm 0.19.1 lib | 5.11 | 12.56 | 0.41 | 141 | 459 |
| urc_lowir 0.19.1 lib | 2.08 | 6.86 | 0.30 | 118 | 387 |
| urc_asm 0.19.1 lib | 1.10 | 2.43 | 0.45 | 88 | 290 |
| urc_machine 0.19.1 lib | 0.87 | 2.20 | 0.40 | 82 | 279 |
| urc_memory 0.19.1 lib | 0.72 | 2.21 | 0.33 | 111 | 407 |
| urc_backend 0.19.1 lib | 0.49 | 0.99 | 0.50 | 75 | 249 |
| urc_common 0.19.1 lib | 0.46 | 1.02 | 0.45 | 81 | 274 |
| all 28 shared units | 195.58 | 572.46 | 0.34 | 1,422 | 4,304 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc 0.19.1 bin | 0.29 | 0.19 | 1.50 | 289 | 248 |
| abimangle 0.19.1 bin | 0.22 | 0.16 | 1.38 | 256 | 249 |
| lowiropt 0.19.1 bin | 0.24 | 0.17 | 1.37 | 260 | 248 |
| preproc 0.19.1 bin | 0.23 | 0.17 | 1.36 | 257 | 248 |
| ppexpr 0.19.1 bin | 0.22 | 0.16 | 1.36 | 255 | 248 |
| lowir 0.19.1 bin | 0.22 | 0.16 | 1.35 | 255 | 248 |
| pptoken 0.19.1 bin | 0.22 | 0.16 | 1.33 | 255 | 248 |
| cppgm 0.19.1 bin | 0.29 | 0.22 | 1.31 | 289 | 247 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53243962393) · [Results](results.json)
