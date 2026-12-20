# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 187.3 s | 1163.3 s | 6.21× |
| Build the WASI compiler, elapsed | 101.7 s | 590.5 s | 5.81× |
| Rebuild with the WASI compiler, CPU | 290.2 s | 303.3 s | 1.044× |
| Rebuild with the WASI compiler, elapsed | 153.5 s | 159.9 s | 1.042× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 9V74 80-Core Processor. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/50562709296).
