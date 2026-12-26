# Rust code generation against rustc

Measured compiler: urustc at `673fb43de`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 1.

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 0.65× |
| Generated code at `-O0` | 0.71× |
| Compiling at `-O3` | 0.86× |
| Generated code at `-O3` | 0.97× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `2e7dce15e` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 0.636× | 0.646× | +1.5% |
| Generated code at `-O0` | 0.713× | 0.712× | -0.2% |
| Compiling at `-O3` | 0.890× | 0.855× | -3.9% |
| Generated code at `-O3` | 0.964× | 0.966× | +0.1% |
| Standard library, CPU s | 26.5 | 27.6 | +4.1% |
| `-O0` text minimal, bytes | 175,831.0 | 172,155.0 | -2.1% |
| `-O3` text minimal, bytes | 175,167.0 | 171,419.0 | -2.1% |
| `-O3` text table, bytes | 185,951.0 | 182,203.0 | -2.0% |

51 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means, without `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.7 | 0.7 | 1.11 | 0.3 | 0.3 | 1.12 |
| control | 548.2 | 438.2 | 1.25 | 5,300.3 | 4,100.3 | 1.29 |
| scan | 876.6 | 146.2 | 6.00 | 3,879.2 | 2,099.5 | 1.85 |
| empty | 1,025.4 | 347.4 | 2.95 | 7,072.3 | 3,690.7 | 1.92 |
| rows | 170.5 | 59.4 | 2.87 | 1,422.3 | 866.8 | 1.64 |
| tree | 411.7 | 153.4 | 2.68 | 2,589.5 | 1,573.5 | 1.65 |
| lookup | 606.7 | 292.1 | 2.08 | 6,274.6 | 3,332.4 | 1.88 |
| active | 479.6 | 267.1 | 1.80 | 5,391.4 | 3,369.8 | 1.60 |
| snapshot | 69.6 | 50.4 | 1.38 | 2,429.1 | 2,326.4 | 1.04 |
| hash | 54.8 | 138.5 | 0.40 | 826.9 | 1,615.4 | 0.51 |
| undo | 32.7 | 26.8 | 1.22 | 1,112.4 | 255.6 | 4.35 |
| journal | 32.9 | 27.7 | 1.19 | 1,342.5 | 285.8 | 4.70 |
| journal-call | 33.5 | 28.6 | 1.17 | 1,343.3 | 286.6 | 4.69 |
| table | 0.9 | 0.7 | 1.19 | 0.7 | 0.5 | 1.45 |
| lowering-lookup | 107.5 | 300.6 | 0.36 | 820.7 | 1,329.0 | 0.62 |
| lowering-insert | 34.0 | 120.4 | 0.28 | 317.9 | 712.6 | 0.45 |
| lowering-contains | 49.2 | 51.9 | 0.95 | 288.7 | 501.4 | 0.58 |
| lowering-words | 36.4 | 13.6 | 2.68 | 270.2 | 172.1 | 1.57 |
| lowering-tree | 18.3 | 9.6 | 1.91 | 141.0 | 86.9 | 1.62 |
| lowering-vectors | 35.0 | 33.9 | 1.03 | 271.6 | 242.2 | 1.12 |
| lowering-library | 16.2 | 7.6 | 2.14 | 101.4 | 67.3 | 1.51 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 25.2 | 31.1 | 0.81 | - | - | - |
| minimal | 143.9 | 54.2 | 2.66 | 172.2 | 334.4 | 0.51 |
| bench | 197.1 | 141.0 | 1.40 | 300.3 | 425.1 | 0.71 |
| journal | 152.2 | 77.8 | 1.96 | 205.3 | 352.4 | 0.58 |
| journal-call | 153.1 | 77.7 | 1.97 | 205.3 | 352.5 | 0.58 |
| table | 152.8 | 97.1 | 1.57 | 185.2 | 345.8 | 0.54 |
| lowering | 219.5 | 187.8 | 1.17 | 373.2 | 484.3 | 0.77 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.7 | 0.6 | 1.08 | 0.3 | 0.3 | 1.12 |
| control | 110.3 | 110.2 | 1.00 | 375.4 | 350.3 | 1.07 |
| scan | 13.6 | 13.9 | 0.98 | 193.6 | 195.9 | 0.99 |
| empty | 18.4 | 20.1 | 0.92 | 376.4 | 324.5 | 1.16 |
| rows | 27.0 | 25.2 | 1.07 | 455.4 | 444.0 | 1.03 |
| tree | 51.7 | 49.3 | 1.05 | 797.8 | 783.3 | 1.02 |
| lookup | 25.3 | 28.5 | 0.89 | 439.7 | 429.2 | 1.02 |
| active | 22.4 | 25.6 | 0.88 | 427.5 | 465.4 | 0.92 |
| snapshot | 41.9 | 41.7 | 1.00 | 2,247.9 | 2,244.5 | 1.00 |
| hash | 26.9 | 17.0 | 1.59 | 540.8 | 327.8 | 1.65 |
| undo | 19.4 | 16.6 | 1.17 | 166.4 | 160.1 | 1.04 |
| journal | 17.2 | 14.4 | 1.20 | 160.3 | 161.2 | 0.99 |
| journal-call | 17.7 | 14.4 | 1.22 | 161.1 | 160.6 | 1.00 |
| table | 0.8 | 0.7 | 1.09 | 0.4 | 0.3 | 1.10 |
| lowering-lookup | 33.6 | 33.4 | 1.01 | 132.0 | 122.1 | 1.08 |
| lowering-insert | 14.1 | 12.8 | 1.10 | 101.1 | 87.9 | 1.15 |
| lowering-contains | 5.4 | 6.6 | 0.82 | 90.0 | 100.9 | 0.89 |
| lowering-words | 2.6 | 2.3 | 1.17 | 37.2 | 33.8 | 1.10 |
| lowering-tree | 4.0 | 5.4 | 0.74 | 33.5 | 37.8 | 0.89 |
| lowering-vectors | 6.3 | 5.8 | 1.09 | 50.7 | 46.2 | 1.10 |
| lowering-library | 3.4 | 3.1 | 1.06 | 23.3 | 22.8 | 1.02 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 25.9 | 30.7 | 0.84 | - | - | - |
| minimal | 144.9 | 56.3 | 2.57 | 171.4 | 334.0 | 0.51 |
| bench | 299.5 | 461.4 | 0.65 | 213.8 | 364.2 | 0.59 |
| journal | 183.7 | 122.3 | 1.50 | 182.8 | 340.7 | 0.54 |
| journal-call | 180.0 | 122.3 | 1.47 | 182.8 | 340.8 | 0.54 |
| table | 163.9 | 106.3 | 1.54 | 182.2 | 344.8 | 0.53 |
| lowering | 449.0 | 719.5 | 0.62 | 242.4 | 384.8 | 0.63 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51842999843) · [Results](results.json)
