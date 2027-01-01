# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.449249 | 14.744547 | 11.860043 | 0.009400 | 0.010755 | 0.008227 |
| regress_u.test | RUN | 2.645202 | 14.983158 | 11.872583 | 0.009064 | 0.010324 | 0.008584 |
| c_traits.test | RUN | 2.420675 | 14.288633 | 11.266816 | 0.007176 | 0.009093 | 0.007079 |
| c_traits_u.test | RUN | 2.618507 | 14.803183 | 11.822660 | 0.007765 | 0.009925 | 0.007602 |
| test1.test | RUN | 0.890877 | 3.676043 | 3.424950 | 0.003041 | 0.003064 | 0.002897 |
| test2.test | RUN | 1.166524 | 5.056139 | 4.874239 | 0.002999 | 0.002998 | 0.002812 |
| test3.test | RUN | 1.159365 | 5.227630 | 5.258173 | 0.002566 | 0.003080 | 0.003146 |
| test4.test | RUN | 0.988536 | 4.283190 | 4.258880 | 0.002751 | 0.002974 | 0.003162 |
| test5.test | RUN | 1.052725 | 4.600144 | 4.600697 | 0.002819 | 0.002763 | 0.002739 |
| test6.test | RUN | 0.927547 | 3.935280 | 3.920248 | 0.002776 | 0.002782 | 0.002930 |
| test7.test | RUN | 0.927208 | 3.970544 | 3.863246 | 0.002420 | 0.002914 | 0.002811 |
| test8.test | RUN | 0.911501 | 3.854741 | 3.688116 | 0.002799 | 0.002832 | 0.003095 |
| test9.test | RUN | 0.975953 | 4.185261 | 4.127553 | 0.002958 | 0.002834 | 0.003278 |
| test10.test | RUN | 0.961625 | 3.928236 | 3.792169 | 0.002663 | 0.002989 | 0.003303 |
| test11.test | RUN | 0.948428 | 3.805265 | 3.836611 | 0.002760 | 0.002834 | 0.003038 |
| test1u.test | RUN | 0.865953 | 3.604643 | 3.336181 | 0.003058 | 0.002847 | 0.003203 |
| test2u.test | RUN | 1.182173 | 5.179730 | 5.062824 | 0.003135 | 0.002948 | 0.002799 |
| test3u.test | RUN | 1.203641 | 5.360278 | 5.192135 | 0.002717 | 0.002826 | 0.002966 |
| test4u.test | RUN | 1.031315 | 4.163765 | 3.987282 | 0.003061 | 0.002879 | 0.003097 |
| test5u.test | RUN | 1.082080 | 4.644518 | 4.567112 | 0.002846 | 0.003036 | 0.003087 |
| test6u.test | RUN | 0.985055 | 3.937092 | 3.798692 | 0.002936 | 0.002999 | 0.003175 |
| test7u.test | RUN | 0.958780 | 4.132128 | 3.950758 | 0.003208 | 0.003004 | 0.003012 |
| test8u.test | RUN | 0.924294 | 3.813489 | 3.567360 | 0.002881 | 0.003044 | 0.002983 |
| test9u.test | RUN | 1.008053 | 4.193613 | 4.071232 | 0.002855 | 0.003066 | 0.002912 |
| test10u.test | RUN | 1.009469 | 3.909008 | 3.731818 | 0.003030 | 0.002960 | 0.002931 |
| test11u.test | RUN | 1.003655 | 3.984461 | 3.946054 | 0.003141 | 0.002984 | 0.003045 |
| misc1.test | RUN | 1.814787 | 9.998232 | 8.519849 | 0.004024 | 0.003746 | 0.003896 |
| misc2.test | RUN | 1.836515 | 9.425643 | 8.284869 | 0.003130 | 0.003368 | 0.003327 |
| test_format.test | RUN | 1.934373 | 11.755006 | 9.236532 | 0.003140 | 0.002853 | 0.003075 |
| test_cycles.test | RUN | 0.872349 | 3.472020 | 3.045687 | 0.002960 | 0.002851 | 0.002861 |
| test_non_char.test | RUN | 1.564202 | 8.199471 | 6.943003 | 0.003191 | 0.002995 | 0.003254 |
| test_static.test | RUN | 0.783443 | 3.212250 | 2.584824 | 0.003169 | 0.002856 | 0.002838 |
| test_actions.test | RUN | 1.911238 | 9.566886 | 8.625136 | 0.004989 | 0.004114 | 0.003931 |
| test_assert.test | RUN | 1.105399 | 4.088864 | 3.884118 | 0.003204 | 0.003097 | 0.003224 |
| test_assert_with_placeholder.test | RUN | 1.049810 | 3.741297 | 3.644835 | 0.003062 | 0.002885 | 0.003221 |
| test_symbols.test | RUN | 1.991654 | 9.280621 | 10.036784 | 0.004315 | 0.003868 | 0.004419 |
| test_dynamic.test | RUN | 1.301409 | 6.379096 | 5.816785 | 0.003187 | 0.002799 | 0.003013 |
| test_dynamic_grammar.test | RUN | 1.359892 | 6.847326 | 5.983651 | 0.003083 | 0.003132 | 0.003202 |
| test_skip.test | RUN | 1.537444 | 6.888716 | 6.957700 | 0.003094 | 0.003002 | 0.002888 |
| multiple_defs.test | LINK | 2.535139 | 12.326681 | 11.729771 | — | — | — |
| test_basic_regex.test | COMPILE | 0.532852 | 0.976021 | 1.380222 | — | — | — |
| test_match_results.test | COMPILE | 0.374639 | 0.672196 | 0.923403 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.370497 | 0.683978 | 0.925892 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.512780 | 1.127261 | 1.386264 | — | — | — |
| test_regex_constants.test | COMPILE | 0.031652 | 0.049466 | 0.057643 | — | — | — |
| test_regex_error.test | COMPILE | 0.203257 | 0.365992 | 0.518493 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.353201 | 0.675679 | 0.910514 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.520491 | 1.117637 | 1.275373 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.351820 | 0.678227 | 0.773784 | — | — | — |
| test_regex_traits.test | COMPILE | 0.221598 | 0.365612 | 0.492877 | — | — | — |
| test_sub_match.test | COMPILE | 0.153843 | 0.297147 | 0.372274 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.104×† | 1.074×, 1.135× | 0.957× |
| clang | 0.986×† | 1.019×, 0.954× | 0.974× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.005897s | 0.008766s | 0.005563s | byte equality observed |
| c_traits_u.test | 3 | 0.006469s | 0.009246s | 0.005786s | byte equality observed |
| misc1.test | 8 | 0.002384s | 0.002592s | 0.002308s | byte equality observed |
| misc2.test | 10 | 0.002155s | 0.002320s | 0.002039s | byte equality observed |
| regress.test | 3 | 0.007405s | 0.009783s | 0.006428s | byte equality observed |
| regress_u.test | 3 | 0.007621s | 0.009944s | 0.006770s | byte equality observed |
| test1.test | 10 | 0.001907s | 0.002021s | 0.001738s | byte equality observed |
| test10.test | 10 | 0.001871s | 0.001965s | 0.001745s | byte equality observed |
| test10u.test | 10 | 0.001842s | 0.001971s | 0.001758s | byte equality observed |
| test11.test | 10 | 0.001824s | 0.001951s | 0.001731s | byte equality observed |
| test11u.test | 10 | 0.001811s | 0.001980s | 0.001734s | byte equality observed |
| test1u.test | 10 | 0.001852s | 0.001998s | 0.001786s | byte equality observed |
| test2.test | 10 | 0.001893s | 0.002054s | 0.001800s | byte equality observed |
| test2u.test | 10 | 0.001878s | 0.002017s | 0.001816s | byte equality observed |
| test3.test | 10 | 0.001877s | 0.001977s | 0.001784s | byte equality observed |
| test3u.test | 10 | 0.001893s | 0.002089s | 0.001827s | byte equality observed |
| test4.test | 10 | 0.001856s | 0.001967s | 0.001790s | byte equality observed |
| test4u.test | 10 | 0.001879s | 0.001993s | 0.001798s | byte equality observed |
| test5.test | 10 | 0.001864s | 0.001972s | 0.001793s | byte equality observed |
| test5u.test | 10 | 0.001891s | 0.002045s | 0.001826s | byte equality observed |
| test6.test | 10 | 0.001880s | 0.001958s | 0.001782s | byte equality observed |
| test6u.test | 10 | 0.001852s | 0.001989s | 0.001798s | byte equality observed |
| test7.test | 10 | 0.001848s | 0.001993s | 0.001784s | byte equality observed |
| test7u.test | 10 | 0.001848s | 0.001982s | 0.001785s | byte equality observed |
| test8.test | 10 | 0.001852s | 0.001981s | 0.001735s | byte equality observed |
| test8u.test | 10 | 0.001878s | 0.001998s | 0.001783s | byte equality observed |
| test9.test | 10 | 0.001846s | 0.001979s | 0.001768s | byte equality observed |
| test9u.test | 10 | 0.001865s | 0.002013s | 0.001766s | byte equality observed |
| test_actions.test | 9 | 0.002415s | 0.002567s | 0.002313s | byte equality observed |
| test_assert.test | 10 | 0.001991s | 0.002101s | 0.001876s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001832s | 0.001911s | 0.001752s | byte equality observed |
| test_cycles.test | 10 | 0.001855s | 0.001948s | 0.001776s | byte equality observed |
| test_dynamic.test | 10 | 0.001877s | 0.001929s | 0.001783s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.001990s | 0.002076s | 0.001918s | byte equality observed |
| test_format.test | 10 | 0.001942s | 0.002075s | 0.001875s | byte equality observed |
| test_non_char.test | 10 | 0.001934s | 0.002026s | 0.001827s | byte equality observed |
| test_skip.test | 10 | 0.001838s | 0.001880s | 0.001753s | byte equality observed |
| test_static.test | 10 | 0.001703s | 0.001888s | 0.001672s | byte equality observed |
| test_symbols.test | 9 | 0.002226s | 0.002411s | 0.002074s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
