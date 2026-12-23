# simdjson benchmarks

Compiler: `e0587e98bfd0134f26d4345c32466593186ebf33` · CPU: INTEL(R) XEON(R) PLATINUM 8573C

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 6.411× | 3.063× | 6.143× | 2.943× |
| scalar | twitter.json | 1.186× | 1.066× | 1.186× | 1.066× |
| scalar | citm_catalog.json | 1.138× | 1.112× | 1.138× | 1.112× |
| sse | Compile | 6.385× | 3.126× | 6.185× | 3.043× |
| sse | twitter.json | 1.005× | 1.009× | 1.005× | 1.010× |
| sse | citm_catalog.json | 0.998× | 1.027× | 0.998× | 1.027× |

Calibration variation above 2%: none. No observations are dropped.

## Toolchains

- cppgm: urc 0.15.9 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51314049146)
