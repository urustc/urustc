# x86-64 backend performance

Measured `5c372eace30c7aad67cdea0da93715c9bc7e1526` on AMD EPYC 9V45 96-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/53194760150)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.16× |
| Stanford/Bubblesort | 1.06× |
| Stanford/FloatMM | 0.98× |
| Stanford/Puzzle | 1.10× |
| Stanford/Treesort | 1.02× |

The badge gives the geometric mean of the per-program CPU speedups.
