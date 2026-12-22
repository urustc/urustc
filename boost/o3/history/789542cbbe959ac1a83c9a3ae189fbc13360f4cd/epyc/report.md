# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 54.060s | 3.028× | 3.539× | 2.572s | 1.123× | 0.966× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 159.455s | 4.903× | 4.865× | 0.251s | 1.066× | 1.042× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 113.224s | 5.767× | 4.337× | 2.102s | 0.937× | 0.961× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 8.896s | 2.861× | 3.281× | 0.072s | 1.037× | 0.999× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 66.598s | 2.648× | 3.210× | 0.351s | 1.060× | 1.002× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 70.064s | 6.667× | 4.936× | 2.213s | 0.922× | 1.113× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 45.570s | 5.139× | 3.654× | 0.349s | 1.063× | 1.083× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 16.049s | 2.333× | 2.992× | 0.016s | 1.012× | 1.156× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 10.264s | 2.794× | 3.210× | 0.069s | 0.989× | 1.010× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 14.749s | 2.845× | 3.201× | 0.069s | 1.047× | 1.039× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 37.490s | 2.806× | 3.583× | 0.268s | 1.005× | 0.961× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 15.187s | 3.754× | 4.195× | 0.014s | 0.971× | 0.975× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 34.938s | 5.387× | 4.758× | 0.140s | 0.952× | 0.977× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 38.303s | 3.213× | 6.137× | 0.302s | 1.094× | 1.079× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 17.607s | 3.524× | 3.625× | 0.150s | 1.061× | 1.031× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 40.880s | 2.972× | 4.509× | 0.093s | 1.053× | 1.010× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 70.559s | 4.799× | 4.371× | 0.157s | 1.115× | 1.007× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.023× | 1.026×, 1.019× | 1.007× |
| clang | 0.993× | 0.999×, 0.988× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/50959888631)
