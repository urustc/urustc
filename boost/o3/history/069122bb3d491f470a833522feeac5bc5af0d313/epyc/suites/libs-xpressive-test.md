# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.692984 | 17.779679 | 13.987002 | 0.010748 | 0.013764 | 0.009740 |
| regress_u.test | RUN | 2.861114 | 18.100499 | 13.906839 | 0.010914 | 0.013192 | 0.010445 |
| c_traits.test | RUN | 2.666976 | 17.401425 | 13.410894 | 0.008796 | 0.011384 | 0.007256 |
| c_traits_u.test | RUN | 2.910173 | 18.000633 | 13.901805 | 0.009012 | 0.012726 | 0.008481 |
| test1.test | RUN | 1.057166 | 4.550449 | 4.165804 | 0.002903 | 0.003182 | 0.003244 |
| test2.test | RUN | 1.398424 | 6.401197 | 6.032282 | 0.003090 | 0.003335 | 0.002934 |
| test3.test | RUN | 1.409239 | 6.404337 | 6.203262 | 0.003124 | 0.003254 | 0.003361 |
| test4.test | RUN | 1.220759 | 5.287223 | 5.112455 | 0.003027 | 0.003268 | 0.003357 |
| test5.test | RUN | 1.285342 | 5.696363 | 5.407178 | 0.002940 | 0.003220 | 0.003007 |
| test6.test | RUN | 1.159861 | 4.852517 | 4.681879 | 0.003078 | 0.003221 | 0.002790 |
| test7.test | RUN | 1.149832 | 4.953712 | 4.669014 | 0.003014 | 0.003245 | 0.003214 |
| test8.test | RUN | 1.135540 | 4.741491 | 4.575269 | 0.003066 | 0.003342 | 0.003149 |
| test9.test | RUN | 1.202427 | 5.164746 | 5.156756 | 0.003007 | 0.003196 | 0.003201 |
| test10.test | RUN | 1.214082 | 4.918559 | 4.737563 | 0.003014 | 0.003263 | 0.002843 |
| test11.test | RUN | 1.167039 | 4.750468 | 4.699749 | 0.002949 | 0.003294 | 0.003062 |
| test1u.test | RUN | 1.058692 | 4.423097 | 4.065715 | 0.003087 | 0.003167 | 0.003091 |
| test2u.test | RUN | 1.435104 | 6.668771 | 6.308923 | 0.003223 | 0.003034 | 0.003264 |
| test3u.test | RUN | 1.450644 | 6.799204 | 6.433660 | 0.003383 | 0.003234 | 0.003216 |
| test4u.test | RUN | 1.240209 | 5.225929 | 5.041164 | 0.002913 | 0.003308 | 0.003210 |
| test5u.test | RUN | 1.318890 | 5.809206 | 5.667627 | 0.003492 | 0.003281 | 0.003191 |
| test6u.test | RUN | 1.233346 | 4.854872 | 4.783629 | 0.003214 | 0.003270 | 0.003137 |
| test7u.test | RUN | 1.197688 | 5.090582 | 4.891194 | 0.003078 | 0.003616 | 0.003223 |
| test8u.test | RUN | 1.145222 | 4.745633 | 4.591192 | 0.003215 | 0.003235 | 0.003092 |
| test9u.test | RUN | 1.212650 | 5.161372 | 5.110588 | 0.003196 | 0.003278 | 0.003236 |
| test10u.test | RUN | 1.233722 | 4.907218 | 4.764915 | 0.003262 | 0.003263 | 0.003100 |
| test11u.test | RUN | 1.198389 | 4.897973 | 4.890349 | 0.003381 | 0.003189 | 0.003149 |
| misc1.test | RUN | 2.185903 | 12.325179 | 10.407173 | 0.004308 | 0.004005 | 0.004156 |
| misc2.test | RUN | 2.189512 | 11.566679 | 10.007406 | 0.003882 | 0.003714 | 0.003519 |
| test_format.test | RUN | 2.229765 | 14.170734 | 11.574545 | 0.003176 | 0.003350 | 0.003308 |
| test_cycles.test | RUN | 1.023017 | 4.356931 | 3.896328 | 0.003140 | 0.003116 | 0.003252 |
| test_non_char.test | RUN | 1.837794 | 10.006214 | 8.702817 | 0.003490 | 0.003548 | 0.003376 |
| test_static.test | RUN | 0.943197 | 4.014951 | 3.393630 | 0.003253 | 0.003314 | 0.003287 |
| test_actions.test | RUN | 2.233398 | 11.922374 | 10.608075 | 0.004456 | 0.004575 | 0.004428 |
| test_assert.test | RUN | 1.303775 | 5.209308 | 5.013016 | 0.003573 | 0.003486 | 0.003651 |
| test_assert_with_placeholder.test | RUN | 1.235238 | 4.688753 | 4.557695 | 0.003067 | 0.003246 | 0.003145 |
| test_symbols.test | RUN | 2.328140 | 11.788970 | 12.014263 | 0.004138 | 0.004257 | 0.004478 |
| test_dynamic.test | RUN | 1.485593 | 7.921731 | 6.790642 | 0.003364 | 0.003003 | 0.003226 |
| test_dynamic_grammar.test | RUN | 1.555117 | 8.311494 | 7.218105 | 0.003382 | 0.003416 | 0.003166 |
| test_skip.test | RUN | 1.795652 | 8.653573 | 8.376661 | 0.003147 | 0.003057 | 0.003091 |
| multiple_defs.test | LINK | 2.969665 | 15.397728 | 13.904443 | — | — | — |
| test_basic_regex.test | COMPILE | 0.659937 | 1.318590 | 1.940822 | — | — | — |
| test_match_results.test | COMPILE | 0.456355 | 0.878824 | 1.282759 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.446701 | 0.889307 | 1.314901 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.683070 | 1.389684 | 1.921959 | — | — | — |
| test_regex_constants.test | COMPILE | 0.038578 | 0.059782 | 0.068497 | — | — | — |
| test_regex_error.test | COMPILE | 0.253716 | 0.474672 | 0.696309 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.442984 | 0.852189 | 1.245440 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.679880 | 1.416188 | 1.651235 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.420425 | 0.877000 | 1.138819 | — | — | — |
| test_regex_traits.test | COMPILE | 0.268688 | 0.472759 | 0.668800 | — | — | — |
| test_sub_match.test | COMPILE | 0.222374 | 0.389705 | 0.550271 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.110× | 1.105×, 1.116× | 0.988× |
| clang | 0.964× | 0.971×, 0.958× | 0.993× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.007203s | 0.010292s | 0.006822s | byte equality observed |
| c_traits_u.test | 3 | 0.007831s | 0.010701s | 0.007134s | byte equality observed |
| misc1.test | 8 | 0.002736s | 0.002652s | 0.002660s | byte equality observed |
| misc2.test | 9 | 0.002383s | 0.002288s | 0.002386s | byte equality observed |
| regress.test | 3 | 0.009114s | 0.011947s | 0.007847s | byte equality observed |
| regress_u.test | 3 | 0.009085s | 0.012021s | 0.008477s | byte equality observed |
| test1.test | 10 | 0.002104s | 0.002086s | 0.002074s | byte equality observed |
| test10.test | 10 | 0.002082s | 0.002040s | 0.002052s | byte equality observed |
| test10u.test | 10 | 0.002060s | 0.002079s | 0.002037s | byte equality observed |
| test11.test | 10 | 0.002065s | 0.002101s | 0.002018s | byte equality observed |
| test11u.test | 10 | 0.002080s | 0.002072s | 0.002018s | byte equality observed |
| test1u.test | 10 | 0.002088s | 0.002090s | 0.002004s | byte equality observed |
| test2.test | 6 | 0.002129s | 0.002178s | 0.002070s | byte equality observed |
| test2u.test | 10 | 0.002125s | 0.002176s | 0.002048s | byte equality observed |
| test3.test | 9 | 0.002107s | 0.002140s | 0.002088s | byte equality observed |
| test3u.test | 9 | 0.002121s | 0.002105s | 0.002106s | byte equality observed |
| test4.test | 10 | 0.002082s | 0.002085s | 0.002063s | byte equality observed |
| test4u.test | 7 | 0.002124s | 0.002129s | 0.002089s | byte equality observed |
| test5.test | 9 | 0.002095s | 0.002119s | 0.002036s | byte equality observed |
| test5u.test | 10 | 0.002089s | 0.002114s | 0.002084s | byte equality observed |
| test6.test | 10 | 0.002075s | 0.002087s | 0.002028s | byte equality observed |
| test6u.test | 10 | 0.002085s | 0.002117s | 0.002048s | byte equality observed |
| test7.test | 10 | 0.002053s | 0.002114s | 0.002025s | byte equality observed |
| test7u.test | 10 | 0.002067s | 0.002083s | 0.002052s | byte equality observed |
| test8.test | 9 | 0.002076s | 0.002103s | 0.002018s | byte equality observed |
| test8u.test | 10 | 0.002080s | 0.002076s | 0.002051s | byte equality observed |
| test9.test | 10 | 0.002079s | 0.002083s | 0.002029s | byte equality observed |
| test9u.test | 10 | 0.002076s | 0.002097s | 0.002050s | byte equality observed |
| test_actions.test | 8 | 0.002734s | 0.002723s | 0.002691s | byte equality observed |
| test_assert.test | 9 | 0.002218s | 0.002190s | 0.002180s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.002030s | 0.002037s | 0.002012s | byte equality observed |
| test_cycles.test | 10 | 0.002089s | 0.002033s | 0.002072s | byte equality observed |
| test_dynamic.test | 10 | 0.002051s | 0.002041s | 0.002036s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.002209s | 0.002214s | 0.002193s | byte equality observed |
| test_format.test | 10 | 0.002155s | 0.002149s | 0.002107s | byte equality observed |
| test_non_char.test | 10 | 0.002164s | 0.002145s | 0.002137s | byte equality observed |
| test_skip.test | 10 | 0.002050s | 0.002050s | 0.001998s | byte equality observed |
| test_static.test | 10 | 0.001907s | 0.001871s | 0.001967s | byte equality observed |
| test_symbols.test | 8 | 0.002468s | 0.002444s | 0.002461s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
