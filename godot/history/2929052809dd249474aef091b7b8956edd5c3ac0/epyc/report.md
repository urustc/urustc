# Godot headless benchmarks

Compiler: `2929052809dd249474aef091b7b8956edd5c3ac0` · CPU: AMD EPYC 9V74 80-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1048.18 | 270.86 |
| gcc | 4193.06 | 1061.09 |
| clang | 3765.35 | 964.27 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.047× | 0.989× | 1.055× | 0.986× |
| arrays | 0.868× | 0.955× | 0.839× | 0.947× |
| strings | 1.072× | 0.993× | 1.082× | 0.992× |
| geometry | 0.915× | 0.902× | 0.892× | 0.884× |
| scene | 1.047× | 1.036× | 1.053× | 1.044× |

A/A variation above 2%: scene gcc cpu after: 1.024×; scene gcc measured_wall after: 1.030×. Every observation is retained.

A GCC pilot sets the repeats for at least 0.4 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 11.49 | 12.16 | 11.34 |
| arrays | 4.34 | 3.68 | 4.11 |
| strings | 37.58 | 40.75 | 37.41 |
| geometry | 9.63 | 8.58 | 8.50 |
| scene | 17.70 | 18.83 | 18.54 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 12.16 | 12.17 | -0.1% | `5c372eace` | steady |
| arrays | GCC | 3.68 | 3.76 | -2.2% | `5c372eace` | steady |
| strings | GCC | 40.75 | 39.20 | +3.9% | `5c372eace` | steady |
| geometry | GCC | 8.58 | 8.59 | -0.1% | `5c372eace` | steady |
| scene | GCC | 18.83 | 18.84 | -0.0% | `5c372eace` | steady |
| dispatch | Clang | 11.34 | 11.28 | +0.5% | `5c372eace` | steady |
| arrays | Clang | 4.11 | 4.08 | +0.7% | `5c372eace` | steady |
| strings | Clang | 37.41 | 37.25 | +0.4% | `5c372eace` | steady |
| geometry | Clang | 8.50 | 8.51 | -0.1% | `5c372eace` | steady |
| scene | Clang | 18.54 | 18.00 | +3.0% | `5c372eace` | steady |

## Toolchains

- cppgm: urc 0.19.1 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/53255742887)
