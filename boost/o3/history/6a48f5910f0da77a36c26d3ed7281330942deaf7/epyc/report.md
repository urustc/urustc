# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 70.172s | 3.094× | 3.992× | 3.253s | 1.078× | 0.944× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 195.985s | 5.119× | 5.825× | 0.284s | 1.039× | 1.050× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 142.423s | 5.869× | 4.890× | 2.524s | 0.982× | 1.025× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 11.864s | 2.844× | 3.761× | 0.078s | 1.029× | 1.023× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 87.678s | 2.637× | 3.654× | 0.383s | 1.047× | 1.029× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 89.223s | 6.504× | 5.381× | 3.112s | 0.879× | 1.215× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 60.736s | 5.144× | 4.052× | 0.387s | 1.052× | 1.115× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 21.515s | 2.359× | 3.346× | 0.017s | 1.092× | 1.180× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 13.772s | 2.863× | 3.625× | 0.075s | 1.034× | 1.045× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 19.546s | 2.895× | 3.517× | 0.081s | 1.040× | 1.053× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 51.051s | 2.794× | 4.011× | 0.319s | 0.966× | 0.939× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 20.107s | 3.687× | 4.387× | 0.016s | 0.992× | 0.985× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 46.558s | 5.122× | 4.878× | 0.168s | 0.947× | 0.954× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 52.092s | 3.297× | 6.810× | 0.344s | 1.055× | 1.079× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 23.505s | 3.614× | 4.093× | 0.178s | 1.028× | 1.038× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 55.250s | 2.948× | 4.848× | 0.104s | 1.058× | 1.039× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 93.019s | 4.764× | 4.716× | 0.191s | 1.113× | 1.011× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.021× | 1.022×, 1.020× | 1.017× |
| clang | 1.015× | 1.019×, 1.011× | 0.992× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/50585718305)
