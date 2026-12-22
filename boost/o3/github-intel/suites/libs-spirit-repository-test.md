# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.276548 | 3.624097 | 4.316125 | 0.001698 | 0.001249 | 0.001374 |
| qi_repo_confix.test | RUN | 1.345652 | 4.846439 | 4.655256 | 0.001357 | 0.001488 | 0.001291 |
| qi_repo_distinct.test | RUN | 0.955535 | 2.540519 | 2.948572 | 0.001584 | 0.001552 | 0.001149 |
| qi_repo_subrule.test | RUN | 3.068645 | 11.781159 | 12.095241 | 0.001684 | 0.001345 | 0.001493 |
| qi_repo_keywords.test | RUN | 2.924042 | 11.954285 | 12.460999 | 0.001138 | 0.001025 | 0.001049 |
| qi_repo_seek.test | RUN | 1.054038 | 3.953748 | 3.478147 | 0.001337 | 0.001239 | 0.001247 |
| karma_repo_confix.test | RUN | 0.973056 | 3.955294 | 3.497646 | 0.001361 | 0.001278 | 0.001331 |
| karma_repo_subrule.test | RUN | 1.709028 | 7.336769 | 7.524919 | 0.001113 | 0.000972 | 0.000918 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.991× | 0.975×, 1.007× | 0.989× |
| clang | 0.999× | 1.013×, 0.985× | 1.008× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000817s | 0.000824s | 0.000853s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000836s | 0.000852s | 0.000835s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000834s | 0.000782s | 0.000804s | byte equality observed |
| qi_repo_confix.test | 10 | 0.000857s | 0.000850s | 0.000864s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000825s | 0.000784s | 0.000817s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.000908s | 0.000911s | 0.000908s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000813s | 0.000792s | 0.000790s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000851s | 0.000860s | 0.000895s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
