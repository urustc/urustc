# Godot headless benchmarks

Compiler: `f854074f08eac9fdf9ad7473b6989694245accc1` · CPU: AMD EPYC 9V74 80-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1067.72 | 275.68 |
| gcc | 4156.71 | 1052.28 |
| clang | 3745.76 | 959.29 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.055× | 0.991× | 1.057× | 0.992× |
| arrays | 0.899× | 0.980× | 0.897× | 0.980× |
| strings | 0.991× | 0.960× | 0.991× | 0.960× |
| geometry | 0.986× | 0.975× | 0.985× | 0.976× |
| scene | 1.080× | 0.991× | 1.083× | 0.992× |

A/A variation above 2%: dispatch gcc cpu before: 0.925×; dispatch gcc measured_wall before: 0.923×; dispatch clang cpu before: 1.077×; dispatch clang measured_wall before: 1.081×; arrays gcc cpu before: 0.921×; arrays gcc cpu after: 1.037×; arrays gcc measured_wall before: 0.919×; arrays gcc measured_wall after: 1.037×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 11.49 | 12.23 | 11.39 |
| arrays | 4.20 | 3.77 | 4.11 |
| strings | 39.08 | 38.97 | 37.34 |
| geometry | 8.75 | 8.67 | 8.50 |
| scene | 17.98 | 19.74 | 17.92 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 12.23 | 12.26 | -0.3% | `001fa1df8` | steady |
| arrays | GCC | 3.77 | 3.69 | +2.2% | `001fa1df8` | steady |
| strings | GCC | 38.97 | 39.94 | -2.4% | `001fa1df8` | steady |
| geometry | GCC | 8.67 | 8.67 | -0.0% | `001fa1df8` | steady |
| scene | GCC | 19.74 | 18.94 | +4.2% | `001fa1df8` | steady |
| dispatch | Clang | 11.39 | 11.28 | +1.0% | `001fa1df8` | steady |
| arrays | Clang | 4.11 | 4.11 | -0.2% | `001fa1df8` | steady |
| strings | Clang | 37.34 | 37.41 | -0.2% | `001fa1df8` | steady |
| geometry | Clang | 8.50 | 8.50 | -0.1% | `001fa1df8` | steady |
| scene | Clang | 17.92 | 18.10 | -1.0% | `001fa1df8` | steady |

## Toolchains

- cppgm: urc 0.15.3 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/50729114862)
