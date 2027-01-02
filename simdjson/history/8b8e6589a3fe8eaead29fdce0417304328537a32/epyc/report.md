# simdjson benchmarks

Compiler: `8b8e6589a3fe8eaead29fdce0417304328537a32` · CPU: AMD EPYC 9V45 96-Core Processor

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 7.202× | 3.272× | 6.721× | 3.040× |
| scalar | twitter.json | 0.924× | 0.892× | 0.924× | 0.892× |
| scalar | citm_catalog.json | 1.067× | 1.059× | 1.067× | 1.059× |
| sse | Compile | 6.931× | 3.281× | 6.875× | 3.222× |
| sse | twitter.json | 1.017× | 0.985× | 1.017× | 0.985× |
| sse | citm_catalog.json | 1.025× | 1.072× | 1.025× | 1.072× |

Calibration variation above 2%: scalar Compile gcc cpu A/A before: 1.027×; scalar Compile gcc wall A/A before: 1.027×; sse Compile clang cpu A/A after: 0.960×; sse Compile clang wall A/A after: 0.965×; sse twitter.json gcc cpu A/A before: 0.977×; sse twitter.json gcc wall A/A before: 0.977×; sse twitter.json clang cpu A/A before: 0.961×; sse twitter.json clang wall A/A before: 0.961×; sse citm_catalog.json gcc cpu A/A after: 0.972×; sse citm_catalog.json gcc wall A/A after: 0.972×. No observations are dropped.

## Toolchains

- cppgm: urc 0.19.1 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53243962393)
