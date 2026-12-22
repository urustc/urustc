# x86-64 backend performance

Measured `789542cbbe959ac1a83c9a3ae189fbc13360f4cd` on AMD EPYC 9V74 80-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50959888631)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.01× |
| Stanford/Bubblesort | 1.04× |
| Stanford/FloatMM | 0.91× |
| Stanford/Puzzle | 0.98× |
| Stanford/Treesort | 0.99× |

The badge gives the geometric mean of the per-program CPU speedups.
