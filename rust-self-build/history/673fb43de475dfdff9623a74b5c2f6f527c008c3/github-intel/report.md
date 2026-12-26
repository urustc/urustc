# Building urustc with rustc and with urustc

Measured compiler: urustc at `673fb43de`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: INTEL(R) XEON(R) PLATINUM 8573C. Jobs: 4.

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.10× |
| Compiling at `-O3` | 2.33× |
| Generated code at `-O3` | 0.91× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `eba502479` on INTEL(R) XEON(R) PLATINUM 8573C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.120× | 2.097× | -1.1% |
| Compiling at `-O3` | 2.324× | 2.327× | +0.1% |
| Generated code at `-O3` | 0.914× | 0.912× | -0.3% |
| Standard library, CPU s | 34.9 | 30.9 | -11.5% |
| Build at `-O0`, CPU s | 102.3 | 93.7 | -8.4% |
| Build at `-O3`, CPU s | 310.9 | 289.9 | -6.8% |

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 196.6 | 93.7 | 2.10× | 114.1 | 31.3 | 3.64× |
| `-O3` | 674.5 | 289.9 | 2.33× | 331.6 | 84.4 | 3.93× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 30.9 CPU s, 10.5 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 286.892 | 313.480 | 0.92× |
| 2 | 289.313 | 318.604 | 0.91× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 1.002. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.16.2 lib | 17.24 | 52.15 | 0.33 | 1,167 | 3,219 |
| urc_frontend_cpp 0.16.2 lib | 12.29 | 96.08 | 0.13 | 834 | 6,690 |
| cppgm 0.16.2 bin | 6.04 | 1.07 | 5.62 | 703 | 926 |
| urustc 0.16.2 bin | 5.71 | 0.99 | 5.79 | 744 | 589 |
| urc 0.16.2 bin | 5.17 | 1.14 | 4.54 | 703 | 928 |
| lowir2native 0.16.2 bin | 4.82 | 0.60 | 8.02 | 655 | 445 |
| lowiropt 0.16.2 bin | 4.34 | 0.53 | 8.23 | 631 | 416 |
| urc_lowir_opt 0.16.2 lib | 4.05 | 12.27 | 0.33 | 316 | 1,027 |
| preproc 0.16.2 bin | 3.97 | 0.48 | 8.35 | 619 | 415 |
| lowir 0.16.2 bin | 3.95 | 0.49 | 8.10 | 619 | 397 |
| urc_codegen_native 0.16.2 lib | 3.94 | 15.27 | 0.26 | 337 | 1,058 |
| pptoken 0.16.2 bin | 3.91 | 0.49 | 7.96 | 619 | 402 |
| all 27 shared units | 90.76 | 197.52 | 0.46 | 1,167 | 6,690 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| preproc 0.16.2 bin | 3.97 | 0.48 | 8.35 | 619 | 415 |
| lowiropt 0.16.2 bin | 4.34 | 0.53 | 8.23 | 631 | 416 |
| lowir 0.16.2 bin | 3.95 | 0.49 | 8.10 | 619 | 397 |
| ppexpr 0.16.2 bin | 3.79 | 0.47 | 8.03 | 619 | 403 |
| lowir2native 0.16.2 bin | 4.82 | 0.60 | 8.02 | 655 | 445 |
| pptoken 0.16.2 bin | 3.91 | 0.49 | 7.96 | 619 | 402 |
| posttoken 0.16.2 bin | 3.68 | 0.52 | 7.08 | 619 | 405 |
| abimangle 0.16.2 bin | 2.99 | 0.49 | 6.12 | 619 | 406 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.16.2 lib | 104.60 | 328.79 | 0.32 | 1,285 | 3,869 |
| urc_frontend_cpp 0.16.2 lib | 49.02 | 123.58 | 0.40 | 945 | 2,766 |
| urc_lowir_opt 0.16.2 lib | 25.46 | 83.45 | 0.31 | 360 | 1,209 |
| urc_codegen_native 0.16.2 lib | 25.06 | 72.60 | 0.35 | 382 | 1,198 |
| urc_driver 0.16.2 lib | 10.32 | 27.57 | 0.37 | 225 | 692 |
| urc_codegen_wasm 0.16.2 lib | 5.23 | 13.84 | 0.38 | 120 | 454 |
| urc_lowir 0.16.2 lib | 2.94 | 8.18 | 0.36 | 108 | 405 |
| urc 0.16.2 bin | 2.45 | 0.23 | 10.84 | 362 | 260 |
| cppgm 0.16.2 bin | 2.44 | 0.22 | 11.23 | 362 | 265 |
| lowir2native 0.16.2 bin | 2.29 | 0.20 | 11.44 | 362 | 260 |
| lowiropt 0.16.2 bin | 2.10 | 0.18 | 11.87 | 362 | 260 |
| urustc 0.16.2 bin | 2.09 | 0.45 | 4.60 | 376 | 295 |
| all 27 shared units | 251.16 | 672.90 | 0.37 | 1,285 | 3,869 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| preproc 0.16.2 bin | 2.05 | 0.15 | 13.61 | 362 | 260 |
| posttoken 0.16.2 bin | 1.99 | 0.16 | 12.82 | 362 | 260 |
| lowir 0.16.2 bin | 1.99 | 0.16 | 12.49 | 362 | 260 |
| pptoken 0.16.2 bin | 2.00 | 0.16 | 12.20 | 362 | 265 |
| abimangle 0.16.2 bin | 1.99 | 0.16 | 12.15 | 362 | 262 |
| lowiropt 0.16.2 bin | 2.10 | 0.18 | 11.87 | 362 | 260 |
| lowir2native 0.16.2 bin | 2.29 | 0.20 | 11.44 | 362 | 260 |
| ppexpr 0.16.2 bin | 1.79 | 0.16 | 11.26 | 362 | 260 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51842999843) · [Results](results.json)
