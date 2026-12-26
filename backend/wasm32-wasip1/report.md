# WASI backend performance

Measured `86c82ad8d7b26c118e57cb88064a9fee371e9a58` on Intel(R) Xeon(R) 6975P-C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/51958269902)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.95× |
| Stanford/FloatMM | 1.71× |
| Stanford/Puzzle | 0.89× |
| Stanford/Treesort | 1.00× |

The badge gives the geometric mean of the per-program CPU speedups.
