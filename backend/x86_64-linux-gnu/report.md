# x86-64 backend performance

Measured `e73996f7dadecdecf100166fd84e71ae395127d5` on AMD EPYC 7763 64-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50567680370)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.01× |
| Stanford/Bubblesort | 1.13× |
| Stanford/FloatMM | 0.93× |
| Stanford/Puzzle | 1.10× |
| Stanford/Treesort | 1.00× |

The badge gives the geometric mean of the per-program CPU speedups.
