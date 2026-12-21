# WASI backend performance

Measured `f854074f08eac9fdf9ad7473b6989694245accc1` on Intel(R) Xeon(R) 6973P-C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50729114862)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.02× |
| Stanford/Bubblesort | 0.91× |
| Stanford/FloatMM | 1.56× |
| Stanford/Puzzle | 0.89× |
| Stanford/Treesort | 1.08× |

The badge gives the geometric mean of the per-program CPU speedups.
