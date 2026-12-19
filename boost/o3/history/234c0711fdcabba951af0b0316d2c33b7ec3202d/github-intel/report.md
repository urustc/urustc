# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 41.678s | 3.327× | 3.620× | 2.187s | 1.159× | 0.984× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 113.856s | 6.081× | 5.598× | 0.180s | 1.079× | 1.052× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 93.181s | 6.238× | 4.586× | 2.078s | 0.961× | 0.968× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 7.058s | 3.014× | 3.177× | 0.054s | 0.986× | 0.842× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 51.689s | 2.783× | 3.200× | 0.258s | 0.995× | 0.912× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 56.412s | 7.247× | 5.015× | 1.968s | 0.882× | 1.118× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 35.730s | 5.756× | 3.667× | 0.250s | 1.066× | 1.119× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 11.845s | 2.629× | 3.045× | 0.011s | 1.136× | 1.135× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 7.795s | 3.155× | 3.253× | 0.048s | 1.081× | 1.080× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 11.133s | 3.277× | 3.290× | 0.045s | 1.099× | 1.032× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 27.898s | 3.155× | 3.638× | 0.188s | 1.075× | 1.057× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 12.061s | 4.227× | 4.276× | 0.009s | 1.168× | 1.073× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 27.488s | 5.905× | 4.888× | 0.082s | 1.062× | 1.005× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 27.551s | 3.625× | 6.228× | 0.213s | 1.130× | 1.173× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 13.857s | 3.898× | 3.625× | 0.133s | 1.025× | 1.069× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 32.134s | 3.232× | 4.578× | 0.069s | 1.057× | 1.083× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 57.248s | 5.342× | 4.551× | 0.108s | 1.137× | 1.050× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.044× | 1.048×, 1.040× | 1.008× |
| clang | 1.049× | 1.045×, 1.053× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/50502673873)
