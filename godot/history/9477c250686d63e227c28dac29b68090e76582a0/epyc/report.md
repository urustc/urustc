# Godot headless benchmarks

Compiler: `9477c250686d63e227c28dac29b68090e76582a0` · CPU: AMD EPYC 9V74 80-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1082.23 | 279.95 |
| gcc | 4481.28 | 1134.74 |
| clang | 4000.53 | 1033.90 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.073× | 0.988× | 1.076× | 0.986× |
| arrays | 0.837× | 0.951× | 0.832× | 0.951× |
| strings | 0.970× | 0.946× | 0.969× | 0.945× |
| geometry | 0.998× | 0.972× | 0.999× | 0.973× |
| scene | 1.045× | 0.990× | 1.047× | 0.990× |

A/A variation above 2%: dispatch clang cpu before: 1.023×; dispatch clang measured_wall before: 1.023×; arrays gcc cpu before: 1.024×; arrays gcc measured_wall before: 1.024×; strings gcc cpu after: 1.045×; strings gcc measured_wall after: 1.046×; strings clang cpu after: 0.979×; strings clang measured_wall after: 0.979×; scene gcc cpu after: 0.970×; scene gcc measured_wall after: 0.970×; scene clang cpu before: 0.978×; scene clang cpu after: 0.971×; scene clang measured_wall before: 0.977×; scene clang measured_wall after: 0.969×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 11.50 | 12.31 | 11.30 |
| arrays | 4.36 | 3.67 | 4.14 |
| strings | 39.59 | 38.39 | 37.36 |
| geometry | 8.77 | 8.67 | 8.51 |
| scene | 18.03 | 18.87 | 18.05 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 12.31 | 12.57 | -2.1% | `42e918bae` | steady |
| arrays | GCC | 3.67 | 3.91 | -6.3% | `42e918bae` | **reference moved** |
| strings | GCC | 38.39 | 39.01 | -1.6% | `42e918bae` | steady |
| geometry | GCC | 8.67 | 9.09 | -4.6% | `42e918bae` | steady |
| scene | GCC | 18.87 | 19.81 | -4.7% | `42e918bae` | steady |
| dispatch | Clang | 11.30 | 11.72 | -3.6% | `42e918bae` | steady |
| arrays | Clang | 4.14 | 4.16 | -0.5% | `42e918bae` | steady |
| strings | Clang | 37.36 | 40.16 | -7.0% | `42e918bae` | **reference moved** |
| geometry | Clang | 8.51 | 8.90 | -4.4% | `42e918bae` | steady |
| scene | Clang | 18.05 | 18.85 | -4.2% | `42e918bae` | steady |

## Toolchains

- cppgm: urc 0.15.7 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/50994538316)
