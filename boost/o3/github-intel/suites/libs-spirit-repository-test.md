# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.667198 | 5.033436 | 5.997494 | 0.001699 | 0.001808 | 0.001749 |
| qi_repo_confix.test | RUN | 1.753649 | 6.685356 | 6.511469 | 0.001913 | 0.001968 | 0.001840 |
| qi_repo_distinct.test | RUN | 1.269855 | 3.527000 | 4.062959 | 0.001808 | 0.001768 | 0.001729 |
| qi_repo_subrule.test | RUN | 3.801219 | 17.444980 | 16.481937 | 0.001364 | 0.001949 | 0.001392 |
| qi_repo_keywords.test | RUN | 3.769842 | 14.893374 | 16.699380 | 0.001461 | 0.001429 | 0.001404 |
| qi_repo_seek.test | RUN | 1.420400 | 5.513515 | 4.837081 | 0.001638 | 0.001854 | 0.001692 |
| karma_repo_confix.test | RUN | 1.293052 | 5.460540 | 4.830465 | 0.001678 | 0.001784 | 0.001779 |
| karma_repo_subrule.test | RUN | 2.074351 | 10.155569 | 10.147561 | 0.001293 | 0.001291 | 0.001298 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.988×† | 1.029×, 0.948× | 1.013× |
| clang | 1.038×† | 1.063×, 1.012× | 0.989× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.001165s | 0.001210s | 0.001251s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.001235s | 0.001169s | 0.001282s | byte equality observed |
| qi_repo_advance.test | 10 | 0.001173s | 0.001109s | 0.001208s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001293s | 0.001253s | 0.001301s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.001189s | 0.001121s | 0.001223s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001386s | 0.001298s | 0.001366s | byte equality observed |
| qi_repo_seek.test | 10 | 0.001194s | 0.001193s | 0.001195s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.001315s | 0.001269s | 0.001325s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
