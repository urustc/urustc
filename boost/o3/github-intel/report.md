# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 41.110s | 3.360× | 3.683× | 2.172s | 1.152× | 0.990× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 111.598s | 6.096× | 5.701× | 0.167s | 1.091× | 1.111× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 93.307s | 6.290× | 4.459× | 1.919s | 1.046× | 1.032× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 6.986s | 3.115× | 3.247× | 0.052s | 1.101× | 0.975× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 50.726s | 2.910× | 3.305× | 0.244s | 1.135× | 1.012× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 55.478s | 7.519× | 5.030× | 1.943s | 0.877× | 1.122× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 35.552s | 5.757× | 3.619× | 0.249s | 1.043× | 1.008× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 12.210s | 2.530× | 2.960× | 0.011s | 1.075× | 1.084× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 7.889s | 3.073× | 3.171× | 0.048s | 1.046× | 0.992× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 11.407s | 3.166× | 3.172× | 0.045s | 1.091× | 0.946× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 28.533s | 3.111× | 3.481× | 0.192s | 1.086× | 0.957× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 12.619s | 4.082× | 4.049× | 0.010s | 1.086× | 0.938× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 27.840s | 5.958× | 4.670× | 0.082s | 1.072× | 0.941× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 27.625s | 3.675× | 6.101× | 0.215s | 1.175× | 1.057× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 13.462s | 4.014× | 3.653× | 0.129s | 1.064× | 1.010× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 32.079s | 3.236× | 4.479× | 0.067s | 1.026× | 1.005× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 57.958s | 5.266× | 4.396× | 0.108s | 1.123× | 1.016× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.044× | 1.046×, 1.042× | 0.999× |
| clang | 1.046× | 1.047×, 1.044× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/49200625083)
