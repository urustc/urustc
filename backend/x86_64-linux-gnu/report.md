# x86-64 backend performance

Measured `8b8e6589a3fe8eaead29fdce0417304328537a32` on AMD EPYC 7763 64-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/53243962393)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 1.14× |
| Stanford/FloatMM | 1.12× |
| Stanford/Puzzle | 1.11× |
| Stanford/Treesort | 1.00× |

The badge gives the geometric mean of the per-program CPU speedups.
