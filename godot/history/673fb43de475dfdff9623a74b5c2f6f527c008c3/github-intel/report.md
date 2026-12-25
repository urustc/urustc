# Godot headless benchmarks

Compiler: `673fb43de475dfdff9623a74b5c2f6f527c008c3` · CPU: Intel(R) Xeon(R) 6973P-C

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 865.20 | 222.69 |
| gcc | 3523.80 | 889.92 |
| clang | 2815.83 | 719.62 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.079× | 1.038× | 1.082× | 1.040× |
| arrays | 0.959× | 1.007× | 0.958× | 1.008× |
| strings | 0.965× | 1.005× | 0.964× | 1.006× |
| geometry | 1.059× | 0.965× | 1.061× | 0.965× |
| scene | 1.047× | 1.030× | 1.051× | 1.032× |

A/A variation above 2%: dispatch clang cpu before: 1.023×; dispatch clang measured_wall before: 1.022×; arrays clang cpu after: 1.058×; arrays clang measured_wall after: 1.059×; strings gcc cpu before: 1.020×; scene gcc cpu before: 0.959×; scene gcc cpu after: 1.023×; scene gcc measured_wall before: 0.960×; scene gcc measured_wall after: 1.023×; scene clang cpu after: 0.974×; scene clang measured_wall after: 0.973×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 7.95 | 8.59 | 8.04 |
| arrays | 2.41 | 2.31 | 2.42 |
| strings | 38.14 | 36.96 | 38.15 |
| geometry | 5.56 | 5.90 | 5.38 |
| scene | 13.01 | 13.75 | 13.62 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 8.59 | 10.08 | -14.9% | `eba502479` | **reference moved** |
| arrays | GCC | 2.31 | 2.71 | -14.7% | `eba502479` | **reference moved** |
| strings | GCC | 36.96 | 43.08 | -14.2% | `eba502479` | **reference moved** |
| geometry | GCC | 5.90 | 6.91 | -14.6% | `eba502479` | **reference moved** |
| scene | GCC | 13.75 | 16.01 | -14.1% | `eba502479` | **reference moved** |
| dispatch | Clang | 8.04 | 9.32 | -13.7% | `eba502479` | **reference moved** |
| arrays | Clang | 2.42 | 2.81 | -13.7% | `eba502479` | **reference moved** |
| strings | Clang | 38.15 | 44.63 | -14.5% | `eba502479` | **reference moved** |
| geometry | Clang | 5.38 | 6.29 | -14.6% | `eba502479` | **reference moved** |
| scene | Clang | 13.62 | 16.24 | -16.1% | `eba502479` | **reference moved** |

## Toolchains

- cppgm: urc 0.16.2 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/51842999843)
