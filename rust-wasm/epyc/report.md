# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `e37f23a84`. Reference: rustc 1.98.0 (88d9e12ae 2026-08-18). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 4.

urustc links modules itself. rustc uses `LLD 22.1.8 (/checkout/src/llvm-project/llvm 52ed14fcd56afc30f9cccd8ca8ce237c2eef7e04) (compatible with GNU linkers)` (rust-lld SHA-256 `9d8fba0d687fec562dc316ce65cbf580c184c9586fcab03a2f722bb1748c4fca`).

| Speed against rustc ↑ | CPU time |
| --- | ---: |
| Compiling at `-O0` | 1.50× |
| Compiling at `-O3` | 1.59× |
| Generated code at `-O3` | 0.79× |

Speed is rustc’s CPU time divided by urustc’s; higher is better.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.20 | 0.20 | 0.97 | 0.5 | 0.5 |
| bufreader | 4 | 0.39 | 0.39 | 0.98 | 0.6 | 0.6 |
| compression | 12 | 2.36 | 4.38 | 0.54 | 2.3 | 3.7 |
| css | 101 | 23.02 | 48.82 | 0.47 | 12.5 | 23.8 |
| fmt | 2 | 0.18 | 0.16 | 1.12 | 0.4 | 0.4 |
| hashmap | 11 | 0.73 | 1.20 | 0.61 | 0.9 | 1.1 |
| nbody | 2 | 0.19 | 0.18 | 1.08 | 0.4 | 0.4 |
| nes | 9 | 0.55 | 1.03 | 0.53 | 0.9 | 1.2 |
| parsing | 5 | 0.63 | 1.45 | 0.44 | 0.8 | 1.5 |
| raytracer | 9 | 0.78 | 0.83 | 0.95 | 2.5 | 2.4 |
| svg | 60 | 8.09 | 20.08 | 0.40 | 5.1 | 6.9 |
| text-search | 13 | 2.84 | 5.63 | 0.50 | 2.3 | 3.4 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.39 | 0.50 | 0.77 | 0.7 | 0.8 |
| bufreader | 4 | 0.61 | 0.73 | 0.83 | 0.9 | 1.0 |
| compression | 12 | 6.17 | 13.77 | 0.45 | 5.1 | 10.6 |
| css | 101 | 47.33 | 86.43 | 0.55 | 34.1 | 55.2 |
| fmt | 2 | 0.31 | 0.34 | 0.93 | 0.6 | 0.6 |
| hashmap | 11 | 0.96 | 1.57 | 0.61 | 1.1 | 1.4 |
| nbody | 2 | 0.35 | 0.38 | 0.91 | 0.6 | 0.6 |
| nes | 9 | 0.92 | 1.71 | 0.54 | 1.1 | 1.7 |
| parsing | 5 | 1.06 | 2.53 | 0.42 | 1.2 | 2.5 |
| raytracer | 9 | 0.94 | 1.05 | 0.90 | 2.6 | 2.6 |
| svg | 60 | 19.17 | 45.36 | 0.42 | 8.1 | 14.0 |
| text-search | 13 | 7.75 | 14.44 | 0.54 | 4.6 | 7.8 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 0.51× | 0 | 16 |
| bufreader | 0.84× | 1 | 0 |
| compression | 0.85× | 2 | 0 |
| css | 0.94× | 0 | 1 |
| fmt | 0.97× | 2 | 0 |
| hashmap | 0.56× | 1 | 4 |
| nbody | 1.00× | 0 | 1 |
| nes | 0.76× | 0 | 1 |
| parsing | 0.76× | 0 | 1 |
| raytracer | 0.90× | 0 | 1 |
| svg | 0.74× | 1 | 1 |
| text-search | 0.86× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 5.07 | 5.24 | 0.97 | unverified |
| arc-rc: arc_alloc_slice | 31.64 | 34.29 | 0.92 | unverified |
| arc-rc: arc_decrement | 0.41 | 0.41 | 1.00 | unverified |
| arc-rc: arc_deref | 0.95 | 0.07 | 14.07 | unverified |
| arc-rc: arc_deref_slice | 0.82 | 0.14 | 6.06 | unverified |
| arc-rc: arc_downgrade_upgrade | 2.21 | 1.70 | 1.30 | unverified |
| arc-rc: arc_drop | 6.12 | 6.13 | 1.00 | unverified |
| arc-rc: arc_increment | 1.52 | 0.99 | 1.54 | unverified |
| arc-rc: rc_alloc | 5.04 | 5.20 | 0.97 | unverified |
| arc-rc: rc_alloc_slice | 32.43 | 36.64 | 0.89 | unverified |
| arc-rc: rc_decrement | 0.34 | 0.41 | 0.83 | unverified |
| arc-rc: rc_deref | 0.96 | 0.03 | 28.11 | unverified |
| arc-rc: rc_deref_slice | 0.96 | 0.14 | 7.05 | unverified |
| arc-rc: rc_downgrade_upgrade | 2.24 | 1.49 | 1.51 | unverified |
| arc-rc: rc_drop | 6.18 | 6.12 | 1.01 | unverified |
| arc-rc: rc_increment | 1.51 | 0.99 | 1.52 | unverified |
| bufreader: bufreader_snappy | 96.21 | 80.71 | 1.19 | verified |
| compression: brotli-compress | 738.19 | 743.39 | 0.99 | verified |
| compression: brotli-decompress | 300.37 | 217.41 | 1.38 | verified |
| css: css-parse-fb | 242.11 | 227.96 | 1.06 | unverified |
| fmt: fmt-debug-derive | 226.11 | 212.48 | 1.06 | verified |
| fmt: fmt-write-str | 484.70 | 483.56 | 1.00 | verified |
| hashmap: hashmap_find_1m | 106.72 | 39.23 | 2.72 | unverified |
| hashmap: hashmap_find_misses_1m | 65.53 | 32.20 | 2.04 | unverified |
| hashmap: hashmap_insert_1m | 45.46 | 21.68 | 2.10 | unverified |
| hashmap: hashmap_iterate_1m | 1.99 | 2.34 | 0.85 | verified |
| hashmap: hashmap_remove_1m | 98.68 | 52.18 | 1.89 | unverified |
| nbody: nbody_5k | 1,342.51 | 1,344.52 | 1.00 | unverified |
| nes: pinky-nes15 | 517.05 | 392.24 | 1.32 | unverified |
| parsing: nom-json | 300.92 | 230.10 | 1.31 | unverified |
| raytracer: raytracer | 1,109.19 | 996.28 | 1.11 | unverified |
| svg: svg-parse-1 | 734.31 | 695.77 | 1.06 | unverified |
| svg: svg-render-1 | 423.28 | 241.36 | 1.75 | verified |
| text-search: regex-capture-1 | 25.18 | 20.80 | 1.21 | verified |
| text-search: regex-search-1 | 13.30 | 12.01 | 1.11 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51965126388) · [Results](results.json)
