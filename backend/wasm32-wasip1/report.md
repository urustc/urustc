# WASI backend performance

Measured `6d448031fa3a478a6fb0a0231d61e738939b31b7` on AMD EPYC 9V74 80-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50595318597)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.91× |
| Stanford/FloatMM | 2.26× |
| Stanford/Puzzle | 1.17× |
| Stanford/Treesort | 1.06× |

The badge gives the geometric mean of the per-program CPU speedups.
