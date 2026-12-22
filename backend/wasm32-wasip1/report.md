# WASI backend performance

Measured `42e918baec98e52dd1c54dca7a403805d4b6403a` on Intel(R) Xeon(R) 6973P-C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50920364835)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.84× |
| Stanford/FloatMM | 1.68× |
| Stanford/Puzzle | 0.87× |
| Stanford/Treesort | 1.02× |

The badge gives the geometric mean of the per-program CPU speedups.
