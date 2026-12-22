# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 109.9 s | 565.6 s | 5.15× |
| Build the WASI compiler, elapsed | 62.4 s | 291.3 s | 4.67× |
| Rebuild with the WASI compiler, CPU | 166.5 s | 172.7 s | 1.035× |
| Rebuild with the WASI compiler, elapsed | 91.3 s | 94.6 s | 1.031× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: Intel(R) Xeon(R) 6975P-C. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/50959888631).
