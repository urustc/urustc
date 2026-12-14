# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.250760 | 3.654856 | 4.340755 | 0.001394 | 0.001208 | 0.001205 |
| qi_repo_confix.test | RUN | 1.297951 | 4.811996 | 4.768514 | 0.001384 | 0.001290 | 0.001362 |
| qi_repo_distinct.test | RUN | 0.944041 | 2.552343 | 2.937282 | 0.001353 | 0.001276 | 0.001048 |
| qi_repo_subrule.test | RUN | 3.098518 | 13.052328 | 13.783614 | 0.001511 | 0.001407 | 0.001474 |
| qi_repo_keywords.test | RUN | 2.793441 | 12.194683 | 12.776751 | 0.001098 | 0.001008 | 0.000964 |
| qi_repo_seek.test | RUN | 1.033794 | 3.986734 | 3.458551 | 0.001277 | 0.001376 | 0.001160 |
| karma_repo_confix.test | RUN | 0.952677 | 3.963558 | 3.461213 | 0.001387 | 0.001355 | 0.001205 |
| karma_repo_subrule.test | RUN | 1.680594 | 6.447048 | 6.304522 | 0.000935 | 0.001088 | 0.000950 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.987× | 0.997×, 0.977× | 0.985× |
| clang | 0.991× | 0.989×, 0.992× | 1.011× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000841s | 0.000835s | 0.000834s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000848s | 0.000820s | 0.000831s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000796s | 0.000827s | 0.000797s | byte equality observed |
| qi_repo_confix.test | 10 | 0.000854s | 0.000849s | 0.000852s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000784s | 0.000785s | 0.000794s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.000933s | 0.000883s | 0.000891s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000813s | 0.000826s | 0.000804s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000872s | 0.000854s | 0.000856s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
