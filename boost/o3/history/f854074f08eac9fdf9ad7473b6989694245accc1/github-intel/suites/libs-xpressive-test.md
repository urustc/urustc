# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.586399 | 16.723455 | 12.167251 | 0.009090 | 0.010371 | 0.007940 |
| regress_u.test | RUN | 2.728068 | 17.448280 | 12.534986 | 0.008910 | 0.010991 | 0.008383 |
| c_traits.test | RUN | 2.644241 | 16.521692 | 11.772747 | 0.007310 | 0.009049 | 0.006769 |
| c_traits_u.test | RUN | 2.763310 | 17.227862 | 12.175514 | 0.007823 | 0.009785 | 0.007344 |
| test1.test | RUN | 0.909765 | 4.130140 | 3.592234 | 0.002333 | 0.002188 | 0.002029 |
| test2.test | RUN | 1.249923 | 5.950200 | 5.177418 | 0.002194 | 0.002160 | 0.001971 |
| test3.test | RUN | 1.244941 | 6.041767 | 5.253154 | 0.002703 | 0.002185 | 0.002073 |
| test4.test | RUN | 1.068707 | 4.932009 | 4.303742 | 0.002464 | 0.002239 | 0.002050 |
| test5.test | RUN | 1.157353 | 5.265780 | 4.640097 | 0.002412 | 0.002120 | 0.002091 |
| test6.test | RUN | 1.052592 | 4.416796 | 3.882220 | 0.002193 | 0.002362 | 0.002002 |
| test7.test | RUN | 1.023899 | 4.582048 | 3.971831 | 0.002454 | 0.002181 | 0.001925 |
| test8.test | RUN | 1.012630 | 4.365758 | 3.765628 | 0.002346 | 0.002235 | 0.002074 |
| test9.test | RUN | 1.101088 | 4.744314 | 4.315801 | 0.002154 | 0.002136 | 0.002051 |
| test10.test | RUN | 1.043033 | 4.481310 | 4.055593 | 0.001887 | 0.002235 | 0.002090 |
| test11.test | RUN | 1.013744 | 4.374914 | 4.005850 | 0.002154 | 0.002082 | 0.002032 |
| test1u.test | RUN | 0.914078 | 4.089144 | 3.417000 | 0.002087 | 0.002084 | 0.001991 |
| test2u.test | RUN | 1.291859 | 6.132595 | 5.353439 | 0.002436 | 0.002337 | 0.002033 |
| test3u.test | RUN | 1.279991 | 6.322146 | 5.511205 | 0.002219 | 0.002221 | 0.001994 |
| test4u.test | RUN | 1.096174 | 4.827806 | 4.217801 | 0.002435 | 0.002161 | 0.002092 |
| test5u.test | RUN | 1.176237 | 5.327009 | 4.716197 | 0.002369 | 0.002325 | 0.002046 |
| test6u.test | RUN | 1.067577 | 4.496133 | 3.998830 | 0.002199 | 0.002195 | 0.002150 |
| test7u.test | RUN | 1.020205 | 4.689664 | 4.094030 | 0.002218 | 0.002090 | 0.002018 |
| test8u.test | RUN | 0.971008 | 4.330710 | 3.771149 | 0.001805 | 0.002104 | 0.002012 |
| test9u.test | RUN | 1.051908 | 4.697673 | 4.295047 | 0.002242 | 0.002248 | 0.002068 |
| test10u.test | RUN | 1.044310 | 4.510469 | 3.959401 | 0.002216 | 0.002131 | 0.001932 |
| test11u.test | RUN | 1.045698 | 4.446494 | 4.106295 | 0.002340 | 0.002094 | 0.002071 |
| misc1.test | RUN | 1.976187 | 11.559063 | 8.954561 | 0.002587 | 0.002717 | 0.002380 |
| misc2.test | RUN | 1.925207 | 10.829121 | 8.662939 | 0.002481 | 0.002370 | 0.002089 |
| test_format.test | RUN | 2.050054 | 13.390975 | 10.127437 | 0.002206 | 0.002197 | 0.002139 |
| test_cycles.test | RUN | 0.869412 | 3.974876 | 3.170592 | 0.001934 | 0.002240 | 0.001932 |
| test_non_char.test | RUN | 1.638317 | 9.371209 | 7.527917 | 0.002192 | 0.002188 | 0.002059 |
| test_static.test | RUN | 0.797658 | 3.619195 | 2.789170 | 0.001979 | 0.002058 | 0.001978 |
| test_actions.test | RUN | 1.973482 | 11.132141 | 9.036947 | 0.002694 | 0.002753 | 0.002308 |
| test_assert.test | RUN | 1.118721 | 4.697695 | 4.175359 | 0.002606 | 0.002354 | 0.002053 |
| test_assert_with_placeholder.test | RUN | 1.036160 | 4.284942 | 3.820722 | 0.002076 | 0.002080 | 0.001850 |
| test_symbols.test | RUN | 2.068327 | 10.897479 | 10.329738 | 0.002737 | 0.002656 | 0.002451 |
| test_dynamic.test | RUN | 1.360116 | 7.406696 | 5.892130 | 0.002082 | 0.002216 | 0.002103 |
| test_dynamic_grammar.test | RUN | 1.395285 | 7.810741 | 6.074947 | 0.002305 | 0.002356 | 0.002169 |
| test_skip.test | RUN | 1.590513 | 7.975583 | 7.068254 | 0.001884 | 0.002073 | 0.001963 |
| multiple_defs.test | LINK | 2.634530 | 14.216153 | 11.757298 | — | — | — |
| test_basic_regex.test | COMPILE | 0.523229 | 1.101178 | 1.462838 | — | — | — |
| test_match_results.test | COMPILE | 0.345117 | 0.763209 | 0.977512 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.347577 | 0.757585 | 0.965945 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.525954 | 1.221831 | 1.479468 | — | — | — |
| test_regex_constants.test | COMPILE | 0.026948 | 0.049176 | 0.050584 | — | — | — |
| test_regex_error.test | COMPILE | 0.191668 | 0.408960 | 0.529301 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.342673 | 0.757127 | 0.938876 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.479565 | 1.218515 | 1.376676 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.342007 | 0.761297 | 0.826804 | — | — | — |
| test_regex_traits.test | COMPILE | 0.194339 | 0.411389 | 0.493701 | — | — | — |
| test_sub_match.test | COMPILE | 0.167557 | 0.330036 | 0.400150 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.092× | 1.089×, 1.095× | 0.999× |
| clang | 0.967× | 0.964×, 0.970× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 4 | 0.004889s | 0.006566s | 0.004853s | byte equality observed |
| c_traits_u.test | 3 | 0.005140s | 0.006659s | 0.005025s | byte equality observed |
| misc1.test | 8 | 0.001533s | 0.001498s | 0.001468s | byte equality observed |
| misc2.test | 10 | 0.001403s | 0.001401s | 0.001356s | byte equality observed |
| regress.test | 3 | 0.005888s | 0.007340s | 0.005440s | byte equality observed |
| regress_u.test | 3 | 0.006107s | 0.007525s | 0.005683s | byte equality observed |
| test1.test | 10 | 0.001275s | 0.001274s | 0.001238s | byte equality observed |
| test10.test | 10 | 0.001293s | 0.001255s | 0.001228s | byte equality observed |
| test10u.test | 10 | 0.001294s | 0.001273s | 0.001254s | byte equality observed |
| test11.test | 10 | 0.001275s | 0.001276s | 0.001250s | byte equality observed |
| test11u.test | 10 | 0.001279s | 0.001256s | 0.001283s | byte equality observed |
| test1u.test | 10 | 0.001287s | 0.001292s | 0.001258s | byte equality observed |
| test2.test | 10 | 0.001328s | 0.001343s | 0.001278s | byte equality observed |
| test2u.test | 10 | 0.001320s | 0.001345s | 0.001282s | byte equality observed |
| test3.test | 10 | 0.001313s | 0.001324s | 0.001308s | byte equality observed |
| test3u.test | 10 | 0.001321s | 0.001337s | 0.001297s | byte equality observed |
| test4.test | 10 | 0.001291s | 0.001298s | 0.001252s | byte equality observed |
| test4u.test | 10 | 0.001305s | 0.001300s | 0.001254s | byte equality observed |
| test5.test | 10 | 0.001292s | 0.001316s | 0.001249s | byte equality observed |
| test5u.test | 10 | 0.001295s | 0.001281s | 0.001272s | byte equality observed |
| test6.test | 10 | 0.001278s | 0.001287s | 0.001237s | byte equality observed |
| test6u.test | 10 | 0.001272s | 0.001281s | 0.001263s | byte equality observed |
| test7.test | 9 | 0.001263s | 0.001309s | 0.001241s | byte equality observed |
| test7u.test | 9 | 0.001286s | 0.001274s | 0.001257s | byte equality observed |
| test8.test | 10 | 0.001265s | 0.001271s | 0.001252s | byte equality observed |
| test8u.test | 10 | 0.001275s | 0.001290s | 0.001249s | byte equality observed |
| test9.test | 10 | 0.001273s | 0.001294s | 0.001269s | byte equality observed |
| test9u.test | 10 | 0.001298s | 0.001313s | 0.001253s | byte equality observed |
| test_actions.test | 10 | 0.001523s | 0.001521s | 0.001468s | byte equality observed |
| test_assert.test | 10 | 0.001341s | 0.001343s | 0.001322s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001276s | 0.001230s | 0.001193s | byte equality observed |
| test_cycles.test | 10 | 0.001314s | 0.001286s | 0.001246s | byte equality observed |
| test_dynamic.test | 10 | 0.001314s | 0.001260s | 0.001261s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.001354s | 0.001308s | 0.001319s | byte equality observed |
| test_format.test | 10 | 0.001315s | 0.001352s | 0.001306s | byte equality observed |
| test_non_char.test | 10 | 0.001319s | 0.001276s | 0.001283s | byte equality observed |
| test_skip.test | 10 | 0.001268s | 0.001296s | 0.001234s | byte equality observed |
| test_static.test | 10 | 0.001248s | 0.001234s | 0.001231s | byte equality observed |
| test_symbols.test | 10 | 0.001477s | 0.001473s | 0.001446s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
