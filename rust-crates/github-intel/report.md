# Compiling well-known crates

Measured compiler: urustc at `292905280`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 2.41× |
| Compiling at `-O3` | 2.53× |
| CPU time of parallel builds at `-O0` | 2.42× |
| Elapsed time of parallel builds at `-O0` | 1.44× |
| CPU time of parallel builds at `-O3` | 2.87× |
| Elapsed time of parallel builds at `-O3` | 1.59× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `8b8e6589a` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 2.421× | 2.407× | -0.6% |
| Compiling at `-O3` | 2.510× | 2.532× | +0.9% |
| Standard library, CPU s | 30.1 | 30.3 | +0.6% |
| `-O3` stm32f4-0.15.1, CPU s | 0.6 | 0.7 | +10.6% |
| `-O3` diesel-2.2.10, CPU s | 1.4 | 1.6 | +12.0% |

38 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

## Parallel builds

Clean builds with 4 jobs, which give both the CPU time and the elapsed time. urustc compiles each crate as one unit with several threads. rustc has the 16 codegen units of Cargo’s default release profile, with ThinLTO between them at `-O3`, and in a second setting also a thread of its frontend for each job (`--jobs-frontend`, which is unstable). The speeds above are against the setting that ends first, here in bold.

At `-O0`, 20 crates. The speeds are geometric means, in which each crate counts once:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 119.7 | 1.00× | 57.2 | 1.00× |
| rustc, 16 units | 228.8 | 1.92× | 94.5 | 1.67× |
| **rustc, 16 units and the parallel frontend** | **276.0** | **2.42×** | **86.1** | **1.44×** |

At `-O3`, 20 crates. The speeds are geometric means, in which each crate counts once:

| Compiler | CPU s | urustc’s CPU speed ↑ | Elapsed s | urustc’s elapsed speed ↑ |
| --- | ---: | ---: | ---: | ---: |
| urustc | 228.5 | 1.00× | 108.0 | 1.00× |
| rustc, 16 units | 583.4 | 2.44× | 194.0 | 1.79× |
| **rustc, 16 units and the parallel frontend** | **634.5** | **2.87×** | **184.8** | **1.59×** |

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is the geometric mean over the crates that both build.

## Crates at `-O0`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.04 | 0.04 | 0.87 | 99 | 169 |
| libc-0.2.172 | 0.10 | 0.22 | 0.43 | 71 | 231 |
| unicode-normalization-0.1.24 | 0.09 | 0.18 | 0.52 | 70 | 241 |
| typenum-1.18.0 | 0.10 | 0.27 | 0.37 | 66 | 217 |
| bitmaps-3.2.1 | 0.08 | 0.21 | 0.40 | 60 | 241 |
| serde-1.0.219 | 0.44 | 1.08 | 0.41 | 108 | 333 |
| serde_derive-1.0.219 | 0.54 | 1.26 | 0.43 | 124 | 326 |
| syn-2.0.101 | 0.33 | 0.99 | 0.33 | 92 | 314 |
| clap_derive-4.5.32 | 0.32 | 0.70 | 0.46 | 124 | 273 |
| html5ever-0.31.0 | 0.20 | 0.35 | 0.56 | 73 | 249 |
| hyper-1.6.0 | 0.28 | 0.69 | 0.40 | 88 | 296 |
| tokio-1.53.1 | 0.85 | 2.75 | 0.31 | 158 | 498 |
| stm32f4-0.15.1 | 0.55 | 1.76 | 0.31 | 128 | 476 |
| nalgebra-0.33.0 | 1.52 | 2.64 | 0.58 | 132 | 488 |
| diesel-2.2.10 | 1.20 | 4.20 | 0.29 | 185 | 681 |
| regex-automata-0.4.8 | 0.61 | 1.87 | 0.32 | 125 | 398 |
| ripgrep-14.1.1 | 0.55 | 1.30 | 0.42 | 179 | 351 |
| image-0.25.6 | 1.02 | 2.76 | 0.37 | 201 | 519 |
| cranelift-codegen-0.119.0 | 2.40 | 6.34 | 0.38 | 365 | 831 |
| eza-0.21.2 | 0.78 | 1.67 | 0.47 | 187 | 450 |

## Their dependencies at `-O0`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.19 | 0.38 | 0.51 | 0.5 | 0.8 |
| serde_derive-1.0.219 | 5 | 0.55 | 1.62 | 0.34 | 1.4 | 2.7 |
| syn-2.0.101 | 4 | 0.24 | 0.43 | 0.56 | 0.8 | 1.6 |
| clap_derive-4.5.32 | 6 | 0.75 | 2.34 | 0.32 | 1.3 | 2.5 |
| html5ever-0.31.0 | 39 | 3.32 | 7.21 | 0.46 | 2.5 | 3.6 |
| hyper-1.6.0 | 31 | 2.98 | 6.77 | 0.44 | 2.1 | 3.9 |
| tokio-1.53.1 | 24 | 2.11 | 5.00 | 0.42 | 2.6 | 5.3 |
| stm32f4-0.15.1 | 23 | 1.63 | 3.87 | 0.42 | 2.3 | 4.5 |
| nalgebra-0.33.0 | 26 | 3.27 | 8.34 | 0.39 | 3.5 | 6.1 |
| diesel-2.2.10 | 16 | 2.81 | 7.22 | 0.39 | 4.2 | 9.2 |
| regex-automata-0.4.8 | 3 | 0.76 | 2.03 | 0.38 | 1.1 | 2.9 |
| ripgrep-14.1.1 | 37 | 5.54 | 12.81 | 0.43 | 3.2 | 5.9 |
| image-0.25.6 | 82 | 11.50 | 26.38 | 0.44 | 7.1 | 11.4 |
| cranelift-codegen-0.119.0 | 26 | 4.11 | 10.24 | 0.40 | 6.1 | 10.7 |
| eza-0.21.2 | 139 | 19.06 | 43.38 | 0.44 | 16.6 | 23.3 |

## Crates at `-O3`

| Crate | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (MB) | rustc (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| helloworld | 0.04 | 0.05 | 0.88 | 98 | 170 |
| libc-0.2.172 | 0.10 | 0.25 | 0.40 | 76 | 230 |
| unicode-normalization-0.1.24 | 0.12 | 0.24 | 0.49 | 76 | 239 |
| typenum-1.18.0 | 0.11 | 0.31 | 0.37 | 67 | 219 |
| bitmaps-3.2.1 | 0.12 | 0.30 | 0.39 | 65 | 241 |
| serde-1.0.219 | 0.62 | 1.35 | 0.46 | 113 | 345 |
| serde_derive-1.0.219 | 2.07 | 5.16 | 0.40 | 129 | 345 |
| syn-2.0.101 | 1.44 | 4.09 | 0.35 | 100 | 324 |
| clap_derive-4.5.32 | 1.25 | 3.28 | 0.38 | 123 | 286 |
| html5ever-0.31.0 | 0.30 | 0.61 | 0.48 | 81 | 260 |
| hyper-1.6.0 | 0.83 | 2.04 | 0.41 | 96 | 323 |
| tokio-1.53.1 | 2.25 | 5.98 | 0.38 | 172 | 513 |
| stm32f4-0.15.1 | 0.66 | 2.20 | 0.30 | 139 | 483 |
| nalgebra-0.33.0 | 1.77 | 3.94 | 0.45 | 142 | 536 |
| diesel-2.2.10 | 1.60 | 5.47 | 0.29 | 194 | 701 |
| regex-automata-0.4.8 | 3.26 | 7.88 | 0.41 | 144 | 437 |
| ripgrep-14.1.1 | 3.20 | 10.13 | 0.32 | 147 | 392 |
| image-0.25.6 | 10.04 | 32.61 | 0.31 | 297 | 685 |
| cranelift-codegen-0.119.0 | 9.56 | 31.08 | 0.31 | 371 | 899 |
| eza-0.21.2 | 2.75 | 7.15 | 0.39 | 171 | 480 |

## Their dependencies at `-O3`

The units that both compilers built, one measurement of each in the parallel cold build. The elapsed seconds are those of the whole build. Where the crate fails, urustc’s ends early.

| Crate | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| unicode-normalization-0.1.24 | 2 | 0.23 | 0.48 | 0.49 | 0.6 | 0.9 |
| serde_derive-1.0.219 | 5 | 0.58 | 1.66 | 0.35 | 2.9 | 6.6 |
| syn-2.0.101 | 4 | 0.78 | 1.53 | 0.51 | 2.1 | 4.9 |
| clap_derive-4.5.32 | 6 | 0.77 | 2.43 | 0.32 | 2.3 | 5.2 |
| html5ever-0.31.0 | 39 | 3.91 | 8.51 | 0.46 | 2.8 | 4.1 |
| hyper-1.6.0 | 31 | 5.05 | 11.58 | 0.44 | 3.1 | 6.1 |
| tokio-1.53.1 | 24 | 2.71 | 6.50 | 0.42 | 4.2 | 8.6 |
| stm32f4-0.15.1 | 23 | 1.76 | 4.14 | 0.42 | 2.5 | 5.1 |
| nalgebra-0.33.0 | 26 | 4.77 | 12.28 | 0.39 | 4.0 | 8.9 |
| diesel-2.2.10 | 16 | 3.06 | 7.91 | 0.39 | 4.7 | 10.9 |
| regex-automata-0.4.8 | 3 | 2.77 | 8.25 | 0.34 | 4.2 | 9.2 |
| ripgrep-14.1.1 | 37 | 17.71 | 39.51 | 0.45 | 9.4 | 22.4 |
| image-0.25.6 | 82 | 23.32 | 61.57 | 0.38 | 17.7 | 46.3 |
| cranelift-codegen-0.119.0 | 26 | 5.73 | 13.82 | 0.41 | 13.5 | 35.6 |
| eza-0.21.2 | 139 | 31.61 | 72.19 | 0.44 | 31.9 | 46.7 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53255742887) · [Results](results.json)
