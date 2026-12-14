# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 193.9 s | 1074.5 s | 5.54× |
| Build the WASI compiler, elapsed | 104.9 s | 546.7 s | 5.21× |
| Rebuild with the WASI compiler, CPU | 280.6 s | 289.6 s | 1.027× |
| Rebuild with the WASI compiler, elapsed | 148.6 s | 153.4 s | 1.030× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: INTEL(R) XEON(R) PLATINUM 8573C. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/49243284047).
