# Compiler build and codegen benchmarks: Intel (GitHub)

Measured compiler: [`e0587e98b`](https://github.com/urustc/urustc/commit/e0587e98bfd0134f26d4345c32466593186ebf33) · [CI run](https://github.com/urustc/urustc/actions/runs/51314049146) · [Raw rebuild results](selfhost.json)

Speed is reference CPU time divided by cppgm CPU time; higher is better.

CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz.

Measured compiler: e0587e98bfd0134f26d4345c32466593186ebf33.

GCC: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0.

Clang: Ubuntu clang version 21.1.8 (6ubuntu1).

Build jobs: 4.

| Measure | vs GCC ↑ | vs Clang ↑ |
| --- | ---: | ---: |
| Building cppgm | 4.05× | 3.86× |
| Self-built compiler speed | 1.02× | 1.03× |

Building cppgm compares toolchains compiling the same sources. Self-built compiler speed compares fixed native-built and self-built cppgm binaries rebuilding identical inputs in paired ABBA/BAAB blocks. Every rebuild must produce identical objects and compiler binaries.

### Building the compiler

| Compiler doing the rebuild | CPU seconds |
| --- | ---: |
| GCC | 980.030 |
| Clang | 932.960 |
| GCC-built cppgm | 241.810 |
| Self-built cppgm | 231.050 |

These are the initial bootstrap builds. GCC and Clang are each measured once.

#### Paired self-built compiler measurements

| Block | GCC-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 230.599 | 227.021 | 1.02× |
| 2 | 233.136 | 228.279 | 1.02× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

GCC-built A/A CPU ratio: 1.001. A/A variation limits conclusions about small differences.

#### Paired codegen measurements vs Clang-built compiler

| Block | Clang-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 238.603 | 231.392 | 1.03× |
| 2 | 236.121 | 231.694 | 1.02× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

Clang-built A/A CPU ratio: 1.008. A/A variation limits conclusions about small differences.

[Public program results](report.md) have their own measured revision.
