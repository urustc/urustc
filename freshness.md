# Benchmark measurement age

Compared with main [`e37f23a84`](https://github.com/urustc/urustc/commit/e37f23a84bda9bf303ca9a628720869e79cecc42).

An asterisk marks a result at least 10 commits behind main, or outside its history. A gray `stale` badge replaces the speedup at 100 commits behind main. Commit distance includes documentation and workflow changes; it does not establish a performance change. Missing measurements remain `n/m`. The metric value and its performance color are retained.

| Workload | Host | CPU | Measured commit | Commit date (UTC) | Age | Results |
|---|---|---|---|---|---|---|
| Public programs | EPYC | AMD EPYC 7763 64-Core Processor | [`0afb8a876`](https://github.com/urustc/urustc/commit/0afb8a87699a9d1057489fc9a41bb4eb6d9b83c4) | 2026-12-26T01:19:45Z | 62 commits | [Results](epyc/report.md) |
| cppgm | EPYC | AMD EPYC 9V45 96-Core Processor | [`0afb8a876`](https://github.com/urustc/urustc/commit/0afb8a87699a9d1057489fc9a41bb4eb6d9b83c4) | 2026-12-26T01:19:45Z | 62 commits | [Results](epyc/self-build.md) |
| index-cpp | EPYC | AMD EPYC 9V45 96-Core Processor | [`e37f23a84`](https://github.com/urustc/urustc/commit/e37f23a84bda9bf303ca9a628720869e79cecc42) | 2026-12-26T14:13:01Z | 0 commits | [Results](index-cpp/epyc/report.md) |
| simdjson | EPYC | AMD EPYC 7763 64-Core Processor | [`86c82ad8d`](https://github.com/urustc/urustc/commit/86c82ad8d7b26c118e57cb88064a9fee371e9a58) | 2026-12-26T13:03:41Z | 3 commits | [Results](simdjson/epyc/report.md) |
| godot | EPYC | AMD EPYC 9V45 96-Core Processor | [`e37f23a84`](https://github.com/urustc/urustc/commit/e37f23a84bda9bf303ca9a628720869e79cecc42) | 2026-12-26T14:13:01Z | 0 commits | [Results](godot/epyc/report.md) |
| boost/o3 | EPYC | AMD EPYC 7763 64-Core Processor | [`eba502479`](https://github.com/urustc/urustc/commit/eba5024796d0ba2458b90cb8ed653b9713fa8771) | 2026-12-24T13:21:38Z | 110 commits (stale badge) | [Results](boost/o3/epyc/report.md) |
| internal | EPYC | AMD EPYC 7763 64-Core Processor | [`e37f23a84`](https://github.com/urustc/urustc/commit/e37f23a84bda9bf303ca9a628720869e79cecc42) | 2026-12-26T14:13:01Z | 0 commits | [Results](internal/epyc/report.md) |
| wasm | EPYC | AMD EPYC 7763 64-Core Processor | [`0afb8a876`](https://github.com/urustc/urustc/commit/0afb8a87699a9d1057489fc9a41bb4eb6d9b83c4) | 2026-12-26T01:19:45Z | 62 commits | [Results](wasm/epyc/report.md) |
| wasm-selfbuild | EPYC | AMD EPYC 7763 64-Core Processor | [`673fb43de`](https://github.com/urustc/urustc/commit/673fb43de475dfdff9623a74b5c2f6f527c008c3) | 2026-12-25T19:30:19Z | 79 commits | [Results](wasm-selfbuild/epyc/report.md) |
| rust-self-build | EPYC | AMD EPYC 9V45 96-Core Processor | [`2e7dce15e`](https://github.com/urustc/urustc/commit/2e7dce15e3a4d46179119d5de6fefdd3a8e6dd1f) | 2026-12-24T09:26:37Z | 165 commits (stale badge) | [Results](rust-self-build/epyc/report.md) |
| rust-codegen | EPYC | AMD EPYC 9V74 80-Core Processor | [`e37f23a84`](https://github.com/urustc/urustc/commit/e37f23a84bda9bf303ca9a628720869e79cecc42) | 2026-12-26T14:13:01Z | 0 commits | [Results](rust-codegen/epyc/report.md) |
| rust-std | EPYC | AMD EPYC 9V45 96-Core Processor | [`e37f23a84`](https://github.com/urustc/urustc/commit/e37f23a84bda9bf303ca9a628720869e79cecc42) | 2026-12-26T14:13:01Z | 0 commits | [Results](rust-std/epyc/report.md) |
| rust-crates | EPYC | AMD EPYC 7763 64-Core Processor | [`e37f23a84`](https://github.com/urustc/urustc/commit/e37f23a84bda9bf303ca9a628720869e79cecc42) | 2026-12-26T14:13:01Z | 0 commits | [Results](rust-crates/epyc/report.md) |
| rust-runtime | EPYC | AMD EPYC 9V74 80-Core Processor | [`e37f23a84`](https://github.com/urustc/urustc/commit/e37f23a84bda9bf303ca9a628720869e79cecc42) | 2026-12-26T14:13:01Z | 0 commits | [Results](rust-runtime/epyc/report.md) |
| rust-wasm | EPYC | AMD EPYC 9V74 80-Core Processor | [`e37f23a84`](https://github.com/urustc/urustc/commit/e37f23a84bda9bf303ca9a628720869e79cecc42) | 2026-12-26T14:13:01Z | 0 commits | [Results](rust-wasm/epyc/report.md) |
| Public programs | CI Intel | Intel(R) Xeon(R) 6975P-C | [`e37f23a84`](https://github.com/urustc/urustc/commit/e37f23a84bda9bf303ca9a628720869e79cecc42) | 2026-12-26T14:13:01Z | 0 commits | [Results](github-intel/report.md) |
| cppgm | CI Intel | Intel(R) Xeon(R) 6975P-C | [`e37f23a84`](https://github.com/urustc/urustc/commit/e37f23a84bda9bf303ca9a628720869e79cecc42) | 2026-12-26T14:13:01Z | 0 commits | [Results](github-intel/self-build.md) |
| index-cpp | CI Intel | Intel(R) Xeon(R) 6975P-C | [`0afb8a876`](https://github.com/urustc/urustc/commit/0afb8a87699a9d1057489fc9a41bb4eb6d9b83c4) | 2026-12-26T01:19:45Z | 62 commits | [Results](index-cpp/github-intel/report.md) |
| simdjson | CI Intel | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | [`e37f23a84`](https://github.com/urustc/urustc/commit/e37f23a84bda9bf303ca9a628720869e79cecc42) | 2026-12-26T14:13:01Z | 0 commits | [Results](simdjson/github-intel/report.md) |
| godot | CI Intel | Intel(R) Xeon(R) 6973P-C | [`673fb43de`](https://github.com/urustc/urustc/commit/673fb43de475dfdff9623a74b5c2f6f527c008c3) | 2026-12-25T19:30:19Z | 79 commits | [Results](godot/github-intel/report.md) |
| boost/o3 | CI Intel | Intel(R) Xeon(R) 6975P-C | [`0afb8a876`](https://github.com/urustc/urustc/commit/0afb8a87699a9d1057489fc9a41bb4eb6d9b83c4) | 2026-12-26T01:19:45Z | 62 commits | [Results](boost/o3/github-intel/report.md) |
| internal | CI Intel | INTEL(R) XEON(R) PLATINUM 8573C | [`0afb8a876`](https://github.com/urustc/urustc/commit/0afb8a87699a9d1057489fc9a41bb4eb6d9b83c4) | 2026-12-26T01:19:45Z | 62 commits | [Results](internal/github-intel/report.md) |
| wasm | CI Intel | Intel(R) Xeon(R) 6975P-C | [`e37f23a84`](https://github.com/urustc/urustc/commit/e37f23a84bda9bf303ca9a628720869e79cecc42) | 2026-12-26T14:13:01Z | 0 commits | [Results](wasm/github-intel/report.md) |
| wasm-selfbuild | CI Intel | Intel(R) Xeon(R) 6975P-C | [`0afb8a876`](https://github.com/urustc/urustc/commit/0afb8a87699a9d1057489fc9a41bb4eb6d9b83c4) | 2026-12-26T01:19:45Z | 62 commits | [Results](wasm-selfbuild/github-intel/report.md) |
| rust-self-build | CI Intel | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | [`e37f23a84`](https://github.com/urustc/urustc/commit/e37f23a84bda9bf303ca9a628720869e79cecc42) | 2026-12-26T14:13:01Z | 0 commits | [Results](rust-self-build/github-intel/report.md) |
| rust-codegen | CI Intel | Intel(R) Xeon(R) 6975P-C | [`86c82ad8d`](https://github.com/urustc/urustc/commit/86c82ad8d7b26c118e57cb88064a9fee371e9a58) | 2026-12-26T13:03:41Z | 3 commits | [Results](rust-codegen/github-intel/report.md) |
| rust-std | CI Intel | Intel(R) Xeon(R) 6975P-C | [`0afb8a876`](https://github.com/urustc/urustc/commit/0afb8a87699a9d1057489fc9a41bb4eb6d9b83c4) | 2026-12-26T01:19:45Z | 62 commits | [Results](rust-std/github-intel/report.md) |
| rust-crates | CI Intel | Intel(R) Xeon(R) 6975P-C | [`0afb8a876`](https://github.com/urustc/urustc/commit/0afb8a87699a9d1057489fc9a41bb4eb6d9b83c4) | 2026-12-26T01:19:45Z | 62 commits | [Results](rust-crates/github-intel/report.md) |
| rust-runtime | CI Intel | Intel(R) Xeon(R) 6973P-C | [`0afb8a876`](https://github.com/urustc/urustc/commit/0afb8a87699a9d1057489fc9a41bb4eb6d9b83c4) | 2026-12-26T01:19:45Z | 62 commits | [Results](rust-runtime/github-intel/report.md) |
| Backend performance | x86-64 | Intel(R) Xeon(R) 6975P-C | [`e37f23a84`](https://github.com/urustc/urustc/commit/e37f23a84bda9bf303ca9a628720869e79cecc42) | 2026-12-26T14:13:01Z | 0 commits | [Results](backend/x86_64-linux-gnu/report.md) |
| Backend performance | WASI | Intel(R) Xeon(R) 6975P-C | [`e37f23a84`](https://github.com/urustc/urustc/commit/e37f23a84bda9bf303ca9a628720869e79cecc42) | 2026-12-26T14:13:01Z | 0 commits | [Results](backend/wasm32-wasip1/report.md) |
