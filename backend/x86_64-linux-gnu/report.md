# x86-64 backend performance

Measured `67c4f755bdfafb2123ecdc66548685c944a38ce4` on AMD EPYC 9V74 80-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50806026466)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 1.05× |
| Stanford/FloatMM | 0.89× |
| Stanford/Puzzle | 0.97× |
| Stanford/Treesort | 0.89× |

The badge gives the geometric mean of the per-program CPU speedups.
