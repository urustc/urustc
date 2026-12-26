# Rust code generation against rustc

Measured compiler: urustc at `e37f23a84`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 1.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.38× |
| Generated code at `-O0` | 0.73× |
| Compiling at `-O3` | 1.58× |
| Generated code at `-O3` | 0.96× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `673fb43de` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.7 | 0.7 | 1.02 | 0.3 | 0.3 | 0.97 |
| control | 492.8 | 438.3 | 1.12 | 5,300.3 | 4,100.3 | 1.29 |
| scan | 540.1 | 146.1 | 3.70 | 3,134.3 | 2,099.5 | 1.49 |
| empty | 1,026.1 | 346.9 | 2.96 | 7,072.2 | 3,690.7 | 1.92 |
| rows | 170.6 | 59.2 | 2.88 | 1,422.3 | 866.8 | 1.64 |
| tree | 409.1 | 154.2 | 2.65 | 2,589.5 | 1,573.5 | 1.65 |
| lookup | 608.1 | 291.8 | 2.08 | 6,274.6 | 3,332.4 | 1.88 |
| active | 479.0 | 267.2 | 1.79 | 5,391.4 | 3,369.8 | 1.60 |
| snapshot | 69.1 | 50.0 | 1.38 | 2,429.1 | 2,326.4 | 1.04 |
| hash | 60.5 | 138.2 | 0.44 | 826.9 | 1,615.4 | 0.51 |
| undo | 32.5 | 26.0 | 1.25 | 1,112.4 | 255.6 | 4.35 |
| journal | 33.5 | 27.9 | 1.20 | 1,342.4 | 285.8 | 4.70 |
| journal-call | 33.8 | 28.3 | 1.19 | 1,343.2 | 286.6 | 4.69 |
| table | 0.8 | 0.8 | 1.06 | 0.6 | 0.5 | 1.34 |
| lowering-lookup | 111.4 | 296.7 | 0.38 | 820.6 | 1,329.0 | 0.62 |
| lowering-insert | 34.2 | 119.9 | 0.29 | 317.8 | 712.5 | 0.45 |
| lowering-contains | 49.1 | 52.7 | 0.93 | 288.7 | 501.4 | 0.58 |
| lowering-words | 36.5 | 13.5 | 2.71 | 267.2 | 172.1 | 1.55 |
| lowering-tree | 18.3 | 9.6 | 1.91 | 140.9 | 86.9 | 1.62 |
| lowering-vectors | 35.0 | 33.8 | 1.04 | 271.6 | 242.2 | 1.12 |
| lowering-library | 16.1 | 7.6 | 2.12 | 101.4 | 67.3 | 1.51 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 24.9 | 30.1 | 0.83 | - | - | - |
| minimal | 46.6 | 53.3 | 0.87 | 173.1 | 334.4 | 0.52 |
| bench | 91.0 | 140.0 | 0.65 | 302.6 | 425.1 | 0.71 |
| journal | 59.6 | 78.6 | 0.76 | 206.6 | 352.4 | 0.59 |
| journal-call | 61.2 | 78.7 | 0.78 | 206.6 | 352.5 | 0.59 |
| table | 64.5 | 98.7 | 0.65 | 186.2 | 345.8 | 0.54 |
| lowering | 110.1 | 190.1 | 0.58 | 376.1 | 484.3 | 0.78 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.6 | 0.6 | 0.97 | 0.3 | 0.3 | 0.96 |
| control | 110.1 | 110.1 | 1.00 | 375.3 | 350.3 | 1.07 |
| scan | 13.4 | 13.9 | 0.97 | 193.5 | 195.9 | 0.99 |
| empty | 21.1 | 20.1 | 1.05 | 376.4 | 324.5 | 1.16 |
| rows | 27.2 | 25.2 | 1.08 | 455.3 | 444.0 | 1.03 |
| tree | 52.4 | 49.5 | 1.06 | 797.7 | 783.3 | 1.02 |
| lookup | 25.9 | 28.3 | 0.91 | 439.6 | 429.2 | 1.02 |
| active | 22.4 | 25.5 | 0.88 | 427.4 | 465.4 | 0.92 |
| snapshot | 41.7 | 41.5 | 1.01 | 2,247.9 | 2,244.5 | 1.00 |
| hash | 26.7 | 16.9 | 1.58 | 533.3 | 327.8 | 1.63 |
| undo | 19.1 | 16.3 | 1.17 | 166.4 | 160.1 | 1.04 |
| journal | 17.1 | 14.4 | 1.18 | 160.2 | 161.2 | 0.99 |
| journal-call | 17.4 | 14.5 | 1.20 | 161.0 | 160.6 | 1.00 |
| table | 0.7 | 0.7 | 1.00 | 0.3 | 0.3 | 0.95 |
| lowering-lookup | 33.2 | 33.2 | 1.00 | 132.0 | 122.1 | 1.08 |
| lowering-insert | 14.1 | 12.8 | 1.10 | 101.0 | 87.9 | 1.15 |
| lowering-contains | 5.3 | 6.6 | 0.81 | 90.0 | 100.9 | 0.89 |
| lowering-words | 2.6 | 2.3 | 1.14 | 37.2 | 33.8 | 1.10 |
| lowering-tree | 3.9 | 5.4 | 0.72 | 33.5 | 37.8 | 0.89 |
| lowering-vectors | 6.2 | 5.7 | 1.08 | 50.6 | 46.2 | 1.10 |
| lowering-library | 3.3 | 3.1 | 1.05 | 23.2 | 22.8 | 1.02 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 24.4 | 31.2 | 0.78 | - | - | - |
| minimal | 48.8 | 55.8 | 0.88 | 172.4 | 334.0 | 0.52 |
| bench | 197.3 | 457.5 | 0.43 | 215.4 | 364.2 | 0.59 |
| journal | 80.9 | 122.0 | 0.66 | 183.7 | 340.7 | 0.54 |
| journal-call | 81.5 | 121.3 | 0.67 | 183.8 | 340.8 | 0.54 |
| table | 67.3 | 106.4 | 0.63 | 183.2 | 344.8 | 0.53 |
| lowering | 344.8 | 712.3 | 0.48 | 243.8 | 384.8 | 0.63 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51965126388) · [Results](results.json)
