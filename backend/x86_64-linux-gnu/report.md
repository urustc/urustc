# x86-64 backend performance

Measured `069122bb3d491f470a833522feeac5bc5af0d313` on AMD EPYC 9V74 80-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/49475905390)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.01× |
| Stanford/Bubblesort | 0.88× |
| Stanford/FloatMM | 0.87× |
| Stanford/Puzzle | 0.91× |
| Stanford/Treesort | 0.98× |

The badge gives the geometric mean of the per-program CPU speedups.
