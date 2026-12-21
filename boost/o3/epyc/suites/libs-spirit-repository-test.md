# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.977843 | 5.628393 | 7.742721 | 0.001966 | 0.002020 | 0.001653 |
| qi_repo_confix.test | RUN | 2.067887 | 7.254794 | 8.261867 | 0.002336 | 0.002401 | 0.002358 |
| qi_repo_distinct.test | RUN | 1.555643 | 3.963725 | 5.398383 | 0.002090 | 0.002171 | 0.002082 |
| qi_repo_subrule.test | RUN | 4.767545 | 17.244311 | 20.634611 | 0.002264 | 0.001675 | 0.002194 |
| qi_repo_keywords.test | RUN | 4.471951 | 17.450398 | 19.923204 | 0.001609 | 0.001638 | 0.001568 |
| qi_repo_seek.test | RUN | 1.667592 | 6.237910 | 6.273937 | 0.001749 | 0.002269 | 0.002092 |
| karma_repo_confix.test | RUN | 1.533987 | 6.175122 | 6.051880 | 0.002171 | 0.002198 | 0.001801 |
| karma_repo_subrule.test | RUN | 2.179262 | 10.814506 | 11.877835 | 0.001410 | 0.001684 | 0.001580 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.994× | 0.984×, 1.003× | 0.978× |
| clang | 1.002× | 0.998×, 1.006× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.001524s | 0.001536s | 0.001508s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.001524s | 0.001542s | 0.001526s | byte equality observed |
| qi_repo_advance.test | 10 | 0.001444s | 0.001458s | 0.001437s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001694s | 0.001653s | 0.001659s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.001431s | 0.001438s | 0.001466s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001660s | 0.001645s | 0.001646s | byte equality observed |
| qi_repo_seek.test | 10 | 0.001468s | 0.001464s | 0.001451s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.001542s | 0.001527s | 0.001559s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
