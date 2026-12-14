# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 42.481s | 3.346× | 3.596× | 2.199s | 1.155× | 0.979× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 115.136s | 5.970× | 5.583× | 0.176s | 1.060× | 1.065× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 95.685s | 6.059× | 4.473× | 1.939s | 1.015× | 1.039× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 7.158s | 2.998× | 3.204× | 0.054s | 0.969× | 0.938× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 52.368s | 2.796× | 3.228× | 0.255s | 1.025× | 0.961× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 56.087s | 7.433× | 5.162× | 1.945s | 0.906× | 1.057× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 36.104s | 5.695× | 3.667× | 0.253s | 1.016× | 1.084× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 12.420s | 2.498× | 2.935× | 0.012s | 1.021× | 1.047× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 7.954s | 3.073× | 3.210× | 0.049s | 0.997× | 1.033× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 11.411s | 3.157× | 3.232× | 0.045s | 1.047× | 1.021× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 28.715s | 3.049× | 3.547× | 0.192s | 1.021× | 1.019× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 12.735s | 3.912× | 4.112× | 0.010s | 1.007× | 1.057× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 28.385s | 5.487× | 4.703× | 0.085s | 0.939× | 0.933× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 28.463s | 3.422× | 5.989× | 0.226s | 1.011× | 1.017× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 13.808s | 3.890× | 3.601× | 0.131s | 1.020× | 1.025× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 32.889s | 3.144× | 4.434× | 0.070s | 0.979× | 0.992× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 59.147s | 5.205× | 4.444× | 0.112s | 1.097× | 1.009× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.039× | 1.038×, 1.039× | 1.000× |
| clang | 1.050× | 1.050×, 1.049× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/49204635767)
