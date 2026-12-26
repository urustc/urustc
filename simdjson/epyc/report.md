# simdjson benchmarks

Compiler: `86c82ad8d7b26c118e57cb88064a9fee371e9a58` · CPU: AMD EPYC 7763 64-Core Processor

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.232× | 3.712× | 7.049× | 3.643× |
| scalar | twitter.json | 1.147× | 1.048× | 1.147× | 1.048× |
| scalar | citm_catalog.json | 1.037× | 1.116× | 1.037× | 1.116× |
| sse | Compile | 7.111× | 4.000× | 6.923× | 3.961× |
| sse | twitter.json | 1.037× | 1.024× | 1.037× | 1.024× |
| sse | citm_catalog.json | 1.049× | 1.031× | 1.049× | 1.031× |

Calibration variation above 2%: scalar citm_catalog.json gcc wall A/A before: 0.979×. No observations are dropped.

## Toolchains

- cppgm: urc 0.17.0 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51958269902)
