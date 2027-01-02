# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.130095 | 3.562564 | 3.958761 | 0.001619 | 0.001786 | 0.001668 |
| qi_repo_confix.test | RUN | 1.191969 | 4.596679 | 4.339498 | 0.001740 | 0.002078 | 0.001781 |
| qi_repo_distinct.test | RUN | 0.859546 | 2.434257 | 2.669613 | 0.001694 | 0.001738 | 0.001727 |
| qi_repo_subrule.test | RUN | 2.708798 | 11.766016 | 12.944383 | 0.001748 | 0.001563 | 0.001700 |
| qi_repo_keywords.test | RUN | 2.546722 | 12.184337 | 10.401170 | 0.001555 | 0.001569 | 0.001418 |
| qi_repo_seek.test | RUN | 0.945690 | 3.854307 | 3.255797 | 0.001665 | 0.001745 | 0.001694 |
| karma_repo_confix.test | RUN | 0.892941 | 3.756481 | 3.183577 | 0.001558 | 0.001957 | 0.001802 |
| karma_repo_subrule.test | RUN | 1.553882 | 7.720602 | 7.631891 | 0.001350 | 0.001434 | 0.001270 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.040× | 1.044×, 1.035× | 0.960× |
| clang | 1.016×† | 0.984×, 1.048× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000904s | 0.000948s | 0.000970s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000928s | 0.000957s | 0.000986s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000895s | 0.000908s | 0.000935s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001016s | 0.001005s | 0.001079s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000900s | 0.000884s | 0.000925s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001025s | 0.000983s | 0.001084s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000908s | 0.000872s | 0.000943s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000952s | 0.000950s | 0.001067s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
