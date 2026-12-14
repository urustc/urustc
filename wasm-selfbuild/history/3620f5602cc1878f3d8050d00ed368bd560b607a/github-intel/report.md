# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 106.3 s | 563.1 s | 5.30× |
| Build the WASI compiler, elapsed | 60.9 s | 289.7 s | 4.76× |
| Rebuild with the WASI compiler, CPU | 166.0 s | 171.4 s | 1.030× |
| Rebuild with the WASI compiler, elapsed | 91.2 s | 93.7 s | 1.029× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: Intel(R) Xeon(R) 6975P-C. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/49331661399).
