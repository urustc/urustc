# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 144.4 s | 897.8 s | 6.22× |
| Build the WASI compiler, elapsed | 79.5 s | 458.0 s | 5.76× |
| Rebuild with the WASI compiler, CPU | 204.9 s | 217.3 s | 1.057× |
| Rebuild with the WASI compiler, elapsed | 110.2 s | 116.7 s | 1.054× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 9V45 96-Core Processor. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/50806026466).
