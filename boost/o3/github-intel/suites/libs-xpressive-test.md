# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.406967 | 16.961949 | 12.617115 | 0.008790 | 0.010500 | 0.008443 |
| regress_u.test | RUN | 2.513463 | 17.360825 | 12.814478 | 0.008896 | 0.010716 | 0.008643 |
| c_traits.test | RUN | 2.377638 | 16.672993 | 12.374207 | 0.007098 | 0.008878 | 0.007134 |
| c_traits_u.test | RUN | 2.536794 | 17.163148 | 12.660421 | 0.007689 | 0.009705 | 0.007344 |
| test1.test | RUN | 0.865613 | 4.112817 | 3.651014 | 0.002037 | 0.002406 | 0.002225 |
| test2.test | RUN | 1.174515 | 5.932782 | 5.322065 | 0.001982 | 0.002279 | 0.002339 |
| test3.test | RUN | 1.161737 | 6.015888 | 5.423496 | 0.002089 | 0.002384 | 0.002383 |
| test4.test | RUN | 1.021589 | 4.888225 | 4.418960 | 0.002400 | 0.002248 | 0.002306 |
| test5.test | RUN | 1.092164 | 5.265013 | 4.770678 | 0.002072 | 0.002316 | 0.002218 |
| test6.test | RUN | 0.977883 | 4.405448 | 4.010892 | 0.002307 | 0.002243 | 0.002274 |
| test7.test | RUN | 0.932986 | 4.579407 | 4.051561 | 0.002038 | 0.002241 | 0.002315 |
| test8.test | RUN | 0.921817 | 4.374651 | 3.864222 | 0.002218 | 0.002326 | 0.002179 |
| test9.test | RUN | 0.998145 | 4.760176 | 4.348836 | 0.002053 | 0.002355 | 0.002288 |
| test10.test | RUN | 0.994862 | 4.503933 | 4.020103 | 0.001906 | 0.002240 | 0.002037 |
| test11.test | RUN | 0.955874 | 4.319737 | 4.020305 | 0.001958 | 0.002136 | 0.002255 |
| test1u.test | RUN | 0.879205 | 4.087159 | 3.480105 | 0.002040 | 0.002247 | 0.002324 |
| test2u.test | RUN | 1.186928 | 6.101782 | 5.562951 | 0.002221 | 0.002267 | 0.001978 |
| test3u.test | RUN | 1.193855 | 6.282896 | 5.675755 | 0.002000 | 0.002302 | 0.002350 |
| test4u.test | RUN | 1.033907 | 4.838685 | 4.426571 | 0.002104 | 0.002346 | 0.002240 |
| test5u.test | RUN | 1.086975 | 5.393343 | 4.976930 | 0.002200 | 0.002356 | 0.002373 |
| test6u.test | RUN | 0.983906 | 4.504219 | 4.020946 | 0.002060 | 0.002335 | 0.002320 |
| test7u.test | RUN | 0.969484 | 4.694169 | 4.114352 | 0.002231 | 0.002391 | 0.002209 |
| test8u.test | RUN | 0.927777 | 4.324155 | 3.847945 | 0.002025 | 0.002252 | 0.002325 |
| test9u.test | RUN | 1.002560 | 4.668540 | 4.445336 | 0.001987 | 0.002617 | 0.002301 |
| test10u.test | RUN | 0.997114 | 4.455376 | 3.964322 | 0.001994 | 0.002204 | 0.002261 |
| test11u.test | RUN | 1.009169 | 4.486287 | 4.128103 | 0.002079 | 0.002295 | 0.002397 |
| misc1.test | RUN | 1.845617 | 11.585802 | 9.428469 | 0.002641 | 0.002871 | 0.002700 |
| misc2.test | RUN | 1.835612 | 10.931961 | 8.965271 | 0.002349 | 0.002439 | 0.002624 |
| test_format.test | RUN | 1.939787 | 13.665299 | 10.546286 | 0.002159 | 0.002581 | 0.002439 |
| test_cycles.test | RUN | 0.828542 | 3.978831 | 3.215445 | 0.001982 | 0.002274 | 0.002317 |
| test_non_char.test | RUN | 1.569074 | 9.499927 | 7.821804 | 0.002182 | 0.002451 | 0.002302 |
| test_static.test | RUN | 0.793041 | 3.688479 | 2.862335 | 0.002104 | 0.002232 | 0.002406 |
| test_actions.test | RUN | 1.899731 | 11.189637 | 9.512994 | 0.002734 | 0.002857 | 0.002918 |
| test_assert.test | RUN | 1.095787 | 4.731866 | 4.271429 | 0.002316 | 0.002406 | 0.002630 |
| test_assert_with_placeholder.test | RUN | 1.033512 | 4.315362 | 3.906458 | 0.002067 | 0.002423 | 0.002185 |
| test_symbols.test | RUN | 2.003241 | 11.027064 | 10.694367 | 0.002658 | 0.002769 | 0.002844 |
| test_dynamic.test | RUN | 1.293135 | 7.490929 | 6.256632 | 0.002041 | 0.002414 | 0.002302 |
| test_dynamic_grammar.test | RUN | 1.326190 | 7.947295 | 6.334077 | 0.002460 | 0.002478 | 0.002314 |
| test_skip.test | RUN | 1.542889 | 8.118946 | 7.459418 | 0.002169 | 0.002422 | 0.002288 |
| multiple_defs.test | LINK | 2.552962 | 14.657568 | 12.354567 | — | — | — |
| test_basic_regex.test | COMPILE | 0.520592 | 1.107479 | 1.518938 | — | — | — |
| test_match_results.test | COMPILE | 0.342480 | 0.758713 | 1.057117 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.343324 | 0.754656 | 1.026171 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.518154 | 1.232156 | 1.552542 | — | — | — |
| test_regex_constants.test | COMPILE | 0.027381 | 0.049731 | 0.053220 | — | — | — |
| test_regex_error.test | COMPILE | 0.191755 | 0.406839 | 0.557998 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.340910 | 0.759591 | 0.978996 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.501467 | 1.232101 | 1.334885 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.342766 | 0.772429 | 0.979483 | — | — | — |
| test_regex_traits.test | COMPILE | 0.199027 | 0.406957 | 0.514363 | — | — | — |
| test_sub_match.test | COMPILE | 0.158386 | 0.330413 | 0.348959 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.094× | 1.094×, 1.094× | 1.005× |
| clang | 0.967× | 0.974×, 0.961× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 4 | 0.004916s | 0.006579s | 0.004835s | byte equality observed |
| c_traits_u.test | 3 | 0.005182s | 0.006731s | 0.005133s | byte equality observed |
| misc1.test | 10 | 0.001515s | 0.001504s | 0.001502s | byte equality observed |
| misc2.test | 10 | 0.001408s | 0.001393s | 0.001357s | byte equality observed |
| regress.test | 3 | 0.005870s | 0.007166s | 0.005406s | byte equality observed |
| regress_u.test | 3 | 0.006062s | 0.007424s | 0.005666s | byte equality observed |
| test1.test | 10 | 0.001289s | 0.001268s | 0.001314s | byte equality observed |
| test10.test | 10 | 0.001278s | 0.001242s | 0.001245s | byte equality observed |
| test10u.test | 10 | 0.001279s | 0.001240s | 0.001229s | byte equality observed |
| test11.test | 10 | 0.001285s | 0.001247s | 0.001266s | byte equality observed |
| test11u.test | 10 | 0.001294s | 0.001240s | 0.001282s | byte equality observed |
| test1u.test | 8 | 0.001265s | 0.001267s | 0.001268s | byte equality observed |
| test2.test | 10 | 0.001313s | 0.001328s | 0.001272s | byte equality observed |
| test2u.test | 10 | 0.001303s | 0.001307s | 0.001319s | byte equality observed |
| test3.test | 10 | 0.001333s | 0.001304s | 0.001318s | byte equality observed |
| test3u.test | 10 | 0.001330s | 0.001317s | 0.001325s | byte equality observed |
| test4.test | 10 | 0.001295s | 0.001282s | 0.001305s | byte equality observed |
| test4u.test | 10 | 0.001296s | 0.001270s | 0.001304s | byte equality observed |
| test5.test | 10 | 0.001288s | 0.001310s | 0.001283s | byte equality observed |
| test5u.test | 10 | 0.001297s | 0.001311s | 0.001264s | byte equality observed |
| test6.test | 10 | 0.001277s | 0.001280s | 0.001245s | byte equality observed |
| test6u.test | 10 | 0.001280s | 0.001280s | 0.001240s | byte equality observed |
| test7.test | 10 | 0.001293s | 0.001279s | 0.001257s | byte equality observed |
| test7u.test | 10 | 0.001297s | 0.001276s | 0.001259s | byte equality observed |
| test8.test | 10 | 0.001245s | 0.001257s | 0.001264s | byte equality observed |
| test8u.test | 10 | 0.001270s | 0.001304s | 0.001255s | byte equality observed |
| test9.test | 10 | 0.001287s | 0.001267s | 0.001286s | byte equality observed |
| test9u.test | 10 | 0.001275s | 0.001303s | 0.001253s | byte equality observed |
| test_actions.test | 10 | 0.001496s | 0.001505s | 0.001464s | byte equality observed |
| test_assert.test | 10 | 0.001352s | 0.001308s | 0.001338s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001241s | 0.001281s | 0.001263s | byte equality observed |
| test_cycles.test | 10 | 0.001292s | 0.001279s | 0.001263s | byte equality observed |
| test_dynamic.test | 10 | 0.001264s | 0.001264s | 0.001269s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.001319s | 0.001309s | 0.001318s | byte equality observed |
| test_format.test | 10 | 0.001326s | 0.001325s | 0.001284s | byte equality observed |
| test_non_char.test | 10 | 0.001329s | 0.001302s | 0.001277s | byte equality observed |
| test_skip.test | 10 | 0.001268s | 0.001231s | 0.001244s | byte equality observed |
| test_static.test | 10 | 0.001266s | 0.001223s | 0.001232s | byte equality observed |
| test_symbols.test | 10 | 0.001462s | 0.001441s | 0.001415s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
