# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 219.8 s | 1223.8 s | 5.57× |
| Build the WASI compiler, elapsed | 118.0 s | 621.5 s | 5.27× |
| Rebuild with the WASI compiler, CPU | 323.4 s | 335.7 s | 1.039× |
| Rebuild with the WASI compiler, elapsed | 170.4 s | 176.3 s | 1.036× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: INTEL(R) XEON(R) PLATINUM 8573C. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/50676103268).
