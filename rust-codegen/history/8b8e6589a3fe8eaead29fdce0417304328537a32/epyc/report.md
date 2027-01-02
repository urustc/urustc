# Rust code generation against rustc

Measured compiler: urustc at `8b8e6589a`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.18× |
| Generated code at `-O0` | 0.66× |
| Compiling at `-O3` | 1.33× |
| Generated code at `-O3` | 1.15× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `4a37bb15d` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.213× | 1.176× | -3.0% |
| Generated code at `-O0` | 0.669× | 0.663× | -0.9% |
| Compiling at `-O3` | 1.307× | 1.327× | +1.5% |
| Generated code at `-O3` | 1.150× | 1.151× | +0.1% |
| Standard library, CPU s | 30.2 | 28.3 | -6.1% |
| `-O3` run hash, M instr | 428.4 | 400.4 | -6.5% |
| `-O3` run lowering-lookup, M instr | 133.7 | 127.5 | -4.6% |
| `-O3` run lowering-library, M instr | 22.3 | 21.8 | -2.0% |

51 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.6 | 0.6 | 0.98 | 0.3 | 0.3 | 0.96 |
| control | 391.0 | 320.9 | 1.22 | 5,500.3 | 4,100.3 | 1.34 |
| scan | 349.2 | 98.1 | 3.56 | 3,090.7 | 2,099.5 | 1.47 |
| empty | 696.6 | 225.5 | 3.09 | 6,989.6 | 3,629.2 | 1.93 |
| rows | 120.4 | 39.3 | 3.07 | 1,389.4 | 859.6 | 1.62 |
| tree | 239.4 | 79.6 | 3.01 | 2,401.1 | 1,328.8 | 1.81 |
| lookup | 380.9 | 223.9 | 1.70 | 5,453.0 | 3,332.4 | 1.64 |
| active | 316.3 | 208.4 | 1.52 | 4,655.8 | 3,369.8 | 1.38 |
| snapshot | 39.9 | 25.0 | 1.60 | 2,428.9 | 2,324.5 | 1.04 |
| hash | 40.3 | 95.1 | 0.42 | 832.5 | 1,559.7 | 0.53 |
| undo | 24.7 | 14.7 | 1.68 | 1,121.4 | 256.2 | 4.38 |
| journal | 21.2 | 15.7 | 1.35 | 1,326.2 | 286.0 | 4.64 |
| journal-call | 21.7 | 16.3 | 1.33 | 1,327.0 | 286.8 | 4.63 |
| table | 0.7 | 0.6 | 1.08 | 0.6 | 0.5 | 1.33 |
| lowering-lookup | 88.6 | 119.5 | 0.74 | 814.5 | 969.2 | 0.84 |
| lowering-insert | 24.1 | 63.5 | 0.38 | 318.4 | 667.2 | 0.48 |
| lowering-contains | 35.2 | 29.2 | 1.21 | 303.6 | 474.8 | 0.64 |
| lowering-words | 24.7 | 9.6 | 2.57 | 269.1 | 169.2 | 1.59 |
| lowering-tree | 11.7 | 7.3 | 1.59 | 123.4 | 86.9 | 1.42 |
| lowering-vectors | 26.9 | 21.7 | 1.24 | 256.7 | 241.5 | 1.06 |
| lowering-library | 12.1 | 5.5 | 2.19 | 102.3 | 66.1 | 1.55 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 25.0 | 22.9 | 1.09 | - | - | - |
| minimal | 41.4 | 47.0 | 0.88 | 161.9 | 321.9 | 0.50 |
| bench | 86.7 | 107.3 | 0.81 | 289.9 | 406.9 | 0.71 |
| journal | 57.3 | 63.0 | 0.91 | 195.3 | 338.8 | 0.58 |
| journal-call | 56.0 | 62.5 | 0.90 | 195.4 | 338.8 | 0.58 |
| table | 56.2 | 76.4 | 0.74 | 175.1 | 333.3 | 0.53 |
| lowering | 101.9 | 147.0 | 0.69 | 367.1 | 469.3 | 0.78 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.6 | 0.6 | 0.98 | 0.3 | 0.3 | 0.96 |
| control | 90.7 | 92.8 | 0.98 | 375.3 | 350.3 | 1.07 |
| scan | 1.5 | 9.9 | 0.16 | 31.1 | 196.3 | 0.16 |
| empty | 12.3 | 11.6 | 1.06 | 334.9 | 324.5 | 1.03 |
| rows | 16.0 | 16.8 | 0.95 | 444.0 | 444.0 | 1.00 |
| tree | 30.9 | 33.3 | 0.93 | 745.1 | 744.2 | 1.00 |
| lookup | 18.8 | 22.2 | 0.85 | 438.6 | 429.2 | 1.02 |
| active | 17.3 | 21.5 | 0.81 | 426.2 | 465.4 | 0.92 |
| snapshot | 21.5 | 21.3 | 1.01 | 2,246.2 | 2,244.5 | 1.00 |
| hash | 15.2 | 13.6 | 1.12 | 400.4 | 316.6 | 1.26 |
| undo | 11.2 | 10.3 | 1.09 | 157.8 | 160.6 | 0.98 |
| journal | 11.3 | 10.3 | 1.10 | 158.4 | 160.4 | 0.99 |
| journal-call | 11.4 | 10.5 | 1.08 | 159.0 | 161.2 | 0.99 |
| table | 0.6 | 0.6 | 1.00 | 0.3 | 0.3 | 0.95 |
| lowering-lookup | 29.4 | 28.5 | 1.03 | 127.5 | 120.1 | 1.06 |
| lowering-insert | 11.4 | 10.9 | 1.05 | 98.2 | 87.9 | 1.12 |
| lowering-contains | 4.2 | 5.5 | 0.75 | 96.5 | 102.0 | 0.95 |
| lowering-words | 2.0 | 2.4 | 0.80 | 36.6 | 46.8 | 0.78 |
| lowering-tree | 3.3 | 4.6 | 0.72 | 31.7 | 37.8 | 0.84 |
| lowering-vectors | 5.0 | 4.7 | 1.05 | 48.9 | 45.7 | 1.07 |
| lowering-library | 2.5 | 2.6 | 0.97 | 21.8 | 21.9 | 1.00 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 25.3 | 23.1 | 1.09 | - | - | - |
| minimal | 46.2 | 51.0 | 0.91 | 161.3 | 321.5 | 0.50 |
| bench | 213.5 | 374.0 | 0.57 | 199.5 | 351.2 | 0.57 |
| journal | 80.1 | 102.3 | 0.78 | 171.4 | 328.2 | 0.52 |
| journal-call | 78.4 | 100.7 | 0.78 | 171.5 | 328.3 | 0.52 |
| table | 63.3 | 84.7 | 0.75 | 172.1 | 332.4 | 0.52 |
| lowering | 336.9 | 627.6 | 0.54 | 229.4 | 372.4 | 0.62 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53243962393) · [Results](results.json)
