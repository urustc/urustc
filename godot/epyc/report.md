# Godot headless benchmarks

Compiler: `0348852301b82bcf248203ae0fa399e240973fb2` · CPU: AMD EPYC 7763 64-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1480.43 | 381.32 |
| gcc | 5760.55 | 1458.72 |
| clang | 5533.36 | 1407.97 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.121× | 1.006× | 1.155× | 1.015× |
| arrays | 0.870× | 0.973× | 0.839× | 0.968× |
| strings | 0.992× | 0.989× | 0.987× | 0.992× |
| geometry | 1.038× | 0.879× | 1.044× | 0.848× |
| scene | 1.110× | 1.081× | 1.140× | 1.116× |

A/A variation above 2%: dispatch gcc cpu before: 0.971×; dispatch gcc measured_wall before: 0.963×; dispatch clang cpu before: 0.964×; dispatch clang measured_wall before: 0.955×; scene gcc measured_wall before: 0.978×. Every observation is retained.

A GCC pilot sets the repeats for at least 0.4 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 14.34 | 16.53 | 14.54 |
| arrays | 4.84 | 4.16 | 4.84 |
| strings | 54.85 | 54.32 | 54.36 |
| geometry | 13.32 | 13.88 | 11.22 |
| scene | 22.47 | 25.73 | 25.04 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 16.53 | 17.39 | -4.9% | `8b8e6589a` | steady |
| arrays | GCC | 4.16 | 4.14 | +0.3% | `8b8e6589a` | steady |
| strings | GCC | 54.32 | 54.62 | -0.5% | `8b8e6589a` | steady |
| geometry | GCC | 13.88 | 14.11 | -1.6% | `8b8e6589a` | steady |
| scene | GCC | 25.73 | 26.31 | -2.2% | `8b8e6589a` | steady |
| dispatch | Clang | 14.54 | 14.51 | +0.2% | `8b8e6589a` | steady |
| arrays | Clang | 4.84 | 4.83 | +0.2% | `8b8e6589a` | steady |
| strings | Clang | 54.36 | 53.67 | +1.3% | `8b8e6589a` | steady |
| geometry | Clang | 11.22 | 11.00 | +2.0% | `8b8e6589a` | steady |
| scene | Clang | 25.04 | 23.87 | +4.9% | `8b8e6589a` | steady |

## Toolchains

- cppgm: urc 0.19.2 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/53267618561)
