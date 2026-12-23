# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 142.5 s | 896.6 s | 6.29× |
| Build the WASI compiler, elapsed | 78.6 s | 457.0 s | 5.82× |
| Rebuild with the WASI compiler, CPU | 209.2 s | 220.2 s | 1.046× |
| Rebuild with the WASI compiler, elapsed | 112.5 s | 118.2 s | 1.041× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 9V45 96-Core Processor. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/51314049146).
