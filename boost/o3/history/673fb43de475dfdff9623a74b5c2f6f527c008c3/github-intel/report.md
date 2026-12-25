# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 61.678s | 3.345× | 3.657× | 3.052s | 1.086× | 0.934× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 184.609s | 5.253× | 5.045× | 0.225s | 1.068× | 1.034× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 141.125s | 5.758× | 4.228× | 2.222s | 0.981× | 1.038× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 10.391s | 3.042× | 3.329× | 0.065s | 1.030× | 1.005× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 76.498s | 2.794× | 3.329× | 0.316s | 1.033× | 1.004× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 83.992s | 6.747× | 4.807× | 2.951s | 0.839× | 0.980× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 53.069s | 5.583× | 3.696× | 0.323s | 1.031× | 1.081× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 18.725s | 2.511× | 3.018× | 0.015s | 1.049× | 1.136× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 12.045s | 3.038× | 3.246× | 0.063s | 1.015× | 1.023× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 17.098s | 3.099× | 3.293× | 0.063s | 1.024× | 0.992× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 43.735s | 3.020× | 3.649× | 0.262s | 1.007× | 1.006× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 17.844s | 3.924× | 4.130× | 0.012s | 1.072× | 1.039× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 41.087s | 5.461× | 4.756× | 0.116s | 0.943× | 0.936× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 45.956s | 3.416× | 5.920× | 0.288s | 1.043× | 1.029× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 20.992s | 3.839× | 3.640× | 0.162s | 1.019× | 1.010× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 47.707s | 3.194× | 4.585× | 0.086s | 1.024× | 0.982× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 84.536s | 5.069× | 4.333× | 0.154s | 1.118× | 0.967× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.015× | 1.020×, 1.011× | 1.002× |
| clang | 1.031× | 1.031×, 1.032× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/51842999843)
