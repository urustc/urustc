# WASI compiler self-build

cppgm and Clang each build `cppgm` for WASI. Both WASI compilers then rebuild `cppgm` from the same 547 sources in one pinned engine. Speedup is Clang time / cppgm time; higher is better.

| Measurement | cppgm | Clang | Speedup |
|---|---:|---:|---:|
| Build the WASI compiler, CPU | 111.9 s | 581.3 s | 5.19× |
| Build the WASI compiler, elapsed | 63.4 s | 299.4 s | 4.72× |
| Rebuild with the WASI compiler, CPU | 166.4 s | 174.1 s | 1.042× |
| Rebuild with the WASI compiler, elapsed | 91.3 s | 95.4 s | 1.042× |

The build is one observation. The rebuild is the median of 3 paired ABBA blocks.

CPU: Intel(R) Xeon(R) 6975P-C. [Raw CI observations](https://github.com/urustc/urustc/actions/runs/50957530582).
