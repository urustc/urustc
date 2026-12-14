# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.965126 | 5.537891 | 7.835411 | 0.002032 | 0.002080 | 0.002096 |
| qi_repo_confix.test | RUN | 2.023495 | 7.236544 | 8.383499 | 0.002147 | 0.002301 | 0.002146 |
| qi_repo_distinct.test | RUN | 1.494692 | 3.899619 | 5.397336 | 0.002074 | 0.002109 | 0.002108 |
| qi_repo_subrule.test | RUN | 4.770361 | 18.445220 | 20.036743 | 0.002302 | 0.002319 | 0.001559 |
| qi_repo_keywords.test | RUN | 4.337710 | 17.537533 | 19.900564 | 0.001798 | 0.001647 | 0.001588 |
| qi_repo_seek.test | RUN | 1.759439 | 6.069976 | 6.496900 | 0.002032 | 0.002102 | 0.001876 |
| karma_repo_confix.test | RUN | 1.543228 | 5.981444 | 6.065630 | 0.002134 | 0.001993 | 0.001821 |
| karma_repo_subrule.test | RUN | 2.197730 | 9.332493 | 11.907391 | 0.001542 | 0.001614 | 0.001399 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.994× | 0.983×, 1.004× | 1.002× |
| clang | 0.993× | 0.998×, 0.987× | 1.019× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 9 | 0.001488s | 0.001492s | 0.001485s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.001538s | 0.001561s | 0.001515s | byte equality observed |
| qi_repo_advance.test | 10 | 0.001446s | 0.001456s | 0.001476s | byte equality observed |
| qi_repo_confix.test | 7 | 0.001689s | 0.001679s | 0.001683s | byte equality observed |
| qi_repo_distinct.test | 8 | 0.001431s | 0.001458s | 0.001458s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001675s | 0.001603s | 0.001626s | byte equality observed |
| qi_repo_seek.test | 10 | 0.001463s | 0.001455s | 0.001432s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.001543s | 0.001520s | 0.001550s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
