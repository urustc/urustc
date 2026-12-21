# x86-64 backend performance

Measured `f16d89ba783d193c86089b79e6b1f193ac8789ac` on Intel(R) Xeon(R) 6975P-C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50687365954)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 1.20× |
| Stanford/FloatMM | 0.81× |
| Stanford/Puzzle | 0.95× |
| Stanford/Treesort | 0.92× |

The badge gives the geometric mean of the per-program CPU speedups.
