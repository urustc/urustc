# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 52.750s | 3.090× | 3.610× | 2.579s | 1.142× | 0.961× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 146.486s | 5.192× | 5.239× | 0.252s | 1.054× | 1.027× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 110.425s | 5.705× | 4.354× | 2.011s | 0.965× | 0.989× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 8.786s | 2.781× | 3.285× | 0.071s | 1.007× | 0.979× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 64.978s | 2.589× | 3.266× | 0.338s | 1.046× | 1.011× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 67.848s | 6.618× | 4.976× | 2.239s | 0.885× | 1.134× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 44.457s | 5.101× | 3.661× | 0.345s | 1.020× | 1.085× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 15.917s | 2.286× | 2.974× | 0.016s | 1.007× | 1.123× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 10.141s | 2.776× | 3.217× | 0.068s | 0.970× | 0.986× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 14.581s | 2.822× | 3.179× | 0.070s | 1.008× | 0.991× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 37.552s | 2.701× | 3.499× | 0.269s | 0.942× | 0.935× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 15.313s | 3.637× | 3.983× | 0.014s | 1.026× | 0.953× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 34.492s | 5.156× | 4.670× | 0.138s | 0.960× | 0.942× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 37.157s | 3.217× | 6.238× | 0.304s | 1.024× | 1.044× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 16.957s | 3.576× | 3.711× | 0.148s | 1.047× | 1.025× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 40.542s | 2.937× | 4.521× | 0.092s | 1.013× | 1.020× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 69.316s | 4.814× | 4.374× | 0.151s | 1.135× | 1.016× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.030× | 1.030×, 1.030× | 1.001× |
| clang | 1.009× | 1.012×, 1.006× | 0.987× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/50567680370)
