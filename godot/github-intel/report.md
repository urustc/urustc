# Godot headless benchmarks

Compiler: `2e7dce15e3a4d46179119d5de6fefdd3a8e6dd1f` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 884.16 | 226.79 |
| gcc | 3691.28 | 931.03 |
| clang | 2954.68 | 752.40 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.090× | 1.001× | 1.093× | 1.002× |
| arrays | 0.959× | 0.991× | 0.958× | 0.993× |
| strings | 0.971× | 1.005× | 0.970× | 1.006× |
| geometry | 1.060× | 0.969× | 1.063× | 0.969× |
| scene | 1.056× | 1.016× | 1.058× | 1.018× |

A/A variation above 2%: dispatch gcc cpu before: 1.188×; dispatch gcc measured_wall before: 1.193×; scene gcc cpu after: 0.962×; scene gcc measured_wall after: 0.961×; scene clang cpu before: 1.031×; scene clang cpu after: 0.967×; scene clang measured_wall before: 1.032×; scene clang measured_wall after: 0.966×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 8.51 | 9.28 | 8.52 |
| arrays | 2.59 | 2.48 | 2.57 |
| strings | 41.07 | 39.86 | 41.20 |
| geometry | 6.01 | 6.37 | 5.82 |
| scene | 14.24 | 14.75 | 14.51 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 9.28 | 9.29 | -0.1% | `e0587e98b` | steady |
| arrays | GCC | 2.48 | 2.49 | -0.2% | `e0587e98b` | steady |
| strings | GCC | 39.86 | 40.06 | -0.5% | `e0587e98b` | steady |
| geometry | GCC | 6.37 | 6.37 | +0.1% | `e0587e98b` | steady |
| scene | GCC | 14.75 | 14.74 | +0.1% | `e0587e98b` | steady |
| dispatch | Clang | 8.52 | 8.57 | -0.6% | `e0587e98b` | steady |
| arrays | Clang | 2.57 | 2.58 | -0.5% | `e0587e98b` | steady |
| strings | Clang | 41.20 | 41.29 | -0.2% | `e0587e98b` | steady |
| geometry | Clang | 5.82 | 5.78 | +0.7% | `e0587e98b` | steady |
| scene | Clang | 14.51 | 14.45 | +0.4% | `e0587e98b` | steady |

## Toolchains

- cppgm: urc 0.16.0 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/51576787642)
