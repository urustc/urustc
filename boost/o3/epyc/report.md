# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 52.073s | 3.099× | 3.603× | 2.556s | 1.158× | 0.967× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 155.642s | 4.794× | 4.818× | 0.245s | 1.031× | 1.006× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 111.047s | 5.671× | 4.287× | 2.067s | 0.938× | 0.965× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 8.647s | 2.815× | 3.314× | 0.068s | 1.023× | 0.989× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 64.326s | 2.587× | 3.237× | 0.328s | 1.042× | 0.983× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 68.360s | 6.567× | 4.795× | 2.137s | 0.924× | 1.128× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 43.964s | 5.206× | 3.648× | 0.328s | 1.068× | 1.079× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 15.621s | 2.314× | 2.985× | 0.015s | 1.059× | 1.123× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 10.110s | 2.777× | 3.176× | 0.066s | 0.987× | 1.014× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 14.430s | 2.823× | 3.157× | 0.068s | 1.024× | 1.023× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 37.452s | 2.685× | 3.454× | 0.268s | 0.939× | 0.898× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 15.522s | 3.537× | 3.847× | 0.014s | 1.013× | 0.945× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 35.221s | 4.961× | 4.343× | 0.135s | 0.961× | 0.942× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 38.279s | 3.099× | 5.978× | 0.297s | 1.045× | 1.006× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 17.488s | 3.460× | 3.547× | 0.148s | 1.030× | 0.978× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 40.643s | 2.904× | 4.400× | 0.091s | 1.011× | 0.958× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 70.248s | 4.702× | 4.175× | 0.154s | 1.093× | 0.971× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.031× | 1.026×, 1.037× | 1.002× |
| clang | 1.007× | 1.005×, 1.008× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/50920364835)
