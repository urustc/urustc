# WASI backend performance

Measured `78fa4725f9475ce43cbd307f43c1eb7885dc605e` on AMD EPYC 9V45 96-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/49605817601)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 0.99× |
| Stanford/Bubblesort | 0.61× |
| Stanford/FloatMM | 2.03× |
| Stanford/Puzzle | 1.08× |
| Stanford/Treesort | 0.98× |

The badge gives the geometric mean of the per-program CPU speedups.
