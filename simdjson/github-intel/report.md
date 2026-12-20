# simdjson benchmarks

Compiler: `6d448031fa3a478a6fb0a0231d61e738939b31b7` · CPU: INTEL(R) XEON(R) PLATINUM 8573C

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 6.537× | 3.041× | 6.402× | 2.964× |
| scalar | twitter.json | 1.156× | 1.029× | 1.157× | 1.029× |
| scalar | citm_catalog.json | 1.113× | 1.103× | 1.111× | 1.103× |
| sse | Compile | 6.355× | 3.104× | 6.194× | 2.972× |
| sse | twitter.json | 1.017× | 1.027× | 1.017× | 1.027× |
| sse | citm_catalog.json | 1.027× | 1.042× | 1.027× | 1.042× |

Calibration variation above 2%: sse twitter.json gcc cpu A/A before: 1.029×; sse twitter.json gcc wall A/A before: 1.029×; sse twitter.json clang cpu A/A after: 1.021×; sse twitter.json clang wall A/A after: 1.022×. No observations are dropped.

## Toolchains

- cppgm: urc 0.15.0 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50595318597)
