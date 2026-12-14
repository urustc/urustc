# WASI backend performance

Measured `26f129f529b348e49fb2c043e5f3a44e54d48725` on AMD EPYC 9V45 96-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/49204635767)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 0.99× |
| Stanford/Bubblesort | 0.98× |
| Stanford/FloatMM | 1.86× |
| Stanford/Puzzle | 1.00× |
| Stanford/Treesort | 1.01× |

The badge gives the geometric mean of the per-program CPU speedups.
