# simdjson benchmarks

Compiler: `e5c829ec2633a8d11e0d06f15dc9d976db18b9c1` · CPU: AMD EPYC 9V74 80-Core Processor

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.311× | 3.373× | 6.779× | 3.207× |
| scalar | twitter.json | 1.032× | 1.032× | 1.032× | 1.032× |
| scalar | citm_catalog.json | 0.964× | 1.068× | 0.964× | 1.068× |
| sse | Compile | 6.892× | 3.455× | 6.644× | 3.373× |
| sse | twitter.json | 1.011× | 1.019× | 1.011× | 1.019× |
| sse | citm_catalog.json | 0.991× | 1.006× | 0.991× | 1.006× |

Calibration variation above 2%: scalar twitter.json gcc cpu A/A after: 0.973×; scalar twitter.json gcc wall A/A after: 0.973×. No observations are dropped.

## Toolchains

- cppgm: cppgm 0.13.9 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/49200625083)
