# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 49.581s | 3.272× | 3.415× | 2.570s | 1.081× | 0.906× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 152.733s | 5.128× | 4.678× | 0.216s | 1.098× | 1.032× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 120.916s | 5.476× | 3.939× | 1.918s | 0.989× | 1.015× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 8.261s | 2.920× | 3.068× | 0.063s | 1.022× | 0.982× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 60.576s | 2.723× | 3.119× | 0.312s | 1.029× | 0.981× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 70.950s | 6.717× | 4.542× | 2.053s | 0.961× | 1.102× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 42.714s | 5.447× | 3.396× | 0.307s | 1.060× | 1.047× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 14.266s | 2.483× | 2.852× | 0.014s | 1.085× | 1.067× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 9.450s | 2.932× | 2.985× | 0.060s | 1.046× | 0.994× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 13.514s | 3.054× | 3.022× | 0.057s | 1.055× | 0.956× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 34.188s | 2.906× | 3.268× | 0.231s | 1.041× | 0.966× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 15.138s | 3.850× | 3.852× | 0.012s | 1.112× | 0.977× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 34.222s | 5.495× | 4.369× | 0.103s | 0.976× | 0.922× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 34.379s | 3.296× | 5.483× | 0.276s | 1.030× | 1.006× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 16.559s | 3.636× | 3.306× | 0.154s | 1.003× | 0.978× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 38.887s | 2.985× | 4.161× | 0.083s | 0.998× | 0.975× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 70.019s | 4.906× | 4.077× | 0.136s | 1.045× | 0.944× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.030× | 1.023×, 1.037× | 1.001× |
| clang | 1.043× | 1.040×, 1.046× | 0.992× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/50957530582)
