# x86-64 backend performance

Measured `673fb43de475dfdff9623a74b5c2f6f527c008c3` on AMD EPYC 9V74 80-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/51842999843)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 1.06× |
| Stanford/FloatMM | 1.07× |
| Stanford/Puzzle | 0.96× |
| Stanford/Treesort | 0.96× |

The badge gives the geometric mean of the per-program CPU speedups.
