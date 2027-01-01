# Godot headless benchmarks

Compiler: `5c372eace30c7aad67cdea0da93715c9bc7e1526` · CPU: AMD EPYC 9V74 80-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1052.39 | 272.39 |
| gcc | 4139.28 | 1047.74 |
| clang | 3706.75 | 948.14 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.050× | 0.983× | 1.057× | 0.978× |
| arrays | 0.890× | 0.937× | 0.864× | 0.929× |
| strings | 1.039× | 0.994× | 1.044× | 0.996× |
| geometry | 0.914× | 0.899× | 0.891× | 0.881× |
| scene | 1.046× | 1.002× | 1.054× | 1.006× |

A/A variation above 2%: scene clang cpu after: 0.964×; scene clang measured_wall after: 0.956×. Every observation is retained.

A GCC pilot sets the repeats for at least 0.4 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 11.50 | 12.17 | 11.28 |
| arrays | 4.39 | 3.76 | 4.08 |
| strings | 37.50 | 39.20 | 37.25 |
| geometry | 9.65 | 8.59 | 8.51 |
| scene | 17.91 | 18.84 | 18.00 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 12.17 | 12.25 | -0.7% | `766be12ee` | steady |
| arrays | GCC | 3.76 | 3.73 | +0.9% | `766be12ee` | steady |
| strings | GCC | 39.20 | 37.86 | +3.5% | `766be12ee` | steady |
| geometry | GCC | 8.59 | 8.69 | -1.2% | `766be12ee` | steady |
| scene | GCC | 18.84 | 20.22 | -6.8% | `766be12ee` | **reference moved** |
| dispatch | Clang | 11.28 | 11.40 | -1.1% | `766be12ee` | steady |
| arrays | Clang | 4.08 | 4.11 | -0.7% | `766be12ee` | steady |
| strings | Clang | 37.25 | 37.68 | -1.2% | `766be12ee` | steady |
| geometry | Clang | 8.51 | 8.51 | -0.0% | `766be12ee` | steady |
| scene | Clang | 18.00 | 18.09 | -0.5% | `766be12ee` | steady |

## Toolchains

- cppgm: urc 0.19.0 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/53194760150)
