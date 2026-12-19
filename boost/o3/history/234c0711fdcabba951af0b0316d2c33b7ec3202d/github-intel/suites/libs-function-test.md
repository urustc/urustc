# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.233577 | 1.356028 | 1.104332 | 0.001274 | 0.001277 | 0.001225 |
| function_test_no_rtti.test | RUN | 0.227978 | 1.343973 | 1.112233 | 0.001124 | 0.001322 | 0.001034 |
| function_n_test.test | RUN | 0.214570 | 1.102346 | 0.930182 | 0.001190 | 0.001264 | 0.001250 |
| allocator_test.test | RUN | 0.175058 | 0.613091 | 0.616319 | 0.001496 | 0.001225 | 0.001168 |
| stateless_test.test | RUN | 0.132145 | 0.320668 | 0.385605 | 0.001327 | 0.001351 | 0.001130 |
| lambda_test.test | RUN | 0.279878 | 0.799469 | 0.835855 | 0.001328 | 0.001277 | 0.001220 |
| function_test_fail1.test | COMPILE_FAIL | 0.100417 | 0.215397 | 0.261552 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.102243 | 0.219666 | 0.262968 | — | — | — |
| function_30.test | COMPILE | 0.103024 | 0.230139 | 0.268822 | — | — | — |
| function_30_repeat.test | COMPILE | 0.101664 | 0.227532 | 0.273494 | — | — | — |
| function_arith_cxx98.test | RUN | 0.139206 | 0.395459 | 0.419943 | 0.001304 | 0.001157 | 0.001195 |
| function_arith_portable.test | RUN | 0.137228 | 0.367461 | 0.390901 | 0.001132 | 0.001155 | 0.001124 |
| sum_avg_cxx98.test | RUN | 0.131826 | 0.322088 | 0.378326 | 0.001247 | 0.001272 | 0.001109 |
| sum_avg_portable.test | RUN | 0.129594 | 0.292477 | 0.362845 | 0.001373 | 0.001339 | 0.000944 |
| mem_fun_cxx98.test | RUN | 0.149027 | 0.461946 | 0.475629 | 0.001352 | 0.001236 | 0.001265 |
| mem_fun_portable.test | RUN | 0.148256 | 0.415128 | 0.439214 | 0.001162 | 0.001465 | 0.001003 |
| std_bind_cxx98.test | RUN | 0.132103 | 0.379187 | 0.412851 | 0.001139 | 0.001325 | 0.001049 |
| std_bind_portable.test | RUN | 0.134408 | 0.356342 | 0.382107 | 0.001319 | 0.001317 | 0.001040 |
| function_ref_cxx98.test | RUN | 0.129416 | 0.320458 | 0.377842 | 0.000922 | 0.001045 | 0.001123 |
| function_ref_portable.test | RUN | 0.128903 | 0.288669 | 0.361957 | 0.001131 | 0.001349 | 0.000746 |
| contains_test.test | RUN | 0.164460 | 0.613679 | 0.587470 | 0.001199 | 0.001289 | 0.000975 |
| contains2_test.test | RUN | 0.149400 | 0.445637 | 0.457525 | 0.001334 | 0.001225 | 0.000950 |
| nothrow_swap.test | RUN | 0.141097 | 0.417854 | 0.446403 | 0.001460 | 0.001224 | 0.001050 |
| rvalues_test.test | RUN | 0.158877 | 0.513369 | 0.513578 | 0.001286 | 0.001407 | 0.001031 |
| function_typeof_test.test | COMPILE | 0.103628 | 0.218893 | 0.267819 | — | — | — |
| result_arg_types_test.test | RUN | 0.150574 | 0.350203 | 0.458111 | 0.001342 | 0.001407 | 0.001115 |
| result_arg_n_types_test.test | RUN | 0.165505 | 0.382471 | 0.536098 | 0.001311 | 0.001272 | 0.001168 |
| test_bad_function_call_shared.test | RUN | 0.129912 | 0.318855 | 0.369793 | 0.001223 | 0.001206 | 0.001141 |
| test_bad_function_call_static.test | RUN | 0.132721 | 0.317380 | 0.382392 | 0.001409 | 0.001181 | 0.001015 |
| mixed_cxxstd_shared.test | RUN | 0.143313 | 0.384585 | 0.430683 | 0.001497 | 0.001348 | 0.001094 |
| mixed_cxxstd_static.test | RUN | 0.140520 | 0.383639 | 0.428846 | 0.001582 | 0.001283 | 0.001071 |
| mixed_cxxstd_shared_0x.test | RUN | 0.138926 | 0.383469 | 0.426858 | 0.001431 | 0.001462 | 0.001220 |
| mixed_cxxstd_static_0x.test | RUN | 0.139307 | 0.384928 | 0.425631 | 0.001163 | 0.001407 | 0.001182 |
| mixed_cxxstd_shared_14.test | RUN | 0.140610 | 0.378041 | 0.433570 | 0.001646 | 0.001302 | 0.001180 |
| mixed_cxxstd_static_14.test | RUN | 0.139030 | 0.380761 | 0.429370 | 0.001375 | 0.001400 | 0.001086 |
| return_function_shared.test | RUN | 0.136839 | 0.379726 | 0.422571 | 0.001306 | 0.001386 | 0.001126 |
| return_function_static.test | RUN | 0.138344 | 0.386185 | 0.416163 | 0.001487 | 0.001183 | 0.001038 |
| return_function_shared_0x.test | RUN | 0.137547 | 0.386966 | 0.425069 | 0.001272 | 0.001486 | 0.001270 |
| return_function_static_0x.test | RUN | 0.138505 | 0.382946 | 0.419308 | 0.001280 | 0.001212 | 0.001261 |
| return_function_shared_14.test | RUN | 0.139210 | 0.384157 | 0.414911 | 0.001484 | 0.001444 | 0.001230 |
| return_function_static_14.test | RUN | 0.137489 | 0.385358 | 0.426850 | 0.001189 | 0.001374 | 0.001150 |
| quick.test | RUN | 0.142199 | 0.391388 | 0.405860 | 0.001394 | 0.001227 | 0.001039 |
| issue_42.test | COMPILE | 0.110112 | 0.245347 | 0.281394 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.181905 | 0.524667 | 0.612732 | 0.001319 | 0.001287 | 0.001174 |
| contains_test_no_rtti.test | RUN | 0.166070 | 0.608493 | 0.598126 | 0.001461 | 0.000846 | 0.000784 |
| contains2_test_no_rtti.test | RUN | 0.147008 | 0.453429 | 0.471726 | 0.001012 | 0.001312 | 0.001076 |
| contains3_test.test | RUN | 0.137053 | 0.344374 | 0.405289 | 0.001143 | 0.001274 | 0.000998 |
| contains3_test_no_rtti.test | RUN | 0.093393 | 0.296832 | 0.277075 | 0.001074 | 0.000935 | 0.000840 |
| issue_53.test | COMPILE | 0.083610 | 0.200452 | 0.200252 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.977× | 0.972×, 0.982× | 0.975× |
| clang | 0.992× | 0.990×, 0.994× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000729s | 0.000733s | 0.000754s | byte equality observed |
| contains2_test.test | 10 | 0.000728s | 0.000732s | 0.000746s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000738s | 0.000738s | 0.000739s | byte equality observed |
| contains3_test.test | 10 | 0.000716s | 0.000722s | 0.000730s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000720s | 0.000731s | 0.000727s | byte equality observed |
| contains_test.test | 10 | 0.000725s | 0.000720s | 0.000732s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000740s | 0.000710s | 0.000724s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000722s | 0.000700s | 0.000714s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000739s | 0.000719s | 0.000741s | byte equality observed |
| function_arith_portable.test | 10 | 0.000735s | 0.000716s | 0.000738s | byte equality observed |
| function_n_test.test | 10 | 0.000743s | 0.000726s | 0.000738s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000713s | 0.000701s | 0.000719s | byte equality observed |
| function_ref_portable.test | 10 | 0.000709s | 0.000681s | 0.000717s | byte equality observed |
| function_test.test | 10 | 0.000774s | 0.000744s | 0.000781s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000767s | 0.000745s | 0.000783s | byte equality observed |
| lambda_test.test | 10 | 0.000748s | 0.000735s | 0.000741s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000790s | 0.000731s | 0.000734s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000805s | 0.000734s | 0.000730s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000853s | 0.000801s | 0.000788s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000858s | 0.000806s | 0.000794s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000846s | 0.000786s | 0.000834s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000795s | 0.000772s | 0.000809s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000821s | 0.000770s | 0.000815s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000806s | 0.000783s | 0.000812s | byte equality observed |
| nothrow_swap.test | 10 | 0.000811s | 0.000780s | 0.000784s | byte equality observed |
| quick.test | 10 | 0.000800s | 0.000796s | 0.000823s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000788s | 0.000768s | 0.000799s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000803s | 0.000795s | 0.000818s | byte equality observed |
| return_function_shared.test | 10 | 0.000848s | 0.000829s | 0.000855s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000866s | 0.000846s | 0.000871s | byte equality observed |
| return_function_shared_14.test | 10 | 0.000846s | 0.000843s | 0.000847s | byte equality observed |
| return_function_static.test | 10 | 0.000813s | 0.000789s | 0.000797s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000791s | 0.000775s | 0.000818s | byte equality observed |
| return_function_static_14.test | 10 | 0.000803s | 0.000788s | 0.000793s | byte equality observed |
| rvalues_test.test | 10 | 0.000785s | 0.000783s | 0.000837s | byte equality observed |
| stateless_test.test | 10 | 0.000776s | 0.000765s | 0.000802s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000766s | 0.000796s | 0.000776s | byte equality observed |
| std_bind_portable.test | 10 | 0.000801s | 0.000736s | 0.000783s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000779s | 0.000754s | 0.000769s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000755s | 0.000743s | 0.000762s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.000846s | 0.000854s | 0.000854s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000798s | 0.000809s | 0.000777s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
