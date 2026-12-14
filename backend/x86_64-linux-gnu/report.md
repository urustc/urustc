# x86-64 backend performance

Measured `8d12bb4bffa0ecdd3acc0da5530e137e13074587` on AMD EPYC 9V74 80-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/49327233373)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.01× |
| Stanford/Bubblesort | 0.86× |
| Stanford/FloatMM | 0.88× |
| Stanford/Puzzle | 0.93× |
| Stanford/Treesort | 0.99× |

The badge gives the geometric mean of the per-program CPU speedups.
