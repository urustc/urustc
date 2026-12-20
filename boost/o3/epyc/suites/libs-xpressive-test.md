# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.808305 | 17.972916 | 14.283962 | 0.010541 | 0.014206 | 0.009800 |
| regress_u.test | RUN | 3.012173 | 18.321732 | 14.343265 | 0.010008 | 0.013136 | 0.010164 |
| c_traits.test | RUN | 2.829934 | 17.546641 | 14.025324 | 0.008228 | 0.011722 | 0.008300 |
| c_traits_u.test | RUN | 3.028932 | 18.205883 | 13.959371 | 0.008553 | 0.012309 | 0.009025 |
| test1.test | RUN | 1.083426 | 4.587602 | 4.448029 | 0.002966 | 0.003271 | 0.002863 |
| test2.test | RUN | 1.439948 | 6.424967 | 6.154821 | 0.003098 | 0.003475 | 0.002999 |
| test3.test | RUN | 1.421523 | 6.563920 | 6.329680 | 0.002877 | 0.003059 | 0.003207 |
| test4.test | RUN | 1.237496 | 5.350891 | 5.229259 | 0.003079 | 0.003399 | 0.003196 |
| test5.test | RUN | 1.305363 | 5.840640 | 5.566478 | 0.003186 | 0.003168 | 0.003133 |
| test6.test | RUN | 1.208078 | 4.898775 | 4.719593 | 0.003094 | 0.003411 | 0.003075 |
| test7.test | RUN | 1.165176 | 5.067912 | 4.764672 | 0.003055 | 0.003473 | 0.003265 |
| test8.test | RUN | 1.133822 | 4.792185 | 4.661966 | 0.002938 | 0.003387 | 0.003273 |
| test9.test | RUN | 1.222608 | 5.261055 | 5.211106 | 0.003253 | 0.003210 | 0.002910 |
| test10.test | RUN | 1.214385 | 4.999036 | 4.860161 | 0.003088 | 0.003112 | 0.003246 |
| test11.test | RUN | 1.172532 | 4.803558 | 4.772800 | 0.003032 | 0.003211 | 0.002819 |
| test1u.test | RUN | 1.089683 | 4.523065 | 4.217905 | 0.003136 | 0.003145 | 0.002935 |
| test2u.test | RUN | 1.444439 | 6.693826 | 6.388280 | 0.003296 | 0.003312 | 0.003256 |
| test3u.test | RUN | 1.441310 | 6.895539 | 6.542116 | 0.002906 | 0.002879 | 0.003446 |
| test4u.test | RUN | 1.240252 | 5.384000 | 5.188336 | 0.003337 | 0.003341 | 0.003292 |
| test5u.test | RUN | 1.340906 | 6.025772 | 5.804965 | 0.003158 | 0.003504 | 0.003218 |
| test6u.test | RUN | 1.213439 | 5.036857 | 4.856643 | 0.003230 | 0.003306 | 0.003196 |
| test7u.test | RUN | 1.174079 | 5.329492 | 4.956857 | 0.003215 | 0.003443 | 0.002784 |
| test8u.test | RUN | 1.158100 | 4.884776 | 4.643703 | 0.003020 | 0.003304 | 0.003211 |
| test9u.test | RUN | 1.226821 | 5.269568 | 5.293089 | 0.003009 | 0.003358 | 0.003176 |
| test10u.test | RUN | 1.233699 | 5.028611 | 4.824682 | 0.003181 | 0.003207 | 0.003208 |
| test11u.test | RUN | 1.239329 | 5.034474 | 5.034322 | 0.003348 | 0.003613 | 0.002961 |
| misc1.test | RUN | 2.191388 | 12.558089 | 10.713543 | 0.004264 | 0.004200 | 0.004344 |
| misc2.test | RUN | 2.225933 | 11.993168 | 10.310593 | 0.003432 | 0.003956 | 0.003858 |
| test_format.test | RUN | 2.269163 | 14.364249 | 11.675949 | 0.003270 | 0.003401 | 0.003425 |
| test_cycles.test | RUN | 1.060772 | 4.416738 | 3.945899 | 0.003287 | 0.003295 | 0.002971 |
| test_non_char.test | RUN | 1.857236 | 10.060829 | 8.821742 | 0.003304 | 0.003528 | 0.003360 |
| test_static.test | RUN | 0.958728 | 4.142100 | 3.590117 | 0.003051 | 0.002963 | 0.003156 |
| test_actions.test | RUN | 2.275578 | 12.259226 | 10.977040 | 0.004075 | 0.004405 | 0.004549 |
| test_assert.test | RUN | 1.317773 | 5.295797 | 5.115723 | 0.003433 | 0.003458 | 0.003596 |
| test_assert_with_placeholder.test | RUN | 1.250949 | 4.767107 | 4.672529 | 0.002985 | 0.002910 | 0.003325 |
| test_symbols.test | RUN | 2.333637 | 12.022334 | 12.368342 | 0.004502 | 0.004799 | 0.004608 |
| test_dynamic.test | RUN | 1.529294 | 7.961299 | 6.982926 | 0.003225 | 0.003319 | 0.003258 |
| test_dynamic_grammar.test | RUN | 1.603851 | 8.637905 | 7.363494 | 0.003148 | 0.003780 | 0.003619 |
| test_skip.test | RUN | 1.825799 | 8.914661 | 8.605911 | 0.003051 | 0.003245 | 0.003317 |
| multiple_defs.test | LINK | 3.008657 | 16.259566 | 14.220429 | — | — | — |
| test_basic_regex.test | COMPILE | 0.658756 | 1.363041 | 1.958652 | — | — | — |
| test_match_results.test | COMPILE | 0.460803 | 0.912792 | 1.320917 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.462206 | 0.925674 | 1.322099 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.668350 | 1.434219 | 1.939858 | — | — | — |
| test_regex_constants.test | COMPILE | 0.037704 | 0.061176 | 0.069284 | — | — | — |
| test_regex_error.test | COMPILE | 0.244305 | 0.495696 | 0.709975 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.441336 | 0.880841 | 1.231201 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.668133 | 1.458290 | 1.854678 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.436777 | 0.910076 | 1.266819 | — | — | — |
| test_regex_traits.test | COMPILE | 0.265766 | 0.472182 | 0.669201 | — | — | — |
| test_sub_match.test | COMPILE | 0.177017 | 0.397983 | 0.387410 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.133× | 1.126×, 1.139× | 0.990× |
| clang | 0.958× | 0.949×, 0.967× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.006899s | 0.009992s | 0.006678s | byte equality observed |
| c_traits_u.test | 3 | 0.007509s | 0.010588s | 0.006983s | byte equality observed |
| misc1.test | 8 | 0.002762s | 0.002630s | 0.002590s | byte equality observed |
| misc2.test | 9 | 0.002387s | 0.002335s | 0.002307s | byte equality observed |
| regress.test | 3 | 0.008626s | 0.012040s | 0.008083s | byte equality observed |
| regress_u.test | 3 | 0.009254s | 0.012056s | 0.008374s | byte equality observed |
| test1.test | 9 | 0.002092s | 0.002050s | 0.002027s | byte equality observed |
| test10.test | 10 | 0.002034s | 0.002040s | 0.001970s | byte equality observed |
| test10u.test | 10 | 0.002073s | 0.002033s | 0.002027s | byte equality observed |
| test11.test | 10 | 0.002053s | 0.002103s | 0.002024s | byte equality observed |
| test11u.test | 9 | 0.002042s | 0.001953s | 0.002050s | byte equality observed |
| test1u.test | 9 | 0.002053s | 0.002060s | 0.002024s | byte equality observed |
| test2.test | 10 | 0.002090s | 0.002151s | 0.002050s | byte equality observed |
| test2u.test | 10 | 0.002098s | 0.002143s | 0.002079s | byte equality observed |
| test3.test | 10 | 0.002126s | 0.002126s | 0.002040s | byte equality observed |
| test3u.test | 10 | 0.002105s | 0.002131s | 0.002094s | byte equality observed |
| test4.test | 8 | 0.002083s | 0.002089s | 0.002059s | byte equality observed |
| test4u.test | 9 | 0.002097s | 0.002060s | 0.002061s | byte equality observed |
| test5.test | 8 | 0.002106s | 0.002113s | 0.002065s | byte equality observed |
| test5u.test | 8 | 0.002088s | 0.002140s | 0.002071s | byte equality observed |
| test6.test | 10 | 0.002096s | 0.002052s | 0.002040s | byte equality observed |
| test6u.test | 9 | 0.002099s | 0.002057s | 0.002010s | byte equality observed |
| test7.test | 10 | 0.002076s | 0.002105s | 0.002038s | byte equality observed |
| test7u.test | 8 | 0.002069s | 0.002077s | 0.002019s | byte equality observed |
| test8.test | 7 | 0.002087s | 0.002025s | 0.002024s | byte equality observed |
| test8u.test | 10 | 0.002056s | 0.002042s | 0.002005s | byte equality observed |
| test9.test | 10 | 0.002070s | 0.002091s | 0.001998s | byte equality observed |
| test9u.test | 10 | 0.002057s | 0.002099s | 0.002038s | byte equality observed |
| test_actions.test | 8 | 0.002738s | 0.002738s | 0.002686s | byte equality observed |
| test_assert.test | 10 | 0.002187s | 0.002215s | 0.002194s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.002011s | 0.001984s | 0.002022s | byte equality observed |
| test_cycles.test | 10 | 0.002078s | 0.002069s | 0.002033s | byte equality observed |
| test_dynamic.test | 10 | 0.002084s | 0.002052s | 0.002027s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.002203s | 0.002201s | 0.002188s | byte equality observed |
| test_format.test | 10 | 0.002108s | 0.002155s | 0.002091s | byte equality observed |
| test_non_char.test | 10 | 0.002138s | 0.002143s | 0.002110s | byte equality observed |
| test_skip.test | 10 | 0.002036s | 0.002018s | 0.002024s | byte equality observed |
| test_static.test | 10 | 0.001959s | 0.001859s | 0.001872s | byte equality observed |
| test_symbols.test | 8 | 0.002538s | 0.002442s | 0.002482s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
