# WASI backend performance

Measured `2929052809dd249474aef091b7b8956edd5c3ac0` on INTEL(R) XEON(R) PLATINUM 8573C. [CI run and raw observations](https://github.com/urustc/urustc/actions/runs/53255742887)

### Portable public benchmarks on wasm32-wasip1

| Program | Runtime speedup vs Clang O3 |
| --- | ---: |
| Prolangs-C++/primes | 1.00× |
| Stanford/Bubblesort | 0.92× |
| Stanford/FloatMM | 1.78× |
| Stanford/Puzzle | 0.81× |
| Stanford/Treesort | 0.94× |

The badge gives the geometric mean of the per-program CPU speedups.
