# Godot headless benchmarks

Compiler: `5ce4131479d1740964e6999beb97132704a54445` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 886.16 | 227.57 |
| gcc | 3693.74 | 931.44 |
| clang | 2998.25 | 767.94 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.111× | 1.026× | 1.115× | 1.029× |
| arrays | 0.994× | 1.029× | 0.994× | 1.031× |
| strings | 0.980× | 1.001× | 0.980× | 1.001× |
| geometry | 1.078× | 0.982× | 1.081× | 0.982× |
| scene | 1.055× | 1.029× | 1.057× | 1.031× |

A/A variation above 2%: dispatch gcc cpu before: 1.108×; dispatch gcc measured_wall before: 1.111×; scene gcc cpu after: 1.023×; scene gcc measured_wall after: 1.024×; scene clang cpu before: 1.023×; scene clang cpu after: 1.035×; scene clang measured_wall before: 1.024×; scene clang measured_wall after: 1.036×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 8.38 | 9.26 | 8.56 |
| arrays | 2.51 | 2.49 | 2.57 |
| strings | 40.86 | 39.88 | 40.84 |
| geometry | 5.89 | 6.34 | 5.78 |
| scene | 14.23 | 14.77 | 14.57 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 9.26 | - | - | - | no earlier run |
| arrays | GCC | 2.49 | - | - | - | no earlier run |
| strings | GCC | 39.88 | - | - | - | no earlier run |
| geometry | GCC | 6.34 | - | - | - | no earlier run |
| scene | GCC | 14.77 | - | - | - | no earlier run |
| dispatch | Clang | 8.56 | - | - | - | no earlier run |
| arrays | Clang | 2.57 | - | - | - | no earlier run |
| strings | Clang | 40.84 | - | - | - | no earlier run |
| geometry | Clang | 5.78 | - | - | - | no earlier run |
| scene | Clang | 14.57 | - | - | - | no earlier run |

## Toolchains

- cppgm: urc 0.14.2 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/49243284047)
