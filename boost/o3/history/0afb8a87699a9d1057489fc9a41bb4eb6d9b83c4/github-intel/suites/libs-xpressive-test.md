# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.592043 | 17.287094 | 12.444113 | 0.009169 | 0.010866 | 0.007941 |
| regress_u.test | RUN | 2.722703 | 17.762736 | 12.565517 | 0.009200 | 0.010910 | 0.008169 |
| c_traits.test | RUN | 2.613202 | 16.878067 | 11.965643 | 0.007332 | 0.008359 | 0.006770 |
| c_traits_u.test | RUN | 2.742815 | 17.617299 | 12.371066 | 0.007789 | 0.009648 | 0.007173 |
| test1.test | RUN | 0.911015 | 4.185915 | 3.564880 | 0.002315 | 0.002258 | 0.002017 |
| test2.test | RUN | 1.233291 | 6.137420 | 5.166149 | 0.002399 | 0.002369 | 0.002011 |
| test3.test | RUN | 1.222850 | 6.114907 | 5.299316 | 0.002140 | 0.002466 | 0.002081 |
| test4.test | RUN | 1.072010 | 4.982978 | 4.310925 | 0.002043 | 0.002494 | 0.002013 |
| test5.test | RUN | 1.134091 | 5.404389 | 4.693997 | 0.002284 | 0.002489 | 0.002052 |
| test6.test | RUN | 1.027661 | 4.597131 | 3.967786 | 0.002042 | 0.002331 | 0.002002 |
| test7.test | RUN | 0.983015 | 4.675257 | 3.961118 | 0.002210 | 0.002305 | 0.002052 |
| test8.test | RUN | 0.971072 | 4.510800 | 3.835839 | 0.002116 | 0.002240 | 0.002033 |
| test9.test | RUN | 1.060108 | 4.864875 | 4.353153 | 0.002229 | 0.002247 | 0.002060 |
| test10.test | RUN | 1.018055 | 4.632323 | 4.058005 | 0.002064 | 0.002311 | 0.001995 |
| test11.test | RUN | 0.988773 | 4.417767 | 4.010610 | 0.002131 | 0.002289 | 0.001975 |
| test1u.test | RUN | 0.912985 | 4.205686 | 3.453710 | 0.002339 | 0.002226 | 0.002131 |
| test2u.test | RUN | 1.274231 | 6.254485 | 5.478489 | 0.002438 | 0.002344 | 0.001999 |
| test3u.test | RUN | 1.266891 | 6.453961 | 5.616495 | 0.002224 | 0.002444 | 0.002148 |
| test4u.test | RUN | 1.089295 | 4.977525 | 4.348663 | 0.002352 | 0.002383 | 0.002003 |
| test5u.test | RUN | 1.163754 | 5.490930 | 4.848840 | 0.002283 | 0.002250 | 0.002080 |
| test6u.test | RUN | 1.053671 | 4.602032 | 4.089680 | 0.002288 | 0.002461 | 0.002127 |
| test7u.test | RUN | 1.018472 | 4.838315 | 4.110742 | 0.002104 | 0.002425 | 0.001984 |
| test8u.test | RUN | 0.966134 | 4.464079 | 3.828899 | 0.002042 | 0.002525 | 0.001978 |
| test9u.test | RUN | 1.065269 | 4.852086 | 4.368128 | 0.002255 | 0.002285 | 0.002051 |
| test10u.test | RUN | 1.027177 | 4.553339 | 4.059793 | 0.002068 | 0.002412 | 0.002082 |
| test11u.test | RUN | 1.057256 | 4.534496 | 4.156858 | 0.002592 | 0.002239 | 0.001961 |
| misc1.test | RUN | 1.958657 | 11.881964 | 9.135241 | 0.002552 | 0.002936 | 0.002409 |
| misc2.test | RUN | 1.924014 | 11.185323 | 8.784312 | 0.002379 | 0.002547 | 0.002237 |
| test_format.test | RUN | 2.039513 | 13.865465 | 10.135387 | 0.002218 | 0.002485 | 0.002035 |
| test_cycles.test | RUN | 0.885488 | 4.034857 | 3.299791 | 0.002105 | 0.002234 | 0.002018 |
| test_non_char.test | RUN | 1.648855 | 9.675523 | 7.490090 | 0.002342 | 0.002519 | 0.002038 |
| test_static.test | RUN | 0.816659 | 3.682055 | 2.909668 | 0.002071 | 0.002193 | 0.001963 |
| test_actions.test | RUN | 1.979998 | 11.488223 | 9.190928 | 0.002745 | 0.002986 | 0.002648 |
| test_assert.test | RUN | 1.130522 | 4.886345 | 4.212321 | 0.002222 | 0.002462 | 0.002227 |
| test_assert_with_placeholder.test | RUN | 1.063438 | 4.396322 | 3.781189 | 0.002060 | 0.002192 | 0.002059 |
| test_symbols.test | RUN | 2.097420 | 11.261640 | 10.224636 | 0.003197 | 0.002832 | 0.002621 |
| test_dynamic.test | RUN | 1.354414 | 7.693444 | 6.093904 | 0.002323 | 0.002243 | 0.001975 |
| test_dynamic_grammar.test | RUN | 1.424190 | 8.096761 | 6.143662 | 0.002575 | 0.002616 | 0.002205 |
| test_skip.test | RUN | 1.609144 | 8.203678 | 7.218220 | 0.002160 | 0.002193 | 0.002009 |
| multiple_defs.test | LINK | 2.700992 | 14.625872 | 12.065823 | — | — | — |
| test_basic_regex.test | COMPILE | 0.530067 | 1.123567 | 1.491184 | — | — | — |
| test_match_results.test | COMPILE | 0.351620 | 0.790238 | 1.044029 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.353377 | 0.773427 | 1.011893 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.533651 | 1.258669 | 1.524590 | — | — | — |
| test_regex_constants.test | COMPILE | 0.028362 | 0.050137 | 0.053012 | — | — | — |
| test_regex_error.test | COMPILE | 0.198595 | 0.416014 | 0.537896 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.354702 | 0.778623 | 0.963080 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.534708 | 1.255223 | 1.373637 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.358433 | 0.777128 | 0.957764 | — | — | — |
| test_regex_traits.test | COMPILE | 0.208033 | 0.419216 | 0.511957 | — | — | — |
| test_sub_match.test | COMPILE | 0.164879 | 0.337083 | 0.370812 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.096× | 1.098×, 1.093× | 0.998× |
| clang | 0.974× | 0.979×, 0.969× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.004922s | 0.006492s | 0.004924s | byte equality observed |
| c_traits_u.test | 3 | 0.005379s | 0.006938s | 0.005096s | byte equality observed |
| misc1.test | 10 | 0.001522s | 0.001525s | 0.001485s | byte equality observed |
| misc2.test | 10 | 0.001363s | 0.001418s | 0.001362s | byte equality observed |
| regress.test | 3 | 0.006018s | 0.007776s | 0.005484s | byte equality observed |
| regress_u.test | 3 | 0.006243s | 0.007514s | 0.005822s | byte equality observed |
| test1.test | 10 | 0.001272s | 0.001302s | 0.001238s | byte equality observed |
| test10.test | 10 | 0.001289s | 0.001278s | 0.001234s | byte equality observed |
| test10u.test | 10 | 0.001304s | 0.001298s | 0.001275s | byte equality observed |
| test11.test | 10 | 0.001288s | 0.001304s | 0.001240s | byte equality observed |
| test11u.test | 10 | 0.001302s | 0.001337s | 0.001256s | byte equality observed |
| test1u.test | 10 | 0.001284s | 0.001337s | 0.001267s | byte equality observed |
| test2.test | 10 | 0.001325s | 0.001344s | 0.001298s | byte equality observed |
| test2u.test | 10 | 0.001328s | 0.001341s | 0.001350s | byte equality observed |
| test3.test | 10 | 0.001319s | 0.001344s | 0.001305s | byte equality observed |
| test3u.test | 10 | 0.001326s | 0.001333s | 0.001307s | byte equality observed |
| test4.test | 10 | 0.001340s | 0.001324s | 0.001277s | byte equality observed |
| test4u.test | 10 | 0.001308s | 0.001326s | 0.001287s | byte equality observed |
| test5.test | 10 | 0.001311s | 0.001340s | 0.001287s | byte equality observed |
| test5u.test | 10 | 0.001317s | 0.001337s | 0.001288s | byte equality observed |
| test6.test | 10 | 0.001298s | 0.001307s | 0.001259s | byte equality observed |
| test6u.test | 10 | 0.001282s | 0.001327s | 0.001268s | byte equality observed |
| test7.test | 10 | 0.001293s | 0.001305s | 0.001311s | byte equality observed |
| test7u.test | 10 | 0.001299s | 0.001310s | 0.001270s | byte equality observed |
| test8.test | 10 | 0.001298s | 0.001315s | 0.001287s | byte equality observed |
| test8u.test | 10 | 0.001289s | 0.001310s | 0.001253s | byte equality observed |
| test9.test | 10 | 0.001291s | 0.001330s | 0.001290s | byte equality observed |
| test9u.test | 10 | 0.001313s | 0.001341s | 0.001280s | byte equality observed |
| test_actions.test | 10 | 0.001525s | 0.001570s | 0.001507s | byte equality observed |
| test_assert.test | 10 | 0.001342s | 0.001367s | 0.001295s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001283s | 0.001272s | 0.001244s | byte equality observed |
| test_cycles.test | 9 | 0.001317s | 0.001288s | 0.001243s | byte equality observed |
| test_dynamic.test | 10 | 0.001289s | 0.001319s | 0.001296s | byte equality observed |
| test_dynamic_grammar.test | 8 | 0.001368s | 0.001359s | 0.001325s | byte equality observed |
| test_format.test | 10 | 0.001354s | 0.001360s | 0.001307s | byte equality observed |
| test_non_char.test | 10 | 0.001325s | 0.001335s | 0.001313s | byte equality observed |
| test_skip.test | 10 | 0.001268s | 0.001288s | 0.001263s | byte equality observed |
| test_static.test | 10 | 0.001283s | 0.001252s | 0.001276s | byte equality observed |
| test_symbols.test | 10 | 0.001491s | 0.001489s | 0.001430s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
