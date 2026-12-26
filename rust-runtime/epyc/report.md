# Compiling and running programs of well-known crates

Measured compiler: urustc at `18b59250a`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 4.

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.36× |
| Compiling at `-O3` | 1.85× |
| Generated code at `-O3` | 0.77× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `673fb43de` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

Coverage gained: `compile-O0: arc-rc`, `compile-O0: bufreader`, `compile-O0: compression`, `compile-O0: css`, `compile-O0: fmt`, `compile-O0: hashmap`, `compile-O0: nbody`, `compile-O0: nes`, `compile-O0: parsing`, `compile-O0: raytracer`, `compile-O0: svg`, `compile-O0: text-search`.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.18 | 0.18 | 1.00 | 0.4 | 0.4 |
| bufreader | 4 | 0.36 | 0.33 | 1.09 | 0.5 | 0.5 |
| compression | 12 | 2.06 | 3.15 | 0.65 | 1.9 | 2.7 |
| css | 102 | 20.78 | 39.47 | 0.53 | 11.2 | 18.8 |
| fmt | 2 | 0.16 | 0.14 | 1.16 | 0.3 | 0.3 |
| hashmap | 11 | 0.65 | 0.96 | 0.67 | 0.8 | 0.8 |
| nbody | 2 | 0.17 | 0.15 | 1.08 | 0.3 | 0.3 |
| nes | 9 | 0.47 | 0.79 | 0.59 | 0.7 | 0.9 |
| parsing | 5 | 0.55 | 1.28 | 0.43 | 0.7 | 1.3 |
| raytracer | 9 | 1.02 | 0.87 | 1.17 | 2.5 | 2.3 |
| svg | 63 | 7.61 | 15.91 | 0.48 | 4.6 | 5.6 |
| text-search | 13 | 2.53 | 4.66 | 0.54 | 1.9 | 2.7 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.28 | 0.52 | 0.53 | 0.5 | 0.8 |
| bufreader | 4 | 0.49 | 0.69 | 0.72 | 0.7 | 0.8 |
| compression | 12 | 5.65 | 14.46 | 0.39 | 4.6 | 10.8 |
| css | 102 | 38.22 | 78.78 | 0.49 | 26.7 | 52.4 |
| fmt | 2 | 0.22 | 0.34 | 0.65 | 0.4 | 0.5 |
| hashmap | 11 | 0.82 | 1.32 | 0.62 | 0.9 | 1.1 |
| nbody | 2 | 0.24 | 0.37 | 0.65 | 0.4 | 0.5 |
| nes | 9 | 0.78 | 1.59 | 0.49 | 0.9 | 1.5 |
| parsing | 5 | 0.95 | 2.43 | 0.39 | 0.9 | 2.1 |
| raytracer | 9 | 1.08 | 1.13 | 0.96 | 2.5 | 2.5 |
| svg | 63 | 17.21 | 42.86 | 0.40 | 7.2 | 13.3 |
| text-search | 13 | 6.61 | 14.58 | 0.45 | 3.7 | 6.7 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 0.60× | 0 | 16 |
| bufreader | 1.00× | 1 | 0 |
| compression | 0.83× | 2 | 0 |
| css | 0.91× | 0 | 1 |
| fmt | 0.93× | 2 | 0 |
| hashmap | 0.70× | 1 | 4 |
| nbody | 0.75× | 0 | 1 |
| nes | 0.75× | 0 | 1 |
| parsing | 1.14× | 0 | 1 |
| raytracer | 0.68× | 0 | 1 |
| svg | 0.79× | 1 | 1 |
| text-search | 0.41× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 3.63 | 3.56 | 1.02 | unverified |
| arc-rc: arc_alloc_slice | 163.65 | 163.66 | 1.00 | unverified |
| arc-rc: arc_decrement | 2.34 | 2.23 | 1.05 | unverified |
| arc-rc: arc_deref | 0.57 | 0.11 | 5.16 | unverified |
| arc-rc: arc_deref_slice | 0.62 | 0.11 | 5.56 | unverified |
| arc-rc: arc_downgrade_upgrade | 5.36 | 4.86 | 1.10 | unverified |
| arc-rc: arc_drop | 7.25 | 7.09 | 1.02 | unverified |
| arc-rc: arc_increment | 2.67 | 2.48 | 1.08 | unverified |
| arc-rc: rc_alloc | 3.68 | 3.45 | 1.07 | unverified |
| arc-rc: rc_alloc_slice | 165.99 | 165.56 | 1.00 | unverified |
| arc-rc: rc_decrement | 0.23 | 0.12 | 1.94 | unverified |
| arc-rc: rc_deref | 0.61 | 0.11 | 5.51 | unverified |
| arc-rc: rc_deref_slice | 0.66 | 0.11 | 5.93 | unverified |
| arc-rc: rc_downgrade_upgrade | 0.79 | 0.74 | 1.06 | unverified |
| arc-rc: rc_drop | 3.72 | 3.47 | 1.07 | unverified |
| arc-rc: rc_increment | 0.48 | 0.37 | 1.28 | unverified |
| bufreader: bufreader_snappy | 61.38 | 61.31 | 1.00 | verified |
| compression: brotli-compress | 559.02 | 400.08 | 1.40 | verified |
| compression: brotli-decompress | 205.93 | 197.10 | 1.04 | verified |
| css: css-parse-fb | 159.55 | 145.33 | 1.10 | unverified |
| fmt: fmt-debug-derive | 97.23 | 90.61 | 1.07 | verified |
| fmt: fmt-write-str | 228.18 | 212.43 | 1.07 | verified |
| hashmap: hashmap_find_1m | 28.33 | 18.69 | 1.52 | unverified |
| hashmap: hashmap_find_misses_1m | 3.55 | 2.77 | 1.28 | unverified |
| hashmap: hashmap_insert_1m | 35.71 | 34.31 | 1.04 | unverified |
| hashmap: hashmap_iterate_1m | 2.35 | 1.19 | 1.97 | verified |
| hashmap: hashmap_remove_1m | 41.90 | 27.85 | 1.50 | unverified |
| nbody: nbody_5k | 893.85 | 670.05 | 1.33 | unverified |
| nes: pinky-nes15 | 217.85 | 162.80 | 1.34 | unverified |
| parsing: nom-json | 100.37 | 114.43 | 0.88 | unverified |
| raytracer: raytracer | 670.19 | 455.17 | 1.47 | unverified |
| svg: svg-parse-1 | 353.15 | 300.42 | 1.18 | unverified |
| svg: svg-render-1 | 140.35 | 101.73 | 1.38 | verified |
| text-search: regex-capture-1 | 3.64 | 1.12 | 3.25 | verified |
| text-search: regex-search-1 | 5.19 | 2.87 | 1.81 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51864155069) · [Results](results.json)
