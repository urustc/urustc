# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.500195 | 4.040196 | 5.204956 | 0.001720 | 0.001690 | 0.001509 |
| qi_repo_confix.test | RUN | 1.590940 | 5.313702 | 5.604161 | 0.001808 | 0.002048 | 0.001870 |
| qi_repo_distinct.test | RUN | 1.117885 | 2.860636 | 3.571146 | 0.001831 | 0.001760 | 0.001556 |
| qi_repo_subrule.test | RUN | 3.339898 | 12.818190 | 15.828513 | 0.001482 | 0.001413 | 0.001848 |
| qi_repo_keywords.test | RUN | 3.231890 | 12.968405 | 14.720827 | 0.001559 | 0.001419 | 0.001326 |
| qi_repo_seek.test | RUN | 1.238050 | 4.432104 | 4.221169 | 0.001611 | 0.001856 | 0.001729 |
| karma_repo_confix.test | RUN | 1.142445 | 4.381531 | 4.159335 | 0.001745 | 0.001890 | 0.001776 |
| karma_repo_subrule.test | RUN | 1.831682 | 8.173641 | 7.160192 | 0.001316 | 0.001278 | 0.001370 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.014×† | 1.090×, 0.939× | 1.059× |
| clang | 0.995× | 1.000×, 0.990× | 0.977× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.001002s | 0.001026s | 0.000997s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.001040s | 0.001024s | 0.001035s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000995s | 0.001064s | 0.000988s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001118s | 0.001127s | 0.001103s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000996s | 0.001003s | 0.001004s | byte equality observed |
| qi_repo_keywords.test | 8 | 0.001125s | 0.001104s | 0.001087s | byte equality observed |
| qi_repo_seek.test | 10 | 0.001008s | 0.001023s | 0.000984s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.001052s | 0.001041s | 0.001048s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
