# Compiling well-known crates

Measured compiler: urustc at `0afb8a876`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 2.39× |
| Compiling at `-O3` | 2.56× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `673fb43de` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.412× | 2.393× | -0.8% |
| Compiling at `-O3` | 2.582× | 2.561× | -0.8% |
| Standard library, CPU s | 25.2 | 25.0 | -0.8% |
| `-O3` typenum-1.18.0, CPU s | 0.1 | 0.1 | -11.7% |

39 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.12 | 0.05 | 2.72 | 49 | 199 |
| libc-0.2.172 | 0.09 | 0.26 | 0.36 | 62 | 252 |
| unicode-normalization-0.1.24 | 0.09 | 0.20 | 0.48 | 63 | 269 |
| typenum-1.18.0 | 0.10 | 0.32 | 0.33 | 60 | 232 |
| bitmaps-3.2.1 | 0.08 | 0.23 | 0.34 | 54 | 268 |
| serde-1.0.219 | 0.43 | 1.20 | 0.36 | 102 | 373 |
| serde_derive-1.0.219 | 0.68 | 1.35 | 0.51 | 115 | 359 |
| syn-2.0.101 | 0.31 | 1.08 | 0.29 | 87 | 342 |
| clap_derive-4.5.32 | 0.49 | 0.79 | 0.62 | 85 | 303 |
| html5ever-0.31.0 | 0.19 | 0.39 | 0.48 | 67 | 276 |
| hyper-1.6.0 | 0.26 | 0.76 | 0.35 | 83 | 327 |
| tokio-1.53.1 | 0.84 | 2.94 | 0.29 | 156 | 540 |
| stm32f4-0.15.1 | 0.54 | 1.98 | 0.27 | 124 | 513 |
| nalgebra-0.33.0 | 1.16 | 2.89 | 0.40 | 127 | 526 |
| diesel-2.2.10 | 1.27 | 4.56 | 0.28 | 181 | 781 |
| regex-automata-0.4.8 | 0.59 | 2.04 | 0.29 | 121 | 430 |
| ripgrep-14.1.1 | 0.90 | 1.42 | 0.64 | 129 | 386 |
| image-0.25.6 | 0.96 | 3.02 | 0.32 | 199 | 552 |
| cranelift-codegen-0.119.0 | 2.36 | 7.99 | 0.30 | 365 | 876 |
| eza-0.21.2 | 1.03 | 1.68 | 0.61 | 151 | 500 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.20 | 0.42 | 0.47 | 0.5 | 0.8 |
| serde_derive-1.0.219 | 5 | 0.62 | 1.83 | 0.34 | 1.6 | 2.9 |
| syn-2.0.101 | 4 | 0.31 | 0.47 | 0.64 | 0.9 | 1.7 |
| clap_derive-4.5.32 | 6 | 0.80 | 2.65 | 0.30 | 1.6 | 2.8 |
| html5ever-0.31.0 | 39 | 4.21 | 8.09 | 0.52 | 3.0 | 3.9 |
| hyper-1.6.0 | 31 | 3.17 | 7.49 | 0.42 | 2.2 | 4.3 |
| tokio-1.53.1 | 24 | 2.64 | 5.55 | 0.48 | 2.9 | 5.8 |
| stm32f4-0.15.1 | 23 | 2.23 | 4.31 | 0.52 | 2.6 | 5.0 |
| nalgebra-0.33.0 | 26 | 4.06 | 9.15 | 0.44 | 3.4 | 6.8 |
| diesel-2.2.10 | 16 | 3.32 | 7.97 | 0.42 | 4.7 | 10.0 |
| regex-automata-0.4.8 | 3 | 0.78 | 2.46 | 0.32 | 1.1 | 3.1 |
| ripgrep-14.1.1 | 37 | 5.93 | 14.18 | 0.42 | 3.9 | 6.4 |
| image-0.25.6 | 82 | 13.25 | 28.32 | 0.47 | 7.2 | 12.0 |
| cranelift-codegen-0.119.0 | 26 | 4.18 | 10.86 | 0.38 | 6.5 | 12.4 |
| eza-0.21.2 | 139 | 22.29 | 45.25 | 0.49 | 17.7 | 23.6 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.11 | 0.04 | 2.57 | 49 | 199 |
| libc-0.2.172 | 0.09 | 0.25 | 0.37 | 65 | 250 |
| unicode-normalization-0.1.24 | 0.11 | 0.26 | 0.44 | 66 | 269 |
| typenum-1.18.0 | 0.10 | 0.32 | 0.31 | 62 | 235 |
| bitmaps-3.2.1 | 0.11 | 0.32 | 0.35 | 57 | 269 |
| serde-1.0.219 | 0.53 | 1.37 | 0.39 | 107 | 383 |
| serde_derive-1.0.219 | 2.01 | 5.57 | 0.36 | 122 | 379 |
| syn-2.0.101 | 1.40 | 4.37 | 0.32 | 94 | 352 |
| clap_derive-4.5.32 | 1.36 | 3.57 | 0.38 | 91 | 318 |
| html5ever-0.31.0 | 0.28 | 0.64 | 0.44 | 72 | 288 |
| hyper-1.6.0 | 0.80 | 2.12 | 0.38 | 91 | 355 |
| tokio-1.53.1 | 2.21 | 6.24 | 0.35 | 167 | 548 |
| stm32f4-0.15.1 | 0.59 | 2.19 | 0.27 | 134 | 523 |
| nalgebra-0.33.0 | 1.27 | 3.90 | 0.32 | 138 | 581 |
| diesel-2.2.10 | 1.50 | 5.30 | 0.28 | 188 | 807 |
| regex-automata-0.4.8 | 3.47 | 7.97 | 0.44 | 141 | 473 |
| ripgrep-14.1.1 | 3.43 | 11.06 | 0.31 | 138 | 429 |
| image-0.25.6 | 10.22 | 34.60 | 0.30 | 301 | 749 |
| cranelift-codegen-0.119.0 | 10.12 | 31.74 | 0.32 | 377 | 980 |
| eza-0.21.2 | 3.60 | 7.82 | 0.46 | 164 | 542 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.21 | 0.49 | 0.43 | 0.5 | 0.9 |
| serde_derive-1.0.219 | 5 | 0.60 | 1.77 | 0.34 | 2.9 | 7.1 |
| syn-2.0.101 | 4 | 0.78 | 1.57 | 0.50 | 2.0 | 5.1 |
| clap_derive-4.5.32 | 6 | 0.81 | 2.61 | 0.31 | 2.4 | 5.5 |
| html5ever-0.31.0 | 39 | 4.76 | 8.91 | 0.53 | 3.1 | 4.3 |
| hyper-1.6.0 | 31 | 5.09 | 12.22 | 0.42 | 3.1 | 6.2 |
| tokio-1.53.1 | 24 | 3.12 | 6.96 | 0.45 | 4.3 | 9.1 |
| stm32f4-0.15.1 | 23 | 2.24 | 4.29 | 0.52 | 2.6 | 5.0 |
| nalgebra-0.33.0 | 26 | 5.15 | 12.46 | 0.41 | 3.7 | 8.8 |
| diesel-2.2.10 | 16 | 3.31 | 8.21 | 0.40 | 5.0 | 10.8 |
| regex-automata-0.4.8 | 3 | 2.71 | 7.89 | 0.34 | 4.4 | 10.1 |
| ripgrep-14.1.1 | 37 | 18.10 | 41.54 | 0.44 | 9.7 | 23.7 |
| image-0.25.6 | 82 | 24.52 | 64.09 | 0.38 | 18.4 | 48.7 |
| cranelift-codegen-0.119.0 | 26 | 5.91 | 14.82 | 0.40 | 14.3 | 36.9 |
| eza-0.21.2 | 139 | 41.14 | 76.08 | 0.54 | 34.9 | 48.3 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51878710923) · [Results](results.json)
