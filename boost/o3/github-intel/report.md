# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 41.628s | 3.356× | 3.513× | 2.190s | 1.160× | 0.972× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 115.024s | 5.899× | 5.333× | 0.176s | 1.005× | 0.914× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 95.837s | 6.027× | 4.252× | 1.950s | 1.020× | 1.010× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 6.976s | 3.049× | 3.191× | 0.051s | 1.029× | 0.879× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 51.119s | 2.826× | 3.202× | 0.249s | 1.033× | 0.898× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 56.159s | 7.305× | 4.903× | 1.950s | 0.919× | 1.120× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 35.245s | 5.763× | 3.622× | 0.245s | 1.021× | 0.973× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 11.811s | 2.595× | 3.007× | 0.011s | 1.085× | 1.036× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 7.549s | 3.197× | 3.256× | 0.046s | 1.059× | 0.918× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 11.197s | 3.168× | 3.190× | 0.044s | 1.035× | 0.946× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 28.088s | 3.068× | 3.503× | 0.189s | 1.015× | 0.944× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 12.432s | 4.030× | 4.053× | 0.010s | 1.047× | 0.902× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 27.849s | 5.611× | 4.566× | 0.080s | 0.988× | 0.919× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 27.624s | 3.525× | 6.037× | 0.217s | 1.037× | 1.002× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 13.476s | 3.937× | 3.583× | 0.127s | 1.024× | 0.986× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 32.170s | 3.171× | 4.331× | 0.067s | 0.999× | 0.940× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 57.701s | 5.130× | 4.280× | 0.106s | 1.069× | 0.946× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.041× | 1.044×, 1.039× | 1.003× |
| clang | 1.046× | 1.042×, 1.049× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/49331661399)
