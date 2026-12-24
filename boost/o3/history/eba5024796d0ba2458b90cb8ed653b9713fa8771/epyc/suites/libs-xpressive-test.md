# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 3.667130 | 23.250213 | 19.941497 | 0.016168 | 0.019616 | 0.013435 |
| regress_u.test | RUN | 3.920304 | 23.763228 | 19.824592 | 0.014692 | 0.018181 | 0.013856 |
| c_traits.test | RUN | 3.623908 | 22.778423 | 18.982221 | 0.010282 | 0.015609 | 0.011221 |
| c_traits_u.test | RUN | 3.774948 | 23.597528 | 19.856435 | 0.012650 | 0.017315 | 0.011924 |
| test1.test | RUN | 1.421448 | 6.060310 | 6.216909 | 0.003529 | 0.003983 | 0.003399 |
| test2.test | RUN | 1.878539 | 8.598348 | 8.729052 | 0.003669 | 0.003777 | 0.003567 |
| test3.test | RUN | 1.877650 | 8.577194 | 8.991597 | 0.003514 | 0.003801 | 0.003829 |
| test4.test | RUN | 1.649083 | 7.019825 | 7.318610 | 0.003584 | 0.003789 | 0.003744 |
| test5.test | RUN | 1.738625 | 7.586118 | 7.966443 | 0.003677 | 0.003874 | 0.003566 |
| test6.test | RUN | 1.579742 | 6.441145 | 6.908312 | 0.003237 | 0.004030 | 0.003649 |
| test7.test | RUN | 1.528221 | 6.634315 | 6.851341 | 0.003595 | 0.003684 | 0.003306 |
| test8.test | RUN | 1.510919 | 6.394457 | 6.697303 | 0.003667 | 0.003819 | 0.003819 |
| test9.test | RUN | 1.641548 | 6.970866 | 7.429303 | 0.003743 | 0.003652 | 0.003611 |
| test10.test | RUN | 1.634720 | 6.617509 | 7.057731 | 0.003473 | 0.003615 | 0.003706 |
| test11.test | RUN | 1.571441 | 6.367806 | 6.968092 | 0.003598 | 0.003704 | 0.003510 |
| test1u.test | RUN | 1.461425 | 5.990615 | 6.041765 | 0.003388 | 0.003876 | 0.003953 |
| test2u.test | RUN | 1.960233 | 8.765908 | 8.997202 | 0.003760 | 0.003959 | 0.003304 |
| test3u.test | RUN | 1.906877 | 8.942258 | 9.082934 | 0.003844 | 0.004154 | 0.003859 |
| test4u.test | RUN | 1.659840 | 6.908586 | 7.301683 | 0.004007 | 0.003836 | 0.003992 |
| test5u.test | RUN | 1.760805 | 7.735338 | 8.204529 | 0.003480 | 0.004097 | 0.003716 |
| test6u.test | RUN | 1.642748 | 6.485043 | 6.898316 | 0.003710 | 0.003797 | 0.003744 |
| test7u.test | RUN | 1.574420 | 6.772307 | 6.883386 | 0.003694 | 0.003999 | 0.003712 |
| test8u.test | RUN | 1.499172 | 6.322598 | 6.584547 | 0.003387 | 0.004070 | 0.004003 |
| test9u.test | RUN | 1.622387 | 6.961089 | 7.516312 | 0.003647 | 0.004006 | 0.004016 |
| test10u.test | RUN | 1.622122 | 6.513601 | 6.902041 | 0.003604 | 0.003955 | 0.003575 |
| test11u.test | RUN | 1.611913 | 6.549538 | 7.179722 | 0.004080 | 0.003987 | 0.003833 |
| misc1.test | RUN | 2.924556 | 16.271761 | 14.972381 | 0.004588 | 0.005313 | 0.004633 |
| misc2.test | RUN | 2.839194 | 15.254874 | 14.533139 | 0.004130 | 0.004373 | 0.004424 |
| test_format.test | RUN | 3.020585 | 18.685166 | 16.114092 | 0.003823 | 0.003915 | 0.003594 |
| test_cycles.test | RUN | 1.369905 | 5.905037 | 5.737434 | 0.003839 | 0.003972 | 0.003836 |
| test_non_char.test | RUN | 2.448398 | 12.992082 | 12.359429 | 0.003539 | 0.003934 | 0.004070 |
| test_static.test | RUN | 1.289449 | 5.294885 | 5.032159 | 0.003753 | 0.003318 | 0.003270 |
| test_actions.test | RUN | 2.992331 | 15.872098 | 15.307404 | 0.005362 | 0.005573 | 0.005080 |
| test_assert.test | RUN | 1.789345 | 6.969005 | 7.283740 | 0.004143 | 0.004350 | 0.004353 |
| test_assert_with_placeholder.test | RUN | 1.698653 | 6.259361 | 6.616832 | 0.004684 | 0.003802 | 0.003792 |
| test_symbols.test | RUN | 3.159731 | 15.579950 | 16.938840 | 0.004821 | 0.005209 | 0.005554 |
| test_dynamic.test | RUN | 1.994646 | 10.489944 | 9.919954 | 0.003909 | 0.003446 | 0.003886 |
| test_dynamic_grammar.test | RUN | 2.131679 | 11.143137 | 10.459551 | 0.004385 | 0.004147 | 0.004359 |
| test_skip.test | RUN | 2.441592 | 11.450654 | 11.879825 | 0.003820 | 0.003789 | 0.003773 |
| multiple_defs.test | LINK | 4.010286 | 20.758173 | 19.705805 | — | — | — |
| test_basic_regex.test | COMPILE | 0.887085 | 1.811993 | 2.927693 | — | — | — |
| test_match_results.test | COMPILE | 0.602706 | 1.276484 | 1.948568 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.594724 | 1.286257 | 2.012290 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.912949 | 1.987995 | 2.953089 | — | — | — |
| test_regex_constants.test | COMPILE | 0.048519 | 0.085565 | 0.087733 | — | — | — |
| test_regex_error.test | COMPILE | 0.329611 | 0.675040 | 1.071972 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.588538 | 1.241397 | 1.887439 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.900110 | 1.936436 | 2.771032 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.542262 | 1.228608 | 1.787050 | — | — | — |
| test_regex_traits.test | COMPILE | 0.345237 | 0.659391 | 1.016816 | — | — | — |
| test_sub_match.test | COMPILE | 0.298593 | 0.549238 | 0.675974 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.103× | 1.093×, 1.112× | 0.992× |
| clang | 0.932× | 0.930×, 0.934× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 2 | 0.010195s | 0.014895s | 0.009115s | byte equality observed |
| c_traits_u.test | 2 | 0.011432s | 0.015608s | 0.009819s | byte equality observed |
| misc1.test | 7 | 0.003385s | 0.003381s | 0.003269s | byte equality observed |
| misc2.test | 8 | 0.003023s | 0.002977s | 0.002962s | byte equality observed |
| regress.test | 2 | 0.014813s | 0.017566s | 0.011850s | byte equality observed |
| regress_u.test | 2 | 0.014628s | 0.017412s | 0.012324s | byte equality observed |
| test1.test | 8 | 0.002648s | 0.002652s | 0.002666s | byte equality observed |
| test10.test | 9 | 0.002668s | 0.002592s | 0.002607s | byte equality observed |
| test10u.test | 8 | 0.002596s | 0.002637s | 0.002632s | byte equality observed |
| test11.test | 9 | 0.002661s | 0.002630s | 0.002579s | byte equality observed |
| test11u.test | 8 | 0.002667s | 0.002702s | 0.002650s | byte equality observed |
| test1u.test | 8 | 0.002638s | 0.002684s | 0.002650s | byte equality observed |
| test2.test | 8 | 0.002694s | 0.002707s | 0.002627s | byte equality observed |
| test2u.test | 9 | 0.002725s | 0.002789s | 0.002602s | byte equality observed |
| test3.test | 8 | 0.002735s | 0.002772s | 0.002663s | byte equality observed |
| test3u.test | 8 | 0.002687s | 0.002770s | 0.002637s | byte equality observed |
| test4.test | 8 | 0.002679s | 0.002746s | 0.002580s | byte equality observed |
| test4u.test | 9 | 0.002693s | 0.002687s | 0.002642s | byte equality observed |
| test5.test | 8 | 0.002681s | 0.002732s | 0.002637s | byte equality observed |
| test5u.test | 8 | 0.002694s | 0.002735s | 0.002661s | byte equality observed |
| test6.test | 8 | 0.002679s | 0.002636s | 0.002558s | byte equality observed |
| test6u.test | 9 | 0.002641s | 0.002649s | 0.002569s | byte equality observed |
| test7.test | 8 | 0.002669s | 0.002673s | 0.002559s | byte equality observed |
| test7u.test | 8 | 0.002612s | 0.002730s | 0.002573s | byte equality observed |
| test8.test | 9 | 0.002583s | 0.002666s | 0.002593s | byte equality observed |
| test8u.test | 8 | 0.002669s | 0.002659s | 0.002528s | byte equality observed |
| test9.test | 8 | 0.002662s | 0.002635s | 0.002588s | byte equality observed |
| test9u.test | 7 | 0.002652s | 0.002629s | 0.002578s | byte equality observed |
| test_actions.test | 7 | 0.003515s | 0.003508s | 0.003455s | byte equality observed |
| test_assert.test | 8 | 0.002823s | 0.002812s | 0.002719s | byte equality observed |
| test_assert_with_placeholder.test | 8 | 0.002597s | 0.002552s | 0.002581s | byte equality observed |
| test_cycles.test | 8 | 0.002716s | 0.002639s | 0.002643s | byte equality observed |
| test_dynamic.test | 9 | 0.002662s | 0.002575s | 0.002575s | byte equality observed |
| test_dynamic_grammar.test | 8 | 0.002905s | 0.002838s | 0.002797s | byte equality observed |
| test_format.test | 8 | 0.002774s | 0.002719s | 0.002634s | byte equality observed |
| test_non_char.test | 7 | 0.002682s | 0.002706s | 0.002753s | byte equality observed |
| test_skip.test | 8 | 0.002619s | 0.002473s | 0.002558s | byte equality observed |
| test_static.test | 9 | 0.002396s | 0.002326s | 0.002286s | byte equality observed |
| test_symbols.test | 7 | 0.003161s | 0.003257s | 0.003002s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
