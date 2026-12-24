# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.852874 | 5.391540 | 6.707068 | 0.002224 | 0.002259 | 0.002194 |
| qi_repo_confix.test | RUN | 1.935863 | 6.999880 | 7.272946 | 0.002207 | 0.002404 | 0.002395 |
| qi_repo_distinct.test | RUN | 1.412736 | 3.712421 | 4.627832 | 0.002140 | 0.002184 | 0.002113 |
| qi_repo_subrule.test | RUN | 4.243656 | 16.567071 | 20.673221 | 0.002194 | 0.001766 | 0.002328 |
| qi_repo_keywords.test | RUN | 4.026220 | 16.865973 | 16.591343 | 0.001790 | 0.001829 | 0.001761 |
| qi_repo_seek.test | RUN | 1.594748 | 5.763914 | 5.482293 | 0.001946 | 0.002276 | 0.002071 |
| karma_repo_confix.test | RUN | 1.457566 | 5.529743 | 5.397879 | 0.002214 | 0.002110 | 0.002145 |
| karma_repo_subrule.test | RUN | 2.263782 | 10.523533 | 11.786743 | 0.001670 | 0.001690 | 0.001582 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.993× | 0.999×, 0.987× | 1.011× |
| clang | 0.993× | 0.976×, 1.010× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.001528s | 0.001514s | 0.001532s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.001569s | 0.001506s | 0.001536s | byte equality observed |
| qi_repo_advance.test | 10 | 0.001477s | 0.001490s | 0.001471s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001727s | 0.001729s | 0.001745s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.001501s | 0.001485s | 0.001450s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001687s | 0.001648s | 0.001641s | byte equality observed |
| qi_repo_seek.test | 10 | 0.001497s | 0.001503s | 0.001459s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.001566s | 0.001555s | 0.001592s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
