# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.439826 | 4.220395 | 4.797553 | 0.001603 | 0.001906 | 0.001616 |
| qi_repo_confix.test | RUN | 1.515047 | 5.441638 | 5.251475 | 0.001648 | 0.001789 | 0.001554 |
| qi_repo_distinct.test | RUN | 1.081775 | 2.913286 | 3.230358 | 0.001741 | 0.001746 | 0.001563 |
| qi_repo_subrule.test | RUN | 3.392878 | 14.991578 | 15.539127 | 0.001281 | 0.001784 | 0.001705 |
| qi_repo_keywords.test | RUN | 3.411760 | 14.300464 | 12.806973 | 0.001341 | 0.001309 | 0.001221 |
| qi_repo_seek.test | RUN | 1.237668 | 4.512762 | 3.830884 | 0.001503 | 0.001837 | 0.001421 |
| karma_repo_confix.test | RUN | 1.140787 | 4.509498 | 3.848205 | 0.001586 | 0.001659 | 0.001481 |
| karma_repo_subrule.test | RUN | 1.917913 | 7.395950 | 9.006385 | 0.001236 | 0.001246 | 0.001107 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.959×† | 0.983×, 0.935× | 0.976× |
| clang | 0.982× | 0.970×, 0.994× | 0.990× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000913s | 0.000906s | 0.000899s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000955s | 0.000927s | 0.000904s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000896s | 0.000889s | 0.000896s | byte equality observed |
| qi_repo_confix.test | 10 | 0.000955s | 0.000939s | 0.000974s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000894s | 0.000896s | 0.000923s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001034s | 0.001006s | 0.000982s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000931s | 0.000878s | 0.000904s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000950s | 0.000967s | 0.000948s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
