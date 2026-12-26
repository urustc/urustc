# Building urustc with rustc and with urustc

Measured compiler: urustc at `18b59250a`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.04× |
| Compiling at `-O3` | 2.39× |
| Generated code at `-O3` | 0.92× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `673fb43de` on INTEL(R) XEON(R) PLATINUM 8573C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 170.7 | 83.7 | 2.04× | 100.7 | 27.9 | 3.61× |
| `-O3` | 551.5 | 231.1 | 2.39× | 279.4 | 67.8 | 4.12× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 25.6 CPU s, 8.7 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 234.739 | 253.485 | 0.93× |
| 2 | 234.270 | 257.597 | 0.91× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 1.006. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.16.2 lib | 13.82 | 42.43 | 0.33 | 1,166 | 3,216 |
| urc_frontend_cpp 0.16.2 lib | 9.95 | 82.92 | 0.12 | 833 | 6,690 |
| urustc 0.16.2 bin | 5.93 | 0.79 | 7.50 | 744 | 589 |
| cppgm 0.16.2 bin | 5.11 | 0.89 | 5.71 | 703 | 927 |
| urc 0.16.2 bin | 5.05 | 0.89 | 5.65 | 703 | 925 |
| lowir2native 0.16.2 bin | 4.19 | 0.56 | 7.51 | 655 | 448 |
| urc_codegen_native 0.16.2 lib | 3.85 | 10.99 | 0.35 | 337 | 1,058 |
| lowiropt 0.16.2 bin | 3.67 | 0.47 | 7.77 | 631 | 414 |
| preproc 0.16.2 bin | 3.35 | 0.46 | 7.32 | 619 | 415 |
| abimangle 0.16.2 bin | 3.31 | 0.43 | 7.78 | 619 | 410 |
| urc_lowir_opt 0.16.2 lib | 3.28 | 10.26 | 0.32 | 316 | 1,030 |
| posttoken 0.16.2 bin | 3.25 | 0.42 | 7.71 | 619 | 406 |
| all 27 shared units | 77.66 | 165.17 | 0.47 | 1,166 | 6,690 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| abimangle 0.16.2 bin | 3.31 | 0.43 | 7.78 | 619 | 410 |
| lowiropt 0.16.2 bin | 3.67 | 0.47 | 7.77 | 631 | 414 |
| posttoken 0.16.2 bin | 3.25 | 0.42 | 7.71 | 619 | 406 |
| lowir2native 0.16.2 bin | 4.19 | 0.56 | 7.51 | 655 | 448 |
| urustc 0.16.2 bin | 5.93 | 0.79 | 7.50 | 744 | 589 |
| lowir 0.16.2 bin | 3.20 | 0.44 | 7.34 | 619 | 396 |
| preproc 0.16.2 bin | 3.35 | 0.46 | 7.32 | 619 | 415 |
| ppexpr 0.16.2 bin | 2.84 | 0.42 | 6.76 | 619 | 404 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.16.2 lib | 84.33 | 278.16 | 0.30 | 1,285 | 3,868 |
| urc_frontend_cpp 0.16.2 lib | 42.00 | 105.46 | 0.40 | 945 | 2,766 |
| urc_lowir_opt 0.16.2 lib | 20.73 | 67.22 | 0.31 | 360 | 1,208 |
| urc_codegen_native 0.16.2 lib | 19.94 | 59.64 | 0.33 | 382 | 1,198 |
| urc_driver 0.16.2 lib | 8.19 | 21.94 | 0.37 | 225 | 694 |
| urc_codegen_wasm 0.16.2 lib | 4.05 | 11.28 | 0.36 | 120 | 453 |
| urustc 0.16.2 bin | 2.52 | 0.33 | 7.65 | 376 | 295 |
| urc_lowir 0.16.2 lib | 2.35 | 6.67 | 0.35 | 108 | 405 |
| urc 0.16.2 bin | 2.30 | 0.17 | 13.64 | 362 | 265 |
| cppgm 0.16.2 bin | 2.30 | 0.18 | 12.65 | 362 | 265 |
| lowir2native 0.16.2 bin | 2.18 | 0.15 | 14.10 | 362 | 260 |
| lowiropt 0.16.2 bin | 2.05 | 0.14 | 14.62 | 362 | 265 |
| all 27 shared units | 208.09 | 562.57 | 0.37 | 1,285 | 3,868 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| preproc 0.16.2 bin | 1.98 | 0.13 | 15.16 | 362 | 260 |
| lowir 0.16.2 bin | 1.95 | 0.13 | 14.80 | 362 | 260 |
| lowiropt 0.16.2 bin | 2.05 | 0.14 | 14.62 | 362 | 265 |
| pptoken 0.16.2 bin | 1.97 | 0.14 | 14.13 | 362 | 260 |
| lowir2native 0.16.2 bin | 2.18 | 0.15 | 14.10 | 362 | 260 |
| posttoken 0.16.2 bin | 1.88 | 0.14 | 13.83 | 362 | 264 |
| urc 0.16.2 bin | 2.30 | 0.17 | 13.64 | 362 | 265 |
| abimangle 0.16.2 bin | 1.64 | 0.13 | 13.03 | 362 | 267 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51864155069) · [Results](results.json)
