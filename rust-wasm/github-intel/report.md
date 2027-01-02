# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `034885230`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: INTEL(R) XEON(R) PLATINUM 8573C. Jobs: 4.

urustc links modules itself. rustc uses `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.50× |
| Compiling at `-O3` | 1.72× |
| Generated code at `-O3` | 1.04× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `292905280` on INTEL(R) XEON(R) PLATINUM 8573C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.505× | 1.496× | -0.6% |
| Compiling at `-O3` | 1.717× | 1.722× | +0.3% |
| Generated code at `-O3` | 1.028× | 1.036× | +0.8% |
| Standard library, CPU s | 0.0 | 0.0 | -1.8% |
| `-O0` compile arc-rc, CPU s | 0.2 | 0.2 | -10.1% |
| arc-rc arc_deref, CPU ms | 0.0 | 0.0 | -51.2% |
| arc-rc rc_deref, CPU ms | 0.0 | 0.0 | +98.9% |
| compression brotli-decompress, CPU ms | 382.4 | 297.6 | -22.2% |
| hashmap hashmap_remove_1m, CPU ms | 78.8 | 63.7 | -19.2% |

54 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.19 | 0.22 | 0.86 | 0.6 | 0.6 |
| bufreader | 4 | 0.42 | 0.45 | 0.93 | 0.7 | 0.7 |
| compression | 12 | 2.72 | 4.70 | 0.58 | 2.7 | 4.1 |
| css | 101 | 26.51 | 53.26 | 0.50 | 14.8 | 26.2 |
| fmt | 2 | 0.18 | 0.18 | 1.01 | 0.5 | 0.5 |
| hashmap | 11 | 0.86 | 1.31 | 0.65 | 1.1 | 1.2 |
| nbody | 2 | 0.19 | 0.20 | 0.95 | 0.5 | 0.5 |
| nes | 9 | 0.62 | 1.11 | 0.56 | 1.0 | 1.3 |
| parsing | 5 | 0.71 | 1.62 | 0.44 | 0.9 | 1.7 |
| raytracer | 9 | 0.86 | 0.86 | 0.99 | 2.9 | 2.8 |
| svg | 60 | 9.58 | 21.91 | 0.44 | 5.8 | 7.6 |
| text-search | 13 | 3.18 | 6.18 | 0.51 | 2.6 | 3.9 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.37 | 0.60 | 0.61 | 0.7 | 1.0 |
| bufreader | 4 | 0.63 | 0.87 | 0.73 | 0.9 | 1.1 |
| compression | 12 | 7.47 | 16.03 | 0.47 | 6.2 | 12.5 |
| css | 101 | 49.29 | 99.08 | 0.50 | 33.8 | 63.9 |
| fmt | 2 | 0.30 | 0.39 | 0.76 | 0.6 | 0.7 |
| hashmap | 11 | 1.07 | 1.82 | 0.59 | 1.2 | 1.6 |
| nbody | 2 | 0.31 | 0.45 | 0.69 | 0.6 | 0.7 |
| nes | 9 | 1.09 | 2.02 | 0.54 | 1.3 | 2.0 |
| parsing | 5 | 1.31 | 3.03 | 0.43 | 1.5 | 3.0 |
| raytracer | 9 | 0.99 | 1.19 | 0.84 | 3.1 | 3.1 |
| svg | 60 | 24.92 | 55.78 | 0.45 | 10.4 | 17.7 |
| text-search | 13 | 9.02 | 17.21 | 0.52 | 5.4 | 9.2 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.25× | 0 | 16 |
| bufreader | 1.00× | 1 | 0 |
| compression | 1.02× | 2 | 0 |
| css | 1.13× | 0 | 1 |
| fmt | 0.92× | 2 | 0 |
| hashmap | 0.96× | 1 | 4 |
| nbody | 1.00× | 0 | 1 |
| nes | 1.04× | 0 | 1 |
| parsing | 1.17× | 0 | 1 |
| raytracer | 1.01× | 0 | 1 |
| svg | 0.95× | 1 | 1 |
| text-search | 1.03× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 5.54 | 5.98 | 0.93 | unverified |
| arc-rc: arc_alloc_slice | 86.29 | 80.93 | 1.07 | unverified |
| arc-rc: arc_decrement | 1.21 | 1.23 | 0.99 | unverified |
| arc-rc: arc_deref | 0.02 | 0.04 | 0.50 | unverified |
| arc-rc: arc_deref_slice | 0.16 | 0.16 | 1.00 | unverified |
| arc-rc: arc_downgrade_upgrade | 2.55 | 2.61 | 0.98 | unverified |
| arc-rc: arc_drop | 5.48 | 5.50 | 1.00 | unverified |
| arc-rc: arc_increment | 1.31 | 1.24 | 1.06 | unverified |
| arc-rc: rc_alloc | 5.11 | 5.92 | 0.86 | unverified |
| arc-rc: rc_alloc_slice | 72.94 | 80.85 | 0.90 | unverified |
| arc-rc: rc_decrement | 1.22 | 1.22 | 1.00 | unverified |
| arc-rc: rc_deref | 0.04 | 0.08 | 0.50 | unverified |
| arc-rc: rc_deref_slice | 0.02 | 0.16 | 0.13 | unverified |
| arc-rc: rc_downgrade_upgrade | 2.54 | 2.49 | 1.02 | unverified |
| arc-rc: rc_drop | 5.55 | 5.57 | 1.00 | unverified |
| arc-rc: rc_increment | 1.32 | 1.23 | 1.07 | unverified |
| bufreader: bufreader_snappy | 93.54 | 93.94 | 1.00 | verified |
| compression: brotli-compress | 877.78 | 904.00 | 0.97 | verified |
| compression: brotli-decompress | 297.64 | 299.41 | 0.99 | verified |
| css: css-parse-fb | 220.89 | 249.53 | 0.89 | unverified |
| fmt: fmt-debug-derive | 272.91 | 261.54 | 1.04 | verified |
| fmt: fmt-write-str | 518.50 | 458.31 | 1.13 | verified |
| hashmap: hashmap_find_1m | 43.23 | 38.56 | 1.12 | unverified |
| hashmap: hashmap_find_misses_1m | 38.63 | 38.96 | 0.99 | unverified |
| hashmap: hashmap_insert_1m | 15.38 | 15.78 | 0.97 | unverified |
| hashmap: hashmap_iterate_1m | 3.54 | 3.63 | 0.98 | verified |
| hashmap: hashmap_remove_1m | 63.67 | 55.40 | 1.15 | unverified |
| nbody: nbody_5k | 1,326.40 | 1,328.17 | 1.00 | unverified |
| nes: pinky-nes15 | 397.81 | 411.89 | 0.97 | unverified |
| parsing: nom-json | 205.60 | 239.99 | 0.86 | unverified |
| raytracer: raytracer | 913.03 | 921.08 | 0.99 | unverified |
| svg: svg-parse-1 | 783.55 | 786.06 | 1.00 | unverified |
| svg: svg-render-1 | 293.19 | 261.84 | 1.12 | verified |
| text-search: regex-capture-1 | 31.12 | 30.76 | 1.01 | verified |
| text-search: regex-search-1 | 13.79 | 14.85 | 0.93 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53267618561) · [Results](results.json)
