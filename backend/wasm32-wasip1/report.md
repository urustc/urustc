# WASI backend performance

Measured `d39ec895698d62a10bd96a3b712f0953f80f752b` on Intel(R) Xeon(R) 6975P-C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50993737526)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.88× |
| Stanford/FloatMM | 1.74× |
| Stanford/Puzzle | 0.88× |
| Stanford/Treesort | 0.98× |

The badge gives the geometric mean of the per-program CPU speedups.
