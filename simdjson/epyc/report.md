# simdjson benchmarks

Compiler: `9477c250686d63e227c28dac29b68090e76582a0` · CPU: AMD EPYC 7763 64-Core Processor

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 6.831× | 3.539× | 6.636× | 3.462× |
| scalar | twitter.json | 1.126× | 1.039× | 1.126× | 1.039× |
| scalar | citm_catalog.json | 1.045× | 1.068× | 1.045× | 1.067× |
| sse | Compile | 6.700× | 3.784× | 6.544× | 3.738× |
| sse | twitter.json | 1.032× | 1.019× | 1.032× | 1.019× |
| sse | citm_catalog.json | 1.040× | 1.022× | 1.040× | 1.023× |

Calibration variation above 2%: scalar citm_catalog.json gcc cpu A/A after: 0.978×; scalar citm_catalog.json gcc wall A/A after: 0.978×. No observations are dropped.

## Toolchains

- cppgm: urc 0.15.7 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50994538316)
