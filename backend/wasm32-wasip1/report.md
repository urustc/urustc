# WASI backend performance

Measured `069122bb3d491f470a833522feeac5bc5af0d313` on Intel(R) Xeon(R) 6975P-C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/49475905390)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.97× |
| Stanford/FloatMM | 1.63× |
| Stanford/Puzzle | 0.86× |
| Stanford/Treesort | 0.99× |

The badge gives the geometric mean of the per-program CPU speedups.
