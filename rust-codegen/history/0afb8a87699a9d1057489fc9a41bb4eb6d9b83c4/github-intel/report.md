# Rust code generation against rustc

Measured compiler: urustc at `0afb8a876`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: INTEL(R) XEON(R) PLATINUM 8573C. Jobs: 1.

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 0.68× |
| Generated code at `-O0` | 0.70× |
| Compiling at `-O3` | 0.92× |
| Generated code at `-O3` | 0.94× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `18b59250a` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

54 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means, without `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.7 | 0.6 | 1.05 | 0.3 | 0.3 | 1.12 |
| control | 569.4 | 405.2 | 1.41 | 5,300.3 | 4,100.3 | 1.29 |
| scan | 773.6 | 114.8 | 6.74 | 3,879.2 | 2,099.5 | 1.85 |
| empty | 979.3 | 293.2 | 3.34 | 7,072.3 | 3,690.7 | 1.92 |
| rows | 173.4 | 63.9 | 2.72 | 1,422.3 | 866.8 | 1.64 |
| tree | 373.3 | 150.3 | 2.48 | 2,589.5 | 1,573.5 | 1.65 |
| lookup | 489.7 | 279.3 | 1.75 | 6,274.6 | 3,332.4 | 1.88 |
| active | 394.3 | 274.7 | 1.44 | 5,391.4 | 3,369.8 | 1.60 |
| snapshot | 82.9 | 61.7 | 1.34 | 2,429.1 | 2,326.4 | 1.04 |
| hash | 62.7 | 172.5 | 0.36 | 826.9 | 1,615.4 | 0.51 |
| undo | 28.7 | 20.8 | 1.38 | 1,112.4 | 255.6 | 4.35 |
| journal | 30.3 | 21.5 | 1.41 | 1,342.5 | 285.8 | 4.70 |
| journal-call | 30.4 | 21.5 | 1.41 | 1,343.3 | 286.6 | 4.69 |
| table | 0.8 | 0.7 | 1.16 | 0.7 | 0.5 | 1.45 |
| lowering-lookup | 98.3 | 241.8 | 0.41 | 820.7 | 1,329.0 | 0.62 |
| lowering-insert | 30.7 | 89.6 | 0.34 | 317.9 | 712.2 | 0.45 |
| lowering-contains | 47.5 | 43.4 | 1.10 | 288.7 | 501.4 | 0.58 |
| lowering-words | 37.3 | 17.3 | 2.15 | 270.2 | 172.1 | 1.57 |
| lowering-tree | 14.2 | 9.9 | 1.43 | 141.0 | 86.9 | 1.62 |
| lowering-vectors | 35.2 | 29.4 | 1.20 | 271.6 | 242.2 | 1.12 |
| lowering-library | 16.5 | 7.7 | 2.13 | 101.4 | 67.3 | 1.51 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 26.3 | 31.0 | 0.85 | - | - | - |
| minimal | 131.1 | 51.8 | 2.53 | 172.2 | 334.4 | 0.51 |
| bench | 192.7 | 152.1 | 1.27 | 300.3 | 425.1 | 0.71 |
| journal | 146.6 | 78.4 | 1.87 | 205.3 | 352.4 | 0.58 |
| journal-call | 148.1 | 79.3 | 1.87 | 205.3 | 352.5 | 0.58 |
| table | 150.0 | 96.3 | 1.56 | 185.2 | 345.8 | 0.54 |
| lowering | 217.3 | 214.1 | 1.02 | 373.2 | 484.3 | 0.77 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.7 | 0.6 | 1.06 | 0.3 | 0.3 | 1.12 |
| control | 126.7 | 125.1 | 1.01 | 375.4 | 350.3 | 1.07 |
| scan | 13.5 | 16.7 | 0.81 | 193.6 | 195.9 | 0.99 |
| empty | 17.1 | 16.6 | 1.03 | 376.4 | 324.5 | 1.16 |
| rows | 28.2 | 27.3 | 1.03 | 455.4 | 444.0 | 1.03 |
| tree | 59.2 | 55.8 | 1.06 | 797.8 | 783.3 | 1.02 |
| lookup | 24.5 | 28.2 | 0.87 | 439.7 | 429.2 | 1.02 |
| active | 25.6 | 27.6 | 0.92 | 427.5 | 465.4 | 0.92 |
| snapshot | 55.6 | 55.8 | 1.00 | 2,247.9 | 2,244.5 | 1.00 |
| hash | 31.7 | 17.7 | 1.79 | 540.8 | 327.8 | 1.65 |
| undo | 16.9 | 13.4 | 1.26 | 166.4 | 160.1 | 1.04 |
| journal | 14.3 | 12.2 | 1.17 | 160.3 | 161.2 | 0.99 |
| journal-call | 14.8 | 12.4 | 1.20 | 161.1 | 160.6 | 1.00 |
| table | 0.7 | 0.7 | 1.08 | 0.4 | 0.3 | 1.10 |
| lowering-lookup | 38.9 | 37.9 | 1.03 | 132.0 | 122.1 | 1.08 |
| lowering-insert | 13.1 | 12.4 | 1.06 | 101.1 | 87.9 | 1.15 |
| lowering-contains | 6.1 | 6.5 | 0.93 | 90.0 | 100.9 | 0.89 |
| lowering-words | 2.9 | 2.5 | 1.16 | 37.2 | 33.8 | 1.10 |
| lowering-tree | 5.2 | 6.3 | 0.83 | 33.5 | 37.8 | 0.89 |
| lowering-vectors | 7.5 | 6.1 | 1.22 | 50.7 | 46.2 | 1.10 |
| lowering-library | 3.9 | 3.7 | 1.06 | 23.3 | 22.8 | 1.02 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 28.2 | 31.8 | 0.89 | - | - | - |
| minimal | 140.0 | 57.1 | 2.45 | 171.4 | 334.0 | 0.51 |
| bench | 323.0 | 561.0 | 0.58 | 213.8 | 364.2 | 0.59 |
| journal | 184.8 | 139.4 | 1.33 | 182.8 | 340.7 | 0.54 |
| journal-call | 180.7 | 138.4 | 1.31 | 182.8 | 340.8 | 0.54 |
| table | 155.6 | 108.3 | 1.44 | 182.2 | 344.8 | 0.53 |
| lowering | 525.6 | 885.8 | 0.59 | 242.4 | 384.8 | 0.63 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51878710923) · [Results](results.json)
