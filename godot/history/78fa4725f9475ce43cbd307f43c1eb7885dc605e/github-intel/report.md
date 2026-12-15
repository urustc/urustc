# Godot headless benchmarks

Compiler: `78fa4725f9475ce43cbd307f43c1eb7885dc605e` · CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1322.12 | 338.78 |
| gcc | 5470.95 | 1380.56 |
| clang | 4530.59 | 1156.12 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.166× | 1.104× | 1.172× | 1.110× |
| arrays | 1.075× | 1.137× | 1.078× | 1.144× |
| strings | 0.972× | 0.978× | 0.971× | 0.979× |
| geometry | 0.972× | 0.897× | 0.971× | 0.895× |
| scene | 0.857× | 0.887× | 0.853× | 0.884× |

A/A variation above 2%: dispatch gcc cpu before: 0.800×; dispatch gcc measured_wall before: 0.794×; arrays gcc cpu before: 0.966×; arrays gcc measured_wall before: 0.964×; geometry gcc cpu after: 0.916×; geometry gcc measured_wall after: 0.913×; scene gcc cpu after: 0.966×; scene gcc measured_wall after: 0.965×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 11.23 | 13.12 | 11.77 |
| arrays | 3.39 | 3.66 | 3.87 |
| strings | 56.75 | 55.35 | 55.53 |
| geometry | 9.41 | 8.71 | 8.39 |
| scene | 25.44 | 22.73 | 22.16 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 13.12 | - | - | - | no earlier run |
| arrays | GCC | 3.66 | - | - | - | no earlier run |
| strings | GCC | 55.35 | - | - | - | no earlier run |
| geometry | GCC | 8.71 | - | - | - | no earlier run |
| scene | GCC | 22.73 | - | - | - | no earlier run |
| dispatch | Clang | 11.77 | - | - | - | no earlier run |
| arrays | Clang | 3.87 | - | - | - | no earlier run |
| strings | Clang | 55.53 | - | - | - | no earlier run |
| geometry | Clang | 8.39 | - | - | - | no earlier run |
| scene | Clang | 22.16 | - | - | - | no earlier run |

## Toolchains

- cppgm: urc 0.14.5 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/49605817601)
