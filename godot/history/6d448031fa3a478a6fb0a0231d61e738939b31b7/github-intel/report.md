# Godot headless benchmarks

Compiler: `6d448031fa3a478a6fb0a0231d61e738939b31b7` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 897.27 | 230.09 |
| gcc | 3691.00 | 930.49 |
| clang | 3028.56 | 772.58 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.055× | 1.008× | 1.056× | 1.010× |
| arrays | 0.956× | 1.004× | 0.955× | 1.005× |
| strings | 0.963× | 0.991× | 0.962× | 0.991× |
| geometry | 1.062× | 0.964× | 1.064× | 0.964× |
| scene | 1.043× | 1.042× | 1.045× | 1.045× |

A/A variation above 2%: dispatch clang cpu before: 0.914×; dispatch clang cpu after: 1.097×; dispatch clang measured_wall before: 0.912×; dispatch clang measured_wall after: 1.101×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 8.52 | 9.25 | 8.58 |
| arrays | 2.59 | 2.48 | 2.56 |
| strings | 41.52 | 40.05 | 41.17 |
| geometry | 5.99 | 6.36 | 5.78 |
| scene | 13.99 | 14.66 | 14.49 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 9.25 | 9.24 | +0.1% | `6a48f5910` | steady |
| arrays | GCC | 2.48 | 2.47 | +0.1% | `6a48f5910` | steady |
| strings | GCC | 40.05 | 40.02 | +0.1% | `6a48f5910` | steady |
| geometry | GCC | 6.36 | 6.36 | -0.1% | `6a48f5910` | steady |
| scene | GCC | 14.66 | 14.88 | -1.5% | `6a48f5910` | steady |
| dispatch | Clang | 8.58 | 8.54 | +0.5% | `6a48f5910` | steady |
| arrays | Clang | 2.56 | 2.59 | -0.9% | `6a48f5910` | steady |
| strings | Clang | 41.17 | 41.11 | +0.2% | `6a48f5910` | steady |
| geometry | Clang | 5.78 | 5.79 | -0.1% | `6a48f5910` | steady |
| scene | Clang | 14.49 | 14.57 | -0.6% | `6a48f5910` | steady |

## Toolchains

- cppgm: urc 0.15.0 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/50595318597)
