# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 41.938s | 3.277× | 3.555× | 2.284s | 1.089× | 0.941× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 126.535s | 5.331× | 4.935× | 0.170s | 1.047× | 1.036× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 105.011s | 5.472× | 3.896× | 1.926s | 1.029× | 1.027× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 6.909s | 3.049× | 3.223× | 0.050s | 1.039× | 0.905× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 50.220s | 2.849× | 3.251× | 0.240s | 1.033× | 0.911× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 60.702s | 6.605× | 4.542× | 1.888s | 0.889× | 1.199× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 35.882s | 5.657× | 3.561× | 0.242s | 1.039× | 0.987× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 11.925s | 2.563× | 2.979× | 0.011s | 1.027× | 0.990× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 7.822s | 3.076× | 3.134× | 0.047s | 1.020× | 0.902× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 11.341s | 3.120× | 3.107× | 0.045s | 0.995× | 0.883× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 28.609s | 2.996× | 3.403× | 0.189s | 1.000× | 0.900× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 12.575s | 3.973× | 3.884× | 0.009s | 1.043× | 0.921× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 28.313s | 5.542× | 4.458× | 0.083s | 0.972× | 0.896× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 29.502s | 3.301× | 5.565× | 0.224s | 1.027× | 0.872× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 14.082s | 3.826× | 3.396× | 0.129s | 1.067× | 0.916× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 32.468s | 3.161× | 4.247× | 0.066s | 1.021× | 0.909× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 59.193s | 5.090× | 4.259× | 0.108s | 1.090× | 0.979× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.041× | 1.034×, 1.047× | 1.003× |
| clang | 1.041× | 1.044×, 1.037× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/50806026466)
