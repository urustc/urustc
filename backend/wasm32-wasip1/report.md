# WASI backend performance

Measured `0348852301b82bcf248203ae0fa399e240973fb2` on AMD EPYC 7763 64-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/53267618561)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.81× |
| Stanford/FloatMM | 2.06× |
| Stanford/Puzzle | 0.86× |
| Stanford/Treesort | 1.02× |

The badge gives the geometric mean of the per-program CPU speedups.
