# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 37.268s | 3.203× | 3.540× | 1.889s | 1.134× | 1.066× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 101.244s | 5.805× | 5.397× | 0.210s | 1.055× | 1.037× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 76.828s | 6.429× | 4.865× | 1.449s | 1.076× | 1.059× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 6.522s | 2.838× | 3.056× | 0.060s | 1.116× | 0.983× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 46.391s | 2.670× | 3.150× | 0.287s | 1.047× | 1.013× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 48.258s | 7.152× | 5.125× | 1.623s | 0.934× | 1.207× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 32.364s | 5.325× | 3.581× | 0.296s | 1.037× | 1.086× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 11.909s | 2.307× | 2.757× | 0.013s | 1.040× | 1.147× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 7.523s | 2.765× | 2.929× | 0.057s | 1.032× | 1.031× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 10.851s | 2.796× | 2.942× | 0.060s | 0.999× | 1.008× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 28.281s | 2.634× | 3.101× | 0.227s | 0.954× | 0.928× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 10.752s | 4.023× | 4.190× | 0.012s | 1.031× | 0.998× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 25.835s | 5.357× | 4.235× | 0.122s | 0.946× | 0.907× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 26.976s | 3.281× | 5.179× | 0.263s | 1.051× | 1.008× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 12.545s | 3.733× | 3.416× | 0.516s | 1.032× | 1.003× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 29.575s | 3.111× | 4.199× | 0.079s | 1.096× | 0.998× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 51.002s | 5.313× | 4.398× | 0.128s | 1.174× | 1.030× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.021× | 1.021×, 1.020× | 1.029× |
| clang | 1.037× | 1.050×, 1.025× | 0.986× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/50497786039)
