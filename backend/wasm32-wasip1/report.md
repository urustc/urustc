# WASI backend performance

Measured `f66f2a25a0f239d3be4e85bf7c66a3b4530133f1` on AMD EPYC 9V45 96-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50464197108)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.93× |
| Stanford/FloatMM | 1.90× |
| Stanford/Puzzle | 0.98× |
| Stanford/Treesort | 1.01× |

The badge gives the geometric mean of the per-program CPU speedups.
