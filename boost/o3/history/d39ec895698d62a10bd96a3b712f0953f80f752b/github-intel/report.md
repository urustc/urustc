# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 41.640s | 3.368× | 3.740× | 2.296s | 1.106× | 0.943× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 129.458s | 5.279× | 5.044× | 0.179s | 1.027× | 1.066× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 108.578s | 5.364× | 3.879× | 1.996s | 0.992× | 0.998× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 7.293s | 2.919× | 3.131× | 0.056s | 0.907× | 0.869× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 53.139s | 2.711× | 3.157× | 0.266s | 0.952× | 0.910× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 63.012s | 6.428× | 4.429× | 1.904s | 0.937× | 1.156× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 37.506s | 5.504× | 3.484× | 0.263s | 0.999× | 0.989× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 12.777s | 2.427× | 2.831× | 0.012s | 0.921× | 0.963× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 8.330s | 2.914× | 3.001× | 0.052s | 0.954× | 0.892× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 11.937s | 3.038× | 3.065× | 0.048s | 0.987× | 0.927× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 30.062s | 2.882× | 3.370× | 0.205s | 0.944× | 0.943× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 13.307s | 3.757× | 3.831× | 0.011s | 0.900× | 0.874× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 29.686s | 5.382× | 4.440× | 0.089s | 0.903× | 0.875× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 30.194s | 3.345× | 5.614× | 0.232s | 1.064× | 0.957× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 14.045s | 3.930× | 3.487× | 0.130s | 1.116× | 0.987× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 32.749s | 3.254× | 4.348× | 0.067s | 1.147× | 0.973× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 59.944s | 5.247× | 4.261× | 0.110s | 1.168× | 0.975× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.030× | 1.032×, 1.028× | 1.007× |
| clang | 1.043× | 1.041×, 1.045× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/50993737526)
