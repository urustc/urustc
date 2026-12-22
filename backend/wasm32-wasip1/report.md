# WASI backend performance

Measured `789542cbbe959ac1a83c9a3ae189fbc13360f4cd` on Intel(R) Xeon(R) 6975P-C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50959888631)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.88× |
| Stanford/FloatMM | 1.71× |
| Stanford/Puzzle | 0.90× |
| Stanford/Treesort | 0.99× |

The badge gives the geometric mean of the per-program CPU speedups.
