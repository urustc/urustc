# x86-64 backend performance

Measured `0348852301b82bcf248203ae0fa399e240973fb2` on INTEL(R) XEON(R) PLATINUM 8573C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/53267618561)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 0.98× |
| Stanford/Bubblesort | 1.24× |
| Stanford/FloatMM | 0.99× |
| Stanford/Puzzle | 0.83× |
| Stanford/Treesort | 1.04× |

The badge gives the geometric mean of the per-program CPU speedups.
