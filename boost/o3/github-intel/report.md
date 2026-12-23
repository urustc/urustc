# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 40.248s | 3.437× | 3.713× | 2.292s | 1.088× | 0.935× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 122.719s | 5.561× | 5.173× | 0.161s | 1.139× | 1.134× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 104.508s | 5.487× | 3.968× | 2.009s | 0.987× | 0.993× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 6.786s | 3.103× | 3.347× | 0.049s | 1.067× | 0.994× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 50.021s | 2.907× | 3.334× | 0.238s | 1.099× | 1.006× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 60.713s | 6.640× | 4.718× | 1.881s | 0.953× | 1.085× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 36.122s | 5.655× | 3.609× | 0.243s | 1.059× | 1.102× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 12.157s | 2.556× | 2.961× | 0.011s | 1.071× | 1.059× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 7.893s | 3.064× | 3.160× | 0.049s | 1.003× | 0.953× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 11.323s | 3.157× | 3.175× | 0.044s | 1.068× | 0.994× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 28.604s | 3.034× | 3.464× | 0.189s | 1.030× | 0.961× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 12.341s | 4.050× | 4.069× | 0.009s | 1.021× | 0.969× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 28.134s | 5.655× | 4.558× | 0.081s | 1.013× | 0.933× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 29.082s | 3.384× | 5.810× | 0.219s | 1.068× | 1.054× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 14.060s | 3.820× | 3.452× | 0.131s | 1.028× | 0.960× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 32.277s | 3.184× | 4.377× | 0.067s | 1.015× | 0.979× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 59.224s | 5.091× | 4.249× | 0.108s | 1.090× | 0.984× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.032× | 1.033×, 1.031× | 1.002× |
| clang | 1.042× | 1.043×, 1.042× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/51314049146)
