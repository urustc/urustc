# Godot headless benchmarks

Compiler: `eba5024796d0ba2458b90cb8ed653b9713fa8771` · CPU: Intel(R) Xeon(R) 6973P-C

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1013.32 | 260.95 |
| gcc | 4114.54 | 1038.92 |
| clang | 3283.12 | 838.78 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.090× | 1.005× | 1.093× | 1.006× |
| arrays | 0.961× | 0.994× | 0.960× | 0.995× |
| strings | 0.969× | 0.998× | 0.969× | 0.999× |
| geometry | 1.062× | 0.967× | 1.064× | 0.968× |
| scene | 1.034× | 1.046× | 1.035× | 1.049× |

A/A variation above 2%: dispatch clang cpu before: 0.866×; dispatch clang measured_wall before: 0.862×; scene gcc cpu before: 1.023×; scene gcc cpu after: 1.024×; scene gcc measured_wall before: 1.024×; scene gcc measured_wall after: 1.025×; scene clang cpu after: 1.054×; scene clang measured_wall after: 1.055×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 9.27 | 10.08 | 9.32 |
| arrays | 2.82 | 2.71 | 2.81 |
| strings | 44.50 | 43.08 | 44.63 |
| geometry | 6.49 | 6.91 | 6.29 |
| scene | 15.27 | 16.01 | 16.24 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 10.08 | 10.03 | +0.5% | `c3803b826` | steady |
| arrays | GCC | 2.71 | 2.66 | +1.7% | `c3803b826` | steady |
| strings | GCC | 43.08 | 41.76 | +3.1% | `c3803b826` | steady |
| geometry | GCC | 6.91 | 6.19 | +11.8% | `c3803b826` | **reference moved** |
| scene | GCC | 16.01 | 14.59 | +9.7% | `c3803b826` | **reference moved** |
| dispatch | Clang | 9.32 | 9.17 | +1.6% | `c3803b826` | steady |
| arrays | Clang | 2.81 | 2.72 | +3.2% | `c3803b826` | steady |
| strings | Clang | 44.63 | 39.51 | +13.0% | `c3803b826` | **reference moved** |
| geometry | Clang | 6.29 | 5.64 | +11.5% | `c3803b826` | **reference moved** |
| scene | Clang | 16.24 | 13.85 | +17.3% | `c3803b826` | **reference moved** |

## Toolchains

- cppgm: urc 0.16.1 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/51600828495)
