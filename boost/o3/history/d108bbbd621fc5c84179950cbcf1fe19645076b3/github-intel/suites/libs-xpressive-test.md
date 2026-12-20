# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 3.418540 | 22.021556 | 15.325649 | 0.013092 | 0.012404 | 0.010180 |
| regress_u.test | RUN | 3.578114 | 22.483316 | 15.351818 | 0.013040 | 0.013692 | 0.010550 |
| c_traits.test | RUN | 3.470085 | 21.469416 | 14.607093 | 0.009917 | 0.012024 | 0.008200 |
| c_traits_u.test | RUN | 3.607789 | 22.113154 | 15.409845 | 0.010605 | 0.012553 | 0.009306 |
| test1.test | RUN | 1.199765 | 5.448473 | 4.434669 | 0.002545 | 0.002842 | 0.002501 |
| test2.test | RUN | 1.621739 | 7.688024 | 6.474922 | 0.002795 | 0.002879 | 0.002535 |
| test3.test | RUN | 1.610791 | 7.762667 | 6.493098 | 0.002784 | 0.002590 | 0.002523 |
| test4.test | RUN | 1.416073 | 6.324062 | 5.318955 | 0.002662 | 0.002749 | 0.002346 |
| test5.test | RUN | 1.491674 | 6.872513 | 5.708895 | 0.002789 | 0.002766 | 0.002538 |
| test6.test | RUN | 1.363845 | 5.713574 | 4.846377 | 0.002444 | 0.002746 | 0.002378 |
| test7.test | RUN | 1.302577 | 5.927923 | 4.925636 | 0.002619 | 0.002625 | 0.002356 |
| test8.test | RUN | 1.279741 | 5.722951 | 4.755651 | 0.002681 | 0.002864 | 0.002687 |
| test9.test | RUN | 1.403292 | 6.217065 | 5.441641 | 0.002755 | 0.002761 | 0.002501 |
| test10.test | RUN | 1.375481 | 5.834150 | 5.044349 | 0.002802 | 0.002495 | 0.002242 |
| test11.test | RUN | 1.303058 | 5.662529 | 4.916282 | 0.002761 | 0.002591 | 0.002325 |
| test1u.test | RUN | 1.217554 | 5.323360 | 4.268327 | 0.002783 | 0.002764 | 0.002444 |
| test2u.test | RUN | 1.677998 | 7.767231 | 6.639519 | 0.002830 | 0.002648 | 0.002530 |
| test3u.test | RUN | 1.676690 | 7.975157 | 6.829753 | 0.002913 | 0.002764 | 0.002506 |
| test4u.test | RUN | 1.443003 | 6.186948 | 5.421154 | 0.002718 | 0.002531 | 0.002432 |
| test5u.test | RUN | 1.540495 | 6.889940 | 6.003610 | 0.002745 | 0.002863 | 0.002629 |
| test6u.test | RUN | 1.394669 | 5.620047 | 5.022369 | 0.003010 | 0.002743 | 0.002661 |
| test7u.test | RUN | 1.337107 | 5.938391 | 5.095449 | 0.002626 | 0.002580 | 0.002585 |
| test8u.test | RUN | 1.287340 | 5.509796 | 4.753632 | 0.002874 | 0.002692 | 0.002550 |
| test9u.test | RUN | 1.398274 | 6.035074 | 5.418022 | 0.002650 | 0.002614 | 0.002589 |
| test10u.test | RUN | 1.373862 | 5.643421 | 4.980462 | 0.002564 | 0.002773 | 0.002558 |
| test11u.test | RUN | 1.370513 | 5.720405 | 5.111345 | 0.003352 | 0.002800 | 0.002621 |
| misc1.test | RUN | 2.581201 | 14.412183 | 11.333887 | 0.003022 | 0.002979 | 0.003121 |
| misc2.test | RUN | 2.512737 | 13.453621 | 10.921782 | 0.002834 | 0.002789 | 0.002583 |
| test_format.test | RUN | 2.632066 | 16.652459 | 12.521230 | 0.002685 | 0.003171 | 0.002608 |
| test_cycles.test | RUN | 1.130621 | 5.118129 | 4.070973 | 0.002684 | 0.002416 | 0.002388 |
| test_non_char.test | RUN | 2.181674 | 11.377255 | 9.327272 | 0.003260 | 0.002582 | 0.002731 |
| test_static.test | RUN | 1.055881 | 4.457627 | 3.672155 | 0.002706 | 0.002289 | 0.002308 |
| test_actions.test | RUN | 2.600071 | 13.515117 | 11.455166 | 0.003234 | 0.003362 | 0.002973 |
| test_assert.test | RUN | 1.520397 | 5.824678 | 5.361930 | 0.003184 | 0.002689 | 0.002694 |
| test_assert_with_placeholder.test | RUN | 1.402488 | 5.353671 | 4.804385 | 0.002618 | 0.002355 | 0.002515 |
| test_symbols.test | RUN | 2.687177 | 13.211934 | 12.814364 | 0.003720 | 0.003287 | 0.003367 |
| test_dynamic.test | RUN | 1.753961 | 9.109604 | 7.349283 | 0.002708 | 0.002493 | 0.002335 |
| test_dynamic_grammar.test | RUN | 1.810415 | 9.728375 | 7.747174 | 0.002930 | 0.002656 | 0.002535 |
| test_skip.test | RUN | 2.085086 | 9.681788 | 8.871051 | 0.002440 | 0.002357 | 0.002557 |
| multiple_defs.test | LINK | 3.496979 | 17.720157 | 15.116364 | — | — | — |
| test_basic_regex.test | COMPILE | 0.689323 | 1.425180 | 1.911513 | — | — | — |
| test_match_results.test | COMPILE | 0.457979 | 0.958895 | 1.321355 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.462390 | 0.977287 | 1.298746 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.700873 | 1.524792 | 1.937153 | — | — | — |
| test_regex_constants.test | COMPILE | 0.037707 | 0.063209 | 0.067390 | — | — | — |
| test_regex_error.test | COMPILE | 0.254963 | 0.503486 | 0.693093 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.453370 | 0.969399 | 1.248991 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.629011 | 1.528382 | 1.710699 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.435363 | 0.967426 | 1.252107 | — | — | — |
| test_regex_traits.test | COMPILE | 0.263901 | 0.515287 | 0.594273 | — | — | — |
| test_sub_match.test | COMPILE | 0.221754 | 0.415452 | 0.426141 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.074× | 1.067×, 1.080× | 0.993× |
| clang | 0.963× | 0.959×, 0.966× | 1.014× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.008222s | 0.010467s | 0.008207s | byte equality observed |
| c_traits_u.test | 3 | 0.008965s | 0.010813s | 0.009047s | byte equality observed |
| misc1.test | 9 | 0.002447s | 0.002375s | 0.002365s | byte equality observed |
| misc2.test | 9 | 0.002138s | 0.002157s | 0.002127s | byte equality observed |
| regress.test | 3 | 0.011328s | 0.012146s | 0.009736s | byte equality observed |
| regress_u.test | 3 | 0.011170s | 0.012398s | 0.010112s | byte equality observed |
| test1.test | 10 | 0.001971s | 0.001983s | 0.001932s | byte equality observed |
| test10.test | 10 | 0.001942s | 0.001934s | 0.001899s | byte equality observed |
| test10u.test | 10 | 0.001890s | 0.001977s | 0.001879s | byte equality observed |
| test11.test | 10 | 0.001944s | 0.002003s | 0.001887s | byte equality observed |
| test11u.test | 10 | 0.001924s | 0.001932s | 0.001934s | byte equality observed |
| test1u.test | 9 | 0.001949s | 0.001944s | 0.001906s | byte equality observed |
| test2.test | 9 | 0.002005s | 0.002008s | 0.001978s | byte equality observed |
| test2u.test | 10 | 0.002001s | 0.002044s | 0.002011s | byte equality observed |
| test3.test | 10 | 0.002009s | 0.002014s | 0.001990s | byte equality observed |
| test3u.test | 10 | 0.002019s | 0.002044s | 0.001974s | byte equality observed |
| test4.test | 10 | 0.001957s | 0.001964s | 0.001951s | byte equality observed |
| test4u.test | 10 | 0.001967s | 0.001978s | 0.001941s | byte equality observed |
| test5.test | 10 | 0.001979s | 0.002024s | 0.001977s | byte equality observed |
| test5u.test | 10 | 0.001963s | 0.001958s | 0.001962s | byte equality observed |
| test6.test | 10 | 0.001906s | 0.001910s | 0.001901s | byte equality observed |
| test6u.test | 10 | 0.001929s | 0.001971s | 0.001925s | byte equality observed |
| test7.test | 10 | 0.001927s | 0.001985s | 0.001902s | byte equality observed |
| test7u.test | 10 | 0.001922s | 0.001979s | 0.001948s | byte equality observed |
| test8.test | 10 | 0.001937s | 0.001923s | 0.001875s | byte equality observed |
| test8u.test | 10 | 0.001945s | 0.001927s | 0.001915s | byte equality observed |
| test9.test | 10 | 0.001955s | 0.001969s | 0.001938s | byte equality observed |
| test9u.test | 10 | 0.001940s | 0.001952s | 0.001890s | byte equality observed |
| test_actions.test | 9 | 0.002381s | 0.002366s | 0.002332s | byte equality observed |
| test_assert.test | 10 | 0.002031s | 0.001975s | 0.001993s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001930s | 0.001921s | 0.001881s | byte equality observed |
| test_cycles.test | 10 | 0.001976s | 0.002003s | 0.001921s | byte equality observed |
| test_dynamic.test | 10 | 0.001956s | 0.001970s | 0.001937s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.002104s | 0.002069s | 0.002049s | byte equality observed |
| test_format.test | 9 | 0.002033s | 0.002056s | 0.002034s | byte equality observed |
| test_non_char.test | 10 | 0.001997s | 0.001995s | 0.001970s | byte equality observed |
| test_skip.test | 10 | 0.001892s | 0.001842s | 0.001920s | byte equality observed |
| test_static.test | 10 | 0.001785s | 0.001733s | 0.001747s | byte equality observed |
| test_symbols.test | 9 | 0.002135s | 0.002136s | 0.002134s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
