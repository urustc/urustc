# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.939580 | 5.518358 | 7.792240 | 0.002144 | 0.002116 | 0.002128 |
| qi_repo_confix.test | RUN | 1.999166 | 7.153306 | 8.311139 | 0.002038 | 0.002117 | 0.002344 |
| qi_repo_distinct.test | RUN | 1.482878 | 3.833574 | 5.354662 | 0.002013 | 0.002171 | 0.002009 |
| qi_repo_subrule.test | RUN | 4.396067 | 17.197075 | 19.976603 | 0.001631 | 0.001676 | 0.001618 |
| qi_repo_keywords.test | RUN | 4.160934 | 17.001554 | 19.946589 | 0.001569 | 0.001765 | 0.001650 |
| qi_repo_seek.test | RUN | 1.758352 | 6.151603 | 6.315332 | 0.001972 | 0.002001 | 0.002055 |
| karma_repo_confix.test | RUN | 1.519045 | 6.013004 | 6.170279 | 0.002219 | 0.002202 | 0.002314 |
| karma_repo_subrule.test | RUN | 2.281226 | 10.754118 | 12.066830 | 0.001470 | 0.001689 | 0.001486 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 1.008×, 0.993× | 1.013× |
| clang | 0.999× | 0.989×, 1.010× | 0.984× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.001509s | 0.001490s | 0.001496s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.001528s | 0.001509s | 0.001539s | byte equality observed |
| qi_repo_advance.test | 10 | 0.001433s | 0.001450s | 0.001472s | byte equality observed |
| qi_repo_confix.test | 9 | 0.001674s | 0.001676s | 0.001674s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.001471s | 0.001476s | 0.001446s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001666s | 0.001643s | 0.001627s | byte equality observed |
| qi_repo_seek.test | 10 | 0.001450s | 0.001468s | 0.001445s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.001552s | 0.001529s | 0.001543s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
