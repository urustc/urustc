# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 2.035025 | 5.684927 | 7.856695 | 0.001918 | 0.001977 | 0.002048 |
| qi_repo_confix.test | RUN | 2.115145 | 7.503835 | 8.361675 | 0.001984 | 0.002558 | 0.002180 |
| qi_repo_distinct.test | RUN | 1.558210 | 3.941731 | 5.452939 | 0.002170 | 0.002143 | 0.002102 |
| qi_repo_subrule.test | RUN | 4.642516 | 17.856193 | 20.780013 | 0.001734 | 0.002208 | 0.001739 |
| qi_repo_keywords.test | RUN | 4.527346 | 17.713743 | 20.796792 | 0.001787 | 0.001764 | 0.001648 |
| qi_repo_seek.test | RUN | 1.704450 | 6.219724 | 6.295920 | 0.001829 | 0.002192 | 0.002221 |
| karma_repo_confix.test | RUN | 1.566971 | 6.132805 | 6.175487 | 0.002045 | 0.002013 | 0.001848 |
| karma_repo_subrule.test | RUN | 2.448001 | 10.583614 | 12.666586 | 0.001582 | 0.001670 | 0.001577 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.009× | 1.014×, 1.004× | 0.994× |
| clang | 1.013× | 1.022×, 1.004× | 1.016× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.001523s | 0.001541s | 0.001521s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.001568s | 0.001558s | 0.001574s | byte equality observed |
| qi_repo_advance.test | 10 | 0.001480s | 0.001471s | 0.001505s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001670s | 0.001675s | 0.001686s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.001506s | 0.001462s | 0.001510s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001694s | 0.001694s | 0.001662s | byte equality observed |
| qi_repo_seek.test | 10 | 0.001468s | 0.001549s | 0.001501s | byte equality observed |
| qi_repo_subrule.test | 9 | 0.001581s | 0.001587s | 0.001596s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
