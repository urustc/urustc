# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 259.7 s | 1763.0 s | 6.79× |
| Build the WASI compiler, elapsed | 138.1 s | 892.3 s | 6.46× |
| Rebuild with the WASI compiler, CPU | 423.7 s | 449.5 s | 1.059× |
| Rebuild with the WASI compiler, elapsed | 220.7 s | 233.3 s | 1.056× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: AMD EPYC 7763 64-Core Processor. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/51965126388).
