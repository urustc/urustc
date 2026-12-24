# WASI backend performance

Measured `2e7dce15e3a4d46179119d5de6fefdd3a8e6dd1f` on Intel(R) Xeon(R) 6973P-C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/51576787642)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.01× |
| Stanford/Bubblesort | 0.85× |
| Stanford/FloatMM | 1.64× |
| Stanford/Puzzle | 0.92× |
| Stanford/Treesort | 1.02× |

The badge gives the geometric mean of the per-program CPU speedups.
