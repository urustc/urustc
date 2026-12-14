# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.479405 | 16.904552 | 12.825961 | 0.008924 | 0.010310 | 0.008176 |
| regress_u.test | RUN | 2.633875 | 17.364751 | 12.768366 | 0.009209 | 0.011004 | 0.008593 |
| c_traits.test | RUN | 2.496434 | 16.513065 | 12.565122 | 0.007161 | 0.008995 | 0.007217 |
| c_traits_u.test | RUN | 2.681282 | 17.362781 | 12.665963 | 0.007756 | 0.009881 | 0.007556 |
| test1.test | RUN | 0.873625 | 4.130501 | 3.761398 | 0.002110 | 0.002190 | 0.002178 |
| test2.test | RUN | 1.200748 | 6.101874 | 5.415067 | 0.002152 | 0.002434 | 0.002229 |
| test3.test | RUN | 1.203582 | 6.012558 | 5.543842 | 0.002127 | 0.002190 | 0.002410 |
| test4.test | RUN | 1.044636 | 4.901556 | 4.409075 | 0.002298 | 0.002335 | 0.002244 |
| test5.test | RUN | 1.123246 | 5.354535 | 4.809033 | 0.002204 | 0.002377 | 0.002194 |
| test6.test | RUN | 1.008410 | 4.514880 | 4.088719 | 0.001892 | 0.002386 | 0.002390 |
| test7.test | RUN | 0.974265 | 4.571756 | 4.114016 | 0.002351 | 0.002178 | 0.002396 |
| test8.test | RUN | 0.955627 | 4.419948 | 3.938008 | 0.002330 | 0.002144 | 0.002358 |
| test9.test | RUN | 1.041282 | 4.870161 | 4.471192 | 0.002288 | 0.002545 | 0.002434 |
| test10.test | RUN | 1.021925 | 4.576317 | 4.170557 | 0.001997 | 0.002186 | 0.002262 |
| test11.test | RUN | 0.990523 | 4.353391 | 4.110591 | 0.002239 | 0.002380 | 0.002619 |
| test1u.test | RUN | 0.899811 | 4.156817 | 3.578192 | 0.002298 | 0.002385 | 0.002340 |
| test2u.test | RUN | 1.226537 | 6.190641 | 5.679652 | 0.002249 | 0.002618 | 0.002444 |
| test3u.test | RUN | 1.250817 | 6.424167 | 5.760122 | 0.002401 | 0.002305 | 0.002330 |
| test4u.test | RUN | 1.069007 | 4.880820 | 4.446181 | 0.002106 | 0.002408 | 0.002152 |
| test5u.test | RUN | 1.117331 | 5.436714 | 5.047099 | 0.002205 | 0.002465 | 0.002173 |
| test6u.test | RUN | 1.014849 | 4.574146 | 4.211077 | 0.002197 | 0.002300 | 0.002230 |
| test7u.test | RUN | 0.998975 | 4.841214 | 4.182461 | 0.002136 | 0.002417 | 0.002393 |
| test8u.test | RUN | 0.959801 | 4.392102 | 3.940660 | 0.002129 | 0.002334 | 0.002312 |
| test9u.test | RUN | 1.046559 | 4.750258 | 4.515641 | 0.002215 | 0.002309 | 0.002478 |
| test10u.test | RUN | 1.018266 | 4.504643 | 4.223668 | 0.002257 | 0.002140 | 0.002216 |
| test11u.test | RUN | 1.053474 | 4.556813 | 4.249820 | 0.002123 | 0.002258 | 0.002323 |
| misc1.test | RUN | 1.907105 | 11.591493 | 9.388509 | 0.002604 | 0.002738 | 0.002842 |
| misc2.test | RUN | 1.911033 | 10.999200 | 9.089345 | 0.002302 | 0.002394 | 0.002406 |
| test_format.test | RUN | 2.015496 | 13.726422 | 10.619767 | 0.002238 | 0.002412 | 0.002170 |
| test_cycles.test | RUN | 0.851453 | 4.036210 | 3.287512 | 0.002361 | 0.002296 | 0.002441 |
| test_non_char.test | RUN | 1.638383 | 9.537589 | 7.897746 | 0.002362 | 0.002324 | 0.002225 |
| test_static.test | RUN | 0.805458 | 3.622778 | 2.843389 | 0.002255 | 0.002078 | 0.002230 |
| test_actions.test | RUN | 1.973707 | 11.257753 | 9.367136 | 0.002680 | 0.002958 | 0.002610 |
| test_assert.test | RUN | 1.110743 | 4.782887 | 4.248179 | 0.002317 | 0.002271 | 0.002385 |
| test_assert_with_placeholder.test | RUN | 1.052849 | 4.325419 | 3.916785 | 0.002272 | 0.002032 | 0.002188 |
| test_symbols.test | RUN | 2.069647 | 11.152368 | 10.595319 | 0.002615 | 0.002823 | 0.002595 |
| test_dynamic.test | RUN | 1.323016 | 7.497907 | 6.159707 | 0.002212 | 0.002438 | 0.002026 |
| test_dynamic_grammar.test | RUN | 1.386894 | 8.085446 | 6.269236 | 0.002503 | 0.002654 | 0.002407 |
| test_skip.test | RUN | 1.577450 | 8.137585 | 7.289540 | 0.002223 | 0.002326 | 0.002104 |
| multiple_defs.test | LINK | 2.571524 | 14.533193 | 12.308048 | — | — | — |
| test_basic_regex.test | COMPILE | 0.515820 | 1.112362 | 1.521068 | — | — | — |
| test_match_results.test | COMPILE | 0.354236 | 0.770488 | 1.074618 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.352809 | 0.759780 | 1.023261 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.528879 | 1.240831 | 1.550355 | — | — | — |
| test_regex_constants.test | COMPILE | 0.026870 | 0.049680 | 0.054407 | — | — | — |
| test_regex_error.test | COMPILE | 0.196439 | 0.409040 | 0.546925 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.347011 | 0.760704 | 0.966658 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.524483 | 1.269351 | 1.470064 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.351924 | 0.772272 | 0.974679 | — | — | — |
| test_regex_traits.test | COMPILE | 0.198623 | 0.414547 | 0.514717 | — | — | — |
| test_sub_match.test | COMPILE | 0.170925 | 0.335714 | 0.403046 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.083× | 1.081×, 1.084× | 0.987× |
| clang | 0.964× | 0.963×, 0.964× | 1.017× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.004867s | 0.006514s | 0.004859s | byte equality observed |
| c_traits_u.test | 3 | 0.005406s | 0.006819s | 0.005155s | byte equality observed |
| misc1.test | 10 | 0.001574s | 0.001569s | 0.001517s | byte equality observed |
| misc2.test | 10 | 0.001448s | 0.001418s | 0.001431s | byte equality observed |
| regress.test | 3 | 0.005971s | 0.007232s | 0.005422s | byte equality observed |
| regress_u.test | 3 | 0.006174s | 0.007615s | 0.005815s | byte equality observed |
| test1.test | 10 | 0.001340s | 0.001321s | 0.001304s | byte equality observed |
| test10.test | 10 | 0.001322s | 0.001344s | 0.001297s | byte equality observed |
| test10u.test | 10 | 0.001329s | 0.001298s | 0.001301s | byte equality observed |
| test11.test | 10 | 0.001326s | 0.001322s | 0.001324s | byte equality observed |
| test11u.test | 10 | 0.001336s | 0.001283s | 0.001314s | byte equality observed |
| test1u.test | 10 | 0.001346s | 0.001298s | 0.001320s | byte equality observed |
| test2.test | 10 | 0.001347s | 0.001350s | 0.001344s | byte equality observed |
| test2u.test | 10 | 0.001336s | 0.001349s | 0.001342s | byte equality observed |
| test3.test | 10 | 0.001346s | 0.001349s | 0.001305s | byte equality observed |
| test3u.test | 10 | 0.001343s | 0.001334s | 0.001326s | byte equality observed |
| test4.test | 10 | 0.001327s | 0.001340s | 0.001268s | byte equality observed |
| test4u.test | 10 | 0.001328s | 0.001302s | 0.001288s | byte equality observed |
| test5.test | 10 | 0.001338s | 0.001341s | 0.001302s | byte equality observed |
| test5u.test | 9 | 0.001357s | 0.001324s | 0.001321s | byte equality observed |
| test6.test | 10 | 0.001316s | 0.001301s | 0.001261s | byte equality observed |
| test6u.test | 10 | 0.001311s | 0.001318s | 0.001284s | byte equality observed |
| test7.test | 10 | 0.001331s | 0.001319s | 0.001266s | byte equality observed |
| test7u.test | 10 | 0.001318s | 0.001350s | 0.001280s | byte equality observed |
| test8.test | 10 | 0.001309s | 0.001326s | 0.001285s | byte equality observed |
| test8u.test | 10 | 0.001294s | 0.001329s | 0.001301s | byte equality observed |
| test9.test | 10 | 0.001329s | 0.001326s | 0.001323s | byte equality observed |
| test9u.test | 10 | 0.001322s | 0.001342s | 0.001300s | byte equality observed |
| test_actions.test | 10 | 0.001555s | 0.001585s | 0.001514s | byte equality observed |
| test_assert.test | 10 | 0.001368s | 0.001349s | 0.001351s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001292s | 0.001306s | 0.001300s | byte equality observed |
| test_cycles.test | 10 | 0.001329s | 0.001323s | 0.001273s | byte equality observed |
| test_dynamic.test | 10 | 0.001339s | 0.001298s | 0.001288s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.001399s | 0.001357s | 0.001370s | byte equality observed |
| test_format.test | 10 | 0.001359s | 0.001349s | 0.001323s | byte equality observed |
| test_non_char.test | 10 | 0.001317s | 0.001316s | 0.001283s | byte equality observed |
| test_skip.test | 10 | 0.001315s | 0.001290s | 0.001286s | byte equality observed |
| test_static.test | 10 | 0.001279s | 0.001259s | 0.001262s | byte equality observed |
| test_symbols.test | 10 | 0.001493s | 0.001473s | 0.001465s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
