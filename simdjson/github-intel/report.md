# simdjson benchmarks

Compiler: `78fa4725f9475ce43cbd307f43c1eb7885dc605e` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 6.917× | 3.191× | 6.624× | 3.148× |
| scalar | twitter.json | 1.023× | 0.920× | 1.023× | 0.920× |
| scalar | citm_catalog.json | 1.073× | 1.061× | 1.073× | 1.061× |
| sse | Compile | 6.675× | 3.191× | 6.591× | 3.212× |
| sse | twitter.json | 1.017× | 0.990× | 1.017× | 0.990× |
| sse | citm_catalog.json | 1.000× | 1.034× | 1.000× | 1.034× |

Calibration variation above 2%: none. No observations are dropped.

## Toolchains

- cppgm: urc 0.14.5 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/49605817601)
