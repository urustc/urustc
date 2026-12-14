# WASI backend performance

Measured `e5c829ec2633a8d11e0d06f15dc9d976db18b9c1` on AMD EPYC 7763 64-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/49200625083)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.96× |
| Stanford/FloatMM | 2.12× |
| Stanford/Puzzle | 1.02× |
| Stanford/Treesort | 0.99× |

The badge gives the geometric mean of the per-program CPU speedups.
