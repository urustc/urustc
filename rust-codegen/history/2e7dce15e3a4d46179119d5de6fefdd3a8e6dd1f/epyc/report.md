# Rust code generation against rustc

Measured compiler: urustc at `2e7dce15e`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 1.

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 0.64× |
| Generated code at `-O0` | 0.71× |
| Compiling at `-O3` | 0.89× |
| Generated code at `-O3` | 0.96× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means, without `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.7 | 0.6 | 1.10 | 0.3 | 0.3 | 1.12 |
| control | 547.5 | 438.6 | 1.25 | 5,300.4 | 4,100.3 | 1.29 |
| scan | 876.6 | 146.1 | 6.00 | 3,879.2 | 2,099.5 | 1.85 |
| empty | 1,025.4 | 347.2 | 2.95 | 7,072.3 | 3,690.7 | 1.92 |
| rows | 171.7 | 59.4 | 2.89 | 1,422.3 | 866.8 | 1.64 |
| tree | 408.7 | 154.5 | 2.65 | 2,589.5 | 1,573.5 | 1.65 |
| lookup | 605.9 | 291.9 | 2.08 | 6,274.6 | 3,332.4 | 1.88 |
| active | 450.4 | 267.1 | 1.69 | 5,391.4 | 3,369.8 | 1.60 |
| snapshot | 69.6 | 50.1 | 1.39 | 2,429.1 | 2,326.4 | 1.04 |
| hash | 54.7 | 138.2 | 0.40 | 826.2 | 1,615.4 | 0.51 |
| undo | 32.5 | 26.1 | 1.24 | 1,112.4 | 255.6 | 4.35 |
| journal | 32.6 | 28.0 | 1.17 | 1,342.5 | 285.8 | 4.70 |
| journal-call | 33.0 | 28.7 | 1.15 | 1,343.3 | 286.6 | 4.69 |
| table | 0.9 | 0.7 | 1.20 | 0.7 | 0.5 | 1.46 |
| lowering-lookup | 107.2 | 298.0 | 0.36 | 820.7 | 1,329.0 | 0.62 |
| lowering-insert | 34.2 | 118.0 | 0.29 | 317.9 | 712.5 | 0.45 |
| lowering-contains | 49.1 | 52.6 | 0.93 | 288.7 | 501.4 | 0.58 |
| lowering-words | 36.3 | 13.6 | 2.67 | 270.2 | 172.1 | 1.57 |
| lowering-tree | 18.5 | 9.7 | 1.91 | 141.0 | 86.9 | 1.62 |
| lowering-vectors | 35.1 | 33.8 | 1.04 | 271.6 | 242.2 | 1.12 |
| lowering-library | 16.5 | 7.5 | 2.19 | 101.4 | 67.3 | 1.51 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 25.0 | 30.2 | 0.83 | - | - | - |
| minimal | 141.6 | 53.4 | 2.65 | 175.8 | 334.4 | 0.53 |
| bench | 201.4 | 140.8 | 1.43 | 303.5 | 425.1 | 0.71 |
| journal | 160.0 | 79.0 | 2.03 | 209.0 | 352.4 | 0.59 |
| journal-call | 154.1 | 77.6 | 1.99 | 209.0 | 352.5 | 0.59 |
| table | 156.1 | 96.9 | 1.61 | 188.9 | 345.8 | 0.55 |
| lowering | 222.0 | 190.4 | 1.17 | 376.7 | 484.3 | 0.78 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.7 | 0.6 | 1.08 | 0.3 | 0.3 | 1.12 |
| control | 110.2 | 110.2 | 1.00 | 375.4 | 350.3 | 1.07 |
| scan | 13.7 | 14.0 | 0.98 | 193.6 | 195.9 | 0.99 |
| empty | 18.5 | 20.3 | 0.91 | 376.4 | 324.5 | 1.16 |
| rows | 27.1 | 25.2 | 1.07 | 455.4 | 444.0 | 1.03 |
| tree | 52.4 | 49.2 | 1.07 | 797.8 | 783.3 | 1.02 |
| lookup | 25.3 | 28.3 | 0.89 | 439.7 | 429.2 | 1.02 |
| active | 22.3 | 25.5 | 0.88 | 427.5 | 465.4 | 0.92 |
| snapshot | 41.8 | 41.4 | 1.01 | 2,247.9 | 2,244.5 | 1.00 |
| hash | 26.8 | 16.9 | 1.59 | 540.8 | 327.8 | 1.65 |
| undo | 19.3 | 16.3 | 1.18 | 166.4 | 160.1 | 1.04 |
| journal | 17.1 | 14.5 | 1.18 | 160.3 | 161.2 | 0.99 |
| journal-call | 17.4 | 14.4 | 1.21 | 161.1 | 160.6 | 1.00 |
| table | 0.8 | 0.7 | 1.09 | 0.4 | 0.3 | 1.11 |
| lowering-lookup | 34.1 | 33.2 | 1.03 | 132.0 | 122.1 | 1.08 |
| lowering-insert | 13.9 | 12.9 | 1.08 | 101.1 | 87.9 | 1.15 |
| lowering-contains | 5.4 | 6.6 | 0.82 | 90.0 | 100.9 | 0.89 |
| lowering-words | 2.7 | 2.3 | 1.18 | 37.2 | 33.8 | 1.10 |
| lowering-tree | 4.0 | 5.4 | 0.73 | 33.5 | 37.8 | 0.89 |
| lowering-vectors | 6.3 | 5.8 | 1.10 | 50.7 | 46.2 | 1.10 |
| lowering-library | 3.3 | 3.1 | 1.07 | 23.3 | 22.8 | 1.02 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 26.9 | 29.8 | 0.90 | - | - | - |
| minimal | 137.7 | 55.2 | 2.49 | 175.2 | 334.0 | 0.52 |
| bench | 271.2 | 454.6 | 0.60 | 217.5 | 364.2 | 0.60 |
| journal | 177.2 | 121.4 | 1.46 | 186.4 | 340.7 | 0.55 |
| journal-call | 172.1 | 121.8 | 1.41 | 186.5 | 340.8 | 0.55 |
| table | 154.9 | 102.4 | 1.51 | 186.0 | 344.8 | 0.54 |
| lowering | 379.8 | 702.2 | 0.54 | 246.4 | 384.8 | 0.64 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51576787642) · [Results](results.json)
