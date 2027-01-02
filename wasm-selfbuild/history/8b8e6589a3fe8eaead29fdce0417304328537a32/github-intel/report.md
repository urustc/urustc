# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 152.1 s | 891.8 s | 5.86× |
| Build the WASI compiler, elapsed | 83.7 s | 454.9 s | 5.43× |
| Rebuild with the WASI compiler, CPU | 216.1 s | 226.0 s | 1.044× |
| Rebuild with the WASI compiler, elapsed | 116.1 s | 120.7 s | 1.040× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: Intel(R) Xeon(R) 6973P-C. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/53243962393).
