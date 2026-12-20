# Benchmark measurement age

Compared with main [`6d448031f`](https://github.com/urustc/urustc/commit/6d448031fa3a478a6fb0a0231d61e738939b31b7).

An asterisk marks a result at least 10 commits behind main, or outside its history. A gray `stale` badge replaces the speedup at 100 commits behind main. Commit distance includes documentation and workflow changes; it does not establish a performance change. Missing measurements remain `n/m`. The metric value and its performance color are retained.

| Workload | Host | CPU | Measured commit | Commit date (UTC) | Age | Results |
|---|---|---|---|---|---|---|
| Public programs | EPYC | AMD EPYC 7763 64-Core Processor | [`e73996f7d`](https://github.com/urustc/urustc/commit/e73996f7dadecdecf100166fd84e71ae395127d5) | 2026-12-20T01:24:37Z | 8 commits | [Results](epyc/report.md) |
| cppgm | EPYC | AMD EPYC 9V45 96-Core Processor | [`e73996f7d`](https://github.com/urustc/urustc/commit/e73996f7dadecdecf100166fd84e71ae395127d5) | 2026-12-20T01:24:37Z | 8 commits | [Results](epyc/self-build.md) |
| index-cpp | EPYC | AMD EPYC 9V74 80-Core Processor | [`af0499db3`](https://github.com/urustc/urustc/commit/af0499db322ce6ed4f8746ae337c0563a44952c1) | 2026-12-19T14:00:10Z | 16 commits | [Results](index-cpp/epyc/report.md) |
| simdjson | EPYC | AMD EPYC 7763 64-Core Processor | [`e73996f7d`](https://github.com/urustc/urustc/commit/e73996f7dadecdecf100166fd84e71ae395127d5) | 2026-12-20T01:24:37Z | 8 commits | [Results](simdjson/epyc/report.md) |
| godot | EPYC | AMD EPYC 9V74 80-Core Processor | [`001fa1df8`](https://github.com/urustc/urustc/commit/001fa1df897a3652c297f031fffcb0b67cc8f60c) | 2026-12-20T00:46:05Z | 9 commits | [Results](godot/epyc/report.md) |
| boost/o3 | EPYC | AMD EPYC 9V74 80-Core Processor | [`e73996f7d`](https://github.com/urustc/urustc/commit/e73996f7dadecdecf100166fd84e71ae395127d5) | 2026-12-20T01:24:37Z | 8 commits | [Results](boost/o3/epyc/report.md) |
| internal | EPYC | AMD EPYC 9V45 96-Core Processor | [`e73996f7d`](https://github.com/urustc/urustc/commit/e73996f7dadecdecf100166fd84e71ae395127d5) | 2026-12-20T01:24:37Z | 8 commits | [Results](internal/epyc/report.md) |
| wasm | EPYC | AMD EPYC 9V45 96-Core Processor | [`f66f2a25a`](https://github.com/urustc/urustc/commit/f66f2a25a0f239d3be4e85bf7c66a3b4530133f1) | 2026-12-19T08:00:46Z | 17 commits | [Results](wasm/epyc/report.md) |
| wasm-selfbuild | EPYC | AMD EPYC 9V74 80-Core Processor | [`e73996f7d`](https://github.com/urustc/urustc/commit/e73996f7dadecdecf100166fd84e71ae395127d5) | 2026-12-20T01:24:37Z | 8 commits | [Results](wasm-selfbuild/epyc/report.md) |
| Public programs | CI Intel | Intel(R) Xeon(R) 6975P-C | [`001fa1df8`](https://github.com/urustc/urustc/commit/001fa1df897a3652c297f031fffcb0b67cc8f60c) | 2026-12-20T00:46:05Z | 9 commits | [Results](github-intel/report.md) |
| cppgm | CI Intel | INTEL(R) XEON(R) PLATINUM 8573C | [`f66f2a25a`](https://github.com/urustc/urustc/commit/f66f2a25a0f239d3be4e85bf7c66a3b4530133f1) | 2026-12-19T08:00:46Z | 17 commits | [Results](github-intel/self-build.md) |
| index-cpp | CI Intel | Intel(R) Xeon(R) 6975P-C | [`e73996f7d`](https://github.com/urustc/urustc/commit/e73996f7dadecdecf100166fd84e71ae395127d5) | 2026-12-20T01:24:37Z | 8 commits | [Results](index-cpp/github-intel/report.md) |
| simdjson | CI Intel | Intel(R) Xeon(R) 6975P-C | [`001fa1df8`](https://github.com/urustc/urustc/commit/001fa1df897a3652c297f031fffcb0b67cc8f60c) | 2026-12-20T00:46:05Z | 9 commits | [Results](simdjson/github-intel/report.md) |
| godot | CI Intel | Intel(R) Xeon(R) 6975P-C | [`e73996f7d`](https://github.com/urustc/urustc/commit/e73996f7dadecdecf100166fd84e71ae395127d5) | 2026-12-20T01:24:37Z | 8 commits | [Results](godot/github-intel/report.md) |
| boost/o3 | CI Intel | Intel(R) Xeon(R) 6975P-C | [`234c0711f`](https://github.com/urustc/urustc/commit/234c0711fdcabba951af0b0316d2c33b7ec3202d) | 2026-12-19T14:47:44Z | 15 commits | [Results](boost/o3/github-intel/report.md) |
| internal | CI Intel | INTEL(R) XEON(R) PLATINUM 8573C | [`6a48f5910`](https://github.com/urustc/urustc/commit/6a48f5910f0da77a36c26d3ed7281330942deaf7) | 2026-12-20T05:07:39Z | 3 commits | [Results](internal/github-intel/report.md) |
| wasm | CI Intel | INTEL(R) XEON(R) PLATINUM 8573C | [`e73996f7d`](https://github.com/urustc/urustc/commit/e73996f7dadecdecf100166fd84e71ae395127d5) | 2026-12-20T01:24:37Z | 8 commits | [Results](wasm/github-intel/report.md) |
| wasm-selfbuild | CI Intel | Intel(R) Xeon(R) 6975P-C | [`234c0711f`](https://github.com/urustc/urustc/commit/234c0711fdcabba951af0b0316d2c33b7ec3202d) | 2026-12-19T14:47:44Z | 15 commits | [Results](wasm-selfbuild/github-intel/report.md) |
| Backend performance | x86-64 | AMD EPYC 7763 64-Core Processor | [`e73996f7d`](https://github.com/urustc/urustc/commit/e73996f7dadecdecf100166fd84e71ae395127d5) | 2026-12-20T01:24:37Z | 8 commits | [Results](backend/x86_64-linux-gnu/report.md) |
| Backend performance | WASI | INTEL(R) XEON(R) PLATINUM 8573C | [`e73996f7d`](https://github.com/urustc/urustc/commit/e73996f7dadecdecf100166fd84e71ae395127d5) | 2026-12-20T01:24:37Z | 8 commits | [Results](backend/wasm32-wasip1/report.md) |
