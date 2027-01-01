# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 40.324s | 3.483× | 3.174× | 2.133s | 1.098× | 0.916× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 124.379s | 5.276× | 4.432× | 0.232s | 1.126× | 0.964× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 91.476s | 5.778× | 4.232× | 1.690s | 0.931× | 0.921× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 7.139s | 2.748× | 2.900× | 0.067s | 0.971× | 0.978× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 50.804s | 2.591× | 3.009× | 0.322s | 0.990× | 0.972× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 55.396s | 6.605× | 4.780× | 1.686s | 0.931× | 1.149× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 35.646s | 5.076× | 3.386× | 0.321s | 1.009× | 1.106× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 11.915s | 2.369× | 2.770× | 0.014s | 0.996× | 1.094× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 7.708s | 2.840× | 2.880× | 0.059s | 1.027× | 1.040× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 11.609s | 2.759× | 2.733× | 0.063s | 1.006× | 0.974× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 28.266s | 2.777× | 3.092× | 0.228s | 0.998× | 0.949× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 11.752s | 3.789× | 3.902× | 0.013s | 0.936× | 0.945× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 26.385s | 5.384× | 4.497× | 0.119s | 0.992× | 0.991× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 28.258s | 3.174× | 5.369× | 0.280s | 1.030× | 1.106× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 13.318s | 3.529× | 3.298× | 0.525s | 1.003× | 1.000× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 32.137s | 2.835× | 4.034× | 0.088s | 1.002× | 0.955× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 57.523s | 4.597× | 4.207× | 0.141s | 1.035× | 0.998× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.021× | 1.021×, 1.022× | 1.014× |
| clang | 0.986× | 0.984×, 0.988× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/53194760150)
