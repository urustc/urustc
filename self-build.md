# Compiler build and codegen benchmarks: AMD EPYC

Measured compiler: [`26ca4594d`](https://github.com/urustc/urustc/commit/26ca4594d6efae92be6e21481565455eae8d265a) · [CI run](https://github.com/urustc/urustc/actions/runs/50725813871) · [Raw rebuild results](selfhost.json)

Speed is reference CPU time divided by cppgm CPU time; higher is better.

CPU: AMD EPYC 7763 64-Core Processor.

Measured compiler: 26ca4594d6efae92be6e21481565455eae8d265a.

GCC: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0.

Clang: Ubuntu clang version 21.1.8 (6ubuntu1).

Build jobs: 4.

| Measure | vs GCC ↑ | vs Clang ↑ |
| --- | ---: | ---: |
| Building cppgm | 3.75× | 4.22× |
| Self-built compiler speed | 1.03× | 1.04× |

Building cppgm compares toolchains compiling the same sources. Self-built compiler speed compares fixed native-built and self-built cppgm binaries rebuilding identical inputs in paired ABBA/BAAB blocks. Every rebuild must produce identical objects and compiler binaries.

### Building the compiler

| Compiler doing the rebuild | CPU seconds |
| --- | ---: |
| GCC | 1,033.100 |
| Clang | 1,163.970 |
| GCC-built cppgm | 275.590 |
| Self-built cppgm | 260.490 |

These are the initial bootstrap builds. GCC and Clang are each measured once.

#### Paired self-built compiler measurements

| Block | GCC-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 268.805 | 260.271 | 1.03× |
| 2 | 259.217 | 253.185 | 1.02× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

GCC-built A/A CPU ratio: 0.993. A/A variation limits conclusions about small differences.

#### Paired codegen measurements vs Clang-built compiler

| Block | Clang-built cppgm (s) | Self-built cppgm (s) | Self-built speed ↑ |
| ---: | ---: | ---: | ---: |
| 1 | 265.303 | 254.005 | 1.04× |
| 2 | 264.654 | 253.483 | 1.04× |

Each block averages its two observations per compiler. The badge uses the median block ratio; calibration and every observation are retained in the raw results.

Clang-built A/A CPU ratio: 0.996. A/A variation limits conclusions about small differences.

[Public program results](report.md) have their own measured revision.
