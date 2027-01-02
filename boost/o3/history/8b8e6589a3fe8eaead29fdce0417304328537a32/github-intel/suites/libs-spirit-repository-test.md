# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.183523 | 3.668206 | 4.241154 | 0.001373 | 0.001285 | 0.001245 |
| qi_repo_confix.test | RUN | 1.254229 | 4.875710 | 4.615871 | 0.001251 | 0.001507 | 0.001195 |
| qi_repo_distinct.test | RUN | 0.897081 | 2.573304 | 2.881251 | 0.001382 | 0.001356 | 0.001128 |
| qi_repo_subrule.test | RUN | 2.825960 | 13.109502 | 11.800238 | 0.001288 | 0.001511 | 0.000935 |
| qi_repo_keywords.test | RUN | 2.733310 | 12.368361 | 11.996767 | 0.000977 | 0.001112 | 0.000934 |
| qi_repo_seek.test | RUN | 0.992816 | 4.016930 | 3.412128 | 0.001186 | 0.001443 | 0.001178 |
| karma_repo_confix.test | RUN | 0.911458 | 3.962686 | 3.425102 | 0.001261 | 0.001288 | 0.001270 |
| karma_repo_subrule.test | RUN | 1.416403 | 6.571822 | 7.305291 | 0.000931 | 0.001022 | 0.000868 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.009× | 1.005×, 1.013× | 0.993× |
| clang | 0.998× | 0.993×, 1.003× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000824s | 0.000816s | 0.000807s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000839s | 0.000832s | 0.000849s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000784s | 0.000801s | 0.000802s | byte equality observed |
| qi_repo_confix.test | 10 | 0.000843s | 0.000832s | 0.000849s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000785s | 0.000800s | 0.000790s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.000916s | 0.000903s | 0.000912s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000788s | 0.000813s | 0.000808s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000842s | 0.000846s | 0.000855s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
