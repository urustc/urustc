# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 111.7 s | 581.2 s | 5.20× |
| Build the WASI compiler, elapsed | 63.2 s | 299.4 s | 4.74× |
| Rebuild with the WASI compiler, CPU | 167.7 s | 174.2 s | 1.039× |
| Rebuild with the WASI compiler, elapsed | 91.8 s | 95.0 s | 1.035× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: Intel(R) Xeon(R) 6975P-C. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/51878710923).
