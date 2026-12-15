# x86-64 backend performance

Measured `78fa4725f9475ce43cbd307f43c1eb7885dc605e` on Intel(R) Xeon(R) 6975P-C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/49605817601)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.97× |
| Stanford/FloatMM | 0.81× |
| Stanford/Puzzle | 0.99× |
| Stanford/Treesort | 1.05× |

The badge gives the geometric mean of the per-program CPU speedups.
