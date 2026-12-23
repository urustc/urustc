# x86-64 backend performance

Measured `e0587e98bfd0134f26d4345c32466593186ebf33` on AMD EPYC 9V74 80-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/51314049146)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.01× |
| Stanford/Bubblesort | 1.06× |
| Stanford/FloatMM | 0.88× |
| Stanford/Puzzle | 0.96× |
| Stanford/Treesort | 0.96× |

The badge gives the geometric mean of the per-program CPU speedups.
