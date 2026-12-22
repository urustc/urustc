# x86-64 backend performance

Measured `866b2b7490585209e7a90994c5bd490d932d2e72` on AMD EPYC 7763 64-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/51164782021)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 0.98× |
| Stanford/Bubblesort | 1.11× |
| Stanford/FloatMM | 0.93× |
| Stanford/Puzzle | 1.11× |
| Stanford/Treesort | 1.02× |

The badge gives the geometric mean of the per-program CPU speedups.
