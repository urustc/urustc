# simdjson benchmarks

Compiler: `f66f2a25a0f239d3be4e85bf7c66a3b4530133f1` · CPU: AMD EPYC 9V74 80-Core Processor

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.298× | 3.376× | 6.745× | 3.172× |
| scalar | twitter.json | 1.034× | 1.026× | 1.034× | 1.026× |
| scalar | citm_catalog.json | 0.963× | 1.072× | 0.963× | 1.072× |
| sse | Compile | 6.904× | 3.485× | 6.642× | 3.373× |
| sse | twitter.json | 1.018× | 1.001× | 1.018× | 1.001× |
| sse | citm_catalog.json | 1.006× | 1.005× | 1.006× | 1.005× |

Calibration variation above 2%: sse citm_catalog.json clang cpu A/A after: 1.050×; sse citm_catalog.json clang wall A/A after: 1.050×. No observations are dropped.

## Toolchains

- cppgm: urc 0.14.6 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50464197108)
