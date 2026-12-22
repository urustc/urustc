# simdjson benchmarks

Compiler: `c3803b826e8be30ec5ad3727dcca95cb74699e07` · CPU: AMD EPYC 9V74 80-Core Processor

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 6.986× | 3.333× | 6.565× | 3.193× |
| scalar | twitter.json | 1.087× | 1.060× | 1.088× | 1.060× |
| scalar | citm_catalog.json | 1.055× | 1.176× | 1.055× | 1.176× |
| sse | Compile | 6.799× | 3.426× | 6.524× | 3.283× |
| sse | twitter.json | 1.031× | 1.021× | 1.031× | 1.021× |
| sse | citm_catalog.json | 1.030× | 1.023× | 1.030× | 1.023× |

Calibration variation above 2%: scalar citm_catalog.json clang cpu A/A before: 1.023×; scalar citm_catalog.json clang wall A/A before: 1.023×. No observations are dropped.

## Toolchains

- cppgm: urc 0.15.6 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50957530582)
