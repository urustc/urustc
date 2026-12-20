# Godot headless benchmarks

Compiler: `6a48f5910f0da77a36c26d3ed7281330942deaf7` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 921.08 | 236.90 |
| gcc | 3790.48 | 956.03 |
| clang | 2994.72 | 766.37 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.086× | 1.015× | 1.088× | 1.017× |
| arrays | 0.956× | 0.993× | 0.955× | 0.993× |
| strings | 0.971× | 0.994× | 0.970× | 0.995× |
| geometry | 1.060× | 0.967× | 1.062× | 0.966× |
| scene | 1.061× | 1.047× | 1.063× | 1.050× |

A/A variation above 2%: geometry gcc cpu before: 0.945×; geometry gcc measured_wall before: 0.943×; scene clang measured_wall before: 0.980×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 8.49 | 9.24 | 8.54 |
| arrays | 2.60 | 2.47 | 2.59 |
| strings | 41.38 | 40.02 | 41.11 |
| geometry | 5.98 | 6.36 | 5.79 |
| scene | 14.19 | 14.88 | 14.57 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 9.24 | 9.21 | +0.3% | `e73996f7d` | steady |
| arrays | GCC | 2.47 | 2.48 | -0.4% | `e73996f7d` | steady |
| strings | GCC | 40.02 | 40.11 | -0.2% | `e73996f7d` | steady |
| geometry | GCC | 6.36 | 6.37 | -0.2% | `e73996f7d` | steady |
| scene | GCC | 14.88 | 14.65 | +1.5% | `e73996f7d` | steady |
| dispatch | Clang | 8.54 | 8.58 | -0.5% | `e73996f7d` | steady |
| arrays | Clang | 2.59 | 2.61 | -0.7% | `e73996f7d` | steady |
| strings | Clang | 41.11 | 41.11 | +0.0% | `e73996f7d` | steady |
| geometry | Clang | 5.79 | 5.79 | -0.1% | `e73996f7d` | steady |
| scene | Clang | 14.57 | 14.51 | +0.4% | `e73996f7d` | steady |

## Toolchains

- cppgm: urc 0.14.9 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/50585718305)
