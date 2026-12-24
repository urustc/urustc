# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 224.0 s | 1343.5 s | 6.00× |
| Build the WASI compiler, elapsed | 120.1 s | 681.4 s | 5.67× |
| Rebuild with the WASI compiler, CPU | 341.9 s | 356.0 s | 1.043× |
| Rebuild with the WASI compiler, elapsed | 179.3 s | 186.6 s | 1.042× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/51600828495).
