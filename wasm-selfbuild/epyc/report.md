# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 192.6 s | 1201.4 s | 6.24× |
| Build the WASI compiler, elapsed | 104.2 s | 610.3 s | 5.86× |
| Rebuild with the WASI compiler, CPU | 291.0 s | 303.8 s | 1.044× |
| Rebuild with the WASI compiler, elapsed | 153.7 s | 160.4 s | 1.044× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 9V74 80-Core Processor. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/50729114862).
