# Godot headless benchmarks

Compiler: `3b71d8107985c128f1ca293f179417a0be0dde18` · CPU: AMD EPYC 7763 64-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1441.86 | 370.93 |
| gcc | 5605.43 | 1418.48 |
| clang | 5580.30 | 1420.19 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.182× | 1.031× | 1.192× | 1.036× |
| arrays | 0.787× | 0.929× | 0.782× | 0.929× |
| strings | 0.992× | 1.017× | 0.992× | 1.020× |
| geometry | 1.133× | 0.915× | 1.139× | 0.914× |
| scene | 1.026× | 0.945× | 1.027× | 0.945× |

A/A variation above 2%: dispatch gcc cpu before: 0.955×; dispatch gcc measured_wall before: 0.960×; dispatch clang cpu before: 1.116×; dispatch clang cpu after: 1.077×; dispatch clang measured_wall before: 1.125×; dispatch clang measured_wall after: 1.080×; strings clang cpu before: 0.978×; strings clang measured_wall before: 0.977×; geometry clang cpu before: 0.929×; geometry clang measured_wall before: 0.926×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 14.41 | 17.55 | 14.82 |
| arrays | 5.27 | 4.14 | 4.83 |
| strings | 54.04 | 53.27 | 54.62 |
| geometry | 12.29 | 14.07 | 11.18 |
| scene | 25.54 | 26.27 | 24.47 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 17.55 | - | - | - | no earlier run |
| arrays | GCC | 4.14 | - | - | - | no earlier run |
| strings | GCC | 53.27 | - | - | - | no earlier run |
| geometry | GCC | 14.07 | - | - | - | no earlier run |
| scene | GCC | 26.27 | - | - | - | no earlier run |
| dispatch | Clang | 14.82 | - | - | - | no earlier run |
| arrays | Clang | 4.83 | - | - | - | no earlier run |
| strings | Clang | 54.62 | - | - | - | no earlier run |
| geometry | Clang | 11.18 | - | - | - | no earlier run |
| scene | Clang | 24.47 | - | - | - | no earlier run |

## Toolchains

- cppgm: urc 0.14.1 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/49231396938)
