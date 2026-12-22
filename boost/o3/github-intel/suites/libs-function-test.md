# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.252337 | 1.363421 | 1.150540 | 0.001472 | 0.001350 | 0.001063 |
| function_test_no_rtti.test | RUN | 0.247047 | 1.347443 | 1.140424 | 0.001440 | 0.001388 | 0.001062 |
| function_n_test.test | RUN | 0.230408 | 1.099320 | 0.953109 | 0.001392 | 0.001155 | 0.001221 |
| allocator_test.test | RUN | 0.184548 | 0.618929 | 0.636682 | 0.001654 | 0.001181 | 0.001269 |
| stateless_test.test | RUN | 0.136181 | 0.324423 | 0.399160 | 0.001440 | 0.001210 | 0.001256 |
| lambda_test.test | RUN | 0.294415 | 0.787909 | 0.845414 | 0.001458 | 0.001147 | 0.001139 |
| function_test_fail1.test | COMPILE_FAIL | 0.101977 | 0.216240 | 0.264581 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.106212 | 0.218642 | 0.265588 | — | — | — |
| function_30.test | COMPILE | 0.105342 | 0.230748 | 0.276604 | — | — | — |
| function_30_repeat.test | COMPILE | 0.107267 | 0.228379 | 0.281558 | — | — | — |
| function_arith_cxx98.test | RUN | 0.145020 | 0.397336 | 0.428377 | 0.001637 | 0.001044 | 0.001204 |
| function_arith_portable.test | RUN | 0.140104 | 0.365880 | 0.405966 | 0.001154 | 0.001270 | 0.001126 |
| sum_avg_cxx98.test | RUN | 0.134820 | 0.322536 | 0.371668 | 0.001165 | 0.001125 | 0.001264 |
| sum_avg_portable.test | RUN | 0.132795 | 0.292690 | 0.371318 | 0.001418 | 0.001121 | 0.001133 |
| mem_fun_cxx98.test | RUN | 0.139647 | 0.454252 | 0.482938 | 0.001408 | 0.001131 | 0.001226 |
| mem_fun_portable.test | RUN | 0.151242 | 0.416138 | 0.445541 | 0.001318 | 0.001179 | 0.001089 |
| std_bind_cxx98.test | RUN | 0.142816 | 0.382320 | 0.425059 | 0.001425 | 0.001327 | 0.001192 |
| std_bind_portable.test | RUN | 0.143966 | 0.353401 | 0.391673 | 0.001333 | 0.001186 | 0.001114 |
| function_ref_cxx98.test | RUN | 0.133220 | 0.314543 | 0.384960 | 0.001221 | 0.001128 | 0.001032 |
| function_ref_portable.test | RUN | 0.135777 | 0.308286 | 0.366112 | 0.001371 | 0.001230 | 0.000974 |
| contains_test.test | RUN | 0.168589 | 0.612074 | 0.607524 | 0.001338 | 0.001322 | 0.000989 |
| contains2_test.test | RUN | 0.150464 | 0.442577 | 0.474743 | 0.001326 | 0.001116 | 0.001127 |
| nothrow_swap.test | RUN | 0.145525 | 0.419919 | 0.448142 | 0.001261 | 0.001181 | 0.001273 |
| rvalues_test.test | RUN | 0.164811 | 0.502375 | 0.513559 | 0.001386 | 0.001139 | 0.001107 |
| function_typeof_test.test | COMPILE | 0.107184 | 0.222794 | 0.278971 | — | — | — |
| result_arg_types_test.test | RUN | 0.152945 | 0.350477 | 0.465250 | 0.001346 | 0.001210 | 0.001185 |
| result_arg_n_types_test.test | RUN | 0.164375 | 0.384176 | 0.539548 | 0.000968 | 0.001180 | 0.001087 |
| test_bad_function_call_shared.test | RUN | 0.138597 | 0.318628 | 0.383537 | 0.001391 | 0.001213 | 0.001330 |
| test_bad_function_call_static.test | RUN | 0.134454 | 0.327453 | 0.385633 | 0.001226 | 0.001185 | 0.001080 |
| mixed_cxxstd_shared.test | RUN | 0.145647 | 0.380103 | 0.432788 | 0.001424 | 0.001260 | 0.001279 |
| mixed_cxxstd_static.test | RUN | 0.141934 | 0.377203 | 0.441058 | 0.001230 | 0.001153 | 0.001105 |
| mixed_cxxstd_shared_0x.test | RUN | 0.141842 | 0.408038 | 0.437480 | 0.001265 | 0.001386 | 0.001310 |
| mixed_cxxstd_static_0x.test | RUN | 0.145669 | 0.379367 | 0.432353 | 0.001372 | 0.001222 | 0.001237 |
| mixed_cxxstd_shared_14.test | RUN | 0.146056 | 0.373267 | 0.433121 | 0.001495 | 0.001339 | 0.001312 |
| mixed_cxxstd_static_14.test | RUN | 0.144856 | 0.381921 | 0.446004 | 0.001402 | 0.001323 | 0.001141 |
| return_function_shared.test | RUN | 0.140681 | 0.382052 | 0.424791 | 0.001572 | 0.001258 | 0.001288 |
| return_function_static.test | RUN | 0.138753 | 0.387769 | 0.422546 | 0.000922 | 0.001209 | 0.001201 |
| return_function_shared_0x.test | RUN | 0.140682 | 0.384901 | 0.429231 | 0.001275 | 0.001449 | 0.001135 |
| return_function_static_0x.test | RUN | 0.139874 | 0.384874 | 0.416613 | 0.001257 | 0.001179 | 0.001168 |
| return_function_shared_14.test | RUN | 0.137521 | 0.385690 | 0.434629 | 0.001401 | 0.001327 | 0.001212 |
| return_function_static_14.test | RUN | 0.138874 | 0.389210 | 0.423591 | 0.001375 | 0.001223 | 0.001251 |
| quick.test | RUN | 0.148369 | 0.381086 | 0.411818 | 0.001341 | 0.001236 | 0.001242 |
| issue_42.test | COMPILE | 0.108087 | 0.245377 | 0.288132 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.182848 | 0.524129 | 0.622408 | 0.001294 | 0.001270 | 0.001128 |
| contains_test_no_rtti.test | RUN | 0.171941 | 0.605466 | 0.600410 | 0.001067 | 0.000859 | 0.001042 |
| contains2_test_no_rtti.test | RUN | 0.150411 | 0.448138 | 0.464276 | 0.001381 | 0.001274 | 0.000995 |
| contains3_test.test | RUN | 0.141203 | 0.344440 | 0.413637 | 0.001281 | 0.001148 | 0.001084 |
| contains3_test_no_rtti.test | RUN | 0.108776 | 0.290832 | 0.271808 | 0.001021 | 0.000893 | 0.000903 |
| issue_53.test | COMPILE | 0.086777 | 0.211961 | 0.199947 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.993× | 0.999×, 0.988× | 0.995× |
| clang | 0.985× | 0.983×, 0.986× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000737s | 0.000736s | 0.000758s | byte equality observed |
| contains2_test.test | 10 | 0.000727s | 0.000744s | 0.000727s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000734s | 0.000722s | 0.000748s | byte equality observed |
| contains3_test.test | 10 | 0.000746s | 0.000731s | 0.000732s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000735s | 0.000738s | 0.000738s | byte equality observed |
| contains_test.test | 10 | 0.000739s | 0.000728s | 0.000760s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000734s | 0.000733s | 0.000728s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000731s | 0.000718s | 0.000734s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000746s | 0.000720s | 0.000733s | byte equality observed |
| function_arith_portable.test | 10 | 0.000746s | 0.000732s | 0.000739s | byte equality observed |
| function_n_test.test | 10 | 0.000749s | 0.000731s | 0.000729s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000712s | 0.000695s | 0.000709s | byte equality observed |
| function_ref_portable.test | 10 | 0.000726s | 0.000693s | 0.000712s | byte equality observed |
| function_test.test | 10 | 0.000782s | 0.000770s | 0.000775s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000770s | 0.000759s | 0.000772s | byte equality observed |
| lambda_test.test | 10 | 0.000737s | 0.000731s | 0.000744s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000769s | 0.000766s | 0.000736s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000821s | 0.000781s | 0.000722s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000853s | 0.000851s | 0.000784s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000881s | 0.000857s | 0.000820s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000852s | 0.000839s | 0.000847s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000801s | 0.000787s | 0.000797s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000803s | 0.000788s | 0.000806s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000790s | 0.000796s | 0.000797s | byte equality observed |
| nothrow_swap.test | 10 | 0.000806s | 0.000818s | 0.000827s | byte equality observed |
| quick.test | 10 | 0.000797s | 0.000832s | 0.000799s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000785s | 0.000797s | 0.000803s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000793s | 0.000790s | 0.000798s | byte equality observed |
| return_function_shared.test | 10 | 0.000846s | 0.000836s | 0.000862s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000862s | 0.000849s | 0.000872s | byte equality observed |
| return_function_shared_14.test | 10 | 0.000864s | 0.000850s | 0.000845s | byte equality observed |
| return_function_static.test | 10 | 0.000825s | 0.000782s | 0.000834s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000818s | 0.000787s | 0.000793s | byte equality observed |
| return_function_static_14.test | 10 | 0.000821s | 0.000792s | 0.000816s | byte equality observed |
| rvalues_test.test | 10 | 0.000815s | 0.000795s | 0.000791s | byte equality observed |
| stateless_test.test | 10 | 0.000789s | 0.000794s | 0.000786s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000791s | 0.000789s | 0.000788s | byte equality observed |
| std_bind_portable.test | 10 | 0.000778s | 0.000765s | 0.000778s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000763s | 0.000759s | 0.000773s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000772s | 0.000750s | 0.000759s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.000849s | 0.000860s | 0.000859s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000831s | 0.000833s | 0.000814s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
