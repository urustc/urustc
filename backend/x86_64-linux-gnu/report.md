# x86-64 backend performance

Measured `18b59250a409f95841f5ea0e9d02cf73e816c902` on AMD EPYC 7763 64-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/51864155069)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 1.12× |
| Stanford/FloatMM | 1.11× |
| Stanford/Puzzle | 1.09× |
| Stanford/Treesort | 1.00× |

The badge gives the geometric mean of the per-program CPU speedups.
