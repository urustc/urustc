# Compiling and running programs of well-known crates

Measured compiler: urustc at `0afb8a876`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: Intel(R) Xeon(R) 6973P-C. Jobs: 4.

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.45× |
| Compiling at `-O3` | 1.89× |
| Generated code at `-O3` | 0.80× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `18b59250a` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.22 | 0.23 | 0.96 | 0.5 | 0.5 |
| bufreader | 4 | 0.42 | 0.40 | 1.06 | 0.6 | 0.6 |
| compression | 12 | 2.30 | 3.87 | 0.60 | 2.1 | 3.3 |
| css | 102 | 22.31 | 46.44 | 0.48 | 12.6 | 22.4 |
| fmt | 2 | 0.18 | 0.16 | 1.10 | 0.4 | 0.3 |
| hashmap | 11 | 0.74 | 1.19 | 0.62 | 0.9 | 1.0 |
| nbody | 2 | 0.20 | 0.20 | 1.00 | 0.4 | 0.4 |
| nes | 9 | 0.60 | 1.02 | 0.59 | 0.9 | 1.1 |
| parsing | 5 | 0.73 | 1.65 | 0.44 | 0.9 | 1.6 |
| raytracer | 9 | 1.01 | 0.99 | 1.01 | 2.8 | 2.7 |
| svg | 63 | 8.21 | 18.22 | 0.45 | 4.9 | 6.2 |
| text-search | 13 | 2.78 | 5.51 | 0.51 | 2.1 | 3.2 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.32 | 0.61 | 0.52 | 0.6 | 0.9 |
| bufreader | 4 | 0.58 | 0.81 | 0.72 | 0.7 | 0.9 |
| compression | 12 | 6.66 | 17.27 | 0.39 | 5.4 | 12.7 |
| css | 102 | 45.40 | 93.16 | 0.49 | 33.0 | 61.7 |
| fmt | 2 | 0.24 | 0.38 | 0.64 | 0.4 | 0.6 |
| hashmap | 11 | 0.88 | 1.50 | 0.58 | 0.9 | 1.2 |
| nbody | 2 | 0.27 | 0.45 | 0.60 | 0.4 | 0.6 |
| nes | 9 | 0.90 | 1.79 | 0.50 | 1.0 | 1.6 |
| parsing | 5 | 1.18 | 2.76 | 0.43 | 1.2 | 2.3 |
| raytracer | 9 | 1.10 | 1.29 | 0.85 | 3.0 | 2.9 |
| svg | 63 | 20.05 | 52.94 | 0.38 | 8.2 | 16.2 |
| text-search | 13 | 8.03 | 17.71 | 0.45 | 4.6 | 8.4 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 0.78× | 0 | 16 |
| bufreader | 0.97× | 1 | 0 |
| compression | 0.89× | 2 | 0 |
| css | 0.95× | 0 | 1 |
| fmt | 0.87× | 2 | 0 |
| hashmap | 0.76× | 1 | 4 |
| nbody | 0.75× | 0 | 1 |
| nes | 0.60× | 0 | 1 |
| parsing | 1.12× | 0 | 1 |
| raytracer | 0.73× | 0 | 1 |
| svg | 0.83× | 1 | 1 |
| text-search | 0.54× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 4.81 | 5.17 | 0.93 | unverified |
| arc-rc: arc_alloc_slice | 164.80 | 165.80 | 0.99 | unverified |
| arc-rc: arc_decrement | 3.27 | 2.25 | 1.45 | unverified |
| arc-rc: arc_deref | 0.25 | 0.13 | 1.97 | unverified |
| arc-rc: arc_deref_slice | 0.34 | 0.12 | 2.81 | unverified |
| arc-rc: arc_downgrade_upgrade | 8.26 | 8.10 | 1.02 | unverified |
| arc-rc: arc_drop | 9.19 | 10.42 | 0.88 | unverified |
| arc-rc: arc_increment | 3.12 | 3.61 | 0.86 | unverified |
| arc-rc: rc_alloc | 4.57 | 5.69 | 0.80 | unverified |
| arc-rc: rc_alloc_slice | 171.59 | 166.40 | 1.03 | unverified |
| arc-rc: rc_decrement | 0.30 | 0.19 | 1.57 | unverified |
| arc-rc: rc_deref | 0.24 | 0.12 | 2.00 | unverified |
| arc-rc: rc_deref_slice | 0.37 | 0.12 | 3.00 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.27 | 1.15 | 1.11 | unverified |
| arc-rc: rc_drop | 4.69 | 4.46 | 1.05 | unverified |
| arc-rc: rc_increment | 0.72 | 0.68 | 1.06 | unverified |
| bufreader: bufreader_snappy | 74.94 | 72.32 | 1.04 | verified |
| compression: brotli-compress | 625.15 | 495.89 | 1.26 | verified |
| compression: brotli-decompress | 273.82 | 271.10 | 1.01 | verified |
| css: css-parse-fb | 159.18 | 151.25 | 1.05 | unverified |
| fmt: fmt-debug-derive | 121.76 | 108.58 | 1.12 | verified |
| fmt: fmt-write-str | 264.38 | 224.07 | 1.18 | verified |
| hashmap: hashmap_find_1m | 14.33 | 11.32 | 1.27 | unverified |
| hashmap: hashmap_find_misses_1m | 6.34 | 4.84 | 1.31 | unverified |
| hashmap: hashmap_insert_1m | 26.44 | 24.74 | 1.07 | unverified |
| hashmap: hashmap_iterate_1m | 2.85 | 1.68 | 1.70 | verified |
| hashmap: hashmap_remove_1m | 22.82 | 17.85 | 1.28 | unverified |
| nbody: nbody_5k | 988.91 | 744.78 | 1.33 | unverified |
| nes: pinky-nes15 | 303.36 | 181.75 | 1.67 | unverified |
| parsing: nom-json | 122.27 | 137.54 | 0.89 | unverified |
| raytracer: raytracer | 723.16 | 527.00 | 1.37 | unverified |
| svg: svg-parse-1 | 462.23 | 400.13 | 1.16 | unverified |
| svg: svg-render-1 | 161.36 | 127.13 | 1.27 | verified |
| text-search: regex-capture-1 | 3.99 | 1.81 | 2.20 | verified |
| text-search: regex-search-1 | 6.20 | 3.91 | 1.59 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51878710923) · [Results](results.json)
