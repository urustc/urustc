# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 263.1 s | 1753.3 s | 6.66× |
| Build the WASI compiler, elapsed | 139.6 s | 887.2 s | 6.36× |
| Rebuild with the WASI compiler, CPU | 421.5 s | 447.1 s | 1.061× |
| Rebuild with the WASI compiler, elapsed | 219.2 s | 232.2 s | 1.059× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 7763 64-Core Processor. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/50725813871).
