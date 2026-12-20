# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 52.090s | 3.170× | 3.610× | 2.583s | 1.141× | 0.955× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 154.068s | 4.963× | 5.029× | 0.237s | 1.122× | 1.086× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 111.457s | 5.545× | 4.372× | 2.157s | 0.896× | 0.927× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 8.963s | 2.730× | 3.323× | 0.071s | 0.998× | 1.000× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 65.937s | 2.575× | 3.250× | 0.338s | 1.038× | 1.013× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 68.482s | 6.838× | 4.829× | 2.149s | 0.915× | 1.179× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 44.270s | 5.269× | 3.650× | 0.327s | 1.100× | 1.120× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 15.778s | 2.367× | 2.987× | 0.015s | 1.118× | 1.099× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 10.116s | 2.827× | 3.203× | 0.065s | 1.038× | 1.011× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 14.517s | 2.891× | 3.209× | 0.067s | 1.036× | 1.032× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 37.093s | 2.779× | 3.619× | 0.264s | 0.980× | 0.956× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 15.116s | 3.784× | 4.136× | 0.013s | 1.045× | 1.048× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 34.598s | 5.209× | 4.674× | 0.133s | 0.967× | 0.980× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 38.453s | 3.179× | 6.102× | 0.301s | 1.048× | 1.077× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 17.769s | 3.404× | 3.613× | 0.150s | 1.010× | 1.032× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 41.252s | 2.868× | 4.507× | 0.093s | 1.011× | 1.016× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 71.407s | 4.594× | 4.353× | 0.153s | 1.100× | 1.002× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.022× | 1.019×, 1.026× | 1.004× |
| clang | 1.006× | 1.009×, 1.004× | 0.991× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/50676103268)
