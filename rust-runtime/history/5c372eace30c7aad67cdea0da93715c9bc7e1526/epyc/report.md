# Compiling and running programs of well-known crates

Measured compiler: urustc at `5c372eace`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.73× |
| Compiling at `-O3` | 2.08× |
| Generated code at `-O3` | 1.03× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `f24d6f61b` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.709× | 1.735× | +1.5% |
| Compiling at `-O3` | 2.126× | 2.081× | -2.1% |
| Generated code at `-O3` | 1.004× | 1.025× | +2.1% |
| Standard library, CPU s | 29.0 | 29.1 | +0.3% |
| `-O0` compile nbody, CPU s | 0.1 | 0.1 | -10.1% |
| `-O0` compile parsing, CPU s | 0.6 | 0.5 | -11.6% |
| `-O0` compile raytracer, CPU s | 0.6 | 0.5 | -11.2% |
| `-O3` compile css, CPU s | 35.9 | 29.3 | -18.1% |
| `-O3` compile raytracer, CPU s | 0.7 | 0.7 | -10.9% |

54 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.11 | 0.17 | 0.67 | 0.3 | 0.4 |
| bufreader | 4 | 0.22 | 0.33 | 0.68 | 0.4 | 0.5 |
| compression | 12 | 1.85 | 3.10 | 0.60 | 1.8 | 2.6 |
| css | 102 | 16.84 | 37.71 | 0.45 | 9.8 | 18.4 |
| fmt | 2 | 0.10 | 0.14 | 0.72 | 0.3 | 0.3 |
| hashmap | 11 | 0.56 | 0.94 | 0.60 | 0.6 | 0.8 |
| nbody | 2 | 0.10 | 0.15 | 0.71 | 0.3 | 0.3 |
| nes | 9 | 0.43 | 0.75 | 0.58 | 0.6 | 0.9 |
| parsing | 5 | 0.52 | 1.18 | 0.44 | 0.6 | 1.2 |
| raytracer | 9 | 0.54 | 0.85 | 0.63 | 2.3 | 2.3 |
| svg | 63 | 6.97 | 14.96 | 0.47 | 4.0 | 5.3 |
| text-search | 13 | 2.15 | 4.44 | 0.48 | 1.6 | 2.6 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.23 | 0.50 | 0.46 | 0.5 | 0.8 |
| bufreader | 4 | 0.42 | 0.69 | 0.60 | 0.6 | 0.8 |
| compression | 12 | 5.25 | 13.71 | 0.38 | 4.3 | 10.3 |
| css | 102 | 29.35 | 77.72 | 0.38 | 19.6 | 51.0 |
| fmt | 2 | 0.17 | 0.32 | 0.54 | 0.3 | 0.5 |
| hashmap | 11 | 0.70 | 1.29 | 0.54 | 0.8 | 1.1 |
| nbody | 2 | 0.18 | 0.36 | 0.51 | 0.4 | 0.5 |
| nes | 9 | 0.81 | 1.47 | 0.55 | 0.9 | 1.4 |
| parsing | 5 | 0.92 | 2.30 | 0.40 | 0.9 | 2.0 |
| raytracer | 9 | 0.67 | 1.13 | 0.59 | 2.4 | 2.6 |
| svg | 63 | 17.33 | 41.53 | 0.42 | 7.1 | 12.7 |
| text-search | 13 | 6.86 | 14.80 | 0.46 | 3.7 | 6.8 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.09× | 0 | 16 |
| bufreader | 0.99× | 1 | 0 |
| compression | 1.00× | 2 | 0 |
| css | 1.09× | 0 | 1 |
| fmt | 0.98× | 2 | 0 |
| hashmap | 0.98× | 1 | 4 |
| nbody | 0.75× | 0 | 1 |
| nes | 1.04× | 0 | 1 |
| parsing | 1.49× | 0 | 1 |
| raytracer | 1.04× | 0 | 1 |
| svg | 1.08× | 1 | 1 |
| text-search | 0.93× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 3.55 | 3.44 | 1.03 | unverified |
| arc-rc: arc_alloc_slice | 165.31 | 162.05 | 1.02 | unverified |
| arc-rc: arc_decrement | 2.22 | 2.23 | 1.00 | unverified |
| arc-rc: arc_deref | 0.06 | 0.11 | 0.50 | unverified |
| arc-rc: arc_deref_slice | 0.11 | 0.11 | 1.00 | unverified |
| arc-rc: arc_downgrade_upgrade | 5.13 | 4.80 | 1.07 | unverified |
| arc-rc: arc_drop | 6.92 | 6.92 | 1.00 | unverified |
| arc-rc: arc_increment | 2.56 | 2.45 | 1.04 | unverified |
| arc-rc: rc_alloc | 3.53 | 3.42 | 1.03 | unverified |
| arc-rc: rc_alloc_slice | 167.03 | 164.62 | 1.01 | unverified |
| arc-rc: rc_decrement | 0.13 | 0.12 | 1.05 | unverified |
| arc-rc: rc_deref | 0.06 | 0.11 | 0.49 | unverified |
| arc-rc: rc_deref_slice | 0.11 | 0.12 | 0.95 | unverified |
| arc-rc: rc_downgrade_upgrade | 0.62 | 0.61 | 1.02 | unverified |
| arc-rc: rc_drop | 3.71 | 3.57 | 1.04 | unverified |
| arc-rc: rc_increment | 0.32 | 0.38 | 0.83 | unverified |
| bufreader: bufreader_snappy | 61.16 | 60.51 | 1.01 | verified |
| compression: brotli-compress | 413.33 | 419.09 | 0.99 | verified |
| compression: brotli-decompress | 206.60 | 201.93 | 1.02 | verified |
| css: css-parse-fb | 137.25 | 148.98 | 0.92 | unverified |
| fmt: fmt-debug-derive | 100.91 | 99.73 | 1.01 | verified |
| fmt: fmt-write-str | 218.37 | 212.55 | 1.03 | verified |
| hashmap: hashmap_find_1m | 28.45 | 24.50 | 1.16 | unverified |
| hashmap: hashmap_find_misses_1m | 2.77 | 3.02 | 0.92 | unverified |
| hashmap: hashmap_insert_1m | 36.72 | 36.50 | 1.01 | unverified |
| hashmap: hashmap_iterate_1m | 1.30 | 1.30 | 1.01 | verified |
| hashmap: hashmap_remove_1m | 36.26 | 34.80 | 1.04 | unverified |
| nbody: nbody_5k | 893.95 | 673.04 | 1.33 | unverified |
| nes: pinky-nes15 | 159.39 | 166.19 | 0.96 | unverified |
| parsing: nom-json | 80.13 | 119.12 | 0.67 | unverified |
| raytracer: raytracer | 394.15 | 409.31 | 0.96 | unverified |
| svg: svg-parse-1 | 303.07 | 320.02 | 0.95 | unverified |
| svg: svg-render-1 | 95.68 | 105.50 | 0.91 | verified |
| text-search: regex-capture-1 | 1.33 | 1.24 | 1.08 | verified |
| text-search: regex-search-1 | 3.26 | 3.03 | 1.08 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53194760150) · [Results](results.json)
