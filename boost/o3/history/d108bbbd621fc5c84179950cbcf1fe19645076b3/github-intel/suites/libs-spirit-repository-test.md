# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.563769 | 4.770317 | 5.575348 | 0.001465 | 0.001566 | 0.001581 |
| qi_repo_confix.test | RUN | 1.656165 | 6.371458 | 6.007825 | 0.001664 | 0.001713 | 0.001507 |
| qi_repo_distinct.test | RUN | 1.189740 | 3.367927 | 3.777186 | 0.001603 | 0.001672 | 0.001508 |
| qi_repo_subrule.test | RUN | 3.743023 | 16.263843 | 15.418206 | 0.001766 | 0.001746 | 0.001193 |
| qi_repo_keywords.test | RUN | 3.558940 | 14.336219 | 15.245724 | 0.001362 | 0.001431 | 0.001282 |
| qi_repo_seek.test | RUN | 1.339272 | 5.268765 | 4.513753 | 0.001542 | 0.001571 | 0.001448 |
| karma_repo_confix.test | RUN | 1.271398 | 5.258167 | 4.504259 | 0.001452 | 0.001644 | 0.001563 |
| karma_repo_subrule.test | RUN | 2.037874 | 9.519293 | 9.449736 | 0.001130 | 0.001178 | 0.001091 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003× | 1.012×, 0.994× | 0.991× |
| clang | 1.054× | 1.037×, 1.071× | 1.026× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.001022s | 0.001023s | 0.001022s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.001029s | 0.001032s | 0.001054s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000977s | 0.000992s | 0.001015s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001070s | 0.001112s | 0.001113s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000987s | 0.000978s | 0.001032s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001133s | 0.001141s | 0.001169s | byte equality observed |
| qi_repo_seek.test | 10 | 0.001025s | 0.001024s | 0.000986s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.001080s | 0.001045s | 0.001073s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
