# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 69.555s | 3.085× | 3.868× | 3.229s | 1.106× | 0.953× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 209.078s | 4.779× | 5.343× | 0.283s | 1.062× | 1.038× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 146.444s | 5.654× | 4.673× | 2.976s | 0.832× | 0.868× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 12.024s | 2.786× | 3.642× | 0.081s | 1.005× | 1.027× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 87.870s | 2.598× | 3.517× | 0.391s | 1.026× | 0.964× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 91.888s | 6.177× | 5.009× | 3.087s | 0.938× | 1.132× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 60.470s | 5.153× | 3.910× | 0.398s | 1.029× | 1.038× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 21.579s | 2.330× | 3.206× | 0.018s | 1.063× | 1.072× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 13.908s | 2.782× | 3.484× | 0.079s | 0.974× | 0.928× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 19.524s | 2.876× | 3.402× | 0.082s | 1.021× | 1.001× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 50.768s | 2.744× | 3.898× | 0.325s | 0.942× | 0.907× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 19.931s | 3.655× | 4.270× | 0.016s | 1.023× | 0.965× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 46.544s | 4.836× | 4.682× | 0.165s | 0.926× | 0.967× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 53.795s | 3.163× | 6.379× | 0.354s | 1.006× | 0.987× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 23.983s | 3.481× | 3.927× | 0.183s | 0.995× | 0.984× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 55.031s | 2.881× | 4.785× | 0.108s | 0.973× | 0.988× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 93.742s | 4.592× | 4.560× | 0.192s | 1.071× | 0.976× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.026× | 1.026×, 1.026× | 1.001× |
| clang | 1.023× | 1.024×, 1.023× | 1.011× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/51164782021)
