# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 3.799009 | 24.165080 | 19.960849 | 0.016478 | 0.020061 | 0.014073 |
| regress_u.test | RUN | 3.953231 | 24.416890 | 20.150147 | 0.016116 | 0.017889 | 0.015008 |
| c_traits.test | RUN | 3.913121 | 23.218870 | 19.008948 | 0.011164 | 0.015325 | 0.010413 |
| c_traits_u.test | RUN | 3.986584 | 23.979615 | 19.533395 | 0.012439 | 0.018097 | 0.012118 |
| test1.test | RUN | 1.450552 | 6.116413 | 6.168608 | 0.003514 | 0.003764 | 0.003762 |
| test2.test | RUN | 1.940224 | 8.636849 | 8.732025 | 0.003567 | 0.003882 | 0.003703 |
| test3.test | RUN | 1.938161 | 8.732392 | 8.738560 | 0.003493 | 0.003984 | 0.003667 |
| test4.test | RUN | 1.713233 | 7.159198 | 7.368535 | 0.003467 | 0.004089 | 0.003723 |
| test5.test | RUN | 1.800194 | 7.786028 | 7.989438 | 0.003501 | 0.004006 | 0.003924 |
| test6.test | RUN | 1.604581 | 6.562584 | 6.762304 | 0.003466 | 0.003414 | 0.004174 |
| test7.test | RUN | 1.562984 | 6.825541 | 6.832158 | 0.003504 | 0.004024 | 0.003927 |
| test8.test | RUN | 1.548865 | 6.574024 | 6.582786 | 0.003697 | 0.003859 | 0.003331 |
| test9.test | RUN | 1.665366 | 6.976352 | 7.461528 | 0.003782 | 0.004100 | 0.003963 |
| test10.test | RUN | 1.622627 | 6.576693 | 7.048977 | 0.003405 | 0.003579 | 0.003839 |
| test11.test | RUN | 1.588408 | 6.498518 | 6.983367 | 0.003882 | 0.003660 | 0.003845 |
| test1u.test | RUN | 1.473103 | 6.058621 | 6.085288 | 0.003660 | 0.003947 | 0.003924 |
| test2u.test | RUN | 1.959206 | 8.955893 | 9.254839 | 0.003837 | 0.003871 | 0.004097 |
| test3u.test | RUN | 1.949577 | 9.130413 | 9.530073 | 0.003947 | 0.003960 | 0.004102 |
| test4u.test | RUN | 1.722839 | 7.097396 | 7.484231 | 0.003449 | 0.004115 | 0.004001 |
| test5u.test | RUN | 1.833428 | 7.964802 | 8.418098 | 0.003741 | 0.004350 | 0.004173 |
| test6u.test | RUN | 1.670260 | 6.693717 | 7.206449 | 0.003963 | 0.003688 | 0.004069 |
| test7u.test | RUN | 1.664374 | 6.973264 | 7.402356 | 0.003629 | 0.004044 | 0.004008 |
| test8u.test | RUN | 1.591539 | 6.576324 | 6.840024 | 0.003619 | 0.004217 | 0.003892 |
| test9u.test | RUN | 1.697467 | 7.132786 | 7.496579 | 0.003817 | 0.003972 | 0.003894 |
| test10u.test | RUN | 1.682852 | 6.592391 | 7.190660 | 0.003877 | 0.003769 | 0.003774 |
| test11u.test | RUN | 1.662435 | 6.762837 | 7.518979 | 0.003607 | 0.003902 | 0.004153 |
| misc1.test | RUN | 3.000474 | 16.750242 | 15.114524 | 0.004907 | 0.005052 | 0.005248 |
| misc2.test | RUN | 2.895839 | 15.715111 | 14.634869 | 0.004352 | 0.004496 | 0.004725 |
| test_format.test | RUN | 3.072072 | 19.263649 | 16.654182 | 0.004044 | 0.003999 | 0.003758 |
| test_cycles.test | RUN | 1.407378 | 6.059333 | 5.792334 | 0.003732 | 0.004296 | 0.003897 |
| test_non_char.test | RUN | 2.504129 | 13.520366 | 12.771724 | 0.003992 | 0.004389 | 0.004018 |
| test_static.test | RUN | 1.283484 | 5.565625 | 5.183561 | 0.003917 | 0.003806 | 0.003804 |
| test_actions.test | RUN | 3.044154 | 16.458548 | 15.492466 | 0.005067 | 0.005789 | 0.005714 |
| test_assert.test | RUN | 1.846717 | 7.017576 | 7.452643 | 0.003985 | 0.004085 | 0.003822 |
| test_assert_with_placeholder.test | RUN | 1.757671 | 6.579081 | 6.826878 | 0.003066 | 0.003738 | 0.003400 |
| test_symbols.test | RUN | 3.234641 | 16.314129 | 17.448081 | 0.005524 | 0.005379 | 0.005681 |
| test_dynamic.test | RUN | 2.137072 | 10.781208 | 10.069987 | 0.004000 | 0.004257 | 0.003286 |
| test_dynamic_grammar.test | RUN | 2.171384 | 11.466868 | 10.308977 | 0.004207 | 0.004055 | 0.003910 |
| test_skip.test | RUN | 2.451457 | 11.839239 | 12.213344 | 0.003830 | 0.004133 | 0.004158 |
| multiple_defs.test | LINK | 4.133059 | 21.797661 | 20.058293 | — | — | — |
| test_basic_regex.test | COMPILE | 0.946044 | 1.872605 | 2.877282 | — | — | — |
| test_match_results.test | COMPILE | 0.615758 | 1.335246 | 1.960912 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.632787 | 1.312554 | 2.002682 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.915310 | 2.116317 | 3.017900 | — | — | — |
| test_regex_constants.test | COMPILE | 0.049673 | 0.087391 | 0.100337 | — | — | — |
| test_regex_error.test | COMPILE | 0.337870 | 0.707439 | 1.082589 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.589655 | 1.317826 | 1.894821 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.904385 | 2.055369 | 2.586844 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.591323 | 1.298641 | 1.927347 | — | — | — |
| test_regex_traits.test | COMPILE | 0.356096 | 0.693078 | 1.021309 | — | — | — |
| test_sub_match.test | COMPILE | 0.294149 | 0.552883 | 0.671620 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.103× | 1.092×, 1.114× | 1.034× |
| clang | 0.930× | 0.937×, 0.923× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 2 | 0.010155s | 0.014648s | 0.009259s | byte equality observed |
| c_traits_u.test | 2 | 0.011091s | 0.015888s | 0.009722s | byte equality observed |
| misc1.test | 7 | 0.003593s | 0.003479s | 0.003309s | byte equality observed |
| misc2.test | 7 | 0.003074s | 0.002985s | 0.003030s | byte equality observed |
| regress.test | 2 | 0.014801s | 0.017070s | 0.011568s | byte equality observed |
| regress_u.test | 2 | 0.015069s | 0.017856s | 0.012527s | byte equality observed |
| test1.test | 8 | 0.002700s | 0.002733s | 0.002614s | byte equality observed |
| test10.test | 8 | 0.002711s | 0.002641s | 0.002625s | byte equality observed |
| test10u.test | 8 | 0.002671s | 0.002704s | 0.002683s | byte equality observed |
| test11.test | 8 | 0.002648s | 0.002704s | 0.002649s | byte equality observed |
| test11u.test | 8 | 0.002716s | 0.002723s | 0.002627s | byte equality observed |
| test1u.test | 8 | 0.002686s | 0.002733s | 0.002632s | byte equality observed |
| test2.test | 8 | 0.002745s | 0.002791s | 0.002716s | byte equality observed |
| test2u.test | 8 | 0.002800s | 0.002854s | 0.002659s | byte equality observed |
| test3.test | 8 | 0.002791s | 0.002806s | 0.002658s | byte equality observed |
| test3u.test | 8 | 0.002765s | 0.002890s | 0.002643s | byte equality observed |
| test4.test | 7 | 0.002707s | 0.002816s | 0.002690s | byte equality observed |
| test4u.test | 8 | 0.002720s | 0.002782s | 0.002641s | byte equality observed |
| test5.test | 8 | 0.002717s | 0.002815s | 0.002672s | byte equality observed |
| test5u.test | 8 | 0.002722s | 0.002798s | 0.002658s | byte equality observed |
| test6.test | 8 | 0.002707s | 0.002643s | 0.002646s | byte equality observed |
| test6u.test | 8 | 0.002710s | 0.002785s | 0.002561s | byte equality observed |
| test7.test | 8 | 0.002696s | 0.002746s | 0.002618s | byte equality observed |
| test7u.test | 8 | 0.002712s | 0.002700s | 0.002614s | byte equality observed |
| test8.test | 8 | 0.002703s | 0.002720s | 0.002568s | byte equality observed |
| test8u.test | 8 | 0.002722s | 0.002720s | 0.002612s | byte equality observed |
| test9.test | 8 | 0.002682s | 0.002776s | 0.002641s | byte equality observed |
| test9u.test | 8 | 0.002728s | 0.002754s | 0.002627s | byte equality observed |
| test_actions.test | 7 | 0.003624s | 0.003592s | 0.003515s | byte equality observed |
| test_assert.test | 8 | 0.002901s | 0.002875s | 0.002842s | byte equality observed |
| test_assert_with_placeholder.test | 9 | 0.002675s | 0.002664s | 0.002600s | byte equality observed |
| test_cycles.test | 8 | 0.002762s | 0.002733s | 0.002651s | byte equality observed |
| test_dynamic.test | 9 | 0.002664s | 0.002664s | 0.002637s | byte equality observed |
| test_dynamic_grammar.test | 8 | 0.002887s | 0.002907s | 0.002887s | byte equality observed |
| test_format.test | 8 | 0.002832s | 0.002849s | 0.002684s | byte equality observed |
| test_non_char.test | 8 | 0.002819s | 0.002742s | 0.002722s | byte equality observed |
| test_skip.test | 8 | 0.002711s | 0.002649s | 0.002634s | byte equality observed |
| test_static.test | 8 | 0.002522s | 0.002482s | 0.002511s | byte equality observed |
| test_symbols.test | 7 | 0.002963s | 0.003117s | 0.002806s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
