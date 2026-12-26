# simdjson benchmarks

Compiler: `18b59250a409f95841f5ea0e9d02cf73e816c902` · CPU: INTEL(R) XEON(R) PLATINUM 8573C

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 6.792× | 3.153× | 6.635× | 3.080× |
| scalar | twitter.json | 1.192× | 1.062× | 1.192× | 1.062× |
| scalar | citm_catalog.json | 1.127× | 1.111× | 1.127× | 1.111× |
| sse | Compile | 6.575× | 3.229× | 6.341× | 3.110× |
| sse | twitter.json | 1.018× | 1.013× | 1.018× | 1.013× |
| sse | citm_catalog.json | 1.019× | 1.093× | 1.019× | 1.093× |

Calibration variation above 2%: none. No observations are dropped.

## Toolchains

- cppgm: urc 0.16.2 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51864155069)
