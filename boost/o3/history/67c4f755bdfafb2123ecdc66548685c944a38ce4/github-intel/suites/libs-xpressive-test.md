# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.564914 | 16.695816 | 12.117530 | 0.008853 | 0.010465 | 0.008086 |
| regress_u.test | RUN | 2.683276 | 17.195326 | 12.070264 | 0.009159 | 0.010801 | 0.008367 |
| c_traits.test | RUN | 2.595147 | 16.406134 | 11.490749 | 0.007044 | 0.008643 | 0.006781 |
| c_traits_u.test | RUN | 2.724618 | 17.046587 | 12.174470 | 0.007901 | 0.009417 | 0.007346 |
| test1.test | RUN | 0.892313 | 4.052046 | 3.441534 | 0.002396 | 0.002102 | 0.001993 |
| test2.test | RUN | 1.209820 | 5.893045 | 5.152375 | 0.002021 | 0.002182 | 0.001970 |
| test3.test | RUN | 1.189987 | 5.906762 | 5.284750 | 0.002098 | 0.002405 | 0.002184 |
| test4.test | RUN | 1.046111 | 4.833855 | 4.269481 | 0.002128 | 0.002227 | 0.002183 |
| test5.test | RUN | 1.109935 | 5.177471 | 4.578081 | 0.002193 | 0.002056 | 0.002272 |
| test6.test | RUN | 0.991100 | 4.382961 | 3.835406 | 0.002157 | 0.002192 | 0.002106 |
| test7.test | RUN | 0.960527 | 4.488711 | 3.955439 | 0.001895 | 0.002094 | 0.002113 |
| test8.test | RUN | 0.948474 | 4.372559 | 3.842918 | 0.001935 | 0.002182 | 0.002046 |
| test9.test | RUN | 1.024733 | 4.730289 | 4.289274 | 0.002093 | 0.002088 | 0.002288 |
| test10.test | RUN | 1.008640 | 4.422045 | 3.944051 | 0.001938 | 0.002158 | 0.002040 |
| test11.test | RUN | 0.970588 | 4.266649 | 3.884610 | 0.001861 | 0.002239 | 0.001976 |
| test1u.test | RUN | 0.896484 | 4.078671 | 3.387294 | 0.002066 | 0.002214 | 0.001989 |
| test2u.test | RUN | 1.239695 | 6.027337 | 5.229851 | 0.002194 | 0.002381 | 0.001840 |
| test3u.test | RUN | 1.246697 | 6.170026 | 5.348912 | 0.002109 | 0.002186 | 0.001977 |
| test4u.test | RUN | 1.063040 | 4.781132 | 4.154639 | 0.001836 | 0.002158 | 0.002073 |
| test5u.test | RUN | 1.133821 | 5.300278 | 4.676474 | 0.002122 | 0.002289 | 0.001837 |
| test6u.test | RUN | 1.024036 | 4.416846 | 3.971850 | 0.002152 | 0.002188 | 0.002274 |
| test7u.test | RUN | 0.984000 | 4.659359 | 4.061260 | 0.002237 | 0.002207 | 0.002383 |
| test8u.test | RUN | 0.940419 | 4.302540 | 3.820157 | 0.002109 | 0.002395 | 0.001992 |
| test9u.test | RUN | 1.032434 | 4.656580 | 4.395001 | 0.002144 | 0.002145 | 0.002254 |
| test10u.test | RUN | 1.015861 | 4.396264 | 3.988959 | 0.002237 | 0.002115 | 0.002042 |
| test11u.test | RUN | 1.019673 | 4.440125 | 4.141454 | 0.002222 | 0.002225 | 0.002109 |
| misc1.test | RUN | 1.934618 | 11.488915 | 9.145788 | 0.002657 | 0.002738 | 0.002323 |
| misc2.test | RUN | 1.898923 | 10.793687 | 8.865704 | 0.002223 | 0.002398 | 0.002639 |
| test_format.test | RUN | 2.018506 | 13.368363 | 10.320141 | 0.002269 | 0.002209 | 0.002228 |
| test_cycles.test | RUN | 0.856034 | 3.910758 | 3.201880 | 0.002305 | 0.002251 | 0.002152 |
| test_non_char.test | RUN | 1.649243 | 9.317557 | 7.639118 | 0.002138 | 0.002370 | 0.002109 |
| test_static.test | RUN | 0.785673 | 3.575137 | 2.803745 | 0.002081 | 0.002074 | 0.002126 |
| test_actions.test | RUN | 1.968158 | 11.005686 | 9.155540 | 0.002657 | 0.002569 | 0.002587 |
| test_assert.test | RUN | 1.096804 | 4.687495 | 4.156711 | 0.002190 | 0.002135 | 0.002154 |
| test_assert_with_placeholder.test | RUN | 1.028349 | 4.248047 | 3.804485 | 0.001809 | 0.001990 | 0.001995 |
| test_symbols.test | RUN | 2.039679 | 10.819786 | 10.403019 | 0.002599 | 0.002748 | 0.002707 |
| test_dynamic.test | RUN | 1.334398 | 7.365607 | 6.084928 | 0.002059 | 0.002200 | 0.002111 |
| test_dynamic_grammar.test | RUN | 1.384645 | 7.776860 | 6.283442 | 0.002285 | 0.002511 | 0.002299 |
| test_skip.test | RUN | 1.580289 | 7.878792 | 7.108594 | 0.001874 | 0.002058 | 0.002022 |
| multiple_defs.test | LINK | 2.649523 | 14.224526 | 11.957518 | — | — | — |
| test_basic_regex.test | COMPILE | 0.508589 | 1.097180 | 1.487819 | — | — | — |
| test_match_results.test | COMPILE | 0.335274 | 0.751417 | 0.949291 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.341528 | 0.751290 | 0.954441 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.515234 | 1.214272 | 1.497023 | — | — | — |
| test_regex_constants.test | COMPILE | 0.027277 | 0.048346 | 0.052268 | — | — | — |
| test_regex_error.test | COMPILE | 0.189935 | 0.401624 | 0.532181 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.342169 | 0.745119 | 0.961391 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.496109 | 1.226099 | 1.374686 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.334463 | 0.747888 | 0.963286 | — | — | — |
| test_regex_traits.test | COMPILE | 0.198691 | 0.403296 | 0.508055 | — | — | — |
| test_sub_match.test | COMPILE | 0.162258 | 0.325853 | 0.383349 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.123× | 1.105×, 1.141× | 0.963× |
| clang | 0.976× | 0.981×, 0.971× | 0.984× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.004809s | 0.006866s | 0.005003s | byte equality observed |
| c_traits_u.test | 3 | 0.005172s | 0.007306s | 0.005065s | byte equality observed |
| misc1.test | 10 | 0.001517s | 0.001563s | 0.001471s | byte equality observed |
| misc2.test | 10 | 0.001373s | 0.001424s | 0.001324s | byte equality observed |
| regress.test | 3 | 0.005859s | 0.007192s | 0.005476s | byte equality observed |
| regress_u.test | 3 | 0.005974s | 0.007516s | 0.005672s | byte equality observed |
| test1.test | 10 | 0.001243s | 0.001289s | 0.001208s | byte equality observed |
| test10.test | 10 | 0.001249s | 0.001275s | 0.001239s | byte equality observed |
| test10u.test | 10 | 0.001238s | 0.001262s | 0.001234s | byte equality observed |
| test11.test | 10 | 0.001250s | 0.001287s | 0.001240s | byte equality observed |
| test11u.test | 10 | 0.001268s | 0.001270s | 0.001245s | byte equality observed |
| test1u.test | 8 | 0.001261s | 0.001297s | 0.001216s | byte equality observed |
| test2.test | 10 | 0.001290s | 0.001324s | 0.001288s | byte equality observed |
| test2u.test | 10 | 0.001275s | 0.001336s | 0.001246s | byte equality observed |
| test3.test | 10 | 0.001287s | 0.001332s | 0.001270s | byte equality observed |
| test3u.test | 10 | 0.001300s | 0.001327s | 0.001267s | byte equality observed |
| test4.test | 10 | 0.001241s | 0.001286s | 0.001256s | byte equality observed |
| test4u.test | 10 | 0.001287s | 0.001303s | 0.001245s | byte equality observed |
| test5.test | 10 | 0.001261s | 0.001319s | 0.001258s | byte equality observed |
| test5u.test | 10 | 0.001283s | 0.001292s | 0.001238s | byte equality observed |
| test6.test | 10 | 0.001244s | 0.001292s | 0.001249s | byte equality observed |
| test6u.test | 10 | 0.001266s | 0.001277s | 0.001271s | byte equality observed |
| test7.test | 10 | 0.001248s | 0.001290s | 0.001248s | byte equality observed |
| test7u.test | 10 | 0.001264s | 0.001318s | 0.001241s | byte equality observed |
| test8.test | 10 | 0.001248s | 0.001286s | 0.001227s | byte equality observed |
| test8u.test | 10 | 0.001275s | 0.001279s | 0.001233s | byte equality observed |
| test9.test | 10 | 0.001279s | 0.001281s | 0.001215s | byte equality observed |
| test9u.test | 10 | 0.001283s | 0.001258s | 0.001261s | byte equality observed |
| test_actions.test | 10 | 0.001486s | 0.001523s | 0.001439s | byte equality observed |
| test_assert.test | 10 | 0.001351s | 0.001343s | 0.001301s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001259s | 0.001244s | 0.001211s | byte equality observed |
| test_cycles.test | 10 | 0.001277s | 0.001276s | 0.001245s | byte equality observed |
| test_dynamic.test | 10 | 0.001267s | 0.001253s | 0.001228s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.001336s | 0.001354s | 0.001316s | byte equality observed |
| test_format.test | 10 | 0.001322s | 0.001352s | 0.001279s | byte equality observed |
| test_non_char.test | 10 | 0.001300s | 0.001335s | 0.001250s | byte equality observed |
| test_skip.test | 10 | 0.001256s | 0.001274s | 0.001219s | byte equality observed |
| test_static.test | 10 | 0.001245s | 0.001275s | 0.001230s | byte equality observed |
| test_symbols.test | 10 | 0.001444s | 0.001463s | 0.001434s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
