# Rust code generation against rustc

Measured compiler: urustc at `eba502479`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 1.

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 0.69× |
| Generated code at `-O0` | 0.70× |
| Compiling at `-O3` | 0.93× |
| Generated code at `-O3` | 0.93× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `2e7dce15e` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 0.636× | 0.689× | +8.4% |
| Generated code at `-O0` | 0.713× | 0.701× | -1.7% |
| Compiling at `-O3` | 0.890× | 0.926× | +4.1% |
| Generated code at `-O3` | 0.964× | 0.934× | -3.1% |
| `-O0` text minimal, bytes | 175,831.0 | 172,155.0 | -2.1% |
| `-O3` text minimal, bytes | 175,167.0 | 171,419.0 | -2.1% |
| `-O3` text table, bytes | 185,951.0 | 182,203.0 | -2.0% |

51 other instruction counts and sizes changed by less than 2%.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means, without `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.6 | 0.5 | 1.12 | 0.3 | 0.3 | 1.12 |
| control | 267.9 | 226.9 | 1.18 | 5,300.3 | 4,100.3 | 1.29 |
| scan | 694.2 | 95.0 | 7.30 | 3,879.2 | 2,099.5 | 1.85 |
| empty | 840.3 | 249.3 | 3.37 | 7,072.3 | 3,690.7 | 1.92 |
| rows | 146.0 | 48.7 | 3.00 | 1,422.3 | 866.8 | 1.64 |
| tree | 319.2 | 128.7 | 2.48 | 2,589.5 | 1,573.5 | 1.65 |
| lookup | 401.4 | 226.6 | 1.77 | 6,274.6 | 3,332.4 | 1.88 |
| active | 263.6 | 234.4 | 1.12 | 5,391.4 | 3,369.8 | 1.60 |
| snapshot | 67.8 | 50.4 | 1.35 | 2,429.1 | 2,326.4 | 1.04 |
| hash | 46.4 | 117.8 | 0.39 | 826.2 | 1,615.4 | 0.51 |
| undo | 22.6 | 16.4 | 1.37 | 1,112.4 | 255.6 | 4.35 |
| journal | 24.7 | 16.9 | 1.46 | 1,342.5 | 285.8 | 4.70 |
| journal-call | 24.5 | 17.3 | 1.42 | 1,343.3 | 286.6 | 4.69 |
| table | 0.6 | 0.5 | 1.19 | 0.7 | 0.5 | 1.45 |
| lowering-lookup | 81.7 | 196.3 | 0.42 | 820.7 | 1,329.0 | 0.62 |
| lowering-insert | 24.0 | 73.1 | 0.33 | 317.8 | 712.5 | 0.45 |
| lowering-contains | 40.0 | 35.7 | 1.12 | 288.7 | 501.4 | 0.58 |
| lowering-words | 30.5 | 13.4 | 2.28 | 270.2 | 172.1 | 1.57 |
| lowering-tree | 11.6 | 7.9 | 1.48 | 141.0 | 86.9 | 1.62 |
| lowering-vectors | 27.0 | 23.0 | 1.17 | 271.6 | 242.2 | 1.12 |
| lowering-library | 13.6 | 6.2 | 2.17 | 101.4 | 67.3 | 1.51 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 20.9 | 27.1 | 0.77 | - | - | - |
| minimal | 115.0 | 44.5 | 2.59 | 172.2 | 334.4 | 0.51 |
| bench | 161.4 | 127.9 | 1.26 | 299.8 | 425.1 | 0.71 |
| journal | 124.2 | 66.8 | 1.86 | 205.3 | 352.4 | 0.58 |
| journal-call | 125.4 | 68.3 | 1.84 | 205.3 | 352.5 | 0.58 |
| table | 125.8 | 82.1 | 1.53 | 185.2 | 345.8 | 0.54 |
| lowering | 179.7 | 175.0 | 1.03 | 372.8 | 484.3 | 0.77 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.5 | 0.5 | 1.03 | 0.3 | 0.3 | 1.12 |
| control | 104.5 | 104.4 | 1.00 | 375.4 | 350.3 | 1.07 |
| scan | 11.1 | 13.8 | 0.80 | 193.6 | 195.9 | 0.99 |
| empty | 13.6 | 12.1 | 1.13 | 376.4 | 324.5 | 1.16 |
| rows | 22.0 | 21.3 | 1.03 | 455.4 | 444.0 | 1.03 |
| tree | 47.5 | 43.8 | 1.09 | 797.8 | 783.3 | 1.02 |
| lookup | 26.8 | 23.3 | 1.15 | 439.7 | 429.2 | 1.02 |
| active | 18.5 | 23.1 | 0.80 | 427.5 | 465.4 | 0.92 |
| snapshot | 45.0 | 44.7 | 1.01 | 2,247.9 | 2,244.5 | 1.00 |
| hash | 23.3 | 14.2 | 1.64 | 540.8 | 327.8 | 1.65 |
| undo | 14.0 | 11.1 | 1.26 | 166.4 | 160.1 | 1.04 |
| journal | 11.9 | 10.1 | 1.18 | 160.3 | 161.2 | 0.99 |
| journal-call | 11.9 | 10.2 | 1.18 | 161.1 | 160.6 | 1.00 |
| table | 0.6 | 0.5 | 1.10 | 0.4 | 0.3 | 1.10 |
| lowering-lookup | 30.8 | 30.4 | 1.01 | 132.0 | 122.1 | 1.08 |
| lowering-insert | 10.6 | 9.8 | 1.09 | 101.1 | 87.9 | 1.15 |
| lowering-contains | 4.9 | 5.5 | 0.88 | 90.0 | 100.9 | 0.89 |
| lowering-words | 2.4 | 2.0 | 1.19 | 37.2 | 33.8 | 1.10 |
| lowering-tree | 4.2 | 4.6 | 0.90 | 33.5 | 37.8 | 0.89 |
| lowering-vectors | 6.1 | 4.9 | 1.25 | 50.7 | 46.2 | 1.10 |
| lowering-library | 3.0 | 2.9 | 1.04 | 23.3 | 22.8 | 1.02 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 21.2 | 24.7 | 0.86 | - | - | - |
| minimal | 113.6 | 46.9 | 2.42 | 171.4 | 334.0 | 0.51 |
| bench | 260.4 | 454.7 | 0.57 | 213.8 | 364.2 | 0.59 |
| journal | 145.0 | 111.4 | 1.30 | 182.8 | 340.7 | 0.54 |
| journal-call | 145.4 | 110.6 | 1.31 | 182.8 | 340.8 | 0.54 |
| table | 126.9 | 86.7 | 1.46 | 182.2 | 344.8 | 0.53 |
| lowering | 408.0 | 713.8 | 0.57 | 242.5 | 384.8 | 0.63 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51600828495) · [Results](results.json)
