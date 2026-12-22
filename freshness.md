# Benchmark measurement age

Compared with main [`866b2b749`](https://github.com/urustc/urustc/commit/866b2b7490585209e7a90994c5bd490d932d2e72).

An asterisk marks a result at least 10 commits behind main, or outside its history. A gray `stale` badge replaces the speedup at 100 commits behind main. Commit distance includes documentation and workflow changes; it does not establish a performance change. Missing measurements remain `n/m`. The metric value and its performance color are retained.

| Workload | Host | CPU | Measured commit | Commit date (UTC) | Age | Results |
|---|---|---|---|---|---|---|
| Public programs | EPYC | AMD EPYC 9V74 80-Core Processor | [`9477c2506`](https://github.com/urustc/urustc/commit/9477c250686d63e227c28dac29b68090e76582a0) | 2026-12-22T06:35:23Z | 12 commits | [Results](epyc/report.md) |
| cppgm | EPYC | AMD EPYC 9V74 80-Core Processor | [`9477c2506`](https://github.com/urustc/urustc/commit/9477c250686d63e227c28dac29b68090e76582a0) | 2026-12-22T06:35:23Z | 12 commits | [Results](epyc/self-build.md) |
| index-cpp | EPYC | AMD EPYC 7763 64-Core Processor | [`d39ec8956`](https://github.com/urustc/urustc/commit/d39ec895698d62a10bd96a3b712f0953f80f752b) | 2026-12-22T06:30:08Z | 13 commits | [Results](index-cpp/epyc/report.md) |
| simdjson | EPYC | AMD EPYC 7763 64-Core Processor | [`9477c2506`](https://github.com/urustc/urustc/commit/9477c250686d63e227c28dac29b68090e76582a0) | 2026-12-22T06:35:23Z | 12 commits | [Results](simdjson/epyc/report.md) |
| godot | EPYC | AMD EPYC 9V74 80-Core Processor | [`9477c2506`](https://github.com/urustc/urustc/commit/9477c250686d63e227c28dac29b68090e76582a0) | 2026-12-22T06:35:23Z | 12 commits | [Results](godot/epyc/report.md) |
| boost/o3 | EPYC | AMD EPYC 9V74 80-Core Processor | [`9477c2506`](https://github.com/urustc/urustc/commit/9477c250686d63e227c28dac29b68090e76582a0) | 2026-12-22T06:35:23Z | 12 commits | [Results](boost/o3/epyc/report.md) |
| internal | EPYC | AMD EPYC 9V45 96-Core Processor | [`d39ec8956`](https://github.com/urustc/urustc/commit/d39ec895698d62a10bd96a3b712f0953f80f752b) | 2026-12-22T06:30:08Z | 13 commits | [Results](internal/epyc/report.md) |
| wasm | EPYC | AMD EPYC 9V45 96-Core Processor | [`9477c2506`](https://github.com/urustc/urustc/commit/9477c250686d63e227c28dac29b68090e76582a0) | 2026-12-22T06:35:23Z | 12 commits | [Results](wasm/epyc/report.md) |
| wasm-selfbuild | EPYC | AMD EPYC 9V74 80-Core Processor | [`42e918bae`](https://github.com/urustc/urustc/commit/42e918baec98e52dd1c54dca7a403805d4b6403a) | 2026-12-21T22:42:23Z | 21 commits | [Results](wasm-selfbuild/epyc/report.md) |
| Public programs | CI Intel | INTEL(R) XEON(R) PLATINUM 8573C | [`d39ec8956`](https://github.com/urustc/urustc/commit/d39ec895698d62a10bd96a3b712f0953f80f752b) | 2026-12-22T06:30:08Z | 13 commits | [Results](github-intel/report.md) |
| cppgm | CI Intel | Intel(R) Xeon(R) 6975P-C | [`789542cbb`](https://github.com/urustc/urustc/commit/789542cbbe959ac1a83c9a3ae189fbc13360f4cd) | 2026-12-22T02:49:28Z | 15 commits | [Results](github-intel/self-build.md) |
| index-cpp | CI Intel | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | [`9477c2506`](https://github.com/urustc/urustc/commit/9477c250686d63e227c28dac29b68090e76582a0) | 2026-12-22T06:35:23Z | 12 commits | [Results](index-cpp/github-intel/report.md) |
| simdjson | CI Intel | Intel(R) Xeon(R) 6975P-C | [`42e918bae`](https://github.com/urustc/urustc/commit/42e918baec98e52dd1c54dca7a403805d4b6403a) | 2026-12-21T22:42:23Z | 21 commits | [Results](simdjson/github-intel/report.md) |
| godot | CI Intel | Intel(R) Xeon(R) 6975P-C | [`d39ec8956`](https://github.com/urustc/urustc/commit/d39ec895698d62a10bd96a3b712f0953f80f752b) | 2026-12-22T06:30:08Z | 13 commits | [Results](godot/github-intel/report.md) |
| boost/o3 | CI Intel | Intel(R) Xeon(R) 6975P-C | [`d39ec8956`](https://github.com/urustc/urustc/commit/d39ec895698d62a10bd96a3b712f0953f80f752b) | 2026-12-22T06:30:08Z | 13 commits | [Results](boost/o3/github-intel/report.md) |
| internal | CI Intel | Intel(R) Xeon(R) 6975P-C | [`866b2b749`](https://github.com/urustc/urustc/commit/866b2b7490585209e7a90994c5bd490d932d2e72) | 2026-12-22T20:23:26Z | 0 commits | [Results](internal/github-intel/report.md) |
| wasm | CI Intel | Intel(R) Xeon(R) 6975P-C | [`d39ec8956`](https://github.com/urustc/urustc/commit/d39ec895698d62a10bd96a3b712f0953f80f752b) | 2026-12-22T06:30:08Z | 13 commits | [Results](wasm/github-intel/report.md) |
| wasm-selfbuild | CI Intel | Intel(R) Xeon(R) 6975P-C | [`9477c2506`](https://github.com/urustc/urustc/commit/9477c250686d63e227c28dac29b68090e76582a0) | 2026-12-22T06:35:23Z | 12 commits | [Results](wasm-selfbuild/github-intel/report.md) |
| Backend performance | x86-64 | AMD EPYC 9V74 80-Core Processor | [`9477c2506`](https://github.com/urustc/urustc/commit/9477c250686d63e227c28dac29b68090e76582a0) | 2026-12-22T06:35:23Z | 12 commits | [Results](backend/x86_64-linux-gnu/report.md) |
| Backend performance | WASI | AMD EPYC 9V45 96-Core Processor | [`9477c2506`](https://github.com/urustc/urustc/commit/9477c250686d63e227c28dac29b68090e76582a0) | 2026-12-22T06:35:23Z | 12 commits | [Results](backend/wasm32-wasip1/report.md) |
