# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.219808 | 3.688967 | 4.339801 | 0.001244 | 0.001262 | 0.001253 |
| qi_repo_confix.test | RUN | 1.307891 | 4.874666 | 4.696037 | 0.001326 | 0.001464 | 0.001183 |
| qi_repo_distinct.test | RUN | 0.927316 | 2.580067 | 2.874618 | 0.001350 | 0.001412 | 0.001154 |
| qi_repo_subrule.test | RUN | 2.837869 | 12.089888 | 13.891757 | 0.001032 | 0.001042 | 0.001288 |
| qi_repo_keywords.test | RUN | 2.811918 | 12.161616 | 11.069739 | 0.001038 | 0.001022 | 0.000974 |
| qi_repo_seek.test | RUN | 1.025143 | 4.002974 | 3.495271 | 0.001334 | 0.001449 | 0.001240 |
| karma_repo_confix.test | RUN | 0.946354 | 3.993575 | 3.471169 | 0.001156 | 0.001356 | 0.001180 |
| karma_repo_subrule.test | RUN | 1.553495 | 7.580724 | 8.273562 | 0.000954 | 0.000957 | 0.000872 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.988× | 0.990×, 0.986× | 1.015× |
| clang | 0.982× | 0.985×, 0.979× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000834s | 0.000839s | 0.000826s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000853s | 0.000863s | 0.000838s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000828s | 0.000818s | 0.000804s | byte equality observed |
| qi_repo_confix.test | 10 | 0.000863s | 0.000871s | 0.000851s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000823s | 0.000828s | 0.000815s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.000955s | 0.000906s | 0.000905s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000828s | 0.000833s | 0.000801s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000865s | 0.000870s | 0.000872s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
