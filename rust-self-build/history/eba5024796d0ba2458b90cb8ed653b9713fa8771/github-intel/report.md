# Building urustc with rustc and with urustc

Measured compiler: urustc at `eba502479`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: INTEL(R) XEON(R) PLATINUM 8573C. Jobs: 4.

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.12× |
| Compiling at `-O3` | 2.32× |
| Generated code at `-O3` | 0.91× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `2e7dce15e` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.080× | 2.120× | +1.9% |
| Compiling at `-O3` | 2.813× | 2.324× | -17.4% |
| Generated code at `-O3` | 0.923× | 0.914× | -1.0% |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 216.9 | 102.3 | 2.12× | 129.1 | 33.8 | 3.81× |
| `-O3` | 722.6 | 310.9 | 2.32× | 358.9 | 94.2 | 3.81× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 34.9 CPU s, 11.9 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 311.973 | 341.079 | 0.91× |
| 2 | 309.238 | 338.638 | 0.91× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 0.999. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.16.1 lib | 17.91 | 50.76 | 0.35 | 925 | 3,159 |
| urc_frontend_cpp 0.16.1 lib | 13.29 | 110.20 | 0.12 | 728 | 6,691 |
| urustc 0.16.1 bin | 7.51 | 0.96 | 7.84 | 736 | 584 |
| cppgm 0.16.1 bin | 6.52 | 1.12 | 5.81 | 697 | 926 |
| urc 0.16.1 bin | 6.35 | 1.12 | 5.69 | 697 | 926 |
| lowir2native 0.16.1 bin | 5.11 | 0.65 | 7.92 | 649 | 447 |
| urc_codegen_native 0.16.1 lib | 4.97 | 16.89 | 0.29 | 289 | 1,058 |
| lowiropt 0.16.1 bin | 4.50 | 0.57 | 7.93 | 625 | 418 |
| urc_lowir_opt 0.16.1 lib | 4.30 | 13.50 | 0.32 | 270 | 1,027 |
| lowir 0.16.1 bin | 4.07 | 0.52 | 7.75 | 614 | 395 |
| abimangle 0.16.1 bin | 4.02 | 0.50 | 8.02 | 614 | 403 |
| ppexpr 0.16.1 bin | 3.97 | 0.52 | 7.59 | 614 | 402 |
| all 27 shared units | 98.40 | 215.00 | 0.46 | 925 | 6,691 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| abimangle 0.16.1 bin | 4.02 | 0.50 | 8.02 | 614 | 403 |
| lowiropt 0.16.1 bin | 4.50 | 0.57 | 7.93 | 625 | 418 |
| lowir2native 0.16.1 bin | 5.11 | 0.65 | 7.92 | 649 | 447 |
| urustc 0.16.1 bin | 7.51 | 0.96 | 7.84 | 736 | 584 |
| lowir 0.16.1 bin | 4.07 | 0.52 | 7.75 | 614 | 395 |
| posttoken 0.16.1 bin | 3.95 | 0.52 | 7.66 | 614 | 403 |
| ppexpr 0.16.1 bin | 3.97 | 0.52 | 7.59 | 614 | 402 |
| preproc 0.16.1 bin | 3.29 | 0.54 | 6.10 | 614 | 413 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.16.1 lib | 110.45 | 352.17 | 0.31 | 1,096 | 3,788 |
| urc_frontend_cpp 0.16.1 lib | 54.47 | 132.91 | 0.41 | 825 | 2,767 |
| urc_lowir_opt 0.16.1 lib | 27.91 | 90.08 | 0.31 | 307 | 1,209 |
| urc_codegen_native 0.16.1 lib | 27.25 | 78.85 | 0.35 | 328 | 1,197 |
| urc_driver 0.16.1 lib | 8.75 | 28.22 | 0.31 | 192 | 676 |
| urc_codegen_wasm 0.16.1 lib | 5.48 | 15.05 | 0.36 | 108 | 453 |
| urustc 0.16.1 bin | 2.94 | 0.49 | 5.94 | 373 | 294 |
| cppgm 0.16.1 bin | 2.66 | 0.25 | 10.81 | 359 | 265 |
| urc 0.16.1 bin | 2.64 | 0.24 | 10.96 | 359 | 260 |
| urc_lowir 0.16.1 lib | 2.54 | 7.19 | 0.35 | 99 | 407 |
| posttoken 0.16.1 bin | 2.17 | 0.18 | 11.89 | 359 | 260 |
| abimangle 0.16.1 bin | 2.16 | 0.17 | 12.65 | 359 | 266 |
| all 27 shared units | 267.48 | 720.73 | 0.37 | 1,096 | 3,788 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| abimangle 0.16.1 bin | 2.16 | 0.17 | 12.65 | 359 | 266 |
| ppexpr 0.16.1 bin | 2.11 | 0.17 | 12.42 | 359 | 264 |
| preproc 0.16.1 bin | 2.15 | 0.17 | 12.40 | 359 | 264 |
| pptoken 0.16.1 bin | 2.13 | 0.17 | 12.27 | 359 | 265 |
| posttoken 0.16.1 bin | 2.17 | 0.18 | 11.89 | 359 | 260 |
| lowir 0.16.1 bin | 2.10 | 0.18 | 11.62 | 359 | 265 |
| urc 0.16.1 bin | 2.64 | 0.24 | 10.96 | 359 | 260 |
| cppgm 0.16.1 bin | 2.66 | 0.25 | 10.81 | 359 | 265 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51600828495) · [Results](results.json)
