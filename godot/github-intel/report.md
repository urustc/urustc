# Godot headless benchmarks

Compiler: `e73996f7dadecdecf100166fd84e71ae395127d5` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 888.45 | 227.87 |
| gcc | 3663.82 | 923.54 |
| clang | 2956.30 | 753.72 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.076× | 1.011× | 1.078× | 1.012× |
| arrays | 0.960× | 0.998× | 0.959× | 0.999× |
| strings | 0.982× | 1.005× | 0.981× | 1.007× |
| geometry | 1.060× | 0.968× | 1.061× | 0.968× |
| scene | 1.036× | 1.029× | 1.039× | 1.031× |

A/A variation above 2%: dispatch clang cpu before: 1.196×; dispatch clang measured_wall before: 1.201×; scene clang measured_wall after: 1.021×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 8.49 | 9.21 | 8.58 |
| arrays | 2.59 | 2.48 | 2.61 |
| strings | 40.71 | 40.11 | 41.11 |
| geometry | 5.98 | 6.37 | 5.79 |
| scene | 14.19 | 14.65 | 14.51 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 9.21 | 9.22 | -0.1% | `234c0711f` | steady |
| arrays | GCC | 2.48 | 2.48 | +0.1% | `234c0711f` | steady |
| strings | GCC | 40.11 | 39.97 | +0.4% | `234c0711f` | steady |
| geometry | GCC | 6.37 | 6.35 | +0.4% | `234c0711f` | steady |
| scene | GCC | 14.65 | 14.73 | -0.6% | `234c0711f` | steady |
| dispatch | Clang | 8.58 | 8.58 | -0.0% | `234c0711f` | steady |
| arrays | Clang | 2.61 | 2.57 | +1.5% | `234c0711f` | steady |
| strings | Clang | 41.11 | 41.02 | +0.2% | `234c0711f` | steady |
| geometry | Clang | 5.79 | 5.78 | +0.2% | `234c0711f` | steady |
| scene | Clang | 14.51 | 14.43 | +0.6% | `234c0711f` | steady |

## Toolchains

- cppgm: urc 0.14.8 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/50567680370)
