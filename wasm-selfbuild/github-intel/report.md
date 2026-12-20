# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 109.8 s | 568.0 s | 5.18× |
| Build the WASI compiler, elapsed | 62.3 s | 292.4 s | 4.70× |
| Rebuild with the WASI compiler, CPU | 165.9 s | 171.4 s | 1.032× |
| Rebuild with the WASI compiler, elapsed | 91.1 s | 93.7 s | 1.029× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: Intel(R) Xeon(R) 6975P-C. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/50585718305).
