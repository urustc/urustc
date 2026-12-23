# Godot headless benchmarks

Compiler: `e0587e98bfd0134f26d4345c32466593186ebf33` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 880.85 | 225.89 |
| gcc | 3677.61 | 927.07 |
| clang | 2926.90 | 746.62 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.089× | 1.010× | 1.092× | 1.011× |
| arrays | 0.958× | 0.995× | 0.957× | 0.996× |
| strings | 0.968× | 0.987× | 0.967× | 0.988× |
| geometry | 1.060× | 0.966× | 1.062× | 0.967× |
| scene | 0.979× | 1.010× | 0.978× | 1.011× |

A/A variation above 2%: dispatch gcc cpu before: 0.961×; dispatch gcc measured_wall before: 0.960×; scene gcc cpu after: 1.026×; scene gcc measured_wall after: 1.027×; scene clang cpu before: 1.023×; scene clang measured_wall before: 1.024×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 8.53 | 9.29 | 8.57 |
| arrays | 2.60 | 2.49 | 2.58 |
| strings | 41.57 | 40.06 | 41.29 |
| geometry | 5.98 | 6.37 | 5.78 |
| scene | 14.78 | 14.74 | 14.45 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 9.29 | 9.33 | -0.4% | `d39ec8956` | steady |
| arrays | GCC | 2.49 | 2.49 | -0.2% | `d39ec8956` | steady |
| strings | GCC | 40.06 | 40.08 | -0.0% | `d39ec8956` | steady |
| geometry | GCC | 6.37 | 6.38 | -0.2% | `d39ec8956` | steady |
| scene | GCC | 14.74 | 14.76 | -0.1% | `d39ec8956` | steady |
| dispatch | Clang | 8.57 | 8.61 | -0.5% | `d39ec8956` | steady |
| arrays | Clang | 2.58 | 2.61 | -1.0% | `d39ec8956` | steady |
| strings | Clang | 41.29 | 41.07 | +0.5% | `d39ec8956` | steady |
| geometry | Clang | 5.78 | 5.78 | +0.0% | `d39ec8956` | steady |
| scene | Clang | 14.45 | 14.52 | -0.5% | `d39ec8956` | steady |

## Toolchains

- cppgm: urc 0.15.9 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/51314049146)
