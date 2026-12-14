# Godot headless benchmarks

Compiler: `8d12bb4bffa0ecdd3acc0da5530e137e13074587` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 889.62 | 228.26 |
| gcc | 3632.40 | 915.62 |
| clang | 2968.44 | 759.02 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.108× | 1.018× | 1.111× | 1.020× |
| arrays | 0.990× | 1.024× | 0.990× | 1.026× |
| strings | 0.975× | 1.001× | 0.974× | 1.002× |
| geometry | 1.075× | 0.981× | 1.078× | 0.982× |
| scene | 1.020× | 1.040× | 1.020× | 1.042× |

A/A variation above 2%: dispatch gcc cpu before: 1.098×; dispatch gcc measured_wall before: 1.101×; scene gcc cpu before: 0.971×; scene gcc measured_wall before: 0.970×; scene clang cpu before: 0.970×; scene clang measured_wall before: 0.970×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 8.34 | 9.21 | 8.52 |
| arrays | 2.49 | 2.47 | 2.56 |
| strings | 40.82 | 39.97 | 40.99 |
| geometry | 5.88 | 6.36 | 5.78 |
| scene | 14.18 | 14.79 | 14.84 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 9.21 | 9.26 | -0.6% | `5ce413147` | steady |
| arrays | GCC | 2.47 | 2.49 | -0.6% | `5ce413147` | steady |
| strings | GCC | 39.97 | 39.88 | +0.2% | `5ce413147` | steady |
| geometry | GCC | 6.36 | 6.34 | +0.3% | `5ce413147` | steady |
| scene | GCC | 14.79 | 14.77 | +0.1% | `5ce413147` | steady |
| dispatch | Clang | 8.52 | 8.56 | -0.5% | `5ce413147` | steady |
| arrays | Clang | 2.56 | 2.57 | -0.5% | `5ce413147` | steady |
| strings | Clang | 40.99 | 40.84 | +0.4% | `5ce413147` | steady |
| geometry | Clang | 5.78 | 5.78 | -0.1% | `5ce413147` | steady |
| scene | Clang | 14.84 | 14.57 | +1.9% | `5ce413147` | steady |

## Toolchains

- cppgm: urc 0.14.2 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/49327233373)
