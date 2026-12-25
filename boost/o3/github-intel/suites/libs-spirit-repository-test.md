# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.768107 | 5.370371 | 6.420719 | 0.001681 | 0.001738 | 0.001635 |
| qi_repo_confix.test | RUN | 1.854228 | 7.070728 | 6.940157 | 0.001843 | 0.001822 | 0.001751 |
| qi_repo_distinct.test | RUN | 1.351267 | 3.761188 | 4.470672 | 0.001540 | 0.001678 | 0.001642 |
| qi_repo_subrule.test | RUN | 3.999082 | 16.357808 | 17.737494 | 0.001298 | 0.001858 | 0.001856 |
| qi_repo_keywords.test | RUN | 3.927837 | 16.315803 | 17.540763 | 0.001388 | 0.001340 | 0.001309 |
| qi_repo_seek.test | RUN | 1.485554 | 5.714475 | 5.236393 | 0.001543 | 0.001702 | 0.001622 |
| karma_repo_confix.test | RUN | 1.381076 | 5.639962 | 5.102341 | 0.001616 | 0.001681 | 0.001598 |
| karma_repo_subrule.test | RUN | 2.077093 | 9.791848 | 10.246954 | 0.001267 | 0.001228 | 0.001236 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.008× | 1.016×, 1.000× | 1.002× |
| clang | 1.001× | 1.006×, 0.995× | 0.968× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.001032s | 0.001031s | 0.001031s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.001031s | 0.001003s | 0.001038s | byte equality observed |
| qi_repo_advance.test | 10 | 0.001000s | 0.001006s | 0.001013s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001042s | 0.001060s | 0.001046s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000981s | 0.000992s | 0.000972s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001141s | 0.001146s | 0.001087s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000989s | 0.001030s | 0.001027s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.001023s | 0.001059s | 0.001030s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
