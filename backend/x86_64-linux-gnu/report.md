# x86-64 backend performance

Measured `f66f2a25a0f239d3be4e85bf7c66a3b4530133f1` on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50464197108)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.02× |
| Stanford/Bubblesort | 1.00× |
| Stanford/FloatMM | 0.98× |
| Stanford/Puzzle | 0.94× |
| Stanford/Treesort | 1.07× |

The badge gives the geometric mean of the per-program CPU speedups.
