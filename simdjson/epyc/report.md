# simdjson benchmarks

Compiler: `eba5024796d0ba2458b90cb8ed653b9713fa8771` · CPU: AMD EPYC 9V45 96-Core Processor

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.628× | 3.339× | 7.262× | 3.184× |
| scalar | twitter.json | 1.061× | 1.047× | 1.061× | 1.047× |
| scalar | citm_catalog.json | 1.059× | 1.050× | 1.059× | 1.050× |
| sse | Compile | 7.276× | 3.280× | 6.990× | 3.116× |
| sse | twitter.json | 1.034× | 1.027× | 1.034× | 1.027× |
| sse | citm_catalog.json | 1.011× | 1.057× | 1.011× | 1.057× |

Calibration variation above 2%: scalar Compile clang wall A/A after: 0.977×; scalar twitter.json gcc cpu A/A after: 0.976×; scalar twitter.json gcc wall A/A after: 0.975×; scalar citm_catalog.json gcc cpu A/A after: 0.964×; scalar citm_catalog.json gcc wall A/A after: 0.964×; sse citm_catalog.json gcc cpu A/A before: 0.947×; sse citm_catalog.json gcc wall A/A before: 0.947×; sse citm_catalog.json clang cpu A/A before: 0.970×; sse citm_catalog.json clang wall A/A before: 0.970×. No observations are dropped.

## Toolchains

- cppgm: urc 0.16.1 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51600828495)
