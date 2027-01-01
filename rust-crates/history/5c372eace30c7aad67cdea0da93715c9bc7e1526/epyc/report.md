# Compiling well-known crates

Measured compiler: urustc at `5c372eace`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 2.25× |
| Compiling at `-O3` | 2.40× |
| CPU time of parallel builds at `-O0` | 2.29× |
| Elapsed time of parallel builds at `-O0` | 1.38× |
| CPU time of parallel builds at `-O3` | 2.77× |
| Elapsed time of parallel builds at `-O3` | 1.55× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `f24d6f61b` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.276× | 2.246× | -1.3% |
| Compiling at `-O3` | 2.417× | 2.404× | -0.5% |
| Standard library, CPU s | 43.8 | 44.6 | +1.9% |
| `-O0` libc-0.2.172, CPU s | 0.1 | 0.2 | +19.8% |
| `-O0` nalgebra-0.33.0, CPU s | 2.0 | 2.3 | +18.7% |
| `-O3` libc-0.2.172, CPU s | 0.1 | 0.2 | +10.5% |
| `-O3` stm32f4-0.15.1, CPU s | 0.9 | 1.0 | +10.8% |
| `-O3` nalgebra-0.33.0, CPU s | 2.1 | 2.5 | +19.7% |

35 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`, 20 crates. The speeds are geometric means, in which each crate counts once:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 185.8 | 1.00× | 85.5 | 1.00× |
| rustc, 16 units | 333.7 | 1.83× | 134.3 | 1.59× |
| **rustc, 16 units and the parallel frontend** | **398.7** | **2.29×** | **123.2** | **1.38×** |

At `-O3`, 20 crates. The speeds are geometric means, in which each crate counts once:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 329.6 | 1.00× | 149.0 | 1.00× |
| rustc, 16 units | 799.4 | 2.36× | 262.5 | 1.74× |
| **rustc, 16 units and the parallel frontend** | **867.4** | **2.77×** | **251.3** | **1.55×** |

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.06 | 0.06 | 0.99 | 99 | 169 |
| libc-0.2.172 | 0.16 | 0.39 | 0.42 | 71 | 231 |
| unicode-normalization-0.1.24 | 0.13 | 0.24 | 0.54 | 70 | 240 |
| typenum-1.18.0 | 0.15 | 0.40 | 0.37 | 65 | 217 |
| bitmaps-3.2.1 | 0.14 | 0.30 | 0.46 | 60 | 241 |
| serde-1.0.219 | 0.69 | 1.53 | 0.45 | 108 | 335 |
| serde_derive-1.0.219 | 0.77 | 1.69 | 0.45 | 123 | 326 |
| syn-2.0.101 | 0.48 | 1.36 | 0.35 | 92 | 314 |
| clap_derive-4.5.32 | 0.46 | 0.94 | 0.49 | 124 | 271 |
| html5ever-0.31.0 | 0.28 | 0.47 | 0.60 | 73 | 249 |
| hyper-1.6.0 | 0.40 | 0.92 | 0.44 | 88 | 297 |
| tokio-1.53.1 | 1.25 | 3.51 | 0.36 | 158 | 498 |
| stm32f4-0.15.1 | 0.95 | 2.92 | 0.32 | 128 | 476 |
| nalgebra-0.33.0 | 2.33 | 3.73 | 0.62 | 131 | 487 |
| diesel-2.2.10 | 1.83 | 5.92 | 0.31 | 185 | 681 |
| regex-automata-0.4.8 | 0.89 | 2.44 | 0.36 | 125 | 397 |
| ripgrep-14.1.1 | 0.79 | 1.79 | 0.44 | 178 | 352 |
| image-0.25.6 | 1.42 | 3.81 | 0.37 | 201 | 518 |
| cranelift-codegen-0.119.0 | 3.32 | 8.24 | 0.40 | 365 | 824 |
| eza-0.21.2 | 1.11 | 2.21 | 0.50 | 187 | 450 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.31 | 0.48 | 0.64 | 0.8 | 1.0 |
| serde_derive-1.0.219 | 5 | 0.86 | 2.31 | 0.37 | 2.0 | 3.7 |
| syn-2.0.101 | 4 | 0.35 | 0.62 | 0.56 | 1.2 | 2.2 |
| clap_derive-4.5.32 | 6 | 1.16 | 3.35 | 0.35 | 1.9 | 3.5 |
| html5ever-0.31.0 | 39 | 5.37 | 11.04 | 0.49 | 3.8 | 5.3 |
| hyper-1.6.0 | 31 | 5.05 | 9.77 | 0.52 | 3.4 | 5.2 |
| tokio-1.53.1 | 24 | 3.36 | 7.43 | 0.45 | 3.9 | 7.2 |
| stm32f4-0.15.1 | 23 | 2.60 | 5.68 | 0.46 | 3.5 | 6.8 |
| nalgebra-0.33.0 | 26 | 5.69 | 13.27 | 0.43 | 5.4 | 9.3 |
| diesel-2.2.10 | 16 | 4.28 | 10.54 | 0.41 | 6.2 | 13.0 |
| regex-automata-0.4.8 | 3 | 1.15 | 2.92 | 0.39 | 1.7 | 3.8 |
| ripgrep-14.1.1 | 37 | 9.23 | 19.17 | 0.48 | 5.0 | 8.4 |
| image-0.25.6 | 82 | 18.85 | 39.32 | 0.48 | 10.4 | 16.5 |
| cranelift-codegen-0.119.0 | 26 | 6.63 | 14.41 | 0.46 | 9.2 | 15.2 |
| eza-0.21.2 | 139 | 31.20 | 62.49 | 0.50 | 24.3 | 32.7 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.07 | 0.07 | 1.01 | 98 | 170 |
| libc-0.2.172 | 0.15 | 0.36 | 0.42 | 76 | 230 |
| unicode-normalization-0.1.24 | 0.17 | 0.32 | 0.54 | 76 | 239 |
| typenum-1.18.0 | 0.15 | 0.44 | 0.34 | 68 | 219 |
| bitmaps-3.2.1 | 0.17 | 0.40 | 0.42 | 65 | 241 |
| serde-1.0.219 | 0.86 | 1.78 | 0.49 | 112 | 343 |
| serde_derive-1.0.219 | 2.52 | 6.32 | 0.40 | 129 | 345 |
| syn-2.0.101 | 1.91 | 5.15 | 0.37 | 99 | 324 |
| clap_derive-4.5.32 | 1.59 | 4.01 | 0.40 | 123 | 286 |
| html5ever-0.31.0 | 0.42 | 0.77 | 0.54 | 81 | 260 |
| hyper-1.6.0 | 1.09 | 2.51 | 0.43 | 97 | 323 |
| tokio-1.53.1 | 3.01 | 7.11 | 0.42 | 173 | 513 |
| stm32f4-0.15.1 | 1.05 | 3.27 | 0.32 | 139 | 483 |
| nalgebra-0.33.0 | 2.46 | 5.02 | 0.49 | 142 | 536 |
| diesel-2.2.10 | 2.17 | 7.22 | 0.30 | 194 | 701 |
| regex-automata-0.4.8 | 4.05 | 9.54 | 0.42 | 145 | 437 |
| ripgrep-14.1.1 | 4.03 | 12.38 | 0.33 | 146 | 392 |
| image-0.25.6 | 12.31 | 39.50 | 0.31 | 297 | 685 |
| cranelift-codegen-0.119.0 | 12.07 | 37.98 | 0.32 | 371 | 915 |
| eza-0.21.2 | 3.53 | 8.88 | 0.40 | 171 | 480 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.32 | 0.60 | 0.53 | 0.8 | 1.2 |
| serde_derive-1.0.219 | 5 | 0.85 | 2.33 | 0.36 | 3.7 | 8.3 |
| syn-2.0.101 | 4 | 1.06 | 1.97 | 0.54 | 2.8 | 6.1 |
| clap_derive-4.5.32 | 6 | 1.20 | 3.54 | 0.34 | 3.1 | 6.9 |
| html5ever-0.31.0 | 39 | 6.19 | 12.58 | 0.49 | 4.2 | 6.0 |
| hyper-1.6.0 | 31 | 7.82 | 15.54 | 0.50 | 4.5 | 8.2 |
| tokio-1.53.1 | 24 | 4.24 | 9.36 | 0.45 | 5.8 | 11.0 |
| stm32f4-0.15.1 | 23 | 2.71 | 5.85 | 0.46 | 3.7 | 7.2 |
| nalgebra-0.33.0 | 26 | 7.20 | 17.69 | 0.41 | 6.1 | 12.0 |
| diesel-2.2.10 | 16 | 4.30 | 10.83 | 0.40 | 6.6 | 14.1 |
| regex-automata-0.4.8 | 3 | 3.65 | 9.60 | 0.38 | 5.3 | 11.9 |
| ripgrep-14.1.1 | 37 | 24.95 | 53.35 | 0.47 | 12.9 | 28.4 |
| image-0.25.6 | 82 | 33.43 | 83.52 | 0.40 | 23.5 | 58.6 |
| cranelift-codegen-0.119.0 | 26 | 8.99 | 20.10 | 0.45 | 18.1 | 45.0 |
| eza-0.21.2 | 139 | 48.97 | 103.70 | 0.47 | 45.0 | 65.4 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53194760150) · [Results](results.json)
