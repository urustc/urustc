# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 40.024s | 3.328× | 3.331× | 2.104s | 1.089× | 0.930× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 119.052s | 5.478× | 5.097× | 0.231s | 1.099× | 1.085× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 89.400s | 6.733× | 4.209× | 1.663s | 0.977× | 0.924× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 6.979s | 3.121× | 2.885× | 0.065s | 1.104× | 0.986× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 51.629s | 2.850× | 2.964× | 0.322s | 1.105× | 0.998× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 53.964s | 8.177× | 4.968× | 1.654s | 0.919× | 1.061× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 36.099s | 5.529× | 3.256× | 0.325s | 1.081× | 1.038× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 13.121s | 2.336× | 2.578× | 0.016s | 1.026× | 1.059× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 8.293s | 2.875× | 2.761× | 0.067s | 0.992× | 0.920× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 11.439s | 3.027× | 2.889× | 0.064s | 1.055× | 0.996× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 29.136s | 2.969× | 3.117× | 0.236s | 1.055× | 0.961× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 11.830s | 4.216× | 4.090× | 0.013s | 1.073× | 1.010× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 26.669s | 5.406× | 4.398× | 0.119s | 1.005× | 0.975× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 28.328s | 3.261× | 5.078× | 0.282s | 1.033× | 1.003× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 13.583s | 3.442× | 3.121× | 0.529s | 1.007× | 0.994× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 31.452s | 2.942× | 3.969× | 0.085s | 1.018× | 0.978× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 54.995s | 4.830× | 4.122× | 0.135s | 1.086× | 0.987× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.017× | 1.023×, 1.010× | 0.993× |
| clang | 1.000× | 0.988×, 1.011× | 1.012× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/53267618561)
