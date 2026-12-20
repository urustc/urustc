# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.492738 | 4.212710 | 5.353029 | 0.001668 | 0.001733 | 0.001718 |
| qi_repo_confix.test | RUN | 1.519526 | 5.378893 | 5.772106 | 0.001725 | 0.001946 | 0.001852 |
| qi_repo_distinct.test | RUN | 1.116621 | 2.919503 | 3.609200 | 0.001694 | 0.001790 | 0.001805 |
| qi_repo_subrule.test | RUN | 3.377563 | 14.483883 | 16.398429 | 0.001437 | 0.001900 | 0.001882 |
| qi_repo_keywords.test | RUN | 3.328718 | 13.593410 | 15.262633 | 0.001514 | 0.001400 | 0.001434 |
| qi_repo_seek.test | RUN | 1.265617 | 4.514884 | 4.299888 | 0.001817 | 0.001845 | 0.001805 |
| karma_repo_confix.test | RUN | 1.161379 | 4.489486 | 4.262939 | 0.001890 | 0.001726 | 0.001798 |
| karma_repo_subrule.test | RUN | 1.853715 | 7.604570 | 7.562358 | 0.001317 | 0.001311 | 0.001391 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.995×† | 1.001×, 0.989× | 1.139× |
| clang | 1.036×† | 1.077×, 0.996× | 0.925× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.001010s | 0.001059s | 0.001092s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.001031s | 0.001073s | 0.001126s | byte equality observed |
| qi_repo_advance.test | 10 | 0.001017s | 0.000996s | 0.001049s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001133s | 0.001153s | 0.001237s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.001062s | 0.000986s | 0.001096s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001122s | 0.001115s | 0.001211s | byte equality observed |
| qi_repo_seek.test | 10 | 0.001057s | 0.000993s | 0.001072s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.001058s | 0.001045s | 0.001124s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
