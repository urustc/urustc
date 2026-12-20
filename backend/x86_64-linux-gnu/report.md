# x86-64 backend performance

Measured `6d448031fa3a478a6fb0a0231d61e738939b31b7` on AMD EPYC 9V45 96-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50595318597)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.15× |
| Stanford/Bubblesort | 1.02× |
| Stanford/FloatMM | 0.73× |
| Stanford/Puzzle | 1.10× |
| Stanford/Treesort | 1.05× |

The badge gives the geometric mean of the per-program CPU speedups.
