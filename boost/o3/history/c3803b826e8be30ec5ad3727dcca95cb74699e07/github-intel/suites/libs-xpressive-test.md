# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 3.002374 | 18.811810 | 13.913194 | 0.010240 | 0.011618 | 0.009297 |
| regress_u.test | RUN | 3.143835 | 19.606338 | 13.864728 | 0.010675 | 0.011845 | 0.009553 |
| c_traits.test | RUN | 2.978796 | 18.413454 | 13.306442 | 0.008414 | 0.009941 | 0.007995 |
| c_traits_u.test | RUN | 3.193160 | 19.048599 | 13.927411 | 0.008847 | 0.010894 | 0.008297 |
| test1.test | RUN | 1.054630 | 4.684620 | 3.921553 | 0.002661 | 0.002575 | 0.002648 |
| test2.test | RUN | 1.445405 | 6.736354 | 5.849676 | 0.002642 | 0.002902 | 0.002669 |
| test3.test | RUN | 1.433397 | 6.819866 | 5.898603 | 0.002598 | 0.002836 | 0.002693 |
| test4.test | RUN | 1.247110 | 5.521543 | 4.782958 | 0.002598 | 0.002744 | 0.002537 |
| test5.test | RUN | 1.328007 | 6.035799 | 5.117665 | 0.002745 | 0.002606 | 0.002637 |
| test6.test | RUN | 1.192325 | 4.982596 | 4.300618 | 0.002424 | 0.002743 | 0.002457 |
| test7.test | RUN | 1.152239 | 5.116783 | 4.435744 | 0.002702 | 0.002877 | 0.002689 |
| test8.test | RUN | 1.121118 | 4.946936 | 4.334273 | 0.002637 | 0.002760 | 0.002662 |
| test9.test | RUN | 1.223541 | 5.377676 | 4.823009 | 0.002773 | 0.002776 | 0.002501 |
| test10.test | RUN | 1.195419 | 5.094653 | 4.464642 | 0.002442 | 0.002807 | 0.002358 |
| test11.test | RUN | 1.151735 | 4.906302 | 4.421601 | 0.002536 | 0.002735 | 0.002450 |
| test1u.test | RUN | 1.052111 | 4.616593 | 3.859881 | 0.002765 | 0.002510 | 0.002290 |
| test2u.test | RUN | 1.472407 | 6.916542 | 5.972249 | 0.002732 | 0.002547 | 0.002692 |
| test3u.test | RUN | 1.468268 | 7.125477 | 6.118734 | 0.002859 | 0.002682 | 0.002863 |
| test4u.test | RUN | 1.240719 | 5.481102 | 4.760670 | 0.002496 | 0.002683 | 0.002557 |
| test5u.test | RUN | 1.342058 | 6.063316 | 5.417365 | 0.002886 | 0.002711 | 0.002735 |
| test6u.test | RUN | 1.228603 | 4.991921 | 4.510823 | 0.002802 | 0.002707 | 0.002563 |
| test7u.test | RUN | 1.182754 | 5.304269 | 4.631566 | 0.002704 | 0.002772 | 0.002651 |
| test8u.test | RUN | 1.121250 | 4.903610 | 4.275058 | 0.003017 | 0.002491 | 0.002644 |
| test9u.test | RUN | 1.214215 | 5.349756 | 4.886540 | 0.002705 | 0.002720 | 0.002787 |
| test10u.test | RUN | 1.196631 | 4.998810 | 4.367867 | 0.002859 | 0.002695 | 0.002483 |
| test11u.test | RUN | 1.213553 | 5.044599 | 4.537262 | 0.003090 | 0.002816 | 0.002743 |
| misc1.test | RUN | 2.322792 | 12.851761 | 10.254936 | 0.003441 | 0.003475 | 0.003202 |
| misc2.test | RUN | 2.265475 | 12.377422 | 9.915756 | 0.002944 | 0.002979 | 0.002828 |
| test_format.test | RUN | 2.386672 | 15.312744 | 11.504529 | 0.003176 | 0.002955 | 0.002738 |
| test_cycles.test | RUN | 1.007455 | 4.474744 | 3.593602 | 0.002621 | 0.002707 | 0.002566 |
| test_non_char.test | RUN | 1.956765 | 10.552727 | 8.581106 | 0.002988 | 0.002744 | 0.002792 |
| test_static.test | RUN | 0.932540 | 4.103089 | 3.182944 | 0.002718 | 0.002797 | 0.002633 |
| test_actions.test | RUN | 2.315174 | 12.695423 | 10.478879 | 0.003631 | 0.003405 | 0.003219 |
| test_assert.test | RUN | 1.338978 | 5.375691 | 4.731274 | 0.002766 | 0.002963 | 0.002828 |
| test_assert_with_placeholder.test | RUN | 1.232923 | 4.819865 | 4.277925 | 0.002416 | 0.003030 | 0.002458 |
| test_symbols.test | RUN | 2.457360 | 12.429027 | 11.701154 | 0.003332 | 0.003138 | 0.003275 |
| test_dynamic.test | RUN | 1.578816 | 8.415358 | 6.873350 | 0.002822 | 0.002776 | 0.002493 |
| test_dynamic_grammar.test | RUN | 1.637533 | 9.023554 | 6.899763 | 0.002963 | 0.002747 | 0.002766 |
| test_skip.test | RUN | 1.864384 | 9.156914 | 8.241084 | 0.002560 | 0.002699 | 0.002378 |
| multiple_defs.test | LINK | 3.068249 | 16.293698 | 13.649295 | — | — | — |
| test_basic_regex.test | COMPILE | 0.611784 | 1.246652 | 1.694773 | — | — | — |
| test_match_results.test | COMPILE | 0.405157 | 0.841333 | 1.077065 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.416024 | 0.858396 | 1.133982 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.633756 | 1.355827 | 1.723400 | — | — | — |
| test_regex_constants.test | COMPILE | 0.031490 | 0.054499 | 0.059184 | — | — | — |
| test_regex_error.test | COMPILE | 0.223428 | 0.457841 | 0.604472 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.404259 | 0.843629 | 1.099828 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.556130 | 1.397443 | 1.540865 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.352584 | 0.873924 | 1.089931 | — | — | — |
| test_regex_traits.test | COMPILE | 0.230548 | 0.441709 | 0.568680 | — | — | — |
| test_sub_match.test | COMPILE | 0.192703 | 0.366122 | 0.310947 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.082× | 1.072×, 1.091× | 0.978× |
| clang | 0.973× | 0.967×, 0.979× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.006860s | 0.008925s | 0.006904s | byte equality observed |
| c_traits_u.test | 3 | 0.007414s | 0.009260s | 0.007281s | byte equality observed |
| misc1.test | 9 | 0.002073s | 0.002027s | 0.002064s | byte equality observed |
| misc2.test | 10 | 0.001887s | 0.001812s | 0.001798s | byte equality observed |
| regress.test | 3 | 0.008478s | 0.010314s | 0.007510s | byte equality observed |
| regress_u.test | 3 | 0.008848s | 0.010565s | 0.007972s | byte equality observed |
| test1.test | 10 | 0.001667s | 0.001692s | 0.001695s | byte equality observed |
| test10.test | 10 | 0.001673s | 0.001673s | 0.001651s | byte equality observed |
| test10u.test | 10 | 0.001668s | 0.001665s | 0.001640s | byte equality observed |
| test11.test | 10 | 0.001675s | 0.001679s | 0.001658s | byte equality observed |
| test11u.test | 10 | 0.001669s | 0.001680s | 0.001662s | byte equality observed |
| test1u.test | 10 | 0.001683s | 0.001695s | 0.001648s | byte equality observed |
| test2.test | 10 | 0.001711s | 0.001714s | 0.001691s | byte equality observed |
| test2u.test | 10 | 0.001729s | 0.001732s | 0.001701s | byte equality observed |
| test3.test | 10 | 0.001719s | 0.001764s | 0.001704s | byte equality observed |
| test3u.test | 10 | 0.001740s | 0.001765s | 0.001693s | byte equality observed |
| test4.test | 10 | 0.001679s | 0.001688s | 0.001690s | byte equality observed |
| test4u.test | 10 | 0.001694s | 0.001699s | 0.001674s | byte equality observed |
| test5.test | 10 | 0.001698s | 0.001728s | 0.001697s | byte equality observed |
| test5u.test | 10 | 0.001708s | 0.001744s | 0.001665s | byte equality observed |
| test6.test | 10 | 0.001669s | 0.001670s | 0.001650s | byte equality observed |
| test6u.test | 9 | 0.001687s | 0.001675s | 0.001673s | byte equality observed |
| test7.test | 10 | 0.001682s | 0.001713s | 0.001631s | byte equality observed |
| test7u.test | 10 | 0.001683s | 0.001695s | 0.001658s | byte equality observed |
| test8.test | 10 | 0.001683s | 0.001677s | 0.001642s | byte equality observed |
| test8u.test | 9 | 0.001684s | 0.001705s | 0.001666s | byte equality observed |
| test9.test | 9 | 0.001671s | 0.001685s | 0.001655s | byte equality observed |
| test9u.test | 10 | 0.001695s | 0.001703s | 0.001677s | byte equality observed |
| test_actions.test | 9 | 0.002012s | 0.001984s | 0.002005s | byte equality observed |
| test_assert.test | 10 | 0.001723s | 0.001701s | 0.001689s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001665s | 0.001630s | 0.001632s | byte equality observed |
| test_cycles.test | 10 | 0.001698s | 0.001715s | 0.001640s | byte equality observed |
| test_dynamic.test | 10 | 0.001678s | 0.001679s | 0.001651s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.001764s | 0.001800s | 0.001733s | byte equality observed |
| test_format.test | 10 | 0.001758s | 0.001766s | 0.001712s | byte equality observed |
| test_non_char.test | 10 | 0.001701s | 0.001677s | 0.001691s | byte equality observed |
| test_skip.test | 10 | 0.001636s | 0.001654s | 0.001618s | byte equality observed |
| test_static.test | 10 | 0.001588s | 0.001585s | 0.001559s | byte equality observed |
| test_symbols.test | 10 | 0.001776s | 0.001899s | 0.001731s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
