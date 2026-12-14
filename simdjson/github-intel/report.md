# simdjson benchmarks

Compiler: `3620f5602cc1878f3d8050d00ed368bd560b607a` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 6.900× | 3.177× | 6.800× | 3.109× |
| scalar | twitter.json | 1.029× | 0.923× | 1.030× | 0.923× |
| scalar | citm_catalog.json | 1.075× | 1.055× | 1.075× | 1.055× |
| sse | Compile | 6.696× | 3.191× | 6.296× | 3.025× |
| sse | twitter.json | 1.013× | 0.989× | 1.013× | 0.989× |
| sse | citm_catalog.json | 0.999× | 1.029× | 0.998× | 1.029× |

Calibration variation above 2%: none. No observations are dropped.

## Toolchains

- cppgm: urc 0.14.3 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/49331661399)
