# Godot headless benchmarks

Compiler: `af0499db322ce6ed4f8746ae337c0563a44952c1` · CPU: AMD EPYC 9V74 80-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1077.80 | 279.30 |
| gcc | 4295.69 | 1087.55 |
| clang | 3837.05 | 983.50 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.080× | 1.006× | 1.084× | 1.009× |
| arrays | 0.878× | 0.976× | 0.876× | 0.976× |
| strings | 0.995× | 0.959× | 0.996× | 0.959× |
| geometry | 1.034× | 1.019× | 1.037× | 1.023× |
| scene | 1.053× | 1.001× | 1.056× | 1.001× |

A/A variation above 2%: dispatch gcc cpu before: 0.962×; dispatch gcc measured_wall before: 0.961×; arrays gcc cpu after: 0.959×; arrays gcc measured_wall after: 0.957×; scene gcc cpu before: 0.977×; scene gcc cpu after: 0.978×; scene gcc measured_wall before: 0.976×; scene gcc measured_wall after: 0.977×; scene clang cpu before: 0.943×; scene clang measured_wall before: 0.941×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 11.31 | 12.21 | 11.26 |
| arrays | 4.24 | 3.73 | 4.10 |
| strings | 38.85 | 38.56 | 37.45 |
| geometry | 8.34 | 8.69 | 8.52 |
| scene | 18.11 | 19.12 | 18.14 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 12.21 | 12.23 | -0.1% | `069122bb3` | steady |
| arrays | GCC | 3.73 | 3.69 | +0.9% | `069122bb3` | steady |
| strings | GCC | 38.56 | 38.66 | -0.3% | `069122bb3` | steady |
| geometry | GCC | 8.69 | 8.68 | +0.1% | `069122bb3` | steady |
| scene | GCC | 19.12 | 18.85 | +1.4% | `069122bb3` | steady |
| dispatch | Clang | 11.26 | 11.27 | -0.1% | `069122bb3` | steady |
| arrays | Clang | 4.10 | 4.12 | -0.4% | `069122bb3` | steady |
| strings | Clang | 37.45 | 37.57 | -0.3% | `069122bb3` | steady |
| geometry | Clang | 8.52 | 8.51 | +0.1% | `069122bb3` | steady |
| scene | Clang | 18.14 | 18.06 | +0.4% | `069122bb3` | steady |

## Toolchains

- cppgm: urc 0.14.7 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/50497786039)
