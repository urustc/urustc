# x86-64 backend performance

Measured `26ca4594d6efae92be6e21481565455eae8d265a` on AMD EPYC 7763 64-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50725813871)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 1.13× |
| Stanford/FloatMM | 0.93× |
| Stanford/Puzzle | 1.07× |
| Stanford/Treesort | 1.00× |

The badge gives the geometric mean of the per-program CPU speedups.
