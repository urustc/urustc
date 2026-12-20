# Godot headless benchmarks

Compiler: `001fa1df897a3652c297f031fffcb0b67cc8f60c` · CPU: AMD EPYC 9V74 80-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1051.53 | 271.49 |
| gcc | 4130.16 | 1044.75 |
| clang | 3660.42 | 933.52 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.055× | 0.972× | 1.058× | 0.973× |
| arrays | 0.855× | 0.965× | 0.852× | 0.966× |
| strings | 0.987× | 0.924× | 0.989× | 0.924× |
| geometry | 0.987× | 0.980× | 0.988× | 0.981× |
| scene | 1.061× | 1.027× | 1.063× | 1.030× |

A/A variation above 2%: dispatch gcc cpu before: 1.034×; dispatch gcc measured_wall before: 1.041×; scene clang cpu before: 1.020×; scene clang cpu after: 0.969×; scene clang measured_wall before: 1.021×; scene clang measured_wall after: 0.968×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 11.58 | 12.26 | 11.28 |
| arrays | 4.30 | 3.69 | 4.11 |
| strings | 40.47 | 39.94 | 37.41 |
| geometry | 8.72 | 8.67 | 8.50 |
| scene | 17.74 | 18.94 | 18.10 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 12.26 | 12.21 | +0.4% | `af0499db3` | steady |
| arrays | GCC | 3.69 | 3.73 | -1.0% | `af0499db3` | steady |
| strings | GCC | 39.94 | 38.56 | +3.6% | `af0499db3` | steady |
| geometry | GCC | 8.67 | 8.69 | -0.3% | `af0499db3` | steady |
| scene | GCC | 18.94 | 19.12 | -0.9% | `af0499db3` | steady |
| dispatch | Clang | 11.28 | 11.26 | +0.2% | `af0499db3` | steady |
| arrays | Clang | 4.11 | 4.10 | +0.4% | `af0499db3` | steady |
| strings | Clang | 37.41 | 37.45 | -0.1% | `af0499db3` | steady |
| geometry | Clang | 8.50 | 8.52 | -0.1% | `af0499db3` | steady |
| scene | Clang | 18.10 | 18.14 | -0.2% | `af0499db3` | steady |

## Toolchains

- cppgm: urc 0.14.8 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/50562709296)
