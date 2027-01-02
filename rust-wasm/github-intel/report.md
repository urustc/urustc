# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `292905280`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: INTEL(R) XEON(R) PLATINUM 8573C. Jobs: 4.

urustc links modules itself. rustc uses `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.50× |
| Compiling at `-O3` | 1.72× |
| Generated code at `-O3` | 1.03× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `8b8e6589a` on INTEL(R) XEON(R) PLATINUM 8573C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.485× | 1.505× | +1.3% |
| Compiling at `-O3` | 1.725× | 1.717× | -0.5% |
| Generated code at `-O3` | 1.026× | 1.028× | +0.2% |
| Standard library, CPU s | 0.0 | 0.0 | -0.7% |
| hashmap hashmap_find_1m, CPU ms | 36.5 | 45.2 | +23.8% |
| hashmap hashmap_remove_1m, CPU ms | 66.5 | 78.8 | +18.5% |

57 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.21 | 0.23 | 0.93 | 0.6 | 0.6 |
| bufreader | 4 | 0.42 | 0.46 | 0.91 | 0.7 | 0.8 |
| compression | 12 | 2.93 | 4.99 | 0.59 | 2.8 | 4.3 |
| css | 101 | 27.62 | 55.93 | 0.49 | 15.1 | 27.2 |
| fmt | 2 | 0.18 | 0.18 | 0.99 | 0.5 | 0.5 |
| hashmap | 11 | 0.87 | 1.41 | 0.62 | 1.1 | 1.3 |
| nbody | 2 | 0.19 | 0.21 | 0.93 | 0.5 | 0.5 |
| nes | 9 | 0.62 | 1.14 | 0.55 | 1.0 | 1.3 |
| parsing | 5 | 0.75 | 1.65 | 0.46 | 1.0 | 1.8 |
| raytracer | 9 | 0.86 | 0.91 | 0.95 | 2.9 | 2.9 |
| svg | 60 | 9.55 | 22.36 | 0.43 | 5.9 | 7.8 |
| text-search | 13 | 3.23 | 6.20 | 0.52 | 2.6 | 3.9 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.38 | 0.61 | 0.62 | 0.8 | 1.0 |
| bufreader | 4 | 0.65 | 0.87 | 0.74 | 0.9 | 1.1 |
| compression | 12 | 7.81 | 16.53 | 0.47 | 6.4 | 12.7 |
| css | 101 | 50.13 | 100.95 | 0.50 | 34.2 | 64.6 |
| fmt | 2 | 0.30 | 0.41 | 0.74 | 0.6 | 0.7 |
| hashmap | 11 | 1.07 | 1.82 | 0.59 | 1.2 | 1.6 |
| nbody | 2 | 0.31 | 0.45 | 0.68 | 0.6 | 0.8 |
| nes | 9 | 1.11 | 2.03 | 0.55 | 1.3 | 2.0 |
| parsing | 5 | 1.31 | 3.03 | 0.43 | 1.5 | 3.0 |
| raytracer | 9 | 0.99 | 1.18 | 0.84 | 3.0 | 3.1 |
| svg | 60 | 25.16 | 56.22 | 0.45 | 10.5 | 17.7 |
| text-search | 13 | 9.39 | 17.48 | 0.54 | 5.6 | 8.9 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.26× | 0 | 16 |
| bufreader | 1.01× | 1 | 0 |
| compression | 0.91× | 2 | 0 |
| css | 1.14× | 0 | 1 |
| fmt | 0.94× | 2 | 0 |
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
| arc-rc: arc_alloc | 5.34 | 6.15 | 0.87 | unverified |
| arc-rc: arc_alloc_slice | 84.45 | 79.50 | 1.06 | unverified |
| arc-rc: arc_decrement | 1.24 | 1.24 | 1.00 | unverified |
| arc-rc: arc_deref | 0.04 | 0.04 | 1.00 | unverified |
| arc-rc: arc_deref_slice | 0.17 | 0.17 | 1.00 | unverified |
| arc-rc: arc_downgrade_upgrade | 2.60 | 2.65 | 0.98 | unverified |
| arc-rc: arc_drop | 5.65 | 5.69 | 0.99 | unverified |
| arc-rc: arc_increment | 1.34 | 1.26 | 1.06 | unverified |
| arc-rc: rc_alloc | 4.88 | 5.99 | 0.81 | unverified |
| arc-rc: rc_alloc_slice | 73.01 | 79.12 | 0.92 | unverified |
| arc-rc: rc_decrement | 1.24 | 1.24 | 1.00 | unverified |
| arc-rc: rc_deref | 0.02 | 0.08 | 0.25 | unverified |
| arc-rc: rc_deref_slice | 0.02 | 0.17 | 0.13 | unverified |
| arc-rc: rc_downgrade_upgrade | 2.73 | 2.63 | 1.04 | unverified |
| arc-rc: rc_drop | 5.72 | 5.66 | 1.01 | unverified |
| arc-rc: rc_increment | 1.33 | 1.26 | 1.06 | unverified |
| bufreader: bufreader_snappy | 95.37 | 96.44 | 0.99 | verified |
| compression: brotli-compress | 919.51 | 944.10 | 0.97 | verified |
| compression: brotli-decompress | 382.38 | 308.68 | 1.24 | verified |
| css: css-parse-fb | 223.37 | 254.16 | 0.88 | unverified |
| fmt: fmt-debug-derive | 283.73 | 273.93 | 1.04 | verified |
| fmt: fmt-write-str | 527.16 | 478.18 | 1.10 | verified |
| hashmap: hashmap_find_1m | 45.22 | 40.82 | 1.11 | unverified |
| hashmap: hashmap_find_misses_1m | 39.02 | 39.68 | 0.98 | unverified |
| hashmap: hashmap_insert_1m | 15.26 | 16.40 | 0.93 | unverified |
| hashmap: hashmap_iterate_1m | 3.63 | 3.93 | 0.92 | verified |
| hashmap: hashmap_remove_1m | 78.84 | 61.50 | 1.28 | unverified |
| nbody: nbody_5k | 1,345.76 | 1,348.93 | 1.00 | unverified |
| nes: pinky-nes15 | 399.25 | 416.31 | 0.96 | unverified |
| parsing: nom-json | 212.87 | 243.53 | 0.87 | unverified |
| raytracer: raytracer | 923.91 | 932.69 | 0.99 | unverified |
| svg: svg-parse-1 | 793.66 | 801.62 | 0.99 | unverified |
| svg: svg-render-1 | 298.80 | 265.97 | 1.12 | verified |
| text-search: regex-capture-1 | 31.62 | 31.13 | 1.02 | verified |
| text-search: regex-search-1 | 14.22 | 15.10 | 0.94 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53255742887) · [Results](results.json)
