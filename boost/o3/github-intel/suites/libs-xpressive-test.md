# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.440428 | 16.524513 | 12.044528 | 0.008679 | 0.010302 | 0.007818 |
| regress_u.test | RUN | 2.603121 | 16.682582 | 12.146352 | 0.008924 | 0.010338 | 0.007962 |
| c_traits.test | RUN | 2.447849 | 16.113178 | 11.715110 | 0.007029 | 0.008570 | 0.006750 |
| c_traits_u.test | RUN | 2.624887 | 16.783803 | 12.062764 | 0.007612 | 0.009435 | 0.007198 |
| test1.test | RUN | 0.866762 | 4.006112 | 3.489698 | 0.001640 | 0.002075 | 0.001871 |
| test2.test | RUN | 1.173030 | 5.741622 | 5.037851 | 0.001737 | 0.002143 | 0.002084 |
| test3.test | RUN | 1.159601 | 5.853879 | 5.164534 | 0.001928 | 0.002166 | 0.001921 |
| test4.test | RUN | 1.029242 | 4.737941 | 4.216245 | 0.001746 | 0.002007 | 0.001891 |
| test5.test | RUN | 1.083623 | 5.130435 | 4.516275 | 0.002067 | 0.002006 | 0.002068 |
| test6.test | RUN | 0.975675 | 4.238175 | 3.835309 | 0.001868 | 0.002051 | 0.001796 |
| test7.test | RUN | 0.943971 | 4.452994 | 3.865618 | 0.001869 | 0.001968 | 0.001938 |
| test8.test | RUN | 0.937306 | 4.271956 | 3.728749 | 0.001829 | 0.002105 | 0.001927 |
| test9.test | RUN | 1.019782 | 4.626240 | 4.138360 | 0.001948 | 0.002031 | 0.001844 |
| test10.test | RUN | 0.993703 | 4.362130 | 3.822128 | 0.001903 | 0.001987 | 0.002054 |
| test11.test | RUN | 0.953762 | 4.214676 | 3.828067 | 0.002061 | 0.002041 | 0.002000 |
| test1u.test | RUN | 0.869450 | 4.018590 | 3.336646 | 0.002168 | 0.002110 | 0.001835 |
| test2u.test | RUN | 1.179038 | 5.970171 | 5.116465 | 0.002059 | 0.002147 | 0.002182 |
| test3u.test | RUN | 1.196965 | 6.113137 | 5.291149 | 0.002062 | 0.002121 | 0.002110 |
| test4u.test | RUN | 1.025933 | 4.701784 | 4.127849 | 0.002049 | 0.002186 | 0.001842 |
| test5u.test | RUN | 1.090088 | 5.241111 | 4.611052 | 0.002116 | 0.002185 | 0.001973 |
| test6u.test | RUN | 0.988576 | 4.389394 | 3.848489 | 0.002008 | 0.002020 | 0.002073 |
| test7u.test | RUN | 0.964455 | 4.575411 | 3.958747 | 0.002420 | 0.002084 | 0.001906 |
| test8u.test | RUN | 0.932715 | 4.205747 | 3.694364 | 0.002071 | 0.002238 | 0.001931 |
| test9u.test | RUN | 1.012876 | 4.557126 | 4.208039 | 0.002052 | 0.001985 | 0.001918 |
| test10u.test | RUN | 0.995874 | 4.339677 | 3.837434 | 0.002045 | 0.002032 | 0.001893 |
| test11u.test | RUN | 1.002102 | 4.352300 | 4.027505 | 0.002018 | 0.002051 | 0.002005 |
| misc1.test | RUN | 1.840335 | 11.180778 | 8.778883 | 0.002597 | 0.002607 | 0.002439 |
| misc2.test | RUN | 1.863103 | 10.676521 | 8.543887 | 0.002403 | 0.002132 | 0.002289 |
| test_format.test | RUN | 1.979556 | 13.165018 | 9.840989 | 0.002070 | 0.002112 | 0.001982 |
| test_cycles.test | RUN | 0.831390 | 3.886971 | 3.120636 | 0.001952 | 0.002120 | 0.001897 |
| test_non_char.test | RUN | 1.624664 | 9.136430 | 7.425938 | 0.002397 | 0.002029 | 0.001965 |
| test_static.test | RUN | 0.767077 | 3.527996 | 2.746349 | 0.002273 | 0.001981 | 0.001863 |
| test_actions.test | RUN | 1.958967 | 10.723341 | 8.918557 | 0.002599 | 0.002462 | 0.002623 |
| test_assert.test | RUN | 1.095308 | 4.558064 | 4.130668 | 0.002219 | 0.002167 | 0.002080 |
| test_assert_with_placeholder.test | RUN | 1.019245 | 4.127775 | 3.661593 | 0.002121 | 0.002142 | 0.001858 |
| test_symbols.test | RUN | 2.012904 | 10.510235 | 10.011446 | 0.002721 | 0.002523 | 0.002473 |
| test_dynamic.test | RUN | 1.284458 | 7.284542 | 5.921682 | 0.002100 | 0.002179 | 0.001953 |
| test_dynamic_grammar.test | RUN | 1.337313 | 7.658684 | 6.012876 | 0.002242 | 0.002102 | 0.001959 |
| test_skip.test | RUN | 1.539109 | 7.650615 | 6.946271 | 0.002149 | 0.002079 | 0.001872 |
| multiple_defs.test | LINK | 2.567420 | 14.160657 | 11.823472 | — | — | — |
| test_basic_regex.test | COMPILE | 0.513787 | 1.087062 | 1.471606 | — | — | — |
| test_match_results.test | COMPILE | 0.342780 | 0.733020 | 0.995632 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.342280 | 0.733056 | 0.994622 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.512263 | 1.186367 | 1.489345 | — | — | — |
| test_regex_constants.test | COMPILE | 0.027494 | 0.047348 | 0.051422 | — | — | — |
| test_regex_error.test | COMPILE | 0.191670 | 0.391096 | 0.525240 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.338849 | 0.735239 | 0.941660 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.500684 | 1.198082 | 1.233163 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.340401 | 0.739593 | 0.901602 | — | — | — |
| test_regex_traits.test | COMPILE | 0.198575 | 0.399039 | 0.495563 | — | — | — |
| test_sub_match.test | COMPILE | 0.160300 | 0.318119 | 0.303131 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.088× | 1.091×, 1.084× | 0.997× |
| clang | 0.972× | 0.971×, 0.974× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 4 | 0.004815s | 0.006366s | 0.004873s | byte equality observed |
| c_traits_u.test | 3 | 0.005223s | 0.006718s | 0.005023s | byte equality observed |
| misc1.test | 10 | 0.001498s | 0.001507s | 0.001459s | byte equality observed |
| misc2.test | 10 | 0.001393s | 0.001377s | 0.001327s | byte equality observed |
| regress.test | 3 | 0.005867s | 0.007157s | 0.005450s | byte equality observed |
| regress_u.test | 3 | 0.006086s | 0.007429s | 0.005798s | byte equality observed |
| test1.test | 10 | 0.001246s | 0.001291s | 0.001226s | byte equality observed |
| test10.test | 10 | 0.001277s | 0.001271s | 0.001248s | byte equality observed |
| test10u.test | 10 | 0.001247s | 0.001266s | 0.001213s | byte equality observed |
| test11.test | 10 | 0.001256s | 0.001249s | 0.001248s | byte equality observed |
| test11u.test | 10 | 0.001265s | 0.001270s | 0.001243s | byte equality observed |
| test1u.test | 10 | 0.001297s | 0.001273s | 0.001252s | byte equality observed |
| test2.test | 10 | 0.001307s | 0.001306s | 0.001291s | byte equality observed |
| test2u.test | 9 | 0.001300s | 0.001322s | 0.001286s | byte equality observed |
| test3.test | 10 | 0.001282s | 0.001319s | 0.001266s | byte equality observed |
| test3u.test | 10 | 0.001298s | 0.001305s | 0.001283s | byte equality observed |
| test4.test | 10 | 0.001261s | 0.001296s | 0.001268s | byte equality observed |
| test4u.test | 10 | 0.001285s | 0.001274s | 0.001260s | byte equality observed |
| test5.test | 10 | 0.001275s | 0.001316s | 0.001256s | byte equality observed |
| test5u.test | 10 | 0.001287s | 0.001295s | 0.001263s | byte equality observed |
| test6.test | 10 | 0.001288s | 0.001264s | 0.001243s | byte equality observed |
| test6u.test | 10 | 0.001265s | 0.001267s | 0.001238s | byte equality observed |
| test7.test | 10 | 0.001291s | 0.001279s | 0.001229s | byte equality observed |
| test7u.test | 10 | 0.001275s | 0.001251s | 0.001216s | byte equality observed |
| test8.test | 10 | 0.001263s | 0.001270s | 0.001261s | byte equality observed |
| test8u.test | 10 | 0.001251s | 0.001258s | 0.001260s | byte equality observed |
| test9.test | 10 | 0.001263s | 0.001293s | 0.001251s | byte equality observed |
| test9u.test | 9 | 0.001261s | 0.001273s | 0.001222s | byte equality observed |
| test_actions.test | 10 | 0.001501s | 0.001512s | 0.001441s | byte equality observed |
| test_assert.test | 10 | 0.001348s | 0.001323s | 0.001294s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001269s | 0.001277s | 0.001205s | byte equality observed |
| test_cycles.test | 10 | 0.001298s | 0.001278s | 0.001250s | byte equality observed |
| test_dynamic.test | 10 | 0.001296s | 0.001270s | 0.001239s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.001337s | 0.001315s | 0.001316s | byte equality observed |
| test_format.test | 10 | 0.001313s | 0.001317s | 0.001279s | byte equality observed |
| test_non_char.test | 10 | 0.001288s | 0.001302s | 0.001247s | byte equality observed |
| test_skip.test | 10 | 0.001254s | 0.001243s | 0.001236s | byte equality observed |
| test_static.test | 10 | 0.001214s | 0.001231s | 0.001216s | byte equality observed |
| test_symbols.test | 10 | 0.001459s | 0.001431s | 0.001414s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
