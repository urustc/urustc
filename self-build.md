# Compiler build and codegen benchmarks: AMD EPYC

Measured compiler: [`069122bb3`](https://github.com/urustc/urustc/commit/069122bb3d491f470a833522feeac5bc5af0d313) · [CI run](https://github.com/urustc/urustc/actions/runs/49475905390) · [Raw rebuild results](selfhost.json)

Speed is reference CPU time divided by cppgm CPU time; higher is better.

CPU: AMD EPYC 9V74 80-Core Processor.

Measured compiler: 069122bb3d491f470a833522feeac5bc5af0d313.

GCC: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0.

Clang: Ubuntu clang version 21.1.8 (6ubuntu1).

Build jobs: 4.

| Measure | vs GCC ↑ | vs Clang ↑ |
| --- | ---: | ---: |
| Building cppgm | 3.90× | 3.92× |
| Self-built compiler speed | 1.01× | 1.01× |

Building cppgm compares toolchains compiling the same sources. Self-built compiler speed compares fixed native-built and self-built cppgm binaries rebuilding identical inputs in paired ABBA/BAAB blocks. Every rebuild must produce identical objects and compiler binaries.

### Building the compiler

| Compiler doing the rebuild | CPU seconds |
| --- | ---: |
| GCC | 763.580 |
| Clang | 768.040 |
| GCC-built cppgm | 195.950 |
| Self-built cppgm | 192.320 |

These are the initial bootstrap builds. GCC and Clang are each measured once.

#### Paired self-built compiler measurements

| Block | GCC-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 194.342 | 191.935 | 1.01× |
| 2 | 195.958 | 193.357 | 1.01× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

GCC-built A/A CPU ratio: 1.015. A/A variation limits conclusions about small differences.

#### Paired codegen measurements vs Clang-built compiler

| Block | Clang-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 199.548 | 197.186 | 1.01× |
| 2 | 195.094 | 193.814 | 1.01× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

Clang-built A/A CPU ratio: 1.010. A/A variation limits conclusions about small differences.

[Public program results](report.md) have their own measured revision.
