# WASI backend performance

Measured `f16d89ba783d193c86089b79e6b1f193ac8789ac` on Intel(R) Xeon(R) 6975P-C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50687365954)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.87× |
| Stanford/FloatMM | 1.77× |
| Stanford/Puzzle | 0.88× |
| Stanford/Treesort | 1.09× |

The badge gives the geometric mean of the per-program CPU speedups.
