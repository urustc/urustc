# Building urustc with rustc and with urustc

Measured compiler: urustc at `292905280`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 3.02× |
| Compiling at `-O3` | 2.43× |
| CPU time of parallel builds at `-O0` | 4.10× |
| Elapsed time of parallel builds at `-O0` | 4.20× |
| CPU time of parallel builds at `-O3` | 3.24× |
| Elapsed time of parallel builds at `-O3` | 3.27× |
| Generated code at `-O3` | 1.00× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `8b8e6589a` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.984× | 3.015× | +1.0% |
| Compiling at `-O3` | 2.521× | 2.429× | -3.6% |
| CPU time of parallel builds at `-O0` | 4.030× | 4.103× | +1.8% |
| Elapsed time of parallel builds at `-O0` | 3.997× | 4.199× | +5.1% |
| CPU time of parallel builds at `-O3` | 3.351× | 3.245× | -3.2% |
| Elapsed time of parallel builds at `-O3` | 3.381× | 3.273× | -3.2% |
| Generated code at `-O3` | 1.001× | 0.998× | -0.3% |
| Standard library, CPU s | 32.1 | 30.7 | -4.2% |
| Build at `-O0`, CPU s | 68.2 | 65.3 | -4.2% |
| Build at `-O3`, CPU s | 216.6 | 240.3 | +10.9% |

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 65.3 | 1.00× | 19.2 | 1.00× |
| rustc, 16 units | 255.4 | 3.91× | 87.4 | 4.55× |
| **rustc, 16 units and the parallel frontend** | **267.9** | **4.10×** | **80.6** | **4.20×** |

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 240.3 | 1.00× | 63.7 | 1.00× |
| rustc, 16 units | 825.2 | 3.43× | 224.8 | 3.53× |
| **rustc, 16 units and the parallel frontend** | **779.6** | **3.24×** | **208.5** | **3.27×** |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 196.9 | 65.3 | 3.02× | 111.6 | 19.2 | 5.82× |
| `-O3` | 583.7 | 240.3 | 2.43× | 297.3 | 63.7 | 4.67× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 30.7 CPU s, 9.7 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 230.683 | 232.476 | 0.99× |
| 2 | 227.295 | 226.666 | 1.00× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 1.013. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.19.1 lib | 18.22 | 55.92 | 0.33 | 1,333 | 3,627 |
| urc_frontend_cpp 0.19.1 lib | 11.93 | 117.38 | 0.10 | 819 | 6,732 |
| urc_lowir_opt 0.19.1 lib | 4.53 | 15.00 | 0.30 | 398 | 1,170 |
| urc_codegen_native 0.19.1 lib | 4.33 | 14.89 | 0.29 | 385 | 1,125 |
| urc_driver 0.19.1 lib | 2.30 | 7.14 | 0.32 | 235 | 685 |
| cppgm 0.19.1 bin | 1.28 | 1.46 | 0.88 | 758 | 1,030 |
| urustc 0.19.1 bin | 1.23 | 1.39 | 0.89 | 833 | 731 |
| urc 0.19.1 bin | 1.22 | 1.48 | 0.82 | 756 | 1,024 |
| urc_codegen_wasm 0.19.1 lib | 1.15 | 3.56 | 0.32 | 130 | 432 |
| lowir2native 0.19.1 bin | 1.09 | 1.09 | 1.00 | 685 | 551 |
| lowiropt 0.19.1 bin | 1.07 | 1.03 | 1.03 | 647 | 532 |
| abimangle 0.19.1 bin | 1.03 | 0.97 | 1.06 | 628 | 511 |
| all 28 shared units | 57.83 | 233.93 | 0.25 | 1,333 | 6,732 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| ppexpr 0.19.1 bin | 1.03 | 0.96 | 1.07 | 632 | 512 |
| abimangle 0.19.1 bin | 1.03 | 0.97 | 1.06 | 628 | 511 |
| lowiropt 0.19.1 bin | 1.07 | 1.03 | 1.03 | 647 | 532 |
| preproc 0.19.1 bin | 1.00 | 0.96 | 1.03 | 636 | 527 |
| posttoken 0.19.1 bin | 0.98 | 0.96 | 1.02 | 630 | 510 |
| lowir2native 0.19.1 bin | 1.09 | 1.09 | 1.00 | 685 | 551 |
| pptoken 0.19.1 bin | 1.00 | 1.01 | 0.99 | 630 | 506 |
| lowir 0.19.1 bin | 0.99 | 1.01 | 0.98 | 629 | 501 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.19.1 lib | 99.77 | 303.31 | 0.33 | 1,422 | 4,303 |
| urc_frontend_cpp 0.19.1 lib | 36.67 | 111.16 | 0.33 | 897 | 2,610 |
| urc_lowir_opt 0.19.1 lib | 27.64 | 83.15 | 0.33 | 429 | 1,330 |
| urc_codegen_native 0.19.1 lib | 24.45 | 65.98 | 0.37 | 418 | 1,238 |
| urc_driver 0.19.1 lib | 12.87 | 31.37 | 0.41 | 271 | 772 |
| urc_codegen_wasm 0.19.1 lib | 5.89 | 14.13 | 0.42 | 141 | 460 |
| urc_lowir 0.19.1 lib | 2.35 | 7.87 | 0.30 | 118 | 388 |
| urc_asm 0.19.1 lib | 1.23 | 2.95 | 0.42 | 87 | 290 |
| urc_machine 0.19.1 lib | 0.99 | 2.49 | 0.40 | 82 | 278 |
| urc_memory 0.19.1 lib | 0.84 | 2.52 | 0.33 | 111 | 407 |
| urc_backend 0.19.1 lib | 0.54 | 1.03 | 0.52 | 75 | 249 |
| urc_common 0.19.1 lib | 0.52 | 1.22 | 0.43 | 80 | 274 |
| all 28 shared units | 217.77 | 630.82 | 0.35 | 1,422 | 4,303 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| abimangle 0.19.1 bin | 0.24 | 0.15 | 1.58 | 255 | 249 |
| ppexpr 0.19.1 bin | 0.24 | 0.16 | 1.52 | 255 | 248 |
| preproc 0.19.1 bin | 0.25 | 0.17 | 1.50 | 256 | 247 |
| posttoken 0.19.1 bin | 0.24 | 0.17 | 1.46 | 256 | 248 |
| lowir 0.19.1 bin | 0.24 | 0.17 | 1.44 | 255 | 248 |
| lowir2native 0.19.1 bin | 0.30 | 0.21 | 1.43 | 275 | 248 |
| lowiropt 0.19.1 bin | 0.27 | 0.19 | 1.41 | 260 | 245 |
| pptoken 0.19.1 bin | 0.24 | 0.17 | 1.40 | 255 | 248 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53255742887) · [Results](results.json)
