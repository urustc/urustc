# x86-64 backend performance

Measured `6a48f5910f0da77a36c26d3ed7281330942deaf7` on Intel(R) Xeon(R) 6973P-C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50585718305)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 1.20× |
| Stanford/FloatMM | 0.79× |
| Stanford/Puzzle | 0.95× |
| Stanford/Treesort | 0.93× |

The badge gives the geometric mean of the per-program CPU speedups.
