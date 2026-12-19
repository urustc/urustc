# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.180991 | 3.677202 | 4.404578 | 0.001306 | 0.001356 | 0.001306 |
| qi_repo_confix.test | RUN | 1.229126 | 4.855347 | 4.776819 | 0.001335 | 0.001436 | 0.001389 |
| qi_repo_distinct.test | RUN | 0.897038 | 2.561313 | 2.966027 | 0.001228 | 0.001386 | 0.001254 |
| qi_repo_subrule.test | RUN | 2.712493 | 13.035908 | 12.271971 | 0.000985 | 0.001526 | 0.001031 |
| qi_repo_keywords.test | RUN | 2.641080 | 12.378048 | 12.539968 | 0.001009 | 0.001095 | 0.001050 |
| qi_repo_seek.test | RUN | 0.988359 | 3.999092 | 3.454905 | 0.001108 | 0.001464 | 0.001498 |
| karma_repo_confix.test | RUN | 0.916435 | 3.967319 | 3.508238 | 0.001329 | 0.001404 | 0.001364 |
| karma_repo_subrule.test | RUN | 1.495449 | 6.511348 | 7.653192 | 0.000887 | 0.001063 | 0.000965 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.004× | 0.992×, 1.017× | 1.009× |
| clang | 0.994× | 0.994×, 0.994× | 0.989× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000807s | 0.000817s | 0.000815s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000853s | 0.000809s | 0.000861s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000810s | 0.000793s | 0.000802s | byte equality observed |
| qi_repo_confix.test | 10 | 0.000864s | 0.000850s | 0.000849s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000820s | 0.000823s | 0.000791s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.000892s | 0.000904s | 0.000905s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000803s | 0.000805s | 0.000803s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000843s | 0.000845s | 0.000876s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
