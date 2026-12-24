# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.937246 | 5.518211 | 7.664201 | 0.001862 | 0.001928 | 0.001946 |
| qi_repo_confix.test | RUN | 2.017932 | 7.060618 | 8.144220 | 0.001994 | 0.002292 | 0.002122 |
| qi_repo_distinct.test | RUN | 1.498017 | 3.856095 | 5.349576 | 0.002083 | 0.002126 | 0.001728 |
| qi_repo_subrule.test | RUN | 4.487848 | 17.688965 | 22.521715 | 0.002162 | 0.001599 | 0.002220 |
| qi_repo_keywords.test | RUN | 4.161556 | 16.815574 | 20.531546 | 0.001549 | 0.001677 | 0.001455 |
| qi_repo_seek.test | RUN | 1.663689 | 6.063158 | 6.115646 | 0.001860 | 0.002110 | 0.002060 |
| karma_repo_confix.test | RUN | 1.577605 | 6.073295 | 6.072968 | 0.002010 | 0.002221 | 0.002068 |
| karma_repo_subrule.test | RUN | 2.278036 | 9.910099 | 9.747508 | 0.001409 | 0.001447 | 0.001523 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.996× | 1.002×, 0.991× | 1.010× |
| clang | 0.993× | 1.003×, 0.984× | 1.019× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.001462s | 0.001450s | 0.001518s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.001511s | 0.001499s | 0.001501s | byte equality observed |
| qi_repo_advance.test | 10 | 0.001461s | 0.001450s | 0.001440s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001682s | 0.001664s | 0.001617s | byte equality observed |
| qi_repo_distinct.test | 9 | 0.001441s | 0.001403s | 0.001418s | byte equality observed |
| qi_repo_keywords.test | 7 | 0.001633s | 0.001610s | 0.001590s | byte equality observed |
| qi_repo_seek.test | 10 | 0.001426s | 0.001468s | 0.001408s | byte equality observed |
| qi_repo_subrule.test | 9 | 0.001530s | 0.001533s | 0.001512s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
