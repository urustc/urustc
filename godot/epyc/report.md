# Godot headless benchmarks

Compiler: `42e918baec98e52dd1c54dca7a403805d4b6403a` · CPU: AMD EPYC 9V74 80-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1162.21 | 300.11 |
| gcc | 4326.82 | 1095.58 |
| clang | 3818.09 | 978.59 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.048× | 0.977× | 1.050× | 0.977× |
| arrays | 0.835× | 0.960× | 0.831× | 0.960× |
| strings | 0.977× | 0.951× | 0.977× | 0.951× |
| geometry | 0.987× | 0.973× | 0.986× | 0.973× |
| scene | 1.094× | 1.033× | 1.098× | 1.035× |

A/A variation above 2%: dispatch clang cpu before: 1.086×; dispatch clang measured_wall before: 1.089×; arrays gcc cpu before: 1.021×; arrays gcc cpu after: 0.976×; arrays gcc measured_wall before: 1.022×; arrays gcc measured_wall after: 0.976×; arrays clang cpu before: 0.973×; arrays clang cpu after: 0.740×; arrays clang measured_wall before: 0.973×; arrays clang measured_wall after: 0.735×; geometry clang cpu before: 0.934×; geometry clang measured_wall before: 0.931×; scene clang cpu before: 1.022×; scene clang measured_wall before: 1.023×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 11.95 | 12.57 | 11.72 |
| arrays | 4.47 | 3.91 | 4.16 |
| strings | 41.26 | 39.01 | 40.16 |
| geometry | 9.14 | 9.09 | 8.90 |
| scene | 18.20 | 19.81 | 18.85 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 12.57 | 12.29 | +2.3% | `67c4f755b` | steady |
| arrays | GCC | 3.91 | 3.73 | +4.9% | `67c4f755b` | steady |
| strings | GCC | 39.01 | 39.47 | -1.2% | `67c4f755b` | steady |
| geometry | GCC | 9.09 | 8.64 | +5.2% | `67c4f755b` | **reference moved** |
| scene | GCC | 19.81 | 19.00 | +4.3% | `67c4f755b` | steady |
| dispatch | Clang | 11.72 | 11.25 | +4.2% | `67c4f755b` | steady |
| arrays | Clang | 4.16 | 4.13 | +0.8% | `67c4f755b` | steady |
| strings | Clang | 40.16 | 37.39 | +7.4% | `67c4f755b` | **reference moved** |
| geometry | Clang | 8.90 | 8.50 | +4.7% | `67c4f755b` | steady |
| scene | Clang | 18.85 | 18.52 | +1.8% | `67c4f755b` | steady |

## Toolchains

- cppgm: urc 0.15.5 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/50920364835)
