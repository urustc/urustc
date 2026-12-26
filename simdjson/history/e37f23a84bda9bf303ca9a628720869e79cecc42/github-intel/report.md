# simdjson benchmarks

Compiler: `e37f23a84bda9bf303ca9a628720869e79cecc42` · CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.218× | 3.456× | 7.106× | 3.391× |
| scalar | twitter.json | 1.118× | 1.072× | 1.118× | 1.072× |
| scalar | citm_catalog.json | 1.118× | 1.158× | 1.118× | 1.158× |
| sse | Compile | 7.014× | 3.585× | 6.876× | 3.514× |
| sse | twitter.json | 1.061× | 1.021× | 1.061× | 1.021× |
| sse | citm_catalog.json | 1.036× | 1.023× | 1.036× | 1.024× |

Calibration variation above 2%: scalar twitter.json gcc cpu A/A after: 0.976×; scalar twitter.json gcc wall A/A after: 0.976×. No observations are dropped.

## Toolchains

- cppgm: urc 0.17.0 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51965126388)
