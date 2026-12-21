# WASI backend performance

Measured `67c4f755bdfafb2123ecdc66548685c944a38ce4` on AMD EPYC 9V45 96-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50806026466)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.01× |
| Stanford/Bubblesort | 0.72× |
| Stanford/FloatMM | 1.86× |
| Stanford/Puzzle | 0.90× |
| Stanford/Treesort | 1.01× |

The badge gives the geometric mean of the per-program CPU speedups.
