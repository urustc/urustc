# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.627679 | 17.973797 | 13.973250 | 0.010423 | 0.013931 | 0.009624 |
| regress_u.test | RUN | 2.791137 | 18.619380 | 14.245129 | 0.010282 | 0.013417 | 0.009947 |
| c_traits.test | RUN | 2.647973 | 17.714611 | 13.510741 | 0.008657 | 0.011674 | 0.008122 |
| c_traits_u.test | RUN | 2.820433 | 18.364605 | 13.840566 | 0.008901 | 0.011815 | 0.008582 |
| test1.test | RUN | 1.055979 | 4.572514 | 4.147649 | 0.003121 | 0.003235 | 0.003141 |
| test2.test | RUN | 1.405698 | 6.548268 | 6.011833 | 0.003121 | 0.003476 | 0.003142 |
| test3.test | RUN | 1.391803 | 6.571333 | 6.181300 | 0.002997 | 0.003470 | 0.003046 |
| test4.test | RUN | 1.228149 | 5.375671 | 5.095356 | 0.002951 | 0.003354 | 0.003179 |
| test5.test | RUN | 1.288790 | 5.866357 | 5.434226 | 0.003093 | 0.003153 | 0.003200 |
| test6.test | RUN | 1.171513 | 4.911169 | 4.660924 | 0.002924 | 0.003124 | 0.003102 |
| test7.test | RUN | 1.118302 | 5.019047 | 4.652784 | 0.003080 | 0.003241 | 0.003153 |
| test8.test | RUN | 1.113421 | 4.838747 | 4.448977 | 0.003173 | 0.003203 | 0.003296 |
| test9.test | RUN | 1.198302 | 5.272962 | 5.086759 | 0.003073 | 0.003389 | 0.003193 |
| test10.test | RUN | 1.185636 | 5.033666 | 4.722681 | 0.002903 | 0.003017 | 0.002930 |
| test11.test | RUN | 1.146461 | 4.791699 | 4.650125 | 0.002887 | 0.002975 | 0.003312 |
| test1u.test | RUN | 1.051612 | 4.512207 | 4.104435 | 0.002964 | 0.003201 | 0.002781 |
| test2u.test | RUN | 1.404607 | 6.795611 | 6.278367 | 0.003218 | 0.003367 | 0.003308 |
| test3u.test | RUN | 1.394610 | 6.975968 | 6.425014 | 0.003068 | 0.003272 | 0.003322 |
| test4u.test | RUN | 1.225404 | 5.311162 | 5.094539 | 0.003292 | 0.003227 | 0.003320 |
| test5u.test | RUN | 1.295846 | 5.910114 | 5.696127 | 0.003035 | 0.003454 | 0.003056 |
| test6u.test | RUN | 1.210481 | 4.961162 | 4.742722 | 0.003212 | 0.003332 | 0.003160 |
| test7u.test | RUN | 1.166762 | 5.216770 | 4.924486 | 0.003098 | 0.003398 | 0.003160 |
| test8u.test | RUN | 1.123189 | 4.821476 | 4.601019 | 0.002963 | 0.003284 | 0.003390 |
| test9u.test | RUN | 1.209804 | 5.332787 | 5.106382 | 0.003361 | 0.003062 | 0.003193 |
| test10u.test | RUN | 1.222722 | 5.011359 | 4.787664 | 0.003166 | 0.003201 | 0.003087 |
| test11u.test | RUN | 1.215011 | 4.929799 | 4.962384 | 0.003324 | 0.003180 | 0.003247 |
| misc1.test | RUN | 2.075627 | 12.533042 | 10.490335 | 0.004361 | 0.004246 | 0.004259 |
| misc2.test | RUN | 2.096034 | 11.948914 | 10.088202 | 0.003843 | 0.003858 | 0.003337 |
| test_format.test | RUN | 2.166517 | 14.420123 | 11.568625 | 0.003251 | 0.003314 | 0.003358 |
| test_cycles.test | RUN | 1.016280 | 4.404809 | 3.875627 | 0.003148 | 0.003413 | 0.003191 |
| test_non_char.test | RUN | 1.791318 | 10.161513 | 8.717444 | 0.003618 | 0.003647 | 0.002970 |
| test_static.test | RUN | 0.958068 | 4.127126 | 3.451596 | 0.003180 | 0.003193 | 0.002948 |
| test_actions.test | RUN | 2.177475 | 12.294258 | 10.807844 | 0.004366 | 0.004568 | 0.004144 |
| test_assert.test | RUN | 1.328326 | 5.134654 | 5.056010 | 0.003400 | 0.003398 | 0.003485 |
| test_assert_with_placeholder.test | RUN | 1.218689 | 4.896202 | 4.520542 | 0.002669 | 0.003253 | 0.003087 |
| test_symbols.test | RUN | 2.342963 | 12.045020 | 12.074513 | 0.004328 | 0.004389 | 0.004718 |
| test_dynamic.test | RUN | 1.477981 | 7.942797 | 6.909313 | 0.002988 | 0.003247 | 0.003323 |
| test_dynamic_grammar.test | RUN | 1.528623 | 8.565088 | 7.176666 | 0.003301 | 0.003572 | 0.003615 |
| test_skip.test | RUN | 1.784213 | 8.830460 | 8.289962 | 0.003458 | 0.003146 | 0.003214 |
| multiple_defs.test | LINK | 2.921277 | 15.877750 | 13.868539 | — | — | — |
| test_basic_regex.test | COMPILE | 0.689450 | 1.324448 | 1.946453 | — | — | — |
| test_match_results.test | COMPILE | 0.459877 | 0.892591 | 1.275930 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.443586 | 0.901256 | 1.301177 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.694767 | 1.428822 | 1.923293 | — | — | — |
| test_regex_constants.test | COMPILE | 0.037743 | 0.060989 | 0.067227 | — | — | — |
| test_regex_error.test | COMPILE | 0.247255 | 0.478018 | 0.693350 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.439789 | 0.872499 | 1.247141 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.661963 | 1.432971 | 1.635548 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.429107 | 0.897776 | 1.166430 | — | — | — |
| test_regex_traits.test | COMPILE | 0.260418 | 0.482847 | 0.659912 | — | — | — |
| test_sub_match.test | COMPILE | 0.210195 | 0.375872 | 0.522035 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.097× | 1.103×, 1.090× | 0.996× |
| clang | 0.951× | 0.965×, 0.938× | 1.023× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.007124s | 0.010331s | 0.006726s | byte equality observed |
| c_traits_u.test | 3 | 0.007812s | 0.010557s | 0.006947s | byte equality observed |
| misc1.test | 8 | 0.002757s | 0.002636s | 0.002621s | byte equality observed |
| misc2.test | 9 | 0.002412s | 0.002277s | 0.002272s | byte equality observed |
| regress.test | 3 | 0.008982s | 0.011790s | 0.007876s | byte equality observed |
| regress_u.test | 3 | 0.009162s | 0.011748s | 0.008203s | byte equality observed |
| test1.test | 10 | 0.002117s | 0.002056s | 0.002004s | byte equality observed |
| test10.test | 10 | 0.002060s | 0.002030s | 0.002024s | byte equality observed |
| test10u.test | 10 | 0.002061s | 0.002039s | 0.002016s | byte equality observed |
| test11.test | 10 | 0.002055s | 0.002034s | 0.002020s | byte equality observed |
| test11u.test | 10 | 0.002068s | 0.002061s | 0.001999s | byte equality observed |
| test1u.test | 10 | 0.002076s | 0.002071s | 0.002021s | byte equality observed |
| test2.test | 10 | 0.002120s | 0.002096s | 0.002051s | byte equality observed |
| test2u.test | 10 | 0.002096s | 0.002146s | 0.002073s | byte equality observed |
| test3.test | 10 | 0.002105s | 0.002143s | 0.002087s | byte equality observed |
| test3u.test | 10 | 0.002115s | 0.002143s | 0.002086s | byte equality observed |
| test4.test | 10 | 0.002083s | 0.002111s | 0.002047s | byte equality observed |
| test4u.test | 10 | 0.002072s | 0.002068s | 0.002037s | byte equality observed |
| test5.test | 8 | 0.002096s | 0.002105s | 0.002061s | byte equality observed |
| test5u.test | 10 | 0.002090s | 0.002121s | 0.002041s | byte equality observed |
| test6.test | 10 | 0.002079s | 0.002075s | 0.001982s | byte equality observed |
| test6u.test | 10 | 0.002077s | 0.002085s | 0.002002s | byte equality observed |
| test7.test | 10 | 0.002102s | 0.002110s | 0.002015s | byte equality observed |
| test7u.test | 10 | 0.002092s | 0.002077s | 0.002035s | byte equality observed |
| test8.test | 10 | 0.002055s | 0.002093s | 0.001991s | byte equality observed |
| test8u.test | 10 | 0.002057s | 0.002089s | 0.002029s | byte equality observed |
| test9.test | 10 | 0.002061s | 0.002088s | 0.002025s | byte equality observed |
| test9u.test | 8 | 0.002072s | 0.002111s | 0.002035s | byte equality observed |
| test_actions.test | 8 | 0.002688s | 0.002757s | 0.002667s | byte equality observed |
| test_assert.test | 9 | 0.002226s | 0.002162s | 0.002169s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.002045s | 0.002046s | 0.001981s | byte equality observed |
| test_cycles.test | 10 | 0.002069s | 0.002089s | 0.002024s | byte equality observed |
| test_dynamic.test | 10 | 0.002029s | 0.002075s | 0.001980s | byte equality observed |
| test_dynamic_grammar.test | 9 | 0.002231s | 0.002218s | 0.002173s | byte equality observed |
| test_format.test | 9 | 0.002159s | 0.002162s | 0.002064s | byte equality observed |
| test_non_char.test | 10 | 0.002168s | 0.002175s | 0.002079s | byte equality observed |
| test_skip.test | 10 | 0.002004s | 0.001985s | 0.001976s | byte equality observed |
| test_static.test | 10 | 0.001965s | 0.001959s | 0.001969s | byte equality observed |
| test_symbols.test | 8 | 0.002616s | 0.002640s | 0.002490s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
