# Godot headless benchmarks

Compiler: `f66f2a25a0f239d3be4e85bf7c66a3b4530133f1` · CPU: INTEL(R) XEON(R) PLATINUM 8573C

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1195.22 | 307.28 |
| gcc | 4924.71 | 1242.65 |
| clang | 3949.57 | 1006.49 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.111× | 1.028× | 1.115× | 1.031× |
| arrays | 1.004× | 1.028× | 1.004× | 1.030× |
| strings | 1.011× | 1.017× | 1.012× | 1.018× |
| geometry | 1.132× | 0.994× | 1.138× | 0.995× |
| scene | 1.065× | 1.033× | 1.068× | 1.035× |

A/A variation above 2%: dispatch clang cpu before: 1.055×; dispatch clang measured_wall before: 1.056×; geometry clang cpu before: 0.965×; geometry clang measured_wall before: 0.964×; scene gcc cpu after: 1.039×; scene gcc measured_wall after: 1.040×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 10.82 | 12.09 | 11.11 |
| arrays | 3.17 | 3.18 | 3.26 |
| strings | 51.80 | 52.28 | 52.45 |
| geometry | 7.58 | 8.64 | 7.54 |
| scene | 18.43 | 19.49 | 18.97 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 12.09 | - | - | - | no earlier run |
| arrays | GCC | 3.18 | - | - | - | no earlier run |
| strings | GCC | 52.28 | - | - | - | no earlier run |
| geometry | GCC | 8.64 | - | - | - | no earlier run |
| scene | GCC | 19.49 | - | - | - | no earlier run |
| dispatch | Clang | 11.11 | - | - | - | no earlier run |
| arrays | Clang | 3.26 | - | - | - | no earlier run |
| strings | Clang | 52.45 | - | - | - | no earlier run |
| geometry | Clang | 7.54 | - | - | - | no earlier run |
| scene | Clang | 18.97 | - | - | - | no earlier run |

## Toolchains

- cppgm: urc 0.14.6 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/50464197108)
