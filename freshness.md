# Benchmark measurement age

Compared with main [`2e7dce15e`](https://github.com/urustc/urustc/commit/2e7dce15e3a4d46179119d5de6fefdd3a8e6dd1f).

An asterisk marks a result at least 10 commits behind main, or outside its history. A gray `stale` badge replaces the speedup at 100 commits behind main. Commit distance includes documentation and workflow changes; it does not establish a performance change. Missing measurements remain `n/m`. The metric value and its performance color are retained.

| Workload | Host | CPU | Measured commit | Commit date (UTC) | Age | Results |
|---|---|---|---|---|---|---|
| Public programs | EPYC | AMD EPYC 9V74 80-Core Processor | [`e0587e98b`](https://github.com/urustc/urustc/commit/e0587e98bfd0134f26d4345c32466593186ebf33) | 2026-12-23T10:35:53Z | 325 commits (stale badge) | [Results](epyc/report.md) |
| cppgm | EPYC | AMD EPYC 9V74 80-Core Processor | [`9477c2506`](https://github.com/urustc/urustc/commit/9477c250686d63e227c28dac29b68090e76582a0) | 2026-12-22T06:35:23Z | 339 commits (stale badge) | [Results](epyc/self-build.md) |
| index-cpp | EPYC | AMD EPYC 7763 64-Core Processor | [`e0587e98b`](https://github.com/urustc/urustc/commit/e0587e98bfd0134f26d4345c32466593186ebf33) | 2026-12-23T10:35:53Z | 325 commits (stale badge) | [Results](index-cpp/epyc/report.md) |
| simdjson | EPYC | AMD EPYC 7763 64-Core Processor | [`866b2b749`](https://github.com/urustc/urustc/commit/866b2b7490585209e7a90994c5bd490d932d2e72) | 2026-12-22T20:23:26Z | 327 commits (stale badge) | [Results](simdjson/epyc/report.md) |
| godot | EPYC | AMD EPYC 9V74 80-Core Processor | [`866b2b749`](https://github.com/urustc/urustc/commit/866b2b7490585209e7a90994c5bd490d932d2e72) | 2026-12-22T20:23:26Z | 327 commits (stale badge) | [Results](godot/epyc/report.md) |
| boost/o3 | EPYC | AMD EPYC 7763 64-Core Processor | [`866b2b749`](https://github.com/urustc/urustc/commit/866b2b7490585209e7a90994c5bd490d932d2e72) | 2026-12-22T20:23:26Z | 327 commits (stale badge) | [Results](boost/o3/epyc/report.md) |
| internal | EPYC | AMD EPYC 7763 64-Core Processor | [`e0587e98b`](https://github.com/urustc/urustc/commit/e0587e98bfd0134f26d4345c32466593186ebf33) | 2026-12-23T10:35:53Z | 325 commits (stale badge) | [Results](internal/epyc/report.md) |
| wasm | EPYC | AMD EPYC 9V74 80-Core Processor | [`e0587e98b`](https://github.com/urustc/urustc/commit/e0587e98bfd0134f26d4345c32466593186ebf33) | 2026-12-23T10:35:53Z | 325 commits (stale badge) | [Results](wasm/epyc/report.md) |
| wasm-selfbuild | EPYC | AMD EPYC 9V45 96-Core Processor | [`e0587e98b`](https://github.com/urustc/urustc/commit/e0587e98bfd0134f26d4345c32466593186ebf33) | 2026-12-23T10:35:53Z | 325 commits (stale badge) | [Results](wasm-selfbuild/epyc/report.md) |
| Public programs | CI Intel | INTEL(R) XEON(R) PLATINUM 8573C | [`d39ec8956`](https://github.com/urustc/urustc/commit/d39ec895698d62a10bd96a3b712f0953f80f752b) | 2026-12-22T06:30:08Z | 340 commits (stale badge) | [Results](github-intel/report.md) |
| cppgm | CI Intel | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | [`e0587e98b`](https://github.com/urustc/urustc/commit/e0587e98bfd0134f26d4345c32466593186ebf33) | 2026-12-23T10:35:53Z | 325 commits (stale badge) | [Results](github-intel/self-build.md) |
| index-cpp | CI Intel | INTEL(R) XEON(R) PLATINUM 8573C | [`866b2b749`](https://github.com/urustc/urustc/commit/866b2b7490585209e7a90994c5bd490d932d2e72) | 2026-12-22T20:23:26Z | 327 commits (stale badge) | [Results](index-cpp/github-intel/report.md) |
| simdjson | CI Intel | INTEL(R) XEON(R) PLATINUM 8573C | [`e0587e98b`](https://github.com/urustc/urustc/commit/e0587e98bfd0134f26d4345c32466593186ebf33) | 2026-12-23T10:35:53Z | 325 commits (stale badge) | [Results](simdjson/github-intel/report.md) |
| godot | CI Intel | Intel(R) Xeon(R) 6975P-C | [`e0587e98b`](https://github.com/urustc/urustc/commit/e0587e98bfd0134f26d4345c32466593186ebf33) | 2026-12-23T10:35:53Z | 325 commits (stale badge) | [Results](godot/github-intel/report.md) |
| boost/o3 | CI Intel | Intel(R) Xeon(R) 6975P-C | [`e0587e98b`](https://github.com/urustc/urustc/commit/e0587e98bfd0134f26d4345c32466593186ebf33) | 2026-12-23T10:35:53Z | 325 commits (stale badge) | [Results](boost/o3/github-intel/report.md) |
| internal | CI Intel | Intel(R) Xeon(R) 6975P-C | [`2e7dce15e`](https://github.com/urustc/urustc/commit/2e7dce15e3a4d46179119d5de6fefdd3a8e6dd1f) | 2026-12-24T09:26:37Z | 0 commits | [Results](internal/github-intel/report.md) |
| wasm | CI Intel | Intel(R) Xeon(R) 6975P-C | [`d39ec8956`](https://github.com/urustc/urustc/commit/d39ec895698d62a10bd96a3b712f0953f80f752b) | 2026-12-22T06:30:08Z | 340 commits (stale badge) | [Results](wasm/github-intel/report.md) |
| wasm-selfbuild | CI Intel | Intel(R) Xeon(R) 6975P-C | [`9477c2506`](https://github.com/urustc/urustc/commit/9477c250686d63e227c28dac29b68090e76582a0) | 2026-12-22T06:35:23Z | 339 commits (stale badge) | [Results](wasm-selfbuild/github-intel/report.md) |
| Backend performance | x86-64 | AMD EPYC 9V74 80-Core Processor | [`e0587e98b`](https://github.com/urustc/urustc/commit/e0587e98bfd0134f26d4345c32466593186ebf33) | 2026-12-23T10:35:53Z | 325 commits (stale badge) | [Results](backend/x86_64-linux-gnu/report.md) |
| Backend performance | WASI | AMD EPYC 9V74 80-Core Processor | [`e0587e98b`](https://github.com/urustc/urustc/commit/e0587e98bfd0134f26d4345c32466593186ebf33) | 2026-12-23T10:35:53Z | 325 commits (stale badge) | [Results](backend/wasm32-wasip1/report.md) |
