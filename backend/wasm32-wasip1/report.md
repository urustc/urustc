# WASI backend performance

Measured `e0587e98bfd0134f26d4345c32466593186ebf33` on AMD EPYC 9V74 80-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/51314049146)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.76× |
| Stanford/FloatMM | 2.19× |
| Stanford/Puzzle | 1.07× |
| Stanford/Treesort | 1.11× |

The badge gives the geometric mean of the per-program CPU speedups.
