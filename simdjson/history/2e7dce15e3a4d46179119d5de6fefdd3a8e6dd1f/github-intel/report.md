# simdjson benchmarks

Compiler: `2e7dce15e3a4d46179119d5de6fefdd3a8e6dd1f` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 6.858× | 3.187× | 6.463× | 3.031× |
| scalar | twitter.json | 1.155× | 1.035× | 1.155× | 1.035× |
| scalar | citm_catalog.json | 1.131× | 1.116× | 1.131× | 1.116× |
| sse | Compile | 6.691× | 3.212× | 6.297× | 3.055× |
| sse | twitter.json | 1.031× | 1.010× | 1.031× | 1.010× |
| sse | citm_catalog.json | 1.018× | 1.057× | 1.018× | 1.057× |

Calibration variation above 2%: none. No observations are dropped.

## Toolchains

- cppgm: urc 0.16.0 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51576787642)
