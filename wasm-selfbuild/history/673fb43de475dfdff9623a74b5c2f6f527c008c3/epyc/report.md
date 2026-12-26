# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 248.4 s | 1700.8 s | 6.85× |
| Build the WASI compiler, elapsed | 132.0 s | 860.5 s | 6.52× |
| Rebuild with the WASI compiler, CPU | 420.1 s | 438.0 s | 1.041× |
| Rebuild with the WASI compiler, elapsed | 218.7 s | 227.4 s | 1.038× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 7763 64-Core Processor. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/51842999843).
