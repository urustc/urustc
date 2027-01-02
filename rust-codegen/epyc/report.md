# Rust code generation against rustc

Measured compiler: urustc at `292905280`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.20× |
| Generated code at `-O0` | 0.65× |
| Compiling at `-O3` | 1.32× |
| Generated code at `-O3` | 1.16× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `8b8e6589a` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.176× | 1.200× | +2.1% |
| Generated code at `-O0` | 0.663× | 0.655× | -1.3% |
| Compiling at `-O3` | 1.327× | 1.318× | -0.6% |
| Generated code at `-O3` | 1.151× | 1.155× | +0.4% |
| Standard library, CPU s | 28.3 | 39.3 | +38.8% |

54 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.8 | 0.8 | 0.97 | 0.3 | 0.3 | 0.96 |
| control | 541.5 | 443.5 | 1.22 | 5,500.3 | 4,100.3 | 1.34 |
| scan | 501.7 | 141.2 | 3.55 | 3,090.7 | 2,099.5 | 1.47 |
| empty | 943.8 | 308.1 | 3.06 | 6,989.6 | 3,629.2 | 1.93 |
| rows | 167.7 | 54.7 | 3.07 | 1,389.4 | 859.6 | 1.62 |
| tree | 315.9 | 106.5 | 2.97 | 2,401.1 | 1,328.8 | 1.81 |
| lookup | 508.5 | 301.1 | 1.69 | 5,453.0 | 3,332.4 | 1.64 |
| active | 430.5 | 289.6 | 1.49 | 4,655.8 | 3,369.8 | 1.38 |
| snapshot | 56.1 | 35.2 | 1.59 | 2,428.9 | 2,324.5 | 1.04 |
| hash | 82.9 | 132.0 | 0.63 | 832.5 | 1,559.7 | 0.53 |
| undo | 34.7 | 21.0 | 1.65 | 1,121.4 | 256.2 | 4.38 |
| journal | 28.4 | 22.0 | 1.29 | 1,326.2 | 286.0 | 4.64 |
| journal-call | 30.3 | 22.8 | 1.33 | 1,327.0 | 286.8 | 4.63 |
| table | 1.0 | 0.9 | 1.06 | 0.6 | 0.5 | 1.33 |
| lowering-lookup | 123.0 | 168.5 | 0.73 | 814.5 | 969.2 | 0.84 |
| lowering-insert | 34.3 | 89.7 | 0.38 | 318.3 | 667.0 | 0.48 |
| lowering-contains | 49.2 | 40.9 | 1.20 | 303.6 | 474.8 | 0.64 |
| lowering-words | 35.4 | 13.9 | 2.56 | 269.1 | 169.2 | 1.59 |
| lowering-tree | 16.1 | 10.3 | 1.57 | 123.4 | 86.9 | 1.42 |
| lowering-vectors | 38.1 | 30.8 | 1.23 | 256.7 | 241.5 | 1.06 |
| lowering-library | 16.7 | 7.6 | 2.20 | 102.3 | 66.1 | 1.55 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 32.2 | 30.7 | 1.05 | - | - | - |
| minimal | 55.2 | 62.7 | 0.88 | 161.9 | 321.9 | 0.50 |
| bench | 112.6 | 143.9 | 0.78 | 289.9 | 406.9 | 0.71 |
| journal | 74.3 | 85.5 | 0.87 | 195.3 | 338.8 | 0.58 |
| journal-call | 73.8 | 86.2 | 0.86 | 195.4 | 338.8 | 0.58 |
| table | 77.3 | 102.8 | 0.75 | 175.1 | 333.3 | 0.53 |
| lowering | 137.0 | 199.2 | 0.69 | 367.1 | 469.3 | 0.78 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.8 | 0.8 | 1.02 | 0.3 | 0.3 | 0.96 |
| control | 118.8 | 119.8 | 0.99 | 375.3 | 350.3 | 1.07 |
| scan | 2.0 | 13.1 | 0.15 | 31.1 | 196.3 | 0.16 |
| empty | 15.6 | 15.1 | 1.04 | 334.9 | 324.5 | 1.03 |
| rows | 20.1 | 21.6 | 0.93 | 444.0 | 444.0 | 1.00 |
| tree | 39.8 | 43.0 | 0.93 | 745.1 | 744.2 | 1.00 |
| lookup | 24.1 | 28.1 | 0.86 | 438.6 | 429.2 | 1.02 |
| active | 22.9 | 28.9 | 0.79 | 426.2 | 465.4 | 0.92 |
| snapshot | 27.8 | 27.8 | 1.00 | 2,246.2 | 2,244.5 | 1.00 |
| hash | 19.7 | 17.5 | 1.12 | 400.4 | 316.6 | 1.26 |
| undo | 15.1 | 14.1 | 1.07 | 157.8 | 160.6 | 0.98 |
| journal | 14.9 | 13.2 | 1.13 | 158.4 | 160.4 | 0.99 |
| journal-call | 14.2 | 12.8 | 1.10 | 159.0 | 161.2 | 0.99 |
| table | 0.9 | 0.9 | 0.99 | 0.3 | 0.3 | 0.95 |
| lowering-lookup | 34.2 | 33.4 | 1.02 | 127.5 | 120.1 | 1.06 |
| lowering-insert | 13.4 | 13.0 | 1.04 | 98.2 | 87.9 | 1.12 |
| lowering-contains | 5.5 | 7.3 | 0.75 | 96.5 | 102.0 | 0.95 |
| lowering-words | 2.7 | 3.3 | 0.80 | 36.6 | 46.8 | 0.78 |
| lowering-tree | 4.2 | 5.9 | 0.72 | 31.7 | 37.8 | 0.84 |
| lowering-vectors | 6.7 | 6.4 | 1.05 | 48.9 | 45.7 | 1.07 |
| lowering-library | 3.5 | 3.6 | 0.96 | 21.8 | 21.9 | 1.00 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 35.1 | 31.3 | 1.12 | - | - | - |
| minimal | 63.3 | 69.2 | 0.91 | 161.3 | 321.5 | 0.50 |
| bench | 285.0 | 514.1 | 0.55 | 199.5 | 351.2 | 0.57 |
| journal | 100.7 | 128.5 | 0.78 | 171.4 | 328.2 | 0.52 |
| journal-call | 105.7 | 134.1 | 0.79 | 171.5 | 328.3 | 0.52 |
| table | 77.6 | 103.2 | 0.75 | 172.1 | 332.4 | 0.52 |
| lowering | 429.9 | 785.2 | 0.55 | 229.4 | 372.4 | 0.62 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53255742887) · [Results](results.json)
