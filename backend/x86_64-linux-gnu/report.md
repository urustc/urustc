# x86-64 backend performance

Measured `2e7dce15e3a4d46179119d5de6fefdd3a8e6dd1f` on AMD EPYC 9V74 80-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/51576787642)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.01× |
| Stanford/Bubblesort | 1.06× |
| Stanford/FloatMM | 0.89× |
| Stanford/Puzzle | 0.97× |
| Stanford/Treesort | 0.98× |

The badge gives the geometric mean of the per-program CPU speedups.
