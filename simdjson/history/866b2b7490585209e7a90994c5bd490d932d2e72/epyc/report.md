# simdjson benchmarks

Compiler: `866b2b7490585209e7a90994c5bd490d932d2e72` · CPU: AMD EPYC 7763 64-Core Processor

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 6.824× | 3.528× | 6.609× | 3.435× |
| scalar | twitter.json | 1.128× | 1.028× | 1.128× | 1.028× |
| scalar | citm_catalog.json | 1.009× | 1.073× | 1.009× | 1.072× |
| sse | Compile | 6.665× | 3.764× | 6.521× | 3.671× |
| sse | twitter.json | 1.035× | 1.024× | 1.035× | 1.024× |
| sse | citm_catalog.json | 1.040× | 1.022× | 1.040× | 1.022× |

Calibration variation above 2%: none. No observations are dropped.

## Toolchains

- cppgm: urc 0.15.8 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51164782021)
