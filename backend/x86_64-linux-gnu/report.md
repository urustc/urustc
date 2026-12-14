# x86-64 backend performance

Measured `3620f5602cc1878f3d8050d00ed368bd560b607a` on AMD EPYC 9V45 96-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/49331661399)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.15× |
| Stanford/Bubblesort | 0.86× |
| Stanford/FloatMM | 0.75× |
| Stanford/Puzzle | 1.10× |
| Stanford/Treesort | 1.02× |

The badge gives the geometric mean of the per-program CPU speedups.
