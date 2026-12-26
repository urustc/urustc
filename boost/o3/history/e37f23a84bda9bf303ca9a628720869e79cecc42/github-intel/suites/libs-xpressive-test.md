# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 3.504706 | 22.820135 | 17.258271 | 0.013387 | 0.014533 | 0.011408 |
| regress_u.test | RUN | 3.661251 | 23.448025 | 17.487612 | 0.013149 | 0.014746 | 0.011930 |
| c_traits.test | RUN | 3.561594 | 22.515170 | 16.909810 | 0.009968 | 0.012410 | 0.010123 |
| c_traits_u.test | RUN | 3.711169 | 23.254802 | 17.359832 | 0.010959 | 0.012983 | 0.010444 |
| test1.test | RUN | 1.261766 | 5.679888 | 5.055152 | 0.002648 | 0.003042 | 0.003036 |
| test2.test | RUN | 1.662645 | 8.103426 | 7.342430 | 0.002933 | 0.003214 | 0.003032 |
| test3.test | RUN | 1.649411 | 8.131338 | 7.498165 | 0.002885 | 0.003160 | 0.003111 |
| test4.test | RUN | 1.436365 | 6.714459 | 6.111278 | 0.002973 | 0.003135 | 0.003021 |
| test5.test | RUN | 1.525391 | 7.173102 | 6.592156 | 0.002792 | 0.002918 | 0.003028 |
| test6.test | RUN | 1.365964 | 6.046471 | 5.538235 | 0.003213 | 0.003054 | 0.003031 |
| test7.test | RUN | 1.326000 | 6.231646 | 5.616052 | 0.002875 | 0.003087 | 0.003003 |
| test8.test | RUN | 1.300828 | 6.032191 | 5.403583 | 0.002946 | 0.003134 | 0.003162 |
| test9.test | RUN | 1.426919 | 6.522954 | 6.184667 | 0.002995 | 0.002986 | 0.002995 |
| test10.test | RUN | 1.399757 | 6.197333 | 5.714615 | 0.002898 | 0.002662 | 0.002766 |
| test11.test | RUN | 1.369097 | 5.990149 | 5.590384 | 0.002760 | 0.003044 | 0.002919 |
| test1u.test | RUN | 1.240435 | 5.435777 | 4.863957 | 0.003206 | 0.003012 | 0.003094 |
| test2u.test | RUN | 1.721600 | 8.395771 | 7.508121 | 0.003135 | 0.002744 | 0.003073 |
| test3u.test | RUN | 1.710814 | 8.640237 | 7.740087 | 0.002787 | 0.003041 | 0.003139 |
| test4u.test | RUN | 1.472751 | 6.645196 | 6.015476 | 0.003015 | 0.003037 | 0.002983 |
| test5u.test | RUN | 1.574516 | 7.378978 | 6.775196 | 0.002846 | 0.003092 | 0.003052 |
| test6u.test | RUN | 1.439759 | 6.112820 | 5.625807 | 0.003039 | 0.002999 | 0.003098 |
| test7u.test | RUN | 1.364306 | 6.409184 | 5.745564 | 0.002971 | 0.003223 | 0.002993 |
| test8u.test | RUN | 1.304633 | 6.015631 | 5.368420 | 0.002944 | 0.002868 | 0.002996 |
| test9u.test | RUN | 1.427364 | 6.430607 | 6.181565 | 0.003043 | 0.003173 | 0.003046 |
| test10u.test | RUN | 1.395988 | 6.118585 | 5.584149 | 0.002907 | 0.002863 | 0.002944 |
| test11u.test | RUN | 1.440603 | 6.114527 | 5.845010 | 0.003155 | 0.003072 | 0.002958 |
| misc1.test | RUN | 2.650319 | 15.676802 | 12.890979 | 0.003887 | 0.003746 | 0.003938 |
| misc2.test | RUN | 2.610178 | 14.745454 | 12.491001 | 0.003228 | 0.003475 | 0.003315 |
| test_format.test | RUN | 2.729127 | 18.417011 | 14.286527 | 0.003113 | 0.003120 | 0.003234 |
| test_cycles.test | RUN | 1.189088 | 5.456882 | 4.481807 | 0.003015 | 0.003087 | 0.003035 |
| test_non_char.test | RUN | 2.241661 | 12.667320 | 10.533155 | 0.003030 | 0.003055 | 0.003128 |
| test_static.test | RUN | 1.103158 | 4.756623 | 3.936398 | 0.002933 | 0.002800 | 0.002677 |
| test_actions.test | RUN | 2.655005 | 15.066753 | 12.817852 | 0.003763 | 0.004075 | 0.003711 |
| test_assert.test | RUN | 1.547537 | 6.500001 | 5.819595 | 0.003253 | 0.003165 | 0.003136 |
| test_assert_with_placeholder.test | RUN | 1.449715 | 5.855342 | 5.316124 | 0.003034 | 0.002946 | 0.002930 |
| test_symbols.test | RUN | 2.873907 | 14.778245 | 14.284836 | 0.003838 | 0.003782 | 0.003827 |
| test_dynamic.test | RUN | 1.857790 | 10.167882 | 8.400017 | 0.003206 | 0.002919 | 0.002967 |
| test_dynamic_grammar.test | RUN | 1.927894 | 10.717325 | 8.679922 | 0.003107 | 0.003357 | 0.003097 |
| test_skip.test | RUN | 2.188304 | 10.905136 | 9.985146 | 0.002948 | 0.003084 | 0.002989 |
| multiple_defs.test | LINK | 3.643865 | 19.817448 | 16.882785 | — | — | — |
| test_basic_regex.test | COMPILE | 0.719745 | 1.570540 | 2.049426 | — | — | — |
| test_match_results.test | COMPILE | 0.483922 | 1.079268 | 1.435486 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.492153 | 1.096420 | 1.411205 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.732723 | 1.678064 | 2.136948 | — | — | — |
| test_regex_constants.test | COMPILE | 0.039306 | 0.067743 | 0.071960 | — | — | — |
| test_regex_error.test | COMPILE | 0.274481 | 0.555463 | 0.757215 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.486020 | 1.055426 | 1.363737 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.687000 | 1.684636 | 1.964807 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.487811 | 1.058295 | 1.365327 | — | — | — |
| test_regex_traits.test | COMPILE | 0.284219 | 0.559688 | 0.647592 | — | — | — |
| test_sub_match.test | COMPILE | 0.240815 | 0.378100 | 0.511097 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.069× | 1.070×, 1.067× | 0.994× |
| clang | 0.950× | 0.958×, 0.943× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.008610s | 0.011017s | 0.008796s | byte equality observed |
| c_traits_u.test | 3 | 0.009600s | 0.011576s | 0.009195s | byte equality observed |
| misc1.test | 8 | 0.002587s | 0.002611s | 0.002587s | byte equality observed |
| misc2.test | 9 | 0.002329s | 0.002290s | 0.002271s | byte equality observed |
| regress.test | 2 | 0.011739s | 0.013109s | 0.010224s | byte equality observed |
| regress_u.test | 2 | 0.011654s | 0.013177s | 0.010568s | byte equality observed |
| test1.test | 10 | 0.002153s | 0.002132s | 0.002089s | byte equality observed |
| test10.test | 10 | 0.002088s | 0.002070s | 0.002031s | byte equality observed |
| test10u.test | 9 | 0.002070s | 0.002089s | 0.002064s | byte equality observed |
| test11.test | 10 | 0.002094s | 0.002118s | 0.002038s | byte equality observed |
| test11u.test | 10 | 0.002085s | 0.002097s | 0.002032s | byte equality observed |
| test1u.test | 10 | 0.002110s | 0.002104s | 0.002083s | byte equality observed |
| test2.test | 7 | 0.002188s | 0.002188s | 0.002142s | byte equality observed |
| test2u.test | 10 | 0.002184s | 0.002160s | 0.002099s | byte equality observed |
| test3.test | 10 | 0.002184s | 0.002200s | 0.002070s | byte equality observed |
| test3u.test | 10 | 0.002182s | 0.002199s | 0.002109s | byte equality observed |
| test4.test | 10 | 0.002117s | 0.002158s | 0.002050s | byte equality observed |
| test4u.test | 10 | 0.002151s | 0.002132s | 0.002092s | byte equality observed |
| test5.test | 10 | 0.002121s | 0.002175s | 0.002109s | byte equality observed |
| test5u.test | 10 | 0.002153s | 0.002158s | 0.002104s | byte equality observed |
| test6.test | 10 | 0.002113s | 0.002089s | 0.002039s | byte equality observed |
| test6u.test | 7 | 0.002101s | 0.002168s | 0.002064s | byte equality observed |
| test7.test | 6 | 0.002143s | 0.002140s | 0.002040s | byte equality observed |
| test7u.test | 5 | 0.002113s | 0.002124s | 0.002088s | byte equality observed |
| test8.test | 7 | 0.002090s | 0.002094s | 0.002053s | byte equality observed |
| test8u.test | 9 | 0.002147s | 0.002144s | 0.002029s | byte equality observed |
| test9.test | 10 | 0.002112s | 0.002145s | 0.002057s | byte equality observed |
| test9u.test | 10 | 0.002097s | 0.002120s | 0.002017s | byte equality observed |
| test_actions.test | 9 | 0.002544s | 0.002566s | 0.002495s | byte equality observed |
| test_assert.test | 9 | 0.002199s | 0.002177s | 0.002105s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.002088s | 0.002081s | 0.002012s | byte equality observed |
| test_cycles.test | 10 | 0.002119s | 0.002108s | 0.002086s | byte equality observed |
| test_dynamic.test | 10 | 0.002089s | 0.002055s | 0.002026s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.002206s | 0.002212s | 0.002199s | byte equality observed |
| test_format.test | 10 | 0.002214s | 0.002179s | 0.002138s | byte equality observed |
| test_non_char.test | 10 | 0.002155s | 0.002158s | 0.002123s | byte equality observed |
| test_skip.test | 10 | 0.002106s | 0.002066s | 0.001992s | byte equality observed |
| test_static.test | 10 | 0.001934s | 0.001912s | 0.001932s | byte equality observed |
| test_symbols.test | 9 | 0.002228s | 0.002199s | 0.002185s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
