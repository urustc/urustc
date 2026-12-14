# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.196227 | 3.602741 | 4.219630 | 0.001284 | 0.001676 | 0.001107 |
| qi_repo_confix.test | RUN | 1.245681 | 4.760726 | 4.606036 | 0.001339 | 0.001430 | 0.001049 |
| qi_repo_distinct.test | RUN | 0.900191 | 2.530582 | 2.841775 | 0.001360 | 0.001400 | 0.001248 |
| qi_repo_subrule.test | RUN | 2.858541 | 12.635551 | 13.409799 | 0.001392 | 0.001266 | 0.001342 |
| qi_repo_keywords.test | RUN | 2.756362 | 11.195719 | 12.588624 | 0.001032 | 0.000995 | 0.000908 |
| qi_repo_seek.test | RUN | 0.998298 | 3.927346 | 3.383415 | 0.001180 | 0.001255 | 0.001161 |
| karma_repo_confix.test | RUN | 0.922338 | 3.895984 | 3.394175 | 0.001356 | 0.001428 | 0.001236 |
| karma_repo_subrule.test | RUN | 1.554693 | 7.548494 | 5.950558 | 0.000980 | 0.000943 | 0.000903 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.996× | 1.010×, 0.982× | 1.012× |
| clang | 0.991× | 0.990×, 0.992× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000846s | 0.000837s | 0.000820s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000849s | 0.000847s | 0.000828s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000812s | 0.000787s | 0.000787s | byte equality observed |
| qi_repo_confix.test | 10 | 0.000830s | 0.000868s | 0.000850s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000793s | 0.000773s | 0.000781s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.000889s | 0.000859s | 0.000893s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000792s | 0.000801s | 0.000792s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000849s | 0.000837s | 0.000852s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
