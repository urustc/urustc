# WASI backend performance

Measured `f5550e724633a4955336fdbf60f1b9ceed27fc5e` on AMD EPYC 7763 64-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50676103268)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.80× |
| Stanford/FloatMM | 1.93× |
| Stanford/Puzzle | 1.03× |
| Stanford/Treesort | 1.05× |

The badge gives the geometric mean of the per-program CPU speedups.
