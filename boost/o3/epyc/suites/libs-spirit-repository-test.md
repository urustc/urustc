# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.125566 | 3.316765 | 3.756153 | 0.001674 | 0.001693 | 0.001655 |
| qi_repo_confix.test | RUN | 1.210597 | 4.259009 | 4.117778 | 0.001752 | 0.001813 | 0.001704 |
| qi_repo_distinct.test | RUN | 0.860383 | 2.319468 | 2.491060 | 0.002277 | 0.001701 | 0.001631 |
| qi_repo_subrule.test | RUN | 2.695261 | 10.425132 | 12.266303 | 0.001720 | 0.001414 | 0.001784 |
| qi_repo_keywords.test | RUN | 2.532149 | 10.594635 | 10.007697 | 0.001507 | 0.001307 | 0.001379 |
| qi_repo_seek.test | RUN | 0.964708 | 3.469465 | 3.092509 | 0.001694 | 0.001727 | 0.001662 |
| karma_repo_confix.test | RUN | 0.910723 | 3.461540 | 3.042396 | 0.001554 | 0.001708 | 0.001624 |
| karma_repo_subrule.test | RUN | 1.453012 | 6.678224 | 7.085009 | 0.001209 | 0.001163 | 0.001216 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.009× | 0.994×, 1.024× | 0.981× |
| clang | 0.988× | 1.000×, 0.976× | 1.021× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000932s | 0.000985s | 0.000916s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000969s | 0.001006s | 0.000938s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000935s | 0.000955s | 0.000869s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001024s | 0.001095s | 0.001006s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000894s | 0.000941s | 0.000894s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001044s | 0.001073s | 0.001016s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000906s | 0.000949s | 0.000886s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000977s | 0.000989s | 0.000961s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
