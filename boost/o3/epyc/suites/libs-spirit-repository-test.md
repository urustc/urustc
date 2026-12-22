# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.491111 | 4.192198 | 5.442398 | 0.001852 | 0.001832 | 0.001901 |
| qi_repo_confix.test | RUN | 1.550035 | 5.437377 | 5.880885 | 0.001818 | 0.002102 | 0.001981 |
| qi_repo_distinct.test | RUN | 1.131042 | 2.915241 | 3.731234 | 0.001840 | 0.001810 | 0.001637 |
| qi_repo_subrule.test | RUN | 3.490322 | 13.208203 | 16.680031 | 0.001874 | 0.001520 | 0.002042 |
| qi_repo_keywords.test | RUN | 3.223786 | 13.547004 | 15.494722 | 0.001692 | 0.001591 | 0.001427 |
| qi_repo_seek.test | RUN | 1.254820 | 4.597086 | 4.379948 | 0.001692 | 0.001880 | 0.001810 |
| karma_repo_confix.test | RUN | 1.140433 | 4.502650 | 4.343617 | 0.002233 | 0.001773 | 0.001750 |
| karma_repo_subrule.test | RUN | 1.905582 | 8.619798 | 7.764719 | 0.001347 | 0.001417 | 0.001447 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.029× | 1.037×, 1.020× | 0.971× |
| clang | 0.997× | 0.984×, 1.010× | 1.008× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.001151s | 0.001142s | 0.001182s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.001176s | 0.001195s | 0.001192s | byte equality observed |
| qi_repo_advance.test | 10 | 0.001116s | 0.001148s | 0.001144s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001291s | 0.001294s | 0.001339s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.001133s | 0.001127s | 0.001135s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001272s | 0.001259s | 0.001260s | byte equality observed |
| qi_repo_seek.test | 10 | 0.001131s | 0.001156s | 0.001146s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.001200s | 0.001229s | 0.001149s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
