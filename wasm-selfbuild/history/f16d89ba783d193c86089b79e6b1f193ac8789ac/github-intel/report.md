# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 102.1 s | 553.9 s | 5.43× |
| Build the WASI compiler, elapsed | 58.8 s | 285.6 s | 4.86× |
| Rebuild with the WASI compiler, CPU | 162.0 s | 167.9 s | 1.037× |
| Rebuild with the WASI compiler, elapsed | 89.0 s | 92.3 s | 1.038× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: Intel(R) Xeon(R) 6975P-C. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/50687365954).
