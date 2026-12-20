# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 53.050s | 3.425× | 3.543× | 2.918s | 1.076× | 0.926× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 166.108s | 5.215× | 4.833× | 0.203s | 1.102× | 1.036× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 134.810s | 5.513× | 4.111× | 2.524s | 0.854× | 0.922× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 9.081s | 3.099× | 3.260× | 0.059s | 1.057× | 1.028× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 65.492s | 2.929× | 3.335× | 0.286s | 1.067× | 1.018× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 77.969s | 6.505× | 4.596× | 2.570s | 0.975× | 1.196× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 47.536s | 5.631× | 3.602× | 0.292s | 1.046× | 1.100× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 16.204s | 2.538× | 2.976× | 0.014s | 1.032× | 1.096× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 10.668s | 3.003× | 3.101× | 0.057s | 1.020× | 1.047× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 14.941s | 3.163× | 3.208× | 0.057s | 1.053× | 1.049× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 38.145s | 3.034× | 3.458× | 0.234s | 1.016× | 1.015× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 16.360s | 3.983× | 3.942× | 0.012s | 1.045× | 0.932× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 36.858s | 5.437× | 4.418× | 0.106s | 0.977× | 0.913× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 40.258s | 3.338× | 5.523× | 0.274s | 1.045× | 0.963× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 19.049s | 3.787× | 3.303× | 0.152s | 0.991× | 0.953× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 42.549s | 3.179× | 4.095× | 0.082s | 1.014× | 0.907× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 79.217s | 4.864× | 3.994× | 0.145s | 1.003× | 0.880× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.026× | 1.018×, 1.034× | 0.998× |
| clang | 1.041× | 1.042×, 1.041× | 1.014× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/50647166146)
