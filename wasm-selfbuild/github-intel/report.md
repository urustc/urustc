# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 109.7 s | 562.9 s | 5.13× |
| Build the WASI compiler, elapsed | 62.3 s | 290.2 s | 4.66× |
| Rebuild with the WASI compiler, CPU | 162.6 s | 170.0 s | 1.046× |
| Rebuild with the WASI compiler, elapsed | 89.4 s | 93.0 s | 1.044× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: Intel(R) Xeon(R) 6975P-C. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/50994538316).
