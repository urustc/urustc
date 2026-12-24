# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 174.3 s | 1011.6 s | 5.80× |
| Build the WASI compiler, elapsed | 94.9 s | 514.6 s | 5.42× |
| Rebuild with the WASI compiler, CPU | 268.1 s | 277.9 s | 1.038× |
| Rebuild with the WASI compiler, elapsed | 142.2 s | 147.3 s | 1.035× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: INTEL(R) XEON(R) PLATINUM 8573C. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/51576787642).
