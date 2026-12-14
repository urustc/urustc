# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.202708 | 3.705421 | 4.255123 | 0.001484 | 0.001369 | 0.001254 |
| qi_repo_confix.test | RUN | 1.251854 | 4.893771 | 4.599629 | 0.001319 | 0.001551 | 0.001265 |
| qi_repo_distinct.test | RUN | 0.895663 | 2.592348 | 2.872157 | 0.001385 | 0.001519 | 0.001180 |
| qi_repo_subrule.test | RUN | 2.991296 | 13.246971 | 13.610126 | 0.001348 | 0.001382 | 0.001360 |
| qi_repo_keywords.test | RUN | 2.861541 | 12.481858 | 12.737910 | 0.001024 | 0.001131 | 0.000999 |
| qi_repo_seek.test | RUN | 1.009829 | 4.035143 | 3.388240 | 0.001205 | 0.001436 | 0.001080 |
| karma_repo_confix.test | RUN | 0.934574 | 4.020656 | 3.451813 | 0.001253 | 0.001365 | 0.001225 |
| karma_repo_subrule.test | RUN | 1.471201 | 6.538173 | 6.179879 | 0.000938 | 0.001058 | 0.000975 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.989× | 0.981×, 0.998× | 1.020× |
| clang | 0.988× | 0.992×, 0.985× | 0.987× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000829s | 0.000814s | 0.000811s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000866s | 0.000819s | 0.000831s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000813s | 0.000792s | 0.000837s | byte equality observed |
| qi_repo_confix.test | 10 | 0.000830s | 0.000835s | 0.000842s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000782s | 0.000794s | 0.000803s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.000919s | 0.000887s | 0.000889s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000801s | 0.000814s | 0.000800s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000864s | 0.000837s | 0.000858s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
