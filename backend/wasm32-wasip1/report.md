# WASI backend performance

Measured `0afb8a87699a9d1057489fc9a41bb4eb6d9b83c4` on AMD EPYC 7763 64-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/51878710923)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.77× |
| Stanford/FloatMM | 2.22× |
| Stanford/Puzzle | 1.05× |
| Stanford/Treesort | 0.99× |

The badge gives the geometric mean of the per-program CPU speedups.
