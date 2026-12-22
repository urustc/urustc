# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.912436 | 17.738317 | 13.987991 | 0.011776 | 0.013767 | 0.009799 |
| regress_u.test | RUN | 3.036045 | 18.242368 | 14.027391 | 0.010908 | 0.013259 | 0.009790 |
| c_traits.test | RUN | 2.865241 | 17.525238 | 13.347054 | 0.008363 | 0.010892 | 0.008236 |
| c_traits_u.test | RUN | 3.009911 | 18.225964 | 13.874999 | 0.008430 | 0.012624 | 0.008320 |
| test1.test | RUN | 1.089168 | 4.621342 | 4.164826 | 0.002975 | 0.003263 | 0.003053 |
| test2.test | RUN | 1.465704 | 6.486619 | 5.926355 | 0.002599 | 0.003451 | 0.003380 |
| test3.test | RUN | 1.429499 | 6.506146 | 6.118987 | 0.002956 | 0.003381 | 0.003043 |
| test4.test | RUN | 1.274823 | 5.290823 | 4.966769 | 0.003159 | 0.003176 | 0.003075 |
| test5.test | RUN | 1.344831 | 5.856721 | 5.334145 | 0.003124 | 0.003073 | 0.003175 |
| test6.test | RUN | 1.184844 | 4.793593 | 4.563515 | 0.002897 | 0.003202 | 0.003118 |
| test7.test | RUN | 1.155693 | 4.966060 | 4.629762 | 0.002759 | 0.003230 | 0.003093 |
| test8.test | RUN | 1.141329 | 4.835976 | 4.451011 | 0.003100 | 0.003279 | 0.003141 |
| test9.test | RUN | 1.229450 | 5.165934 | 5.031661 | 0.003119 | 0.002951 | 0.003011 |
| test10.test | RUN | 1.220408 | 4.921973 | 4.686281 | 0.003002 | 0.002752 | 0.003010 |
| test11.test | RUN | 1.187522 | 4.816055 | 4.662232 | 0.003043 | 0.003339 | 0.003034 |
| test1u.test | RUN | 1.083234 | 4.568545 | 4.052687 | 0.003081 | 0.003385 | 0.003233 |
| test2u.test | RUN | 1.454035 | 6.553747 | 6.271584 | 0.003252 | 0.003153 | 0.003122 |
| test3u.test | RUN | 1.483471 | 6.694401 | 6.423175 | 0.002971 | 0.003538 | 0.002961 |
| test4u.test | RUN | 1.281514 | 5.300038 | 5.064832 | 0.003198 | 0.003217 | 0.003184 |
| test5u.test | RUN | 1.380923 | 5.890973 | 5.647285 | 0.003119 | 0.003067 | 0.003206 |
| test6u.test | RUN | 1.262087 | 4.861961 | 4.732235 | 0.003166 | 0.003182 | 0.003186 |
| test7u.test | RUN | 1.191097 | 5.113927 | 4.861243 | 0.003002 | 0.003148 | 0.003106 |
| test8u.test | RUN | 1.145363 | 4.770742 | 4.581824 | 0.003052 | 0.003361 | 0.003150 |
| test9u.test | RUN | 1.236462 | 5.221584 | 5.035683 | 0.003130 | 0.003296 | 0.003196 |
| test10u.test | RUN | 1.216422 | 4.905779 | 4.717179 | 0.003138 | 0.003096 | 0.003022 |
| test11u.test | RUN | 1.241199 | 4.938753 | 4.899637 | 0.003179 | 0.003063 | 0.003064 |
| misc1.test | RUN | 2.225358 | 12.322431 | 10.389502 | 0.004256 | 0.004381 | 0.004150 |
| misc2.test | RUN | 2.156167 | 11.759324 | 10.071138 | 0.003774 | 0.003814 | 0.003672 |
| test_format.test | RUN | 2.307076 | 14.221518 | 11.391831 | 0.003177 | 0.003274 | 0.003067 |
| test_cycles.test | RUN | 1.054263 | 4.364238 | 3.842284 | 0.003270 | 0.003218 | 0.003146 |
| test_non_char.test | RUN | 1.920447 | 10.041113 | 8.447495 | 0.003413 | 0.003524 | 0.003254 |
| test_static.test | RUN | 0.962104 | 4.024532 | 3.410089 | 0.003219 | 0.003160 | 0.003039 |
| test_actions.test | RUN | 2.306118 | 12.163531 | 10.631291 | 0.004215 | 0.004469 | 0.004256 |
| test_assert.test | RUN | 1.363302 | 5.254159 | 4.878018 | 0.003559 | 0.003271 | 0.003006 |
| test_assert_with_placeholder.test | RUN | 1.297189 | 4.800761 | 4.504415 | 0.004214 | 0.003127 | 0.002836 |
| test_symbols.test | RUN | 2.459461 | 11.959682 | 12.044953 | 0.004261 | 0.004683 | 0.004496 |
| test_dynamic.test | RUN | 1.571356 | 8.007272 | 6.730052 | 0.003320 | 0.003169 | 0.003195 |
| test_dynamic_grammar.test | RUN | 1.618516 | 8.435850 | 7.028625 | 0.003157 | 0.003362 | 0.003292 |
| test_skip.test | RUN | 1.870683 | 8.773721 | 8.164783 | 0.003233 | 0.003300 | 0.003033 |
| multiple_defs.test | LINK | 3.032017 | 15.893796 | 13.673019 | — | — | — |
| test_basic_regex.test | COMPILE | 0.692230 | 1.302898 | 1.855625 | — | — | — |
| test_match_results.test | COMPILE | 0.453749 | 0.938845 | 1.201053 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.458720 | 0.922618 | 1.275283 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.666460 | 1.504827 | 1.867664 | — | — | — |
| test_regex_constants.test | COMPILE | 0.038457 | 0.064798 | 0.069677 | — | — | — |
| test_regex_error.test | COMPILE | 0.250711 | 0.499759 | 0.660156 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.449240 | 0.916992 | 1.214165 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.663401 | 1.483638 | 1.709802 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.443369 | 0.933591 | 1.190242 | — | — | — |
| test_regex_traits.test | COMPILE | 0.262444 | 0.489690 | 0.666580 | — | — | — |
| test_sub_match.test | COMPILE | 0.202409 | 0.399934 | 0.311227 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.100× | 1.103×, 1.098× | 0.996× |
| clang | 0.954× | 0.951×, 0.958× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 2 | 0.007084s | 0.010389s | 0.006631s | byte equality observed |
| c_traits_u.test | 2 | 0.007795s | 0.010827s | 0.007112s | byte equality observed |
| misc1.test | 8 | 0.002739s | 0.002648s | 0.002679s | byte equality observed |
| misc2.test | 9 | 0.002356s | 0.002316s | 0.002325s | byte equality observed |
| regress.test | 3 | 0.009798s | 0.011817s | 0.008230s | byte equality observed |
| regress_u.test | 3 | 0.009602s | 0.011948s | 0.008454s | byte equality observed |
| test1.test | 10 | 0.002107s | 0.002062s | 0.002067s | byte equality observed |
| test10.test | 10 | 0.002011s | 0.002023s | 0.002006s | byte equality observed |
| test10u.test | 10 | 0.002035s | 0.002039s | 0.002023s | byte equality observed |
| test11.test | 10 | 0.002049s | 0.002014s | 0.001992s | byte equality observed |
| test11u.test | 10 | 0.002044s | 0.002053s | 0.002001s | byte equality observed |
| test1u.test | 10 | 0.002080s | 0.002051s | 0.002035s | byte equality observed |
| test2.test | 10 | 0.002095s | 0.002146s | 0.002096s | byte equality observed |
| test2u.test | 10 | 0.002080s | 0.002141s | 0.002102s | byte equality observed |
| test3.test | 10 | 0.002068s | 0.002123s | 0.002052s | byte equality observed |
| test3u.test | 10 | 0.002126s | 0.002123s | 0.002078s | byte equality observed |
| test4.test | 10 | 0.002070s | 0.002079s | 0.002039s | byte equality observed |
| test4u.test | 10 | 0.002100s | 0.002094s | 0.002046s | byte equality observed |
| test5.test | 10 | 0.002106s | 0.002069s | 0.002045s | byte equality observed |
| test5u.test | 10 | 0.002080s | 0.002127s | 0.002056s | byte equality observed |
| test6.test | 10 | 0.002071s | 0.002071s | 0.002003s | byte equality observed |
| test6u.test | 10 | 0.002086s | 0.002082s | 0.002012s | byte equality observed |
| test7.test | 10 | 0.002057s | 0.002088s | 0.002029s | byte equality observed |
| test7u.test | 10 | 0.002052s | 0.002058s | 0.002042s | byte equality observed |
| test8.test | 10 | 0.002060s | 0.002041s | 0.002007s | byte equality observed |
| test8u.test | 10 | 0.002055s | 0.002086s | 0.001977s | byte equality observed |
| test9.test | 10 | 0.002087s | 0.002091s | 0.002045s | byte equality observed |
| test9u.test | 10 | 0.002055s | 0.002085s | 0.002041s | byte equality observed |
| test_actions.test | 8 | 0.002714s | 0.002751s | 0.002639s | byte equality observed |
| test_assert.test | 9 | 0.002183s | 0.002191s | 0.002159s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.002044s | 0.002011s | 0.002018s | byte equality observed |
| test_cycles.test | 10 | 0.002067s | 0.002060s | 0.002038s | byte equality observed |
| test_dynamic.test | 10 | 0.002086s | 0.002067s | 0.001981s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.002208s | 0.002192s | 0.002169s | byte equality observed |
| test_format.test | 10 | 0.002169s | 0.002133s | 0.002088s | byte equality observed |
| test_non_char.test | 9 | 0.002158s | 0.002153s | 0.002115s | byte equality observed |
| test_skip.test | 10 | 0.002040s | 0.001948s | 0.002018s | byte equality observed |
| test_static.test | 10 | 0.001936s | 0.001911s | 0.001901s | byte equality observed |
| test_symbols.test | 8 | 0.002425s | 0.002530s | 0.002299s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
