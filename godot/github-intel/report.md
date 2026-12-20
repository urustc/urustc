# Godot headless benchmarks

Compiler: `f5550e724633a4955336fdbf60f1b9ceed27fc5e` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 915.09 | 234.69 |
| gcc | 3744.60 | 944.54 |
| clang | 2953.48 | 752.43 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.043× | 1.003× | 1.045× | 1.004× |
| arrays | 0.958× | 0.998× | 0.956× | 1.000× |
| strings | 0.975× | 0.997× | 0.974× | 0.999× |
| geometry | 1.061× | 0.968× | 1.063× | 0.969× |
| scene | 0.991× | 0.974× | 0.991× | 0.975× |

A/A variation above 2%: dispatch clang cpu before: 0.885×; dispatch clang measured_wall before: 0.882×; scene gcc cpu before: 1.023×; scene gcc cpu after: 0.963×; scene gcc measured_wall before: 1.024×; scene gcc measured_wall after: 0.962×; scene clang cpu before: 1.040×; scene clang measured_wall before: 1.041×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 8.51 | 9.21 | 8.53 |
| arrays | 2.59 | 2.47 | 2.60 |
| strings | 41.23 | 39.96 | 41.16 |
| geometry | 5.99 | 6.37 | 5.80 |
| scene | 14.75 | 14.71 | 14.42 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 9.21 | 9.23 | -0.2% | `d108bbbd6` | steady |
| arrays | GCC | 2.47 | 2.47 | +0.0% | `d108bbbd6` | steady |
| strings | GCC | 39.96 | 39.87 | +0.2% | `d108bbbd6` | steady |
| geometry | GCC | 6.37 | 6.36 | +0.2% | `d108bbbd6` | steady |
| scene | GCC | 14.71 | 14.76 | -0.3% | `d108bbbd6` | steady |
| dispatch | Clang | 8.53 | 8.53 | -0.0% | `d108bbbd6` | steady |
| arrays | Clang | 2.60 | 2.56 | +1.3% | `d108bbbd6` | steady |
| strings | Clang | 41.16 | 41.02 | +0.3% | `d108bbbd6` | steady |
| geometry | Clang | 5.80 | 5.78 | +0.3% | `d108bbbd6` | steady |
| scene | Clang | 14.42 | 14.94 | -3.5% | `d108bbbd6` | steady |

## Toolchains

- cppgm: urc 0.15.2 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/50676103268)
