# simdjson benchmarks

Compiler: `5ce4131479d1740964e6999beb97132704a54445` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 6.917× | 3.183× | 6.463× | 2.961× |
| scalar | twitter.json | 1.026× | 0.923× | 1.026× | 0.923× |
| scalar | citm_catalog.json | 1.071× | 1.054× | 1.071× | 1.054× |
| sse | Compile | 6.723× | 3.235× | 6.469× | 3.141× |
| sse | twitter.json | 1.017× | 0.995× | 1.018× | 0.995× |
| sse | citm_catalog.json | 0.997× | 1.028× | 0.997× | 1.028× |

Calibration variation above 2%: scalar Compile clang wall A/A before: 0.977×. No observations are dropped.

## Toolchains

- cppgm: urc 0.14.2 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/49243284047)
