# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 69.234s | 3.107× | 3.979× | 3.044s | 1.172× | 1.009× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 188.398s | 5.323× | 6.003× | 0.278s | 1.072× | 1.112× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 128.596s | 6.488× | 5.327× | 2.920s | 0.855× | 0.885× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 11.625s | 2.877× | 3.784× | 0.080s | 1.032× | 1.090× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 86.990s | 2.642× | 3.648× | 0.384s | 1.062× | 1.058× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 84.610s | 6.936× | 5.680× | 3.162s | 0.905× | 1.085× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 59.549s | 5.233× | 4.081× | 0.385s | 1.080× | 1.159× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 21.155s | 2.388× | 3.375× | 0.018s | 1.015× | 1.122× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 13.426s | 2.937× | 3.698× | 0.078s | 1.037× | 1.036× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 19.459s | 2.883× | 3.497× | 0.084s | 1.017× | 1.043× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 50.162s | 2.835× | 4.011× | 0.326s | 0.959× | 0.940× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 19.537s | 3.768× | 4.398× | 0.015s | 1.045× | 1.036× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 45.708s | 5.298× | 4.969× | 0.168s | 0.972× | 0.968× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 51.623s | 3.344× | 6.793× | 0.348s | 1.049× | 1.081× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 23.262s | 3.623× | 4.122× | 0.181s | 1.049× | 1.036× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 55.305s | 2.931× | 4.849× | 0.104s | 1.062× | 1.051× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 90.434s | 4.895× | 4.791× | 0.190s | 1.139× | 1.011× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.043× | 1.049×, 1.037× | 0.998× |
| clang | 1.037× | 1.033×, 1.041× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/49605817601)
