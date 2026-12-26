# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 41.141s | 3.466× | 3.763× | 2.306s | 1.100× | 0.947× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 125.947s | 5.551× | 5.130× | 0.171s | 1.112× | 1.105× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 104.706s | 5.635× | 4.042× | 2.001s | 0.999× | 1.003× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 7.042s | 3.077× | 3.236× | 0.053s | 1.018× | 0.893× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 51.420s | 2.868× | 3.290× | 0.249s | 1.071× | 0.970× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 60.499s | 6.986× | 4.703× | 1.912s | 0.943× | 1.072× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 36.192s | 5.744× | 3.638× | 0.250s | 1.054× | 1.045× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 12.224s | 2.560× | 2.976× | 0.012s | 1.028× | 1.010× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 8.074s | 3.070× | 3.105× | 0.049s | 1.037× | 0.932× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 11.454s | 3.168× | 3.168× | 0.044s | 1.059× | 0.962× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 29.067s | 3.027× | 3.439× | 0.193s | 1.008× | 0.935× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 12.630s | 4.036× | 4.126× | 0.009s | 1.056× | 0.969× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 28.266s | 5.707× | 4.632× | 0.084s | 0.971× | 0.903× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 29.874s | 3.318× | 5.679× | 0.226s | 1.031× | 0.986× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 14.263s | 3.825× | 3.467× | 0.134s | 1.014× | 0.964× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 33.065s | 3.182× | 4.306× | 0.070s | 1.016× | 0.906× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 60.438s | 5.167× | 4.227× | 0.113s | 1.094× | 0.911× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.030× | 1.030×, 1.030× | 1.007× |
| clang | 1.043× | 1.041×, 1.044× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/51878710923)
