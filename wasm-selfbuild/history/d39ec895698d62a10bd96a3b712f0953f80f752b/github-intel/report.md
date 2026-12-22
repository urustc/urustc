# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 110.4 s | 581.0 s | 5.26× |
| Build the WASI compiler, elapsed | 62.7 s | 299.3 s | 4.77× |
| Rebuild with the WASI compiler, CPU | 168.8 s | 175.4 s | 1.038× |
| Rebuild with the WASI compiler, elapsed | 92.5 s | 95.8 s | 1.034× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: Intel(R) Xeon(R) 6975P-C. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/50993737526).
