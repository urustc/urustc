# Godot headless benchmarks

Compiler: `0afb8a87699a9d1057489fc9a41bb4eb6d9b83c4` · CPU: AMD EPYC 7763 64-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1439.94 | 370.11 |
| gcc | 5583.22 | 1412.72 |
| clang | 5562.49 | 1413.69 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.129× | 0.992× | 1.135× | 0.994× |
| arrays | 0.810× | 0.923× | 0.805× | 0.923× |
| strings | 0.961× | 0.951× | 0.960× | 0.951× |
| geometry | 1.255× | 1.472× | 1.268× | 1.496× |
| scene | 1.180× | 1.111× | 1.189× | 1.117× |

A/A variation above 2%: dispatch gcc cpu before: 0.917×; dispatch gcc measured_wall before: 0.914×; arrays clang cpu after: 0.973×; arrays clang measured_wall after: 0.973×; scene gcc cpu after: 0.971×; scene gcc measured_wall after: 0.970×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 14.61 | 17.41 | 14.44 |
| arrays | 5.23 | 4.14 | 4.83 |
| strings | 56.87 | 54.34 | 53.94 |
| geometry | 11.16 | 13.86 | 16.99 |
| scene | 23.24 | 27.74 | 25.86 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 17.41 | - | - | - | no earlier run |
| arrays | GCC | 4.14 | - | - | - | no earlier run |
| strings | GCC | 54.34 | - | - | - | no earlier run |
| geometry | GCC | 13.86 | - | - | - | no earlier run |
| scene | GCC | 27.74 | - | - | - | no earlier run |
| dispatch | Clang | 14.44 | - | - | - | no earlier run |
| arrays | Clang | 4.83 | - | - | - | no earlier run |
| strings | Clang | 53.94 | - | - | - | no earlier run |
| geometry | Clang | 16.99 | - | - | - | no earlier run |
| scene | Clang | 25.86 | - | - | - | no earlier run |

## Toolchains

- cppgm: urc 0.16.3 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/51878710923)
