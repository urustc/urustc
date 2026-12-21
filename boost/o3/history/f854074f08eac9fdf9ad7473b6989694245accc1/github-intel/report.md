# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 40.874s | 3.416× | 3.656× | 2.300s | 1.095× | 0.939× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 130.216s | 5.265× | 4.878× | 0.183s | 1.008× | 0.976× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 106.658s | 5.456× | 3.883× | 1.983s | 0.999× | 1.005× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 6.917s | 3.122× | 3.272× | 0.049s | 1.098× | 0.929× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 50.113s | 2.928× | 3.289× | 0.238s | 1.098× | 0.936× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 60.625s | 6.728× | 4.608× | 1.900s | 0.908× | 1.117× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 35.537s | 5.785× | 3.627× | 0.238s | 1.080× | 1.001× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 12.126s | 2.573× | 2.951× | 0.011s | 1.052× | 0.975× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 7.997s | 3.053× | 3.099× | 0.049s | 1.014× | 0.910× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 11.373s | 3.170× | 3.147× | 0.044s | 1.114× | 0.929× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 28.983s | 3.039× | 3.419× | 0.191s | 1.035× | 0.915× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 12.697s | 3.932× | 3.988× | 0.009s | 1.010× | 0.947× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 28.682s | 5.490× | 4.410× | 0.082s | 0.967× | 0.880× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 29.860s | 3.290× | 5.601× | 0.226s | 1.001× | 0.907× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 14.055s | 3.817× | 3.436× | 0.131s | 0.997× | 0.896× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 32.336s | 3.178× | 4.310× | 0.066s | 0.981× | 0.904× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 60.479s | 5.027× | 4.166× | 0.113s | 1.052× | 0.911× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.030× | 1.029×, 1.030× | 0.994× |
| clang | 1.040× | 1.039×, 1.041× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/50729114862)
