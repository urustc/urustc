# simdjson benchmarks

Compiler: `789542cbbe959ac1a83c9a3ae189fbc13360f4cd` · CPU: AMD EPYC 9V74 80-Core Processor

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 6.775× | 3.219× | 6.421× | 3.075× |
| scalar | twitter.json | 1.070× | 1.076× | 1.070× | 1.076× |
| scalar | citm_catalog.json | 1.049× | 1.168× | 1.049× | 1.169× |
| sse | Compile | 6.632× | 3.344× | 6.371× | 3.255× |
| sse | twitter.json | 1.028× | 1.019× | 1.028× | 1.019× |
| sse | citm_catalog.json | 1.035× | 1.030× | 1.036× | 1.030× |

Calibration variation above 2%: scalar citm_catalog.json gcc cpu A/A before: 1.021×; scalar citm_catalog.json gcc wall A/A before: 1.021×. No observations are dropped.

## Toolchains

- cppgm: urc 0.15.6 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50959888631)
