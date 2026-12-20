# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 209.2 s | 1167.3 s | 5.58× |
| Build the WASI compiler, elapsed | 112.2 s | 592.9 s | 5.28× |
| Rebuild with the WASI compiler, CPU | 311.8 s | 324.3 s | 1.037× |
| Rebuild with the WASI compiler, elapsed | 164.3 s | 170.7 s | 1.037× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: INTEL(R) XEON(R) PLATINUM 8573C. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/50647166146).
