# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.927152 | 17.603902 | 14.533603 | 0.011729 | 0.013841 | 0.009683 |
| regress_u.test | RUN | 3.049896 | 18.141416 | 14.676339 | 0.010747 | 0.013404 | 0.010025 |
| c_traits.test | RUN | 2.911074 | 17.372132 | 14.075562 | 0.008226 | 0.011123 | 0.008100 |
| c_traits_u.test | RUN | 3.050863 | 18.005151 | 14.714892 | 0.008713 | 0.012579 | 0.008565 |
| test1.test | RUN | 1.112219 | 4.535533 | 4.329251 | 0.003236 | 0.003322 | 0.002825 |
| test2.test | RUN | 1.437890 | 6.491892 | 6.321672 | 0.003016 | 0.003341 | 0.003185 |
| test3.test | RUN | 1.433928 | 6.424629 | 6.462748 | 0.003066 | 0.003379 | 0.003008 |
| test4.test | RUN | 1.265302 | 5.304640 | 5.236388 | 0.002969 | 0.003240 | 0.003230 |
| test5.test | RUN | 1.348542 | 5.697911 | 5.729943 | 0.003019 | 0.003236 | 0.003452 |
| test6.test | RUN | 1.217664 | 4.861230 | 4.842301 | 0.002947 | 0.003083 | 0.003305 |
| test7.test | RUN | 1.211851 | 4.933965 | 4.926217 | 0.002719 | 0.003146 | 0.003107 |
| test8.test | RUN | 1.188670 | 4.811270 | 4.731511 | 0.002880 | 0.003204 | 0.003272 |
| test9.test | RUN | 1.268188 | 5.122165 | 5.387411 | 0.003191 | 0.003386 | 0.003559 |
| test10.test | RUN | 1.236446 | 4.919976 | 5.028963 | 0.002998 | 0.003128 | 0.003242 |
| test11.test | RUN | 1.198074 | 4.795362 | 4.900184 | 0.003055 | 0.003106 | 0.003340 |
| test1u.test | RUN | 1.117079 | 4.497357 | 4.389694 | 0.003088 | 0.003383 | 0.003495 |
| test2u.test | RUN | 1.492142 | 6.571982 | 6.693521 | 0.003384 | 0.003312 | 0.003070 |
| test3u.test | RUN | 1.536414 | 6.733544 | 6.844735 | 0.002994 | 0.003366 | 0.002961 |
| test4u.test | RUN | 1.320781 | 5.224360 | 5.351998 | 0.003392 | 0.003424 | 0.002927 |
| test5u.test | RUN | 1.438088 | 5.896498 | 6.000790 | 0.003007 | 0.003442 | 0.003021 |
| test6u.test | RUN | 1.283161 | 4.907908 | 5.040738 | 0.003219 | 0.003302 | 0.003120 |
| test7u.test | RUN | 1.209892 | 5.112485 | 5.149906 | 0.003290 | 0.003155 | 0.003185 |
| test8u.test | RUN | 1.164545 | 4.827724 | 4.655202 | 0.002921 | 0.003225 | 0.003420 |
| test9u.test | RUN | 1.264394 | 5.209905 | 5.386559 | 0.003297 | 0.003358 | 0.003300 |
| test10u.test | RUN | 1.239204 | 4.956628 | 5.011401 | 0.003204 | 0.003389 | 0.003119 |
| test11u.test | RUN | 1.285226 | 4.930694 | 5.154613 | 0.003341 | 0.003162 | 0.003356 |
| misc1.test | RUN | 2.273494 | 12.516652 | 10.979382 | 0.003918 | 0.004116 | 0.004462 |
| misc2.test | RUN | 2.244401 | 11.747747 | 10.617499 | 0.003706 | 0.003782 | 0.003672 |
| test_format.test | RUN | 2.327614 | 14.107427 | 12.127623 | 0.003331 | 0.003224 | 0.003492 |
| test_cycles.test | RUN | 1.089027 | 4.439407 | 4.063555 | 0.003165 | 0.003208 | 0.003215 |
| test_non_char.test | RUN | 1.912091 | 9.939679 | 9.284969 | 0.003103 | 0.003457 | 0.003349 |
| test_static.test | RUN | 0.991327 | 4.016298 | 3.487594 | 0.003222 | 0.002861 | 0.003083 |
| test_actions.test | RUN | 2.314570 | 12.019730 | 11.272097 | 0.004466 | 0.004337 | 0.004477 |
| test_assert.test | RUN | 1.390171 | 5.251392 | 5.143993 | 0.003385 | 0.003380 | 0.003117 |
| test_assert_with_placeholder.test | RUN | 1.287071 | 4.637537 | 4.767496 | 0.002989 | 0.003210 | 0.003315 |
| test_symbols.test | RUN | 2.437560 | 11.674502 | 12.677517 | 0.004598 | 0.004441 | 0.004595 |
| test_dynamic.test | RUN | 1.583968 | 7.875082 | 7.247025 | 0.003344 | 0.003012 | 0.003369 |
| test_dynamic_grammar.test | RUN | 1.655343 | 8.345719 | 7.435140 | 0.003273 | 0.003379 | 0.003314 |
| test_skip.test | RUN | 1.878168 | 8.643710 | 8.848331 | 0.003242 | 0.003327 | 0.003411 |
| multiple_defs.test | LINK | 3.099332 | 15.612114 | 14.429746 | — | — | — |
| test_basic_regex.test | COMPILE | 0.694873 | 1.299469 | 1.995021 | — | — | — |
| test_match_results.test | COMPILE | 0.461321 | 0.916300 | 1.330453 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.455778 | 0.901681 | 1.280240 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.685368 | 1.488844 | 1.949307 | — | — | — |
| test_regex_constants.test | COMPILE | 0.040675 | 0.064971 | 0.070575 | — | — | — |
| test_regex_error.test | COMPILE | 0.267222 | 0.495958 | 0.714942 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.460088 | 0.915161 | 1.303707 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.702996 | 1.430005 | 1.862531 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.450513 | 0.898015 | 1.185102 | — | — | — |
| test_regex_traits.test | COMPILE | 0.276619 | 0.487506 | 0.710245 | — | — | — |
| test_sub_match.test | COMPILE | 0.218636 | 0.396995 | 0.446592 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.105× | 1.091×, 1.120× | 0.995× |
| clang | 0.964× | 0.968×, 0.959× | 0.993× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.007170s | 0.010492s | 0.006727s | byte equality observed |
| c_traits_u.test | 3 | 0.007708s | 0.010649s | 0.007200s | byte equality observed |
| misc1.test | 7 | 0.002774s | 0.002739s | 0.002654s | byte equality observed |
| misc2.test | 8 | 0.002438s | 0.002358s | 0.002387s | byte equality observed |
| regress.test | 3 | 0.009947s | 0.011715s | 0.008145s | byte equality observed |
| regress_u.test | 2 | 0.009632s | 0.012040s | 0.008584s | byte equality observed |
| test1.test | 9 | 0.002134s | 0.002134s | 0.002076s | byte equality observed |
| test10.test | 9 | 0.002106s | 0.002091s | 0.002074s | byte equality observed |
| test10u.test | 10 | 0.002116s | 0.002046s | 0.002046s | byte equality observed |
| test11.test | 10 | 0.002090s | 0.002066s | 0.002051s | byte equality observed |
| test11u.test | 10 | 0.002102s | 0.002092s | 0.002036s | byte equality observed |
| test1u.test | 10 | 0.002092s | 0.002097s | 0.002100s | byte equality observed |
| test2.test | 10 | 0.002129s | 0.002160s | 0.002112s | byte equality observed |
| test2u.test | 10 | 0.002125s | 0.002147s | 0.002107s | byte equality observed |
| test3.test | 10 | 0.002144s | 0.002198s | 0.002118s | byte equality observed |
| test3u.test | 10 | 0.002149s | 0.002174s | 0.002127s | byte equality observed |
| test4.test | 10 | 0.002114s | 0.002085s | 0.002088s | byte equality observed |
| test4u.test | 10 | 0.002131s | 0.002149s | 0.002102s | byte equality observed |
| test5.test | 10 | 0.002125s | 0.002140s | 0.002144s | byte equality observed |
| test5u.test | 10 | 0.002125s | 0.002146s | 0.002139s | byte equality observed |
| test6.test | 10 | 0.002116s | 0.002093s | 0.002075s | byte equality observed |
| test6u.test | 10 | 0.002073s | 0.002070s | 0.002052s | byte equality observed |
| test7.test | 10 | 0.002089s | 0.002122s | 0.002073s | byte equality observed |
| test7u.test | 10 | 0.002091s | 0.002128s | 0.002055s | byte equality observed |
| test8.test | 10 | 0.002079s | 0.002105s | 0.002043s | byte equality observed |
| test8u.test | 10 | 0.002113s | 0.002074s | 0.002092s | byte equality observed |
| test9.test | 10 | 0.002108s | 0.002093s | 0.002103s | byte equality observed |
| test9u.test | 9 | 0.002109s | 0.002112s | 0.002120s | byte equality observed |
| test_actions.test | 8 | 0.002745s | 0.002788s | 0.002741s | byte equality observed |
| test_assert.test | 9 | 0.002247s | 0.002272s | 0.002235s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.002044s | 0.002056s | 0.002044s | byte equality observed |
| test_cycles.test | 9 | 0.002104s | 0.002089s | 0.002082s | byte equality observed |
| test_dynamic.test | 10 | 0.002081s | 0.002059s | 0.002065s | byte equality observed |
| test_dynamic_grammar.test | 9 | 0.002252s | 0.002233s | 0.002220s | byte equality observed |
| test_format.test | 10 | 0.002184s | 0.002214s | 0.002159s | byte equality observed |
| test_non_char.test | 10 | 0.002188s | 0.002159s | 0.002144s | byte equality observed |
| test_skip.test | 10 | 0.002063s | 0.002026s | 0.002015s | byte equality observed |
| test_static.test | 9 | 0.001981s | 0.001962s | 0.002004s | byte equality observed |
| test_symbols.test | 8 | 0.002516s | 0.002576s | 0.002461s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
