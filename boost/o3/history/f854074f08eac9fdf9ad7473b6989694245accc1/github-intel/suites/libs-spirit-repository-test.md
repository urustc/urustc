# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.228481 | 3.666125 | 4.226253 | 0.001198 | 0.001173 | 0.001244 |
| qi_repo_confix.test | RUN | 1.289701 | 4.794991 | 4.669789 | 0.001324 | 0.001353 | 0.001149 |
| qi_repo_distinct.test | RUN | 0.921564 | 2.524729 | 2.860994 | 0.001224 | 0.001389 | 0.001193 |
| qi_repo_subrule.test | RUN | 2.929688 | 11.744019 | 13.378296 | 0.001166 | 0.001005 | 0.001228 |
| qi_repo_keywords.test | RUN | 2.870581 | 11.905627 | 10.785339 | 0.001034 | 0.001013 | 0.000954 |
| qi_repo_seek.test | RUN | 1.028150 | 3.995527 | 3.365206 | 0.001220 | 0.001408 | 0.001261 |
| karma_repo_confix.test | RUN | 0.947604 | 3.963813 | 3.427493 | 0.001377 | 0.001292 | 0.001108 |
| karma_repo_subrule.test | RUN | 1.481186 | 7.325919 | 7.923602 | 0.000927 | 0.000932 | 0.000834 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 0.990×, 1.015× | 1.009× |
| clang | 0.983× | 0.979×, 0.986× | 1.016× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000833s | 0.000842s | 0.000823s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000874s | 0.000831s | 0.000856s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000827s | 0.000804s | 0.000783s | byte equality observed |
| qi_repo_confix.test | 10 | 0.000844s | 0.000856s | 0.000849s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000791s | 0.000808s | 0.000815s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.000923s | 0.000906s | 0.000910s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000827s | 0.000804s | 0.000795s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000855s | 0.000854s | 0.000852s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
