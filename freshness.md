# Benchmark measurement age

Compared with main [`f66f2a25a`](https://github.com/urustc/urustc/commit/f66f2a25a0f239d3be4e85bf7c66a3b4530133f1).

An asterisk marks a result at least 10 commits behind main, or outside its history. A gray `stale` badge replaces the speedup at 100 commits behind main. Commit distance includes documentation and workflow changes; it does not establish a performance change. Missing measurements remain `n/m`. The metric value and its performance color are retained.

| Workload | Host | CPU | Measured commit | Commit date (UTC) | Age | Results |
|---|---|---|---|---|---|---|
| Public programs | EPYC | AMD EPYC 9V74 80-Core Processor | [`069122bb3`](https://github.com/urustc/urustc/commit/069122bb3d491f470a833522feeac5bc5af0d313) | 2026-12-15T05:47:36Z | 6 commits | [Results](epyc/report.md) |
| cppgm | EPYC | AMD EPYC 9V74 80-Core Processor | [`78fa4725f`](https://github.com/urustc/urustc/commit/78fa4725f9475ce43cbd307f43c1eb7885dc605e) | 2026-12-15T17:23:25Z | 3 commits | [Results](epyc/self-build.md) |
| index-cpp | EPYC | AMD EPYC 9V74 80-Core Processor | [`069122bb3`](https://github.com/urustc/urustc/commit/069122bb3d491f470a833522feeac5bc5af0d313) | 2026-12-15T05:47:36Z | 6 commits | [Results](index-cpp/epyc/report.md) |
| simdjson | EPYC | AMD EPYC 9V74 80-Core Processor | [`3b71d8107`](https://github.com/urustc/urustc/commit/3b71d8107985c128f1ca293f179417a0be0dde18) | 2026-12-14T06:45:13Z | 24 commits | [Results](simdjson/epyc/report.md) |
| godot | EPYC | AMD EPYC 9V74 80-Core Processor | [`069122bb3`](https://github.com/urustc/urustc/commit/069122bb3d491f470a833522feeac5bc5af0d313) | 2026-12-15T05:47:36Z | 6 commits | [Results](godot/epyc/report.md) |
| boost/o3 | EPYC | AMD EPYC 7763 64-Core Processor | [`78fa4725f`](https://github.com/urustc/urustc/commit/78fa4725f9475ce43cbd307f43c1eb7885dc605e) | 2026-12-15T17:23:25Z | 3 commits | [Results](boost/o3/epyc/report.md) |
| internal | EPYC | AMD EPYC 7763 64-Core Processor | [`f66f2a25a`](https://github.com/urustc/urustc/commit/f66f2a25a0f239d3be4e85bf7c66a3b4530133f1) | 2026-12-19T08:00:46Z | 0 commits | [Results](internal/epyc/report.md) |
| wasm | EPYC | AMD EPYC 9V45 96-Core Processor | [`78fa4725f`](https://github.com/urustc/urustc/commit/78fa4725f9475ce43cbd307f43c1eb7885dc605e) | 2026-12-15T17:23:25Z | 3 commits | [Results](wasm/epyc/report.md) |
| wasm-selfbuild | EPYC | AMD EPYC 9V74 80-Core Processor | [`069122bb3`](https://github.com/urustc/urustc/commit/069122bb3d491f470a833522feeac5bc5af0d313) | 2026-12-15T05:47:36Z | 6 commits | [Results](wasm-selfbuild/epyc/report.md) |
| Public programs | CI Intel | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | [`f66f2a25a`](https://github.com/urustc/urustc/commit/f66f2a25a0f239d3be4e85bf7c66a3b4530133f1) | 2026-12-19T08:00:46Z | 0 commits | [Results](github-intel/report.md) |
| cppgm | CI Intel | Intel(R) Xeon(R) 6975P-C | [`5ce413147`](https://github.com/urustc/urustc/commit/5ce4131479d1740964e6999beb97132704a54445) | 2026-12-14T08:04:31Z | 18 commits | [Results](github-intel/self-build.md) |
| index-cpp | CI Intel | Intel(R) Xeon(R) 6975P-C | [`78fa4725f`](https://github.com/urustc/urustc/commit/78fa4725f9475ce43cbd307f43c1eb7885dc605e) | 2026-12-15T17:23:25Z | 3 commits | [Results](index-cpp/github-intel/report.md) |
| simdjson | CI Intel | Intel(R) Xeon(R) 6975P-C | [`78fa4725f`](https://github.com/urustc/urustc/commit/78fa4725f9475ce43cbd307f43c1eb7885dc605e) | 2026-12-15T17:23:25Z | 3 commits | [Results](simdjson/github-intel/report.md) |
| godot | CI Intel | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | [`78fa4725f`](https://github.com/urustc/urustc/commit/78fa4725f9475ce43cbd307f43c1eb7885dc605e) | 2026-12-15T17:23:25Z | 3 commits | [Results](godot/github-intel/report.md) |
| boost/o3 | CI Intel | Intel(R) Xeon(R) 6975P-C | [`3620f5602`](https://github.com/urustc/urustc/commit/3620f5602cc1878f3d8050d00ed368bd560b607a) | 2026-12-14T15:55:21Z | 7 commits | [Results](boost/o3/github-intel/report.md) |
| internal | CI Intel | Intel(R) Xeon(R) 6975P-C | [`069122bb3`](https://github.com/urustc/urustc/commit/069122bb3d491f470a833522feeac5bc5af0d313) | 2026-12-15T05:47:36Z | 6 commits | [Results](internal/github-intel/report.md) |
| wasm | CI Intel | Intel(R) Xeon(R) 6975P-C | [`069122bb3`](https://github.com/urustc/urustc/commit/069122bb3d491f470a833522feeac5bc5af0d313) | 2026-12-15T05:47:36Z | 6 commits | [Results](wasm/github-intel/report.md) |
| wasm-selfbuild | CI Intel | Intel(R) Xeon(R) 6975P-C | [`3620f5602`](https://github.com/urustc/urustc/commit/3620f5602cc1878f3d8050d00ed368bd560b607a) | 2026-12-14T15:55:21Z | 7 commits | [Results](wasm-selfbuild/github-intel/report.md) |
| Backend performance | x86-64 | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | [`f66f2a25a`](https://github.com/urustc/urustc/commit/f66f2a25a0f239d3be4e85bf7c66a3b4530133f1) | 2026-12-19T08:00:46Z | 0 commits | [Results](backend/x86_64-linux-gnu/report.md) |
| Backend performance | WASI | AMD EPYC 9V45 96-Core Processor | [`78fa4725f`](https://github.com/urustc/urustc/commit/78fa4725f9475ce43cbd307f43c1eb7885dc605e) | 2026-12-15T17:23:25Z | 3 commits | [Results](backend/wasm32-wasip1/report.md) |
