# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.870204 | 18.185920 | 14.728864 | 0.011773 | 0.014004 | 0.009997 |
| regress_u.test | RUN | 3.009906 | 18.736379 | 14.582334 | 0.011366 | 0.013739 | 0.010012 |
| c_traits.test | RUN | 2.909877 | 17.945250 | 13.960611 | 0.007768 | 0.011766 | 0.008572 |
| c_traits_u.test | RUN | 3.144229 | 18.535370 | 14.724368 | 0.009088 | 0.012703 | 0.008730 |
| test1.test | RUN | 1.088566 | 4.608178 | 4.396522 | 0.002917 | 0.003589 | 0.003357 |
| test2.test | RUN | 1.460708 | 6.597313 | 6.346999 | 0.003065 | 0.003442 | 0.003370 |
| test3.test | RUN | 1.439036 | 6.583546 | 6.427859 | 0.002964 | 0.003503 | 0.003172 |
| test4.test | RUN | 1.262223 | 5.416564 | 5.225113 | 0.003142 | 0.003344 | 0.003443 |
| test5.test | RUN | 1.343527 | 5.895237 | 5.678462 | 0.003288 | 0.003328 | 0.003502 |
| test6.test | RUN | 1.205814 | 4.979662 | 4.837543 | 0.003043 | 0.003472 | 0.003272 |
| test7.test | RUN | 1.163362 | 5.040485 | 4.892597 | 0.003269 | 0.003404 | 0.002875 |
| test8.test | RUN | 1.146434 | 4.923276 | 4.715292 | 0.002832 | 0.003337 | 0.003414 |
| test9.test | RUN | 1.246067 | 5.361371 | 5.270852 | 0.003244 | 0.003327 | 0.002978 |
| test10.test | RUN | 1.218905 | 5.040609 | 4.884979 | 0.002896 | 0.003428 | 0.003489 |
| test11.test | RUN | 1.184102 | 4.884433 | 4.827630 | 0.002900 | 0.003382 | 0.003102 |
| test1u.test | RUN | 1.080295 | 4.575278 | 4.154910 | 0.003088 | 0.003497 | 0.003182 |
| test2u.test | RUN | 1.475702 | 6.889111 | 6.539496 | 0.003406 | 0.003435 | 0.003312 |
| test3u.test | RUN | 1.469175 | 7.063577 | 6.687676 | 0.003123 | 0.003315 | 0.003333 |
| test4u.test | RUN | 1.278862 | 5.533512 | 5.279626 | 0.003288 | 0.003343 | 0.003325 |
| test5u.test | RUN | 1.357842 | 6.133275 | 5.904219 | 0.003131 | 0.003586 | 0.003452 |
| test6u.test | RUN | 1.270727 | 4.995022 | 5.050197 | 0.003236 | 0.003274 | 0.003000 |
| test7u.test | RUN | 1.208122 | 5.246348 | 5.101711 | 0.003145 | 0.003457 | 0.003438 |
| test8u.test | RUN | 1.168981 | 4.945448 | 4.753466 | 0.003343 | 0.003474 | 0.003494 |
| test9u.test | RUN | 1.285877 | 5.314145 | 5.388930 | 0.003432 | 0.003570 | 0.003440 |
| test10u.test | RUN | 1.253978 | 5.005106 | 4.977781 | 0.003266 | 0.003254 | 0.003452 |
| test11u.test | RUN | 1.240983 | 5.025864 | 5.186191 | 0.003455 | 0.003191 | 0.003392 |
| misc1.test | RUN | 2.217912 | 12.624613 | 10.961325 | 0.004342 | 0.004482 | 0.004429 |
| misc2.test | RUN | 2.207230 | 12.044292 | 10.763136 | 0.003633 | 0.003934 | 0.003917 |
| test_format.test | RUN | 2.296269 | 14.589922 | 12.089009 | 0.003420 | 0.003532 | 0.003508 |
| test_cycles.test | RUN | 1.075780 | 4.483543 | 3.966610 | 0.003314 | 0.003353 | 0.003488 |
| test_non_char.test | RUN | 1.904924 | 10.385630 | 9.072839 | 0.003450 | 0.003678 | 0.003478 |
| test_static.test | RUN | 0.970540 | 4.150179 | 3.643969 | 0.003401 | 0.003257 | 0.003259 |
| test_actions.test | RUN | 2.286774 | 12.595227 | 11.087264 | 0.004365 | 0.004452 | 0.004522 |
| test_assert.test | RUN | 1.363363 | 5.452324 | 5.231020 | 0.003295 | 0.003580 | 0.003577 |
| test_assert_with_placeholder.test | RUN | 1.292584 | 4.828507 | 4.656111 | 0.003312 | 0.002941 | 0.002973 |
| test_symbols.test | RUN | 2.479876 | 12.435170 | 12.469820 | 0.004708 | 0.004472 | 0.004866 |
| test_dynamic.test | RUN | 1.557294 | 8.230033 | 7.222014 | 0.003309 | 0.003193 | 0.003130 |
| test_dynamic_grammar.test | RUN | 1.586298 | 8.687746 | 7.249972 | 0.003617 | 0.003428 | 0.003416 |
| test_skip.test | RUN | 1.901220 | 9.095020 | 8.638318 | 0.003203 | 0.003461 | 0.003208 |
| multiple_defs.test | LINK | 3.066936 | 16.065348 | 14.126312 | — | — | — |
| test_basic_regex.test | COMPILE | 0.693255 | 1.334067 | 1.970304 | — | — | — |
| test_match_results.test | COMPILE | 0.471585 | 0.917684 | 1.310114 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.466662 | 0.933251 | 1.293187 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.676610 | 1.521022 | 1.942667 | — | — | — |
| test_regex_constants.test | COMPILE | 0.038107 | 0.067092 | 0.068379 | — | — | — |
| test_regex_error.test | COMPILE | 0.252556 | 0.513356 | 0.707894 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.453232 | 0.930331 | 1.271330 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.660324 | 1.486495 | 1.726370 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.408212 | 0.921942 | 1.254404 | — | — | — |
| test_regex_traits.test | COMPILE | 0.262194 | 0.496719 | 0.700195 | — | — | — |
| test_sub_match.test | COMPILE | 0.185800 | 0.339029 | 0.443094 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.089× | 1.085×, 1.093× | 1.009× |
| clang | 0.956× | 0.979×, 0.934× | 0.979× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.007221s | 0.010344s | 0.006359s | byte equality observed |
| c_traits_u.test | 3 | 0.007650s | 0.010852s | 0.007014s | byte equality observed |
| misc1.test | 7 | 0.002725s | 0.002722s | 0.002685s | byte equality observed |
| misc2.test | 8 | 0.002418s | 0.002341s | 0.002288s | byte equality observed |
| regress.test | 3 | 0.009455s | 0.011796s | 0.007741s | byte equality observed |
| regress_u.test | 3 | 0.009563s | 0.012025s | 0.008191s | byte equality observed |
| test1.test | 8 | 0.002145s | 0.002115s | 0.002076s | byte equality observed |
| test10.test | 8 | 0.002091s | 0.002065s | 0.002083s | byte equality observed |
| test10u.test | 8 | 0.002111s | 0.002062s | 0.002021s | byte equality observed |
| test11.test | 9 | 0.002083s | 0.002069s | 0.001991s | byte equality observed |
| test11u.test | 10 | 0.002086s | 0.002035s | 0.001986s | byte equality observed |
| test1u.test | 9 | 0.002099s | 0.002133s | 0.002032s | byte equality observed |
| test2.test | 10 | 0.002150s | 0.002115s | 0.002055s | byte equality observed |
| test2u.test | 10 | 0.002115s | 0.002136s | 0.002071s | byte equality observed |
| test3.test | 10 | 0.002109s | 0.002161s | 0.002071s | byte equality observed |
| test3u.test | 10 | 0.002151s | 0.002167s | 0.002088s | byte equality observed |
| test4.test | 10 | 0.002130s | 0.002137s | 0.002054s | byte equality observed |
| test4u.test | 10 | 0.002154s | 0.002100s | 0.002076s | byte equality observed |
| test5.test | 10 | 0.002135s | 0.002063s | 0.002085s | byte equality observed |
| test5u.test | 10 | 0.002140s | 0.002173s | 0.002093s | byte equality observed |
| test6.test | 10 | 0.002090s | 0.002111s | 0.002030s | byte equality observed |
| test6u.test | 10 | 0.002054s | 0.002121s | 0.002083s | byte equality observed |
| test7.test | 10 | 0.002136s | 0.002164s | 0.002043s | byte equality observed |
| test7u.test | 10 | 0.002130s | 0.002121s | 0.002070s | byte equality observed |
| test8.test | 10 | 0.002112s | 0.002106s | 0.002049s | byte equality observed |
| test8u.test | 10 | 0.002129s | 0.002093s | 0.002023s | byte equality observed |
| test9.test | 10 | 0.002105s | 0.002088s | 0.002055s | byte equality observed |
| test9u.test | 10 | 0.002122s | 0.002095s | 0.002076s | byte equality observed |
| test_actions.test | 8 | 0.002784s | 0.002771s | 0.002673s | byte equality observed |
| test_assert.test | 9 | 0.002243s | 0.002177s | 0.002200s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.002075s | 0.002014s | 0.002000s | byte equality observed |
| test_cycles.test | 10 | 0.002081s | 0.002099s | 0.002022s | byte equality observed |
| test_dynamic.test | 10 | 0.002097s | 0.002051s | 0.002061s | byte equality observed |
| test_dynamic_grammar.test | 8 | 0.002295s | 0.002244s | 0.002190s | byte equality observed |
| test_format.test | 10 | 0.002183s | 0.002141s | 0.002122s | byte equality observed |
| test_non_char.test | 10 | 0.002149s | 0.002087s | 0.002119s | byte equality observed |
| test_skip.test | 10 | 0.002032s | 0.002023s | 0.001942s | byte equality observed |
| test_static.test | 10 | 0.001884s | 0.001996s | 0.001870s | byte equality observed |
| test_symbols.test | 8 | 0.002577s | 0.002577s | 0.002471s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
