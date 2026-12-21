# Godot headless benchmarks

Compiler: `67c4f755bdfafb2123ecdc66548685c944a38ce4` · CPU: AMD EPYC 9V74 80-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1091.14 | 281.77 |
| gcc | 4211.44 | 1066.21 |
| clang | 3749.62 | 959.68 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.060× | 0.983× | 1.063× | 0.984× |
| arrays | 0.852× | 0.931× | 0.847× | 0.930× |
| strings | 1.016× | 0.961× | 1.017× | 0.961× |
| geometry | 0.985× | 0.970× | 0.985× | 0.971× |
| scene | 1.049× | 1.031× | 1.051× | 1.033× |

A/A variation above 2%: dispatch gcc cpu before: 1.079×; dispatch gcc cpu after: 0.979×; dispatch gcc measured_wall before: 1.082×; dispatch gcc measured_wall after: 0.978×; dispatch clang cpu before: 0.961×; dispatch clang measured_wall before: 0.960×; arrays gcc cpu before: 1.028×; arrays gcc cpu after: 0.969×; arrays gcc measured_wall before: 1.029×; arrays gcc measured_wall after: 0.968×; strings gcc cpu before: 1.020×; strings gcc measured_wall before: 1.021×; scene gcc cpu before: 1.031×; scene gcc measured_wall before: 1.032×; scene clang cpu after: 0.974×; scene clang measured_wall after: 0.974×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 11.47 | 12.29 | 11.25 |
| arrays | 4.42 | 3.73 | 4.13 |
| strings | 38.85 | 39.47 | 37.39 |
| geometry | 8.72 | 8.64 | 8.50 |
| scene | 18.13 | 19.00 | 18.52 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 12.29 | 12.23 | +0.5% | `f854074f0` | steady |
| arrays | GCC | 3.73 | 3.77 | -1.1% | `f854074f0` | steady |
| strings | GCC | 39.47 | 38.97 | +1.3% | `f854074f0` | steady |
| geometry | GCC | 8.64 | 8.67 | -0.3% | `f854074f0` | steady |
| scene | GCC | 19.00 | 19.74 | -3.8% | `f854074f0` | steady |
| dispatch | Clang | 11.25 | 11.39 | -1.3% | `f854074f0` | steady |
| arrays | Clang | 4.13 | 4.11 | +0.5% | `f854074f0` | steady |
| strings | Clang | 37.39 | 37.34 | +0.1% | `f854074f0` | steady |
| geometry | Clang | 8.50 | 8.50 | +0.0% | `f854074f0` | steady |
| scene | Clang | 18.52 | 17.92 | +3.4% | `f854074f0` | steady |

## Toolchains

- cppgm: urc 0.15.4 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/50806026466)
