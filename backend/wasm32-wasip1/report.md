# WASI backend performance

Measured `eba5024796d0ba2458b90cb8ed653b9713fa8771` on Intel(R) Xeon(R) 6975P-C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/51600828495)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.94× |
| Stanford/FloatMM | 1.71× |
| Stanford/Puzzle | 0.88× |
| Stanford/Treesort | 1.06× |

The badge gives the geometric mean of the per-program CPU speedups.
