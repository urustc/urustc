# x86-64 backend performance

Measured `d39ec895698d62a10bd96a3b712f0953f80f752b` on INTEL(R) XEON(R) PLATINUM 8573C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50993737526)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 1.24× |
| Stanford/FloatMM | 0.78× |
| Stanford/Puzzle | 0.84× |
| Stanford/Treesort | 0.94× |

The badge gives the geometric mean of the per-program CPU speedups.
