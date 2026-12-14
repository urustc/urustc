# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.182041 | 3.542407 | 4.320345 | 0.001231 | 0.001293 | 0.001219 |
| qi_repo_confix.test | RUN | 1.230515 | 4.759874 | 4.668902 | 0.001168 | 0.001331 | 0.001273 |
| qi_repo_distinct.test | RUN | 0.894134 | 2.510277 | 2.906789 | 0.001312 | 0.001375 | 0.001114 |
| qi_repo_subrule.test | RUN | 2.805133 | 12.645806 | 13.667155 | 0.000943 | 0.001257 | 0.001386 |
| qi_repo_keywords.test | RUN | 2.738536 | 11.822152 | 12.668295 | 0.001032 | 0.000912 | 0.000921 |
| qi_repo_seek.test | RUN | 0.989281 | 3.895993 | 3.444727 | 0.001075 | 0.001219 | 0.001235 |
| karma_repo_confix.test | RUN | 0.918815 | 3.865068 | 3.432035 | 0.001223 | 0.001313 | 0.001180 |
| karma_repo_subrule.test | RUN | 1.534047 | 6.197781 | 6.203666 | 0.000900 | 0.000938 | 0.000915 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.995× | 0.999×, 0.991× | 0.987× |
| clang | 0.999× | 0.997×, 1.000× | 1.020× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000789s | 0.000818s | 0.000832s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000832s | 0.000849s | 0.000867s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000817s | 0.000798s | 0.000788s | byte equality observed |
| qi_repo_confix.test | 10 | 0.000842s | 0.000854s | 0.000822s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000785s | 0.000790s | 0.000760s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.000920s | 0.000906s | 0.000904s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000820s | 0.000812s | 0.000791s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000855s | 0.000853s | 0.000854s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
