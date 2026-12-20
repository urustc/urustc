# x86-64 backend performance

Measured `d108bbbd621fc5c84179950cbcf1fe19645076b3` on Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50647166146)

### Portable public benchmarks on x86_64-linux-gnu

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.02× |
| Stanford/Bubblesort | 1.17× |
| Stanford/FloatMM | 0.99× |
| Stanford/Puzzle | 0.94× |
| Stanford/Treesort | 1.01× |

The badge gives the geometric mean of the per-program CPU speedups.
