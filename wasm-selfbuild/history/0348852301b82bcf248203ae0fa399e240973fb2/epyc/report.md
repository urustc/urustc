# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 133.1 s | 855.7 s | 6.43× |
| Build the WASI compiler, elapsed | 74.0 s | 436.3 s | 5.90× |
| Rebuild with the WASI compiler, CPU | 194.6 s | 201.0 s | 1.042× |
| Rebuild with the WASI compiler, elapsed | 105.3 s | 108.3 s | 1.040× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 9V45 96-Core Processor. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/53267618561).
