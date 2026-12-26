# Building urustc with rustc and with urustc

Measured compiler: urustc at `e37f23a84`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz. Jobs: 4.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 3.94× |
| Compiling at `-O3` | 2.72× |
| Generated code at `-O3` | 0.91× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `0afb8a876` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

The workload is the clean release build of this repository’s compiler and stage tools (`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen unit, no LTO. `-O0` changes the optimization level alone.

## Clean builds

| Build | rustc (CPU s) | urustc (CPU s) | CPU speed ↑ | rustc (elapsed s) | urustc (elapsed s) | Elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `-O0` | 279.4 | 70.9 | 3.94× | 167.7 | 27.3 | 6.14× |
| `-O3` | 844.8 | 310.5 | 2.72× | 412.7 | 93.2 | 4.43× |

CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.

urustc also builds its standard library once per installation: 37.9 CPU s, 12.6 s elapsed. The table does not include that. rustc’s arrives compiled.

## The generated compiler

urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at `-O3`. All executables and libraries of every rebuild must be identical.

| Block | rustc-built urustc (s) | Self-built urustc (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 307.239 | 336.199 | 0.91× |
| 2 | 309.341 | 338.589 | 0.91× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

rustc-built A/A CPU ratio: 1.005. A/A variation limits conclusions about small differences.

## Units at `-O0`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.17.0 lib | 23.42 | 70.17 | 0.33 | 1,185 | 3,259 |
| urc_frontend_cpp 0.17.0 lib | 15.55 | 147.62 | 0.11 | 832 | 6,688 |
| urc_codegen_native 0.17.0 lib | 6.81 | 18.55 | 0.37 | 348 | 1,094 |
| urc_lowir_opt 0.17.0 lib | 5.20 | 16.40 | 0.32 | 318 | 1,031 |
| urc_driver 0.17.0 lib | 2.84 | 8.39 | 0.34 | 210 | 655 |
| urc_codegen_wasm 0.17.0 lib | 1.37 | 4.39 | 0.31 | 108 | 428 |
| urustc 0.17.0 bin | 1.21 | 1.51 | 0.80 | 699 | 614 |
| cppgm 0.17.0 bin | 1.06 | 1.50 | 0.70 | 642 | 938 |
| urc 0.17.0 bin | 1.05 | 1.51 | 0.70 | 644 | 934 |
| lowir2native 0.17.0 bin | 0.87 | 0.97 | 0.89 | 557 | 458 |
| urc_memory 0.17.0 lib | 0.83 | 2.82 | 0.29 | 96 | 426 |
| urc_lowir 0.17.0 lib | 0.82 | 2.38 | 0.35 | 102 | 384 |
| all 28 shared units | 67.50 | 286.61 | 0.24 | 1,185 | 6,688 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| lowir2native 0.17.0 bin | 0.87 | 0.97 | 0.89 | 557 | 458 |
| lowir 0.17.0 bin | 0.61 | 0.70 | 0.88 | 499 | 407 |
| ppexpr 0.17.0 bin | 0.60 | 0.68 | 0.88 | 510 | 413 |
| pptoken 0.17.0 bin | 0.59 | 0.70 | 0.85 | 512 | 411 |
| cargo_urc 0.17.0 bin | 0.59 | 0.70 | 0.83 | 516 | 407 |
| urustc 0.17.0 bin | 1.21 | 1.51 | 0.80 | 699 | 614 |
| preproc 0.17.0 bin | 0.61 | 0.79 | 0.76 | 505 | 423 |
| abimangle 0.17.0 bin | 0.60 | 0.78 | 0.76 | 504 | 418 |

## Units at `-O3`

One more build, in which each compiler process is measured with the linker that it starts, by CPU time.

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| urc_frontend_rust 0.17.0 lib | 121.50 | 396.52 | 0.31 | 1,295 | 3,917 |
| urc_frontend_cpp 0.17.0 lib | 54.19 | 164.89 | 0.33 | 943 | 2,765 |
| urc_lowir_opt 0.17.0 lib | 27.56 | 100.11 | 0.28 | 360 | 1,213 |
| urc_codegen_native 0.17.0 lib | 27.39 | 92.24 | 0.30 | 395 | 1,238 |
| urc_driver 0.17.0 lib | 11.64 | 43.93 | 0.27 | 241 | 761 |
| urc_codegen_wasm 0.17.0 lib | 5.65 | 17.08 | 0.33 | 122 | 458 |
| urc_lowir 0.17.0 lib | 3.22 | 10.04 | 0.32 | 109 | 407 |
| urc_asm 0.17.0 lib | 1.37 | 3.33 | 0.41 | 74 | 304 |
| urc_machine 0.17.0 lib | 1.27 | 3.55 | 0.36 | 73 | 299 |
| urc_memory 0.17.0 lib | 1.07 | 3.58 | 0.30 | 105 | 445 |
| urc_backend 0.17.0 lib | 0.68 | 1.67 | 0.41 | 67 | 275 |
| urustc 0.17.0 bin | 0.61 | 0.64 | 0.95 | 385 | 297 |
| all 28 shared units | 262.13 | 843.47 | 0.31 | 1,295 | 3,917 |

Furthest from rustc:

| Unit | urustc (CPU s) | rustc (CPU s) | urustc / rustc ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| posttoken 0.17.0 bin | 0.41 | 0.19 | 2.15 | 309 | 262 |
| lowir 0.17.0 bin | 0.38 | 0.19 | 1.98 | 305 | 266 |
| ppexpr 0.17.0 bin | 0.37 | 0.19 | 1.95 | 309 | 266 |
| lowir2native 0.17.0 bin | 0.48 | 0.27 | 1.80 | 328 | 267 |
| lowiropt 0.17.0 bin | 0.45 | 0.27 | 1.66 | 315 | 267 |
| abimangle 0.17.0 bin | 0.40 | 0.25 | 1.60 | 306 | 268 |
| cargo_urc 0.17.0 bin | 0.45 | 0.29 | 1.56 | 304 | 261 |
| pptoken 0.17.0 bin | 0.36 | 0.23 | 1.56 | 308 | 267 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51965126388) · [Results](results.json)
