# Godot headless benchmarks

Compiler: `3620f5602cc1878f3d8050d00ed368bd560b607a` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 912.25 | 234.68 |
| gcc | 3678.60 | 927.46 |
| clang | 2939.55 | 750.17 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.098× | 1.024× | 1.100× | 1.026× |
| arrays | 0.993× | 1.033× | 0.993× | 1.034× |
| strings | 0.977× | 1.008× | 0.976× | 1.010× |
| geometry | 1.073× | 0.981× | 1.075× | 0.982× |
| scene | 1.024× | 1.036× | 1.025× | 1.039× |

A/A variation above 2%: none. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 8.34 | 9.20 | 8.57 |
| arrays | 2.50 | 2.48 | 2.60 |
| strings | 40.88 | 40.01 | 40.93 |
| geometry | 5.88 | 6.34 | 5.78 |
| scene | 14.18 | 14.64 | 14.95 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 9.20 | 9.21 | -0.1% | `8d12bb4bf` | steady |
| arrays | GCC | 2.48 | 2.47 | +0.3% | `8d12bb4bf` | steady |
| strings | GCC | 40.01 | 39.97 | +0.1% | `8d12bb4bf` | steady |
| geometry | GCC | 6.34 | 6.36 | -0.3% | `8d12bb4bf` | steady |
| scene | GCC | 14.64 | 14.79 | -1.0% | `8d12bb4bf` | steady |
| dispatch | Clang | 8.57 | 8.52 | +0.6% | `8d12bb4bf` | steady |
| arrays | Clang | 2.60 | 2.56 | +1.8% | `8d12bb4bf` | steady |
| strings | Clang | 40.93 | 40.99 | -0.2% | `8d12bb4bf` | steady |
| geometry | Clang | 5.78 | 5.78 | +0.0% | `8d12bb4bf` | steady |
| scene | Clang | 14.95 | 14.84 | +0.7% | `8d12bb4bf` | steady |

## Toolchains

- cppgm: urc 0.14.3 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/49331661399)
