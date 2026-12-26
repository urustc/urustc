# Rust code generation against rustc

Measured compiler: urustc at `86c82ad8d`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 1.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.41× |
| Generated code at `-O0` | 0.71× |
| Compiling at `-O3` | 1.58× |
| Generated code at `-O3` | 0.93× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `18b59250a` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.5 | 0.5 | 0.99 | 0.3 | 0.3 | 0.97 |
| control | 263.2 | 226.0 | 1.16 | 5,300.3 | 4,100.3 | 1.29 |
| scan | 401.1 | 94.2 | 4.26 | 3,134.3 | 2,099.5 | 1.49 |
| empty | 840.1 | 248.4 | 3.38 | 7,072.2 | 3,690.7 | 1.92 |
| rows | 145.5 | 48.7 | 2.99 | 1,422.3 | 866.8 | 1.64 |
| tree | 321.5 | 129.1 | 2.49 | 2,589.5 | 1,573.5 | 1.65 |
| lookup | 419.0 | 226.3 | 1.85 | 6,274.6 | 3,332.4 | 1.88 |
| active | 321.7 | 234.2 | 1.37 | 5,391.4 | 3,369.8 | 1.60 |
| snapshot | 67.5 | 50.3 | 1.34 | 2,429.1 | 2,326.4 | 1.04 |
| hash | 48.9 | 117.7 | 0.41 | 826.9 | 1,615.4 | 0.51 |
| undo | 22.2 | 16.4 | 1.35 | 1,112.4 | 255.6 | 4.35 |
| journal | 24.6 | 17.3 | 1.42 | 1,342.4 | 285.8 | 4.70 |
| journal-call | 24.4 | 17.2 | 1.42 | 1,343.2 | 286.6 | 4.69 |
| table | 0.6 | 0.5 | 1.10 | 0.6 | 0.5 | 1.34 |
| lowering-lookup | 82.0 | 196.1 | 0.42 | 820.6 | 1,329.0 | 0.62 |
| lowering-insert | 24.7 | 72.8 | 0.34 | 317.8 | 712.0 | 0.45 |
| lowering-contains | 39.7 | 35.3 | 1.12 | 288.7 | 501.4 | 0.58 |
| lowering-words | 29.3 | 13.4 | 2.20 | 267.2 | 172.1 | 1.55 |
| lowering-tree | 11.5 | 7.9 | 1.45 | 140.9 | 86.9 | 1.62 |
| lowering-vectors | 27.0 | 23.0 | 1.17 | 271.6 | 242.2 | 1.12 |
| lowering-library | 13.3 | 6.3 | 2.12 | 101.4 | 67.3 | 1.51 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 20.6 | 26.0 | 0.79 | - | - | - |
| minimal | 37.1 | 43.5 | 0.85 | 173.1 | 334.4 | 0.52 |
| bench | 81.7 | 128.7 | 0.63 | 302.6 | 425.1 | 0.71 |
| journal | 53.9 | 69.0 | 0.78 | 206.6 | 352.4 | 0.59 |
| journal-call | 51.7 | 69.0 | 0.75 | 206.6 | 352.5 | 0.59 |
| table | 53.1 | 83.6 | 0.64 | 186.2 | 345.8 | 0.54 |
| lowering | 97.7 | 173.0 | 0.56 | 376.1 | 484.3 | 0.78 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.5 | 0.5 | 1.00 | 0.3 | 0.3 | 0.96 |
| control | 104.6 | 104.6 | 1.00 | 375.3 | 350.3 | 1.07 |
| scan | 11.1 | 13.8 | 0.80 | 193.5 | 195.9 | 0.99 |
| empty | 13.9 | 12.0 | 1.15 | 376.4 | 324.5 | 1.16 |
| rows | 22.0 | 21.3 | 1.04 | 455.3 | 444.0 | 1.03 |
| tree | 49.2 | 43.8 | 1.12 | 797.7 | 783.3 | 1.02 |
| lookup | 27.8 | 23.5 | 1.18 | 439.6 | 429.2 | 1.02 |
| active | 18.0 | 23.0 | 0.79 | 427.4 | 465.4 | 0.92 |
| snapshot | 45.0 | 44.7 | 1.01 | 2,247.9 | 2,244.5 | 1.00 |
| hash | 22.8 | 14.2 | 1.60 | 533.3 | 327.8 | 1.63 |
| undo | 14.1 | 11.2 | 1.25 | 166.4 | 160.1 | 1.04 |
| journal | 12.0 | 10.0 | 1.20 | 160.2 | 161.2 | 0.99 |
| journal-call | 11.9 | 10.1 | 1.18 | 161.0 | 160.6 | 1.00 |
| table | 0.5 | 0.5 | 1.00 | 0.3 | 0.3 | 0.95 |
| lowering-lookup | 30.7 | 30.4 | 1.01 | 132.0 | 122.1 | 1.08 |
| lowering-insert | 10.6 | 9.8 | 1.08 | 101.0 | 87.9 | 1.15 |
| lowering-contains | 5.0 | 5.5 | 0.90 | 90.0 | 100.9 | 0.89 |
| lowering-words | 2.4 | 2.0 | 1.16 | 37.2 | 33.8 | 1.10 |
| lowering-tree | 4.2 | 4.6 | 0.91 | 33.5 | 37.8 | 0.89 |
| lowering-vectors | 6.0 | 4.8 | 1.25 | 50.6 | 46.2 | 1.10 |
| lowering-library | 2.9 | 2.9 | 1.02 | 23.2 | 22.8 | 1.02 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 21.2 | 24.9 | 0.85 | - | - | - |
| minimal | 39.4 | 45.1 | 0.87 | 172.4 | 334.0 | 0.52 |
| bench | 185.5 | 458.9 | 0.40 | 215.4 | 364.2 | 0.59 |
| journal | 72.6 | 112.3 | 0.65 | 183.7 | 340.7 | 0.54 |
| journal-call | 73.2 | 110.4 | 0.66 | 183.8 | 340.8 | 0.54 |
| table | 57.8 | 87.8 | 0.66 | 183.2 | 344.8 | 0.53 |
| lowering | 337.8 | 716.5 | 0.47 | 243.8 | 384.8 | 0.63 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51958269902) · [Results](results.json)
