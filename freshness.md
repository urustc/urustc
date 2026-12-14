# Benchmark measurement age

Compared with main [`26f129f52`](https://github.com/urustc/urustc/commit/26f129f529b348e49fb2c043e5f3a44e54d48725).

An asterisk marks a result at least 10 commits behind main, or outside its history. A gray `stale` badge replaces the speedup at 100 commits behind main. Commit distance includes documentation and workflow changes; it does not establish a performance change. Missing measurements remain `n/m`. The metric value and its performance color are retained.

| Workload | Host | CPU | Measured commit | Commit date (UTC) | Age | Results |
|---|---|---|---|---|---|---|
| index-cpp | EPYC | AMD EPYC 9V45 96-Core Processor | [`e5c829ec2`](https://github.com/urustc/urustc/commit/e5c829ec2633a8d11e0d06f15dc9d976db18b9c1) | 2026-12-14T02:28:14Z | 2 commits | [Results](index-cpp/epyc/report.md) |
| simdjson | EPYC | AMD EPYC 9V74 80-Core Processor | [`e5c829ec2`](https://github.com/urustc/urustc/commit/e5c829ec2633a8d11e0d06f15dc9d976db18b9c1) | 2026-12-14T02:28:14Z | 2 commits | [Results](simdjson/epyc/report.md) |
| internal | CI Intel | Intel(R) Xeon(R) 6975P-C | [`e5c829ec2`](https://github.com/urustc/urustc/commit/e5c829ec2633a8d11e0d06f15dc9d976db18b9c1) | 2026-12-14T02:28:14Z | 2 commits | [Results](internal/github-intel/report.md) |
