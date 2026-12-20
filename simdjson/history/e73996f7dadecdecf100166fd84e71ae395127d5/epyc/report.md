# simdjson benchmarks

Compiler: `e73996f7dadecdecf100166fd84e71ae395127d5` · CPU: AMD EPYC 7763 64-Core Processor

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 6.208× | 3.218× | 6.075× | 3.091× |
| scalar | twitter.json | 1.038× | 0.949× | 1.038× | 0.949× |
| scalar | citm_catalog.json | 0.669× | 0.704× | 0.669× | 0.704× |
| sse | Compile | 6.144× | 3.465× | 6.065× | 3.374× |
| sse | twitter.json | 1.023× | 1.013× | 1.023× | 1.013× |
| sse | citm_catalog.json | 1.034× | 1.014× | 1.034× | 1.014× |

Calibration variation above 2%: scalar Compile gcc wall A/A before: 0.977×; scalar Compile gcc wall A/A after: 1.020×; scalar twitter.json clang cpu A/A before: 1.025×; scalar twitter.json clang wall A/A before: 1.025×; scalar citm_catalog.json gcc cpu A/A before: 1.021×; scalar citm_catalog.json gcc cpu A/A after: 0.971×; scalar citm_catalog.json gcc wall A/A before: 1.021×; scalar citm_catalog.json gcc wall A/A after: 0.971×; sse citm_catalog.json gcc cpu A/A before: 0.973×; sse citm_catalog.json gcc wall A/A before: 0.971×. No observations are dropped.

## Toolchains

- cppgm: urc 0.14.8 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50567680370)
