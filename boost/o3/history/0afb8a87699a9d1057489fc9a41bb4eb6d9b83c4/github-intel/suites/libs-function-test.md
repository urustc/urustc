# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.237811 | 1.388386 | 1.132380 | 0.001134 | 0.000896 | 0.001222 |
| function_test_no_rtti.test | RUN | 0.236060 | 1.366598 | 1.136839 | 0.001269 | 0.001422 | 0.001062 |
| function_n_test.test | RUN | 0.223895 | 1.114715 | 0.946240 | 0.001253 | 0.001272 | 0.001150 |
| allocator_test.test | RUN | 0.178360 | 0.625437 | 0.627380 | 0.001498 | 0.001329 | 0.001204 |
| stateless_test.test | RUN | 0.129218 | 0.326869 | 0.394310 | 0.001289 | 0.001230 | 0.001036 |
| lambda_test.test | RUN | 0.282618 | 0.817294 | 0.860552 | 0.001328 | 0.001359 | 0.001229 |
| function_test_fail1.test | COMPILE_FAIL | 0.098684 | 0.223027 | 0.265771 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.102047 | 0.224666 | 0.271677 | — | — | — |
| function_30.test | COMPILE | 0.101742 | 0.231510 | 0.275896 | — | — | — |
| function_30_repeat.test | COMPILE | 0.103694 | 0.234770 | 0.281541 | — | — | — |
| function_arith_cxx98.test | RUN | 0.137732 | 0.402953 | 0.424579 | 0.001367 | 0.001075 | 0.001121 |
| function_arith_portable.test | RUN | 0.132656 | 0.375561 | 0.399116 | 0.001346 | 0.001144 | 0.001100 |
| sum_avg_cxx98.test | RUN | 0.128601 | 0.320958 | 0.375182 | 0.001138 | 0.001305 | 0.001106 |
| sum_avg_portable.test | RUN | 0.129135 | 0.298049 | 0.369309 | 0.001148 | 0.001213 | 0.001217 |
| mem_fun_cxx98.test | RUN | 0.149489 | 0.461694 | 0.481600 | 0.001369 | 0.001252 | 0.001141 |
| mem_fun_portable.test | RUN | 0.145535 | 0.416194 | 0.447945 | 0.001248 | 0.001132 | 0.001137 |
| std_bind_cxx98.test | RUN | 0.136259 | 0.391874 | 0.421223 | 0.001127 | 0.001321 | 0.001032 |
| std_bind_portable.test | RUN | 0.139860 | 0.363275 | 0.388814 | 0.001187 | 0.001217 | 0.001034 |
| function_ref_cxx98.test | RUN | 0.128589 | 0.323808 | 0.373684 | 0.001431 | 0.001164 | 0.001055 |
| function_ref_portable.test | RUN | 0.127129 | 0.293289 | 0.362805 | 0.001187 | 0.001153 | 0.001119 |
| contains_test.test | RUN | 0.164148 | 0.632128 | 0.597022 | 0.001027 | 0.001373 | 0.001225 |
| contains2_test.test | RUN | 0.139018 | 0.455801 | 0.459496 | 0.001292 | 0.001508 | 0.001044 |
| nothrow_swap.test | RUN | 0.139597 | 0.428629 | 0.443870 | 0.001456 | 0.001333 | 0.001183 |
| rvalues_test.test | RUN | 0.158057 | 0.515973 | 0.517693 | 0.001218 | 0.001220 | 0.001081 |
| function_typeof_test.test | COMPILE | 0.104541 | 0.229556 | 0.265726 | — | — | — |
| result_arg_types_test.test | RUN | 0.146373 | 0.357490 | 0.463347 | 0.001132 | 0.001336 | 0.001097 |
| result_arg_n_types_test.test | RUN | 0.162116 | 0.393487 | 0.541752 | 0.001306 | 0.001284 | 0.001183 |
| test_bad_function_call_shared.test | RUN | 0.131284 | 0.325467 | 0.387074 | 0.001398 | 0.001271 | 0.001178 |
| test_bad_function_call_static.test | RUN | 0.130283 | 0.324427 | 0.375406 | 0.001258 | 0.001313 | 0.001246 |
| mixed_cxxstd_shared.test | RUN | 0.138309 | 0.390547 | 0.438046 | 0.001262 | 0.001386 | 0.001212 |
| mixed_cxxstd_static.test | RUN | 0.140240 | 0.389327 | 0.439390 | 0.001289 | 0.001182 | 0.001050 |
| mixed_cxxstd_shared_0x.test | RUN | 0.138960 | 0.393775 | 0.428800 | 0.001397 | 0.001386 | 0.001236 |
| mixed_cxxstd_static_0x.test | RUN | 0.141559 | 0.390969 | 0.439099 | 0.001268 | 0.001409 | 0.001043 |
| mixed_cxxstd_shared_14.test | RUN | 0.141023 | 0.386043 | 0.428507 | 0.001261 | 0.001353 | 0.001151 |
| mixed_cxxstd_static_14.test | RUN | 0.138492 | 0.393465 | 0.432435 | 0.001260 | 0.001308 | 0.001260 |
| return_function_shared.test | RUN | 0.136145 | 0.392135 | 0.426911 | 0.001355 | 0.001450 | 0.001205 |
| return_function_static.test | RUN | 0.134754 | 0.394743 | 0.437293 | 0.001332 | 0.001354 | 0.001115 |
| return_function_shared_0x.test | RUN | 0.137930 | 0.397716 | 0.426090 | 0.001227 | 0.001508 | 0.001260 |
| return_function_static_0x.test | RUN | 0.133257 | 0.393194 | 0.421452 | 0.001298 | 0.001132 | 0.001080 |
| return_function_shared_14.test | RUN | 0.136071 | 0.391016 | 0.427312 | 0.001367 | 0.001376 | 0.001172 |
| return_function_static_14.test | RUN | 0.138145 | 0.389146 | 0.432330 | 0.001275 | 0.001371 | 0.001171 |
| quick.test | RUN | 0.142844 | 0.392746 | 0.415436 | 0.001282 | 0.001345 | 0.001190 |
| issue_42.test | COMPILE | 0.107928 | 0.251834 | 0.297152 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.180047 | 0.540475 | 0.632157 | 0.001134 | 0.001386 | 0.001204 |
| contains_test_no_rtti.test | RUN | 0.163866 | 0.618266 | 0.610159 | 0.001163 | 0.001195 | 0.001050 |
| contains2_test_no_rtti.test | RUN | 0.147559 | 0.453940 | 0.474235 | 0.001242 | 0.001256 | 0.000741 |
| contains3_test.test | RUN | 0.137701 | 0.354093 | 0.409398 | 0.001122 | 0.001328 | 0.000987 |
| contains3_test_no_rtti.test | RUN | 0.095438 | 0.299279 | 0.284929 | 0.000860 | 0.000900 | 0.000814 |
| issue_53.test | COMPILE | 0.086789 | 0.187736 | 0.199102 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 1.008×, 0.992× | 0.989× |
| clang | 0.980× | 0.974×, 0.985× | 0.992× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000761s | 0.000748s | 0.000752s | byte equality observed |
| contains2_test.test | 10 | 0.000747s | 0.000751s | 0.000731s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000755s | 0.000744s | 0.000720s | byte equality observed |
| contains3_test.test | 10 | 0.000744s | 0.000750s | 0.000740s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000738s | 0.000736s | 0.000713s | byte equality observed |
| contains_test.test | 10 | 0.000732s | 0.000753s | 0.000722s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000750s | 0.000740s | 0.000736s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000733s | 0.000747s | 0.000726s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000750s | 0.000767s | 0.000740s | byte equality observed |
| function_arith_portable.test | 10 | 0.000742s | 0.000761s | 0.000723s | byte equality observed |
| function_n_test.test | 10 | 0.000754s | 0.000755s | 0.000740s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000722s | 0.000724s | 0.000718s | byte equality observed |
| function_ref_portable.test | 10 | 0.000727s | 0.000741s | 0.000707s | byte equality observed |
| function_test.test | 10 | 0.000783s | 0.000790s | 0.000767s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000784s | 0.000788s | 0.000765s | byte equality observed |
| lambda_test.test | 10 | 0.000755s | 0.000776s | 0.000733s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000786s | 0.000808s | 0.000733s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000806s | 0.000829s | 0.000724s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000858s | 0.000890s | 0.000773s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000857s | 0.000877s | 0.000770s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000869s | 0.000873s | 0.000819s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000814s | 0.000829s | 0.000826s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000831s | 0.000831s | 0.000810s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000846s | 0.000830s | 0.000794s | byte equality observed |
| nothrow_swap.test | 10 | 0.000820s | 0.000840s | 0.000796s | byte equality observed |
| quick.test | 10 | 0.000840s | 0.000799s | 0.000794s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000813s | 0.000806s | 0.000811s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000817s | 0.000799s | 0.000812s | byte equality observed |
| return_function_shared.test | 10 | 0.000867s | 0.000859s | 0.000870s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000880s | 0.000877s | 0.000887s | byte equality observed |
| return_function_shared_14.test | 10 | 0.000867s | 0.000849s | 0.000864s | byte equality observed |
| return_function_static.test | 10 | 0.000811s | 0.000814s | 0.000834s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000815s | 0.000807s | 0.000825s | byte equality observed |
| return_function_static_14.test | 10 | 0.000832s | 0.000820s | 0.000819s | byte equality observed |
| rvalues_test.test | 10 | 0.000824s | 0.000830s | 0.000808s | byte equality observed |
| stateless_test.test | 10 | 0.000811s | 0.000810s | 0.000776s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000787s | 0.000793s | 0.000773s | byte equality observed |
| std_bind_portable.test | 10 | 0.000792s | 0.000797s | 0.000780s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000764s | 0.000793s | 0.000814s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000772s | 0.000801s | 0.000794s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.000858s | 0.000869s | 0.000862s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000828s | 0.000833s | 0.000843s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
