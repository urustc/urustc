# Compiling and running programs of well-known crates

Measured compiler: urustc at `8b8e6589a`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.63× |
| Compiling at `-O3` | 2.06× |
| Generated code at `-O3` | 1.01× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `4a37bb15d` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.597× | 1.629× | +2.0% |
| Compiling at `-O3` | 1.923× | 2.057× | +7.0% |
| Generated code at `-O3` | 1.002× | 1.009× | +0.6% |
| Standard library, CPU s | 48.0 | 47.0 | -2.1% |
| `-O0` compile fmt, CPU s | 0.2 | 0.2 | -10.4% |
| arc-rc arc_drop, CPU ms | 7.4 | 6.7 | -10.4% |
| arc-rc rc_decrement, CPU ms | 0.4 | 0.2 | -46.2% |
| `-O3` compile css, CPU s | 59.5 | 48.1 | -19.1% |
| hashmap hashmap_find_1m, CPU ms | 28.9 | 32.0 | +10.9% |
| hashmap hashmap_find_misses_1m, CPU ms | 6.4 | 7.2 | +13.9% |
| hashmap hashmap_remove_1m, CPU ms | 43.6 | 48.6 | +11.3% |
| `-O3` compile nbody, CPU s | 0.3 | 0.3 | +10.1% |

51 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.18 | 0.26 | 0.68 | 0.5 | 0.6 |
| bufreader | 4 | 0.36 | 0.48 | 0.76 | 0.6 | 0.7 |
| compression | 12 | 3.02 | 4.92 | 0.61 | 2.8 | 4.2 |
| css | 102 | 29.35 | 62.28 | 0.47 | 16.4 | 29.5 |
| fmt | 2 | 0.15 | 0.20 | 0.77 | 0.4 | 0.5 |
| hashmap | 11 | 0.96 | 1.51 | 0.64 | 1.1 | 1.3 |
| nbody | 2 | 0.17 | 0.22 | 0.75 | 0.4 | 0.5 |
| nes | 9 | 0.75 | 1.16 | 0.64 | 1.0 | 1.3 |
| parsing | 5 | 0.90 | 1.88 | 0.48 | 1.0 | 1.9 |
| raytracer | 9 | 0.97 | 1.36 | 0.71 | 3.8 | 3.8 |
| svg | 63 | 12.23 | 26.45 | 0.46 | 6.8 | 9.4 |
| text-search | 13 | 3.83 | 7.42 | 0.52 | 2.7 | 4.3 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.37 | 0.79 | 0.47 | 0.8 | 1.2 |
| bufreader | 4 | 0.62 | 1.09 | 0.57 | 0.9 | 1.3 |
| compression | 12 | 8.35 | 22.01 | 0.38 | 6.8 | 16.4 |
| css | 102 | 48.15 | 118.92 | 0.40 | 30.9 | 76.0 |
| fmt | 2 | 0.27 | 0.47 | 0.58 | 0.5 | 0.7 |
| hashmap | 11 | 1.19 | 2.09 | 0.57 | 1.2 | 1.8 |
| nbody | 2 | 0.29 | 0.56 | 0.52 | 0.6 | 0.8 |
| nes | 9 | 1.33 | 2.60 | 0.51 | 1.5 | 2.4 |
| parsing | 5 | 1.58 | 3.64 | 0.44 | 1.5 | 3.1 |
| raytracer | 9 | 1.09 | 1.91 | 0.57 | 4.0 | 4.6 |
| svg | 63 | 30.09 | 71.82 | 0.42 | 12.0 | 22.1 |
| text-search | 13 | 9.99 | 21.52 | 0.46 | 5.5 | 10.1 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.06× | 0 | 16 |
| bufreader | 1.02× | 1 | 0 |
| compression | 0.98× | 2 | 0 |
| css | 1.05× | 0 | 1 |
| fmt | 1.00× | 2 | 0 |
| hashmap | 0.91× | 1 | 4 |
| nbody | 0.75× | 0 | 1 |
| nes | 0.99× | 0 | 1 |
| parsing | 1.43× | 0 | 1 |
| raytracer | 1.07× | 0 | 1 |
| svg | 0.99× | 1 | 1 |
| text-search | 0.98× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 6.92 | 6.92 | 1.00 | unverified |
| arc-rc: arc_alloc_slice | 243.74 | 247.16 | 0.99 | unverified |
| arc-rc: arc_decrement | 1.31 | 1.31 | 1.00 | unverified |
| arc-rc: arc_deref | 0.08 | 0.15 | 0.50 | unverified |
| arc-rc: arc_deref_slice | 0.24 | 0.15 | 1.52 | unverified |
| arc-rc: arc_downgrade_upgrade | 3.17 | 3.15 | 1.01 | unverified |
| arc-rc: arc_drop | 6.68 | 6.80 | 0.98 | unverified |
| arc-rc: arc_increment | 1.35 | 2.42 | 0.56 | unverified |
| arc-rc: rc_alloc | 6.93 | 6.92 | 1.00 | unverified |
| arc-rc: rc_alloc_slice | 246.61 | 245.36 | 1.01 | unverified |
| arc-rc: rc_decrement | 0.23 | 0.21 | 1.12 | unverified |
| arc-rc: rc_deref | 0.08 | 0.15 | 0.50 | unverified |
| arc-rc: rc_deref_slice | 0.24 | 0.15 | 1.53 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.46 | 1.33 | 1.09 | unverified |
| arc-rc: rc_drop | 7.11 | 6.79 | 1.05 | unverified |
| arc-rc: rc_increment | 0.80 | 0.80 | 1.00 | unverified |
| bufreader: bufreader_snappy | 99.68 | 101.53 | 0.98 | verified |
| compression: brotli-compress | 692.45 | 676.99 | 1.02 | verified |
| compression: brotli-decompress | 339.32 | 333.48 | 1.02 | verified |
| css: css-parse-fb | 227.81 | 239.17 | 0.95 | unverified |
| fmt: fmt-debug-derive | 182.93 | 190.58 | 0.96 | verified |
| fmt: fmt-write-str | 374.36 | 358.83 | 1.04 | verified |
| hashmap: hashmap_find_1m | 32.00 | 29.39 | 1.09 | unverified |
| hashmap: hashmap_find_misses_1m | 7.24 | 7.08 | 1.02 | unverified |
| hashmap: hashmap_insert_1m | 60.39 | 54.11 | 1.12 | unverified |
| hashmap: hashmap_iterate_1m | 2.57 | 2.33 | 1.10 | verified |
| hashmap: hashmap_remove_1m | 48.59 | 40.98 | 1.19 | unverified |
| nbody: nbody_5k | 1,422.57 | 1,064.27 | 1.34 | unverified |
| nes: pinky-nes15 | 298.00 | 295.66 | 1.01 | unverified |
| parsing: nom-json | 139.68 | 199.61 | 0.70 | unverified |
| raytracer: raytracer | 719.89 | 772.17 | 0.93 | unverified |
| svg: svg-parse-1 | 543.03 | 526.94 | 1.03 | unverified |
| svg: svg-render-1 | 155.13 | 155.42 | 1.00 | verified |
| text-search: regex-capture-1 | 2.25 | 2.04 | 1.10 | verified |
| text-search: regex-search-1 | 5.39 | 5.76 | 0.94 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53243962393) · [Results](results.json)
