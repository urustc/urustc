# simdjson benchmarks

Compiler: `6a48f5910f0da77a36c26d3ed7281330942deaf7` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 6.522× | 2.993× | 6.184× | 2.822× |
| scalar | twitter.json | 1.134× | 1.019× | 1.134× | 1.019× |
| scalar | citm_catalog.json | 1.114× | 1.100× | 1.114× | 1.100× |
| sse | Compile | 6.396× | 3.074× | 6.094× | 2.910× |
| sse | twitter.json | 1.041× | 1.013× | 1.041× | 1.013× |
| sse | citm_catalog.json | 1.017× | 1.052× | 1.017× | 1.052× |

Calibration variation above 2%: scalar Compile clang wall A/A before: 1.025×. No observations are dropped.

## Toolchains

- cppgm: urc 0.14.9 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50585718305)
