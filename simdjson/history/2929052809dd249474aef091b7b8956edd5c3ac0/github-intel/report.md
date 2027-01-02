# simdjson benchmarks

Compiler: `2929052809dd249474aef091b7b8956edd5c3ac0` · CPU: Intel(R) Xeon(R) 6973P-C

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.228× | 3.327× | 6.784× | 3.118× |
| scalar | twitter.json | 1.084× | 0.970× | 1.084× | 0.970× |
| scalar | citm_catalog.json | 1.124× | 1.096× | 1.124× | 1.096× |
| sse | Compile | 6.993× | 3.336× | 6.718× | 3.311× |
| sse | twitter.json | 1.035× | 1.007× | 1.035× | 1.007× |
| sse | citm_catalog.json | 1.025× | 1.089× | 1.025× | 1.089× |

Calibration variation above 2%: sse Compile gcc cpu A/A after: 0.972×; sse Compile gcc wall A/A after: 0.976×. No observations are dropped.

## Toolchains

- cppgm: urc 0.19.1 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53255742887)
