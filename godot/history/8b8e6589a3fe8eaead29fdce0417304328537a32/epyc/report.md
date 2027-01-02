# Godot headless benchmarks

Compiler: `8b8e6589a3fe8eaead29fdce0417304328537a32` · CPU: AMD EPYC 7763 64-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1411.20 | 363.66 |
| gcc | 5670.65 | 1437.44 |
| clang | 5483.60 | 1396.46 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.166× | 1.004× | 1.214× | 1.016× |
| arrays | 0.835× | 0.937× | 0.798× | 0.929× |
| strings | 0.997× | 0.980× | 0.994× | 0.981× |
| geometry | 1.001× | 0.817× | 0.998× | 0.780× |
| scene | 1.110× | 1.018× | 1.139× | 1.030× |

A/A variation above 2%: dispatch clang cpu before: 1.040×; dispatch clang measured_wall before: 1.053×; strings clang cpu before: 1.029×; strings clang measured_wall before: 1.032×; scene clang cpu before: 0.961×; scene clang measured_wall before: 0.946×. Every observation is retained.

A GCC pilot sets the repeats for at least 0.4 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 14.28 | 17.39 | 14.51 |
| arrays | 5.23 | 4.14 | 4.83 |
| strings | 54.88 | 54.62 | 53.67 |
| geometry | 14.16 | 14.11 | 11.00 |
| scene | 23.04 | 26.31 | 23.87 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 17.39 | 17.40 | -0.1% | `f24d6f61b` | steady |
| arrays | GCC | 4.14 | 4.15 | -0.0% | `f24d6f61b` | steady |
| strings | GCC | 54.62 | 54.20 | +0.8% | `f24d6f61b` | steady |
| geometry | GCC | 14.11 | 13.88 | +1.6% | `f24d6f61b` | steady |
| scene | GCC | 26.31 | 25.74 | +2.2% | `f24d6f61b` | steady |
| dispatch | Clang | 14.51 | 14.50 | +0.0% | `f24d6f61b` | steady |
| arrays | Clang | 4.83 | 4.83 | +0.0% | `f24d6f61b` | steady |
| strings | Clang | 53.67 | 53.66 | +0.0% | `f24d6f61b` | steady |
| geometry | Clang | 11.00 | 12.43 | -11.5% | `f24d6f61b` | **reference moved** |
| scene | Clang | 23.87 | 24.99 | -4.5% | `f24d6f61b` | steady |

## Toolchains

- cppgm: urc 0.19.1 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/53243962393)
