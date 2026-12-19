# simdjson benchmarks

Compiler: `234c0711fdcabba951af0b0316d2c33b7ec3202d` · CPU: AMD EPYC 7763 64-Core Processor

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.227× | 3.784× | 6.846× | 3.601× |
| scalar | twitter.json | 1.092× | 1.001× | 1.092× | 1.001× |
| scalar | citm_catalog.json | 1.008× | 1.075× | 1.008× | 1.075× |
| sse | Compile | 7.005× | 3.950× | 6.847× | 3.864× |
| sse | twitter.json | 1.020× | 1.004× | 1.020× | 1.004× |
| sse | citm_catalog.json | 1.010× | 0.999× | 1.010× | 0.998× |

Calibration variation above 2%: scalar twitter.json clang cpu A/A before: 1.024×; scalar twitter.json clang wall A/A before: 1.024×; scalar citm_catalog.json gcc cpu A/A after: 1.035×; scalar citm_catalog.json gcc wall A/A after: 1.036×. No observations are dropped.

## Toolchains

- cppgm: urc 0.14.7 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50502673873)
