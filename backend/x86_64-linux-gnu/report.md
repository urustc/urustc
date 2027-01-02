# x86-64 backend performance

Measured `2929052809dd249474aef091b7b8956edd5c3ac0` on AMD EPYC 9V45 96-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/53255742887)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.18× |
| Stanford/Bubblesort | 1.07× |
| Stanford/FloatMM | 0.99× |
| Stanford/Puzzle | 1.05× |
| Stanford/Treesort | 1.02× |

The badge gives the geometric mean of the per-program CPU speedups.
