# Building urustc with rustc and with urustc

Measured compiler: urustc at `2e7dce15e`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 4.

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.08× |
| Compiling at `-O3` | 2.81× |
| Generated code at `-O3` | 0.92× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 170.1 | 81.8 | 2.08× | 104.8 | 29.4 | 3.57× |
| `-O3` | 479.9 | 170.6 | 2.81× | 239.6 | 76.0 | 3.15× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 22.4 CPU s, 7.9 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 171.572 | 185.237 | 0.93× |
| 2 | 169.823 | 184.540 | 0.92× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 1.007. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.16.0 lib | 12.70 | 40.01 | 0.32 | 1,077 | 3,162 |
| urc_frontend_cpp 0.16.0 lib | 9.74 | 87.82 | 0.11 | 862 | 6,759 |
| urustc 0.16.0 bin | 7.35 | 0.93 | 7.92 | 726 | 582 |
| cppgm 0.16.0 bin | 6.15 | 0.94 | 6.54 | 693 | 919 |
| urc 0.16.0 bin | 4.82 | 0.93 | 5.20 | 693 | 917 |
| lowir2native 0.16.0 bin | 4.30 | 0.45 | 9.63 | 645 | 442 |
| lowiropt 0.16.0 bin | 4.02 | 0.48 | 8.30 | 620 | 413 |
| urc_codegen_native 0.16.0 lib | 3.82 | 12.22 | 0.31 | 312 | 1,048 |
| preproc 0.16.0 bin | 3.58 | 0.46 | 7.86 | 611 | 416 |
| lowir 0.16.0 bin | 3.54 | 0.43 | 8.16 | 611 | 395 |
| posttoken 0.16.0 bin | 3.54 | 0.44 | 8.12 | 611 | 402 |
| abimangle 0.16.0 bin | 3.52 | 0.44 | 8.08 | 610 | 404 |
| all 27 shared units | 80.98 | 166.97 | 0.48 | 1,077 | 6,759 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| lowir2native 0.16.0 bin | 4.30 | 0.45 | 9.63 | 645 | 442 |
| ppexpr 0.16.0 bin | 3.51 | 0.42 | 8.39 | 611 | 401 |
| lowiropt 0.16.0 bin | 4.02 | 0.48 | 8.30 | 620 | 413 |
| lowir 0.16.0 bin | 3.54 | 0.43 | 8.16 | 611 | 395 |
| pptoken 0.16.0 bin | 3.46 | 0.42 | 8.15 | 611 | 399 |
| posttoken 0.16.0 bin | 3.54 | 0.44 | 8.12 | 611 | 402 |
| abimangle 0.16.0 bin | 3.52 | 0.44 | 8.08 | 610 | 404 |
| urustc 0.16.0 bin | 7.35 | 0.93 | 7.92 | 726 | 582 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.16.0 lib | 67.58 | 231.57 | 0.29 | 1,230 | 3,781 |
| urc_frontend_cpp 0.16.0 lib | 34.11 | 95.55 | 0.36 | 877 | 2,766 |
| urc_codegen_native 0.16.0 lib | 15.99 | 49.74 | 0.32 | 337 | 1,193 |
| urc_lowir_opt 0.16.0 lib | 15.91 | 55.63 | 0.29 | 309 | 1,187 |
| urc_driver 0.16.0 lib | 4.85 | 16.82 | 0.29 | 199 | 669 |
| urc_codegen_wasm 0.16.0 lib | 3.15 | 9.64 | 0.33 | 109 | 454 |
| urustc 0.16.0 bin | 2.65 | 0.44 | 6.01 | 369 | 287 |
| urc 0.16.0 bin | 2.39 | 0.22 | 11.03 | 356 | 265 |
| lowir2native 0.16.0 bin | 2.20 | 0.18 | 12.10 | 356 | 260 |
| cppgm 0.16.0 bin | 2.15 | 0.24 | 9.14 | 356 | 265 |
| ppexpr 0.16.0 bin | 1.91 | 0.15 | 12.67 | 356 | 265 |
| abimangle 0.16.0 bin | 1.91 | 0.14 | 13.33 | 356 | 267 |
| all 27 shared units | 169.15 | 474.57 | 0.36 | 1,230 | 3,781 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| abimangle 0.16.0 bin | 1.91 | 0.14 | 13.33 | 356 | 267 |
| lowir 0.16.0 bin | 1.84 | 0.14 | 12.72 | 356 | 264 |
| ppexpr 0.16.0 bin | 1.91 | 0.15 | 12.67 | 356 | 265 |
| pptoken 0.16.0 bin | 1.87 | 0.15 | 12.16 | 356 | 265 |
| lowir2native 0.16.0 bin | 2.20 | 0.18 | 12.10 | 356 | 260 |
| posttoken 0.16.0 bin | 1.89 | 0.16 | 11.87 | 356 | 265 |
| preproc 0.16.0 bin | 1.90 | 0.16 | 11.86 | 356 | 265 |
| urc 0.16.0 bin | 2.39 | 0.22 | 11.03 | 356 | 265 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51576787642) · [Results](results.json)
