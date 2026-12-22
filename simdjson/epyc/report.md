# simdjson benchmarks

Compiler: `d39ec895698d62a10bd96a3b712f0953f80f752b` · CPU: AMD EPYC 9V45 96-Core Processor

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 6.701× | 3.000× | 6.412× | 2.862× |
| scalar | twitter.json | 1.087× | 1.048× | 1.088× | 1.048× |
| scalar | citm_catalog.json | 1.061× | 1.064× | 1.061× | 1.064× |
| sse | Compile | 6.681× | 3.131× | 6.359× | 3.032× |
| sse | twitter.json | 1.027× | 1.038× | 1.027× | 1.038× |
| sse | citm_catalog.json | 1.014× | 1.049× | 1.015× | 1.049× |

Calibration variation above 2%: scalar twitter.json gcc cpu A/A before: 0.980×; scalar twitter.json gcc wall A/A before: 0.980×; scalar twitter.json clang wall A/A after: 1.021×. No observations are dropped.

## Toolchains

- cppgm: urc 0.15.7 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50993737526)
