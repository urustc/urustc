# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 109.2 s | 570.2 s | 5.22× |
| Build the WASI compiler, elapsed | 62.3 s | 293.6 s | 4.71× |
| Rebuild with the WASI compiler, CPU | 168.9 s | 174.3 s | 1.032× |
| Rebuild with the WASI compiler, elapsed | 92.7 s | 95.5 s | 1.030× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: Intel(R) Xeon(R) 6975P-C. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/49231396938).
