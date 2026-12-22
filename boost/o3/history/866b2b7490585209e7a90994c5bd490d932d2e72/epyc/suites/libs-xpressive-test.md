# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 3.810890 | 23.125567 | 20.014333 | 0.014099 | 0.018930 | 0.013027 |
| regress_u.test | RUN | 3.922449 | 23.684949 | 19.709960 | 0.016189 | 0.017861 | 0.013482 |
| c_traits.test | RUN | 3.766074 | 22.720018 | 19.002446 | 0.010735 | 0.014967 | 0.010484 |
| c_traits_u.test | RUN | 4.047377 | 23.706595 | 19.914970 | 0.012770 | 0.014935 | 0.010731 |
| test1.test | RUN | 1.434983 | 6.042990 | 6.182915 | 0.003680 | 0.003662 | 0.003785 |
| test2.test | RUN | 1.959280 | 8.453315 | 8.732366 | 0.003972 | 0.003767 | 0.003728 |
| test3.test | RUN | 1.966746 | 8.388571 | 8.823179 | 0.003842 | 0.003866 | 0.003890 |
| test4.test | RUN | 1.709609 | 6.890976 | 7.277868 | 0.003545 | 0.003911 | 0.003761 |
| test5.test | RUN | 1.806993 | 7.512696 | 7.889525 | 0.003797 | 0.003656 | 0.003544 |
| test6.test | RUN | 1.601796 | 6.388656 | 6.647819 | 0.003435 | 0.003602 | 0.003701 |
| test7.test | RUN | 1.575814 | 6.506863 | 6.723276 | 0.003586 | 0.003755 | 0.003753 |
| test8.test | RUN | 1.523388 | 6.358208 | 6.495930 | 0.003398 | 0.003787 | 0.003833 |
| test9.test | RUN | 1.634764 | 6.828388 | 7.262268 | 0.003699 | 0.003669 | 0.003846 |
| test10.test | RUN | 1.650163 | 6.498887 | 6.873379 | 0.003430 | 0.003504 | 0.003553 |
| test11.test | RUN | 1.614395 | 6.314958 | 6.777004 | 0.003519 | 0.004013 | 0.003703 |
| test1u.test | RUN | 1.453512 | 5.961021 | 6.023903 | 0.003960 | 0.003700 | 0.003817 |
| test2u.test | RUN | 1.977025 | 8.609840 | 9.076228 | 0.003972 | 0.003782 | 0.003916 |
| test3u.test | RUN | 1.949430 | 8.969633 | 9.298731 | 0.003703 | 0.003814 | 0.003963 |
| test4u.test | RUN | 1.676352 | 6.882410 | 7.440207 | 0.004002 | 0.003564 | 0.003950 |
| test5u.test | RUN | 1.806352 | 7.633267 | 8.318032 | 0.004025 | 0.004252 | 0.004024 |
| test6u.test | RUN | 1.686936 | 6.453022 | 7.056295 | 0.003694 | 0.003726 | 0.003779 |
| test7u.test | RUN | 1.600464 | 6.665080 | 7.084116 | 0.003661 | 0.004001 | 0.003941 |
| test8u.test | RUN | 1.523073 | 6.342242 | 6.583748 | 0.003603 | 0.003760 | 0.003711 |
| test9u.test | RUN | 1.669003 | 6.846797 | 7.419851 | 0.003652 | 0.004062 | 0.003916 |
| test10u.test | RUN | 1.649828 | 6.466930 | 6.792276 | 0.003727 | 0.003990 | 0.003900 |
| test11u.test | RUN | 1.652803 | 6.438387 | 7.087464 | 0.003989 | 0.003889 | 0.003961 |
| misc1.test | RUN | 2.992566 | 15.872343 | 14.632626 | 0.005105 | 0.005056 | 0.004307 |
| misc2.test | RUN | 2.901156 | 15.150866 | 14.557836 | 0.004312 | 0.004427 | 0.004444 |
| test_format.test | RUN | 3.098108 | 18.559274 | 15.998395 | 0.003817 | 0.004047 | 0.003829 |
| test_cycles.test | RUN | 1.398641 | 5.874060 | 5.689619 | 0.004032 | 0.003935 | 0.003597 |
| test_non_char.test | RUN | 2.588721 | 12.907214 | 12.258276 | 0.004021 | 0.004068 | 0.004218 |
| test_static.test | RUN | 1.370258 | 5.352052 | 4.878459 | 0.004039 | 0.003517 | 0.003585 |
| test_actions.test | RUN | 3.042224 | 15.639483 | 15.388303 | 0.005082 | 0.005311 | 0.005785 |
| test_assert.test | RUN | 1.845061 | 6.909109 | 7.280900 | 0.004079 | 0.004266 | 0.004364 |
| test_assert_with_placeholder.test | RUN | 1.673489 | 6.218378 | 6.696329 | 0.004024 | 0.003477 | 0.003782 |
| test_symbols.test | RUN | 3.183256 | 15.319703 | 17.420802 | 0.005428 | 0.004943 | 0.006073 |
| test_dynamic.test | RUN | 2.100485 | 10.142792 | 9.923445 | 0.003782 | 0.003748 | 0.003928 |
| test_dynamic_grammar.test | RUN | 2.152357 | 11.168989 | 10.548566 | 0.004263 | 0.004186 | 0.003963 |
| test_skip.test | RUN | 2.495712 | 11.332965 | 12.298334 | 0.003943 | 0.003829 | 0.003422 |
| multiple_defs.test | LINK | 4.205832 | 20.679434 | 20.026746 | — | — | — |
| test_basic_regex.test | COMPILE | 0.888795 | 1.808932 | 2.869564 | — | — | — |
| test_match_results.test | COMPILE | 0.609120 | 1.285787 | 1.976248 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.607105 | 1.257943 | 1.986238 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.898640 | 1.964387 | 2.942172 | — | — | — |
| test_regex_constants.test | COMPILE | 0.049707 | 0.084253 | 0.092332 | — | — | — |
| test_regex_error.test | COMPILE | 0.339463 | 0.663446 | 1.107801 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.596513 | 1.224733 | 1.909851 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.856658 | 1.932797 | 2.733202 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.592166 | 1.209021 | 1.907146 | — | — | — |
| test_regex_traits.test | COMPILE | 0.370576 | 0.657997 | 1.028691 | — | — | — |
| test_sub_match.test | COMPILE | 0.216049 | 0.525785 | 0.803499 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.101× | 1.114×, 1.088× | 1.008× |
| clang | 0.933× | 0.926×, 0.941× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 2 | 0.009973s | 0.014399s | 0.008993s | byte equality observed |
| c_traits_u.test | 2 | 0.011413s | 0.015361s | 0.010387s | byte equality observed |
| misc1.test | 7 | 0.003531s | 0.003408s | 0.003373s | byte equality observed |
| misc2.test | 7 | 0.003095s | 0.002968s | 0.003063s | byte equality observed |
| regress.test | 2 | 0.014032s | 0.016995s | 0.011679s | byte equality observed |
| regress_u.test | 2 | 0.014071s | 0.017712s | 0.011675s | byte equality observed |
| test1.test | 8 | 0.002705s | 0.002735s | 0.002603s | byte equality observed |
| test10.test | 8 | 0.002667s | 0.002612s | 0.002616s | byte equality observed |
| test10u.test | 8 | 0.002614s | 0.002619s | 0.002652s | byte equality observed |
| test11.test | 8 | 0.002665s | 0.002662s | 0.002596s | byte equality observed |
| test11u.test | 8 | 0.002663s | 0.002673s | 0.002666s | byte equality observed |
| test1u.test | 8 | 0.002704s | 0.002710s | 0.002648s | byte equality observed |
| test2.test | 8 | 0.002712s | 0.002788s | 0.002645s | byte equality observed |
| test2u.test | 8 | 0.002698s | 0.002817s | 0.002685s | byte equality observed |
| test3.test | 8 | 0.002699s | 0.002816s | 0.002700s | byte equality observed |
| test3u.test | 8 | 0.002758s | 0.002763s | 0.002679s | byte equality observed |
| test4.test | 8 | 0.002709s | 0.002709s | 0.002640s | byte equality observed |
| test4u.test | 8 | 0.002666s | 0.002677s | 0.002669s | byte equality observed |
| test5.test | 8 | 0.002724s | 0.002781s | 0.002629s | byte equality observed |
| test5u.test | 8 | 0.002736s | 0.002767s | 0.002699s | byte equality observed |
| test6.test | 8 | 0.002715s | 0.002680s | 0.002568s | byte equality observed |
| test6u.test | 8 | 0.002659s | 0.002722s | 0.002582s | byte equality observed |
| test7.test | 9 | 0.002700s | 0.002683s | 0.002617s | byte equality observed |
| test7u.test | 8 | 0.002646s | 0.002749s | 0.002615s | byte equality observed |
| test8.test | 9 | 0.002617s | 0.002712s | 0.002602s | byte equality observed |
| test8u.test | 8 | 0.002692s | 0.002681s | 0.002585s | byte equality observed |
| test9.test | 9 | 0.002700s | 0.002704s | 0.002607s | byte equality observed |
| test9u.test | 8 | 0.002638s | 0.002664s | 0.002670s | byte equality observed |
| test_actions.test | 7 | 0.003573s | 0.003458s | 0.003439s | byte equality observed |
| test_assert.test | 8 | 0.002886s | 0.002865s | 0.002700s | byte equality observed |
| test_assert_with_placeholder.test | 9 | 0.002676s | 0.002626s | 0.002588s | byte equality observed |
| test_cycles.test | 8 | 0.002723s | 0.002682s | 0.002610s | byte equality observed |
| test_dynamic.test | 9 | 0.002646s | 0.002660s | 0.002610s | byte equality observed |
| test_dynamic_grammar.test | 8 | 0.002862s | 0.002797s | 0.002830s | byte equality observed |
| test_format.test | 8 | 0.002757s | 0.002820s | 0.002732s | byte equality observed |
| test_non_char.test | 8 | 0.002783s | 0.002690s | 0.002759s | byte equality observed |
| test_skip.test | 9 | 0.002638s | 0.002521s | 0.002523s | byte equality observed |
| test_static.test | 8 | 0.002499s | 0.002392s | 0.002514s | byte equality observed |
| test_symbols.test | 7 | 0.003037s | 0.003217s | 0.002801s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
