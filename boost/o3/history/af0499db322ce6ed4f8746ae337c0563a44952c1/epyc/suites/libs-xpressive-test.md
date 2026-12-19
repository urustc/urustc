# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.026168 | 14.904289 | 10.870170 | 0.008971 | 0.011047 | 0.007908 |
| regress_u.test | RUN | 2.254931 | 15.349760 | 11.076994 | 0.007904 | 0.010470 | 0.008146 |
| c_traits.test | RUN | 2.128595 | 14.541777 | 10.508557 | 0.007063 | 0.009651 | 0.006944 |
| c_traits_u.test | RUN | 2.257174 | 15.110576 | 10.923272 | 0.007288 | 0.009797 | 0.007074 |
| test1.test | RUN | 0.834098 | 3.705350 | 3.163968 | 0.002519 | 0.002875 | 0.002922 |
| test2.test | RUN | 1.073696 | 5.276459 | 4.608620 | 0.002702 | 0.003074 | 0.002736 |
| test3.test | RUN | 1.050030 | 5.179963 | 4.591263 | 0.002463 | 0.002848 | 0.002868 |
| test4.test | RUN | 0.945797 | 4.253176 | 3.751708 | 0.002647 | 0.002907 | 0.002862 |
| test5.test | RUN | 0.987339 | 4.606752 | 4.044611 | 0.002618 | 0.003016 | 0.002692 |
| test6.test | RUN | 0.866545 | 3.816160 | 3.394967 | 0.002399 | 0.002855 | 0.002587 |
| test7.test | RUN | 0.846407 | 3.873624 | 3.430628 | 0.002353 | 0.003009 | 0.002998 |
| test8.test | RUN | 0.823403 | 3.755726 | 3.351249 | 0.002747 | 0.002855 | 0.002743 |
| test9.test | RUN | 0.898118 | 4.193076 | 3.807913 | 0.002653 | 0.002803 | 0.002859 |
| test10.test | RUN | 0.882974 | 3.926744 | 3.522315 | 0.002487 | 0.002769 | 0.002639 |
| test11.test | RUN | 0.858880 | 3.917044 | 3.479455 | 0.002624 | 0.003199 | 0.002457 |
| test1u.test | RUN | 0.796833 | 3.672806 | 3.010392 | 0.002720 | 0.003094 | 0.002659 |
| test2u.test | RUN | 1.063981 | 5.565633 | 4.706806 | 0.002763 | 0.002941 | 0.003041 |
| test3u.test | RUN | 1.066232 | 5.696954 | 4.824795 | 0.002654 | 0.003057 | 0.002849 |
| test4u.test | RUN | 0.947499 | 4.419357 | 3.690606 | 0.002753 | 0.003066 | 0.002746 |
| test5u.test | RUN | 0.987404 | 4.840714 | 4.189166 | 0.002402 | 0.003026 | 0.002851 |
| test6u.test | RUN | 0.913500 | 4.051113 | 3.633467 | 0.002720 | 0.002938 | 0.002788 |
| test7u.test | RUN | 0.860978 | 4.223022 | 3.731429 | 0.002720 | 0.002869 | 0.002852 |
| test8u.test | RUN | 0.811801 | 3.905403 | 3.406652 | 0.002600 | 0.002988 | 0.002747 |
| test9u.test | RUN | 0.905401 | 4.277489 | 3.843915 | 0.002625 | 0.002981 | 0.002757 |
| test10u.test | RUN | 0.882761 | 4.033292 | 3.445096 | 0.002633 | 0.002998 | 0.002893 |
| test11u.test | RUN | 0.875902 | 4.128278 | 3.620337 | 0.002850 | 0.002974 | 0.002773 |
| misc1.test | RUN | 1.613771 | 10.119628 | 7.998627 | 0.003334 | 0.003917 | 0.003688 |
| misc2.test | RUN | 1.599516 | 9.701071 | 7.762946 | 0.002995 | 0.003294 | 0.003199 |
| test_format.test | RUN | 1.603235 | 12.054617 | 9.045770 | 0.002657 | 0.003125 | 0.002785 |
| test_cycles.test | RUN | 0.778409 | 3.553099 | 2.837274 | 0.002727 | 0.003043 | 0.002824 |
| test_non_char.test | RUN | 1.337853 | 8.363110 | 6.676306 | 0.002842 | 0.003302 | 0.002996 |
| test_static.test | RUN | 0.710494 | 3.189435 | 2.429446 | 0.002914 | 0.002731 | 0.002877 |
| test_actions.test | RUN | 1.682031 | 9.901507 | 8.057682 | 0.003689 | 0.004143 | 0.003903 |
| test_assert.test | RUN | 0.990625 | 4.274513 | 3.784912 | 0.003220 | 0.003510 | 0.003099 |
| test_assert_with_placeholder.test | RUN | 0.943128 | 3.697401 | 3.352316 | 0.002501 | 0.002919 | 0.002865 |
| test_symbols.test | RUN | 1.757197 | 9.729179 | 9.165582 | 0.003986 | 0.005518 | 0.003965 |
| test_dynamic.test | RUN | 1.138297 | 6.603372 | 5.262571 | 0.002916 | 0.003007 | 0.002919 |
| test_dynamic_grammar.test | RUN | 1.159375 | 7.067650 | 5.472374 | 0.002912 | 0.003229 | 0.002997 |
| test_skip.test | RUN | 1.342251 | 7.233636 | 6.431619 | 0.002911 | 0.002948 | 0.002795 |
| multiple_defs.test | LINK | 2.190971 | 13.005428 | 10.635665 | — | — | — |
| test_basic_regex.test | COMPILE | 0.497547 | 1.010410 | 1.348556 | — | — | — |
| test_match_results.test | COMPILE | 0.334902 | 0.722233 | 0.912609 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.318725 | 0.716847 | 0.876179 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.496623 | 1.167933 | 1.339811 | — | — | — |
| test_regex_constants.test | COMPILE | 0.028782 | 0.051277 | 0.054022 | — | — | — |
| test_regex_error.test | COMPILE | 0.181798 | 0.387942 | 0.495385 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.320581 | 0.712127 | 0.849841 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.488566 | 1.171085 | 1.216908 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.297849 | 0.706053 | 0.830487 | — | — | — |
| test_regex_traits.test | COMPILE | 0.190926 | 0.377355 | 0.460473 | — | — | — |
| test_sub_match.test | COMPILE | 0.151898 | 0.238033 | 0.360394 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.105× | 1.083×, 1.128× | 1.005× |
| clang | 0.953× | 0.949×, 0.957× | 1.033× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.005781s | 0.008064s | 0.005467s | byte equality observed |
| c_traits_u.test | 3 | 0.006278s | 0.008417s | 0.005930s | byte equality observed |
| misc1.test | 9 | 0.002319s | 0.002303s | 0.002317s | byte equality observed |
| misc2.test | 10 | 0.002073s | 0.002044s | 0.002007s | byte equality observed |
| regress.test | 3 | 0.007126s | 0.009175s | 0.006291s | byte equality observed |
| regress_u.test | 3 | 0.007291s | 0.009160s | 0.006477s | byte equality observed |
| test1.test | 10 | 0.001776s | 0.001822s | 0.001754s | byte equality observed |
| test10.test | 10 | 0.001776s | 0.001770s | 0.001751s | byte equality observed |
| test10u.test | 10 | 0.001788s | 0.001756s | 0.001720s | byte equality observed |
| test11.test | 10 | 0.001759s | 0.001774s | 0.001706s | byte equality observed |
| test11u.test | 10 | 0.001775s | 0.001771s | 0.001762s | byte equality observed |
| test1u.test | 10 | 0.001779s | 0.001808s | 0.001753s | byte equality observed |
| test2.test | 10 | 0.001826s | 0.001846s | 0.001781s | byte equality observed |
| test2u.test | 10 | 0.001826s | 0.001865s | 0.001750s | byte equality observed |
| test3.test | 10 | 0.001774s | 0.001847s | 0.001758s | byte equality observed |
| test3u.test | 10 | 0.001818s | 0.001863s | 0.001775s | byte equality observed |
| test4.test | 10 | 0.001783s | 0.001814s | 0.001767s | byte equality observed |
| test4u.test | 10 | 0.001797s | 0.001836s | 0.001743s | byte equality observed |
| test5.test | 10 | 0.001793s | 0.001859s | 0.001730s | byte equality observed |
| test5u.test | 10 | 0.001790s | 0.001836s | 0.001755s | byte equality observed |
| test6.test | 10 | 0.001777s | 0.001793s | 0.001714s | byte equality observed |
| test6u.test | 10 | 0.001767s | 0.001821s | 0.001760s | byte equality observed |
| test7.test | 10 | 0.001783s | 0.001834s | 0.001719s | byte equality observed |
| test7u.test | 10 | 0.001786s | 0.001790s | 0.001742s | byte equality observed |
| test8.test | 10 | 0.001760s | 0.001766s | 0.001715s | byte equality observed |
| test8u.test | 10 | 0.001754s | 0.001823s | 0.001703s | byte equality observed |
| test9.test | 10 | 0.001772s | 0.001825s | 0.001706s | byte equality observed |
| test9u.test | 10 | 0.001783s | 0.001811s | 0.001741s | byte equality observed |
| test_actions.test | 7 | 0.002283s | 0.002376s | 0.002212s | byte equality observed |
| test_assert.test | 9 | 0.001886s | 0.001932s | 0.001836s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001753s | 0.001751s | 0.001722s | byte equality observed |
| test_cycles.test | 10 | 0.001767s | 0.001786s | 0.001709s | byte equality observed |
| test_dynamic.test | 10 | 0.001798s | 0.001760s | 0.001726s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.001900s | 0.001914s | 0.001839s | byte equality observed |
| test_format.test | 10 | 0.001871s | 0.001888s | 0.001780s | byte equality observed |
| test_non_char.test | 10 | 0.001850s | 0.001837s | 0.001771s | byte equality observed |
| test_skip.test | 10 | 0.001760s | 0.001761s | 0.001714s | byte equality observed |
| test_static.test | 10 | 0.001667s | 0.001643s | 0.001610s | byte equality observed |
| test_symbols.test | 9 | 0.002136s | 0.002171s | 0.002046s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
