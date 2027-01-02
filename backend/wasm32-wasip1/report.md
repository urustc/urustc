# WASI backend performance

Measured `8b8e6589a3fe8eaead29fdce0417304328537a32` on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/53243962393)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.88× |
| Stanford/FloatMM | 2.44× |
| Stanford/Puzzle | 0.84× |
| Stanford/Treesort | 0.96× |

The badge gives the geometric mean of the per-program CPU speedups.
