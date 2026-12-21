# simdjson benchmarks

Compiler: `67c4f755bdfafb2123ecdc66548685c944a38ce4` · CPU: AMD EPYC 7763 64-Core Processor

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 6.859× | 3.608× | 6.664× | 3.517× |
| scalar | twitter.json | 1.131× | 1.024× | 1.131× | 1.024× |
| scalar | citm_catalog.json | 0.993× | 1.087× | 0.993× | 1.087× |
| sse | Compile | 6.756× | 3.816× | 6.589× | 3.739× |
| sse | twitter.json | 1.028× | 1.028× | 1.028× | 1.028× |
| sse | citm_catalog.json | 1.039× | 1.020× | 1.039× | 1.020× |

Calibration variation above 2%: none. No observations are dropped.

## Toolchains

- cppgm: urc 0.15.4 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50806026466)
