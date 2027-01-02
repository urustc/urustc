# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `8b8e6589a`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: INTEL(R) XEON(R) PLATINUM 8573C. Jobs: 4.

urustc links modules itself. rustc uses `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.48× |
| Compiling at `-O3` | 1.73× |
| Generated code at `-O3` | 1.03× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `5c372eace` on AMD EPYC 9V45 96-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.20 | 0.22 | 0.89 | 0.6 | 0.6 |
| bufreader | 4 | 0.42 | 0.45 | 0.92 | 0.7 | 0.7 |
| compression | 12 | 2.76 | 4.84 | 0.57 | 2.7 | 4.2 |
| css | 101 | 26.81 | 53.46 | 0.50 | 14.6 | 26.2 |
| fmt | 2 | 0.19 | 0.18 | 1.04 | 0.5 | 0.5 |
| hashmap | 11 | 0.88 | 1.34 | 0.65 | 1.1 | 1.2 |
| nbody | 2 | 0.20 | 0.20 | 0.97 | 0.5 | 0.5 |
| nes | 9 | 0.62 | 1.10 | 0.56 | 1.0 | 1.3 |
| parsing | 5 | 0.73 | 1.62 | 0.45 | 1.0 | 1.7 |
| raytracer | 9 | 0.83 | 0.88 | 0.94 | 2.9 | 2.8 |
| svg | 60 | 9.50 | 21.41 | 0.44 | 5.9 | 7.5 |
| text-search | 13 | 3.20 | 6.11 | 0.52 | 2.5 | 3.8 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.36 | 0.60 | 0.60 | 0.7 | 1.0 |
| bufreader | 4 | 0.64 | 0.86 | 0.74 | 0.9 | 1.1 |
| compression | 12 | 7.66 | 16.06 | 0.48 | 6.3 | 12.6 |
| css | 101 | 49.37 | 99.08 | 0.50 | 33.7 | 63.5 |
| fmt | 2 | 0.29 | 0.40 | 0.73 | 0.6 | 0.7 |
| hashmap | 11 | 1.04 | 1.79 | 0.58 | 1.3 | 1.6 |
| nbody | 2 | 0.31 | 0.45 | 0.70 | 0.6 | 0.7 |
| nes | 9 | 1.09 | 2.00 | 0.55 | 1.3 | 2.0 |
| parsing | 5 | 1.30 | 3.01 | 0.43 | 1.4 | 3.0 |
| raytracer | 9 | 0.98 | 1.16 | 0.84 | 3.0 | 3.0 |
| svg | 60 | 24.98 | 56.67 | 0.44 | 10.4 | 17.4 |
| text-search | 13 | 9.08 | 17.27 | 0.53 | 5.6 | 9.4 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.26× | 0 | 16 |
| bufreader | 1.00× | 1 | 0 |
| compression | 0.91× | 2 | 0 |
| css | 1.14× | 0 | 1 |
| fmt | 0.93× | 2 | 0 |
| hashmap | 0.96× | 1 | 4 |
| nbody | 1.00× | 0 | 1 |
| nes | 1.04× | 0 | 1 |
| parsing | 1.14× | 0 | 1 |
| raytracer | 1.01× | 0 | 1 |
| svg | 0.95× | 1 | 1 |
| text-search | 1.02× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 5.01 | 6.11 | 0.82 | unverified |
| arc-rc: arc_alloc_slice | 83.81 | 79.76 | 1.05 | unverified |
| arc-rc: arc_decrement | 1.24 | 1.22 | 1.02 | unverified |
| arc-rc: arc_deref | 0.04 | 0.04 | 1.03 | unverified |
| arc-rc: arc_deref_slice | 0.17 | 0.17 | 1.00 | unverified |
| arc-rc: arc_downgrade_upgrade | 2.57 | 2.63 | 0.98 | unverified |
| arc-rc: arc_drop | 5.59 | 5.61 | 1.00 | unverified |
| arc-rc: arc_increment | 1.34 | 1.23 | 1.08 | unverified |
| arc-rc: rc_alloc | 4.79 | 5.84 | 0.82 | unverified |
| arc-rc: rc_alloc_slice | 71.46 | 79.46 | 0.90 | unverified |
| arc-rc: rc_decrement | 1.22 | 1.22 | 1.00 | unverified |
| arc-rc: rc_deref | 0.02 | 0.08 | 0.26 | unverified |
| arc-rc: rc_deref_slice | 0.02 | 0.17 | 0.12 | unverified |
| arc-rc: rc_downgrade_upgrade | 2.67 | 2.59 | 1.03 | unverified |
| arc-rc: rc_drop | 5.62 | 5.69 | 0.99 | unverified |
| arc-rc: rc_increment | 1.32 | 1.24 | 1.06 | unverified |
| bufreader: bufreader_snappy | 94.06 | 94.14 | 1.00 | verified |
| compression: brotli-compress | 879.10 | 916.98 | 0.96 | verified |
| compression: brotli-decompress | 379.32 | 303.25 | 1.25 | verified |
| css: css-parse-fb | 220.04 | 250.95 | 0.88 | unverified |
| fmt: fmt-debug-derive | 275.50 | 263.87 | 1.04 | verified |
| fmt: fmt-write-str | 512.16 | 459.52 | 1.11 | verified |
| hashmap: hashmap_find_1m | 36.52 | 33.74 | 1.08 | unverified |
| hashmap: hashmap_find_misses_1m | 36.99 | 38.19 | 0.97 | unverified |
| hashmap: hashmap_insert_1m | 15.06 | 15.61 | 0.97 | unverified |
| hashmap: hashmap_iterate_1m | 3.83 | 3.78 | 1.01 | verified |
| hashmap: hashmap_remove_1m | 66.52 | 54.53 | 1.22 | unverified |
| nbody: nbody_5k | 1,340.08 | 1,335.27 | 1.00 | unverified |
| nes: pinky-nes15 | 399.46 | 414.94 | 0.96 | unverified |
| parsing: nom-json | 212.77 | 243.08 | 0.88 | unverified |
| raytracer: raytracer | 921.92 | 932.60 | 0.99 | unverified |
| svg: svg-parse-1 | 781.02 | 793.14 | 0.98 | unverified |
| svg: svg-render-1 | 296.10 | 264.20 | 1.12 | verified |
| text-search: regex-capture-1 | 31.59 | 31.17 | 1.01 | verified |
| text-search: regex-search-1 | 14.26 | 15.12 | 0.94 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53243962393) · [Results](results.json)
