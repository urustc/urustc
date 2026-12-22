# x86-64 backend performance

Measured `c3803b826e8be30ec5ad3727dcca95cb74699e07` on Intel(R) Xeon(R) 6975P-C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50957530582)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 1.21× |
| Stanford/FloatMM | 0.85× |
| Stanford/Puzzle | 0.95× |
| Stanford/Treesort | 0.93× |

The badge gives the geometric mean of the per-program CPU speedups.
