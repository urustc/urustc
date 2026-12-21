# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.589486 | 16.786789 | 12.558590 | 0.008979 | 0.010415 | 0.008111 |
| regress_u.test | RUN | 2.697615 | 17.334270 | 12.444032 | 0.008910 | 0.010755 | 0.008277 |
| c_traits.test | RUN | 2.601871 | 16.553267 | 12.211930 | 0.006935 | 0.009000 | 0.007089 |
| c_traits_u.test | RUN | 2.747878 | 17.220412 | 12.269559 | 0.007917 | 0.009948 | 0.007678 |
| test1.test | RUN | 0.902240 | 4.079499 | 3.658650 | 0.002168 | 0.002252 | 0.002067 |
| test2.test | RUN | 1.206116 | 5.995917 | 5.278619 | 0.002205 | 0.002380 | 0.002088 |
| test3.test | RUN | 1.208246 | 5.988160 | 5.428143 | 0.002040 | 0.002435 | 0.002046 |
| test4.test | RUN | 1.061197 | 4.863554 | 4.316216 | 0.001994 | 0.002219 | 0.001990 |
| test5.test | RUN | 1.103536 | 5.308130 | 4.639498 | 0.001975 | 0.002281 | 0.002120 |
| test6.test | RUN | 0.997290 | 4.515454 | 3.977168 | 0.002198 | 0.002438 | 0.002147 |
| test7.test | RUN | 0.958675 | 4.565553 | 3.942027 | 0.002143 | 0.002213 | 0.002120 |
| test8.test | RUN | 0.949119 | 4.455981 | 3.776174 | 0.001987 | 0.002182 | 0.002029 |
| test9.test | RUN | 1.023588 | 4.810878 | 4.315697 | 0.002148 | 0.002331 | 0.001956 |
| test10.test | RUN | 1.017881 | 4.640562 | 3.993645 | 0.001813 | 0.002137 | 0.001949 |
| test11.test | RUN | 0.992219 | 4.396815 | 3.982632 | 0.002044 | 0.002376 | 0.002095 |
| test1u.test | RUN | 0.889176 | 4.127785 | 3.458470 | 0.002151 | 0.002198 | 0.002116 |
| test2u.test | RUN | 1.240879 | 6.169167 | 5.477425 | 0.002214 | 0.002360 | 0.002163 |
| test3u.test | RUN | 1.242720 | 6.388453 | 5.551545 | 0.002023 | 0.002357 | 0.002314 |
| test4u.test | RUN | 1.076870 | 4.887165 | 4.361169 | 0.002323 | 0.002485 | 0.002167 |
| test5u.test | RUN | 1.149686 | 5.412638 | 4.943162 | 0.002089 | 0.002283 | 0.002192 |
| test6u.test | RUN | 1.021198 | 4.538487 | 4.056002 | 0.002070 | 0.002337 | 0.002082 |
| test7u.test | RUN | 1.006463 | 4.778243 | 4.230344 | 0.002088 | 0.002392 | 0.002121 |
| test8u.test | RUN | 0.960427 | 4.434754 | 3.892171 | 0.002034 | 0.002420 | 0.002024 |
| test9u.test | RUN | 1.027747 | 4.775332 | 4.346101 | 0.002076 | 0.002420 | 0.002153 |
| test10u.test | RUN | 1.015384 | 4.527654 | 4.025009 | 0.002027 | 0.002145 | 0.002092 |
| test11u.test | RUN | 1.053118 | 4.612995 | 4.141871 | 0.002186 | 0.002458 | 0.002151 |
| misc1.test | RUN | 1.952948 | 11.858952 | 9.378308 | 0.002636 | 0.002659 | 0.002681 |
| misc2.test | RUN | 1.893479 | 11.026965 | 8.835599 | 0.002119 | 0.002339 | 0.002204 |
| test_format.test | RUN | 2.028125 | 13.893484 | 10.140088 | 0.002164 | 0.002373 | 0.002161 |
| test_cycles.test | RUN | 0.862104 | 4.029286 | 3.321905 | 0.002064 | 0.002316 | 0.002305 |
| test_non_char.test | RUN | 1.672319 | 9.464235 | 7.553164 | 0.002172 | 0.002344 | 0.002078 |
| test_static.test | RUN | 0.787113 | 3.697754 | 2.937903 | 0.002032 | 0.002204 | 0.002035 |
| test_actions.test | RUN | 1.980673 | 11.196391 | 9.085683 | 0.002675 | 0.002863 | 0.002644 |
| test_assert.test | RUN | 1.087575 | 4.730343 | 4.251857 | 0.002280 | 0.002273 | 0.002169 |
| test_assert_with_placeholder.test | RUN | 1.031401 | 4.378447 | 3.760365 | 0.002020 | 0.002205 | 0.002115 |
| test_symbols.test | RUN | 2.044091 | 11.050076 | 10.377908 | 0.002600 | 0.002882 | 0.002672 |
| test_dynamic.test | RUN | 1.345448 | 7.400689 | 6.032992 | 0.002152 | 0.002342 | 0.002137 |
| test_dynamic_grammar.test | RUN | 1.404607 | 7.962476 | 6.176169 | 0.002191 | 0.002512 | 0.002105 |
| test_skip.test | RUN | 1.569624 | 8.048506 | 7.166474 | 0.001928 | 0.002296 | 0.002539 |
| multiple_defs.test | LINK | 2.654844 | 14.511212 | 12.135625 | — | — | — |
| test_basic_regex.test | COMPILE | 0.528714 | 1.117419 | 1.519432 | — | — | — |
| test_match_results.test | COMPILE | 0.346667 | 0.772336 | 1.031114 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.356442 | 0.756627 | 1.016682 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.528272 | 1.238392 | 1.506531 | — | — | — |
| test_regex_constants.test | COMPILE | 0.026748 | 0.049419 | 0.048785 | — | — | — |
| test_regex_error.test | COMPILE | 0.190121 | 0.408350 | 0.551568 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.348013 | 0.761824 | 0.995170 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.479512 | 1.253003 | 1.257862 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.337169 | 0.762907 | 0.948855 | — | — | — |
| test_regex_traits.test | COMPILE | 0.198165 | 0.411159 | 0.521020 | — | — | — |
| test_sub_match.test | COMPILE | 0.164619 | 0.332166 | 0.377421 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.092× | 1.086×, 1.098× | 1.003× |
| clang | 0.975× | 0.973×, 0.978× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.004784s | 0.006434s | 0.004775s | byte equality observed |
| c_traits_u.test | 3 | 0.005266s | 0.006905s | 0.005099s | byte equality observed |
| misc1.test | 10 | 0.001531s | 0.001539s | 0.001525s | byte equality observed |
| misc2.test | 10 | 0.001407s | 0.001360s | 0.001360s | byte equality observed |
| regress.test | 3 | 0.005843s | 0.007219s | 0.005382s | byte equality observed |
| regress_u.test | 3 | 0.006009s | 0.007456s | 0.005727s | byte equality observed |
| test1.test | 10 | 0.001264s | 0.001288s | 0.001256s | byte equality observed |
| test10.test | 10 | 0.001270s | 0.001283s | 0.001286s | byte equality observed |
| test10u.test | 10 | 0.001275s | 0.001253s | 0.001235s | byte equality observed |
| test11.test | 10 | 0.001277s | 0.001286s | 0.001229s | byte equality observed |
| test11u.test | 10 | 0.001291s | 0.001269s | 0.001252s | byte equality observed |
| test1u.test | 10 | 0.001276s | 0.001284s | 0.001258s | byte equality observed |
| test2.test | 10 | 0.001336s | 0.001316s | 0.001301s | byte equality observed |
| test2u.test | 10 | 0.001319s | 0.001323s | 0.001328s | byte equality observed |
| test3.test | 10 | 0.001297s | 0.001339s | 0.001296s | byte equality observed |
| test3u.test | 10 | 0.001300s | 0.001311s | 0.001296s | byte equality observed |
| test4.test | 10 | 0.001287s | 0.001292s | 0.001259s | byte equality observed |
| test4u.test | 10 | 0.001266s | 0.001307s | 0.001272s | byte equality observed |
| test5.test | 10 | 0.001272s | 0.001319s | 0.001249s | byte equality observed |
| test5u.test | 10 | 0.001295s | 0.001311s | 0.001268s | byte equality observed |
| test6.test | 10 | 0.001279s | 0.001292s | 0.001252s | byte equality observed |
| test6u.test | 10 | 0.001293s | 0.001299s | 0.001253s | byte equality observed |
| test7.test | 10 | 0.001278s | 0.001288s | 0.001266s | byte equality observed |
| test7u.test | 10 | 0.001286s | 0.001277s | 0.001263s | byte equality observed |
| test8.test | 10 | 0.001264s | 0.001294s | 0.001238s | byte equality observed |
| test8u.test | 10 | 0.001290s | 0.001280s | 0.001246s | byte equality observed |
| test9.test | 9 | 0.001280s | 0.001313s | 0.001254s | byte equality observed |
| test9u.test | 8 | 0.001293s | 0.001287s | 0.001259s | byte equality observed |
| test_actions.test | 10 | 0.001526s | 0.001528s | 0.001494s | byte equality observed |
| test_assert.test | 10 | 0.001327s | 0.001341s | 0.001322s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001280s | 0.001246s | 0.001252s | byte equality observed |
| test_cycles.test | 10 | 0.001309s | 0.001286s | 0.001238s | byte equality observed |
| test_dynamic.test | 10 | 0.001324s | 0.001324s | 0.001269s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.001345s | 0.001351s | 0.001291s | byte equality observed |
| test_format.test | 10 | 0.001324s | 0.001317s | 0.001299s | byte equality observed |
| test_non_char.test | 10 | 0.001274s | 0.001276s | 0.001281s | byte equality observed |
| test_skip.test | 10 | 0.001260s | 0.001257s | 0.001238s | byte equality observed |
| test_static.test | 10 | 0.001223s | 0.001241s | 0.001250s | byte equality observed |
| test_symbols.test | 10 | 0.001472s | 0.001449s | 0.001418s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
