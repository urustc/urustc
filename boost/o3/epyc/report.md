# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 72.337s | 3.117× | 3.886× | 3.226s | 1.099× | 0.953× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 202.763s | 5.124× | 5.695× | 0.301s | 1.041× | 1.003× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 146.875s | 5.845× | 4.783× | 2.530s | 0.981× | 1.021× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 12.371s | 2.798× | 3.630× | 0.086s | 1.000× | 1.018× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 91.033s | 2.588× | 3.548× | 0.406s | 1.049× | 1.021× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 90.775s | 6.605× | 5.459× | 3.234s | 0.808× | 1.155× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 62.167s | 5.108× | 3.998× | 0.405s | 1.057× | 1.136× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 22.205s | 2.339× | 3.268× | 0.018s | 1.159× | 1.199× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 14.325s | 2.820× | 3.515× | 0.080s | 1.010× | 1.035× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 20.125s | 2.864× | 3.464× | 0.085s | 1.028× | 1.012× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 52.604s | 2.749× | 3.931× | 0.330s | 0.984× | 0.955× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 20.598s | 3.672× | 4.291× | 0.015s | 1.098× | 1.021× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 48.172s | 5.051× | 4.846× | 0.169s | 0.946× | 0.973× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 53.504s | 3.284× | 6.692× | 0.368s | 1.014× | 1.046× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 24.361s | 3.559× | 4.011× | 0.189s | 1.010× | 1.019× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 56.453s | 2.921× | 4.863× | 0.111s | 1.027× | 1.017× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 95.908s | 4.733× | 4.620× | 0.195s | 1.122× | 1.005× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.022× | 1.020×, 1.023× | 0.994× |
| clang | 1.016× | 1.018×, 1.014× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/50562709296)
