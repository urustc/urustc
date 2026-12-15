# simdjson benchmarks

Compiler: `069122bb3d491f470a833522feeac5bc5af0d313` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 6.961× | 3.241× | 6.799× | 3.141× |
| scalar | twitter.json | 1.021× | 0.926× | 1.021× | 0.926× |
| scalar | citm_catalog.json | 1.074× | 1.051× | 1.074× | 1.051× |
| sse | Compile | 6.759× | 3.206× | 6.486× | 3.176× |
| sse | twitter.json | 1.013× | 0.988× | 1.013× | 0.988× |
| sse | citm_catalog.json | 0.995× | 1.027× | 0.995× | 1.027× |

Calibration variation above 2%: scalar Compile gcc cpu A/A after: 0.978×. No observations are dropped.

## Toolchains

- cppgm: urc 0.14.4 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/49475905390)
