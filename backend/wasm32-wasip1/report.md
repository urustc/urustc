# WASI backend performance

Measured `8d12bb4bffa0ecdd3acc0da5530e137e13074587` on AMD EPYC 9V74 80-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/49327233373)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.90× |
| Stanford/FloatMM | 2.14× |
| Stanford/Puzzle | 1.02× |
| Stanford/Treesort | 1.03× |

The badge gives the geometric mean of the per-program CPU speedups.
