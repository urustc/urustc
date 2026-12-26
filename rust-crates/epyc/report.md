# Compiling well-known crates

Measured compiler: urustc at `e37f23a84`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 4.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.54× |
| Compiling at `-O3` | 2.59× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `0afb8a876` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.06 | 0.06 | 0.92 | 100 | 199 |
| libc-0.2.172 | 0.14 | 0.36 | 0.37 | 65 | 252 |
| unicode-normalization-0.1.24 | 0.16 | 0.28 | 0.57 | 64 | 269 |
| typenum-1.18.0 | 0.14 | 0.46 | 0.31 | 60 | 232 |
| bitmaps-3.2.1 | 0.13 | 0.32 | 0.39 | 54 | 269 |
| serde-1.0.219 | 0.69 | 1.73 | 0.40 | 103 | 373 |
| serde_derive-1.0.219 | 0.75 | 1.86 | 0.40 | 129 | 359 |
| syn-2.0.101 | 0.48 | 1.51 | 0.31 | 87 | 342 |
| clap_derive-4.5.32 | 0.47 | 1.06 | 0.44 | 129 | 304 |
| html5ever-0.31.0 | 0.27 | 0.53 | 0.51 | 68 | 276 |
| hyper-1.6.0 | 0.38 | 1.00 | 0.38 | 83 | 327 |
| tokio-1.53.1 | 1.30 | 3.96 | 0.33 | 156 | 534 |
| stm32f4-0.15.1 | 0.95 | 3.18 | 0.30 | 124 | 513 |
| nalgebra-0.33.0 | 1.81 | 4.03 | 0.45 | 127 | 526 |
| diesel-2.2.10 | 1.98 | 6.66 | 0.30 | 181 | 780 |
| regex-automata-0.4.8 | 0.88 | 2.76 | 0.32 | 121 | 430 |
| ripgrep-14.1.1 | 0.77 | 1.98 | 0.39 | 180 | 386 |
| image-0.25.6 | 1.41 | 4.19 | 0.34 | 199 | 551 |
| cranelift-codegen-0.119.0 | 3.41 | 11.30 | 0.30 | 366 | 865 |
| eza-0.21.2 | 1.10 | 2.32 | 0.47 | 187 | 500 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.28 | 0.52 | 0.53 | 0.7 | 1.1 |
| serde_derive-1.0.219 | 5 | 0.83 | 2.55 | 0.33 | 2.0 | 4.0 |
| syn-2.0.101 | 4 | 0.34 | 0.68 | 0.50 | 1.2 | 2.5 |
| clap_derive-4.5.32 | 6 | 1.13 | 3.77 | 0.30 | 1.9 | 3.9 |
| html5ever-0.31.0 | 39 | 5.59 | 12.23 | 0.46 | 3.8 | 5.7 |
| hyper-1.6.0 | 31 | 4.79 | 10.87 | 0.44 | 3.2 | 6.0 |
| tokio-1.53.1 | 24 | 3.29 | 8.43 | 0.39 | 3.8 | 8.0 |
| stm32f4-0.15.1 | 23 | 2.57 | 6.26 | 0.41 | 3.5 | 7.5 |
| nalgebra-0.33.0 | 26 | 5.45 | 14.79 | 0.37 | 4.9 | 10.0 |
| diesel-2.2.10 | 16 | 4.19 | 11.81 | 0.35 | 6.3 | 14.5 |
| regex-automata-0.4.8 | 3 | 1.17 | 3.54 | 0.33 | 1.7 | 4.2 |
| ripgrep-14.1.1 | 37 | 8.97 | 21.10 | 0.43 | 5.0 | 9.2 |
| image-0.25.6 | 82 | 18.15 | 43.55 | 0.42 | 10.3 | 18.0 |
| cranelift-codegen-0.119.0 | 26 | 6.73 | 16.48 | 0.41 | 9.5 | 18.6 |
| eza-0.21.2 | 139 | 30.08 | 69.76 | 0.43 | 24.5 | 35.6 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.06 | 0.07 | 0.93 | 100 | 199 |
| libc-0.2.172 | 0.14 | 0.38 | 0.36 | 68 | 250 |
| unicode-normalization-0.1.24 | 0.17 | 0.35 | 0.48 | 66 | 270 |
| typenum-1.18.0 | 0.16 | 0.49 | 0.32 | 62 | 235 |
| bitmaps-3.2.1 | 0.16 | 0.43 | 0.38 | 58 | 270 |
| serde-1.0.219 | 0.84 | 1.92 | 0.44 | 107 | 383 |
| serde_derive-1.0.219 | 2.30 | 6.87 | 0.34 | 126 | 379 |
| syn-2.0.101 | 1.85 | 5.37 | 0.34 | 94 | 352 |
| clap_derive-4.5.32 | 1.56 | 4.38 | 0.36 | 128 | 318 |
| html5ever-0.31.0 | 0.41 | 0.81 | 0.50 | 73 | 288 |
| hyper-1.6.0 | 1.06 | 2.66 | 0.40 | 91 | 355 |
| tokio-1.53.1 | 3.07 | 7.79 | 0.39 | 167 | 548 |
| stm32f4-0.15.1 | 1.03 | 3.43 | 0.30 | 134 | 522 |
| nalgebra-0.33.0 | 1.96 | 5.38 | 0.36 | 138 | 580 |
| diesel-2.2.10 | 2.20 | 7.32 | 0.30 | 188 | 808 |
| regex-automata-0.4.8 | 4.36 | 9.68 | 0.45 | 142 | 473 |
| ripgrep-14.1.1 | 3.96 | 13.13 | 0.30 | 156 | 431 |
| image-0.25.6 | 12.94 | 42.16 | 0.31 | 301 | 749 |
| cranelift-codegen-0.119.0 | 12.99 | 40.16 | 0.32 | 377 | 981 |
| eza-0.21.2 | 4.38 | 9.87 | 0.44 | 165 | 542 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.31 | 0.63 | 0.49 | 0.8 | 1.3 |
| serde_derive-1.0.219 | 5 | 0.83 | 2.58 | 0.32 | 3.5 | 9.0 |
| syn-2.0.101 | 4 | 0.92 | 1.91 | 0.48 | 2.7 | 6.5 |
| clap_derive-4.5.32 | 6 | 1.12 | 3.79 | 0.30 | 3.0 | 7.2 |
| html5ever-0.31.0 | 39 | 6.01 | 13.48 | 0.45 | 4.2 | 6.3 |
| hyper-1.6.0 | 31 | 7.67 | 16.95 | 0.45 | 4.6 | 8.7 |
| tokio-1.53.1 | 24 | 4.16 | 10.31 | 0.40 | 5.9 | 12.2 |
| stm32f4-0.15.1 | 23 | 2.59 | 6.38 | 0.41 | 3.6 | 7.7 |
| nalgebra-0.33.0 | 26 | 7.18 | 19.12 | 0.38 | 5.4 | 13.0 |
| diesel-2.2.10 | 16 | 4.17 | 11.87 | 0.35 | 6.5 | 15.2 |
| regex-automata-0.4.8 | 3 | 3.57 | 9.82 | 0.36 | 5.6 | 12.3 |
| ripgrep-14.1.1 | 37 | 25.11 | 55.57 | 0.45 | 12.6 | 29.7 |
| image-0.25.6 | 82 | 32.75 | 89.07 | 0.37 | 23.5 | 62.4 |
| cranelift-codegen-0.119.0 | 26 | 9.05 | 21.84 | 0.41 | 19.3 | 47.9 |
| eza-0.21.2 | 139 | 55.85 | 111.89 | 0.50 | 48.5 | 68.1 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51965126388) · [Results](results.json)
