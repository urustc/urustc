# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 186.3 s | 1166.7 s | 6.26× |
| Build the WASI compiler, elapsed | 100.7 s | 592.8 s | 5.89× |
| Rebuild with the WASI compiler, CPU | 284.3 s | 299.2 s | 1.054× |
| Rebuild with the WASI compiler, elapsed | 150.6 s | 157.9 s | 1.051× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 9V74 80-Core Processor. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/50595318597).
