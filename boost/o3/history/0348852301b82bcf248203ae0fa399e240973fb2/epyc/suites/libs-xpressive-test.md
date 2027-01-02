# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.327045 | 14.437235 | 11.095811 | 0.009073 | 0.010474 | 0.007781 |
| regress_u.test | RUN | 2.469977 | 14.742997 | 11.264130 | 0.008433 | 0.010705 | 0.007815 |
| c_traits.test | RUN | 2.264741 | 14.220596 | 10.845829 | 0.006688 | 0.009048 | 0.006726 |
| c_traits_u.test | RUN | 2.484391 | 14.501989 | 11.079033 | 0.007549 | 0.009653 | 0.007203 |
| test1.test | RUN | 0.838509 | 3.639756 | 3.119096 | 0.002777 | 0.002864 | 0.002888 |
| test2.test | RUN | 1.121050 | 5.120067 | 4.613335 | 0.002744 | 0.003036 | 0.002886 |
| test3.test | RUN | 1.136263 | 5.184958 | 4.737264 | 0.002784 | 0.002997 | 0.002903 |
| test4.test | RUN | 0.974129 | 4.250317 | 3.771962 | 0.002853 | 0.002853 | 0.002819 |
| test5.test | RUN | 1.044127 | 4.533160 | 4.206967 | 0.002569 | 0.002305 | 0.002907 |
| test6.test | RUN | 0.923991 | 3.894653 | 3.520653 | 0.002826 | 0.002573 | 0.002910 |
| test7.test | RUN | 0.889677 | 3.982567 | 3.462884 | 0.002544 | 0.002952 | 0.002855 |
| test8.test | RUN | 0.897356 | 3.837727 | 3.392051 | 0.002888 | 0.002969 | 0.002979 |
| test9.test | RUN | 0.954782 | 4.218782 | 3.909681 | 0.002876 | 0.002859 | 0.002734 |
| test10.test | RUN | 0.930445 | 3.973570 | 3.560616 | 0.002869 | 0.003102 | 0.002837 |
| test11.test | RUN | 0.905132 | 3.801070 | 3.531361 | 0.002432 | 0.002939 | 0.002734 |
| test1u.test | RUN | 0.827578 | 3.630336 | 3.021817 | 0.002593 | 0.002916 | 0.002756 |
| test2u.test | RUN | 1.133738 | 5.216060 | 4.733180 | 0.002996 | 0.003041 | 0.002913 |
| test3u.test | RUN | 1.160812 | 5.419041 | 4.928207 | 0.002900 | 0.002963 | 0.002691 |
| test4u.test | RUN | 0.962024 | 4.221483 | 3.699020 | 0.002976 | 0.002963 | 0.002864 |
| test5u.test | RUN | 1.050004 | 4.569133 | 4.222838 | 0.003130 | 0.003035 | 0.002845 |
| test6u.test | RUN | 0.956430 | 3.985012 | 3.624100 | 0.002870 | 0.003112 | 0.002724 |
| test7u.test | RUN | 0.908812 | 4.164578 | 3.627799 | 0.002966 | 0.002964 | 0.002649 |
| test8u.test | RUN | 0.865718 | 3.810771 | 3.334210 | 0.002621 | 0.003004 | 0.002746 |
| test9u.test | RUN | 0.963065 | 4.184793 | 3.803611 | 0.002784 | 0.003024 | 0.002753 |
| test10u.test | RUN | 0.946243 | 3.952993 | 3.385006 | 0.002850 | 0.002895 | 0.002859 |
| test11u.test | RUN | 0.968164 | 4.011154 | 3.575063 | 0.002836 | 0.002954 | 0.002564 |
| misc1.test | RUN | 1.716254 | 9.817904 | 8.061702 | 0.003859 | 0.003749 | 0.003788 |
| misc2.test | RUN | 1.750429 | 9.407505 | 7.942473 | 0.003282 | 0.003564 | 0.003281 |
| test_format.test | RUN | 1.860092 | 11.601803 | 9.072932 | 0.002926 | 0.002959 | 0.002905 |
| test_cycles.test | RUN | 0.830221 | 3.456974 | 2.884697 | 0.002596 | 0.002849 | 0.002766 |
| test_non_char.test | RUN | 1.468030 | 8.258956 | 6.674987 | 0.003214 | 0.003044 | 0.002997 |
| test_static.test | RUN | 0.734567 | 3.193566 | 2.557447 | 0.002932 | 0.002796 | 0.002881 |
| test_actions.test | RUN | 1.796542 | 9.923026 | 8.338945 | 0.003661 | 0.004158 | 0.004003 |
| test_assert.test | RUN | 1.011701 | 4.118487 | 3.646683 | 0.002680 | 0.003169 | 0.003141 |
| test_assert_with_placeholder.test | RUN | 1.003542 | 3.930939 | 3.360379 | 0.002952 | 0.002915 | 0.002734 |
| test_symbols.test | RUN | 1.874171 | 9.813986 | 9.298565 | 0.004080 | 0.003826 | 0.004093 |
| test_dynamic.test | RUN | 1.211983 | 6.545059 | 5.389925 | 0.003159 | 0.002763 | 0.002961 |
| test_dynamic_grammar.test | RUN | 1.265553 | 7.020353 | 5.539507 | 0.003065 | 0.003221 | 0.003008 |
| test_skip.test | RUN | 1.507390 | 7.145509 | 6.420226 | 0.002844 | 0.003013 | 0.003032 |
| multiple_defs.test | LINK | 2.547746 | 12.714851 | 10.729401 | — | — | — |
| test_basic_regex.test | COMPILE | 0.523210 | 1.034040 | 1.353404 | — | — | — |
| test_match_results.test | COMPILE | 0.348905 | 0.702595 | 0.907189 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.339133 | 0.716058 | 0.911435 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.520893 | 1.134721 | 1.324168 | — | — | — |
| test_regex_constants.test | COMPILE | 0.029994 | 0.051237 | 0.052192 | — | — | — |
| test_regex_error.test | COMPILE | 0.195607 | 0.376207 | 0.469735 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.340451 | 0.684267 | 0.839084 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.505381 | 1.150475 | 1.156649 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.328833 | 0.688375 | 0.854638 | — | — | — |
| test_regex_traits.test | COMPILE | 0.202706 | 0.370004 | 0.461850 | — | — | — |
| test_sub_match.test | COMPILE | 0.177870 | 0.239308 | 0.359090 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.108× | 1.124×, 1.092× | 0.984× |
| clang | 0.995× | 0.976×, 1.013× | 1.026× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.005930s | 0.008409s | 0.006175s | byte equality observed |
| c_traits_u.test | 3 | 0.006566s | 0.008251s | 0.006469s | byte equality observed |
| misc1.test | 9 | 0.002499s | 0.002487s | 0.002608s | byte equality observed |
| misc2.test | 10 | 0.002211s | 0.002186s | 0.002390s | byte equality observed |
| regress.test | 3 | 0.007719s | 0.009663s | 0.007012s | byte equality observed |
| regress_u.test | 3 | 0.007548s | 0.009786s | 0.006839s | byte equality observed |
| test1.test | 10 | 0.001910s | 0.001902s | 0.002075s | byte equality observed |
| test10.test | 10 | 0.001858s | 0.001889s | 0.002019s | byte equality observed |
| test10u.test | 10 | 0.001858s | 0.001870s | 0.001953s | byte equality observed |
| test11.test | 10 | 0.001877s | 0.001870s | 0.001962s | byte equality observed |
| test11u.test | 10 | 0.001876s | 0.001919s | 0.001994s | byte equality observed |
| test1u.test | 10 | 0.001875s | 0.001902s | 0.001965s | byte equality observed |
| test2.test | 10 | 0.001949s | 0.001907s | 0.001967s | byte equality observed |
| test2u.test | 10 | 0.001930s | 0.001944s | 0.002027s | byte equality observed |
| test3.test | 10 | 0.001922s | 0.001982s | 0.001999s | byte equality observed |
| test3u.test | 10 | 0.001928s | 0.001998s | 0.002035s | byte equality observed |
| test4.test | 10 | 0.001932s | 0.001898s | 0.001979s | byte equality observed |
| test4u.test | 10 | 0.001889s | 0.001880s | 0.001940s | byte equality observed |
| test5.test | 10 | 0.001904s | 0.001939s | 0.001922s | byte equality observed |
| test5u.test | 10 | 0.001913s | 0.001916s | 0.001942s | byte equality observed |
| test6.test | 10 | 0.001853s | 0.001858s | 0.001898s | byte equality observed |
| test6u.test | 10 | 0.001918s | 0.001922s | 0.001931s | byte equality observed |
| test7.test | 10 | 0.001880s | 0.001988s | 0.001935s | byte equality observed |
| test7u.test | 10 | 0.001870s | 0.001958s | 0.001901s | byte equality observed |
| test8.test | 10 | 0.001877s | 0.001905s | 0.001903s | byte equality observed |
| test8u.test | 8 | 0.001866s | 0.001896s | 0.001956s | byte equality observed |
| test9.test | 10 | 0.001931s | 0.001968s | 0.002008s | byte equality observed |
| test9u.test | 10 | 0.001875s | 0.001903s | 0.002018s | byte equality observed |
| test_actions.test | 9 | 0.002427s | 0.002506s | 0.002557s | byte equality observed |
| test_assert.test | 10 | 0.001974s | 0.002027s | 0.002076s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001833s | 0.001847s | 0.001895s | byte equality observed |
| test_cycles.test | 10 | 0.001886s | 0.001866s | 0.001918s | byte equality observed |
| test_dynamic.test | 10 | 0.001884s | 0.001874s | 0.001982s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.002017s | 0.001980s | 0.002125s | byte equality observed |
| test_format.test | 10 | 0.001971s | 0.001982s | 0.002021s | byte equality observed |
| test_non_char.test | 10 | 0.001933s | 0.001887s | 0.001969s | byte equality observed |
| test_skip.test | 10 | 0.001821s | 0.001884s | 0.001888s | byte equality observed |
| test_static.test | 10 | 0.001815s | 0.001767s | 0.001788s | byte equality observed |
| test_symbols.test | 8 | 0.002227s | 0.002164s | 0.002352s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
