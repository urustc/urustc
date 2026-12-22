# Godot headless benchmarks

Compiler: `d39ec895698d62a10bd96a3b712f0953f80f752b` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 903.98 | 231.84 |
| gcc | 3730.35 | 940.71 |
| clang | 3007.27 | 769.00 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.069× | 0.978× | 1.072× | 0.979× |
| arrays | 0.962× | 1.005× | 0.961× | 1.006× |
| strings | 0.972× | 0.984× | 0.972× | 0.985× |
| geometry | 1.062× | 0.965× | 1.064× | 0.965× |
| scene | 1.018× | 0.992× | 1.019× | 0.993× |

A/A variation above 2%: dispatch gcc cpu before: 0.834×; dispatch gcc measured_wall before: 0.830×; scene gcc cpu after: 1.020×; scene gcc measured_wall after: 1.021×; scene clang cpu before: 0.959×; scene clang measured_wall before: 0.958×. Every observation is retained.

A GCC pilot sets the repeats for at least 3 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 8.67 | 9.33 | 8.61 |
| arrays | 2.60 | 2.49 | 2.61 |
| strings | 41.42 | 40.08 | 41.07 |
| geometry | 6.00 | 6.38 | 5.78 |
| scene | 14.79 | 14.76 | 14.52 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 9.33 | 9.21 | +1.3% | `f5550e724` | steady |
| arrays | GCC | 2.49 | 2.47 | +0.6% | `f5550e724` | steady |
| strings | GCC | 40.08 | 39.96 | +0.3% | `f5550e724` | steady |
| geometry | GCC | 6.38 | 6.37 | +0.1% | `f5550e724` | steady |
| scene | GCC | 14.76 | 14.71 | +0.3% | `f5550e724` | steady |
| dispatch | Clang | 8.61 | 8.53 | +1.0% | `f5550e724` | steady |
| arrays | Clang | 2.61 | 2.60 | +0.6% | `f5550e724` | steady |
| strings | Clang | 41.07 | 41.16 | -0.2% | `f5550e724` | steady |
| geometry | Clang | 5.78 | 5.80 | -0.4% | `f5550e724` | steady |
| scene | Clang | 14.52 | 14.42 | +0.7% | `f5550e724` | steady |

## Toolchains

- cppgm: urc 0.15.7 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/50993737526)
