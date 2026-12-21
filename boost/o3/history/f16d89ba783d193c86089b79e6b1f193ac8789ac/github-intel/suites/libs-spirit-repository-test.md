# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.216486 | 3.674001 | 4.377601 | 0.001194 | 0.001305 | 0.001382 |
| qi_repo_confix.test | RUN | 1.279791 | 4.814088 | 4.646457 | 0.001372 | 0.001361 | 0.001242 |
| qi_repo_distinct.test | RUN | 0.920401 | 2.538825 | 2.929540 | 0.001300 | 0.001353 | 0.001274 |
| qi_repo_subrule.test | RUN | 2.878021 | 12.756275 | 12.154078 | 0.001340 | 0.001500 | 0.001012 |
| qi_repo_keywords.test | RUN | 2.771574 | 12.062173 | 12.467683 | 0.001037 | 0.000995 | 0.001075 |
| qi_repo_seek.test | RUN | 1.026632 | 4.015324 | 3.467874 | 0.001346 | 0.001222 | 0.001331 |
| karma_repo_confix.test | RUN | 0.944957 | 3.869286 | 3.471997 | 0.001217 | 0.001364 | 0.001416 |
| karma_repo_subrule.test | RUN | 1.533750 | 6.362537 | 7.628816 | 0.000927 | 0.000930 | 0.000918 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.012× | 1.010×, 1.015× | 1.000× |
| clang | 0.986× | 0.987×, 0.986× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000828s | 0.000857s | 0.000823s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000863s | 0.000878s | 0.000847s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000800s | 0.000798s | 0.000817s | byte equality observed |
| qi_repo_confix.test | 10 | 0.000862s | 0.000855s | 0.000862s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000796s | 0.000812s | 0.000799s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.000910s | 0.000915s | 0.000916s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000823s | 0.000824s | 0.000802s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000861s | 0.000877s | 0.000845s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
