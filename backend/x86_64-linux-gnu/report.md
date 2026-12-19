# x86-64 backend performance

Measured `234c0711fdcabba951af0b0316d2c33b7ec3202d` on AMD EPYC 7763 64-Core Processor. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50502673873)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.07× |
| Stanford/Bubblesort | 0.94× |
| Stanford/FloatMM | 0.92× |
| Stanford/Puzzle | 1.12× |
| Stanford/Treesort | 1.01× |

The badge gives the geometric mean of the per-program CPU speedups.
