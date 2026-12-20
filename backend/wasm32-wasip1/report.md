# WASI backend performance

Measured `d108bbbd621fc5c84179950cbcf1fe19645076b3` on AMD EPYC 7763 64-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50647166146)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.74× |
| Stanford/FloatMM | 2.07× |
| Stanford/Puzzle | 1.02× |
| Stanford/Treesort | 1.06× |

The badge gives the geometric mean of the per-program CPU speedups.
