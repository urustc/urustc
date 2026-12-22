# Godot headless benchmarks

Compiler: `789542cbbe959ac1a83c9a3ae189fbc13360f4cd` · CPU: AMD EPYC 9V45 96-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 818.21 | 211.39 |
| gcc | 3424.68 | 866.82 |
| clang | 2621.57 | 677.33 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.132× | 0.974× | 1.138× | 0.975× |
| arrays | 1.001× | 0.967× | 1.002× | 0.968× |
| strings | 0.972× | 0.966× | 0.970× | 0.966× |
| geometry | 1.005× | 0.993× | 1.006× | 0.995× |
| scene | 1.011× | 0.985× | 1.006× | 0.987× |

A/A variation above 2%: dispatch gcc cpu before: 0.899×; dispatch gcc measured_wall before: 0.897×; dispatch clang cpu before: 1.064×; dispatch clang measured_wall before: 1.065×; arrays clang cpu before: 0.961×; arrays clang measured_wall before: 0.960×; strings gcc cpu after: 0.969×; strings gcc measured_wall after: 0.969×; scene gcc cpu before: 1.039×; scene gcc cpu after: 0.971×; scene gcc measured_wall before: 1.040×; scene gcc measured_wall after: 0.970×; scene clang cpu before: 1.021×; scene clang measured_wall before: 1.021×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 7.29 | 8.31 | 7.14 |
| arrays | 2.15 | 2.18 | 2.07 |
| strings | 33.62 | 32.52 | 32.18 |
| geometry | 5.19 | 5.24 | 5.24 |
| scene | 12.64 | 13.33 | 12.45 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 8.31 | - | - | - | no earlier run |
| arrays | GCC | 2.18 | - | - | - | no earlier run |
| strings | GCC | 32.52 | - | - | - | no earlier run |
| geometry | GCC | 5.24 | - | - | - | no earlier run |
| scene | GCC | 13.33 | - | - | - | no earlier run |
| dispatch | Clang | 7.14 | - | - | - | no earlier run |
| arrays | Clang | 2.07 | - | - | - | no earlier run |
| strings | Clang | 32.18 | - | - | - | no earlier run |
| geometry | Clang | 5.24 | - | - | - | no earlier run |
| scene | Clang | 12.45 | - | - | - | no earlier run |

## Toolchains

- cppgm: urc 0.15.6 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/50959888631)
