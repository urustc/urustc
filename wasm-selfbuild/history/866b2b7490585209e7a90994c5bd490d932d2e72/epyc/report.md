# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 197.2 s | 1180.7 s | 5.99× |
| Build the WASI compiler, elapsed | 106.6 s | 599.6 s | 5.63× |
| Rebuild with the WASI compiler, CPU | 294.2 s | 308.6 s | 1.046× |
| Rebuild with the WASI compiler, elapsed | 155.4 s | 162.4 s | 1.042× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 9V74 80-Core Processor. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/51164782021).
