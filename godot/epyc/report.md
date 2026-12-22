# Godot headless benchmarks

Compiler: `866b2b7490585209e7a90994c5bd490d932d2e72` · CPU: AMD EPYC 9V74 80-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1068.44 | 276.24 |
| gcc | 4202.57 | 1064.20 |
| clang | 3714.08 | 950.87 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.059× | 0.980× | 1.060× | 0.980× |
| arrays | 0.856× | 0.930× | 0.853× | 0.929× |
| strings | 0.951× | 0.933× | 0.950× | 0.932× |
| geometry | 1.008× | 0.970× | 1.009× | 0.970× |
| scene | 1.048× | 0.999× | 1.051× | 1.000× |

A/A variation above 2%: dispatch clang cpu before: 0.944×; dispatch clang cpu after: 1.037×; dispatch clang measured_wall before: 0.942×; dispatch clang measured_wall after: 1.038×; arrays gcc cpu before: 0.881×; arrays gcc cpu after: 0.976×; arrays gcc measured_wall before: 0.878×; arrays gcc measured_wall after: 0.975×; strings clang cpu before: 1.028×; strings clang measured_wall before: 1.030×; scene gcc cpu after: 1.050×; scene gcc measured_wall after: 1.052×; scene clang cpu before: 0.977×; scene clang measured_wall before: 0.976×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 11.48 | 12.22 | 11.35 |
| arrays | 4.42 | 3.73 | 4.11 |
| strings | 39.88 | 37.90 | 37.23 |
| geometry | 8.77 | 8.82 | 8.50 |
| scene | 18.20 | 18.94 | 18.22 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 12.22 | 12.31 | -0.7% | `9477c2506` | steady |
| arrays | GCC | 3.73 | 3.67 | +1.6% | `9477c2506` | steady |
| strings | GCC | 37.90 | 38.39 | -1.3% | `9477c2506` | steady |
| geometry | GCC | 8.82 | 8.67 | +1.7% | `9477c2506` | steady |
| scene | GCC | 18.94 | 18.87 | +0.4% | `9477c2506` | steady |
| dispatch | Clang | 11.35 | 11.30 | +0.4% | `9477c2506` | steady |
| arrays | Clang | 4.11 | 4.14 | -0.8% | `9477c2506` | steady |
| strings | Clang | 37.23 | 37.36 | -0.4% | `9477c2506` | steady |
| geometry | Clang | 8.50 | 8.51 | -0.1% | `9477c2506` | steady |
| scene | Clang | 18.22 | 18.05 | +0.9% | `9477c2506` | steady |

## Toolchains

- cppgm: urc 0.15.8 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/51164782021)
