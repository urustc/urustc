# simdjson benchmarks

Compiler: `3b71d8107985c128f1ca293f179417a0be0dde18` · CPU: AMD EPYC 9V74 80-Core Processor

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.235× | 3.409× | 6.744× | 3.172× |
| scalar | twitter.json | 1.039× | 1.028× | 1.039× | 1.028× |
| scalar | citm_catalog.json | 0.962× | 1.068× | 0.962× | 1.068× |
| sse | Compile | 6.892× | 3.464× | 6.644× | 3.373× |
| sse | twitter.json | 1.014× | 1.006× | 1.014× | 1.006× |
| sse | citm_catalog.json | 1.006× | 1.007× | 1.006× | 1.007× |

Calibration variation above 2%: none. No observations are dropped.

## Toolchains

- cppgm: urc 0.14.1 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/49231396938)
