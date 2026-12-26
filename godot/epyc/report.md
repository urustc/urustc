# Godot headless benchmarks

Compiler: `18b59250a409f95841f5ea0e9d02cf73e816c902` · CPU: AMD EPYC 9V45 96-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 819.99 | 212.02 |
| gcc | 3419.80 | 865.95 |
| clang | 2742.51 | 702.76 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.148× | 0.987× | 1.153× | 0.989× |
| arrays | 1.015× | 0.959× | 1.016× | 0.960× |
| strings | 0.967× | 0.971× | 0.967× | 0.973× |
| geometry | 1.021× | 0.998× | 1.021× | 0.999× |
| scene | 1.046× | 0.949× | 1.048× | 0.949× |

A/A variation above 2%: dispatch gcc cpu before: 0.938×; dispatch gcc measured_wall before: 0.937×; arrays clang cpu after: 1.025×; arrays clang measured_wall after: 1.026×; strings gcc cpu before: 1.031×; strings gcc measured_wall before: 1.032×; scene gcc cpu before: 0.932×; scene gcc measured_wall before: 0.930×; scene clang cpu before: 0.943×; scene clang cpu after: 0.972×; scene clang measured_wall before: 0.942×; scene clang measured_wall after: 0.970×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 7.43 | 8.51 | 7.40 |
| arrays | 2.15 | 2.20 | 2.05 |
| strings | 33.44 | 32.26 | 32.72 |
| geometry | 5.03 | 5.21 | 4.96 |
| scene | 12.70 | 13.46 | 12.55 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 8.51 | 8.31 | +2.4% | `789542cbb` | steady |
| arrays | GCC | 2.20 | 2.18 | +1.2% | `789542cbb` | steady |
| strings | GCC | 32.26 | 32.52 | -0.8% | `789542cbb` | steady |
| geometry | GCC | 5.21 | 5.24 | -0.4% | `789542cbb` | steady |
| scene | GCC | 13.46 | 13.33 | +1.0% | `789542cbb` | steady |
| dispatch | Clang | 7.40 | 7.14 | +3.7% | `789542cbb` | steady |
| arrays | Clang | 2.05 | 2.07 | -0.9% | `789542cbb` | steady |
| strings | Clang | 32.72 | 32.18 | +1.7% | `789542cbb` | steady |
| geometry | Clang | 4.96 | 5.24 | -5.3% | `789542cbb` | **reference moved** |
| scene | Clang | 12.55 | 12.45 | +0.8% | `789542cbb` | steady |

## Toolchains

- cppgm: urc 0.16.2 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/51864155069)
