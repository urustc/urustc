# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 65.252s | 3.110× | 3.661× | 3.316s | 1.123× | 0.968× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 198.952s | 4.796× | 4.937× | 0.300s | 1.043× | 1.043× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 138.422s | 5.704× | 4.459× | 2.639s | 0.978× | 0.975× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 11.028s | 2.814× | 3.410× | 0.083s | 1.015× | 1.019× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 81.046s | 2.626× | 3.355× | 0.396s | 1.042× | 1.037× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 84.264s | 6.586× | 5.078× | 2.857s | 0.923× | 1.144× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 55.343s | 5.259× | 3.778× | 0.403s | 1.048× | 1.114× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 19.930s | 2.342× | 3.048× | 0.018s | 1.015× | 1.119× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 12.673s | 2.835× | 3.319× | 0.079s | 0.997× | 1.007× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 18.146s | 2.868× | 3.247× | 0.083s | 1.031× | 1.070× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 46.575s | 2.789× | 3.619× | 0.328s | 0.956× | 0.931× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 18.787s | 3.798× | 4.180× | 0.016s | 1.008× | 1.012× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 43.158s | 5.254× | 4.657× | 0.163s | 0.985× | 0.988× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 48.325s | 3.147× | 6.197× | 0.364s | 1.020× | 1.049× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 21.881s | 3.568× | 3.697× | 0.179s | 1.054× | 1.025× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 49.973s | 3.003× | 4.661× | 0.110s | 1.015× | 1.013× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 86.376s | 4.804× | 4.434× | 0.187s | 1.120× | 1.005× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.032× | 1.034×, 1.030× | 1.001× |
| clang | 1.009× | 1.006×, 1.013× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/51576787642)
