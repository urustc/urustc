# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.651044 | 17.293718 | 12.638742 | 0.009015 | 0.010352 | 0.008256 |
| regress_u.test | RUN | 2.601337 | 17.564252 | 12.774180 | 0.009436 | 0.010903 | 0.008365 |
| c_traits.test | RUN | 2.664382 | 16.800068 | 12.199785 | 0.007170 | 0.009151 | 0.007042 |
| c_traits_u.test | RUN | 2.778185 | 17.467723 | 12.660692 | 0.008081 | 0.009835 | 0.007574 |
| test1.test | RUN | 0.928970 | 4.163059 | 3.623725 | 0.002103 | 0.002158 | 0.002246 |
| test2.test | RUN | 1.238920 | 5.988862 | 5.288789 | 0.002377 | 0.002536 | 0.002162 |
| test3.test | RUN | 1.258697 | 6.140543 | 5.426629 | 0.002402 | 0.002348 | 0.002250 |
| test4.test | RUN | 1.068917 | 4.949683 | 4.417660 | 0.002387 | 0.002364 | 0.002225 |
| test5.test | RUN | 1.149448 | 5.392948 | 4.766324 | 0.002261 | 0.002559 | 0.002239 |
| test6.test | RUN | 1.025701 | 4.491903 | 4.044907 | 0.002230 | 0.002368 | 0.002082 |
| test7.test | RUN | 0.989209 | 4.656537 | 4.059555 | 0.002221 | 0.002576 | 0.002102 |
| test8.test | RUN | 0.977647 | 4.465885 | 3.864843 | 0.002397 | 0.002476 | 0.002082 |
| test9.test | RUN | 1.068041 | 4.936498 | 4.435833 | 0.002454 | 0.002503 | 0.002148 |
| test10.test | RUN | 1.034566 | 4.623167 | 4.127518 | 0.002373 | 0.002346 | 0.002175 |
| test11.test | RUN | 1.015013 | 4.473461 | 4.050259 | 0.002204 | 0.002446 | 0.002152 |
| test1u.test | RUN | 0.913065 | 4.210820 | 3.494197 | 0.001997 | 0.002391 | 0.002146 |
| test2u.test | RUN | 1.284966 | 6.356484 | 5.485618 | 0.002577 | 0.002374 | 0.002293 |
| test3u.test | RUN | 1.289848 | 6.550129 | 5.679821 | 0.002105 | 0.002530 | 0.002281 |
| test4u.test | RUN | 1.099844 | 4.975224 | 4.489067 | 0.002199 | 0.002543 | 0.002200 |
| test5u.test | RUN | 1.196773 | 5.553082 | 4.996534 | 0.002527 | 0.002577 | 0.002396 |
| test6u.test | RUN | 1.072912 | 4.631916 | 4.179401 | 0.002464 | 0.002462 | 0.002307 |
| test7u.test | RUN | 1.041777 | 4.826664 | 4.268438 | 0.002209 | 0.002567 | 0.002218 |
| test8u.test | RUN | 0.995466 | 4.530947 | 3.975565 | 0.002327 | 0.002485 | 0.002266 |
| test9u.test | RUN | 1.071316 | 4.900723 | 4.477825 | 0.002365 | 0.002450 | 0.002376 |
| test10u.test | RUN | 1.060016 | 4.616498 | 4.108014 | 0.002336 | 0.002408 | 0.002151 |
| test11u.test | RUN | 1.060467 | 4.606900 | 4.266232 | 0.002358 | 0.002347 | 0.002256 |
| misc1.test | RUN | 1.934548 | 11.924809 | 9.396582 | 0.002832 | 0.003006 | 0.002624 |
| misc2.test | RUN | 1.954804 | 11.308647 | 9.051807 | 0.002313 | 0.002691 | 0.002572 |
| test_format.test | RUN | 2.074480 | 13.926015 | 10.541321 | 0.002402 | 0.002550 | 0.002433 |
| test_cycles.test | RUN | 0.874009 | 4.123361 | 3.266361 | 0.002084 | 0.002372 | 0.002277 |
| test_non_char.test | RUN | 1.675461 | 9.663433 | 7.770283 | 0.002347 | 0.002509 | 0.002099 |
| test_static.test | RUN | 0.797287 | 3.715416 | 2.919348 | 0.002478 | 0.002262 | 0.002165 |
| test_actions.test | RUN | 1.968124 | 11.433532 | 9.594012 | 0.003250 | 0.002787 | 0.002635 |
| test_assert.test | RUN | 1.119238 | 4.867514 | 4.289730 | 0.002302 | 0.002515 | 0.002354 |
| test_assert_with_placeholder.test | RUN | 1.058622 | 4.390076 | 3.896074 | 0.002173 | 0.002409 | 0.002286 |
| test_symbols.test | RUN | 2.082969 | 11.197383 | 10.673593 | 0.002862 | 0.002885 | 0.002748 |
| test_dynamic.test | RUN | 1.374335 | 7.651920 | 6.152388 | 0.002424 | 0.002216 | 0.002184 |
| test_dynamic_grammar.test | RUN | 1.423005 | 8.105178 | 6.414748 | 0.002344 | 0.002394 | 0.002473 |
| test_skip.test | RUN | 1.620771 | 8.220664 | 7.280175 | 0.002524 | 0.002216 | 0.002227 |
| multiple_defs.test | LINK | 2.682953 | 14.805854 | 12.468463 | — | — | — |
| test_basic_regex.test | COMPILE | 0.521249 | 1.126995 | 1.522091 | — | — | — |
| test_match_results.test | COMPILE | 0.352832 | 0.756551 | 1.051744 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.352584 | 0.759639 | 1.074303 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.532236 | 1.223285 | 1.540735 | — | — | — |
| test_regex_constants.test | COMPILE | 0.027764 | 0.049335 | 0.054769 | — | — | — |
| test_regex_error.test | COMPILE | 0.192819 | 0.414338 | 0.554172 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.344596 | 0.758491 | 1.012262 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.465721 | 1.242177 | 1.399126 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.346898 | 0.774410 | 0.981946 | — | — | — |
| test_regex_traits.test | COMPILE | 0.199074 | 0.409112 | 0.528922 | — | — | — |
| test_sub_match.test | COMPILE | 0.158517 | 0.332556 | 0.382622 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.093× | 1.091×, 1.096× | 0.997× |
| clang | 0.976× | 0.982×, 0.970× | 1.017× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.004842s | 0.006472s | 0.004889s | byte equality observed |
| c_traits_u.test | 3 | 0.005267s | 0.006878s | 0.005192s | byte equality observed |
| misc1.test | 10 | 0.001533s | 0.001565s | 0.001520s | byte equality observed |
| misc2.test | 8 | 0.001424s | 0.001452s | 0.001374s | byte equality observed |
| regress.test | 3 | 0.005870s | 0.007316s | 0.005549s | byte equality observed |
| regress_u.test | 3 | 0.006067s | 0.007479s | 0.005779s | byte equality observed |
| test1.test | 10 | 0.001327s | 0.001338s | 0.001273s | byte equality observed |
| test10.test | 10 | 0.001296s | 0.001299s | 0.001262s | byte equality observed |
| test10u.test | 10 | 0.001315s | 0.001310s | 0.001285s | byte equality observed |
| test11.test | 10 | 0.001326s | 0.001308s | 0.001287s | byte equality observed |
| test11u.test | 10 | 0.001315s | 0.001274s | 0.001307s | byte equality observed |
| test1u.test | 10 | 0.001319s | 0.001304s | 0.001289s | byte equality observed |
| test2.test | 10 | 0.001329s | 0.001358s | 0.001283s | byte equality observed |
| test2u.test | 10 | 0.001313s | 0.001376s | 0.001312s | byte equality observed |
| test3.test | 10 | 0.001352s | 0.001346s | 0.001338s | byte equality observed |
| test3u.test | 10 | 0.001350s | 0.001349s | 0.001320s | byte equality observed |
| test4.test | 10 | 0.001318s | 0.001320s | 0.001284s | byte equality observed |
| test4u.test | 10 | 0.001338s | 0.001302s | 0.001278s | byte equality observed |
| test5.test | 10 | 0.001306s | 0.001343s | 0.001303s | byte equality observed |
| test5u.test | 10 | 0.001336s | 0.001329s | 0.001313s | byte equality observed |
| test6.test | 10 | 0.001289s | 0.001319s | 0.001302s | byte equality observed |
| test6u.test | 10 | 0.001313s | 0.001333s | 0.001308s | byte equality observed |
| test7.test | 10 | 0.001311s | 0.001324s | 0.001322s | byte equality observed |
| test7u.test | 10 | 0.001312s | 0.001340s | 0.001291s | byte equality observed |
| test8.test | 10 | 0.001320s | 0.001306s | 0.001305s | byte equality observed |
| test8u.test | 10 | 0.001340s | 0.001307s | 0.001302s | byte equality observed |
| test9.test | 10 | 0.001301s | 0.001321s | 0.001275s | byte equality observed |
| test9u.test | 6 | 0.001326s | 0.001330s | 0.001277s | byte equality observed |
| test_actions.test | 7 | 0.001532s | 0.001573s | 0.001501s | byte equality observed |
| test_assert.test | 10 | 0.001377s | 0.001372s | 0.001327s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001308s | 0.001328s | 0.001304s | byte equality observed |
| test_cycles.test | 10 | 0.001295s | 0.001332s | 0.001296s | byte equality observed |
| test_dynamic.test | 10 | 0.001290s | 0.001280s | 0.001296s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.001374s | 0.001379s | 0.001363s | byte equality observed |
| test_format.test | 10 | 0.001357s | 0.001351s | 0.001394s | byte equality observed |
| test_non_char.test | 10 | 0.001326s | 0.001314s | 0.001298s | byte equality observed |
| test_skip.test | 10 | 0.001304s | 0.001276s | 0.001304s | byte equality observed |
| test_static.test | 10 | 0.001262s | 0.001297s | 0.001287s | byte equality observed |
| test_symbols.test | 10 | 0.001519s | 0.001531s | 0.001482s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
