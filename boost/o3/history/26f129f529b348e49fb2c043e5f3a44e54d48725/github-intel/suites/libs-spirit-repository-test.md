# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.242766 | 3.659632 | 4.410304 | 0.001308 | 0.001201 | 0.001410 |
| qi_repo_confix.test | RUN | 1.289240 | 4.799950 | 4.821866 | 0.001275 | 0.001380 | 0.001444 |
| qi_repo_distinct.test | RUN | 0.918100 | 2.535144 | 2.883051 | 0.001410 | 0.001318 | 0.001348 |
| qi_repo_subrule.test | RUN | 3.003071 | 11.755070 | 13.673923 | 0.001370 | 0.001014 | 0.001400 |
| qi_repo_keywords.test | RUN | 2.860159 | 11.890555 | 11.352991 | 0.001033 | 0.001036 | 0.000992 |
| qi_repo_seek.test | RUN | 1.010905 | 3.937909 | 3.529537 | 0.001177 | 0.001367 | 0.001357 |
| karma_repo_confix.test | RUN | 0.929803 | 3.930345 | 3.520501 | 0.001219 | 0.001446 | 0.001341 |
| karma_repo_subrule.test | RUN | 1.481286 | 7.317240 | 8.175684 | 0.000930 | 0.001024 | 0.000986 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.983× | 0.973×, 0.993× | 0.985× |
| clang | 0.984× | 0.973×, 0.995× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000843s | 0.000808s | 0.000840s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000855s | 0.000841s | 0.000878s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000826s | 0.000815s | 0.000832s | byte equality observed |
| qi_repo_confix.test | 10 | 0.000888s | 0.000848s | 0.000849s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000831s | 0.000830s | 0.000816s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.000944s | 0.000924s | 0.000907s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000825s | 0.000803s | 0.000812s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000876s | 0.000857s | 0.000878s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
