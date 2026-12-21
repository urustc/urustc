# Benchmark measurement age

Compared with main [`42e918bae`](https://github.com/urustc/urustc/commit/42e918baec98e52dd1c54dca7a403805d4b6403a).

An asterisk marks a result at least 10 commits behind main, or outside its history. A gray `stale` badge replaces the speedup at 100 commits behind main. Commit distance includes documentation and workflow changes; it does not establish a performance change. Missing measurements remain `n/m`. The metric value and its performance color are retained.

| Workload | Host | CPU | Measured commit | Commit date (UTC) | Age | Results |
|---|---|---|---|---|---|---|
| Public programs | EPYC | AMD EPYC 9V74 80-Core Processor | [`42e918bae`](https://github.com/urustc/urustc/commit/42e918baec98e52dd1c54dca7a403805d4b6403a) | 2026-12-21T22:42:23Z | 0 commits | [Results](epyc/report.md) |
| cppgm | EPYC | AMD EPYC 7763 64-Core Processor | [`26ca4594d`](https://github.com/urustc/urustc/commit/26ca4594d6efae92be6e21481565455eae8d265a) | 2026-12-21T03:52:46Z | 11 commits | [Results](epyc/self-build.md) |
| index-cpp | EPYC | AMD EPYC 7763 64-Core Processor | [`f854074f0`](https://github.com/urustc/urustc/commit/f854074f08eac9fdf9ad7473b6989694245accc1) | 2026-12-21T04:19:52Z | 10 commits | [Results](index-cpp/epyc/report.md) |
| simdjson | EPYC | AMD EPYC 7763 64-Core Processor | [`67c4f755b`](https://github.com/urustc/urustc/commit/67c4f755bdfafb2123ecdc66548685c944a38ce4) | 2026-12-21T12:37:41Z | 5 commits | [Results](simdjson/epyc/report.md) |
| godot | EPYC | AMD EPYC 9V74 80-Core Processor | [`67c4f755b`](https://github.com/urustc/urustc/commit/67c4f755bdfafb2123ecdc66548685c944a38ce4) | 2026-12-21T12:37:41Z | 5 commits | [Results](godot/epyc/report.md) |
| boost/o3 | EPYC | AMD EPYC 7763 64-Core Processor | [`26ca4594d`](https://github.com/urustc/urustc/commit/26ca4594d6efae92be6e21481565455eae8d265a) | 2026-12-21T03:52:46Z | 11 commits | [Results](boost/o3/epyc/report.md) |
| internal | EPYC | AMD EPYC 9V74 80-Core Processor | [`42e918bae`](https://github.com/urustc/urustc/commit/42e918baec98e52dd1c54dca7a403805d4b6403a) | 2026-12-21T22:42:23Z | 0 commits | [Results](internal/epyc/report.md) |
| wasm | EPYC | AMD EPYC 9V45 96-Core Processor | [`67c4f755b`](https://github.com/urustc/urustc/commit/67c4f755bdfafb2123ecdc66548685c944a38ce4) | 2026-12-21T12:37:41Z | 5 commits | [Results](wasm/epyc/report.md) |
| wasm-selfbuild | EPYC | AMD EPYC 9V45 96-Core Processor | [`67c4f755b`](https://github.com/urustc/urustc/commit/67c4f755bdfafb2123ecdc66548685c944a38ce4) | 2026-12-21T12:37:41Z | 5 commits | [Results](wasm-selfbuild/epyc/report.md) |
| Public programs | CI Intel | Intel(R) Xeon(R) 6975P-C | [`f854074f0`](https://github.com/urustc/urustc/commit/f854074f08eac9fdf9ad7473b6989694245accc1) | 2026-12-21T04:19:52Z | 10 commits | [Results](github-intel/report.md) |
| cppgm | CI Intel | Intel(R) Xeon(R) 6975P-C | [`67c4f755b`](https://github.com/urustc/urustc/commit/67c4f755bdfafb2123ecdc66548685c944a38ce4) | 2026-12-21T12:37:41Z | 5 commits | [Results](github-intel/self-build.md) |
| index-cpp | CI Intel | INTEL(R) XEON(R) PLATINUM 8573C | [`67c4f755b`](https://github.com/urustc/urustc/commit/67c4f755bdfafb2123ecdc66548685c944a38ce4) | 2026-12-21T12:37:41Z | 5 commits | [Results](index-cpp/github-intel/report.md) |
| simdjson | CI Intel | Intel(R) Xeon(R) 6975P-C | [`f854074f0`](https://github.com/urustc/urustc/commit/f854074f08eac9fdf9ad7473b6989694245accc1) | 2026-12-21T04:19:52Z | 10 commits | [Results](simdjson/github-intel/report.md) |
| godot | CI Intel | INTEL(R) XEON(R) PLATINUM 8573C | [`26ca4594d`](https://github.com/urustc/urustc/commit/26ca4594d6efae92be6e21481565455eae8d265a) | 2026-12-21T03:52:46Z | 11 commits | [Results](godot/github-intel/report.md) |
| boost/o3 | CI Intel | Intel(R) Xeon(R) 6975P-C | [`67c4f755b`](https://github.com/urustc/urustc/commit/67c4f755bdfafb2123ecdc66548685c944a38ce4) | 2026-12-21T12:37:41Z | 5 commits | [Results](boost/o3/github-intel/report.md) |
| internal | CI Intel | Intel(R) Xeon(R) 6975P-C | [`67c4f755b`](https://github.com/urustc/urustc/commit/67c4f755bdfafb2123ecdc66548685c944a38ce4) | 2026-12-21T12:37:41Z | 5 commits | [Results](internal/github-intel/report.md) |
| wasm | CI Intel | Intel(R) Xeon(R) 6973P-C | [`f854074f0`](https://github.com/urustc/urustc/commit/f854074f08eac9fdf9ad7473b6989694245accc1) | 2026-12-21T04:19:52Z | 10 commits | [Results](wasm/github-intel/report.md) |
| wasm-selfbuild | CI Intel | Intel(R) Xeon(R) 6975P-C | [`f16d89ba7`](https://github.com/urustc/urustc/commit/f16d89ba783d193c86089b79e6b1f193ac8789ac) | 2026-12-20T22:01:55Z | 12 commits | [Results](wasm-selfbuild/github-intel/report.md) |
| Backend performance | x86-64 | AMD EPYC 9V74 80-Core Processor | [`42e918bae`](https://github.com/urustc/urustc/commit/42e918baec98e52dd1c54dca7a403805d4b6403a) | 2026-12-21T22:42:23Z | 0 commits | [Results](backend/x86_64-linux-gnu/report.md) |
| Backend performance | WASI | AMD EPYC 9V45 96-Core Processor | [`67c4f755b`](https://github.com/urustc/urustc/commit/67c4f755bdfafb2123ecdc66548685c944a38ce4) | 2026-12-21T12:37:41Z | 5 commits | [Results](backend/wasm32-wasip1/report.md) |
