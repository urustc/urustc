# WASI backend performance

Measured `5c372eace30c7aad67cdea0da93715c9bc7e1526` on Intel(R) Xeon(R) 6975P-C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/53194760150)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.89× |
| Stanford/FloatMM | 1.79× |
| Stanford/Puzzle | 0.82× |
| Stanford/Treesort | 0.96× |

The badge gives the geometric mean of the per-program CPU speedups.
