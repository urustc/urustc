# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 2.002619 | 5.596058 | 7.844768 | 0.002010 | 0.001988 | 0.001845 |
| qi_repo_confix.test | RUN | 2.049574 | 7.209342 | 8.329479 | 0.001994 | 0.002187 | 0.002292 |
| qi_repo_distinct.test | RUN | 1.497009 | 3.913754 | 5.303946 | 0.002088 | 0.002091 | 0.002088 |
| qi_repo_subrule.test | RUN | 4.496220 | 18.508597 | 22.915193 | 0.002289 | 0.002085 | 0.002220 |
| qi_repo_keywords.test | RUN | 4.453994 | 17.554043 | 21.169360 | 0.001728 | 0.001680 | 0.001718 |
| qi_repo_seek.test | RUN | 1.686245 | 6.048013 | 6.346130 | 0.002134 | 0.002150 | 0.002093 |
| karma_repo_confix.test | RUN | 1.536955 | 5.969136 | 6.296804 | 0.001984 | 0.002020 | 0.001804 |
| karma_repo_subrule.test | RUN | 2.384866 | 9.343427 | 10.000407 | 0.001578 | 0.001470 | 0.001514 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.985× | 0.972×, 0.998× | 1.022× |
| clang | 0.986× | 0.990×, 0.982× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.001486s | 0.001503s | 0.001457s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.001538s | 0.001500s | 0.001533s | byte equality observed |
| qi_repo_advance.test | 10 | 0.001480s | 0.001422s | 0.001465s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001707s | 0.001651s | 0.001680s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.001446s | 0.001435s | 0.001446s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001655s | 0.001654s | 0.001609s | byte equality observed |
| qi_repo_seek.test | 10 | 0.001471s | 0.001450s | 0.001460s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.001552s | 0.001513s | 0.001525s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
