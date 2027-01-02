# Compiling well-known crates

Measured compiler: urustc at `8b8e6589a`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 2.42× |
| Compiling at `-O3` | 2.51× |
| CPU time of parallel builds at `-O0` | 2.43× |
| Elapsed time of parallel builds at `-O0` | 1.46× |
| CPU time of parallel builds at `-O3` | 2.87× |
| Elapsed time of parallel builds at `-O3` | 1.59× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `67b440b29` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.451× | 2.421× | -1.2% |
| Compiling at `-O3` | 2.425× | 2.510× | +3.5% |
| Standard library, CPU s | 31.2 | 30.1 | -3.7% |
| `-O0` nalgebra-0.33.0, CPU s | 1.3 | 1.6 | +23.8% |
| `-O3` nalgebra-0.33.0, CPU s | 1.4 | 1.7 | +20.5% |
| `-O3` cranelift-codegen-0.119.0, CPU s | 15.2 | 9.1 | -39.9% |
| `-O3` eza-0.21.2, CPU s | 3.4 | 2.7 | -20.3% |

36 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`, 20 crates. The speeds are geometric means, in which each crate counts once:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 121.2 | 1.00× | 57.6 | 1.00× |
| rustc, 16 units | 230.3 | 1.92× | 95.7 | 1.69× |
| **rustc, 16 units and the parallel frontend** | **277.7** | **2.43×** | **86.7** | **1.46×** |

At `-O3`, 20 crates. The speeds are geometric means, in which each crate counts once:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 222.9 | 1.00× | 105.5 | 1.00× |
| rustc, 16 units | 567.3 | 2.44× | 187.6 | 1.79× |
| **rustc, 16 units and the parallel frontend** | **617.4** | **2.87×** | **178.9** | **1.59×** |

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.04 | 0.04 | 0.92 | 98 | 169 |
| libc-0.2.172 | 0.10 | 0.22 | 0.43 | 71 | 231 |
| unicode-normalization-0.1.24 | 0.09 | 0.17 | 0.51 | 70 | 238 |
| typenum-1.18.0 | 0.10 | 0.29 | 0.36 | 66 | 217 |
| bitmaps-3.2.1 | 0.08 | 0.21 | 0.40 | 60 | 241 |
| serde-1.0.219 | 0.44 | 1.10 | 0.40 | 108 | 333 |
| serde_derive-1.0.219 | 0.54 | 1.28 | 0.42 | 124 | 325 |
| syn-2.0.101 | 0.34 | 1.02 | 0.33 | 92 | 314 |
| clap_derive-4.5.32 | 0.32 | 0.71 | 0.45 | 124 | 271 |
| html5ever-0.31.0 | 0.19 | 0.36 | 0.53 | 73 | 249 |
| hyper-1.6.0 | 0.27 | 0.70 | 0.39 | 88 | 296 |
| tokio-1.53.1 | 0.88 | 2.78 | 0.32 | 159 | 497 |
| stm32f4-0.15.1 | 0.57 | 1.91 | 0.30 | 128 | 476 |
| nalgebra-0.33.0 | 1.55 | 2.73 | 0.57 | 132 | 488 |
| diesel-2.2.10 | 1.26 | 4.34 | 0.29 | 185 | 681 |
| regex-automata-0.4.8 | 0.63 | 1.96 | 0.32 | 125 | 397 |
| ripgrep-14.1.1 | 0.56 | 1.31 | 0.43 | 176 | 351 |
| image-0.25.6 | 1.06 | 2.83 | 0.37 | 201 | 521 |
| cranelift-codegen-0.119.0 | 2.45 | 6.52 | 0.38 | 365 | 842 |
| eza-0.21.2 | 0.77 | 1.63 | 0.47 | 186 | 450 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.19 | 0.38 | 0.51 | 0.5 | 0.8 |
| serde_derive-1.0.219 | 5 | 0.57 | 1.60 | 0.36 | 1.4 | 2.7 |
| syn-2.0.101 | 4 | 0.24 | 0.44 | 0.54 | 0.8 | 1.6 |
| clap_derive-4.5.32 | 6 | 0.77 | 2.39 | 0.32 | 1.3 | 2.6 |
| html5ever-0.31.0 | 39 | 3.29 | 7.27 | 0.45 | 2.5 | 3.6 |
| hyper-1.6.0 | 31 | 3.00 | 6.80 | 0.44 | 2.1 | 3.9 |
| tokio-1.53.1 | 24 | 2.07 | 4.96 | 0.42 | 2.5 | 5.3 |
| stm32f4-0.15.1 | 23 | 1.69 | 3.96 | 0.43 | 2.3 | 4.7 |
| nalgebra-0.33.0 | 26 | 3.41 | 8.62 | 0.40 | 3.6 | 6.4 |
| diesel-2.2.10 | 16 | 2.88 | 7.32 | 0.39 | 4.2 | 9.4 |
| regex-automata-0.4.8 | 3 | 0.79 | 2.17 | 0.37 | 1.2 | 2.9 |
| ripgrep-14.1.1 | 37 | 5.69 | 12.98 | 0.44 | 3.3 | 5.9 |
| image-0.25.6 | 82 | 11.70 | 26.46 | 0.44 | 6.9 | 11.5 |
| cranelift-codegen-0.119.0 | 26 | 4.29 | 10.29 | 0.42 | 6.3 | 11.2 |
| eza-0.21.2 | 139 | 19.23 | 42.67 | 0.45 | 16.6 | 22.9 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.04 | 0.05 | 0.89 | 98 | 170 |
| libc-0.2.172 | 0.10 | 0.24 | 0.43 | 76 | 230 |
| unicode-normalization-0.1.24 | 0.12 | 0.24 | 0.49 | 76 | 239 |
| typenum-1.18.0 | 0.11 | 0.30 | 0.37 | 68 | 219 |
| bitmaps-3.2.1 | 0.12 | 0.30 | 0.40 | 65 | 241 |
| serde-1.0.219 | 0.59 | 1.31 | 0.45 | 113 | 345 |
| serde_derive-1.0.219 | 2.03 | 5.11 | 0.40 | 130 | 345 |
| syn-2.0.101 | 1.43 | 4.04 | 0.35 | 100 | 324 |
| clap_derive-4.5.32 | 1.26 | 3.32 | 0.38 | 123 | 286 |
| html5ever-0.31.0 | 0.30 | 0.62 | 0.49 | 81 | 260 |
| hyper-1.6.0 | 0.83 | 2.01 | 0.41 | 97 | 323 |
| tokio-1.53.1 | 2.20 | 5.85 | 0.38 | 172 | 513 |
| stm32f4-0.15.1 | 0.59 | 2.03 | 0.29 | 139 | 483 |
| nalgebra-0.33.0 | 1.67 | 3.70 | 0.45 | 142 | 536 |
| diesel-2.2.10 | 1.42 | 4.89 | 0.29 | 194 | 701 |
| regex-automata-0.4.8 | 3.10 | 7.22 | 0.43 | 145 | 437 |
| ripgrep-14.1.1 | 3.19 | 9.94 | 0.32 | 148 | 392 |
| image-0.25.6 | 9.85 | 31.55 | 0.31 | 297 | 684 |
| cranelift-codegen-0.119.0 | 9.13 | 29.43 | 0.31 | 371 | 899 |
| eza-0.21.2 | 2.75 | 7.08 | 0.39 | 171 | 480 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.22 | 0.48 | 0.46 | 0.5 | 0.9 |
| serde_derive-1.0.219 | 5 | 0.57 | 1.65 | 0.35 | 2.9 | 6.6 |
| syn-2.0.101 | 4 | 0.78 | 1.48 | 0.53 | 2.0 | 4.8 |
| clap_derive-4.5.32 | 6 | 0.78 | 2.40 | 0.33 | 2.3 | 5.2 |
| html5ever-0.31.0 | 39 | 3.99 | 8.74 | 0.46 | 2.8 | 4.2 |
| hyper-1.6.0 | 31 | 5.17 | 11.59 | 0.45 | 3.2 | 6.2 |
| tokio-1.53.1 | 24 | 2.76 | 6.68 | 0.41 | 4.1 | 8.6 |
| stm32f4-0.15.1 | 23 | 1.67 | 3.91 | 0.43 | 2.3 | 4.7 |
| nalgebra-0.33.0 | 26 | 4.43 | 11.71 | 0.38 | 3.9 | 8.4 |
| diesel-2.2.10 | 16 | 2.89 | 7.37 | 0.39 | 4.5 | 9.9 |
| regex-automata-0.4.8 | 3 | 2.69 | 6.94 | 0.39 | 4.0 | 8.9 |
| ripgrep-14.1.1 | 37 | 17.03 | 37.06 | 0.46 | 9.1 | 22.1 |
| image-0.25.6 | 82 | 22.53 | 59.39 | 0.38 | 17.3 | 44.3 |
| cranelift-codegen-0.119.0 | 26 | 5.63 | 13.48 | 0.42 | 13.4 | 34.8 |
| eza-0.21.2 | 139 | 30.72 | 71.11 | 0.43 | 31.1 | 46.4 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53243962393) · [Results](results.json)
