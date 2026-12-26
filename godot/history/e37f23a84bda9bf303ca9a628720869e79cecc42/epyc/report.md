# Godot headless benchmarks

Compiler: `e37f23a84bda9bf303ca9a628720869e79cecc42` · CPU: AMD EPYC 9V45 96-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 818.37 | 211.42 |
| gcc | 3413.48 | 864.40 |
| clang | 2810.87 | 727.14 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.143× | 0.996× | 1.147× | 0.997× |
| arrays | 1.016× | 0.949× | 1.017× | 0.949× |
| strings | 0.982× | 0.992× | 0.981× | 0.993× |
| geometry | 1.056× | 1.028× | 1.057× | 1.029× |
| scene | 1.048× | 1.102× | 1.050× | 1.106× |

A/A variation above 2%: scene gcc cpu after: 0.935×; scene gcc measured_wall after: 0.935×; scene clang cpu before: 0.975×; scene clang cpu after: 0.968×; scene clang measured_wall before: 0.975×; scene clang measured_wall after: 0.968×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 7.48 | 8.53 | 7.33 |
| arrays | 2.19 | 2.23 | 2.09 |
| strings | 33.66 | 32.91 | 33.52 |
| geometry | 5.18 | 5.54 | 5.28 |
| scene | 12.71 | 13.94 | 13.96 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 8.53 | 8.51 | +0.3% | `18b59250a` | steady |
| arrays | GCC | 2.23 | 2.20 | +1.2% | `18b59250a` | steady |
| strings | GCC | 32.91 | 32.26 | +2.0% | `18b59250a` | steady |
| geometry | GCC | 5.54 | 5.21 | +6.2% | `18b59250a` | **reference moved** |
| scene | GCC | 13.94 | 13.46 | +3.6% | `18b59250a` | steady |
| dispatch | Clang | 7.33 | 7.40 | -1.0% | `18b59250a` | steady |
| arrays | Clang | 2.09 | 2.05 | +1.6% | `18b59250a` | steady |
| strings | Clang | 33.52 | 32.72 | +2.4% | `18b59250a` | steady |
| geometry | Clang | 5.28 | 4.96 | +6.4% | `18b59250a` | **reference moved** |
| scene | Clang | 13.96 | 12.55 | +11.2% | `18b59250a` | **reference moved** |

## Toolchains

- cppgm: urc 0.17.0 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/51965126388)
