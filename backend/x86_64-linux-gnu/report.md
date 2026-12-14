# x86-64 backend performance

Measured `3b71d8107985c128f1ca293f179417a0be0dde18` on AMD EPYC 9V45 96-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/49231396938)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.16× |
| Stanford/Bubblesort | 0.90× |
| Stanford/FloatMM | 0.76× |
| Stanford/Puzzle | 1.09× |
| Stanford/Treesort | 1.00× |

The badge gives the geometric mean of the per-program CPU speedups.
