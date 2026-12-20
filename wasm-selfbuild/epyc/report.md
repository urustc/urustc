# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 188.8 s | 1161.3 s | 6.15× |
| Build the WASI compiler, elapsed | 102.2 s | 589.6 s | 5.77× |
| Rebuild with the WASI compiler, CPU | 287.9 s | 301.0 s | 1.054× |
| Rebuild with the WASI compiler, elapsed | 152.2 s | 158.8 s | 1.051× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 9V74 80-Core Processor. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/50567680370).
