# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 43.373s | 3.317× | 3.467× | 2.189s | 1.164× | 0.986× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 118.558s | 5.892× | 5.361× | 0.190s | 1.031× | 0.963× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 96.302s | 6.153× | 4.392× | 1.932s | 1.038× | 1.044× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 7.169s | 3.044× | 3.150× | 0.055s | 1.047× | 0.858× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 53.014s | 2.815× | 3.136× | 0.266s | 1.084× | 0.878× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 57.346s | 7.402× | 5.020× | 1.956s | 0.882× | 1.039× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 36.656s | 5.650× | 3.599× | 0.263s | 0.997× | 1.061× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 12.610s | 2.469× | 2.944× | 0.012s | 1.010× | 1.101× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 8.192s | 2.956× | 3.124× | 0.052s | 0.941× | 0.984× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 11.845s | 3.019× | 3.128× | 0.050s | 0.945× | 0.956× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 29.710s | 2.935× | 3.422× | 0.204s | 0.944× | 0.958× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 13.052s | 3.882× | 3.971× | 0.010s | 0.968× | 0.906× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 29.179s | 5.588× | 4.466× | 0.088s | 0.970× | 0.866× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 29.217s | 3.400× | 5.853× | 0.237s | 0.992× | 1.020× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 14.297s | 3.772× | 3.429× | 0.137s | 0.978× | 0.927× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 33.644s | 3.046× | 4.246× | 0.073s | 0.925× | 0.916× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 60.375s | 5.048× | 4.179× | 0.117s | 1.024× | 0.886× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.046× | 1.044×, 1.048× | 1.001× |
| clang | 1.053× | 1.050×, 1.055× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/49327233373)
