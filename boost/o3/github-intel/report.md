# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 42.812s | 3.307× | 3.633× | 2.331s | 1.088× | 0.924× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 129.397s | 5.413× | 5.071× | 0.193s | 1.008× | 1.025× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 102.897s | 5.746× | 4.267× | 1.972s | 1.018× | 1.037× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 7.257s | 3.000× | 3.233× | 0.056s | 0.997× | 1.012× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 52.455s | 2.828× | 3.296× | 0.269s | 1.037× | 1.001× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 60.313s | 7.032× | 4.957× | 1.958s | 0.865× | 1.039× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 36.936s | 5.660× | 3.617× | 0.266s | 1.029× | 1.077× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 12.512s | 2.496× | 2.983× | 0.012s | 1.017× | 1.106× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 8.120s | 3.032× | 3.179× | 0.052s | 0.980× | 1.012× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 11.423s | 3.214× | 3.226× | 0.047s | 1.057× | 0.979× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 29.075s | 3.043× | 3.512× | 0.199s | 1.034× | 0.991× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 13.093s | 4.011× | 3.983× | 0.011s | 1.054× | 0.922× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 28.981s | 5.727× | 4.650× | 0.088s | 0.973× | 0.917× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 29.787s | 3.378× | 5.704× | 0.236s | 1.033× | 0.978× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 14.326s | 3.782× | 3.443× | 0.135s | 0.993× | 0.954× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 33.556s | 3.144× | 4.355× | 0.073s | 1.009× | 0.970× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 60.671s | 5.148× | 4.312× | 0.117s | 1.085× | 0.950× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.021× | 1.017×, 1.025× | 0.995× |
| clang | 1.031× | 1.030×, 1.032× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/53255742887)
