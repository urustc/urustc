# Benchmark measurement age

Compared with main [`d108bbbd6`](https://github.com/urustc/urustc/commit/d108bbbd621fc5c84179950cbcf1fe19645076b3).

An asterisk marks a result at least 10 commits behind main, or outside its history. A gray `stale` badge replaces the speedup at 100 commits behind main. Commit distance includes documentation and workflow changes; it does not establish a performance change. Missing measurements remain `n/m`. The metric value and its performance color are retained.

| Workload | Host | CPU | Measured commit | Commit date (UTC) | Age | Results |
|---|---|---|---|---|---|---|
| Public programs | EPYC | AMD EPYC 9V45 96-Core Processor | [`6d448031f`](https://github.com/urustc/urustc/commit/6d448031fa3a478a6fb0a0231d61e738939b31b7) | 2026-12-20T06:43:05Z | 11 commits | [Results](epyc/report.md) |
| cppgm | EPYC | AMD EPYC 9V74 80-Core Processor | [`d108bbbd6`](https://github.com/urustc/urustc/commit/d108bbbd621fc5c84179950cbcf1fe19645076b3) | 2026-12-20T15:40:54Z | 0 commits | [Results](epyc/self-build.md) |
| index-cpp | EPYC | AMD EPYC 9V45 96-Core Processor | [`d108bbbd6`](https://github.com/urustc/urustc/commit/d108bbbd621fc5c84179950cbcf1fe19645076b3) | 2026-12-20T15:40:54Z | 0 commits | [Results](index-cpp/epyc/report.md) |
| simdjson | EPYC | AMD EPYC 7763 64-Core Processor | [`e73996f7d`](https://github.com/urustc/urustc/commit/e73996f7dadecdecf100166fd84e71ae395127d5) | 2026-12-20T01:24:37Z | 19 commits | [Results](simdjson/epyc/report.md) |
| godot | EPYC | AMD EPYC 9V74 80-Core Processor | [`001fa1df8`](https://github.com/urustc/urustc/commit/001fa1df897a3652c297f031fffcb0b67cc8f60c) | 2026-12-20T00:46:05Z | 20 commits | [Results](godot/epyc/report.md) |
| boost/o3 | EPYC | AMD EPYC 7763 64-Core Processor | [`6a48f5910`](https://github.com/urustc/urustc/commit/6a48f5910f0da77a36c26d3ed7281330942deaf7) | 2026-12-20T05:07:39Z | 14 commits | [Results](boost/o3/epyc/report.md) |
| internal | EPYC | AMD EPYC 7763 64-Core Processor | [`d108bbbd6`](https://github.com/urustc/urustc/commit/d108bbbd621fc5c84179950cbcf1fe19645076b3) | 2026-12-20T15:40:54Z | 0 commits | [Results](internal/epyc/report.md) |
| wasm | EPYC | AMD EPYC 7763 64-Core Processor | [`d108bbbd6`](https://github.com/urustc/urustc/commit/d108bbbd621fc5c84179950cbcf1fe19645076b3) | 2026-12-20T15:40:54Z | 0 commits | [Results](wasm/epyc/report.md) |
| wasm-selfbuild | EPYC | AMD EPYC 9V74 80-Core Processor | [`6d448031f`](https://github.com/urustc/urustc/commit/6d448031fa3a478a6fb0a0231d61e738939b31b7) | 2026-12-20T06:43:05Z | 11 commits | [Results](wasm-selfbuild/epyc/report.md) |
| Public programs | CI Intel | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | [`d108bbbd6`](https://github.com/urustc/urustc/commit/d108bbbd621fc5c84179950cbcf1fe19645076b3) | 2026-12-20T15:40:54Z | 0 commits | [Results](github-intel/report.md) |
| cppgm | CI Intel | Intel(R) Xeon(R) 6975P-C | [`6d448031f`](https://github.com/urustc/urustc/commit/6d448031fa3a478a6fb0a0231d61e738939b31b7) | 2026-12-20T06:43:05Z | 11 commits | [Results](github-intel/self-build.md) |
| index-cpp | CI Intel | Intel(R) Xeon(R) 6975P-C | [`e73996f7d`](https://github.com/urustc/urustc/commit/e73996f7dadecdecf100166fd84e71ae395127d5) | 2026-12-20T01:24:37Z | 19 commits | [Results](index-cpp/github-intel/report.md) |
| simdjson | CI Intel | Intel(R) Xeon(R) 6975P-C | [`d108bbbd6`](https://github.com/urustc/urustc/commit/d108bbbd621fc5c84179950cbcf1fe19645076b3) | 2026-12-20T15:40:54Z | 0 commits | [Results](simdjson/github-intel/report.md) |
| godot | CI Intel | Intel(R) Xeon(R) 6975P-C | [`d108bbbd6`](https://github.com/urustc/urustc/commit/d108bbbd621fc5c84179950cbcf1fe19645076b3) | 2026-12-20T15:40:54Z | 0 commits | [Results](godot/github-intel/report.md) |
| boost/o3 | CI Intel | INTEL(R) XEON(R) PLATINUM 8573C | [`d108bbbd6`](https://github.com/urustc/urustc/commit/d108bbbd621fc5c84179950cbcf1fe19645076b3) | 2026-12-20T15:40:54Z | 0 commits | [Results](boost/o3/github-intel/report.md) |
| internal | CI Intel | Intel(R) Xeon(R) 6973P-C | [`6d448031f`](https://github.com/urustc/urustc/commit/6d448031fa3a478a6fb0a0231d61e738939b31b7) | 2026-12-20T06:43:05Z | 11 commits | [Results](internal/github-intel/report.md) |
| wasm | CI Intel | Intel(R) Xeon(R) 6975P-C | [`6a48f5910`](https://github.com/urustc/urustc/commit/6a48f5910f0da77a36c26d3ed7281330942deaf7) | 2026-12-20T05:07:39Z | 14 commits | [Results](wasm/github-intel/report.md) |
| wasm-selfbuild | CI Intel | INTEL(R) XEON(R) PLATINUM 8573C | [`d108bbbd6`](https://github.com/urustc/urustc/commit/d108bbbd621fc5c84179950cbcf1fe19645076b3) | 2026-12-20T15:40:54Z | 0 commits | [Results](wasm-selfbuild/github-intel/report.md) |
| Backend performance | x86-64 | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | [`d108bbbd6`](https://github.com/urustc/urustc/commit/d108bbbd621fc5c84179950cbcf1fe19645076b3) | 2026-12-20T15:40:54Z | 0 commits | [Results](backend/x86_64-linux-gnu/report.md) |
| Backend performance | WASI | AMD EPYC 7763 64-Core Processor | [`d108bbbd6`](https://github.com/urustc/urustc/commit/d108bbbd621fc5c84179950cbcf1fe19645076b3) | 2026-12-20T15:40:54Z | 0 commits | [Results](backend/wasm32-wasip1/report.md) |
