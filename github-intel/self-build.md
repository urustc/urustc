# Compiler build and codegen benchmarks: Intel (GitHub)

Measured compiler: [`e37f23a84`](https://github.com/urustc/urustc/commit/e37f23a84bda9bf303ca9a628720869e79cecc42) · [CI run](https://github.com/urustc/urustc/actions/runs/51965126388) · [Raw rebuild results](selfhost.json)

Speed is reference CPU time divided by cppgm CPU time; higher is better.

CPU: Intel(R) Xeon(R) 6975P-C.

Measured compiler: e37f23a84bda9bf303ca9a628720869e79cecc42.

GCC: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0.

Clang: Ubuntu clang version 21.1.8 (6ubuntu1).

Build jobs: 4.

| Measure | vs GCC ↑ | vs Clang ↑ |
| --- | ---: | ---: |
| Building cppgm | 4.12× | 3.78× |
| Self-built compiler speed | 1.01× | 1.03× |

Building cppgm compares toolchains compiling the same sources. Self-built compiler speed compares fixed native-built and self-built cppgm binaries rebuilding identical inputs in paired ABBA/BAAB blocks. Every rebuild must produce identical objects and compiler binaries.

### Building the compiler

| Compiler doing the rebuild | CPU seconds |
| --- | ---: |
| GCC | 687.280 |
| Clang | 629.690 |
| GCC-built cppgm | 166.650 |
| Self-built cppgm | 162.050 |

These are the initial bootstrap builds. GCC and Clang are each measured once.

#### Paired self-built compiler measurements

| Block | GCC-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 161.612 | 159.985 | 1.01× |
| 2 | 160.071 | 158.870 | 1.01× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

GCC-built A/A CPU ratio: 1.003. A/A variation limits conclusions about small differences.

#### Paired codegen measurements vs Clang-built compiler

| Block | Clang-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 160.355 | 156.878 | 1.02× |
| 2 | 164.981 | 158.489 | 1.04× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

Clang-built A/A CPU ratio: 0.984. A/A variation limits conclusions about small differences.

[Public program results](report.md) have their own measured revision.
