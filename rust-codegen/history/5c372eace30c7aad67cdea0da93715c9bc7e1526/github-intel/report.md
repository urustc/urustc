# Rust code generation against rustc

Measured compiler: urustc at `5c372eace`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 1.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.21× |
| Generated code at `-O0` | 0.68× |
| Compiling at `-O3` | 1.33× |
| Generated code at `-O3` | 1.10× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `9233eccba` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.200× | 1.207× | +0.6% |
| Generated code at `-O0` | 0.687× | 0.683× | -0.7% |
| Compiling at `-O3` | 1.327× | 1.329× | +0.1% |
| Generated code at `-O3` | 1.101× | 1.099× | -0.2% |
| Standard library, CPU s | 31.7 | 31.8 | +0.3% |
| `-O3` run hash, M instr | 428.4 | 400.4 | -6.5% |
| `-O3` run lowering-lookup, M instr | 133.7 | 127.5 | -4.6% |
| `-O3` run lowering-library, M instr | 22.3 | 21.8 | -2.0% |

51 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

Each compiler builds the programs of [benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits `minimal` and `table`, which end within milliseconds. Cachegrind counted the instructions.

## Programs at `-O0`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.5 | 0.5 | 0.96 | 0.3 | 0.3 | 0.96 |
| control | 261.3 | 241.1 | 1.08 | 5,500.3 | 4,100.3 | 1.34 |
| scan | 445.7 | 96.0 | 4.64 | 3,090.7 | 2,099.5 | 1.47 |
| empty | 816.9 | 244.3 | 3.34 | 6,989.6 | 3,629.2 | 1.93 |
| rows | 143.4 | 48.0 | 2.99 | 1,389.4 | 859.6 | 1.62 |
| tree | 274.7 | 97.5 | 2.82 | 2,401.1 | 1,328.8 | 1.81 |
| lookup | 366.4 | 234.1 | 1.57 | 5,453.0 | 3,332.4 | 1.64 |
| active | 280.3 | 235.1 | 1.19 | 4,655.8 | 3,369.8 | 1.38 |
| snapshot | 68.3 | 50.8 | 1.34 | 2,428.9 | 2,324.5 | 1.04 |
| hash | 48.3 | 112.0 | 0.43 | 832.5 | 1,559.7 | 0.53 |
| undo | 29.4 | 16.8 | 1.76 | 1,121.4 | 256.2 | 4.38 |
| journal | 24.6 | 17.7 | 1.39 | 1,326.2 | 286.0 | 4.64 |
| journal-call | 24.5 | 17.3 | 1.41 | 1,327.0 | 286.8 | 4.63 |
| table | 0.6 | 0.5 | 1.08 | 0.6 | 0.5 | 1.33 |
| lowering-lookup | 79.9 | 118.4 | 0.67 | 814.5 | 969.2 | 0.84 |
| lowering-insert | 24.0 | 60.8 | 0.39 | 318.4 | 667.1 | 0.48 |
| lowering-contains | 40.6 | 33.1 | 1.23 | 303.6 | 474.8 | 0.64 |
| lowering-words | 29.7 | 11.9 | 2.49 | 269.1 | 169.2 | 1.59 |
| lowering-tree | 10.6 | 8.1 | 1.31 | 123.4 | 86.9 | 1.42 |
| lowering-vectors | 26.4 | 23.3 | 1.13 | 256.7 | 241.5 | 1.06 |
| lowering-library | 13.5 | 6.1 | 2.21 | 102.3 | 66.1 | 1.55 |

## Compilation at `-O0`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 22.7 | 22.0 | 1.03 | - | - | - |
| minimal | 39.9 | 45.0 | 0.89 | 161.9 | 321.9 | 0.50 |
| bench | 93.9 | 119.6 | 0.78 | 289.9 | 406.9 | 0.71 |
| journal | 57.3 | 66.1 | 0.87 | 195.3 | 338.8 | 0.58 |
| journal-call | 56.0 | 65.7 | 0.85 | 195.4 | 338.8 | 0.58 |
| table | 59.1 | 79.8 | 0.74 | 175.1 | 333.3 | 0.53 |
| lowering | 113.6 | 165.8 | 0.68 | 367.1 | 469.3 | 0.78 |

## Programs at `-O3`

| Case | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (M instr) | rustc (M instr) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| minimal | 0.5 | 0.5 | 1.00 | 0.3 | 0.3 | 0.96 |
| control | 105.0 | 105.2 | 1.00 | 375.3 | 350.3 | 1.07 |
| scan | 1.8 | 13.9 | 0.13 | 31.1 | 196.3 | 0.16 |
| empty | 13.2 | 12.2 | 1.08 | 334.9 | 324.5 | 1.03 |
| rows | 20.5 | 21.9 | 0.94 | 444.0 | 444.0 | 1.00 |
| tree | 40.8 | 42.8 | 0.95 | 745.1 | 744.2 | 1.00 |
| lookup | 28.0 | 23.7 | 1.18 | 438.6 | 429.2 | 1.02 |
| active | 19.0 | 23.5 | 0.81 | 426.2 | 465.4 | 0.92 |
| snapshot | 45.2 | 45.1 | 1.00 | 2,246.2 | 2,244.5 | 1.00 |
| hash | 18.5 | 14.6 | 1.27 | 400.4 | 316.6 | 1.26 |
| undo | 12.8 | 11.3 | 1.13 | 157.8 | 160.6 | 0.98 |
| journal | 11.9 | 10.2 | 1.16 | 158.4 | 160.4 | 0.99 |
| journal-call | 11.9 | 10.3 | 1.16 | 159.0 | 161.2 | 0.99 |
| table | 0.5 | 0.5 | 1.02 | 0.3 | 0.3 | 0.95 |
| lowering-lookup | 30.6 | 30.1 | 1.02 | 127.5 | 120.1 | 1.06 |
| lowering-insert | 10.3 | 9.8 | 1.04 | 98.2 | 87.9 | 1.12 |
| lowering-contains | 4.5 | 5.6 | 0.80 | 96.5 | 102.0 | 0.95 |
| lowering-words | 2.5 | 2.6 | 0.96 | 36.6 | 46.8 | 0.78 |
| lowering-tree | 3.8 | 4.7 | 0.83 | 31.7 | 37.8 | 0.84 |
| lowering-vectors | 5.4 | 4.9 | 1.11 | 48.9 | 45.7 | 1.07 |
| lowering-library | 2.8 | 2.9 | 0.95 | 21.8 | 21.9 | 1.00 |

## Compilation at `-O3`

| Source | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | urustc (KB of text) | rustc (KB of text) | Ratio ↓ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| models | 24.6 | 22.4 | 1.09 | - | - | - |
| minimal | 46.1 | 49.5 | 0.93 | 161.3 | 321.5 | 0.50 |
| bench | 240.1 | 427.8 | 0.56 | 199.5 | 351.2 | 0.57 |
| journal | 84.2 | 109.0 | 0.77 | 171.4 | 328.2 | 0.52 |
| journal-call | 84.6 | 109.7 | 0.77 | 171.5 | 328.3 | 0.52 |
| table | 64.4 | 89.6 | 0.72 | 172.1 | 332.4 | 0.52 |
| lowering | 387.2 | 694.2 | 0.56 | 229.4 | 372.4 | 0.62 |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53194760150) · [Results](results.json)
