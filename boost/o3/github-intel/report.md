# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 58.329s | 3.329× | 3.545× | 3.107s | 1.072× | 0.931× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 181.801s | 5.148× | 4.749× | 0.239s | 1.056× | 1.020× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 143.642s | 5.508× | 4.006× | 2.411s | 0.933× | 0.997× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 9.918s | 2.996× | 3.157× | 0.069s | 1.026× | 0.989× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 72.085s | 2.788× | 3.202× | 0.332s | 1.017× | 1.002× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 82.879s | 6.654× | 4.708× | 2.751s | 0.948× | 1.154× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 51.048s | 5.559× | 3.547× | 0.336s | 1.027× | 1.085× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 17.459s | 2.507× | 2.907× | 0.015s | 1.031× | 1.135× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 11.435s | 2.986× | 3.034× | 0.066s | 1.015× | 1.009× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 16.129s | 3.101× | 3.121× | 0.064s | 1.021× | 0.983× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 41.252s | 2.971× | 3.402× | 0.261s | 1.001× | 0.991× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 17.050s | 4.030× | 4.080× | 0.013s | 1.078× | 1.002× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 39.384s | 5.524× | 4.766× | 0.116s | 0.969× | 0.954× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 42.383s | 3.287× | 5.688× | 0.296s | 1.046× | 1.067× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 19.866s | 3.754× | 3.446× | 0.163s | 1.015× | 1.019× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 44.616s | 3.121× | 4.404× | 0.089s | 1.020× | 1.013× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 81.851s | 5.069× | 4.367× | 0.155s | 1.059× | 0.984× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.016× | 1.016×, 1.015× | 0.996× |
| clang | 1.042× | 1.042×, 1.043× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/51965126388)
