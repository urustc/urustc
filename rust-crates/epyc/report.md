# Compiling well-known crates

Measured compiler: urustc at `034885230`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 2.42× |
| Compiling at `-O3` | 2.50× |
| CPU time of parallel builds at `-O0` | 2.25× |
| Elapsed time of parallel builds at `-O0` | 1.43× |
| CPU time of parallel builds at `-O3` | 2.71× |
| Elapsed time of parallel builds at `-O3` | 1.55× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `4a37bb15d` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.521× | 2.422× | -3.9% |
| Compiling at `-O3` | 2.585× | 2.496× | -3.5% |
| Standard library, CPU s | 33.4 | 30.7 | -8.0% |
| `-O0` helloworld, CPU s | 0.0 | 0.0 | -13.3% |
| `-O0` libc-0.2.172, CPU s | 0.1 | 0.1 | -28.1% |
| `-O0` unicode-normalization-0.1.24, CPU s | 0.1 | 0.1 | -12.7% |
| `-O0` typenum-1.18.0, CPU s | 0.1 | 0.1 | -18.1% |
| `-O0` bitmaps-3.2.1, CPU s | 0.1 | 0.1 | -22.0% |
| `-O0` serde-1.0.219, CPU s | 0.5 | 0.4 | -21.6% |
| `-O0` serde_derive-1.0.219, CPU s | 0.6 | 0.5 | -22.9% |
| `-O0` syn-2.0.101, CPU s | 0.4 | 0.3 | -23.2% |
| `-O0` clap_derive-4.5.32, CPU s | 0.3 | 0.3 | -18.2% |
| `-O0` html5ever-0.31.0, CPU s | 0.2 | 0.2 | -17.3% |
| `-O0` hyper-1.6.0, CPU s | 0.3 | 0.2 | -23.1% |
| `-O0` tokio-1.53.1, CPU s | 1.0 | 0.7 | -28.0% |
| `-O0` stm32f4-0.15.1, CPU s | 0.7 | 0.5 | -29.1% |
| `-O0` diesel-2.2.10, CPU s | 1.5 | 1.2 | -19.8% |
| `-O0` regex-automata-0.4.8, CPU s | 0.7 | 0.6 | -21.0% |
| `-O0` ripgrep-14.1.1, CPU s | 0.7 | 0.5 | -21.3% |
| `-O0` image-0.25.6, CPU s | 1.1 | 0.9 | -14.9% |
| `-O0` cranelift-codegen-0.119.0, CPU s | 2.7 | 2.2 | -16.7% |
| `-O0` eza-0.21.2, CPU s | 0.8 | 0.7 | -18.8% |
| `-O3` libc-0.2.172, CPU s | 0.1 | 0.1 | -19.3% |
| `-O3` unicode-normalization-0.1.24, CPU s | 0.1 | 0.1 | -14.0% |
| `-O3` typenum-1.18.0, CPU s | 0.1 | 0.1 | -15.6% |
| `-O3` bitmaps-3.2.1, CPU s | 0.1 | 0.1 | -13.5% |
| `-O3` serde-1.0.219, CPU s | 0.6 | 0.5 | -23.7% |
| `-O3` serde_derive-1.0.219, CPU s | 1.9 | 1.7 | -14.3% |
| `-O3` syn-2.0.101, CPU s | 1.4 | 1.2 | -16.1% |
| `-O3` clap_derive-4.5.32, CPU s | 1.2 | 1.0 | -17.3% |
| `-O3` html5ever-0.31.0, CPU s | 0.3 | 0.3 | -19.2% |
| `-O3` hyper-1.6.0, CPU s | 0.9 | 0.7 | -17.2% |
| `-O3` tokio-1.53.1, CPU s | 2.6 | 1.9 | -24.8% |
| `-O3` stm32f4-0.15.1, CPU s | 0.8 | 0.6 | -29.1% |
| `-O3` diesel-2.2.10, CPU s | 1.8 | 1.3 | -26.8% |
| `-O3` regex-automata-0.4.8, CPU s | 3.3 | 2.7 | -19.2% |
| `-O3` ripgrep-14.1.1, CPU s | 3.2 | 2.7 | -14.2% |
| `-O3` cranelift-codegen-0.119.0, CPU s | 18.3 | 8.6 | -53.1% |
| `-O3` eza-0.21.2, CPU s | 3.6 | 2.4 | -33.8% |

4 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`, 20 crates. The speeds are geometric means, in which each crate counts once:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 118.5 | 1.00× | 55.3 | 1.00× |
| rustc, 16 units | 217.8 | 1.89× | 90.4 | 1.68× |
| **rustc, 16 units and the parallel frontend** | **251.4** | **2.25×** | **80.6** | **1.43×** |

At `-O3`, 20 crates. The speeds are geometric means, in which each crate counts once:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 210.9 | 1.00× | 98.1 | 1.00× |
| rustc, 16 units | 520.0 | 2.36× | 172.7 | 1.75× |
| **rustc, 16 units and the parallel frontend** | **573.2** | **2.71×** | **167.5** | **1.55×** |

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.04 | 0.05 | 0.89 | 98 | 169 |
| libc-0.2.172 | 0.09 | 0.21 | 0.40 | 72 | 231 |
| unicode-normalization-0.1.24 | 0.09 | 0.16 | 0.52 | 70 | 240 |
| typenum-1.18.0 | 0.10 | 0.31 | 0.33 | 65 | 217 |
| bitmaps-3.2.1 | 0.08 | 0.19 | 0.41 | 61 | 241 |
| serde-1.0.219 | 0.40 | 0.95 | 0.42 | 108 | 333 |
| serde_derive-1.0.219 | 0.46 | 1.06 | 0.43 | 124 | 326 |
| syn-2.0.101 | 0.29 | 0.87 | 0.33 | 92 | 314 |
| clap_derive-4.5.32 | 0.28 | 0.61 | 0.46 | 124 | 270 |
| html5ever-0.31.0 | 0.17 | 0.31 | 0.54 | 73 | 250 |
| hyper-1.6.0 | 0.24 | 0.66 | 0.37 | 88 | 297 |
| tokio-1.53.1 | 0.73 | 2.35 | 0.31 | 158 | 497 |
| stm32f4-0.15.1 | 0.51 | 1.82 | 0.28 | 127 | 476 |
| nalgebra-0.33.0 | 1.42 | 2.60 | 0.54 | 131 | 488 |
| diesel-2.2.10 | 1.17 | 3.85 | 0.30 | 185 | 681 |
| regex-automata-0.4.8 | 0.58 | 1.74 | 0.33 | 125 | 398 |
| ripgrep-14.1.1 | 0.53 | 1.19 | 0.44 | 178 | 351 |
| image-0.25.6 | 0.93 | 2.47 | 0.38 | 202 | 518 |
| cranelift-codegen-0.119.0 | 2.21 | 5.80 | 0.38 | 365 | 840 |
| eza-0.21.2 | 0.68 | 1.39 | 0.49 | 188 | 450 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.17 | 0.33 | 0.52 | 0.5 | 0.7 |
| serde_derive-1.0.219 | 5 | 0.49 | 1.44 | 0.34 | 1.2 | 2.4 |
| syn-2.0.101 | 4 | 0.26 | 0.40 | 0.64 | 0.8 | 1.5 |
| clap_derive-4.5.32 | 6 | 0.68 | 2.06 | 0.33 | 1.2 | 2.3 |
| html5ever-0.31.0 | 39 | 3.22 | 6.67 | 0.48 | 2.4 | 3.4 |
| hyper-1.6.0 | 31 | 3.01 | 6.48 | 0.46 | 2.0 | 3.7 |
| tokio-1.53.1 | 24 | 2.02 | 4.80 | 0.42 | 2.4 | 4.8 |
| stm32f4-0.15.1 | 23 | 1.59 | 3.38 | 0.47 | 2.1 | 4.3 |
| nalgebra-0.33.0 | 26 | 3.29 | 7.89 | 0.42 | 3.3 | 5.9 |
| diesel-2.2.10 | 16 | 2.64 | 6.49 | 0.41 | 4.0 | 8.6 |
| regex-automata-0.4.8 | 3 | 0.72 | 1.98 | 0.36 | 1.1 | 2.7 |
| ripgrep-14.1.1 | 37 | 5.58 | 12.39 | 0.45 | 3.2 | 5.7 |
| image-0.25.6 | 82 | 11.31 | 26.63 | 0.42 | 6.6 | 11.4 |
| cranelift-codegen-0.119.0 | 26 | 4.12 | 9.20 | 0.45 | 5.9 | 10.0 |
| eza-0.21.2 | 139 | 19.19 | 40.15 | 0.48 | 16.7 | 22.2 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.04 | 0.05 | 0.95 | 99 | 170 |
| libc-0.2.172 | 0.09 | 0.22 | 0.40 | 76 | 230 |
| unicode-normalization-0.1.24 | 0.11 | 0.20 | 0.53 | 76 | 239 |
| typenum-1.18.0 | 0.10 | 0.26 | 0.39 | 67 | 219 |
| bitmaps-3.2.1 | 0.10 | 0.25 | 0.41 | 68 | 241 |
| serde-1.0.219 | 0.46 | 1.08 | 0.43 | 112 | 343 |
| serde_derive-1.0.219 | 1.66 | 4.19 | 0.39 | 129 | 345 |
| syn-2.0.101 | 1.19 | 3.40 | 0.35 | 100 | 324 |
| clap_derive-4.5.32 | 1.01 | 2.60 | 0.39 | 123 | 286 |
| html5ever-0.31.0 | 0.26 | 0.49 | 0.52 | 81 | 260 |
| hyper-1.6.0 | 0.73 | 1.72 | 0.42 | 96 | 323 |
| tokio-1.53.1 | 1.93 | 4.94 | 0.39 | 172 | 513 |
| stm32f4-0.15.1 | 0.58 | 2.01 | 0.29 | 139 | 483 |
| nalgebra-0.33.0 | 1.43 | 3.22 | 0.45 | 141 | 536 |
| diesel-2.2.10 | 1.29 | 4.36 | 0.30 | 194 | 701 |
| regex-automata-0.4.8 | 2.68 | 6.47 | 0.41 | 145 | 437 |
| ripgrep-14.1.1 | 2.73 | 8.26 | 0.33 | 147 | 392 |
| image-0.25.6 | 9.17 | 31.52 | 0.29 | 297 | 684 |
| cranelift-codegen-0.119.0 | 8.58 | 28.09 | 0.31 | 371 | 899 |
| eza-0.21.2 | 2.36 | 6.21 | 0.38 | 171 | 480 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.19 | 0.39 | 0.49 | 0.5 | 0.8 |
| serde_derive-1.0.219 | 5 | 0.48 | 1.40 | 0.34 | 2.4 | 5.5 |
| syn-2.0.101 | 4 | 0.67 | 1.22 | 0.55 | 1.8 | 4.2 |
| clap_derive-4.5.32 | 6 | 0.67 | 2.15 | 0.31 | 1.9 | 4.4 |
| html5ever-0.31.0 | 39 | 3.72 | 7.71 | 0.48 | 2.6 | 3.8 |
| hyper-1.6.0 | 31 | 4.52 | 10.01 | 0.45 | 2.9 | 5.3 |
| tokio-1.53.1 | 24 | 2.58 | 5.84 | 0.44 | 3.7 | 7.7 |
| stm32f4-0.15.1 | 23 | 1.64 | 3.61 | 0.45 | 2.3 | 4.6 |
| nalgebra-0.33.0 | 26 | 4.16 | 10.74 | 0.39 | 3.6 | 7.5 |
| diesel-2.2.10 | 16 | 2.61 | 6.66 | 0.39 | 4.1 | 9.0 |
| regex-automata-0.4.8 | 3 | 2.30 | 6.38 | 0.36 | 3.5 | 8.3 |
| ripgrep-14.1.1 | 37 | 15.32 | 33.26 | 0.46 | 8.2 | 18.7 |
| image-0.25.6 | 82 | 21.00 | 54.90 | 0.38 | 15.8 | 41.0 |
| cranelift-codegen-0.119.0 | 26 | 5.90 | 14.02 | 0.42 | 13.1 | 32.9 |
| eza-0.21.2 | 139 | 30.06 | 64.92 | 0.46 | 29.8 | 43.1 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53267618561) · [Results](results.json)
