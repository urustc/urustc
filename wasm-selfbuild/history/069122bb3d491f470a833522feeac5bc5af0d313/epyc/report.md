# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 187.0 s | 1150.8 s | 6.15× |
| Build the WASI compiler, elapsed | 101.3 s | 584.6 s | 5.77× |
| Rebuild with the WASI compiler, CPU | 285.7 s | 300.6 s | 1.053× |
| Rebuild with the WASI compiler, elapsed | 151.2 s | 158.5 s | 1.049× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 9V74 80-Core Processor. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/49475905390).
