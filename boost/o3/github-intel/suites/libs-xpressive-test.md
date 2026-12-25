# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 3.523234 | 23.244611 | 17.416452 | 0.014465 | 0.016924 | 0.012300 |
| regress_u.test | RUN | 3.688793 | 23.780054 | 17.465929 | 0.012188 | 0.017079 | 0.012517 |
| c_traits.test | RUN | 3.533949 | 22.805919 | 16.808016 | 0.010532 | 0.014229 | 0.010144 |
| c_traits_u.test | RUN | 3.711007 | 23.694980 | 17.303264 | 0.011520 | 0.015370 | 0.010864 |
| test1.test | RUN | 1.292104 | 5.868022 | 5.255629 | 0.002690 | 0.002976 | 0.002867 |
| test2.test | RUN | 1.728789 | 8.436986 | 7.564077 | 0.002845 | 0.003080 | 0.002797 |
| test3.test | RUN | 1.731600 | 8.439150 | 7.691000 | 0.003081 | 0.003048 | 0.002932 |
| test4.test | RUN | 1.502702 | 6.854775 | 6.230081 | 0.002871 | 0.002993 | 0.002968 |
| test5.test | RUN | 1.609563 | 7.466333 | 6.789728 | 0.002724 | 0.003128 | 0.002911 |
| test6.test | RUN | 1.438269 | 6.366447 | 5.766096 | 0.002997 | 0.002968 | 0.002871 |
| test7.test | RUN | 1.394626 | 6.489967 | 5.817905 | 0.002660 | 0.002926 | 0.003003 |
| test8.test | RUN | 1.380289 | 6.202101 | 5.572897 | 0.002800 | 0.003080 | 0.002787 |
| test9.test | RUN | 1.508509 | 6.800024 | 6.258649 | 0.002807 | 0.003000 | 0.002780 |
| test10.test | RUN | 1.482290 | 6.493744 | 5.905502 | 0.002874 | 0.002849 | 0.002659 |
| test11.test | RUN | 1.400718 | 6.212035 | 5.809753 | 0.002968 | 0.002901 | 0.002801 |
| test1u.test | RUN | 1.321885 | 5.835959 | 5.007415 | 0.002648 | 0.003047 | 0.002874 |
| test2u.test | RUN | 1.760557 | 8.714586 | 7.787349 | 0.002933 | 0.003181 | 0.002695 |
| test3u.test | RUN | 1.786667 | 8.942336 | 7.951725 | 0.003057 | 0.003108 | 0.002731 |
| test4u.test | RUN | 1.562110 | 6.892422 | 6.322035 | 0.002944 | 0.002989 | 0.002874 |
| test5u.test | RUN | 1.632010 | 7.645886 | 7.087935 | 0.003097 | 0.003168 | 0.002910 |
| test6u.test | RUN | 1.472652 | 6.416635 | 5.996550 | 0.003027 | 0.002978 | 0.002837 |
| test7u.test | RUN | 1.438424 | 6.670091 | 6.080591 | 0.002926 | 0.003115 | 0.002774 |
| test8u.test | RUN | 1.381576 | 6.228724 | 5.665155 | 0.003004 | 0.002965 | 0.002867 |
| test9u.test | RUN | 1.496874 | 6.748802 | 6.369192 | 0.002952 | 0.003047 | 0.002948 |
| test10u.test | RUN | 1.481777 | 6.372159 | 5.875884 | 0.002885 | 0.003105 | 0.002798 |
| test11u.test | RUN | 1.469473 | 6.372569 | 6.105508 | 0.003097 | 0.003088 | 0.002837 |
| misc1.test | RUN | 2.700872 | 16.039492 | 13.063736 | 0.003726 | 0.003712 | 0.003601 |
| misc2.test | RUN | 2.640557 | 15.160061 | 12.530918 | 0.003276 | 0.003384 | 0.003238 |
| test_format.test | RUN | 2.787909 | 18.832881 | 14.281105 | 0.003059 | 0.003097 | 0.003132 |
| test_cycles.test | RUN | 1.263481 | 5.733411 | 4.713160 | 0.002970 | 0.003025 | 0.002980 |
| test_non_char.test | RUN | 2.290969 | 13.065928 | 10.722368 | 0.003005 | 0.003134 | 0.002893 |
| test_static.test | RUN | 1.137563 | 5.218057 | 4.238506 | 0.002948 | 0.002676 | 0.002759 |
| test_actions.test | RUN | 2.736114 | 15.609671 | 13.232797 | 0.003619 | 0.003852 | 0.003706 |
| test_assert.test | RUN | 1.591922 | 6.815074 | 6.100213 | 0.003140 | 0.003115 | 0.003023 |
| test_assert_with_placeholder.test | RUN | 1.504845 | 6.224841 | 5.543771 | 0.002908 | 0.002856 | 0.002754 |
| test_symbols.test | RUN | 2.922996 | 15.221460 | 14.950538 | 0.003829 | 0.003832 | 0.003810 |
| test_dynamic.test | RUN | 1.870308 | 10.418109 | 8.505463 | 0.002903 | 0.002946 | 0.002775 |
| test_dynamic_grammar.test | RUN | 1.971385 | 11.073179 | 8.771677 | 0.003131 | 0.003118 | 0.003003 |
| test_skip.test | RUN | 2.261107 | 11.170472 | 10.243821 | 0.002846 | 0.003041 | 0.002924 |
| multiple_defs.test | LINK | 3.727474 | 20.257040 | 16.892599 | — | — | — |
| test_basic_regex.test | COMPILE | 0.781505 | 1.695355 | 2.299838 | — | — | — |
| test_match_results.test | COMPILE | 0.541732 | 1.157923 | 1.521851 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.528600 | 1.148484 | 1.531928 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.815148 | 1.789052 | 2.302991 | — | — | — |
| test_regex_constants.test | COMPILE | 0.041742 | 0.074342 | 0.075413 | — | — | — |
| test_regex_error.test | COMPILE | 0.288875 | 0.610527 | 0.823123 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.522327 | 1.127728 | 1.499618 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.790206 | 1.795393 | 1.919880 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.530645 | 1.155392 | 1.278376 | — | — | — |
| test_regex_traits.test | COMPILE | 0.307825 | 0.608001 | 0.802480 | — | — | — |
| test_sub_match.test | COMPILE | 0.249153 | 0.483878 | 0.538964 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.103× | 1.107×, 1.099× | 1.012× |
| clang | 0.941× | 0.938×, 0.943× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.009290s | 0.013126s | 0.008933s | byte equality observed |
| c_traits_u.test | 2 | 0.010298s | 0.013761s | 0.009431s | byte equality observed |
| misc1.test | 8 | 0.002641s | 0.002495s | 0.002591s | byte equality observed |
| misc2.test | 10 | 0.002374s | 0.002215s | 0.002242s | byte equality observed |
| regress.test | 2 | 0.012585s | 0.015333s | 0.010778s | byte equality observed |
| regress_u.test | 2 | 0.013071s | 0.015588s | 0.011105s | byte equality observed |
| test1.test | 9 | 0.002138s | 0.002086s | 0.002090s | byte equality observed |
| test10.test | 10 | 0.002091s | 0.002060s | 0.002040s | byte equality observed |
| test10u.test | 10 | 0.002067s | 0.002034s | 0.002024s | byte equality observed |
| test11.test | 10 | 0.002046s | 0.002049s | 0.002084s | byte equality observed |
| test11u.test | 10 | 0.002061s | 0.002096s | 0.002025s | byte equality observed |
| test1u.test | 10 | 0.002094s | 0.002131s | 0.002045s | byte equality observed |
| test2.test | 10 | 0.002141s | 0.002167s | 0.002057s | byte equality observed |
| test2u.test | 10 | 0.002137s | 0.002231s | 0.002107s | byte equality observed |
| test3.test | 10 | 0.002150s | 0.002195s | 0.002026s | byte equality observed |
| test3u.test | 10 | 0.002126s | 0.002189s | 0.002114s | byte equality observed |
| test4.test | 10 | 0.002131s | 0.002105s | 0.001999s | byte equality observed |
| test4u.test | 10 | 0.002114s | 0.002105s | 0.002055s | byte equality observed |
| test5.test | 10 | 0.002125s | 0.002150s | 0.002013s | byte equality observed |
| test5u.test | 10 | 0.002114s | 0.002174s | 0.002063s | byte equality observed |
| test6.test | 10 | 0.002074s | 0.002116s | 0.002007s | byte equality observed |
| test6u.test | 10 | 0.002089s | 0.002069s | 0.002015s | byte equality observed |
| test7.test | 10 | 0.002120s | 0.002122s | 0.001948s | byte equality observed |
| test7u.test | 10 | 0.002060s | 0.002111s | 0.001991s | byte equality observed |
| test8.test | 10 | 0.002066s | 0.002082s | 0.001996s | byte equality observed |
| test8u.test | 10 | 0.002081s | 0.002091s | 0.002041s | byte equality observed |
| test9.test | 10 | 0.002077s | 0.002072s | 0.002059s | byte equality observed |
| test9u.test | 10 | 0.002126s | 0.002040s | 0.002073s | byte equality observed |
| test_actions.test | 8 | 0.002566s | 0.002589s | 0.002476s | byte equality observed |
| test_assert.test | 10 | 0.002170s | 0.002134s | 0.002061s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.002040s | 0.002050s | 0.001987s | byte equality observed |
| test_cycles.test | 10 | 0.002128s | 0.002073s | 0.002021s | byte equality observed |
| test_dynamic.test | 10 | 0.002090s | 0.002037s | 0.002003s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.002211s | 0.002226s | 0.002152s | byte equality observed |
| test_format.test | 10 | 0.002202s | 0.002189s | 0.002117s | byte equality observed |
| test_non_char.test | 10 | 0.002140s | 0.002108s | 0.002046s | byte equality observed |
| test_skip.test | 10 | 0.002078s | 0.001949s | 0.001936s | byte equality observed |
| test_static.test | 9 | 0.001941s | 0.001938s | 0.001834s | byte equality observed |
| test_symbols.test | 9 | 0.002125s | 0.002278s | 0.002138s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
