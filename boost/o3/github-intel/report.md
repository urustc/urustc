# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 41.643s | 3.341× | 3.629× | 2.310s | 1.093× | 0.932× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 128.456s | 5.335× | 4.849× | 0.173s | 1.064× | 0.999× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 107.271s | 5.351× | 3.806× | 1.991s | 0.994× | 0.996× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 7.086s | 2.984× | 3.187× | 0.053s | 0.985× | 0.913× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 51.674s | 2.762× | 3.228× | 0.252s | 0.976× | 0.932× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 61.651s | 6.455× | 4.571× | 1.889s | 0.901× | 1.167× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 36.813s | 5.564× | 3.543× | 0.252s | 1.025× | 1.048× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 12.408s | 2.514× | 2.942× | 0.011s | 1.168× | 1.157× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 8.109s | 3.019× | 3.100× | 0.049s | 1.022× | 0.990× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 11.503s | 3.152× | 3.171× | 0.046s | 1.068× | 0.975× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 28.980s | 3.010× | 3.486× | 0.191s | 1.028× | 1.015× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 12.572s | 3.985× | 4.068× | 0.010s | 1.031× | 0.991× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 28.280s | 5.482× | 4.667× | 0.082s | 0.971× | 0.972× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 29.116s | 3.355× | 5.828× | 0.215s | 1.071× | 1.060× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 14.115s | 3.810× | 3.479× | 0.128s | 1.023× | 0.990× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 32.549s | 3.156× | 4.400× | 0.067s | 0.997× | 0.998× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 59.559s | 5.159× | 4.302× | 0.108s | 1.140× | 0.995× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.032× | 1.030×, 1.034× | 0.996× |
| clang | 1.045× | 1.043×, 1.047× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/50687365954)
