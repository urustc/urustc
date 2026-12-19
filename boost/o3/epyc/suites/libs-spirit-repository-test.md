# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.044958 | 3.095082 | 3.693590 | 0.001662 | 0.001587 | 0.001580 |
| qi_repo_confix.test | RUN | 1.103642 | 4.069168 | 4.006034 | 0.001688 | 0.001819 | 0.001660 |
| qi_repo_distinct.test | RUN | 0.794518 | 2.187097 | 2.479204 | 0.001625 | 0.001613 | 0.001546 |
| qi_repo_subrule.test | RUN | 2.456545 | 10.995826 | 11.949178 | 0.001566 | 0.001708 | 0.001682 |
| qi_repo_keywords.test | RUN | 2.349866 | 10.567582 | 9.753069 | 0.001356 | 0.001256 | 0.001392 |
| qi_repo_seek.test | RUN | 0.898504 | 3.322391 | 3.078269 | 0.001465 | 0.001601 | 0.001445 |
| karma_repo_confix.test | RUN | 0.838575 | 3.319472 | 3.103378 | 0.001458 | 0.001649 | 0.001628 |
| karma_repo_subrule.test | RUN | 1.264912 | 5.695145 | 6.982536 | 0.001262 | 0.001228 | 0.001122 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.019×† | 0.993×, 1.044× | 0.983× |
| clang | 0.998× | 0.993×, 1.003× | 1.037× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000902s | 0.000921s | 0.000915s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000932s | 0.000929s | 0.000938s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000887s | 0.000892s | 0.000879s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001004s | 0.000992s | 0.001002s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000887s | 0.000866s | 0.000864s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001007s | 0.000991s | 0.000981s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000884s | 0.000891s | 0.000907s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000946s | 0.000917s | 0.000951s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
