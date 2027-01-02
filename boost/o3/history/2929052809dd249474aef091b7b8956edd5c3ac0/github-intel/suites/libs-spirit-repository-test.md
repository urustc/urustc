# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.273788 | 3.727670 | 4.351910 | 0.001546 | 0.001515 | 0.001319 |
| qi_repo_confix.test | RUN | 1.331651 | 4.982077 | 4.772245 | 0.001324 | 0.001493 | 0.001339 |
| qi_repo_distinct.test | RUN | 0.948559 | 2.597083 | 2.951510 | 0.001387 | 0.001537 | 0.001336 |
| qi_repo_subrule.test | RUN | 3.029791 | 13.641525 | 13.724525 | 0.001472 | 0.001605 | 0.001341 |
| qi_repo_keywords.test | RUN | 2.819600 | 11.357837 | 11.197560 | 0.001098 | 0.001081 | 0.001014 |
| qi_repo_seek.test | RUN | 1.057516 | 4.073515 | 3.464817 | 0.001317 | 0.001380 | 0.001252 |
| karma_repo_confix.test | RUN | 0.972939 | 4.051818 | 3.500570 | 0.001454 | 0.001562 | 0.001282 |
| karma_repo_subrule.test | RUN | 1.659414 | 8.081201 | 8.190810 | 0.001020 | 0.001021 | 0.000911 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.004× | 1.001×, 1.007× | 0.968× |
| clang | 1.003× | 1.007×, 0.999× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000844s | 0.000846s | 0.000858s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000865s | 0.000855s | 0.000868s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000832s | 0.000826s | 0.000822s | byte equality observed |
| qi_repo_confix.test | 10 | 0.000859s | 0.000895s | 0.000879s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000818s | 0.000855s | 0.000833s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.000941s | 0.000892s | 0.000956s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000828s | 0.000852s | 0.000834s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000864s | 0.000870s | 0.000875s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
