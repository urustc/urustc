# Benchmark measurement age

Compared with main [`f854074f0`](https://github.com/urustc/urustc/commit/f854074f08eac9fdf9ad7473b6989694245accc1).

An asterisk marks a result at least 10 commits behind main, or outside its history. A gray `stale` badge replaces the speedup at 100 commits behind main. Commit distance includes documentation and workflow changes; it does not establish a performance change. Missing measurements remain `n/m`. The metric value and its performance color are retained.

| Workload | Host | CPU | Measured commit | Commit date (UTC) | Age | Results |
|---|---|---|---|---|---|---|
| Public programs | EPYC | AMD EPYC 7763 64-Core Processor | [`26ca4594d`](https://github.com/urustc/urustc/commit/26ca4594d6efae92be6e21481565455eae8d265a) | 2026-12-21T03:52:46Z | 1 commits | [Results](epyc/report.md) |
| cppgm | EPYC | AMD EPYC 9V74 80-Core Processor | [`f5550e724`](https://github.com/urustc/urustc/commit/f5550e724633a4955336fdbf60f1b9ceed27fc5e) | 2026-12-20T20:12:51Z | 6 commits | [Results](epyc/self-build.md) |
| index-cpp | EPYC | AMD EPYC 7763 64-Core Processor | [`26ca4594d`](https://github.com/urustc/urustc/commit/26ca4594d6efae92be6e21481565455eae8d265a) | 2026-12-21T03:52:46Z | 1 commits | [Results](index-cpp/epyc/report.md) |
| simdjson | EPYC | AMD EPYC 7763 64-Core Processor | [`f16d89ba7`](https://github.com/urustc/urustc/commit/f16d89ba783d193c86089b79e6b1f193ac8789ac) | 2026-12-20T22:01:55Z | 2 commits | [Results](simdjson/epyc/report.md) |
| godot | EPYC | AMD EPYC 7763 64-Core Processor | [`f16d89ba7`](https://github.com/urustc/urustc/commit/f16d89ba783d193c86089b79e6b1f193ac8789ac) | 2026-12-20T22:01:55Z | 2 commits | [Results](godot/epyc/report.md) |
| boost/o3 | EPYC | AMD EPYC 9V74 80-Core Processor | [`f5550e724`](https://github.com/urustc/urustc/commit/f5550e724633a4955336fdbf60f1b9ceed27fc5e) | 2026-12-20T20:12:51Z | 6 commits | [Results](boost/o3/epyc/report.md) |
| internal | EPYC | AMD EPYC 9V74 80-Core Processor | [`26ca4594d`](https://github.com/urustc/urustc/commit/26ca4594d6efae92be6e21481565455eae8d265a) | 2026-12-21T03:52:46Z | 1 commits | [Results](internal/epyc/report.md) |
| wasm | EPYC | AMD EPYC 7763 64-Core Processor | [`f5550e724`](https://github.com/urustc/urustc/commit/f5550e724633a4955336fdbf60f1b9ceed27fc5e) | 2026-12-20T20:12:51Z | 6 commits | [Results](wasm/epyc/report.md) |
| wasm-selfbuild | EPYC | AMD EPYC 9V74 80-Core Processor | [`6d448031f`](https://github.com/urustc/urustc/commit/6d448031fa3a478a6fb0a0231d61e738939b31b7) | 2026-12-20T06:43:05Z | 22 commits | [Results](wasm-selfbuild/epyc/report.md) |
| Public programs | CI Intel | Intel(R) Xeon(R) 6975P-C | [`f16d89ba7`](https://github.com/urustc/urustc/commit/f16d89ba783d193c86089b79e6b1f193ac8789ac) | 2026-12-20T22:01:55Z | 2 commits | [Results](github-intel/report.md) |
| cppgm | CI Intel | Intel(R) Xeon(R) 6975P-C | [`f16d89ba7`](https://github.com/urustc/urustc/commit/f16d89ba783d193c86089b79e6b1f193ac8789ac) | 2026-12-20T22:01:55Z | 2 commits | [Results](github-intel/self-build.md) |
| index-cpp | CI Intel | Intel(R) Xeon(R) 6975P-C | [`e73996f7d`](https://github.com/urustc/urustc/commit/e73996f7dadecdecf100166fd84e71ae395127d5) | 2026-12-20T01:24:37Z | 30 commits | [Results](index-cpp/github-intel/report.md) |
| simdjson | CI Intel | Intel(R) Xeon(R) 6975P-C | [`26ca4594d`](https://github.com/urustc/urustc/commit/26ca4594d6efae92be6e21481565455eae8d265a) | 2026-12-21T03:52:46Z | 1 commits | [Results](simdjson/github-intel/report.md) |
| godot | CI Intel | INTEL(R) XEON(R) PLATINUM 8573C | [`26ca4594d`](https://github.com/urustc/urustc/commit/26ca4594d6efae92be6e21481565455eae8d265a) | 2026-12-21T03:52:46Z | 1 commits | [Results](godot/github-intel/report.md) |
| boost/o3 | CI Intel | Intel(R) Xeon(R) 6975P-C | [`f16d89ba7`](https://github.com/urustc/urustc/commit/f16d89ba783d193c86089b79e6b1f193ac8789ac) | 2026-12-20T22:01:55Z | 2 commits | [Results](boost/o3/github-intel/report.md) |
| internal | CI Intel | INTEL(R) XEON(R) PLATINUM 8573C | [`f16d89ba7`](https://github.com/urustc/urustc/commit/f16d89ba783d193c86089b79e6b1f193ac8789ac) | 2026-12-20T22:01:55Z | 2 commits | [Results](internal/github-intel/report.md) |
| wasm | CI Intel | Intel(R) Xeon(R) 6975P-C | [`f16d89ba7`](https://github.com/urustc/urustc/commit/f16d89ba783d193c86089b79e6b1f193ac8789ac) | 2026-12-20T22:01:55Z | 2 commits | [Results](wasm/github-intel/report.md) |
| wasm-selfbuild | CI Intel | Intel(R) Xeon(R) 6975P-C | [`f16d89ba7`](https://github.com/urustc/urustc/commit/f16d89ba783d193c86089b79e6b1f193ac8789ac) | 2026-12-20T22:01:55Z | 2 commits | [Results](wasm-selfbuild/github-intel/report.md) |
| Backend performance | x86-64 | AMD EPYC 7763 64-Core Processor | [`26ca4594d`](https://github.com/urustc/urustc/commit/26ca4594d6efae92be6e21481565455eae8d265a) | 2026-12-21T03:52:46Z | 1 commits | [Results](backend/x86_64-linux-gnu/report.md) |
| Backend performance | WASI | Intel(R) Xeon(R) 6975P-C | [`f16d89ba7`](https://github.com/urustc/urustc/commit/f16d89ba783d193c86089b79e6b1f193ac8789ac) | 2026-12-20T22:01:55Z | 2 commits | [Results](backend/wasm32-wasip1/report.md) |
