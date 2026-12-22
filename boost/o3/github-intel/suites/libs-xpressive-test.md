# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.580035 | 17.288148 | 12.495608 | 0.009022 | 0.010821 | 0.008192 |
| regress_u.test | RUN | 2.722240 | 17.715797 | 12.687146 | 0.008796 | 0.010692 | 0.008493 |
| c_traits.test | RUN | 2.614815 | 17.091591 | 12.091817 | 0.006930 | 0.009289 | 0.007162 |
| c_traits_u.test | RUN | 2.761422 | 17.565033 | 12.433038 | 0.007694 | 0.010138 | 0.007511 |
| test1.test | RUN | 0.900566 | 4.221560 | 3.578294 | 0.002031 | 0.002304 | 0.002031 |
| test2.test | RUN | 1.226749 | 6.100878 | 5.232110 | 0.002359 | 0.002413 | 0.002271 |
| test3.test | RUN | 1.202388 | 6.134243 | 5.440079 | 0.001898 | 0.002520 | 0.002086 |
| test4.test | RUN | 1.056743 | 4.982437 | 4.355481 | 0.001971 | 0.002599 | 0.002365 |
| test5.test | RUN | 1.121458 | 5.404276 | 4.689997 | 0.002151 | 0.002498 | 0.002195 |
| test6.test | RUN | 0.994289 | 4.619681 | 4.016342 | 0.001855 | 0.002443 | 0.002031 |
| test7.test | RUN | 0.965971 | 4.701032 | 3.970978 | 0.002235 | 0.002378 | 0.002159 |
| test8.test | RUN | 0.946192 | 4.524617 | 3.869160 | 0.002030 | 0.002376 | 0.002130 |
| test9.test | RUN | 1.046533 | 4.973489 | 4.346246 | 0.002143 | 0.002488 | 0.001964 |
| test10.test | RUN | 1.001014 | 4.671489 | 4.015484 | 0.002030 | 0.002257 | 0.002051 |
| test11.test | RUN | 0.975123 | 4.480489 | 3.959670 | 0.002129 | 0.002436 | 0.002131 |
| test1u.test | RUN | 0.889584 | 4.241463 | 3.425252 | 0.002398 | 0.002543 | 0.002035 |
| test2u.test | RUN | 1.251113 | 6.264059 | 5.383029 | 0.002085 | 0.002454 | 0.002045 |
| test3u.test | RUN | 1.228988 | 6.441110 | 5.493034 | 0.002316 | 0.002417 | 0.002257 |
| test4u.test | RUN | 1.063557 | 5.018264 | 4.325443 | 0.002166 | 0.002619 | 0.002067 |
| test5u.test | RUN | 1.139615 | 5.580997 | 4.888716 | 0.002248 | 0.002613 | 0.001983 |
| test6u.test | RUN | 1.033179 | 4.649862 | 3.973049 | 0.002301 | 0.002395 | 0.002125 |
| test7u.test | RUN | 1.013491 | 4.836721 | 4.045968 | 0.002154 | 0.002424 | 0.002290 |
| test8u.test | RUN | 0.968691 | 4.525968 | 3.848933 | 0.002317 | 0.002561 | 0.002235 |
| test9u.test | RUN | 1.045521 | 4.896781 | 4.428930 | 0.002042 | 0.002417 | 0.002268 |
| test10u.test | RUN | 1.039074 | 4.622853 | 3.890816 | 0.002100 | 0.002519 | 0.001989 |
| test11u.test | RUN | 1.032682 | 4.574482 | 4.055325 | 0.002435 | 0.002403 | 0.002035 |
| misc1.test | RUN | 1.982523 | 11.951388 | 9.148510 | 0.002570 | 0.002878 | 0.002787 |
| misc2.test | RUN | 1.883559 | 11.310190 | 8.929096 | 0.002723 | 0.002555 | 0.002310 |
| test_format.test | RUN | 2.050545 | 14.056677 | 10.190932 | 0.002339 | 0.002752 | 0.002488 |
| test_cycles.test | RUN | 0.863996 | 4.084437 | 3.192231 | 0.002007 | 0.002337 | 0.002063 |
| test_non_char.test | RUN | 1.672917 | 9.689458 | 7.582250 | 0.002553 | 0.002696 | 0.002301 |
| test_static.test | RUN | 0.796943 | 3.784514 | 2.857501 | 0.002303 | 0.002473 | 0.002102 |
| test_actions.test | RUN | 1.997395 | 11.599326 | 9.353245 | 0.002511 | 0.003047 | 0.002635 |
| test_assert.test | RUN | 1.147595 | 4.898335 | 4.171971 | 0.002173 | 0.002444 | 0.002106 |
| test_assert_with_placeholder.test | RUN | 1.070101 | 4.488565 | 3.826324 | 0.002081 | 0.002578 | 0.002030 |
| test_symbols.test | RUN | 2.099282 | 11.427971 | 10.290257 | 0.002494 | 0.002890 | 0.002324 |
| test_dynamic.test | RUN | 1.357877 | 7.678412 | 6.190512 | 0.002154 | 0.002486 | 0.002113 |
| test_dynamic_grammar.test | RUN | 1.410558 | 8.144374 | 6.140834 | 0.002514 | 0.002561 | 0.002326 |
| test_skip.test | RUN | 1.630115 | 8.244097 | 7.188523 | 0.002092 | 0.002211 | 0.001909 |
| multiple_defs.test | LINK | 2.672579 | 15.053243 | 11.910071 | — | — | — |
| test_basic_regex.test | COMPILE | 0.517229 | 1.141568 | 1.446257 | — | — | — |
| test_match_results.test | COMPILE | 0.345265 | 0.762526 | 1.007336 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.351061 | 0.773238 | 0.982187 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.530999 | 1.260012 | 1.497594 | — | — | — |
| test_regex_constants.test | COMPILE | 0.027680 | 0.050447 | 0.051889 | — | — | — |
| test_regex_error.test | COMPILE | 0.195283 | 0.420627 | 0.526766 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.347703 | 0.775635 | 0.954666 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.488356 | 1.271150 | 1.348069 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.317187 | 0.782574 | 0.941829 | — | — | — |
| test_regex_traits.test | COMPILE | 0.199333 | 0.417154 | 0.500230 | — | — | — |
| test_sub_match.test | COMPILE | 0.166873 | 0.335526 | 0.247828 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.094× | 1.094×, 1.095× | 1.010× |
| clang | 0.972× | 0.967×, 0.976× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 4 | 0.004871s | 0.006402s | 0.004893s | byte equality observed |
| c_traits_u.test | 3 | 0.005144s | 0.006813s | 0.005077s | byte equality observed |
| misc1.test | 10 | 0.001557s | 0.001541s | 0.001518s | byte equality observed |
| misc2.test | 10 | 0.001392s | 0.001371s | 0.001349s | byte equality observed |
| regress.test | 3 | 0.005865s | 0.007259s | 0.005451s | byte equality observed |
| regress_u.test | 3 | 0.006035s | 0.007460s | 0.005712s | byte equality observed |
| test1.test | 10 | 0.001323s | 0.001281s | 0.001278s | byte equality observed |
| test10.test | 10 | 0.001253s | 0.001284s | 0.001253s | byte equality observed |
| test10u.test | 10 | 0.001275s | 0.001255s | 0.001273s | byte equality observed |
| test11.test | 10 | 0.001254s | 0.001261s | 0.001266s | byte equality observed |
| test11u.test | 10 | 0.001298s | 0.001291s | 0.001254s | byte equality observed |
| test1u.test | 10 | 0.001290s | 0.001283s | 0.001246s | byte equality observed |
| test2.test | 10 | 0.001334s | 0.001308s | 0.001321s | byte equality observed |
| test2u.test | 10 | 0.001320s | 0.001341s | 0.001340s | byte equality observed |
| test3.test | 10 | 0.001320s | 0.001311s | 0.001285s | byte equality observed |
| test3u.test | 10 | 0.001324s | 0.001331s | 0.001310s | byte equality observed |
| test4.test | 10 | 0.001300s | 0.001289s | 0.001303s | byte equality observed |
| test4u.test | 10 | 0.001293s | 0.001293s | 0.001286s | byte equality observed |
| test5.test | 10 | 0.001306s | 0.001315s | 0.001266s | byte equality observed |
| test5u.test | 10 | 0.001297s | 0.001316s | 0.001317s | byte equality observed |
| test6.test | 10 | 0.001298s | 0.001298s | 0.001231s | byte equality observed |
| test6u.test | 10 | 0.001288s | 0.001284s | 0.001289s | byte equality observed |
| test7.test | 10 | 0.001287s | 0.001315s | 0.001267s | byte equality observed |
| test7u.test | 10 | 0.001279s | 0.001324s | 0.001277s | byte equality observed |
| test8.test | 10 | 0.001283s | 0.001313s | 0.001262s | byte equality observed |
| test8u.test | 10 | 0.001271s | 0.001302s | 0.001262s | byte equality observed |
| test9.test | 10 | 0.001278s | 0.001270s | 0.001271s | byte equality observed |
| test9u.test | 10 | 0.001287s | 0.001320s | 0.001257s | byte equality observed |
| test_actions.test | 10 | 0.001524s | 0.001513s | 0.001538s | byte equality observed |
| test_assert.test | 10 | 0.001353s | 0.001366s | 0.001342s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001263s | 0.001276s | 0.001243s | byte equality observed |
| test_cycles.test | 10 | 0.001282s | 0.001297s | 0.001278s | byte equality observed |
| test_dynamic.test | 10 | 0.001320s | 0.001270s | 0.001269s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.001374s | 0.001333s | 0.001353s | byte equality observed |
| test_format.test | 10 | 0.001340s | 0.001354s | 0.001333s | byte equality observed |
| test_non_char.test | 10 | 0.001311s | 0.001325s | 0.001289s | byte equality observed |
| test_skip.test | 10 | 0.001294s | 0.001273s | 0.001266s | byte equality observed |
| test_static.test | 10 | 0.001276s | 0.001259s | 0.001271s | byte equality observed |
| test_symbols.test | 10 | 0.001471s | 0.001448s | 0.001444s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
