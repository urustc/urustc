# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.459430 | 16.835814 | 12.317744 | 0.008868 | 0.010491 | 0.008180 |
| regress_u.test | RUN | 2.631141 | 17.543854 | 12.367534 | 0.008889 | 0.010840 | 0.008827 |
| c_traits.test | RUN | 2.487777 | 16.473457 | 11.872016 | 0.007212 | 0.008988 | 0.006984 |
| c_traits_u.test | RUN | 2.651753 | 17.227738 | 12.648695 | 0.007653 | 0.009565 | 0.007624 |
| test1.test | RUN | 0.868283 | 4.170356 | 3.581245 | 0.002110 | 0.002464 | 0.002260 |
| test2.test | RUN | 1.182842 | 6.023363 | 5.317947 | 0.002279 | 0.002342 | 0.002186 |
| test3.test | RUN | 1.170651 | 6.014825 | 5.280755 | 0.002066 | 0.002308 | 0.002261 |
| test4.test | RUN | 1.027763 | 4.931099 | 4.284952 | 0.002210 | 0.002208 | 0.002280 |
| test5.test | RUN | 1.090315 | 5.290021 | 4.658054 | 0.002181 | 0.002381 | 0.002098 |
| test6.test | RUN | 0.984121 | 4.415002 | 3.921401 | 0.002162 | 0.002373 | 0.002347 |
| test7.test | RUN | 0.940270 | 4.546807 | 3.966823 | 0.001940 | 0.002120 | 0.002123 |
| test8.test | RUN | 0.935868 | 4.375872 | 3.844088 | 0.001919 | 0.002165 | 0.002058 |
| test9.test | RUN | 1.018796 | 4.826109 | 4.290730 | 0.002059 | 0.002172 | 0.002080 |
| test10.test | RUN | 1.020346 | 4.476368 | 3.996208 | 0.001926 | 0.002345 | 0.002066 |
| test11.test | RUN | 0.978051 | 4.398450 | 3.909965 | 0.002055 | 0.002382 | 0.002122 |
| test1u.test | RUN | 0.876966 | 4.087957 | 3.421887 | 0.002036 | 0.002173 | 0.002126 |
| test2u.test | RUN | 1.199239 | 6.192717 | 5.352063 | 0.002205 | 0.002365 | 0.002048 |
| test3u.test | RUN | 1.210955 | 6.257216 | 5.457882 | 0.001999 | 0.002312 | 0.002216 |
| test4u.test | RUN | 1.041989 | 4.826542 | 4.214211 | 0.002100 | 0.002194 | 0.002034 |
| test5u.test | RUN | 1.119449 | 5.405099 | 4.727720 | 0.002098 | 0.002399 | 0.002174 |
| test6u.test | RUN | 1.001226 | 4.523377 | 4.005142 | 0.002038 | 0.002285 | 0.002246 |
| test7u.test | RUN | 0.977862 | 4.693937 | 4.096672 | 0.002364 | 0.002347 | 0.002166 |
| test8u.test | RUN | 0.946931 | 4.423773 | 3.781759 | 0.002132 | 0.002304 | 0.002447 |
| test9u.test | RUN | 1.012359 | 4.734570 | 4.327737 | 0.002080 | 0.002335 | 0.002361 |
| test10u.test | RUN | 1.003362 | 4.498898 | 3.971756 | 0.002000 | 0.002305 | 0.002190 |
| test11u.test | RUN | 0.998034 | 4.480405 | 4.120023 | 0.002291 | 0.002296 | 0.002127 |
| misc1.test | RUN | 1.872871 | 11.645094 | 9.070950 | 0.002595 | 0.002768 | 0.002614 |
| misc2.test | RUN | 1.876583 | 10.780574 | 8.776578 | 0.002180 | 0.002369 | 0.002308 |
| test_format.test | RUN | 1.953281 | 13.528636 | 10.297487 | 0.002187 | 0.002411 | 0.002248 |
| test_cycles.test | RUN | 0.825613 | 3.977870 | 3.217836 | 0.001905 | 0.002210 | 0.002141 |
| test_non_char.test | RUN | 1.618339 | 9.356106 | 7.649006 | 0.002263 | 0.002328 | 0.002076 |
| test_static.test | RUN | 0.780942 | 3.607997 | 2.791746 | 0.002006 | 0.002044 | 0.002189 |
| test_actions.test | RUN | 1.958218 | 11.212002 | 9.141958 | 0.002611 | 0.002823 | 0.002487 |
| test_assert.test | RUN | 1.079985 | 4.772878 | 4.160101 | 0.002356 | 0.002304 | 0.002324 |
| test_assert_with_placeholder.test | RUN | 1.014237 | 4.291036 | 3.878740 | 0.002030 | 0.002114 | 0.002261 |
| test_symbols.test | RUN | 2.015061 | 10.942780 | 10.539840 | 0.002546 | 0.002740 | 0.002538 |
| test_dynamic.test | RUN | 1.291085 | 7.516518 | 6.021780 | 0.002023 | 0.002215 | 0.002361 |
| test_dynamic_grammar.test | RUN | 1.330795 | 7.870861 | 6.271570 | 0.002279 | 0.002485 | 0.002420 |
| test_skip.test | RUN | 1.531265 | 8.006200 | 7.205886 | 0.002229 | 0.002149 | 0.002216 |
| multiple_defs.test | LINK | 2.519780 | 14.280215 | 12.163959 | — | — | — |
| test_basic_regex.test | COMPILE | 0.510558 | 1.098065 | 1.552924 | — | — | — |
| test_match_results.test | COMPILE | 0.337509 | 0.755949 | 1.000130 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.342256 | 0.748242 | 1.013155 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.522904 | 1.233854 | 1.539802 | — | — | — |
| test_regex_constants.test | COMPILE | 0.027623 | 0.048499 | 0.053261 | — | — | — |
| test_regex_error.test | COMPILE | 0.193346 | 0.403456 | 0.529959 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.337073 | 0.757855 | 0.960866 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.478207 | 1.221307 | 1.389614 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.346174 | 0.758032 | 0.995396 | — | — | — |
| test_regex_traits.test | COMPILE | 0.196265 | 0.409957 | 0.508471 | — | — | — |
| test_sub_match.test | COMPILE | 0.162001 | 0.327399 | 0.321710 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.086× | 1.084×, 1.089× | 1.007× |
| clang | 0.972× | 0.971×, 0.973× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 4 | 0.004816s | 0.006475s | 0.004805s | byte equality observed |
| c_traits_u.test | 3 | 0.005311s | 0.006666s | 0.005096s | byte equality observed |
| misc1.test | 10 | 0.001531s | 0.001524s | 0.001488s | byte equality observed |
| misc2.test | 10 | 0.001409s | 0.001370s | 0.001381s | byte equality observed |
| regress.test | 3 | 0.005837s | 0.007315s | 0.005590s | byte equality observed |
| regress_u.test | 3 | 0.006076s | 0.007397s | 0.005683s | byte equality observed |
| test1.test | 10 | 0.001297s | 0.001289s | 0.001233s | byte equality observed |
| test10.test | 10 | 0.001302s | 0.001256s | 0.001233s | byte equality observed |
| test10u.test | 10 | 0.001290s | 0.001265s | 0.001257s | byte equality observed |
| test11.test | 10 | 0.001291s | 0.001263s | 0.001251s | byte equality observed |
| test11u.test | 10 | 0.001269s | 0.001272s | 0.001271s | byte equality observed |
| test1u.test | 10 | 0.001279s | 0.001276s | 0.001270s | byte equality observed |
| test2.test | 10 | 0.001304s | 0.001309s | 0.001320s | byte equality observed |
| test2u.test | 10 | 0.001314s | 0.001326s | 0.001313s | byte equality observed |
| test3.test | 10 | 0.001322s | 0.001345s | 0.001265s | byte equality observed |
| test3u.test | 10 | 0.001335s | 0.001308s | 0.001289s | byte equality observed |
| test4.test | 10 | 0.001276s | 0.001306s | 0.001276s | byte equality observed |
| test4u.test | 10 | 0.001296s | 0.001303s | 0.001260s | byte equality observed |
| test5.test | 10 | 0.001308s | 0.001322s | 0.001276s | byte equality observed |
| test5u.test | 10 | 0.001294s | 0.001336s | 0.001287s | byte equality observed |
| test6.test | 10 | 0.001281s | 0.001311s | 0.001282s | byte equality observed |
| test6u.test | 10 | 0.001274s | 0.001303s | 0.001271s | byte equality observed |
| test7.test | 10 | 0.001272s | 0.001285s | 0.001290s | byte equality observed |
| test7u.test | 10 | 0.001273s | 0.001296s | 0.001268s | byte equality observed |
| test8.test | 10 | 0.001279s | 0.001265s | 0.001233s | byte equality observed |
| test8u.test | 10 | 0.001284s | 0.001276s | 0.001245s | byte equality observed |
| test9.test | 10 | 0.001286s | 0.001289s | 0.001262s | byte equality observed |
| test9u.test | 10 | 0.001292s | 0.001305s | 0.001266s | byte equality observed |
| test_actions.test | 10 | 0.001510s | 0.001543s | 0.001472s | byte equality observed |
| test_assert.test | 10 | 0.001338s | 0.001323s | 0.001302s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001262s | 0.001228s | 0.001239s | byte equality observed |
| test_cycles.test | 10 | 0.001293s | 0.001269s | 0.001279s | byte equality observed |
| test_dynamic.test | 10 | 0.001303s | 0.001242s | 0.001243s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.001343s | 0.001320s | 0.001316s | byte equality observed |
| test_format.test | 10 | 0.001330s | 0.001315s | 0.001316s | byte equality observed |
| test_non_char.test | 10 | 0.001299s | 0.001293s | 0.001283s | byte equality observed |
| test_skip.test | 10 | 0.001263s | 0.001251s | 0.001263s | byte equality observed |
| test_static.test | 10 | 0.001264s | 0.001234s | 0.001251s | byte equality observed |
| test_symbols.test | 10 | 0.001469s | 0.001449s | 0.001430s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
