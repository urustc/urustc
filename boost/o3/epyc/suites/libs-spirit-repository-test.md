# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.946614 | 5.388231 | 7.550955 | 0.001904 | 0.002035 | 0.002016 |
| qi_repo_confix.test | RUN | 2.033434 | 7.220204 | 8.286562 | 0.002308 | 0.002440 | 0.002238 |
| qi_repo_distinct.test | RUN | 1.513871 | 3.845426 | 5.266880 | 0.002056 | 0.002102 | 0.002041 |
| qi_repo_subrule.test | RUN | 4.675638 | 18.147288 | 20.150677 | 0.002214 | 0.002061 | 0.001565 |
| qi_repo_keywords.test | RUN | 4.438668 | 16.997646 | 19.939950 | 0.001674 | 0.001673 | 0.001586 |
| qi_repo_seek.test | RUN | 1.639928 | 5.995860 | 6.212755 | 0.001758 | 0.002046 | 0.002043 |
| karma_repo_confix.test | RUN | 1.507888 | 6.022636 | 5.961178 | 0.001870 | 0.002008 | 0.001936 |
| karma_repo_subrule.test | RUN | 2.174888 | 9.232318 | 11.732993 | 0.001728 | 0.001504 | 0.001548 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.042×† | 1.090×, 0.994× | 1.028× |
| clang | 1.051×† | 1.085×, 1.016× | 1.031× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.001439s | 0.001510s | 0.001480s | byte equality observed |
| karma_repo_subrule.test | 8 | 0.001497s | 0.001507s | 0.001576s | byte equality observed |
| qi_repo_advance.test | 10 | 0.001413s | 0.001452s | 0.001459s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001627s | 0.001662s | 0.001669s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.001423s | 0.001466s | 0.001420s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001652s | 0.001610s | 0.001639s | byte equality observed |
| qi_repo_seek.test | 10 | 0.001441s | 0.001431s | 0.001448s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.001524s | 0.001512s | 0.001543s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
