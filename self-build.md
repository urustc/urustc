# Compiler build and codegen benchmarks: AMD EPYC

Measured compiler: [`2e7dce15e`](https://github.com/urustc/urustc/commit/2e7dce15e3a4d46179119d5de6fefdd3a8e6dd1f) · [CI run](https://github.com/urustc/urustc/actions/runs/51576787642) · [Raw rebuild results](selfhost.json)

Speed is reference CPU time divided by cppgm CPU time; higher is better.

CPU: AMD EPYC 9V45 96-Core Processor.

Measured compiler: 2e7dce15e3a4d46179119d5de6fefdd3a8e6dd1f.

GCC: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0.

Clang: Ubuntu clang version 21.1.8 (6ubuntu1).

Build jobs: 4.

| Measure | vs GCC ↑ | vs Clang ↑ |
| --- | ---: | ---: |
| Building cppgm | 3.87× | 3.62× |
| Self-built compiler speed | 1.01× | 1.02× |

Building cppgm compares toolchains compiling the same sources. Self-built compiler speed compares fixed native-built and self-built cppgm binaries rebuilding identical inputs in paired ABBA/BAAB blocks. Every rebuild must produce identical objects and compiler binaries.

### Building the compiler

| Compiler doing the rebuild | CPU seconds |
| --- | ---: |
| GCC | 548.690 |
| Clang | 512.720 |
| GCC-built cppgm | 141.790 |
| Self-built cppgm | 139.260 |

These are the initial bootstrap builds. GCC and Clang are each measured once.

#### Paired self-built compiler measurements

| Block | GCC-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 139.241 | 138.289 | 1.01× |
| 2 | 139.569 | 138.509 | 1.01× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

GCC-built A/A CPU ratio: 1.000. A/A variation limits conclusions about small differences.

#### Paired codegen measurements vs Clang-built compiler

| Block | Clang-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 141.185 | 138.376 | 1.02× |
| 2 | 141.214 | 138.784 | 1.02× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

Clang-built A/A CPU ratio: 0.999. A/A variation limits conclusions about small differences.

[Public program results](report.md) have their own measured revision.
