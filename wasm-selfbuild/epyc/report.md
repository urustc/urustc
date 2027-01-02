# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 193.0 s | 1170.8 s | 6.07× |
| Build the WASI compiler, elapsed | 104.1 s | 594.9 s | 5.71× |
| Rebuild with the WASI compiler, CPU | 285.6 s | 303.2 s | 1.053× |
| Rebuild with the WASI compiler, elapsed | 151.0 s | 159.9 s | 1.051× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 9V74 80-Core Processor. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/53255742887).
