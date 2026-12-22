# x86-64 backend performance

Measured `9477c250686d63e227c28dac29b68090e76582a0` on AMD EPYC 9V74 80-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50994538316)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 0.98× |
| Stanford/Bubblesort | 1.05× |
| Stanford/FloatMM | 0.89× |
| Stanford/Puzzle | 0.97× |
| Stanford/Treesort | 0.96× |

The badge gives the geometric mean of the per-program CPU speedups.
