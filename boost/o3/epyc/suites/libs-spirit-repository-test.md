# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.498829 | 4.090283 | 5.161101 | 0.001697 | 0.001674 | 0.001744 |
| qi_repo_confix.test | RUN | 1.561264 | 5.238707 | 5.567235 | 0.001980 | 0.002011 | 0.001828 |
| qi_repo_distinct.test | RUN | 1.129490 | 2.867204 | 3.569561 | 0.001767 | 0.001840 | 0.001634 |
| qi_repo_subrule.test | RUN | 3.560367 | 13.716150 | 15.238087 | 0.001838 | 0.001845 | 0.001694 |
| qi_repo_keywords.test | RUN | 3.461583 | 12.125668 | 14.430713 | 0.001638 | 0.001431 | 0.001296 |
| qi_repo_seek.test | RUN | 1.279596 | 4.393625 | 4.184507 | 0.001529 | 0.001807 | 0.001733 |
| karma_repo_confix.test | RUN | 1.176891 | 4.317940 | 4.151576 | 0.001648 | 0.001815 | 0.001579 |
| karma_repo_subrule.test | RUN | 1.854199 | 8.153357 | 7.404433 | 0.001464 | 0.001311 | 0.001306 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003×† | 0.927×, 1.080× | 0.951× |
| clang | 1.006×† | 0.996×, 1.016× | 1.070× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.001009s | 0.001037s | 0.001023s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.001019s | 0.001050s | 0.001021s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000983s | 0.000983s | 0.000990s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001129s | 0.001151s | 0.001132s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000987s | 0.000972s | 0.000956s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001102s | 0.001109s | 0.001112s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000982s | 0.000977s | 0.000977s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.001022s | 0.001026s | 0.001047s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
