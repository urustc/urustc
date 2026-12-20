# Godot headless benchmarks

Compiler: `d108bbbd621fc5c84179950cbcf1fe19645076b3` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 908.43 | 233.11 |
| gcc | 3697.87 | 932.43 |
| clang | 2976.10 | 759.30 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.084× | 1.008× | 1.087× | 1.009× |
| arrays | 0.957× | 0.987× | 0.956× | 0.987× |
| strings | 0.973× | 0.999× | 0.972× | 1.001× |
| geometry | 1.063× | 0.966× | 1.065× | 0.967× |
| scene | 1.021× | 1.030× | 1.022× | 1.032× |

A/A variation above 2%: dispatch clang cpu before: 0.887×; dispatch clang measured_wall before: 0.885×; strings clang cpu before: 1.076×; strings clang measured_wall before: 1.079×; geometry gcc cpu before: 1.035×; geometry gcc measured_wall before: 1.036×; scene gcc cpu after: 1.023×; scene gcc measured_wall after: 1.024×; scene clang cpu before: 1.021×; scene clang measured_wall before: 1.021×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 8.52 | 9.23 | 8.53 |
| arrays | 2.59 | 2.47 | 2.56 |
| strings | 40.94 | 39.87 | 41.02 |
| geometry | 5.98 | 6.36 | 5.78 |
| scene | 14.40 | 14.76 | 14.94 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 9.23 | 9.25 | -0.3% | `6d448031f` | steady |
| arrays | GCC | 2.47 | 2.48 | -0.1% | `6d448031f` | steady |
| strings | GCC | 39.87 | 40.05 | -0.4% | `6d448031f` | steady |
| geometry | GCC | 6.36 | 6.36 | -0.0% | `6d448031f` | steady |
| scene | GCC | 14.76 | 14.66 | +0.7% | `6d448031f` | steady |
| dispatch | Clang | 8.53 | 8.58 | -0.6% | `6d448031f` | steady |
| arrays | Clang | 2.56 | 2.56 | -0.1% | `6d448031f` | steady |
| strings | Clang | 41.02 | 41.17 | -0.4% | `6d448031f` | steady |
| geometry | Clang | 5.78 | 5.78 | -0.0% | `6d448031f` | steady |
| scene | Clang | 14.94 | 14.49 | +3.1% | `6d448031f` | steady |

## Toolchains

- cppgm: urc 0.15.1 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/50647166146)
