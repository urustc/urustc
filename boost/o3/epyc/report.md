# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 69.593s | 3.060× | 3.939× | 3.244s | 1.085× | 0.942× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 205.041s | 4.838× | 5.455× | 0.275s | 1.063× | 1.073× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 141.286s | 5.833× | 4.796× | 2.543s | 0.976× | 1.014× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 11.975s | 2.769× | 3.692× | 0.078s | 1.038× | 1.039× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 88.046s | 2.603× | 3.590× | 0.388s | 1.041× | 1.008× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 90.629s | 6.317× | 5.205× | 3.123s | 0.877× | 1.136× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 60.597s | 5.064× | 3.983× | 0.391s | 1.016× | 1.083× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 21.279s | 2.350× | 3.326× | 0.017s | 1.051× | 1.102× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 14.055s | 2.747× | 3.515× | 0.077s | 0.987× | 0.998× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 19.189s | 2.895× | 3.497× | 0.080s | 1.031× | 1.058× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 50.299s | 2.800× | 3.998× | 0.312s | 0.985× | 0.954× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 19.622s | 3.720× | 4.390× | 0.015s | 1.032× | 1.013× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 45.863s | 5.050× | 4.951× | 0.167s | 0.948× | 0.934× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 53.412s | 3.175× | 6.577× | 0.340s | 1.046× | 1.080× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 23.742s | 3.502× | 4.018× | 0.175s | 1.036× | 1.013× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 54.455s | 2.931× | 4.866× | 0.101s | 1.036× | 1.037× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 91.501s | 4.746× | 4.670× | 0.188s | 1.121× | 0.989× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.031× | 1.032×, 1.029× | 1.002× |
| clang | 1.024× | 1.024×, 1.024× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/51600828495)
