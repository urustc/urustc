# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 51.613s | 3.064× | 3.593× | 2.581s | 1.144× | 0.957× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 153.398s | 4.841× | 4.910× | 0.238s | 1.062× | 1.039× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 110.060s | 5.580× | 4.326× | 2.120s | 0.917× | 0.955× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 8.686s | 2.787× | 3.325× | 0.070s | 1.008× | 0.942× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 64.146s | 2.596× | 3.266× | 0.328s | 1.049× | 0.988× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 67.615s | 6.455× | 4.861× | 2.154s | 0.889× | 1.171× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 43.931s | 5.134× | 3.653× | 0.331s | 1.046× | 1.085× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 15.560s | 2.353× | 3.000× | 0.015s | 1.028× | 1.117× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 9.977s | 2.823× | 3.227× | 0.064s | 1.018× | 1.012× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 14.332s | 2.845× | 3.170× | 0.067s | 1.034× | 1.021× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 36.843s | 2.727× | 3.519× | 0.263s | 0.959× | 0.928× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 14.993s | 3.668× | 4.033× | 0.013s | 1.022× | 0.993× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 34.301s | 5.111× | 4.507× | 0.134s | 0.975× | 0.967× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 37.790s | 3.162× | 6.091× | 0.293s | 1.058× | 1.032× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 17.307s | 3.493× | 3.588× | 0.147s | 1.048× | 0.993× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 40.501s | 2.917× | 4.424× | 0.092s | 1.006× | 0.959× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 69.050s | 4.739× | 4.288× | 0.153s | 1.102× | 0.984× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.024× | 1.026×, 1.021× | 1.000× |
| clang | 1.005× | 1.007×, 1.004× | 0.990× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/50994538316)
