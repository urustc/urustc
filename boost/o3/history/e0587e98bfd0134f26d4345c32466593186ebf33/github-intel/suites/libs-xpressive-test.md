# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.537078 | 16.702227 | 12.193692 | 0.008941 | 0.010390 | 0.007955 |
| regress_u.test | RUN | 2.679109 | 17.271270 | 12.262264 | 0.008661 | 0.010501 | 0.008408 |
| c_traits.test | RUN | 2.584579 | 16.525004 | 11.698333 | 0.006900 | 0.009025 | 0.006839 |
| c_traits_u.test | RUN | 2.716372 | 16.930414 | 12.338552 | 0.007772 | 0.009547 | 0.007272 |
| test1.test | RUN | 0.896514 | 4.080090 | 3.501588 | 0.002045 | 0.002245 | 0.002189 |
| test2.test | RUN | 1.215537 | 5.891965 | 5.186976 | 0.001965 | 0.002074 | 0.002119 |
| test3.test | RUN | 1.196357 | 5.962257 | 5.163597 | 0.002090 | 0.002186 | 0.002106 |
| test4.test | RUN | 1.039775 | 4.816892 | 4.232462 | 0.002050 | 0.002299 | 0.002180 |
| test5.test | RUN | 1.094871 | 5.235826 | 4.532463 | 0.002106 | 0.002218 | 0.002046 |
| test6.test | RUN | 0.986652 | 4.373051 | 3.848529 | 0.002028 | 0.002220 | 0.002003 |
| test7.test | RUN | 0.955180 | 4.516012 | 3.942856 | 0.002199 | 0.002293 | 0.002021 |
| test8.test | RUN | 0.934264 | 4.338267 | 3.816091 | 0.001824 | 0.002218 | 0.002039 |
| test9.test | RUN | 1.026361 | 4.776035 | 4.245376 | 0.002154 | 0.002278 | 0.002198 |
| test10.test | RUN | 1.004249 | 4.482528 | 3.927746 | 0.001943 | 0.002187 | 0.002110 |
| test11.test | RUN | 0.978545 | 4.284162 | 3.899534 | 0.002007 | 0.002212 | 0.002090 |
| test1u.test | RUN | 0.884709 | 4.016782 | 3.391777 | 0.002487 | 0.002068 | 0.002167 |
| test2u.test | RUN | 1.230244 | 6.013381 | 5.272537 | 0.002201 | 0.002144 | 0.002173 |
| test3u.test | RUN | 1.245945 | 6.168297 | 5.405469 | 0.002091 | 0.002190 | 0.002055 |
| test4u.test | RUN | 1.072261 | 4.714075 | 4.207334 | 0.002405 | 0.002308 | 0.002157 |
| test5u.test | RUN | 1.135022 | 5.278274 | 4.755594 | 0.002225 | 0.002382 | 0.002085 |
| test6u.test | RUN | 1.036179 | 4.406169 | 3.963498 | 0.002085 | 0.002227 | 0.002229 |
| test7u.test | RUN | 0.998011 | 4.615204 | 4.063135 | 0.002084 | 0.002262 | 0.002131 |
| test8u.test | RUN | 0.939640 | 4.299100 | 3.801021 | 0.001814 | 0.002192 | 0.002088 |
| test9u.test | RUN | 1.033327 | 4.684925 | 4.333590 | 0.002014 | 0.002139 | 0.002225 |
| test10u.test | RUN | 1.008144 | 4.407443 | 3.933016 | 0.001943 | 0.002207 | 0.002126 |
| test11u.test | RUN | 1.019267 | 4.435567 | 4.089559 | 0.002052 | 0.002094 | 0.002074 |
| misc1.test | RUN | 1.936654 | 11.557770 | 9.060773 | 0.002576 | 0.002653 | 0.002572 |
| misc2.test | RUN | 1.873032 | 10.844261 | 8.764516 | 0.002189 | 0.002265 | 0.002328 |
| test_format.test | RUN | 2.017690 | 13.396668 | 10.153248 | 0.002152 | 0.002200 | 0.002153 |
| test_cycles.test | RUN | 0.853893 | 3.984415 | 3.161767 | 0.002176 | 0.002140 | 0.002116 |
| test_non_char.test | RUN | 1.654161 | 9.232187 | 7.547077 | 0.002558 | 0.002405 | 0.002325 |
| test_static.test | RUN | 0.794445 | 3.583752 | 2.799257 | 0.002183 | 0.002001 | 0.002000 |
| test_actions.test | RUN | 1.979648 | 11.025607 | 9.153448 | 0.002698 | 0.002677 | 0.002487 |
| test_assert.test | RUN | 1.103776 | 4.750762 | 4.154197 | 0.002349 | 0.002272 | 0.002186 |
| test_assert_with_placeholder.test | RUN | 1.034419 | 4.256151 | 3.830333 | 0.002078 | 0.002177 | 0.002107 |
| test_symbols.test | RUN | 2.050207 | 10.835894 | 10.220196 | 0.002801 | 0.002789 | 0.002793 |
| test_dynamic.test | RUN | 1.348851 | 7.401742 | 6.056674 | 0.002170 | 0.002065 | 0.002227 |
| test_dynamic_grammar.test | RUN | 1.385758 | 7.849217 | 6.055484 | 0.002356 | 0.002263 | 0.002194 |
| test_skip.test | RUN | 1.591943 | 7.851105 | 7.069549 | 0.002103 | 0.002207 | 0.002141 |
| multiple_defs.test | LINK | 2.668873 | 14.099456 | 11.946637 | — | — | — |
| test_basic_regex.test | COMPILE | 0.514750 | 1.102531 | 1.489718 | — | — | — |
| test_match_results.test | COMPILE | 0.346781 | 0.744459 | 1.013240 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.346339 | 0.736116 | 0.997166 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.519384 | 1.178122 | 1.502531 | — | — | — |
| test_regex_constants.test | COMPILE | 0.027713 | 0.047181 | 0.052273 | — | — | — |
| test_regex_error.test | COMPILE | 0.193938 | 0.392884 | 0.536227 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.345784 | 0.733337 | 0.956967 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.479784 | 1.204155 | 1.320030 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.340515 | 0.754056 | 0.906089 | — | — | — |
| test_regex_traits.test | COMPILE | 0.201754 | 0.404740 | 0.505764 | — | — | — |
| test_sub_match.test | COMPILE | 0.165400 | 0.328324 | 0.380932 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.089× | 1.090×, 1.089× | 0.998× |
| clang | 0.963× | 0.969×, 0.958× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.004839s | 0.006494s | 0.004893s | byte equality observed |
| c_traits_u.test | 3 | 0.005263s | 0.006707s | 0.005126s | byte equality observed |
| misc1.test | 10 | 0.001505s | 0.001501s | 0.001448s | byte equality observed |
| misc2.test | 10 | 0.001374s | 0.001385s | 0.001307s | byte equality observed |
| regress.test | 3 | 0.005884s | 0.007206s | 0.005514s | byte equality observed |
| regress_u.test | 3 | 0.006134s | 0.007438s | 0.005778s | byte equality observed |
| test1.test | 10 | 0.001229s | 0.001288s | 0.001237s | byte equality observed |
| test10.test | 10 | 0.001290s | 0.001243s | 0.001248s | byte equality observed |
| test10u.test | 10 | 0.001243s | 0.001239s | 0.001217s | byte equality observed |
| test11.test | 10 | 0.001271s | 0.001257s | 0.001239s | byte equality observed |
| test11u.test | 10 | 0.001254s | 0.001273s | 0.001226s | byte equality observed |
| test1u.test | 9 | 0.001270s | 0.001272s | 0.001276s | byte equality observed |
| test2.test | 10 | 0.001299s | 0.001309s | 0.001258s | byte equality observed |
| test2u.test | 10 | 0.001335s | 0.001312s | 0.001279s | byte equality observed |
| test3.test | 10 | 0.001280s | 0.001320s | 0.001267s | byte equality observed |
| test3u.test | 10 | 0.001296s | 0.001338s | 0.001280s | byte equality observed |
| test4.test | 10 | 0.001271s | 0.001284s | 0.001258s | byte equality observed |
| test4u.test | 10 | 0.001275s | 0.001289s | 0.001250s | byte equality observed |
| test5.test | 10 | 0.001278s | 0.001324s | 0.001241s | byte equality observed |
| test5u.test | 10 | 0.001293s | 0.001299s | 0.001263s | byte equality observed |
| test6.test | 10 | 0.001290s | 0.001293s | 0.001227s | byte equality observed |
| test6u.test | 10 | 0.001305s | 0.001291s | 0.001250s | byte equality observed |
| test7.test | 10 | 0.001252s | 0.001268s | 0.001236s | byte equality observed |
| test7u.test | 10 | 0.001276s | 0.001272s | 0.001239s | byte equality observed |
| test8.test | 10 | 0.001287s | 0.001263s | 0.001240s | byte equality observed |
| test8u.test | 10 | 0.001264s | 0.001278s | 0.001230s | byte equality observed |
| test9.test | 10 | 0.001261s | 0.001287s | 0.001232s | byte equality observed |
| test9u.test | 10 | 0.001277s | 0.001324s | 0.001259s | byte equality observed |
| test_actions.test | 10 | 0.001503s | 0.001519s | 0.001457s | byte equality observed |
| test_assert.test | 10 | 0.001329s | 0.001316s | 0.001318s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001263s | 0.001224s | 0.001245s | byte equality observed |
| test_cycles.test | 10 | 0.001269s | 0.001277s | 0.001232s | byte equality observed |
| test_dynamic.test | 10 | 0.001265s | 0.001243s | 0.001251s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.001329s | 0.001320s | 0.001286s | byte equality observed |
| test_format.test | 10 | 0.001324s | 0.001327s | 0.001270s | byte equality observed |
| test_non_char.test | 10 | 0.001297s | 0.001303s | 0.001275s | byte equality observed |
| test_skip.test | 10 | 0.001261s | 0.001255s | 0.001231s | byte equality observed |
| test_static.test | 10 | 0.001262s | 0.001252s | 0.001229s | byte equality observed |
| test_symbols.test | 10 | 0.001469s | 0.001454s | 0.001424s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
