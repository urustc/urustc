# Compiling and running programs of well-known crates

Measured compiler: urustc at `e37f23a84`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 4.

Both compilers use `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.92× |
| Compiling at `-O3` | 2.20× |
| Generated code at `-O3` | 0.81× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

## Change since the last published result

Against `673fb43de` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different linker or unrecorded linker).

Coverage gained: `compile-O0: arc-rc`, `compile-O0: bufreader`, `compile-O0: compression`, `compile-O0: css`, `compile-O0: fmt`, `compile-O0: hashmap`, `compile-O0: nbody`, `compile-O0: nes`, `compile-O0: parsing`, `compile-O0: raytracer`, `compile-O0: svg`, `compile-O0: text-search`.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.13 | 0.22 | 0.59 | 0.4 | 0.5 |
| bufreader | 4 | 0.25 | 0.41 | 0.62 | 0.5 | 0.6 |
| compression | 12 | 2.22 | 4.05 | 0.55 | 2.1 | 3.4 |
| css | 102 | 19.95 | 49.63 | 0.40 | 11.8 | 23.7 |
| fmt | 2 | 0.11 | 0.18 | 0.65 | 0.3 | 0.4 |
| hashmap | 11 | 0.67 | 1.23 | 0.54 | 0.8 | 1.1 |
| nbody | 2 | 0.12 | 0.19 | 0.61 | 0.3 | 0.4 |
| nes | 9 | 0.50 | 0.99 | 0.51 | 0.7 | 1.1 |
| parsing | 5 | 0.62 | 1.57 | 0.40 | 0.7 | 1.5 |
| raytracer | 9 | 0.65 | 1.10 | 0.60 | 2.9 | 3.0 |
| svg | 63 | 8.35 | 19.78 | 0.42 | 4.8 | 6.8 |
| text-search | 13 | 2.69 | 5.79 | 0.46 | 2.0 | 3.2 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.26 | 0.62 | 0.43 | 0.5 | 0.9 |
| bufreader | 4 | 0.44 | 0.82 | 0.54 | 0.6 | 1.0 |
| compression | 12 | 6.61 | 17.44 | 0.38 | 5.4 | 12.7 |
| css | 102 | 44.57 | 99.93 | 0.45 | 33.3 | 65.3 |
| fmt | 2 | 0.20 | 0.40 | 0.51 | 0.4 | 0.6 |
| hashmap | 11 | 0.82 | 1.67 | 0.49 | 0.9 | 1.4 |
| nbody | 2 | 0.20 | 0.44 | 0.46 | 0.4 | 0.7 |
| nes | 9 | 0.90 | 1.88 | 0.48 | 1.2 | 1.7 |
| parsing | 5 | 1.15 | 2.93 | 0.39 | 1.1 | 2.5 |
| raytracer | 9 | 0.79 | 1.52 | 0.52 | 3.0 | 3.3 |
| svg | 63 | 21.13 | 53.57 | 0.39 | 8.7 | 16.4 |
| text-search | 13 | 8.09 | 17.48 | 0.46 | 4.4 | 8.5 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 0.60× | 0 | 16 |
| bufreader | 0.99× | 1 | 0 |
| compression | 0.80× | 2 | 0 |
| css | 1.00× | 0 | 1 |
| fmt | 0.90× | 2 | 0 |
| hashmap | 0.80× | 1 | 4 |
| nbody | 0.74× | 0 | 1 |
| nes | 0.71× | 0 | 1 |
| parsing | 1.15× | 0 | 1 |
| raytracer | 0.90× | 0 | 1 |
| svg | 0.77× | 1 | 1 |
| text-search | 0.57× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 6.52 | 6.20 | 1.05 | unverified |
| arc-rc: arc_alloc_slice | 221.98 | 212.24 | 1.05 | unverified |
| arc-rc: arc_decrement | 1.12 | 1.14 | 0.99 | unverified |
| arc-rc: arc_deref | 0.69 | 0.14 | 5.03 | unverified |
| arc-rc: arc_deref_slice | 0.82 | 0.14 | 6.02 | unverified |
| arc-rc: arc_downgrade_upgrade | 3.05 | 2.74 | 1.11 | unverified |
| arc-rc: arc_drop | 6.30 | 5.68 | 1.11 | unverified |
| arc-rc: arc_increment | 1.17 | 1.18 | 1.00 | unverified |
| arc-rc: rc_alloc | 6.21 | 6.03 | 1.03 | unverified |
| arc-rc: rc_alloc_slice | 223.82 | 211.18 | 1.06 | unverified |
| arc-rc: rc_decrement | 0.41 | 0.27 | 1.50 | unverified |
| arc-rc: rc_deref | 0.82 | 0.14 | 6.02 | unverified |
| arc-rc: rc_deref_slice | 0.82 | 0.14 | 6.02 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.39 | 1.12 | 1.24 | unverified |
| arc-rc: rc_drop | 6.25 | 5.77 | 1.08 | unverified |
| arc-rc: rc_increment | 0.83 | 0.70 | 1.18 | unverified |
| bufreader: bufreader_snappy | 83.09 | 82.32 | 1.01 | verified |
| compression: brotli-compress | 797.00 | 532.87 | 1.50 | verified |
| compression: brotli-decompress | 278.47 | 269.40 | 1.03 | verified |
| css: css-parse-fb | 199.93 | 200.69 | 1.00 | unverified |
| fmt: fmt-debug-derive | 153.15 | 135.28 | 1.13 | verified |
| fmt: fmt-write-str | 327.56 | 300.53 | 1.09 | verified |
| hashmap: hashmap_find_1m | 29.66 | 28.00 | 1.06 | unverified |
| hashmap: hashmap_find_misses_1m | 5.83 | 4.25 | 1.37 | unverified |
| hashmap: hashmap_insert_1m | 46.57 | 43.44 | 1.07 | unverified |
| hashmap: hashmap_iterate_1m | 2.84 | 1.59 | 1.79 | verified |
| hashmap: hashmap_remove_1m | 36.04 | 33.28 | 1.08 | unverified |
| nbody: nbody_5k | 1,347.98 | 999.96 | 1.35 | unverified |
| nes: pinky-nes15 | 323.03 | 230.31 | 1.40 | unverified |
| parsing: nom-json | 140.94 | 161.74 | 0.87 | unverified |
| raytracer: raytracer | 737.61 | 661.24 | 1.12 | unverified |
| svg: svg-parse-1 | 468.72 | 406.31 | 1.15 | unverified |
| svg: svg-render-1 | 197.39 | 135.48 | 1.46 | verified |
| text-search: regex-capture-1 | 2.81 | 1.52 | 1.85 | verified |
| text-search: regex-search-1 | 6.51 | 3.94 | 1.65 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51965126388) · [Results](results.json)
