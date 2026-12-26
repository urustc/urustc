# Compiling well-known crates

Measured compiler: urustc at `673fb43de`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.41× |
| Compiling at `-O3` | 2.58× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.11 | 0.04 | 2.61 | 49 | 199 |
| libc-0.2.172 | 0.09 | 0.26 | 0.36 | 62 | 252 |
| unicode-normalization-0.1.24 | 0.10 | 0.20 | 0.49 | 63 | 268 |
| typenum-1.18.0 | 0.10 | 0.32 | 0.31 | 59 | 232 |
| bitmaps-3.2.1 | 0.08 | 0.24 | 0.34 | 54 | 269 |
| serde-1.0.219 | 0.44 | 1.23 | 0.36 | 103 | 373 |
| serde_derive-1.0.219 | 0.71 | 1.39 | 0.51 | 115 | 359 |
| syn-2.0.101 | 0.31 | 1.11 | 0.28 | 87 | 342 |
| clap_derive-4.5.32 | 0.48 | 0.78 | 0.61 | 85 | 303 |
| html5ever-0.31.0 | 0.18 | 0.38 | 0.47 | 67 | 276 |
| hyper-1.6.0 | 0.26 | 0.75 | 0.34 | 83 | 328 |
| tokio-1.53.1 | 0.84 | 2.97 | 0.28 | 155 | 535 |
| stm32f4-0.15.1 | 0.53 | 2.00 | 0.27 | 124 | 512 |
| nalgebra-0.33.0 | 1.16 | 2.90 | 0.40 | 130 | 526 |
| diesel-2.2.10 | 1.33 | 4.71 | 0.28 | 178 | 781 |
| regex-automata-0.4.8 | 0.61 | 2.12 | 0.29 | 121 | 430 |
| ripgrep-14.1.1 | 0.93 | 1.45 | 0.64 | 129 | 386 |
| image-0.25.6 | 1.00 | 3.11 | 0.32 | 198 | 552 |
| cranelift-codegen-0.119.0 | 2.39 | 7.99 | 0.30 | 373 | 877 |
| eza-0.21.2 | 1.09 | 1.79 | 0.61 | 152 | 500 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.18 | 0.41 | 0.45 | 0.5 | 0.8 |
| serde_derive-1.0.219 | 5 | 0.63 | 1.85 | 0.34 | 1.6 | 3.0 |
| syn-2.0.101 | 4 | 0.31 | 0.49 | 0.63 | 0.9 | 1.9 |
| clap_derive-4.5.32 | 6 | 0.81 | 2.66 | 0.31 | 1.6 | 2.8 |
| html5ever-0.31.0 | 39 | 4.03 | 7.93 | 0.51 | 2.9 | 3.8 |
| hyper-1.6.0 | 31 | 3.04 | 7.49 | 0.41 | 2.1 | 4.2 |
| tokio-1.53.1 | 24 | 2.61 | 5.56 | 0.47 | 2.8 | 5.7 |
| stm32f4-0.15.1 | 23 | 2.23 | 4.30 | 0.52 | 2.6 | 5.0 |
| nalgebra-0.33.0 | 26 | 4.07 | 9.30 | 0.44 | 3.4 | 6.8 |
| diesel-2.2.10 | 16 | 3.35 | 8.09 | 0.41 | 4.8 | 10.2 |
| regex-automata-0.4.8 | 3 | 0.86 | 2.45 | 0.35 | 1.2 | 3.3 |
| ripgrep-14.1.1 | 37 | 6.03 | 14.24 | 0.42 | 3.9 | 6.5 |
| image-0.25.6 | 82 | 13.48 | 28.87 | 0.47 | 7.4 | 12.4 |
| cranelift-codegen-0.119.0 | 26 | 4.41 | 11.27 | 0.39 | 6.7 | 12.9 |
| eza-0.21.2 | 139 | 22.57 | 47.36 | 0.48 | 18.4 | 24.7 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.12 | 0.05 | 2.50 | 49 | 199 |
| libc-0.2.172 | 0.10 | 0.26 | 0.37 | 67 | 250 |
| unicode-normalization-0.1.24 | 0.12 | 0.27 | 0.44 | 63 | 269 |
| typenum-1.18.0 | 0.11 | 0.34 | 0.33 | 61 | 235 |
| bitmaps-3.2.1 | 0.11 | 0.34 | 0.33 | 57 | 269 |
| serde-1.0.219 | 0.57 | 1.43 | 0.40 | 105 | 384 |
| serde_derive-1.0.219 | 2.07 | 5.81 | 0.36 | 122 | 379 |
| syn-2.0.101 | 1.43 | 4.52 | 0.32 | 93 | 353 |
| clap_derive-4.5.32 | 1.41 | 3.69 | 0.38 | 91 | 318 |
| html5ever-0.31.0 | 0.29 | 0.67 | 0.43 | 71 | 288 |
| hyper-1.6.0 | 0.82 | 2.23 | 0.37 | 91 | 355 |
| tokio-1.53.1 | 2.18 | 6.28 | 0.35 | 166 | 548 |
| stm32f4-0.15.1 | 0.56 | 2.14 | 0.26 | 133 | 523 |
| nalgebra-0.33.0 | 1.27 | 3.89 | 0.33 | 140 | 581 |
| diesel-2.2.10 | 1.44 | 5.12 | 0.28 | 184 | 808 |
| regex-automata-0.4.8 | 3.43 | 7.87 | 0.44 | 141 | 473 |
| ripgrep-14.1.1 | 3.42 | 10.94 | 0.31 | 138 | 428 |
| image-0.25.6 | 10.25 | 35.03 | 0.29 | 300 | 749 |
| cranelift-codegen-0.119.0 | 10.06 | 32.05 | 0.31 | 377 | 981 |
| eza-0.21.2 | 3.62 | 7.86 | 0.46 | 165 | 542 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.22 | 0.51 | 0.43 | 0.6 | 1.0 |
| serde_derive-1.0.219 | 5 | 0.64 | 1.84 | 0.35 | 3.0 | 7.4 |
| syn-2.0.101 | 4 | 0.75 | 1.71 | 0.44 | 2.2 | 5.3 |
| clap_derive-4.5.32 | 6 | 0.85 | 2.70 | 0.31 | 2.5 | 5.8 |
| html5ever-0.31.0 | 39 | 4.80 | 9.27 | 0.52 | 3.2 | 4.4 |
| hyper-1.6.0 | 31 | 5.36 | 12.89 | 0.42 | 3.2 | 6.6 |
| tokio-1.53.1 | 24 | 3.28 | 7.18 | 0.46 | 4.4 | 9.3 |
| stm32f4-0.15.1 | 23 | 2.20 | 4.29 | 0.51 | 2.7 | 5.1 |
| nalgebra-0.33.0 | 26 | 5.13 | 12.63 | 0.41 | 3.7 | 8.7 |
| diesel-2.2.10 | 16 | 3.28 | 7.95 | 0.41 | 4.9 | 10.5 |
| regex-automata-0.4.8 | 3 | 2.62 | 7.63 | 0.34 | 4.2 | 9.9 |
| ripgrep-14.1.1 | 37 | 17.96 | 40.29 | 0.45 | 9.7 | 24.2 |
| image-0.25.6 | 82 | 24.25 | 63.53 | 0.38 | 18.1 | 48.6 |
| cranelift-codegen-0.119.0 | 26 | 5.93 | 15.04 | 0.39 | 14.5 | 37.1 |
| eza-0.21.2 | 139 | 41.45 | 77.94 | 0.53 | 35.4 | 49.3 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51842999843) · [Results](results.json)
