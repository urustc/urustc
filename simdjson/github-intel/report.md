# simdjson benchmarks

Compiler: `42e918baec98e52dd1c54dca7a403805d4b6403a` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified simdjson v5.1.1 (`40a686ab89dc5ee58ec10d0514dd5c99abbc472b`), C++17 `-O3 -g0 -DNDEBUG`. Each backend is compiled separately; the SSE profile enables `-mpopcnt` for all three compilers. Compile times cover `src/simdjson.cpp` to an object; runtime covers repeated DOM parsing of hot input with a reused parser. One GCC-built driver per backend isolates library code generation. All three libraries produce identical canonical JSON for both inputs.

Ratios are reference time / cppgm time: **higher is better**. Medians of paired ABBA/BAAB block ratios; A/A calibration before and after each comparison.

| Backend | Measurement | vs GCC CPU | vs Clang CPU | vs GCC wall | vs Clang wall |
|---|---|---:|---:|---:|---:|
| scalar | Compile | 6.511× | 3.022× | 6.394× | 2.962× |
| scalar | twitter.json | 1.150× | 1.035× | 1.150× | 1.035× |
| scalar | citm_catalog.json | 1.130× | 1.112× | 1.129× | 1.112× |
| sse | Compile | 6.365× | 3.071× | 6.211× | 3.055× |
| sse | twitter.json | 1.024× | 0.999× | 1.023× | 0.999× |
| sse | citm_catalog.json | 1.006× | 1.043× | 1.006× | 1.043× |

Calibration variation above 2%: sse twitter.json clang cpu A/A after: 1.033×; sse twitter.json clang wall A/A after: 1.033×. No observations are dropped.

## Toolchains

- cppgm: urc 0.15.5 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results and per-block ratios](results.json) · [Provenance and header hashes](metadata.json) · [Compile observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50920364835)
