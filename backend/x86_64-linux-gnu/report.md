# x86-64 backend performance

Measured `f5550e724633a4955336fdbf60f1b9ceed27fc5e` on AMD EPYC 7763 64-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50676103268)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.02× |
| Stanford/Bubblesort | 1.13× |
| Stanford/FloatMM | 0.93× |
| Stanford/Puzzle | 1.09× |
| Stanford/Treesort | 1.00× |

The badge gives the geometric mean of the per-program CPU speedups.
