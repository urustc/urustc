# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.208428 | 3.562725 | 4.140644 | 0.001262 | 0.001258 | 0.001110 |
| qi_repo_confix.test | RUN | 1.278125 | 4.757869 | 4.551918 | 0.001212 | 0.001324 | 0.001257 |
| qi_repo_distinct.test | RUN | 0.909943 | 2.507448 | 2.801913 | 0.001373 | 0.001221 | 0.001091 |
| qi_repo_subrule.test | RUN | 2.911650 | 12.863784 | 12.130943 | 0.001331 | 0.001370 | 0.001003 |
| qi_repo_keywords.test | RUN | 2.866434 | 10.852212 | 11.183234 | 0.001017 | 0.001022 | 0.000998 |
| qi_repo_seek.test | RUN | 1.001639 | 3.950691 | 3.349994 | 0.001056 | 0.001248 | 0.001119 |
| karma_repo_confix.test | RUN | 0.931879 | 3.891492 | 3.330636 | 0.001136 | 0.001387 | 0.001090 |
| karma_repo_subrule.test | RUN | 1.466439 | 7.570461 | 7.345989 | 0.000928 | 0.000883 | 0.000912 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.021× | 1.001×, 1.041× | 0.990× |
| clang | 0.994× | 1.010×, 0.977× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000797s | 0.000852s | 0.000800s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000849s | 0.000857s | 0.000831s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000781s | 0.000812s | 0.000779s | byte equality observed |
| qi_repo_confix.test | 10 | 0.000833s | 0.000887s | 0.000830s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000778s | 0.000820s | 0.000772s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.000898s | 0.000881s | 0.000890s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000801s | 0.000846s | 0.000790s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000850s | 0.000842s | 0.000854s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
