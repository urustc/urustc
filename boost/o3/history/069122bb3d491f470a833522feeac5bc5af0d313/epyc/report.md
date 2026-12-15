# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 51.594s | 3.086× | 3.577× | 2.442s | 1.210× | 1.017× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 140.765s | 5.272× | 5.354× | 0.241s | 1.067× | 1.033× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 99.056s | 6.196× | 4.810× | 2.131s | 0.920× | 0.956× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 8.635s | 2.807× | 3.330× | 0.068s | 1.021× | 0.989× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 64.314s | 2.588× | 3.252× | 0.326s | 1.058× | 0.990× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 62.310s | 6.978× | 5.229× | 2.209s | 0.923× | 1.089× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 43.457s | 5.179× | 3.690× | 0.332s | 1.041× | 1.084× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 15.704s | 2.328× | 3.017× | 0.015s | 1.036× | 1.108× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 10.082s | 2.779× | 3.230× | 0.067s | 1.004× | 1.013× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 14.502s | 2.802× | 3.137× | 0.067s | 1.026× | 1.042× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 36.829s | 2.727× | 3.529× | 0.265s | 0.960× | 0.924× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 15.121s | 3.666× | 4.015× | 0.014s | 0.987× | 0.953× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 34.236s | 5.086× | 4.530× | 0.137s | 0.945× | 0.953× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 36.659s | 3.255× | 6.291× | 0.298s | 1.052× | 1.034× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 17.044s | 3.552× | 3.653× | 0.147s | 1.044× | 1.000× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 41.103s | 2.879× | 4.383× | 0.093s | 1.001× | 0.979× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 68.144s | 4.798× | 4.346× | 0.155s | 1.093× | 0.978× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.047× | 1.044×, 1.050× | 0.991× |
| clang | 1.021× | 1.021×, 1.020× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/49475905390)
