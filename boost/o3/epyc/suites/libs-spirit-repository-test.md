# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.474923 | 4.070646 | 5.211671 | 0.001825 | 0.001798 | 0.001774 |
| qi_repo_confix.test | RUN | 1.523014 | 5.292776 | 5.621872 | 0.001792 | 0.001881 | 0.001804 |
| qi_repo_distinct.test | RUN | 1.127519 | 2.853175 | 3.566666 | 0.001780 | 0.001845 | 0.001650 |
| qi_repo_subrule.test | RUN | 3.520999 | 13.845612 | 15.924936 | 0.001918 | 0.001888 | 0.001837 |
| qi_repo_keywords.test | RUN | 3.263824 | 12.282700 | 12.724390 | 0.001533 | 0.001436 | 0.001366 |
| qi_repo_seek.test | RUN | 1.295427 | 4.409146 | 4.232780 | 0.001836 | 0.001782 | 0.001739 |
| karma_repo_confix.test | RUN | 1.171735 | 4.360252 | 4.157950 | 0.001803 | 0.001760 | 0.001748 |
| karma_repo_subrule.test | RUN | 1.743758 | 8.313023 | 9.273221 | 0.001427 | 0.001339 | 0.001348 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.032×† | 0.981×, 1.084× | 1.054× |
| clang | 0.988× | 0.993×, 0.983× | 1.016× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.001028s | 0.001042s | 0.000997s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.001036s | 0.001038s | 0.001083s | byte equality observed |
| qi_repo_advance.test | 10 | 0.001016s | 0.001001s | 0.001022s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001119s | 0.001149s | 0.001119s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.001019s | 0.000969s | 0.001024s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001122s | 0.001106s | 0.001096s | byte equality observed |
| qi_repo_seek.test | 10 | 0.001046s | 0.001002s | 0.000976s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.001033s | 0.001027s | 0.001043s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
