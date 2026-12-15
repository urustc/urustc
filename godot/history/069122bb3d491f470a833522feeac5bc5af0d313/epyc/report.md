# Godot headless benchmarks

Compiler: `069122bb3d491f470a833522feeac5bc5af0d313` · CPU: AMD EPYC 9V74 80-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1072.90 | 277.80 |
| gcc | 4274.68 | 1082.42 |
| clang | 3735.17 | 954.52 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.089× | 0.992× | 1.094× | 0.994× |
| arrays | 0.905× | 0.997× | 0.903× | 0.999× |
| strings | 0.979× | 0.963× | 0.979× | 0.964× |
| geometry | 1.040× | 1.016× | 1.042× | 1.019× |
| scene | 0.950× | 1.007× | 0.949× | 1.007× |

A/A variation above 2%: dispatch clang cpu before: 0.879×; dispatch clang measured_wall before: 0.876×; arrays gcc cpu before: 0.979×; arrays gcc cpu after: 0.977×; arrays gcc measured_wall before: 0.978×; arrays gcc measured_wall after: 0.977×; strings gcc measured_wall after: 1.021×; strings clang cpu after: 1.024×; strings clang measured_wall after: 1.026×; scene clang cpu before: 0.906×; scene clang measured_wall before: 0.903×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 11.21 | 12.23 | 11.27 |
| arrays | 4.14 | 3.69 | 4.12 |
| strings | 39.19 | 38.66 | 37.57 |
| geometry | 8.34 | 8.68 | 8.51 |
| scene | 18.50 | 18.85 | 18.06 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 12.23 | - | - | - | no earlier run |
| arrays | GCC | 3.69 | - | - | - | no earlier run |
| strings | GCC | 38.66 | - | - | - | no earlier run |
| geometry | GCC | 8.68 | - | - | - | no earlier run |
| scene | GCC | 18.85 | - | - | - | no earlier run |
| dispatch | Clang | 11.27 | - | - | - | no earlier run |
| arrays | Clang | 4.12 | - | - | - | no earlier run |
| strings | Clang | 37.57 | - | - | - | no earlier run |
| geometry | Clang | 8.51 | - | - | - | no earlier run |
| scene | Clang | 18.06 | - | - | - | no earlier run |

## Toolchains

- cppgm: urc 0.14.4 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/49475905390)
