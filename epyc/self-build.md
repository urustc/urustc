# Compiler build and codegen benchmarks: AMD EPYC

Measured compiler: [`8b8e6589a`](https://github.com/urustc/urustc/commit/8b8e6589a3fe8eaead29fdce0417304328537a32) · [CI run](https://github.com/urustc/urustc/actions/runs/53243962393) · [Raw rebuild results](selfhost.json)

Speed is reference CPU time divided by cppgm CPU time; higher is better.

CPU: AMD EPYC 9V74 80-Core Processor.

Measured compiler: 8b8e6589a3fe8eaead29fdce0417304328537a32.

GCC: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0.

Clang: Ubuntu clang version 21.1.8 (6ubuntu1).

Build jobs: 4.

| Measure | vs GCC ↑ | vs Clang ↑ |
| --- | ---: | ---: |
| Building cppgm | 3.79× | 3.82× |
| Self-built compiler speed | 1.02× | 1.03× |

Building cppgm compares toolchains compiling the same sources. Self-built compiler speed compares fixed native-built and self-built cppgm binaries rebuilding identical inputs in paired ABBA/BAAB blocks. Every rebuild must produce identical objects and compiler binaries.

### Building the compiler

| Compiler doing the rebuild | CPU seconds |
| --- | ---: |
| GCC | 930.660 |
| Clang | 937.540 |
| GCC-built cppgm | 245.430 |
| Self-built cppgm | 234.800 |

These are the initial bootstrap builds. GCC and Clang are each measured once.

#### Paired self-built compiler measurements

| Block | GCC-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 240.909 | 235.619 | 1.02× |
| 2 | 238.802 | 235.229 | 1.02× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

GCC-built A/A CPU ratio: 0.997. A/A variation limits conclusions about small differences.

#### Paired codegen measurements vs Clang-built compiler

| Block | Clang-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 245.263 | 239.725 | 1.02× |
| 2 | 244.907 | 237.974 | 1.03× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

Clang-built A/A CPU ratio: 1.007. A/A variation limits conclusions about small differences.

[Public program results](report.md) have their own measured revision.
