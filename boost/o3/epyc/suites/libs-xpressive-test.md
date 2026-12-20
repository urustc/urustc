# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 3.895233 | 24.529181 | 20.624265 | 0.015256 | 0.019468 | 0.013582 |
| regress_u.test | RUN | 3.998868 | 24.850643 | 20.582073 | 0.016042 | 0.018540 | 0.014187 |
| c_traits.test | RUN | 3.861518 | 23.757471 | 19.570744 | 0.010942 | 0.015551 | 0.010948 |
| c_traits_u.test | RUN | 4.026913 | 24.684681 | 20.295956 | 0.012599 | 0.018134 | 0.012280 |
| test1.test | RUN | 1.473647 | 6.411384 | 6.373090 | 0.003566 | 0.004022 | 0.004161 |
| test2.test | RUN | 1.965800 | 8.850247 | 8.941231 | 0.003987 | 0.004287 | 0.004235 |
| test3.test | RUN | 1.911148 | 8.995250 | 9.230500 | 0.003654 | 0.003991 | 0.003768 |
| test4.test | RUN | 1.724070 | 7.375308 | 7.729554 | 0.003662 | 0.003856 | 0.003620 |
| test5.test | RUN | 1.783020 | 7.988909 | 8.316583 | 0.003627 | 0.004099 | 0.004233 |
| test6.test | RUN | 1.642045 | 6.757949 | 7.029093 | 0.003481 | 0.003769 | 0.003925 |
| test7.test | RUN | 1.593998 | 6.873477 | 6.981089 | 0.003502 | 0.004385 | 0.004280 |
| test8.test | RUN | 1.560818 | 6.597543 | 6.814014 | 0.003525 | 0.003888 | 0.004071 |
| test9.test | RUN | 1.692788 | 7.209824 | 7.729736 | 0.003922 | 0.004196 | 0.003554 |
| test10.test | RUN | 1.664078 | 6.872646 | 7.148329 | 0.003828 | 0.004063 | 0.004013 |
| test11.test | RUN | 1.619175 | 6.535123 | 7.098418 | 0.003609 | 0.003767 | 0.004004 |
| test1u.test | RUN | 1.496010 | 6.169003 | 6.258642 | 0.003676 | 0.003890 | 0.004014 |
| test2u.test | RUN | 2.043255 | 9.278667 | 9.329775 | 0.004106 | 0.004298 | 0.004168 |
| test3u.test | RUN | 2.034849 | 9.537644 | 9.714988 | 0.003803 | 0.003935 | 0.003980 |
| test4u.test | RUN | 1.742822 | 7.245850 | 7.622826 | 0.003708 | 0.004039 | 0.004261 |
| test5u.test | RUN | 1.853758 | 7.999198 | 8.715796 | 0.003981 | 0.003826 | 0.003996 |
| test6u.test | RUN | 1.726518 | 6.744934 | 7.302169 | 0.003885 | 0.004249 | 0.003859 |
| test7u.test | RUN | 1.634838 | 7.042860 | 7.475385 | 0.003997 | 0.004153 | 0.003996 |
| test8u.test | RUN | 1.563225 | 6.554847 | 6.972855 | 0.004197 | 0.004247 | 0.004094 |
| test9u.test | RUN | 1.696662 | 7.140198 | 7.820816 | 0.004098 | 0.003844 | 0.003905 |
| test10u.test | RUN | 1.673831 | 6.805782 | 7.266970 | 0.003989 | 0.003750 | 0.003981 |
| test11u.test | RUN | 1.736991 | 6.741897 | 7.368047 | 0.004082 | 0.004161 | 0.004033 |
| misc1.test | RUN | 3.101613 | 17.013899 | 15.569084 | 0.004803 | 0.005369 | 0.005102 |
| misc2.test | RUN | 3.070955 | 15.970285 | 15.110580 | 0.004260 | 0.004931 | 0.004249 |
| test_format.test | RUN | 3.131689 | 19.736768 | 16.981798 | 0.004038 | 0.004112 | 0.003712 |
| test_cycles.test | RUN | 1.455399 | 6.099369 | 5.877155 | 0.003907 | 0.004062 | 0.004075 |
| test_non_char.test | RUN | 2.609943 | 13.724962 | 12.978190 | 0.004094 | 0.004373 | 0.004337 |
| test_static.test | RUN | 1.371711 | 5.599447 | 5.274594 | 0.004107 | 0.003501 | 0.003524 |
| test_actions.test | RUN | 3.166780 | 16.779161 | 16.130061 | 0.005277 | 0.005824 | 0.005618 |
| test_assert.test | RUN | 1.901914 | 7.330723 | 7.502526 | 0.003850 | 0.005025 | 0.004374 |
| test_assert_with_placeholder.test | RUN | 1.765050 | 6.599721 | 6.901511 | 0.003990 | 0.003853 | 0.004109 |
| test_symbols.test | RUN | 3.243545 | 16.519273 | 17.772722 | 0.005681 | 0.005845 | 0.005944 |
| test_dynamic.test | RUN | 2.144946 | 11.002969 | 10.418784 | 0.004051 | 0.003777 | 0.003700 |
| test_dynamic_grammar.test | RUN | 2.240118 | 11.531412 | 10.414763 | 0.004109 | 0.004066 | 0.004330 |
| test_skip.test | RUN | 2.547237 | 12.073874 | 12.310577 | 0.003925 | 0.003464 | 0.003549 |
| multiple_defs.test | LINK | 4.212923 | 21.516536 | 20.451208 | — | — | — |
| test_basic_regex.test | COMPILE | 0.905463 | 1.864446 | 2.926074 | — | — | — |
| test_match_results.test | COMPILE | 0.629171 | 1.246071 | 1.917454 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.627622 | 1.261679 | 2.003482 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.944654 | 1.972493 | 2.891542 | — | — | — |
| test_regex_constants.test | COMPILE | 0.047889 | 0.080398 | 0.099534 | — | — | — |
| test_regex_error.test | COMPILE | 0.367936 | 0.642989 | 1.075418 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.628783 | 1.268768 | 1.966146 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.918252 | 1.975530 | 2.651352 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.596068 | 1.266652 | 1.782843 | — | — | — |
| test_regex_traits.test | COMPILE | 0.373494 | 0.713381 | 1.115121 | — | — | — |
| test_sub_match.test | COMPILE | 0.288734 | 0.577903 | 0.680080 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.105× | 1.110×, 1.101× | 0.985× |
| clang | 0.942× | 0.940×, 0.944× | 1.010× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 2 | 0.010440s | 0.014907s | 0.009769s | byte equality observed |
| c_traits_u.test | 2 | 0.011738s | 0.015731s | 0.010456s | byte equality observed |
| misc1.test | 7 | 0.003625s | 0.003513s | 0.003350s | byte equality observed |
| misc2.test | 7 | 0.003166s | 0.003028s | 0.003029s | byte equality observed |
| regress.test | 2 | 0.013875s | 0.017416s | 0.011966s | byte equality observed |
| regress_u.test | 2 | 0.014801s | 0.017440s | 0.012320s | byte equality observed |
| test1.test | 8 | 0.002794s | 0.002806s | 0.002624s | byte equality observed |
| test10.test | 8 | 0.002732s | 0.002676s | 0.002695s | byte equality observed |
| test10u.test | 8 | 0.002655s | 0.002684s | 0.002657s | byte equality observed |
| test11.test | 8 | 0.002779s | 0.002772s | 0.002678s | byte equality observed |
| test11u.test | 8 | 0.002710s | 0.002718s | 0.002656s | byte equality observed |
| test1u.test | 8 | 0.002726s | 0.002795s | 0.002689s | byte equality observed |
| test2.test | 8 | 0.002805s | 0.002890s | 0.002746s | byte equality observed |
| test2u.test | 8 | 0.002822s | 0.002874s | 0.002812s | byte equality observed |
| test3.test | 8 | 0.002797s | 0.002786s | 0.002643s | byte equality observed |
| test3u.test | 8 | 0.002820s | 0.002855s | 0.002708s | byte equality observed |
| test4.test | 8 | 0.002725s | 0.002802s | 0.002675s | byte equality observed |
| test4u.test | 8 | 0.002807s | 0.002756s | 0.002740s | byte equality observed |
| test5.test | 8 | 0.002812s | 0.002825s | 0.002647s | byte equality observed |
| test5u.test | 8 | 0.002738s | 0.002809s | 0.002672s | byte equality observed |
| test6.test | 6 | 0.002721s | 0.002799s | 0.002706s | byte equality observed |
| test6u.test | 5 | 0.002801s | 0.002758s | 0.002708s | byte equality observed |
| test7.test | 8 | 0.002758s | 0.002742s | 0.002693s | byte equality observed |
| test7u.test | 7 | 0.002722s | 0.002728s | 0.002658s | byte equality observed |
| test8.test | 6 | 0.002718s | 0.002692s | 0.002603s | byte equality observed |
| test8u.test | 5 | 0.002751s | 0.002751s | 0.002758s | byte equality observed |
| test9.test | 8 | 0.002724s | 0.002731s | 0.002698s | byte equality observed |
| test9u.test | 8 | 0.002665s | 0.002807s | 0.002689s | byte equality observed |
| test_actions.test | 7 | 0.003641s | 0.003651s | 0.003587s | byte equality observed |
| test_assert.test | 8 | 0.002920s | 0.002935s | 0.002847s | byte equality observed |
| test_assert_with_placeholder.test | 9 | 0.002715s | 0.002746s | 0.002608s | byte equality observed |
| test_cycles.test | 8 | 0.002772s | 0.002697s | 0.002723s | byte equality observed |
| test_dynamic.test | 6 | 0.002758s | 0.002780s | 0.002688s | byte equality observed |
| test_dynamic_grammar.test | 6 | 0.002955s | 0.002894s | 0.002881s | byte equality observed |
| test_format.test | 8 | 0.002836s | 0.002893s | 0.002797s | byte equality observed |
| test_non_char.test | 8 | 0.002860s | 0.002835s | 0.002750s | byte equality observed |
| test_skip.test | 8 | 0.002721s | 0.002690s | 0.002633s | byte equality observed |
| test_static.test | 8 | 0.002644s | 0.002647s | 0.002567s | byte equality observed |
| test_symbols.test | 7 | 0.002797s | 0.002882s | 0.002819s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
