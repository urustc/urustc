# x86-64 backend performance

Measured `eba5024796d0ba2458b90cb8ed653b9713fa8771` on Intel(R) Xeon(R) 6973P-C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/51600828495)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 0.97× |
| Stanford/Bubblesort | 1.21× |
| Stanford/FloatMM | 1.02× |
| Stanford/Puzzle | 0.95× |
| Stanford/Treesort | 0.93× |

The badge gives the geometric mean of the per-program CPU speedups.
