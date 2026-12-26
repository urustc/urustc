# simdjson benchmarks

Compiler: `0afb8a87699a9d1057489fc9a41bb4eb6d9b83c4` · CPU: AMD EPYC 9V74 80-Core Processor

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.152× | 3.362× | 7.023× | 3.311× |
| scalar | twitter.json | 1.078× | 1.062× | 1.078× | 1.062× |
| scalar | citm_catalog.json | 1.036× | 1.162× | 1.036× | 1.162× |
| sse | Compile | 6.917× | 3.435× | 6.789× | 3.402× |
| sse | twitter.json | 1.030× | 1.016× | 1.029× | 1.016× |
| sse | citm_catalog.json | 1.038× | 1.039× | 1.038× | 1.039× |

Calibration variation above 2%: scalar Compile gcc cpu A/A before: 0.970×; scalar Compile gcc wall A/A before: 0.970×; scalar Compile clang wall A/A before: 1.022×; sse Compile gcc wall A/A before: 0.960×. No observations are dropped.

## Toolchains

- cppgm: urc 0.16.3 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51878710923)
