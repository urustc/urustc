# Godot headless benchmarks

Compiler: `f16d89ba783d193c86089b79e6b1f193ac8789ac` · CPU: AMD EPYC 7763 64-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1454.70 | 373.81 |
| gcc | 5531.41 | 1399.34 |
| clang | 5541.63 | 1406.89 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.217× | 1.045× | 1.227× | 1.049× |
| arrays | 0.779× | 0.896× | 0.773× | 0.895× |
| strings | 0.975× | 0.995× | 0.975× | 0.996× |
| geometry | 1.146× | 0.853× | 1.153× | 0.849× |
| scene | 1.087× | 1.066× | 1.091× | 1.070× |

A/A variation above 2%: dispatch gcc cpu before: 0.908×; dispatch gcc measured_wall before: 0.905×; dispatch clang cpu before: 1.057×; dispatch clang cpu after: 1.038×; dispatch clang measured_wall before: 1.058×; dispatch clang measured_wall after: 1.039×; scene clang measured_wall after: 0.980×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 14.37 | 17.46 | 15.02 |
| arrays | 5.38 | 4.16 | 4.83 |
| strings | 54.44 | 52.87 | 54.42 |
| geometry | 13.73 | 15.81 | 11.63 |
| scene | 24.20 | 26.31 | 25.91 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 17.46 | - | - | - | no earlier run |
| arrays | GCC | 4.16 | - | - | - | no earlier run |
| strings | GCC | 52.87 | - | - | - | no earlier run |
| geometry | GCC | 15.81 | - | - | - | no earlier run |
| scene | GCC | 26.31 | - | - | - | no earlier run |
| dispatch | Clang | 15.02 | - | - | - | no earlier run |
| arrays | Clang | 4.83 | - | - | - | no earlier run |
| strings | Clang | 54.42 | - | - | - | no earlier run |
| geometry | Clang | 11.63 | - | - | - | no earlier run |
| scene | Clang | 25.91 | - | - | - | no earlier run |

## Toolchains

- cppgm: urc 0.15.3 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/50687365954)
