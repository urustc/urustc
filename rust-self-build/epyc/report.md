# Building urustc with rustc and with urustc

Measured compiler: urustc at `034885230`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 2.78× |
| Compiling at `-O3` | 2.34× |
| CPU time of parallel builds at `-O0` | 3.78× |
| Elapsed time of parallel builds at `-O0` | 3.72× |
| CPU time of parallel builds at `-O3` | 2.98× |
| Elapsed time of parallel builds at `-O3` | 3.08× |
| Generated code at `-O3` | 1.00× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `766be12ee` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 3.026× | 2.778× | -8.2% |
| Compiling at `-O3` | 2.334× | 2.345× | +0.5% |
| Generated code at `-O3` | 0.995× | 1.001× | +0.5% |
| Standard library, CPU s | 36.1 | 35.1 | -2.9% |
| Build at `-O0`, CPU s | 73.3 | 79.2 | +8.2% |
| Build at `-O3`, CPU s | 254.6 | 262.7 | +3.2% |

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 79.2 | 1.00× | 23.1 | 1.00× |
| rustc, 16 units | 263.0 | 3.32× | 93.0 | 4.02× |
| **rustc, 16 units and the parallel frontend** | **299.4** | **3.78×** | **86.0** | **3.72×** |

At `-O3`:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 262.7 | 1.00× | 69.7 | 1.00× |
| **rustc, 16 units** | **782.5** | **2.98×** | **214.9** | **3.08×** |
| rustc, 16 units and the parallel frontend | 815.9 | 3.11× | 217.0 | 3.11× |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 220.1 | 79.2 | 2.78× | 123.6 | 23.1 | 5.34× |
| `-O3` | 615.8 | 262.7 | 2.34× | 311.6 | 69.7 | 4.47× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 35.1 CPU s, 11.3 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 266.084 | 264.800 | 1.00× |
| 2 | 262.844 | 263.832 | 1.00× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 1.002. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.19.2 lib | 19.84 | 58.57 | 0.34 | 1,334 | 3,629 |
| urc_frontend_cpp 0.19.2 lib | 11.01 | 104.89 | 0.10 | 819 | 6,728 |
| urc_codegen_native 0.19.2 lib | 5.85 | 16.45 | 0.36 | 386 | 1,129 |
| urc_lowir_opt 0.19.2 lib | 4.97 | 13.99 | 0.36 | 401 | 1,178 |
| urc_driver 0.19.2 lib | 1.90 | 7.22 | 0.26 | 235 | 680 |
| urc 0.19.2 bin | 1.35 | 1.57 | 0.86 | 759 | 1,034 |
| cppgm 0.19.2 bin | 1.33 | 1.55 | 0.86 | 751 | 1,029 |
| lowir2native 0.19.2 bin | 1.29 | 1.20 | 1.08 | 686 | 551 |
| urustc 0.19.2 bin | 1.27 | 1.49 | 0.85 | 829 | 731 |
| urc_codegen_wasm 0.19.2 lib | 1.23 | 3.46 | 0.36 | 130 | 432 |
| preproc 0.19.2 bin | 1.20 | 1.10 | 1.09 | 637 | 523 |
| posttoken 0.19.2 bin | 1.17 | 1.09 | 1.07 | 631 | 511 |
| all 28 shared units | 61.73 | 225.40 | 0.27 | 1,334 | 6,728 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| pptoken 0.19.2 bin | 1.12 | 1.02 | 1.10 | 630 | 515 |
| preproc 0.19.2 bin | 1.20 | 1.10 | 1.09 | 637 | 523 |
| lowir2native 0.19.2 bin | 1.29 | 1.20 | 1.08 | 686 | 551 |
| posttoken 0.19.2 bin | 1.17 | 1.09 | 1.07 | 631 | 511 |
| lowiropt 0.19.2 bin | 1.14 | 1.08 | 1.06 | 647 | 528 |
| ppexpr 0.19.2 bin | 1.14 | 1.09 | 1.05 | 632 | 510 |
| cargo_urc 0.19.2 bin | 1.09 | 1.05 | 1.04 | 636 | 511 |
| lowir 0.19.2 bin | 1.09 | 1.05 | 1.04 | 630 | 502 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.19.2 lib | 99.88 | 309.05 | 0.32 | 1,430 | 4,305 |
| urc_frontend_cpp 0.19.2 lib | 38.79 | 107.15 | 0.36 | 897 | 2,606 |
| urc_lowir_opt 0.19.2 lib | 28.65 | 81.30 | 0.35 | 432 | 1,337 |
| urc_codegen_native 0.19.2 lib | 25.48 | 65.40 | 0.39 | 419 | 1,240 |
| urc_driver 0.19.2 lib | 10.13 | 31.43 | 0.32 | 271 | 772 |
| urc_codegen_wasm 0.19.2 lib | 5.84 | 14.17 | 0.41 | 140 | 460 |
| urc_lowir 0.19.2 lib | 2.63 | 7.09 | 0.37 | 118 | 387 |
| urc_asm 0.19.2 lib | 1.24 | 2.71 | 0.46 | 87 | 290 |
| urc_machine 0.19.2 lib | 0.93 | 2.43 | 0.38 | 82 | 278 |
| urc_memory 0.19.2 lib | 0.79 | 2.32 | 0.34 | 111 | 404 |
| urc_backend 0.19.2 lib | 0.53 | 1.05 | 0.51 | 75 | 251 |
| urc_common 0.19.2 lib | 0.48 | 1.12 | 0.43 | 80 | 274 |
| all 28 shared units | 219.43 | 629.08 | 0.35 | 1,430 | 4,305 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| cppgm 0.19.2 bin | 0.32 | 0.22 | 1.46 | 290 | 248 |
| pptoken 0.19.2 bin | 0.25 | 0.18 | 1.44 | 253 | 248 |
| posttoken 0.19.2 bin | 0.25 | 0.18 | 1.42 | 254 | 248 |
| lowir 0.19.2 bin | 0.25 | 0.18 | 1.41 | 253 | 248 |
| abimangle 0.19.2 bin | 0.26 | 0.18 | 1.40 | 254 | 250 |
| ppexpr 0.19.2 bin | 0.25 | 0.18 | 1.38 | 253 | 249 |
| preproc 0.19.2 bin | 0.25 | 0.18 | 1.37 | 254 | 244 |
| lowiropt 0.19.2 bin | 0.27 | 0.20 | 1.32 | 261 | 249 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53267618561) · [Results](results.json)
