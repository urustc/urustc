# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.520643 | 16.996757 | 12.273277 | 0.009159 | 0.010726 | 0.007976 |
| regress_u.test | RUN | 2.704026 | 17.469296 | 12.512236 | 0.009171 | 0.010870 | 0.008305 |
| c_traits.test | RUN | 2.547641 | 16.733914 | 11.762364 | 0.007592 | 0.008991 | 0.006988 |
| c_traits_u.test | RUN | 2.739405 | 17.151371 | 12.175870 | 0.007997 | 0.009142 | 0.007270 |
| test1.test | RUN | 0.923611 | 4.173917 | 3.549007 | 0.002341 | 0.002141 | 0.002154 |
| test2.test | RUN | 1.219138 | 5.979955 | 5.181730 | 0.002352 | 0.002341 | 0.001982 |
| test3.test | RUN | 1.223717 | 5.935424 | 5.231857 | 0.002341 | 0.002499 | 0.002091 |
| test4.test | RUN | 1.065150 | 4.820893 | 4.290021 | 0.002583 | 0.002237 | 0.002028 |
| test5.test | RUN | 1.130651 | 5.225738 | 4.662716 | 0.002353 | 0.002377 | 0.001969 |
| test6.test | RUN | 1.018869 | 4.379589 | 3.896688 | 0.002132 | 0.002120 | 0.002150 |
| test7.test | RUN | 0.984695 | 4.568324 | 3.909241 | 0.002603 | 0.002308 | 0.001958 |
| test8.test | RUN | 0.978880 | 4.414408 | 3.746823 | 0.001738 | 0.002241 | 0.001902 |
| test9.test | RUN | 1.062612 | 4.738838 | 4.241039 | 0.002223 | 0.001995 | 0.001810 |
| test10.test | RUN | 1.039344 | 4.503727 | 3.945674 | 0.002196 | 0.002086 | 0.001850 |
| test11.test | RUN | 1.012658 | 4.314922 | 3.839136 | 0.002467 | 0.002141 | 0.001966 |
| test1u.test | RUN | 0.915786 | 4.085936 | 3.365340 | 0.002424 | 0.002203 | 0.002119 |
| test2u.test | RUN | 1.261555 | 6.046331 | 5.224656 | 0.002291 | 0.002382 | 0.002093 |
| test3u.test | RUN | 1.265015 | 6.241109 | 5.340522 | 0.002245 | 0.002522 | 0.002048 |
| test4u.test | RUN | 1.089163 | 4.819172 | 4.205385 | 0.002540 | 0.002182 | 0.001958 |
| test5u.test | RUN | 1.148204 | 5.386817 | 4.699942 | 0.002209 | 0.002796 | 0.001971 |
| test6u.test | RUN | 1.043437 | 4.518918 | 3.933188 | 0.002349 | 0.002188 | 0.001975 |
| test7u.test | RUN | 1.026233 | 4.779150 | 4.000381 | 0.002129 | 0.002353 | 0.002038 |
| test8u.test | RUN | 0.987717 | 4.420737 | 3.749355 | 0.002136 | 0.002181 | 0.001967 |
| test9u.test | RUN | 1.064792 | 4.741471 | 4.299338 | 0.002511 | 0.002297 | 0.002044 |
| test10u.test | RUN | 1.041273 | 4.430738 | 3.923424 | 0.002348 | 0.002172 | 0.002211 |
| test11u.test | RUN | 1.052195 | 4.441282 | 4.065148 | 0.002350 | 0.002154 | 0.002189 |
| misc1.test | RUN | 1.918364 | 11.497476 | 9.035825 | 0.002983 | 0.002710 | 0.002352 |
| misc2.test | RUN | 1.930942 | 10.928883 | 8.739805 | 0.002502 | 0.002457 | 0.002212 |
| test_format.test | RUN | 2.039394 | 13.539675 | 10.165009 | 0.002551 | 0.002397 | 0.002144 |
| test_cycles.test | RUN | 0.880879 | 3.980449 | 3.177619 | 0.002229 | 0.002178 | 0.002111 |
| test_non_char.test | RUN | 1.688576 | 9.352334 | 7.515769 | 0.002568 | 0.002264 | 0.002013 |
| test_static.test | RUN | 0.811772 | 3.616652 | 2.793159 | 0.002478 | 0.002056 | 0.002018 |
| test_actions.test | RUN | 2.050402 | 11.116933 | 9.069083 | 0.002697 | 0.002543 | 0.002490 |
| test_assert.test | RUN | 1.139430 | 4.712204 | 4.130091 | 0.002231 | 0.002409 | 0.002154 |
| test_assert_with_placeholder.test | RUN | 1.078559 | 4.294023 | 3.815625 | 0.002257 | 0.002108 | 0.002025 |
| test_symbols.test | RUN | 2.123709 | 10.904105 | 10.324187 | 0.002849 | 0.002634 | 0.002677 |
| test_dynamic.test | RUN | 1.346394 | 7.428236 | 6.063716 | 0.002342 | 0.002168 | 0.002155 |
| test_dynamic_grammar.test | RUN | 1.408505 | 7.925148 | 6.236593 | 0.002416 | 0.002245 | 0.002318 |
| test_skip.test | RUN | 1.610470 | 7.978261 | 7.151420 | 0.002248 | 0.002132 | 0.002102 |
| multiple_defs.test | LINK | 2.647918 | 14.520995 | 12.217574 | — | — | — |
| test_basic_regex.test | COMPILE | 0.535441 | 1.104305 | 1.473571 | — | — | — |
| test_match_results.test | COMPILE | 0.354427 | 0.748380 | 1.052862 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.360504 | 0.749334 | 1.010438 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.543574 | 1.240688 | 1.548380 | — | — | — |
| test_regex_constants.test | COMPILE | 0.027438 | 0.048425 | 0.053241 | — | — | — |
| test_regex_error.test | COMPILE | 0.193591 | 0.401987 | 0.542056 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.367056 | 0.755332 | 0.973499 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.510889 | 1.222127 | 1.371176 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.358029 | 0.750934 | 0.987441 | — | — | — |
| test_regex_traits.test | COMPILE | 0.209195 | 0.392473 | 0.465526 | — | — | — |
| test_sub_match.test | COMPILE | 0.172973 | 0.217840 | 0.347136 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.093× | 1.087×, 1.099× | 1.013× |
| clang | 0.965× | 0.968×, 0.962× | 0.990× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.004880s | 0.006451s | 0.004830s | byte equality observed |
| c_traits_u.test | 3 | 0.005319s | 0.006939s | 0.005110s | byte equality observed |
| misc1.test | 10 | 0.001540s | 0.001539s | 0.001487s | byte equality observed |
| misc2.test | 10 | 0.001408s | 0.001417s | 0.001351s | byte equality observed |
| regress.test | 3 | 0.005868s | 0.007297s | 0.005486s | byte equality observed |
| regress_u.test | 3 | 0.006134s | 0.007624s | 0.005772s | byte equality observed |
| test1.test | 10 | 0.001271s | 0.001296s | 0.001240s | byte equality observed |
| test10.test | 10 | 0.001282s | 0.001255s | 0.001263s | byte equality observed |
| test10u.test | 10 | 0.001278s | 0.001282s | 0.001264s | byte equality observed |
| test11.test | 10 | 0.001288s | 0.001281s | 0.001247s | byte equality observed |
| test11u.test | 10 | 0.001280s | 0.001306s | 0.001254s | byte equality observed |
| test1u.test | 10 | 0.001299s | 0.001302s | 0.001249s | byte equality observed |
| test2.test | 10 | 0.001288s | 0.001338s | 0.001310s | byte equality observed |
| test2u.test | 10 | 0.001324s | 0.001351s | 0.001285s | byte equality observed |
| test3.test | 10 | 0.001303s | 0.001353s | 0.001297s | byte equality observed |
| test3u.test | 10 | 0.001327s | 0.001356s | 0.001295s | byte equality observed |
| test4.test | 10 | 0.001290s | 0.001313s | 0.001265s | byte equality observed |
| test4u.test | 10 | 0.001313s | 0.001315s | 0.001266s | byte equality observed |
| test5.test | 10 | 0.001305s | 0.001324s | 0.001297s | byte equality observed |
| test5u.test | 10 | 0.001291s | 0.001313s | 0.001278s | byte equality observed |
| test6.test | 10 | 0.001287s | 0.001323s | 0.001256s | byte equality observed |
| test6u.test | 10 | 0.001288s | 0.001325s | 0.001246s | byte equality observed |
| test7.test | 10 | 0.001286s | 0.001305s | 0.001235s | byte equality observed |
| test7u.test | 10 | 0.001289s | 0.001302s | 0.001240s | byte equality observed |
| test8.test | 10 | 0.001283s | 0.001289s | 0.001259s | byte equality observed |
| test8u.test | 10 | 0.001270s | 0.001273s | 0.001227s | byte equality observed |
| test9.test | 10 | 0.001279s | 0.001321s | 0.001263s | byte equality observed |
| test9u.test | 10 | 0.001290s | 0.001310s | 0.001233s | byte equality observed |
| test_actions.test | 10 | 0.001517s | 0.001531s | 0.001491s | byte equality observed |
| test_assert.test | 10 | 0.001345s | 0.001359s | 0.001320s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001270s | 0.001254s | 0.001218s | byte equality observed |
| test_cycles.test | 10 | 0.001274s | 0.001281s | 0.001250s | byte equality observed |
| test_dynamic.test | 10 | 0.001294s | 0.001261s | 0.001249s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.001357s | 0.001349s | 0.001291s | byte equality observed |
| test_format.test | 10 | 0.001344s | 0.001327s | 0.001276s | byte equality observed |
| test_non_char.test | 10 | 0.001296s | 0.001307s | 0.001251s | byte equality observed |
| test_skip.test | 10 | 0.001276s | 0.001260s | 0.001220s | byte equality observed |
| test_static.test | 10 | 0.001271s | 0.001229s | 0.001212s | byte equality observed |
| test_symbols.test | 10 | 0.001480s | 0.001465s | 0.001431s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
