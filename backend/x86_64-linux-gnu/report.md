# x86-64 backend performance

Measured `af0499db322ce6ed4f8746ae337c0563a44952c1` on INTEL(R) XEON(R) PLATINUM 8573C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50497786039)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 1.04× |
| Stanford/FloatMM | 0.78× |
| Stanford/Puzzle | 0.87× |
| Stanford/Treesort | 1.04× |

The badge gives the geometric mean of the per-program CPU speedups.
