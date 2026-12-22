# WASI backend performance

Measured `c3803b826e8be30ec5ad3727dcca95cb74699e07` on AMD EPYC 7763 64-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50957530582)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.79× |
| Stanford/FloatMM | 2.10× |
| Stanford/Puzzle | 1.00× |
| Stanford/Treesort | 1.05× |

The badge gives the geometric mean of the per-program CPU speedups.
