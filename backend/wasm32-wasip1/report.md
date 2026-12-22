# WASI backend performance

Measured `866b2b7490585209e7a90994c5bd490d932d2e72` on AMD EPYC 9V45 96-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/51164782021)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.02× |
| Stanford/Bubblesort | 0.95× |
| Stanford/FloatMM | 1.87× |
| Stanford/Puzzle | 1.04× |
| Stanford/Treesort | 0.98× |

The badge gives the geometric mean of the per-program CPU speedups.
