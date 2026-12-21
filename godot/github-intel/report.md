# Godot headless benchmarks

Compiler: `26ca4594d6efae92be6e21481565455eae8d265a` · CPU: INTEL(R) XEON(R) PLATINUM 8573C

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1258.75 | 323.42 |
| gcc | 5149.26 | 1300.38 |
| clang | 4140.75 | 1060.42 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.097× | 1.006× | 1.102× | 1.009× |
| arrays | 0.977× | 0.996× | 0.977× | 0.997× |
| strings | 0.999× | 0.997× | 1.000× | 0.999× |
| geometry | 1.072× | 0.942× | 1.076× | 0.941× |
| scene | 0.996× | 0.982× | 0.997× | 0.982× |

A/A variation above 2%: dispatch gcc cpu before: 1.084×; dispatch gcc measured_wall before: 1.092×; scene clang cpu before: 1.035×; scene clang cpu after: 0.978×; scene clang measured_wall before: 1.036×; scene clang measured_wall after: 0.977×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 11.21 | 12.33 | 11.32 |
| arrays | 3.31 | 3.23 | 3.32 |
| strings | 53.43 | 53.20 | 53.12 |
| geometry | 8.15 | 8.76 | 7.65 |
| scene | 19.63 | 20.01 | 19.21 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 12.33 | 12.09 | +2.0% | `f66f2a25a` | steady |
| arrays | GCC | 3.23 | 3.18 | +1.6% | `f66f2a25a` | steady |
| strings | GCC | 53.20 | 52.28 | +1.8% | `f66f2a25a` | steady |
| geometry | GCC | 8.76 | 8.64 | +1.4% | `f66f2a25a` | steady |
| scene | GCC | 20.01 | 19.49 | +2.7% | `f66f2a25a` | steady |
| dispatch | Clang | 11.32 | 11.11 | +1.9% | `f66f2a25a` | steady |
| arrays | Clang | 3.32 | 3.26 | +1.6% | `f66f2a25a` | steady |
| strings | Clang | 53.12 | 52.45 | +1.3% | `f66f2a25a` | steady |
| geometry | Clang | 7.65 | 7.54 | +1.5% | `f66f2a25a` | steady |
| scene | Clang | 19.21 | 18.97 | +1.3% | `f66f2a25a` | steady |

## Toolchains

- cppgm: urc 0.15.3 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/50725813871)
