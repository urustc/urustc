# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 40.168s | 3.470× | 3.752× | 2.309s | 1.083× | 0.924× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 123.099s | 5.485× | 5.184× | 0.176s | 1.029× | 1.077× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 100.609s | 5.744× | 4.171× | 2.006s | 0.987× | 0.992× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 7.035s | 3.025× | 3.225× | 0.051s | 1.032× | 0.985× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 50.435s | 2.894× | 3.308× | 0.249s | 1.057× | 0.962× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 58.313s | 7.057× | 4.751× | 1.926s | 0.931× | 1.139× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 35.654s | 5.728× | 3.571× | 0.247s | 1.033× | 0.958× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 11.887s | 2.601× | 2.977× | 0.011s | 1.073× | 0.993× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 7.695s | 3.162× | 3.184× | 0.048s | 1.046× | 0.887× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 11.058s | 3.266× | 3.246× | 0.043s | 1.156× | 0.979× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 27.611s | 3.166× | 3.559× | 0.185s | 1.078× | 0.958× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 12.215s | 4.187× | 4.067× | 0.010s | 1.091× | 0.907× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 27.774s | 5.772× | 4.667× | 0.082s | 1.013× | 0.900× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 28.987s | 3.413× | 5.779× | 0.223s | 1.051× | 0.994× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 13.856s | 3.893× | 3.481× | 0.131s | 1.011× | 0.934× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 32.225s | 3.235× | 4.293× | 0.067s | 1.040× | 0.870× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 57.760s | 5.275× | 4.345× | 0.106s | 1.135× | 0.956× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.028× | 1.030×, 1.026× | 1.005× |
| clang | 1.029× | 1.020×, 1.038× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/53243962393)
