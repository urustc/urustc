# simdjson benchmarks

Compiler: `001fa1df897a3652c297f031fffcb0b67cc8f60c` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 5.773× | 2.675× | 5.486× | 2.567× |
| scalar | twitter.json | 1.010× | 0.909× | 1.010× | 0.909× |
| scalar | citm_catalog.json | 0.658× | 0.648× | 0.658× | 0.648× |
| sse | Compile | 5.745× | 2.800× | 5.592× | 2.789× |
| sse | twitter.json | 1.039× | 1.014× | 1.039× | 1.014× |
| sse | citm_catalog.json | 1.010× | 1.051× | 1.010× | 1.051× |

Calibration variation above 2%: none. No observations are dropped.

## Toolchains

- cppgm: urc 0.14.8 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50562709296)
