# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 183.1 s | 1153.3 s | 6.30× |
| Build the WASI compiler, elapsed | 99.0 s | 585.7 s | 5.92× |
| Rebuild with the WASI compiler, CPU | 286.1 s | 297.6 s | 1.039× |
| Rebuild with the WASI compiler, elapsed | 151.1 s | 156.9 s | 1.036× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 9V74 80-Core Processor. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/53194760150).
