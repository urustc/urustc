# Rust code generation against rustc

Measured compiler: urustc at `18b59250a`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 1.

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 0.69× |
| Generated code at `-O0` | 0.70× |
| Compiling at `-O3` | 0.92× |
| Generated code at `-O3` | 0.93× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `eba502479` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 0.689× | 0.691× | +0.3% |
| Generated code at `-O0` | 0.701× | 0.701× | -0.1% |
| Compiling at `-O3` | 0.926× | 0.922× | -0.4% |
| Generated code at `-O3` | 0.934× | 0.931× | -0.4% |
| Standard library, CPU s | 25.5 | 25.1 | -1.5% |

54 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means, without `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.5 | 0.5 | 1.07 | 0.3 | 0.3 | 1.12 |
| control | 273.3 | 227.5 | 1.20 | 5,300.3 | 4,100.3 | 1.29 |
| scan | 695.5 | 94.8 | 7.34 | 3,879.2 | 2,099.5 | 1.85 |
| empty | 848.6 | 250.9 | 3.38 | 7,072.3 | 3,690.7 | 1.92 |
| rows | 146.2 | 48.7 | 3.00 | 1,422.3 | 866.8 | 1.64 |
| tree | 320.1 | 128.7 | 2.49 | 2,589.5 | 1,573.5 | 1.65 |
| lookup | 406.9 | 227.8 | 1.79 | 6,274.6 | 3,332.4 | 1.88 |
| active | 277.6 | 234.5 | 1.18 | 5,391.4 | 3,369.8 | 1.60 |
| snapshot | 67.6 | 50.5 | 1.34 | 2,429.1 | 2,326.4 | 1.04 |
| hash | 44.8 | 117.7 | 0.38 | 826.9 | 1,615.4 | 0.51 |
| undo | 22.6 | 16.4 | 1.38 | 1,112.4 | 255.6 | 4.35 |
| journal | 24.6 | 17.0 | 1.45 | 1,342.5 | 285.8 | 4.70 |
| journal-call | 24.5 | 17.3 | 1.42 | 1,343.3 | 286.6 | 4.69 |
| table | 0.6 | 0.6 | 1.14 | 0.7 | 0.5 | 1.45 |
| lowering-lookup | 78.4 | 197.2 | 0.40 | 820.7 | 1,329.0 | 0.62 |
| lowering-insert | 24.8 | 73.3 | 0.34 | 317.9 | 712.2 | 0.45 |
| lowering-contains | 40.1 | 35.5 | 1.13 | 288.7 | 501.4 | 0.58 |
| lowering-words | 30.6 | 13.6 | 2.25 | 270.2 | 172.1 | 1.57 |
| lowering-tree | 11.7 | 8.0 | 1.46 | 141.0 | 86.9 | 1.62 |
| lowering-vectors | 27.3 | 23.2 | 1.17 | 271.6 | 242.2 | 1.12 |
| lowering-library | 13.6 | 6.3 | 2.15 | 101.4 | 67.3 | 1.51 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 19.6 | 25.7 | 0.76 | - | - | - |
| minimal | 112.2 | 45.0 | 2.49 | 172.2 | 334.4 | 0.51 |
| bench | 162.3 | 128.9 | 1.26 | 300.3 | 425.1 | 0.71 |
| journal | 126.4 | 68.3 | 1.85 | 205.3 | 352.4 | 0.58 |
| journal-call | 130.4 | 69.5 | 1.88 | 205.3 | 352.5 | 0.58 |
| table | 131.2 | 84.3 | 1.56 | 185.2 | 345.8 | 0.54 |
| lowering | 183.1 | 178.1 | 1.03 | 373.2 | 484.3 | 0.77 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.5 | 0.5 | 1.06 | 0.3 | 0.3 | 1.12 |
| control | 105.3 | 105.1 | 1.00 | 375.4 | 350.3 | 1.07 |
| scan | 11.3 | 14.0 | 0.81 | 193.6 | 195.9 | 0.99 |
| empty | 13.7 | 12.2 | 1.12 | 376.4 | 324.5 | 1.16 |
| rows | 22.3 | 21.6 | 1.03 | 455.4 | 444.0 | 1.03 |
| tree | 47.9 | 44.1 | 1.09 | 797.8 | 783.3 | 1.02 |
| lookup | 27.1 | 23.7 | 1.14 | 439.7 | 429.2 | 1.02 |
| active | 18.6 | 23.3 | 0.80 | 427.5 | 465.4 | 0.92 |
| snapshot | 45.5 | 45.1 | 1.01 | 2,247.9 | 2,244.5 | 1.00 |
| hash | 23.5 | 14.4 | 1.63 | 540.8 | 327.8 | 1.65 |
| undo | 14.2 | 11.3 | 1.26 | 166.4 | 160.1 | 1.04 |
| journal | 12.1 | 10.1 | 1.20 | 160.3 | 161.2 | 0.99 |
| journal-call | 12.0 | 10.2 | 1.18 | 161.1 | 160.6 | 1.00 |
| table | 0.6 | 0.5 | 1.13 | 0.4 | 0.3 | 1.10 |
| lowering-lookup | 31.1 | 30.8 | 1.01 | 132.0 | 122.1 | 1.08 |
| lowering-insert | 10.6 | 9.8 | 1.08 | 101.1 | 87.9 | 1.15 |
| lowering-contains | 5.0 | 5.5 | 0.90 | 90.0 | 100.9 | 0.89 |
| lowering-words | 2.4 | 2.0 | 1.20 | 37.2 | 33.8 | 1.10 |
| lowering-tree | 4.3 | 4.6 | 0.92 | 33.5 | 37.8 | 0.89 |
| lowering-vectors | 6.1 | 4.9 | 1.25 | 50.7 | 46.2 | 1.10 |
| lowering-library | 3.0 | 2.9 | 1.05 | 23.3 | 22.8 | 1.02 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 22.2 | 26.8 | 0.83 | - | - | - |
| minimal | 117.0 | 48.0 | 2.44 | 171.4 | 334.0 | 0.51 |
| bench | 269.4 | 462.4 | 0.58 | 213.8 | 364.2 | 0.59 |
| journal | 151.3 | 114.5 | 1.32 | 182.8 | 340.7 | 0.54 |
| journal-call | 152.6 | 115.7 | 1.32 | 182.8 | 340.8 | 0.54 |
| table | 138.3 | 93.1 | 1.49 | 182.2 | 344.8 | 0.53 |
| lowering | 423.8 | 731.0 | 0.58 | 242.4 | 384.8 | 0.63 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51864155069) · [Results](results.json)
