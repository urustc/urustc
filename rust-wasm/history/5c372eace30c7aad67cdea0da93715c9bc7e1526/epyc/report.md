# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `5c372eace`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 4.

urustc links modules itself. rustc uses `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.55× |
| Compiling at `-O3` | 1.77× |
| Generated code at `-O3` | 1.01× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `67b440b29` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.525× | 1.547× | +1.4% |
| Compiling at `-O3` | 1.692× | 1.766× | +4.4% |
| Generated code at `-O3` | 1.003× | 1.011× | +0.8% |
| Standard library, CPU s | 0.0 | 0.0 | +3.7% |
| `-O0` compile bufreader, CPU s | 0.3 | 0.3 | +10.4% |
| `-O0` compile compression, CPU s | 1.9 | 2.1 | +11.1% |
| `-O0` compile fmt, CPU s | 0.1 | 0.1 | +11.3% |
| arc-rc arc_decrement, CPU ms | 0.2 | 0.2 | +26.0% |
| arc-rc arc_increment, CPU ms | 0.5 | 0.6 | +17.4% |
| arc-rc rc_increment, CPU ms | 0.5 | 0.6 | +16.1% |
| compression brotli-decompress, CPU ms | 145.0 | 160.4 | +10.6% |
| `-O3` compile css, CPU s | 58.1 | 33.7 | -41.9% |
| raytracer raytracer, CPU ms | 801.1 | 630.5 | -21.3% |
| text-search regex-capture-1, CPU ms | 16.5 | 19.2 | +16.1% |

49 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.14 | 0.18 | 0.82 | 0.4 | 0.5 |
| bufreader | 4 | 0.32 | 0.43 | 0.75 | 0.6 | 0.7 |
| compression | 12 | 2.15 | 3.61 | 0.59 | 2.1 | 3.1 |
| css | 101 | 20.71 | 39.13 | 0.53 | 11.0 | 19.4 |
| fmt | 2 | 0.14 | 0.14 | 0.97 | 0.4 | 0.4 |
| hashmap | 11 | 0.64 | 0.98 | 0.65 | 0.8 | 0.9 |
| nbody | 2 | 0.14 | 0.15 | 0.88 | 0.4 | 0.4 |
| nes | 9 | 0.46 | 0.88 | 0.52 | 0.7 | 1.0 |
| parsing | 5 | 0.51 | 1.20 | 0.42 | 0.7 | 1.3 |
| raytracer | 9 | 0.71 | 0.70 | 1.01 | 2.2 | 2.0 |
| svg | 60 | 7.08 | 16.10 | 0.44 | 4.4 | 5.7 |
| text-search | 13 | 2.36 | 4.70 | 0.50 | 1.9 | 2.9 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.26 | 0.43 | 0.60 | 0.5 | 0.7 |
| bufreader | 4 | 0.47 | 0.63 | 0.75 | 0.7 | 0.8 |
| compression | 12 | 5.14 | 11.53 | 0.45 | 4.3 | 9.1 |
| css | 101 | 33.71 | 72.29 | 0.47 | 22.4 | 46.6 |
| fmt | 2 | 0.21 | 0.28 | 0.75 | 0.4 | 0.5 |
| hashmap | 11 | 0.77 | 1.35 | 0.57 | 0.9 | 1.2 |
| nbody | 2 | 0.22 | 0.33 | 0.67 | 0.4 | 0.6 |
| nes | 9 | 0.76 | 1.45 | 0.52 | 1.0 | 1.5 |
| parsing | 5 | 0.94 | 2.17 | 0.43 | 1.1 | 2.1 |
| raytracer | 9 | 0.81 | 0.92 | 0.88 | 2.3 | 2.2 |
| svg | 60 | 16.90 | 38.56 | 0.44 | 7.3 | 12.4 |
| text-search | 13 | 6.38 | 13.46 | 0.47 | 4.0 | 7.3 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.27× | 0 | 16 |
| bufreader | 0.83× | 1 | 0 |
| compression | 0.97× | 2 | 0 |
| css | 1.14× | 0 | 1 |
| fmt | 0.93× | 2 | 0 |
| hashmap | 0.97× | 1 | 4 |
| nbody | 0.99× | 0 | 1 |
| nes | 1.05× | 0 | 1 |
| parsing | 1.16× | 0 | 1 |
| raytracer | 1.02× | 0 | 1 |
| svg | 0.95× | 1 | 1 |
| text-search | 0.93× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 3.14 | 3.90 | 0.81 | unverified |
| arc-rc: arc_alloc_slice | 28.45 | 27.99 | 1.02 | unverified |
| arc-rc: arc_decrement | 0.22 | 0.24 | 0.95 | unverified |
| arc-rc: arc_deref | 0.01 | 0.03 | 0.48 | unverified |
| arc-rc: arc_deref_slice | 0.11 | 0.12 | 0.96 | unverified |
| arc-rc: arc_downgrade_upgrade | 0.99 | 1.06 | 0.93 | unverified |
| arc-rc: arc_drop | 4.81 | 4.94 | 0.97 | unverified |
| arc-rc: arc_increment | 0.58 | 0.61 | 0.94 | unverified |
| arc-rc: rc_alloc | 3.15 | 3.75 | 0.84 | unverified |
| arc-rc: rc_alloc_slice | 27.58 | 22.03 | 1.25 | unverified |
| arc-rc: rc_decrement | 0.23 | 0.23 | 1.00 | unverified |
| arc-rc: rc_deref | 0.01 | 0.03 | 0.50 | unverified |
| arc-rc: rc_deref_slice | 0.01 | 0.11 | 0.13 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.04 | 0.89 | 1.16 | unverified |
| arc-rc: rc_drop | 4.70 | 4.88 | 0.96 | unverified |
| arc-rc: rc_increment | 0.57 | 0.60 | 0.95 | unverified |
| bufreader: bufreader_snappy | 60.31 | 50.30 | 1.20 | verified |
| compression: brotli-compress | 562.75 | 524.75 | 1.07 | verified |
| compression: brotli-decompress | 160.35 | 161.30 | 0.99 | verified |
| css: css-parse-fb | 152.23 | 172.86 | 0.88 | unverified |
| fmt: fmt-debug-derive | 191.59 | 176.41 | 1.09 | verified |
| fmt: fmt-write-str | 361.11 | 338.52 | 1.07 | verified |
| hashmap: hashmap_find_1m | 45.12 | 43.53 | 1.04 | unverified |
| hashmap: hashmap_find_misses_1m | 32.16 | 34.65 | 0.93 | unverified |
| hashmap: hashmap_insert_1m | 12.95 | 14.13 | 0.92 | unverified |
| hashmap: hashmap_iterate_1m | 1.67 | 1.61 | 1.04 | verified |
| hashmap: hashmap_remove_1m | 84.08 | 67.47 | 1.25 | unverified |
| nbody: nbody_5k | 956.77 | 946.74 | 1.01 | unverified |
| nes: pinky-nes15 | 279.19 | 294.54 | 0.95 | unverified |
| parsing: nom-json | 146.04 | 169.84 | 0.86 | unverified |
| raytracer: raytracer | 630.50 | 640.52 | 0.98 | unverified |
| svg: svg-parse-1 | 480.78 | 497.19 | 0.97 | unverified |
| svg: svg-render-1 | 210.40 | 182.12 | 1.16 | verified |
| text-search: regex-capture-1 | 19.16 | 16.93 | 1.13 | verified |
| text-search: regex-search-1 | 9.57 | 9.36 | 1.02 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53194760150) · [Results](results.json)
