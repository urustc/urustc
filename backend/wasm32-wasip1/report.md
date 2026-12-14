# WASI backend performance

Measured `3b71d8107985c128f1ca293f179417a0be0dde18` on Intel(R) Xeon(R) 6975P-C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/49231396938)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.87× |
| Stanford/FloatMM | 1.68× |
| Stanford/Puzzle | 0.93× |
| Stanford/Treesort | 0.97× |

The badge gives the geometric mean of the per-program CPU speedups.
