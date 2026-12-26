# Compiling well-known crates

Measured compiler: urustc at `18b59250a`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 4.

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.32× |
| Compiling at `-O3` | 2.51× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `673fb43de` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.14 | 0.05 | 2.60 | 49 | 198 |
| libc-0.2.172 | 0.11 | 0.35 | 0.32 | 62 | 252 |
| unicode-normalization-0.1.24 | 0.11 | 0.23 | 0.49 | 63 | 268 |
| typenum-1.18.0 | 0.12 | 0.42 | 0.30 | 60 | 232 |
| bitmaps-3.2.1 | 0.10 | 0.28 | 0.35 | 54 | 269 |
| serde-1.0.219 | 0.53 | 1.43 | 0.37 | 103 | 373 |
| serde_derive-1.0.219 | 0.90 | 1.58 | 0.57 | 115 | 359 |
| syn-2.0.101 | 0.37 | 1.29 | 0.29 | 86 | 342 |
| clap_derive-4.5.32 | 0.66 | 0.90 | 0.74 | 85 | 304 |
| html5ever-0.31.0 | 0.22 | 0.44 | 0.49 | 67 | 276 |
| hyper-1.6.0 | 0.31 | 0.87 | 0.36 | 83 | 327 |
| tokio-1.53.1 | 1.02 | 3.34 | 0.31 | 155 | 534 |
| stm32f4-0.15.1 | 0.71 | 2.62 | 0.27 | 125 | 513 |
| nalgebra-0.33.0 | 1.42 | 3.46 | 0.41 | 130 | 526 |
| diesel-2.2.10 | 1.56 | 5.68 | 0.28 | 178 | 781 |
| regex-automata-0.4.8 | 0.72 | 2.36 | 0.31 | 121 | 431 |
| ripgrep-14.1.1 | 1.35 | 1.62 | 0.83 | 129 | 386 |
| image-0.25.6 | 1.14 | 3.54 | 0.32 | 198 | 549 |
| cranelift-codegen-0.119.0 | 2.72 | 9.83 | 0.28 | 373 | 870 |
| eza-0.21.2 | 1.44 | 2.01 | 0.72 | 152 | 501 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.23 | 0.45 | 0.51 | 0.6 | 0.9 |
| serde_derive-1.0.219 | 5 | 0.75 | 2.11 | 0.35 | 2.0 | 3.4 |
| syn-2.0.101 | 4 | 0.37 | 0.55 | 0.67 | 1.1 | 2.1 |
| clap_derive-4.5.32 | 6 | 0.98 | 3.08 | 0.32 | 1.9 | 3.3 |
| html5ever-0.31.0 | 39 | 5.51 | 9.76 | 0.56 | 3.6 | 4.6 |
| hyper-1.6.0 | 31 | 3.98 | 8.78 | 0.45 | 2.6 | 4.9 |
| tokio-1.53.1 | 24 | 3.36 | 6.55 | 0.51 | 3.5 | 6.6 |
| stm32f4-0.15.1 | 23 | 2.97 | 5.00 | 0.59 | 3.3 | 6.1 |
| nalgebra-0.33.0 | 26 | 5.35 | 11.50 | 0.46 | 4.1 | 8.2 |
| diesel-2.2.10 | 16 | 4.26 | 9.44 | 0.45 | 6.0 | 12.3 |
| regex-automata-0.4.8 | 3 | 0.90 | 2.75 | 0.33 | 1.3 | 3.7 |
| ripgrep-14.1.1 | 37 | 7.46 | 16.79 | 0.44 | 4.8 | 7.5 |
| image-0.25.6 | 82 | 17.29 | 34.53 | 0.50 | 9.0 | 14.4 |
| cranelift-codegen-0.119.0 | 26 | 5.51 | 13.55 | 0.41 | 8.1 | 15.8 |
| eza-0.21.2 | 139 | 28.85 | 54.93 | 0.53 | 21.7 | 28.5 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.14 | 0.06 | 2.59 | 49 | 204 |
| libc-0.2.172 | 0.12 | 0.34 | 0.35 | 67 | 250 |
| unicode-normalization-0.1.24 | 0.14 | 0.29 | 0.47 | 63 | 269 |
| typenum-1.18.0 | 0.12 | 0.42 | 0.30 | 61 | 235 |
| bitmaps-3.2.1 | 0.13 | 0.36 | 0.35 | 57 | 269 |
| serde-1.0.219 | 0.64 | 1.60 | 0.40 | 105 | 383 |
| serde_derive-1.0.219 | 2.10 | 5.66 | 0.37 | 122 | 379 |
| syn-2.0.101 | 1.44 | 4.34 | 0.33 | 93 | 353 |
| clap_derive-4.5.32 | 1.48 | 3.59 | 0.41 | 91 | 318 |
| html5ever-0.31.0 | 0.31 | 0.67 | 0.47 | 72 | 288 |
| hyper-1.6.0 | 0.82 | 2.12 | 0.38 | 91 | 355 |
| tokio-1.53.1 | 2.36 | 6.36 | 0.37 | 166 | 548 |
| stm32f4-0.15.1 | 0.75 | 2.73 | 0.27 | 133 | 523 |
| nalgebra-0.33.0 | 1.52 | 4.36 | 0.35 | 140 | 580 |
| diesel-2.2.10 | 1.72 | 6.09 | 0.28 | 184 | 807 |
| regex-automata-0.4.8 | 3.54 | 8.17 | 0.43 | 140 | 474 |
| ripgrep-14.1.1 | 3.66 | 10.86 | 0.34 | 138 | 430 |
| image-0.25.6 | 10.38 | 34.69 | 0.30 | 300 | 752 |
| cranelift-codegen-0.119.0 | 10.37 | 33.27 | 0.31 | 377 | 980 |
| eza-0.21.2 | 3.85 | 8.26 | 0.47 | 165 | 543 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.25 | 0.53 | 0.46 | 0.7 | 1.1 |
| serde_derive-1.0.219 | 5 | 0.72 | 2.10 | 0.34 | 3.2 | 7.6 |
| syn-2.0.101 | 4 | 0.79 | 1.55 | 0.51 | 2.2 | 5.3 |
| clap_derive-4.5.32 | 6 | 0.96 | 2.95 | 0.32 | 2.7 | 5.9 |
| html5ever-0.31.0 | 39 | 5.84 | 10.44 | 0.56 | 3.9 | 5.0 |
| hyper-1.6.0 | 31 | 5.97 | 13.25 | 0.45 | 3.4 | 6.9 |
| tokio-1.53.1 | 24 | 4.03 | 8.14 | 0.49 | 5.0 | 9.8 |
| stm32f4-0.15.1 | 23 | 2.89 | 4.92 | 0.59 | 3.2 | 6.1 |
| nalgebra-0.33.0 | 26 | 6.64 | 14.82 | 0.45 | 4.6 | 10.2 |
| diesel-2.2.10 | 16 | 4.08 | 9.24 | 0.44 | 6.0 | 12.7 |
| regex-automata-0.4.8 | 3 | 2.82 | 8.21 | 0.34 | 4.5 | 10.0 |
| ripgrep-14.1.1 | 37 | 19.64 | 43.50 | 0.45 | 10.6 | 24.0 |
| image-0.25.6 | 82 | 28.17 | 69.13 | 0.41 | 19.9 | 50.7 |
| cranelift-codegen-0.119.0 | 26 | 7.26 | 17.04 | 0.43 | 15.7 | 40.0 |
| eza-0.21.2 | 139 | 47.71 | 85.56 | 0.56 | 39.0 | 53.8 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51864155069) · [Results](results.json)
