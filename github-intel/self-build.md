# Compiler build and codegen benchmarks: Intel (GitHub)

Measured compiler: [`f66f2a25a`](https://github.com/urustc/urustc/commit/f66f2a25a0f239d3be4e85bf7c66a3b4530133f1) · [CI run](https://github.com/urustc/urustc/actions/runs/50464197108) · [Raw rebuild results](selfhost.json)

Speed is reference CPU time divided by cppgm CPU time; higher is better.

CPU: INTEL(R) XEON(R) PLATINUM 8573C.

Measured compiler: f66f2a25a0f239d3be4e85bf7c66a3b4530133f1.

GCC: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0.

Clang: Ubuntu clang version 21.1.8 (6ubuntu1).

Build jobs: 4.

| Measure | vs GCC ↑ | vs Clang ↑ |
| --- | ---: | ---: |
| Building cppgm | 4.13× | 3.76× |
| Self-built compiler speed | 1.00× | 1.02× |

Building cppgm compares toolchains compiling the same sources. Self-built compiler speed compares fixed native-built and self-built cppgm binaries rebuilding identical inputs in paired ABBA/BAAB blocks. Every rebuild must produce identical objects and compiler binaries.

### Building the compiler

| Compiler doing the rebuild | CPU seconds |
| --- | ---: |
| GCC | 924.370 |
| Clang | 841.680 |
| GCC-built cppgm | 223.720 |
| Self-built cppgm | 225.180 |

These are the initial bootstrap builds. GCC and Clang are each measured once.

#### Paired self-built compiler measurements

| Block | GCC-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 224.483 | 223.489 | 1.00× |
| 2 | 219.934 | 221.283 | 0.99× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

GCC-built A/A CPU ratio: 1.009. A/A variation limits conclusions about small differences.

#### Paired codegen measurements vs Clang-built compiler

| Block | Clang-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 226.602 | 223.294 | 1.01× |
| 2 | 226.470 | 222.761 | 1.02× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

Clang-built A/A CPU ratio: 1.010. A/A variation limits conclusions about small differences.

[Public program results](report.md) have their own measured revision.
