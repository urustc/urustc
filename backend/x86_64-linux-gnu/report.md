# x86-64 backend performance

Measured `42e918baec98e52dd1c54dca7a403805d4b6403a` on AMD EPYC 9V74 80-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50920364835)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.01× |
| Stanford/Bubblesort | 1.07× |
| Stanford/FloatMM | 0.89× |
| Stanford/Puzzle | 0.96× |
| Stanford/Treesort | 0.97× |

The badge gives the geometric mean of the per-program CPU speedups.
