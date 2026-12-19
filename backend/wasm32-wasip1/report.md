# WASI backend performance

Measured `234c0711fdcabba951af0b0316d2c33b7ec3202d` on INTEL(R) XEON(R) PLATINUM 8573C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/50502673873)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.96× |
| Stanford/FloatMM | 1.69× |
| Stanford/Puzzle | 1.02× |
| Stanford/Treesort | 1.09× |

The badge gives the geometric mean of the per-program CPU speedups.
