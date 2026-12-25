# simdjson benchmarks

Compiler: `673fb43de475dfdff9623a74b5c2f6f527c008c3` · CPU: AMD EPYC 9V74 80-Core Processor

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.138× | 3.357× | 6.989× | 3.312× |
| scalar | twitter.json | 1.073× | 1.056× | 1.073× | 1.056× |
| scalar | citm_catalog.json | 1.041× | 1.167× | 1.041× | 1.167× |
| sse | Compile | 6.901× | 3.462× | 6.527× | 3.298× |
| sse | twitter.json | 1.027× | 1.012× | 1.027× | 1.012× |
| sse | citm_catalog.json | 1.038× | 1.035× | 1.038× | 1.035× |

Calibration variation above 2%: sse Compile clang wall A/A after: 1.025×; sse twitter.json clang cpu A/A after: 0.979×; sse twitter.json clang wall A/A after: 0.979×. No observations are dropped.

## Toolchains

- cppgm: urc 0.16.2 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51842999843)
