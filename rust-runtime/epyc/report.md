# Compiling and running programs of well-known crates

Measured compiler: urustc at `034885230`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.68× |
| Compiling at `-O3` | 2.03× |
| Generated code at `-O3` | 1.00× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `9233eccba` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.725× | 1.676× | -2.9% |
| Compiling at `-O3` | 2.046× | 2.032× | -0.7% |
| Generated code at `-O3` | 1.003× | 1.004× | +0.1% |
| Standard library, CPU s | 36.2 | 34.9 | -3.6% |
| arc-rc rc_drop, CPU ms | 6.0 | 8.8 | +47.7% |
| `-O3` compile css, CPU s | 48.0 | 35.3 | -26.4% |
| hashmap hashmap_find_1m, CPU ms | 27.9 | 23.5 | -15.7% |
| hashmap hashmap_find_misses_1m, CPU ms | 5.3 | 4.4 | -17.2% |
| hashmap hashmap_remove_1m, CPU ms | 35.3 | 31.7 | -10.1% |
| `-O3` compile parsing, CPU s | 1.2 | 1.1 | -10.1% |
| parsing nom-json, CPU ms | 125.6 | 112.4 | -10.5% |

52 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.14 | 0.20 | 0.68 | 0.4 | 0.5 |
| bufreader | 4 | 0.28 | 0.39 | 0.72 | 0.5 | 0.6 |
| compression | 12 | 2.30 | 3.70 | 0.62 | 2.2 | 3.2 |
| css | 102 | 20.97 | 45.70 | 0.46 | 12.0 | 22.0 |
| fmt | 2 | 0.12 | 0.16 | 0.78 | 0.3 | 0.4 |
| hashmap | 11 | 0.69 | 1.14 | 0.60 | 0.8 | 1.0 |
| nbody | 2 | 0.13 | 0.17 | 0.75 | 0.3 | 0.4 |
| nes | 9 | 0.53 | 0.88 | 0.60 | 0.8 | 1.0 |
| parsing | 5 | 0.64 | 1.42 | 0.45 | 0.8 | 1.4 |
| raytracer | 9 | 0.66 | 1.05 | 0.63 | 2.9 | 2.9 |
| svg | 63 | 8.61 | 17.94 | 0.48 | 4.9 | 6.4 |
| text-search | 13 | 2.70 | 5.29 | 0.51 | 2.0 | 3.1 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.28 | 0.57 | 0.49 | 0.6 | 0.9 |
| bufreader | 4 | 0.47 | 0.76 | 0.61 | 0.6 | 0.9 |
| compression | 12 | 6.17 | 15.71 | 0.39 | 5.0 | 11.7 |
| css | 102 | 35.30 | 90.21 | 0.39 | 23.3 | 58.9 |
| fmt | 2 | 0.20 | 0.37 | 0.55 | 0.4 | 0.6 |
| hashmap | 11 | 0.85 | 1.51 | 0.56 | 0.9 | 1.3 |
| nbody | 2 | 0.21 | 0.41 | 0.52 | 0.4 | 0.6 |
| nes | 9 | 0.92 | 1.73 | 0.53 | 1.0 | 1.7 |
| parsing | 5 | 1.11 | 2.64 | 0.42 | 1.1 | 2.3 |
| raytracer | 9 | 0.81 | 1.34 | 0.60 | 3.0 | 3.1 |
| svg | 63 | 20.94 | 48.36 | 0.43 | 8.5 | 14.9 |
| text-search | 13 | 7.51 | 16.03 | 0.47 | 4.2 | 7.7 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 0.96× | 0 | 16 |
| bufreader | 1.02× | 1 | 0 |
| compression | 0.96× | 2 | 0 |
| css | 1.06× | 0 | 1 |
| fmt | 1.02× | 2 | 0 |
| hashmap | 0.99× | 1 | 4 |
| nbody | 0.74× | 0 | 1 |
| nes | 1.01× | 0 | 1 |
| parsing | 1.43× | 0 | 1 |
| raytracer | 1.02× | 0 | 1 |
| svg | 1.00× | 1 | 1 |
| text-search | 0.96× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 5.88 | 6.01 | 0.98 | unverified |
| arc-rc: arc_alloc_slice | 217.68 | 217.71 | 1.00 | unverified |
| arc-rc: arc_decrement | 1.15 | 1.13 | 1.02 | unverified |
| arc-rc: arc_deref | 0.07 | 0.14 | 0.50 | unverified |
| arc-rc: arc_deref_slice | 0.21 | 0.14 | 1.52 | unverified |
| arc-rc: arc_downgrade_upgrade | 2.78 | 2.74 | 1.02 | unverified |
| arc-rc: arc_drop | 6.02 | 5.75 | 1.05 | unverified |
| arc-rc: arc_increment | 1.21 | 1.17 | 1.03 | unverified |
| arc-rc: rc_alloc | 5.62 | 5.69 | 0.99 | unverified |
| arc-rc: rc_alloc_slice | 217.42 | 216.44 | 1.00 | unverified |
| arc-rc: rc_decrement | 0.27 | 0.18 | 1.55 | unverified |
| arc-rc: rc_deref | 0.07 | 0.14 | 0.50 | unverified |
| arc-rc: rc_deref_slice | 0.21 | 0.14 | 1.52 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.32 | 1.12 | 1.17 | unverified |
| arc-rc: rc_drop | 8.81 | 5.70 | 1.55 | unverified |
| arc-rc: rc_increment | 0.76 | 0.70 | 1.08 | unverified |
| bufreader: bufreader_snappy | 81.79 | 83.28 | 0.98 | verified |
| compression: brotli-compress | 540.26 | 525.96 | 1.03 | verified |
| compression: brotli-decompress | 274.47 | 260.83 | 1.05 | verified |
| css: css-parse-fb | 187.73 | 198.10 | 0.95 | unverified |
| fmt: fmt-debug-derive | 154.85 | 161.66 | 0.96 | verified |
| fmt: fmt-write-str | 310.77 | 310.13 | 1.00 | verified |
| hashmap: hashmap_find_1m | 23.54 | 25.08 | 0.94 | unverified |
| hashmap: hashmap_find_misses_1m | 4.39 | 4.18 | 1.05 | unverified |
| hashmap: hashmap_insert_1m | 45.54 | 44.02 | 1.03 | unverified |
| hashmap: hashmap_iterate_1m | 1.72 | 1.56 | 1.10 | verified |
| hashmap: hashmap_remove_1m | 31.72 | 33.70 | 0.94 | unverified |
| nbody: nbody_5k | 1,350.97 | 995.30 | 1.36 | unverified |
| nes: pinky-nes15 | 228.83 | 232.02 | 0.99 | unverified |
| parsing: nom-json | 112.40 | 160.45 | 0.70 | unverified |
| raytracer: raytracer | 614.34 | 627.97 | 0.98 | unverified |
| svg: svg-parse-1 | 425.01 | 403.69 | 1.05 | unverified |
| svg: svg-render-1 | 125.70 | 133.00 | 0.95 | verified |
| text-search: regex-capture-1 | 1.66 | 1.50 | 1.11 | verified |
| text-search: regex-search-1 | 4.00 | 4.05 | 0.99 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53267618561) · [Results](results.json)
