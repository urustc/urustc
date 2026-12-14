# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 69.900s | 3.093× | 3.980× | 3.051s | 1.151× | 1.007× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 191.829s | 5.204× | 5.915× | 0.280s | 1.057× | 1.071× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 131.375s | 6.300× | 5.232× | 2.422s | 1.020× | 1.063× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 11.948s | 2.828× | 3.705× | 0.080s | 1.045× | 1.062× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 88.163s | 2.610× | 3.608× | 0.386s | 1.047× | 1.030× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 84.196s | 6.795× | 5.673× | 3.351s | 0.836× | 1.110× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 59.365s | 5.240× | 4.129× | 0.386s | 1.057× | 1.129× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 21.321s | 2.370× | 3.381× | 0.017s | 1.084× | 1.140× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 13.679s | 2.865× | 3.656× | 0.077s | 0.998× | 1.064× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 19.382s | 2.905× | 3.538× | 0.082s | 1.031× | 1.069× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 50.303s | 2.813× | 4.056× | 0.321s | 0.981× | 0.952× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 20.092s | 3.685× | 4.282× | 0.016s | 1.006× | 0.909× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 46.162s | 5.024× | 4.864× | 0.166s | 0.955× | 0.967× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 52.296s | 3.290× | 6.775× | 0.344s | 1.050× | 1.064× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 23.469s | 3.593× | 4.121× | 0.179s | 1.018× | 1.027× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 56.214s | 2.857× | 4.773× | 0.106s | 1.041× | 1.033× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 91.763s | 4.824× | 4.730× | 0.189s | 1.135× | 1.000× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.038× | 1.034×, 1.043× | 1.008× |
| clang | 1.029× | 1.029×, 1.028× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/49243284047)
