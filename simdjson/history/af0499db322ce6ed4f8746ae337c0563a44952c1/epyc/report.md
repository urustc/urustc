# simdjson benchmarks

Compiler: `af0499db322ce6ed4f8746ae337c0563a44952c1` · CPU: AMD EPYC 9V74 80-Core Processor

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.344× | 3.447× | 7.026× | 3.242× |
| scalar | twitter.json | 1.031× | 1.030× | 1.031× | 1.030× |
| scalar | citm_catalog.json | 0.960× | 1.070× | 0.960× | 1.070× |
| sse | Compile | 7.099× | 3.539× | 6.673× | 3.431× |
| sse | twitter.json | 1.014× | 0.998× | 1.014× | 0.998× |
| sse | citm_catalog.json | 1.009× | 1.005× | 1.009× | 1.005× |

Calibration variation above 2%: scalar Compile clang wall A/A before: 0.978×. No observations are dropped.

## Toolchains

- cppgm: urc 0.14.7 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50497786039)
