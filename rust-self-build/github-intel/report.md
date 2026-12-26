# Building urustc with rustc and with urustc

Measured compiler: urustc at `0afb8a876`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.03× |
| Compiling at `-O3` | 2.35× |
| Generated code at `-O3` | 0.92× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `18b59250a` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.039× | 2.030× | -0.5% |
| Compiling at `-O3` | 2.386× | 2.353× | -1.4% |
| Generated code at `-O3` | 0.918× | 0.921× | +0.4% |
| Standard library, CPU s | 25.6 | 25.1 | -1.8% |
| Build at `-O0`, CPU s | 83.7 | 85.5 | +2.1% |
| Build at `-O3`, CPU s | 231.1 | 245.2 | +6.1% |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 173.5 | 85.5 | 2.03× | 102.6 | 28.4 | 3.61× |
| `-O3` | 577.0 | 245.2 | 2.35× | 289.8 | 71.4 | 4.06× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 25.1 CPU s, 8.8 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 241.184 | 262.192 | 0.92× |
| 2 | 241.290 | 261.675 | 0.92× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 1.005. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.16.3 lib | 14.59 | 44.75 | 0.33 | 1,177 | 3,240 |
| urc_frontend_cpp 0.16.3 lib | 10.20 | 85.42 | 0.12 | 832 | 6,759 |
| urustc 0.16.3 bin | 6.20 | 0.85 | 7.27 | 758 | 601 |
| urc 0.16.3 bin | 5.49 | 0.95 | 5.76 | 714 | 933 |
| cppgm 0.16.3 bin | 5.21 | 0.90 | 5.76 | 714 | 933 |
| lowiropt 0.16.3 bin | 3.92 | 0.49 | 7.94 | 642 | 424 |
| lowir 0.16.3 bin | 3.65 | 0.45 | 8.12 | 631 | 405 |
| preproc 0.16.3 bin | 3.60 | 0.46 | 7.84 | 630 | 420 |
| abimangle 0.16.3 bin | 3.60 | 0.46 | 7.86 | 630 | 413 |
| ppexpr 0.16.3 bin | 3.60 | 0.45 | 8.06 | 630 | 410 |
| posttoken 0.16.3 bin | 3.59 | 0.46 | 7.83 | 630 | 412 |
| lowir2native 0.16.3 bin | 3.36 | 0.56 | 6.01 | 666 | 457 |
| all 28 shared units | 84.35 | 174.33 | 0.48 | 1,177 | 6,759 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| lowir 0.16.3 bin | 3.65 | 0.45 | 8.12 | 631 | 405 |
| ppexpr 0.16.3 bin | 3.60 | 0.45 | 8.06 | 630 | 410 |
| lowiropt 0.16.3 bin | 3.92 | 0.49 | 7.94 | 642 | 424 |
| abimangle 0.16.3 bin | 3.60 | 0.46 | 7.86 | 630 | 413 |
| preproc 0.16.3 bin | 3.60 | 0.46 | 7.84 | 630 | 420 |
| posttoken 0.16.3 bin | 3.59 | 0.46 | 7.83 | 630 | 412 |
| urustc 0.16.3 bin | 6.20 | 0.85 | 7.27 | 758 | 601 |
| cargo_urc 0.16.3 bin | 3.35 | 0.46 | 7.21 | 630 | 402 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.16.3 lib | 86.84 | 282.45 | 0.31 | 1,288 | 3,898 |
| urc_frontend_cpp 0.16.3 lib | 40.32 | 103.06 | 0.39 | 942 | 2,772 |
| urc_lowir_opt 0.16.3 lib | 20.11 | 65.16 | 0.31 | 359 | 1,210 |
| urc_codegen_native 0.16.3 lib | 19.76 | 59.14 | 0.33 | 380 | 1,198 |
| urc_driver 0.16.3 lib | 10.08 | 28.34 | 0.36 | 240 | 749 |
| urc_codegen_wasm 0.16.3 lib | 4.00 | 11.18 | 0.36 | 116 | 453 |
| urustc 0.16.3 bin | 2.50 | 0.40 | 6.19 | 380 | 295 |
| urc_lowir 0.16.3 lib | 2.27 | 6.83 | 0.33 | 108 | 406 |
| urc 0.16.3 bin | 2.25 | 0.20 | 11.48 | 366 | 266 |
| lowir2native 0.16.3 bin | 2.11 | 0.17 | 12.48 | 365 | 261 |
| cppgm 0.16.3 bin | 1.97 | 0.20 | 9.99 | 366 | 261 |
| lowiropt 0.16.3 bin | 1.93 | 0.14 | 13.83 | 366 | 266 |
| all 28 shared units | 211.35 | 568.43 | 0.37 | 1,288 | 3,898 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| posttoken 0.16.3 bin | 1.89 | 0.12 | 16.03 | 366 | 265 |
| lowir 0.16.3 bin | 1.90 | 0.13 | 14.29 | 366 | 265 |
| abimangle 0.16.3 bin | 1.90 | 0.13 | 14.13 | 366 | 267 |
| lowiropt 0.16.3 bin | 1.93 | 0.14 | 13.83 | 366 | 266 |
| preproc 0.16.3 bin | 1.89 | 0.14 | 13.26 | 366 | 261 |
| ppexpr 0.16.3 bin | 1.85 | 0.14 | 13.16 | 365 | 261 |
| lowir2native 0.16.3 bin | 2.11 | 0.17 | 12.48 | 365 | 261 |
| pptoken 0.16.3 bin | 1.67 | 0.14 | 12.00 | 366 | 265 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51878710923) · [Results](results.json)
