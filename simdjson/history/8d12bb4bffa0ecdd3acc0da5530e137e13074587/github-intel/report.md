# simdjson benchmarks

Compiler: `8d12bb4bffa0ecdd3acc0da5530e137e13074587` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 6.885× | 3.164× | 6.763× | 3.110× |
| scalar | twitter.json | 1.025× | 0.918× | 1.025× | 0.918× |
| scalar | citm_catalog.json | 1.075× | 1.053× | 1.075× | 1.053× |
| sse | Compile | 6.682× | 3.186× | 6.529× | 3.116× |
| sse | twitter.json | 1.022× | 0.991× | 1.022× | 0.991× |
| sse | citm_catalog.json | 0.994× | 1.024× | 0.994× | 1.024× |

Calibration variation above 2%: none. No observations are dropped.

## Toolchains

- cppgm: urc 0.14.2 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/49327233373)
