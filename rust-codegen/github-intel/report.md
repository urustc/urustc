# Rust code generation against rustc

Measured compiler: urustc at `034885230`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: INTEL(R) XEON(R) PLATINUM 8573C. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.19× |
| Generated code at `-O0` | 0.69× |
| Compiling at `-O3` | 1.30× |
| Generated code at `-O3` | 1.11× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `f24d6f61b` on INTEL(R) XEON(R) PLATINUM 8573C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.178× | 1.187× | +0.7% |
| Generated code at `-O0` | 0.691× | 0.688× | -0.3% |
| Compiling at `-O3` | 1.279× | 1.301× | +1.7% |
| Generated code at `-O3` | 1.098× | 1.106× | +0.7% |
| Standard library, CPU s | 35.4 | 45.2 | +27.7% |
| `-O3` run lowering-lookup, M instr | 133.7 | 127.5 | -4.6% |
| `-O3` run lowering-library, M instr | 22.3 | 21.8 | -2.0% |

52 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.7 | 0.6 | 1.02 | 0.3 | 0.3 | 0.96 |
| control | 493.5 | 405.7 | 1.22 | 5,500.3 | 4,100.3 | 1.34 |
| scan | 574.0 | 166.5 | 3.45 | 3,090.7 | 2,099.5 | 1.47 |
| empty | 1,050.8 | 323.8 | 3.25 | 6,989.6 | 3,629.2 | 1.93 |
| rows | 189.4 | 64.6 | 2.93 | 1,389.4 | 859.6 | 1.62 |
| tree | 355.1 | 128.7 | 2.76 | 2,401.1 | 1,328.8 | 1.81 |
| lookup | 499.2 | 307.7 | 1.62 | 5,453.0 | 3,332.4 | 1.64 |
| active | 399.2 | 299.2 | 1.33 | 4,655.8 | 3,369.8 | 1.38 |
| snapshot | 88.6 | 66.3 | 1.33 | 2,428.9 | 2,324.5 | 1.04 |
| hash | 70.2 | 164.8 | 0.43 | 832.5 | 1,559.7 | 0.53 |
| undo | 37.9 | 21.3 | 1.78 | 1,121.4 | 256.2 | 4.38 |
| journal | 31.6 | 22.9 | 1.38 | 1,326.2 | 286.0 | 4.64 |
| journal-call | 31.8 | 22.7 | 1.40 | 1,327.0 | 286.8 | 4.63 |
| table | 0.8 | 0.7 | 1.09 | 0.6 | 0.5 | 1.33 |
| lowering-lookup | 106.3 | 155.3 | 0.68 | 814.5 | 969.2 | 0.84 |
| lowering-insert | 32.2 | 79.5 | 0.41 | 318.4 | 667.0 | 0.48 |
| lowering-contains | 51.7 | 41.8 | 1.24 | 303.6 | 474.8 | 0.64 |
| lowering-words | 37.8 | 16.1 | 2.34 | 269.1 | 169.2 | 1.59 |
| lowering-tree | 13.6 | 10.5 | 1.29 | 123.4 | 86.9 | 1.42 |
| lowering-vectors | 35.7 | 31.2 | 1.14 | 256.7 | 241.5 | 1.06 |
| lowering-library | 17.3 | 7.9 | 2.19 | 102.3 | 66.1 | 1.55 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 30.6 | 29.0 | 1.05 | - | - | - |
| minimal | 53.6 | 58.9 | 0.91 | 161.9 | 321.9 | 0.50 |
| bench | 122.8 | 156.3 | 0.79 | 289.9 | 406.9 | 0.71 |
| journal | 74.8 | 84.3 | 0.89 | 195.3 | 338.8 | 0.58 |
| journal-call | 73.0 | 83.8 | 0.87 | 195.3 | 338.8 | 0.58 |
| table | 76.0 | 102.5 | 0.74 | 175.1 | 333.3 | 0.53 |
| lowering | 151.4 | 217.5 | 0.70 | 367.3 | 469.3 | 0.78 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.6 | 0.6 | 0.95 | 0.3 | 0.3 | 0.96 |
| control | 133.6 | 133.2 | 1.00 | 375.3 | 350.3 | 1.07 |
| scan | 2.3 | 17.3 | 0.13 | 31.1 | 196.3 | 0.16 |
| empty | 19.6 | 17.5 | 1.12 | 334.9 | 324.5 | 1.03 |
| rows | 27.0 | 28.4 | 0.95 | 444.0 | 444.0 | 1.00 |
| tree | 54.2 | 56.2 | 0.97 | 748.7 | 744.2 | 1.01 |
| lookup | 29.7 | 30.2 | 0.98 | 438.4 | 429.2 | 1.02 |
| active | 27.2 | 31.3 | 0.87 | 426.2 | 465.4 | 0.92 |
| snapshot | 57.7 | 57.6 | 1.00 | 2,246.2 | 2,244.5 | 1.00 |
| hash | 24.1 | 18.8 | 1.28 | 400.4 | 316.6 | 1.26 |
| undo | 15.0 | 14.4 | 1.04 | 158.2 | 160.6 | 0.99 |
| journal | 13.1 | 12.3 | 1.07 | 158.6 | 160.4 | 0.99 |
| journal-call | 13.3 | 12.8 | 1.04 | 159.0 | 161.2 | 0.99 |
| table | 0.7 | 0.7 | 1.04 | 0.3 | 0.3 | 0.95 |
| lowering-lookup | 40.1 | 39.2 | 1.02 | 127.5 | 120.1 | 1.06 |
| lowering-insert | 14.0 | 13.5 | 1.04 | 98.2 | 87.9 | 1.12 |
| lowering-contains | 6.4 | 7.3 | 0.88 | 96.5 | 102.0 | 0.95 |
| lowering-words | 3.3 | 3.4 | 0.99 | 36.6 | 46.8 | 0.78 |
| lowering-tree | 5.3 | 6.2 | 0.85 | 31.7 | 37.8 | 0.84 |
| lowering-vectors | 7.1 | 6.5 | 1.10 | 48.9 | 45.7 | 1.07 |
| lowering-library | 3.6 | 3.7 | 0.96 | 21.8 | 21.9 | 1.00 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 30.9 | 27.7 | 1.12 | - | - | - |
| minimal | 55.4 | 60.3 | 0.92 | 161.2 | 321.5 | 0.50 |
| bench | 321.6 | 550.8 | 0.58 | 199.9 | 351.2 | 0.57 |
| journal | 108.7 | 137.3 | 0.79 | 171.4 | 328.2 | 0.52 |
| journal-call | 108.6 | 135.6 | 0.80 | 171.4 | 328.3 | 0.52 |
| table | 78.7 | 109.6 | 0.72 | 172.1 | 332.4 | 0.52 |
| lowering | 515.2 | 884.5 | 0.58 | 229.5 | 372.4 | 0.62 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53267618561) · [Results](results.json)
