# WASI backend performance

Measured `6a48f5910f0da77a36c26d3ed7281330942deaf7` on Intel(R) Xeon(R) 6975P-C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50585718305)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.89× |
| Stanford/FloatMM | 1.74× |
| Stanford/Puzzle | 0.89× |
| Stanford/Treesort | 1.01× |

The badge gives the geometric mean of the per-program CPU speedups.
