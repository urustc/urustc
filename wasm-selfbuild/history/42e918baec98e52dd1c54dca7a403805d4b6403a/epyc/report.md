# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 192.6 s | 1141.8 s | 5.93× |
| Build the WASI compiler, elapsed | 104.2 s | 579.9 s | 5.56× |
| Rebuild with the WASI compiler, CPU | 281.6 s | 301.0 s | 1.062× |
| Rebuild with the WASI compiler, elapsed | 149.2 s | 158.8 s | 1.057× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 9V74 80-Core Processor. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/50920364835).
