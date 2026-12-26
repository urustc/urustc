# Running programs of well-known crates

Measured compiler: urustc at `673fb43de`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 4.

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Generated code at `-O3` | 0.76× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 0.62× | 0 | 16 |
| bufreader | 0.99× | 1 | 0 |
| compression | 0.78× | 2 | 0 |
| css | 0.89× | 0 | 1 |
| fmt | 0.90× | 2 | 0 |
| hashmap | 0.82× | 1 | 4 |
| nbody | 0.74× | 0 | 1 |
| nes | 0.72× | 0 | 1 |
| parsing | 1.17× | 0 | 1 |
| raytracer | 0.67× | 0 | 1 |
| svg | 0.75× | 1 | 1 |
| text-search | 0.36× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 6.41 | 5.91 | 1.08 | unverified |
| arc-rc: arc_alloc_slice | 215.45 | 216.52 | 1.00 | unverified |
| arc-rc: arc_decrement | 1.13 | 1.14 | 0.99 | unverified |
| arc-rc: arc_deref | 0.68 | 0.14 | 5.03 | unverified |
| arc-rc: arc_deref_slice | 0.68 | 0.14 | 5.03 | unverified |
| arc-rc: arc_downgrade_upgrade | 3.05 | 2.74 | 1.11 | unverified |
| arc-rc: arc_drop | 6.06 | 5.68 | 1.07 | unverified |
| arc-rc: arc_increment | 1.17 | 1.17 | 1.00 | unverified |
| arc-rc: rc_alloc | 6.30 | 5.88 | 1.07 | unverified |
| arc-rc: rc_alloc_slice | 219.57 | 212.56 | 1.03 | unverified |
| arc-rc: rc_decrement | 0.41 | 0.27 | 1.50 | unverified |
| arc-rc: rc_deref | 0.82 | 0.14 | 6.02 | unverified |
| arc-rc: rc_deref_slice | 0.68 | 0.14 | 5.02 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.26 | 1.12 | 1.12 | unverified |
| arc-rc: rc_drop | 5.92 | 5.71 | 1.04 | unverified |
| arc-rc: rc_increment | 0.70 | 0.70 | 1.00 | unverified |
| bufreader: bufreader_snappy | 84.13 | 82.96 | 1.01 | verified |
| compression: brotli-compress | 851.18 | 550.23 | 1.55 | verified |
| compression: brotli-decompress | 281.01 | 267.36 | 1.05 | verified |
| css: css-parse-fb | 223.97 | 198.37 | 1.13 | unverified |
| fmt: fmt-debug-derive | 151.81 | 138.18 | 1.10 | verified |
| fmt: fmt-write-str | 335.59 | 299.93 | 1.12 | verified |
| hashmap: hashmap_find_1m | 30.00 | 28.66 | 1.05 | unverified |
| hashmap: hashmap_find_misses_1m | 5.75 | 4.22 | 1.36 | unverified |
| hashmap: hashmap_insert_1m | 46.28 | 45.35 | 1.02 | unverified |
| hashmap: hashmap_iterate_1m | 2.79 | 1.56 | 1.79 | verified |
| hashmap: hashmap_remove_1m | 36.06 | 34.35 | 1.05 | unverified |
| nbody: nbody_5k | 1,350.60 | 1,005.11 | 1.34 | unverified |
| nes: pinky-nes15 | 320.15 | 229.92 | 1.39 | unverified |
| parsing: nom-json | 142.07 | 165.78 | 0.86 | unverified |
| raytracer: raytracer | 998.97 | 671.14 | 1.49 | unverified |
| svg: svg-parse-1 | 497.67 | 411.79 | 1.21 | unverified |
| svg: svg-render-1 | 199.18 | 136.53 | 1.46 | verified |
| text-search: regex-capture-1 | 7.04 | 1.49 | 4.72 | verified |
| text-search: regex-search-1 | 6.43 | 3.89 | 1.65 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51842999843) · [Results](results.json)
