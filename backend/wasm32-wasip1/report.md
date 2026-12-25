# WASI backend performance

Measured `673fb43de475dfdff9623a74b5c2f6f527c008c3` on AMD EPYC 9V74 80-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/51842999843)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.85× |
| Stanford/FloatMM | 2.11× |
| Stanford/Puzzle | 1.07× |
| Stanford/Treesort | 1.08× |

The badge gives the geometric mean of the per-program CPU speedups.
