# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.196233 | 3.624139 | 4.270662 | 0.001197 | 0.001271 | 0.001254 |
| qi_repo_confix.test | RUN | 1.260181 | 4.816306 | 4.625645 | 0.001170 | 0.001368 | 0.001086 |
| qi_repo_distinct.test | RUN | 0.902727 | 2.521889 | 2.920096 | 0.001363 | 0.001404 | 0.001187 |
| qi_repo_subrule.test | RUN | 2.813003 | 11.737115 | 11.878278 | 0.001181 | 0.001007 | 0.001005 |
| qi_repo_keywords.test | RUN | 2.725751 | 11.925970 | 12.220489 | 0.001033 | 0.001016 | 0.001043 |
| qi_repo_seek.test | RUN | 1.000189 | 3.979409 | 3.402747 | 0.001174 | 0.001372 | 0.001299 |
| karma_repo_confix.test | RUN | 0.923405 | 3.972053 | 3.427239 | 0.001328 | 0.001239 | 0.001335 |
| karma_repo_subrule.test | RUN | 1.519641 | 7.400715 | 7.470756 | 0.000953 | 0.000924 | 0.000903 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.005× | 1.000×, 1.009× | 0.990× |
| clang | 0.991× | 1.000×, 0.982× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000805s | 0.000825s | 0.000841s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000834s | 0.000818s | 0.000815s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000795s | 0.000787s | 0.000796s | byte equality observed |
| qi_repo_confix.test | 10 | 0.000839s | 0.000834s | 0.000823s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000799s | 0.000799s | 0.000773s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.000888s | 0.000895s | 0.000893s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000803s | 0.000794s | 0.000787s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000843s | 0.000858s | 0.000851s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
