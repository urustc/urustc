# Godot headless benchmarks

Compiler: `234c0711fdcabba951af0b0316d2c33b7ec3202d` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 900.88 | 231.38 |
| gcc | 3722.54 | 938.81 |
| clang | 2986.77 | 761.49 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.097× | 1.024× | 1.100× | 1.026× |
| arrays | 0.993× | 1.036× | 0.992× | 1.038× |
| strings | 0.986× | 1.012× | 0.986× | 1.013× |
| geometry | 1.073× | 0.975× | 1.074× | 0.975× |
| scene | 1.029× | 1.038× | 1.029× | 1.040× |

A/A variation above 2%: dispatch clang cpu before: 0.936×; dispatch clang measured_wall before: 0.934×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 8.37 | 9.22 | 8.58 |
| arrays | 2.50 | 2.48 | 2.57 |
| strings | 40.33 | 39.97 | 41.02 |
| geometry | 5.92 | 6.35 | 5.78 |
| scene | 14.09 | 14.73 | 14.43 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 9.22 | 9.20 | +0.2% | `3620f5602` | steady |
| arrays | GCC | 2.48 | 2.48 | +0.1% | `3620f5602` | steady |
| strings | GCC | 39.97 | 40.01 | -0.1% | `3620f5602` | steady |
| geometry | GCC | 6.35 | 6.34 | +0.1% | `3620f5602` | steady |
| scene | GCC | 14.73 | 14.64 | +0.6% | `3620f5602` | steady |
| dispatch | Clang | 8.58 | 8.57 | +0.1% | `3620f5602` | steady |
| arrays | Clang | 2.57 | 2.60 | -1.3% | `3620f5602` | steady |
| strings | Clang | 41.02 | 40.93 | +0.2% | `3620f5602` | steady |
| geometry | Clang | 5.78 | 5.78 | -0.0% | `3620f5602` | steady |
| scene | Clang | 14.43 | 14.95 | -3.5% | `3620f5602` | steady |

## Toolchains

- cppgm: urc 0.14.7 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/50502673873)
