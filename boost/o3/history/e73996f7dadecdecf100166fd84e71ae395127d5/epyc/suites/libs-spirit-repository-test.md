# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.504430 | 4.123750 | 5.321000 | 0.001699 | 0.001983 | 0.001711 |
| qi_repo_confix.test | RUN | 1.608391 | 5.389144 | 5.754202 | 0.002004 | 0.002118 | 0.001808 |
| qi_repo_distinct.test | RUN | 1.145945 | 2.862465 | 3.675551 | 0.001837 | 0.001857 | 0.001703 |
| qi_repo_subrule.test | RUN | 3.421878 | 12.894302 | 14.352715 | 0.001469 | 0.001423 | 0.001478 |
| qi_repo_keywords.test | RUN | 3.352743 | 13.271398 | 14.557035 | 0.001456 | 0.001514 | 0.001505 |
| qi_repo_seek.test | RUN | 1.247947 | 4.472195 | 4.248798 | 0.002066 | 0.001892 | 0.001706 |
| karma_repo_confix.test | RUN | 1.159483 | 4.484866 | 4.230092 | 0.001712 | 0.001788 | 0.001776 |
| karma_repo_subrule.test | RUN | 1.871724 | 8.197395 | 8.854857 | 0.001359 | 0.001379 | 0.001282 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.927×† | 0.985×, 0.868× | 1.131× |
| clang | 1.049× | 1.049×, 1.050× | 1.022× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.001144s | 0.001025s | 0.001149s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.001164s | 0.001056s | 0.001154s | byte equality observed |
| qi_repo_advance.test | 10 | 0.001105s | 0.001010s | 0.001105s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001254s | 0.001129s | 0.001280s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.001120s | 0.000973s | 0.001124s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001273s | 0.001107s | 0.001260s | byte equality observed |
| qi_repo_seek.test | 10 | 0.001138s | 0.000987s | 0.001097s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.001151s | 0.001053s | 0.001194s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
