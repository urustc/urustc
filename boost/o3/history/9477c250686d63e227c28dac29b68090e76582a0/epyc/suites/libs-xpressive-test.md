# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.817346 | 17.711972 | 13.996277 | 0.011507 | 0.013835 | 0.009810 |
| regress_u.test | RUN | 2.975532 | 18.040792 | 13.968335 | 0.010809 | 0.013187 | 0.010278 |
| c_traits.test | RUN | 2.822115 | 17.385474 | 13.300772 | 0.008234 | 0.011602 | 0.007918 |
| c_traits_u.test | RUN | 3.000165 | 17.973318 | 13.922402 | 0.009002 | 0.011681 | 0.008375 |
| test1.test | RUN | 1.074166 | 4.581633 | 4.265413 | 0.002930 | 0.003422 | 0.003107 |
| test2.test | RUN | 1.433467 | 6.419336 | 6.003726 | 0.002963 | 0.003393 | 0.002711 |
| test3.test | RUN | 1.396121 | 6.444118 | 6.190081 | 0.003059 | 0.003245 | 0.003221 |
| test4.test | RUN | 1.261455 | 5.324607 | 5.168768 | 0.003092 | 0.003349 | 0.003024 |
| test5.test | RUN | 1.301345 | 5.758669 | 5.467915 | 0.003006 | 0.003205 | 0.003365 |
| test6.test | RUN | 1.174690 | 4.828698 | 4.639917 | 0.002776 | 0.003113 | 0.003086 |
| test7.test | RUN | 1.138645 | 4.964964 | 4.660749 | 0.002985 | 0.003249 | 0.003034 |
| test8.test | RUN | 1.122286 | 4.759620 | 4.477657 | 0.002761 | 0.003377 | 0.003129 |
| test9.test | RUN | 1.223052 | 5.209606 | 5.085381 | 0.003111 | 0.003012 | 0.003151 |
| test10.test | RUN | 1.195800 | 4.952742 | 4.829449 | 0.002911 | 0.003056 | 0.002983 |
| test11.test | RUN | 1.170255 | 4.702159 | 4.682104 | 0.002841 | 0.003270 | 0.003146 |
| test1u.test | RUN | 1.062432 | 4.482559 | 4.058880 | 0.003348 | 0.003169 | 0.003192 |
| test2u.test | RUN | 1.447257 | 6.658044 | 6.314263 | 0.003269 | 0.003316 | 0.003221 |
| test3u.test | RUN | 1.477698 | 6.767511 | 6.503226 | 0.003198 | 0.003345 | 0.002899 |
| test4u.test | RUN | 1.248786 | 5.226928 | 5.090230 | 0.003385 | 0.003231 | 0.003259 |
| test5u.test | RUN | 1.376971 | 5.841302 | 5.700013 | 0.002792 | 0.003386 | 0.003184 |
| test6u.test | RUN | 1.228271 | 4.918769 | 4.745093 | 0.003210 | 0.003184 | 0.003324 |
| test7u.test | RUN | 1.184466 | 5.089297 | 4.932756 | 0.003281 | 0.003267 | 0.003209 |
| test8u.test | RUN | 1.127306 | 4.771143 | 4.549455 | 0.003141 | 0.003275 | 0.003232 |
| test9u.test | RUN | 1.218743 | 5.118212 | 5.155544 | 0.003161 | 0.003173 | 0.003245 |
| test10u.test | RUN | 1.209694 | 4.873542 | 4.732282 | 0.003077 | 0.003286 | 0.003083 |
| test11u.test | RUN | 1.214534 | 4.900123 | 4.922747 | 0.003215 | 0.003415 | 0.003101 |
| misc1.test | RUN | 2.200274 | 12.206068 | 10.461780 | 0.004126 | 0.004514 | 0.004371 |
| misc2.test | RUN | 2.133834 | 11.660660 | 10.046358 | 0.003375 | 0.003683 | 0.003558 |
| test_format.test | RUN | 2.260902 | 14.221770 | 11.405716 | 0.003195 | 0.003458 | 0.002970 |
| test_cycles.test | RUN | 1.041082 | 4.366335 | 3.852321 | 0.003207 | 0.003268 | 0.003120 |
| test_non_char.test | RUN | 1.855492 | 9.846853 | 8.563030 | 0.003705 | 0.003508 | 0.003214 |
| test_static.test | RUN | 0.944081 | 3.987114 | 3.476810 | 0.003191 | 0.003160 | 0.003032 |
| test_actions.test | RUN | 2.224891 | 11.966255 | 10.618452 | 0.004328 | 0.004507 | 0.004507 |
| test_assert.test | RUN | 1.354878 | 5.145739 | 5.094116 | 0.003380 | 0.003187 | 0.003328 |
| test_assert_with_placeholder.test | RUN | 1.287657 | 4.762699 | 4.500583 | 0.003111 | 0.003110 | 0.003211 |
| test_symbols.test | RUN | 2.395136 | 11.718468 | 12.072921 | 0.004432 | 0.004333 | 0.004053 |
| test_dynamic.test | RUN | 1.547965 | 7.806334 | 6.867578 | 0.003346 | 0.002976 | 0.003197 |
| test_dynamic_grammar.test | RUN | 1.588208 | 8.408000 | 7.152856 | 0.003424 | 0.003389 | 0.003365 |
| test_skip.test | RUN | 1.829874 | 8.601999 | 8.375315 | 0.002967 | 0.003261 | 0.003181 |
| multiple_defs.test | LINK | 2.971318 | 15.607510 | 13.723000 | — | — | — |
| test_basic_regex.test | COMPILE | 0.663218 | 1.303167 | 1.919408 | — | — | — |
| test_match_results.test | COMPILE | 0.456162 | 0.880996 | 1.268321 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.455683 | 0.878601 | 1.277007 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.667764 | 1.456987 | 1.880796 | — | — | — |
| test_regex_constants.test | COMPILE | 0.038861 | 0.063519 | 0.067421 | — | — | — |
| test_regex_error.test | COMPILE | 0.246092 | 0.485939 | 0.694553 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.432252 | 0.898913 | 1.229606 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.673479 | 1.433262 | 1.762676 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.439760 | 0.895973 | 1.192426 | — | — | — |
| test_regex_traits.test | COMPILE | 0.261068 | 0.487712 | 0.641452 | — | — | — |
| test_sub_match.test | COMPILE | 0.177036 | 0.396800 | 0.546649 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.087× | 1.092×, 1.082× | 1.002× |
| clang | 0.941× | 0.938×, 0.945× | 0.958× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.007183s | 0.009960s | 0.006608s | byte equality observed |
| c_traits_u.test | 3 | 0.007828s | 0.010789s | 0.006966s | byte equality observed |
| misc1.test | 8 | 0.002818s | 0.002690s | 0.002723s | byte equality observed |
| misc2.test | 9 | 0.002454s | 0.002336s | 0.002397s | byte equality observed |
| regress.test | 3 | 0.009705s | 0.011829s | 0.008006s | byte equality observed |
| regress_u.test | 3 | 0.009740s | 0.012008s | 0.008521s | byte equality observed |
| test1.test | 10 | 0.002118s | 0.002091s | 0.002049s | byte equality observed |
| test10.test | 10 | 0.002110s | 0.002064s | 0.002035s | byte equality observed |
| test10u.test | 10 | 0.002093s | 0.002068s | 0.002034s | byte equality observed |
| test11.test | 10 | 0.002065s | 0.002099s | 0.002044s | byte equality observed |
| test11u.test | 9 | 0.002070s | 0.002077s | 0.002035s | byte equality observed |
| test1u.test | 10 | 0.002076s | 0.002121s | 0.002048s | byte equality observed |
| test2.test | 10 | 0.002135s | 0.002163s | 0.002061s | byte equality observed |
| test2u.test | 9 | 0.002105s | 0.002163s | 0.002062s | byte equality observed |
| test3.test | 8 | 0.002093s | 0.002177s | 0.002064s | byte equality observed |
| test3u.test | 9 | 0.002158s | 0.002170s | 0.002076s | byte equality observed |
| test4.test | 8 | 0.002102s | 0.002124s | 0.002043s | byte equality observed |
| test4u.test | 6 | 0.002086s | 0.002088s | 0.002078s | byte equality observed |
| test5.test | 8 | 0.002118s | 0.002118s | 0.002085s | byte equality observed |
| test5u.test | 10 | 0.002128s | 0.002164s | 0.002102s | byte equality observed |
| test6.test | 10 | 0.002109s | 0.002094s | 0.002036s | byte equality observed |
| test6u.test | 10 | 0.002109s | 0.002057s | 0.002037s | byte equality observed |
| test7.test | 10 | 0.002094s | 0.002093s | 0.002035s | byte equality observed |
| test7u.test | 8 | 0.002137s | 0.002028s | 0.002061s | byte equality observed |
| test8.test | 8 | 0.002077s | 0.002046s | 0.002051s | byte equality observed |
| test8u.test | 10 | 0.002106s | 0.002067s | 0.002023s | byte equality observed |
| test9.test | 9 | 0.002113s | 0.002096s | 0.002059s | byte equality observed |
| test9u.test | 10 | 0.002088s | 0.002117s | 0.002041s | byte equality observed |
| test_actions.test | 8 | 0.002729s | 0.002721s | 0.002677s | byte equality observed |
| test_assert.test | 10 | 0.002206s | 0.002244s | 0.002176s | byte equality observed |
| test_assert_with_placeholder.test | 9 | 0.002023s | 0.002044s | 0.002018s | byte equality observed |
| test_cycles.test | 10 | 0.002132s | 0.002087s | 0.002043s | byte equality observed |
| test_dynamic.test | 10 | 0.002054s | 0.002042s | 0.002052s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.002259s | 0.002231s | 0.002214s | byte equality observed |
| test_format.test | 10 | 0.002171s | 0.002160s | 0.002132s | byte equality observed |
| test_non_char.test | 10 | 0.002168s | 0.002180s | 0.002106s | byte equality observed |
| test_skip.test | 10 | 0.002063s | 0.002096s | 0.002024s | byte equality observed |
| test_static.test | 10 | 0.001995s | 0.001896s | 0.001836s | byte equality observed |
| test_symbols.test | 8 | 0.002640s | 0.002597s | 0.002396s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
