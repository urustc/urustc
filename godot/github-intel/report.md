# Godot headless benchmarks

Compiler: `c3803b826e8be30ec5ad3727dcca95cb74699e07` · CPU: Intel(R) Xeon(R) 6973P-C

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 982.08 | 252.68 |
| gcc | 3832.52 | 968.49 |
| clang | 3031.19 | 776.95 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.070× | 0.998× | 1.072× | 0.999× |
| arrays | 0.966× | 0.994× | 0.966× | 0.994× |
| strings | 0.958× | 1.004× | 0.957× | 1.005× |
| geometry | 1.081× | 0.963× | 1.084× | 0.963× |
| scene | 1.029× | 0.981× | 1.033× | 0.981× |

A/A variation above 2%: dispatch clang cpu after: 0.972×; dispatch clang measured_wall after: 0.971×; geometry gcc cpu after: 1.038×; geometry gcc measured_wall after: 1.037×; geometry clang cpu before: 0.976×; geometry clang cpu after: 1.031×; geometry clang measured_wall before: 0.976×; geometry clang measured_wall after: 1.032×; scene gcc cpu after: 0.971×; scene gcc measured_wall after: 0.970×; scene clang cpu after: 0.953×; scene clang measured_wall after: 0.952×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 9.24 | 10.03 | 9.17 |
| arrays | 2.74 | 2.66 | 2.72 |
| strings | 42.75 | 41.76 | 39.51 |
| geometry | 5.79 | 6.19 | 5.64 |
| scene | 14.19 | 14.59 | 13.85 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 10.03 | - | - | - | no earlier run |
| arrays | GCC | 2.66 | - | - | - | no earlier run |
| strings | GCC | 41.76 | - | - | - | no earlier run |
| geometry | GCC | 6.19 | - | - | - | no earlier run |
| scene | GCC | 14.59 | - | - | - | no earlier run |
| dispatch | Clang | 9.17 | - | - | - | no earlier run |
| arrays | Clang | 2.72 | - | - | - | no earlier run |
| strings | Clang | 39.51 | - | - | - | no earlier run |
| geometry | Clang | 5.64 | - | - | - | no earlier run |
| scene | Clang | 13.85 | - | - | - | no earlier run |

## Toolchains

- cppgm: urc 0.15.6 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/50957530582)
