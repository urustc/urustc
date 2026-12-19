# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 102.0 s | 566.8 s | 5.56× |
| Build the WASI compiler, elapsed | 58.7 s | 292.1 s | 4.98× |
| Rebuild with the WASI compiler, CPU | 165.4 s | 170.3 s | 1.030× |
| Rebuild with the WASI compiler, elapsed | 90.7 s | 93.2 s | 1.029× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: Intel(R) Xeon(R) 6975P-C. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/50502673873).
