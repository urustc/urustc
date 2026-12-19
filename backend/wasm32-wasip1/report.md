# WASI backend performance

Measured `af0499db322ce6ed4f8746ae337c0563a44952c1` on Intel(R) Xeon(R) 6975P-C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50497786039)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.86× |
| Stanford/FloatMM | 1.70× |
| Stanford/Puzzle | 0.89× |
| Stanford/Treesort | 1.00× |

The badge gives the geometric mean of the per-program CPU speedups.
