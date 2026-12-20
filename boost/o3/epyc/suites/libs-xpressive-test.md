# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 3.773077 | 23.789761 | 20.717231 | 0.015220 | 0.019102 | 0.013562 |
| regress_u.test | RUN | 3.852329 | 24.379820 | 20.264076 | 0.014915 | 0.018588 | 0.014291 |
| c_traits.test | RUN | 3.677106 | 23.451629 | 19.583750 | 0.011452 | 0.016525 | 0.011020 |
| c_traits_u.test | RUN | 4.007082 | 24.323706 | 20.279935 | 0.011989 | 0.014959 | 0.010820 |
| test1.test | RUN | 1.431446 | 6.227343 | 6.362628 | 0.003662 | 0.004074 | 0.003796 |
| test2.test | RUN | 1.914122 | 8.588115 | 8.916567 | 0.003430 | 0.003715 | 0.003790 |
| test3.test | RUN | 1.912466 | 8.783178 | 9.004618 | 0.003627 | 0.004230 | 0.003684 |
| test4.test | RUN | 1.689793 | 7.130494 | 7.527534 | 0.003856 | 0.003681 | 0.003644 |
| test5.test | RUN | 1.786604 | 7.749512 | 8.008667 | 0.003848 | 0.004006 | 0.004327 |
| test6.test | RUN | 1.615774 | 6.572524 | 6.882885 | 0.003664 | 0.003629 | 0.003842 |
| test7.test | RUN | 1.545711 | 6.728651 | 6.996118 | 0.003060 | 0.003995 | 0.004023 |
| test8.test | RUN | 1.527058 | 6.569011 | 6.781182 | 0.003574 | 0.003674 | 0.003882 |
| test9.test | RUN | 1.652238 | 7.007100 | 7.669498 | 0.003637 | 0.003728 | 0.004177 |
| test10.test | RUN | 1.628407 | 6.720551 | 7.156389 | 0.003719 | 0.004163 | 0.003894 |
| test11.test | RUN | 1.601716 | 6.485903 | 7.010393 | 0.003506 | 0.003824 | 0.004002 |
| test1u.test | RUN | 1.456488 | 6.173232 | 6.189611 | 0.003695 | 0.003850 | 0.004177 |
| test2u.test | RUN | 1.985903 | 8.867863 | 9.520909 | 0.003749 | 0.004010 | 0.004088 |
| test3u.test | RUN | 1.933932 | 9.085270 | 9.722536 | 0.003622 | 0.003814 | 0.003847 |
| test4u.test | RUN | 1.676296 | 7.091897 | 7.466655 | 0.003636 | 0.004063 | 0.003841 |
| test5u.test | RUN | 1.765348 | 8.020165 | 8.379034 | 0.003885 | 0.004163 | 0.004092 |
| test6u.test | RUN | 1.662327 | 6.525863 | 7.177445 | 0.004009 | 0.003762 | 0.003964 |
| test7u.test | RUN | 1.594526 | 6.849797 | 7.183196 | 0.003544 | 0.003792 | 0.004112 |
| test8u.test | RUN | 1.534044 | 6.469857 | 6.824246 | 0.003464 | 0.004110 | 0.003888 |
| test9u.test | RUN | 1.674244 | 7.129164 | 7.661309 | 0.003836 | 0.004003 | 0.003936 |
| test10u.test | RUN | 1.681711 | 6.677365 | 7.269792 | 0.003721 | 0.003852 | 0.004016 |
| test11u.test | RUN | 1.626863 | 6.513712 | 7.361525 | 0.003978 | 0.004060 | 0.003720 |
| misc1.test | RUN | 2.930693 | 16.556795 | 15.275094 | 0.004878 | 0.005305 | 0.005210 |
| misc2.test | RUN | 2.876676 | 15.562823 | 14.918905 | 0.004498 | 0.004545 | 0.004718 |
| test_format.test | RUN | 3.054051 | 19.018302 | 16.667998 | 0.003770 | 0.004033 | 0.004076 |
| test_cycles.test | RUN | 1.428216 | 5.997057 | 5.865292 | 0.004333 | 0.003939 | 0.004046 |
| test_non_char.test | RUN | 2.480722 | 13.300131 | 12.488322 | 0.004284 | 0.004204 | 0.004251 |
| test_static.test | RUN | 1.308585 | 5.462362 | 5.218402 | 0.003855 | 0.003723 | 0.003685 |
| test_actions.test | RUN | 2.993610 | 16.099651 | 15.799418 | 0.005566 | 0.005596 | 0.005437 |
| test_assert.test | RUN | 1.839427 | 7.080076 | 7.597397 | 0.004292 | 0.003835 | 0.004084 |
| test_assert_with_placeholder.test | RUN | 1.710071 | 6.381760 | 6.773194 | 0.003924 | 0.003515 | 0.003593 |
| test_symbols.test | RUN | 3.222055 | 15.772106 | 17.572287 | 0.005088 | 0.005810 | 0.005288 |
| test_dynamic.test | RUN | 2.090240 | 10.629792 | 10.262542 | 0.003902 | 0.003821 | 0.003855 |
| test_dynamic_grammar.test | RUN | 2.179727 | 11.339363 | 10.474945 | 0.004290 | 0.004616 | 0.004123 |
| test_skip.test | RUN | 2.497095 | 11.672488 | 12.312908 | 0.003754 | 0.003940 | 0.004067 |
| multiple_defs.test | LINK | 4.102133 | 21.383756 | 20.231155 | — | — | — |
| test_basic_regex.test | COMPILE | 0.889623 | 1.875835 | 3.002289 | — | — | — |
| test_match_results.test | COMPILE | 0.596489 | 1.336182 | 2.004188 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.599722 | 1.307325 | 1.959979 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.911009 | 2.013704 | 2.880911 | — | — | — |
| test_regex_constants.test | COMPILE | 0.051841 | 0.085753 | 0.095777 | — | — | — |
| test_regex_error.test | COMPILE | 0.351181 | 0.686224 | 1.087931 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.603471 | 1.264373 | 1.971383 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.841143 | 1.985396 | 2.708347 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.616026 | 1.259097 | 1.786764 | — | — | — |
| test_regex_traits.test | COMPILE | 0.350914 | 0.644533 | 1.100389 | — | — | — |
| test_sub_match.test | COMPILE | 0.287594 | 0.555233 | 0.667186 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.113× | 1.118×, 1.108× | 1.005× |
| clang | 0.941× | 0.940×, 0.941× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 2 | 0.010109s | 0.014894s | 0.009749s | byte equality observed |
| c_traits_u.test | 2 | 0.011481s | 0.015929s | 0.010078s | byte equality observed |
| misc1.test | 7 | 0.003495s | 0.003399s | 0.003297s | byte equality observed |
| misc2.test | 7 | 0.003159s | 0.002984s | 0.003035s | byte equality observed |
| regress.test | 2 | 0.013565s | 0.017480s | 0.011771s | byte equality observed |
| regress_u.test | 2 | 0.014513s | 0.017697s | 0.012185s | byte equality observed |
| test1.test | 9 | 0.002669s | 0.002780s | 0.002643s | byte equality observed |
| test10.test | 8 | 0.002629s | 0.002697s | 0.002540s | byte equality observed |
| test10u.test | 8 | 0.002676s | 0.002710s | 0.002632s | byte equality observed |
| test11.test | 8 | 0.002705s | 0.002666s | 0.002566s | byte equality observed |
| test11u.test | 8 | 0.002676s | 0.002707s | 0.002629s | byte equality observed |
| test1u.test | 8 | 0.002671s | 0.002672s | 0.002637s | byte equality observed |
| test2.test | 8 | 0.002703s | 0.002856s | 0.002689s | byte equality observed |
| test2u.test | 8 | 0.002731s | 0.002804s | 0.002732s | byte equality observed |
| test3.test | 8 | 0.002730s | 0.002789s | 0.002639s | byte equality observed |
| test3u.test | 8 | 0.002720s | 0.002842s | 0.002654s | byte equality observed |
| test4.test | 8 | 0.002723s | 0.002695s | 0.002603s | byte equality observed |
| test4u.test | 8 | 0.002681s | 0.002729s | 0.002612s | byte equality observed |
| test5.test | 8 | 0.002783s | 0.002777s | 0.002633s | byte equality observed |
| test5u.test | 8 | 0.002741s | 0.002771s | 0.002702s | byte equality observed |
| test6.test | 7 | 0.002635s | 0.002736s | 0.002667s | byte equality observed |
| test6u.test | 8 | 0.002695s | 0.002746s | 0.002541s | byte equality observed |
| test7.test | 8 | 0.002665s | 0.002706s | 0.002642s | byte equality observed |
| test7u.test | 8 | 0.002653s | 0.002785s | 0.002653s | byte equality observed |
| test8.test | 8 | 0.002667s | 0.002732s | 0.002596s | byte equality observed |
| test8u.test | 8 | 0.002698s | 0.002667s | 0.002584s | byte equality observed |
| test9.test | 8 | 0.002677s | 0.002754s | 0.002644s | byte equality observed |
| test9u.test | 8 | 0.002719s | 0.002703s | 0.002569s | byte equality observed |
| test_actions.test | 7 | 0.003526s | 0.003516s | 0.003468s | byte equality observed |
| test_assert.test | 8 | 0.002840s | 0.002890s | 0.002804s | byte equality observed |
| test_assert_with_placeholder.test | 8 | 0.002714s | 0.002620s | 0.002583s | byte equality observed |
| test_cycles.test | 8 | 0.002751s | 0.002680s | 0.002604s | byte equality observed |
| test_dynamic.test | 7 | 0.002660s | 0.002657s | 0.002558s | byte equality observed |
| test_dynamic_grammar.test | 8 | 0.002890s | 0.002866s | 0.002808s | byte equality observed |
| test_format.test | 8 | 0.002800s | 0.002754s | 0.002656s | byte equality observed |
| test_non_char.test | 8 | 0.002775s | 0.002786s | 0.002658s | byte equality observed |
| test_skip.test | 8 | 0.002633s | 0.002640s | 0.002556s | byte equality observed |
| test_static.test | 8 | 0.002386s | 0.002419s | 0.002441s | byte equality observed |
| test_symbols.test | 7 | 0.002960s | 0.003213s | 0.002785s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
