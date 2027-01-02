# Compiling and running programs of well-known crates

Measured compiler: urustc at `292905280`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.58× |
| Compiling at `-O3` | 1.98× |
| Generated code at `-O3` | 1.01× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `8b8e6589a` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.629× | 1.584× | -2.8% |
| Compiling at `-O3` | 2.057× | 1.975× | -4.0% |
| Generated code at `-O3` | 1.009× | 1.014× | +0.5% |
| Standard library, CPU s | 47.0 | 45.2 | -3.8% |
| hashmap hashmap_find_1m, CPU ms | 32.0 | 21.9 | -31.6% |
| hashmap hashmap_find_misses_1m, CPU ms | 7.2 | 6.1 | -16.1% |
| hashmap hashmap_insert_1m, CPU ms | 60.4 | 49.4 | -18.1% |
| hashmap hashmap_remove_1m, CPU ms | 48.6 | 31.4 | -35.3% |

55 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.17 | 0.25 | 0.68 | 0.5 | 0.6 |
| bufreader | 4 | 0.38 | 0.47 | 0.81 | 0.6 | 0.7 |
| compression | 12 | 2.86 | 4.53 | 0.63 | 2.7 | 3.9 |
| css | 102 | 27.87 | 57.94 | 0.48 | 15.3 | 27.3 |
| fmt | 2 | 0.16 | 0.19 | 0.83 | 0.4 | 0.4 |
| hashmap | 11 | 0.91 | 1.43 | 0.64 | 1.0 | 1.2 |
| nbody | 2 | 0.16 | 0.21 | 0.77 | 0.4 | 0.5 |
| nes | 9 | 0.70 | 1.10 | 0.64 | 1.0 | 1.2 |
| parsing | 5 | 0.83 | 1.74 | 0.48 | 0.9 | 1.8 |
| raytracer | 9 | 0.90 | 1.27 | 0.71 | 3.7 | 3.7 |
| svg | 63 | 11.59 | 23.11 | 0.50 | 6.4 | 8.0 |
| text-search | 13 | 3.57 | 6.52 | 0.55 | 2.5 | 3.8 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.35 | 0.70 | 0.49 | 0.7 | 1.1 |
| bufreader | 4 | 0.58 | 0.95 | 0.61 | 0.8 | 1.1 |
| compression | 12 | 7.70 | 19.28 | 0.40 | 6.2 | 14.3 |
| css | 102 | 45.81 | 111.99 | 0.41 | 29.2 | 71.5 |
| fmt | 2 | 0.26 | 0.44 | 0.58 | 0.5 | 0.7 |
| hashmap | 11 | 1.09 | 1.92 | 0.57 | 1.1 | 1.6 |
| nbody | 2 | 0.27 | 0.50 | 0.54 | 0.5 | 0.8 |
| nes | 9 | 1.23 | 2.11 | 0.58 | 1.4 | 2.0 |
| parsing | 5 | 1.45 | 3.30 | 0.44 | 1.4 | 2.8 |
| raytracer | 9 | 1.03 | 1.66 | 0.62 | 3.7 | 3.9 |
| svg | 63 | 27.61 | 62.25 | 0.44 | 11.0 | 19.3 |
| text-search | 13 | 9.60 | 20.73 | 0.46 | 5.3 | 9.0 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.06× | 0 | 16 |
| bufreader | 1.02× | 1 | 0 |
| compression | 0.98× | 2 | 0 |
| css | 1.06× | 0 | 1 |
| fmt | 1.00× | 2 | 0 |
| hashmap | 0.95× | 1 | 4 |
| nbody | 0.75× | 0 | 1 |
| nes | 1.00× | 0 | 1 |
| parsing | 1.44× | 0 | 1 |
| raytracer | 1.07× | 0 | 1 |
| svg | 0.98× | 1 | 1 |
| text-search | 0.98× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 6.91 | 6.92 | 1.00 | unverified |
| arc-rc: arc_alloc_slice | 239.58 | 239.98 | 1.00 | unverified |
| arc-rc: arc_decrement | 1.31 | 1.30 | 1.01 | unverified |
| arc-rc: arc_deref | 0.08 | 0.15 | 0.50 | unverified |
| arc-rc: arc_deref_slice | 0.24 | 0.15 | 1.53 | unverified |
| arc-rc: arc_downgrade_upgrade | 3.18 | 3.15 | 1.01 | unverified |
| arc-rc: arc_drop | 6.66 | 6.79 | 0.98 | unverified |
| arc-rc: arc_increment | 1.36 | 2.42 | 0.56 | unverified |
| arc-rc: rc_alloc | 6.94 | 6.89 | 1.01 | unverified |
| arc-rc: rc_alloc_slice | 239.88 | 240.42 | 1.00 | unverified |
| arc-rc: rc_decrement | 0.24 | 0.22 | 1.09 | unverified |
| arc-rc: rc_deref | 0.08 | 0.15 | 0.50 | unverified |
| arc-rc: rc_deref_slice | 0.23 | 0.15 | 1.50 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.46 | 1.34 | 1.09 | unverified |
| arc-rc: rc_drop | 7.09 | 6.77 | 1.05 | unverified |
| arc-rc: rc_increment | 0.80 | 0.79 | 1.00 | unverified |
| bufreader: bufreader_snappy | 96.55 | 98.29 | 0.98 | verified |
| compression: brotli-compress | 640.07 | 634.55 | 1.01 | verified |
| compression: brotli-decompress | 331.65 | 324.47 | 1.02 | verified |
| css: css-parse-fb | 222.18 | 235.05 | 0.95 | unverified |
| fmt: fmt-debug-derive | 180.85 | 187.60 | 0.96 | verified |
| fmt: fmt-write-str | 366.16 | 353.49 | 1.04 | verified |
| hashmap: hashmap_find_1m | 21.90 | 21.33 | 1.03 | unverified |
| hashmap: hashmap_find_misses_1m | 6.08 | 5.96 | 1.02 | unverified |
| hashmap: hashmap_insert_1m | 49.44 | 46.62 | 1.06 | unverified |
| hashmap: hashmap_iterate_1m | 2.58 | 2.20 | 1.17 | verified |
| hashmap: hashmap_remove_1m | 31.42 | 31.39 | 1.00 | unverified |
| nbody: nbody_5k | 1,419.88 | 1,062.70 | 1.34 | unverified |
| nes: pinky-nes15 | 296.43 | 295.37 | 1.00 | unverified |
| parsing: nom-json | 135.55 | 195.51 | 0.69 | unverified |
| raytracer: raytracer | 719.08 | 770.90 | 0.93 | unverified |
| svg: svg-parse-1 | 530.25 | 511.99 | 1.04 | unverified |
| svg: svg-render-1 | 149.64 | 149.66 | 1.00 | verified |
| text-search: regex-capture-1 | 2.22 | 2.00 | 1.11 | verified |
| text-search: regex-search-1 | 5.38 | 5.74 | 0.94 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53255742887) · [Results](results.json)
