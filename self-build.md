# Compiler build and codegen benchmarks: AMD EPYC

Measured compiler: [`034885230`](https://github.com/urustc/urustc/commit/0348852301b82bcf248203ae0fa399e240973fb2) · [CI run](https://github.com/urustc/urustc/actions/runs/53267618561) · [Raw rebuild results](selfhost.json)

Speed is reference CPU time divided by cppgm CPU time; higher is better.

CPU: AMD EPYC 9V74 80-Core Processor.

Measured compiler: 0348852301b82bcf248203ae0fa399e240973fb2.

GCC: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0.

Clang: Ubuntu clang version 21.1.8 (6ubuntu1).

Build jobs: 4.

| Measure | vs GCC ↑ | vs Clang ↑ |
| --- | ---: | ---: |
| Building cppgm | 3.86× | 4.01× |
| Self-built compiler speed | 1.02× | 1.02× |

Building cppgm compares toolchains compiling the same sources. Self-built compiler speed compares fixed native-built and self-built cppgm binaries rebuilding identical inputs in paired ABBA/BAAB blocks. Every rebuild must produce identical objects and compiler binaries.

### Building the compiler

| Compiler doing the rebuild | CPU seconds |
| --- | ---: |
| GCC | 764.260 |
| Clang | 793.670 |
| GCC-built cppgm | 198.140 |
| Self-built cppgm | 195.280 |

These are the initial bootstrap builds. GCC and Clang are each measured once.

#### Paired self-built compiler measurements

| Block | GCC-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 198.785 | 195.935 | 1.01× |
| 2 | 199.928 | 196.117 | 1.02× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

GCC-built A/A CPU ratio: 1.000. A/A variation limits conclusions about small differences.

#### Paired codegen measurements vs Clang-built compiler

| Block | Clang-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 202.354 | 197.808 | 1.02× |
| 2 | 202.502 | 197.561 | 1.03× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

Clang-built A/A CPU ratio: 1.006. A/A variation limits conclusions about small differences.

[Public program results](report.md) have their own measured revision.
