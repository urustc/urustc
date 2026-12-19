# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.449605 | 4.102448 | 5.227469 | 0.001779 | 0.001706 | 0.001768 |
| qi_repo_confix.test | RUN | 1.518243 | 5.316127 | 5.630083 | 0.001955 | 0.002034 | 0.001972 |
| qi_repo_distinct.test | RUN | 1.110109 | 2.878947 | 3.566691 | 0.001807 | 0.001818 | 0.001709 |
| qi_repo_subrule.test | RUN | 3.393636 | 14.093814 | 14.366661 | 0.001796 | 0.002009 | 0.001467 |
| qi_repo_keywords.test | RUN | 3.039232 | 12.412767 | 14.295038 | 0.001472 | 0.001533 | 0.001276 |
| qi_repo_seek.test | RUN | 1.227318 | 4.440189 | 4.153893 | 0.001662 | 0.001864 | 0.001730 |
| karma_repo_confix.test | RUN | 1.115283 | 4.343587 | 4.105952 | 0.001818 | 0.001856 | 0.001774 |
| karma_repo_subrule.test | RUN | 1.851922 | 8.456482 | 8.335204 | 0.001402 | 0.001415 | 0.001331 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.009× | 1.016×, 1.003× | 0.996× |
| clang | 0.995× | 0.995×, 0.994× | 1.011× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000995s | 0.000991s | 0.001037s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.001033s | 0.001042s | 0.001039s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000996s | 0.000978s | 0.000960s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001114s | 0.001108s | 0.001117s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000983s | 0.000977s | 0.000972s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001103s | 0.001096s | 0.001084s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000983s | 0.001029s | 0.000972s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.001010s | 0.001017s | 0.001029s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
