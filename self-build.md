# Compiler build and codegen benchmarks: AMD EPYC

Measured compiler: [`6a48f5910`](https://github.com/urustc/urustc/commit/6a48f5910f0da77a36c26d3ed7281330942deaf7) · [CI run](https://github.com/urustc/urustc/actions/runs/50585718305) · [Raw rebuild results](selfhost.json)

Speed is reference CPU time divided by cppgm CPU time; higher is better.

CPU: AMD EPYC 7763 64-Core Processor.

Measured compiler: 6a48f5910f0da77a36c26d3ed7281330942deaf7.

GCC: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0.

Clang: Ubuntu clang version 21.1.8 (6ubuntu1).

Build jobs: 4.

| Measure | vs GCC ↑ | vs Clang ↑ |
| --- | ---: | ---: |
| Building cppgm | 3.78× | 4.27× |
| Self-built compiler speed | 1.02× | 1.05× |

Building cppgm compares toolchains compiling the same sources. Self-built compiler speed compares fixed native-built and self-built cppgm binaries rebuilding identical inputs in paired ABBA/BAAB blocks. Every rebuild must produce identical objects and compiler binaries.

### Building the compiler

| Compiler doing the rebuild | CPU seconds |
| --- | ---: |
| GCC | 1,014.460 |
| Clang | 1,145.580 |
| GCC-built cppgm | 268.260 |
| Self-built cppgm | 256.640 |

These are the initial bootstrap builds. GCC and Clang are each measured once.

#### Paired self-built compiler measurements

| Block | GCC-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 259.877 | 253.719 | 1.02× |
| 2 | 258.319 | 252.660 | 1.02× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

GCC-built A/A CPU ratio: 0.997. A/A variation limits conclusions about small differences.

#### Paired codegen measurements vs Clang-built compiler

| Block | Clang-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 263.643 | 252.222 | 1.05× |
| 2 | 265.753 | 254.219 | 1.05× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

Clang-built A/A CPU ratio: 1.005. A/A variation limits conclusions about small differences.

[Public program results](report.md) have their own measured revision.
