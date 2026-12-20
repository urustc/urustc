# WASI backend performance

Measured `001fa1df897a3652c297f031fffcb0b67cc8f60c` on Intel(R) Xeon(R) 6973P-C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50562709296)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.92× |
| Stanford/FloatMM | 1.68× |
| Stanford/Puzzle | 0.89× |
| Stanford/Treesort | 1.00× |

The badge gives the geometric mean of the per-program CPU speedups.
