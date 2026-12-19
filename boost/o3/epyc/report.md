# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 50.680s | 3.124× | 3.714× | 2.448s | 1.186× | 1.008× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 138.802s | 5.348× | 5.528× | 0.248s | 1.040× | 1.039× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 97.344s | 6.391× | 5.001× | 2.206s | 0.882× | 0.900× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 8.578s | 2.809× | 3.392× | 0.068s | 1.034× | 1.054× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 63.307s | 2.615× | 3.323× | 0.329s | 1.042× | 1.009× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 62.677s | 6.975× | 5.255× | 2.270s | 0.896× | 1.118× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 43.447s | 5.188× | 3.691× | 0.331s | 1.050× | 1.091× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 15.596s | 2.338× | 2.995× | 0.015s | 1.064× | 1.147× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 9.934s | 2.843× | 3.225× | 0.064s | 1.037× | 1.056× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 14.250s | 2.881× | 3.176× | 0.069s | 1.025× | 0.976× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 36.630s | 2.770× | 3.532× | 0.269s | 0.972× | 0.905× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 14.705s | 3.811× | 4.058× | 0.014s | 1.040× | 0.952× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 33.747s | 5.435× | 4.579× | 0.133s | 0.985× | 0.984× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 36.579s | 3.319× | 6.310× | 0.296s | 1.083× | 1.033× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 16.944s | 3.633× | 3.661× | 0.146s | 1.088× | 1.001× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 39.997s | 3.001× | 4.492× | 0.091s | 1.055× | 0.981× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 67.169s | 4.966× | 4.418× | 0.152s | 1.115× | 0.996× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.041× | 1.043×, 1.039× | 0.999× |
| clang | 1.018× | 1.019×, 1.017× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/50464197108)
