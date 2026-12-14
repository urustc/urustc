# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 40.730s | 3.356× | 3.665× | 2.172s | 1.147× | 0.979× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 110.623s | 6.070× | 5.670× | 0.164s | 1.044× | 1.038× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 92.975s | 6.094× | 4.487× | 1.932s | 1.010× | 1.023× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 6.648s | 3.134× | 3.415× | 0.049s | 1.010× | 0.975× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 50.120s | 2.828× | 3.322× | 0.238s | 1.015× | 0.982× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 54.878s | 7.196× | 5.178× | 1.936s | 0.887× | 1.113× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 34.021s | 5.926× | 3.835× | 0.227s | 1.074× | 1.149× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 11.656s | 2.601× | 3.140× | 0.011s | 0.997× | 1.113× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 7.474s | 3.194× | 3.398× | 0.046s | 1.008× | 1.060× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 11.096s | 3.176× | 3.315× | 0.043s | 1.049× | 1.088× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 27.841s | 3.060× | 3.598× | 0.188s | 0.991× | 1.001× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 12.293s | 4.006× | 4.174× | 0.009s | 1.085× | 1.040× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 27.556s | 5.551× | 4.650× | 0.080s | 0.961× | 0.937× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 27.028s | 3.552× | 6.213× | 0.206s | 1.066× | 1.062× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 13.190s | 3.987× | 3.692× | 0.122s | 1.031× | 1.005× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 31.450s | 3.204× | 4.499× | 0.063s | 1.026× | 1.008× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 56.832s | 5.235× | 4.467× | 0.104s | 1.104× | 0.994× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.037× | 1.036×, 1.039× | 1.001× |
| clang | 1.051× | 1.053×, 1.050× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/49231396938)
