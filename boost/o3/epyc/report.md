# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 70.292s | 3.097× | 4.000× | 3.244s | 1.079× | 0.948× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 211.776s | 4.905× | 5.435× | 0.282s | 1.102× | 1.082× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 146.208s | 5.945× | 4.633× | 2.887s | 0.858× | 0.891× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 11.969s | 2.924× | 3.671× | 0.080s | 1.102× | 1.002× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 88.438s | 2.697× | 3.558× | 0.390s | 1.091× | 0.996× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 90.897s | 6.614× | 5.171× | 3.231s | 0.789× | 1.150× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 60.659s | 5.267× | 4.017× | 0.387s | 1.094× | 1.111× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 21.471s | 2.370× | 3.369× | 0.018s | 1.071× | 1.179× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 13.976s | 2.847× | 3.598× | 0.078s | 1.049× | 1.022× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 19.652s | 2.868× | 3.498× | 0.083s | 1.021× | 1.020× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 51.156s | 2.807× | 3.996× | 0.323s | 0.982× | 0.949× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 20.222s | 3.697× | 4.261× | 0.016s | 1.030× | 0.983× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 47.116s | 5.011× | 4.721× | 0.172s | 0.934× | 0.924× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 54.744s | 3.155× | 6.446× | 0.359s | 1.015× | 1.012× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 24.466s | 3.469× | 3.958× | 0.187s | 1.006× | 0.986× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 56.333s | 2.916× | 4.784× | 0.108s | 1.040× | 0.996× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 94.167s | 4.743× | 4.597× | 0.191s | 1.124× | 1.009× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.024× | 1.019×, 1.028× | 0.989× |
| clang | 1.012× | 1.014×, 1.009× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/50725813871)
