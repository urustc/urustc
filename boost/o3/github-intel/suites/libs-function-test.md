# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.231580 | 1.328928 | 1.117036 | 0.001059 | 0.001155 | 0.000999 |
| function_test_no_rtti.test | RUN | 0.229155 | 1.330299 | 1.111552 | 0.000999 | 0.001276 | 0.001196 |
| function_n_test.test | RUN | 0.216681 | 1.079358 | 0.928025 | 0.001225 | 0.001402 | 0.001137 |
| allocator_test.test | RUN | 0.173899 | 0.610434 | 0.609420 | 0.001369 | 0.001257 | 0.001052 |
| stateless_test.test | RUN | 0.124438 | 0.313079 | 0.378889 | 0.001291 | 0.001135 | 0.001000 |
| lambda_test.test | RUN | 0.270808 | 0.781053 | 0.839682 | 0.001240 | 0.001195 | 0.001176 |
| function_test_fail1.test | COMPILE_FAIL | 0.093209 | 0.207455 | 0.263703 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.094980 | 0.212348 | 0.265188 | — | — | — |
| function_30.test | COMPILE | 0.096199 | 0.227215 | 0.269186 | — | — | — |
| function_30_repeat.test | COMPILE | 0.096178 | 0.221488 | 0.276340 | — | — | — |
| function_arith_cxx98.test | RUN | 0.127498 | 0.386588 | 0.424907 | 0.001182 | 0.001142 | 0.001213 |
| function_arith_portable.test | RUN | 0.127155 | 0.363112 | 0.394091 | 0.001028 | 0.001180 | 0.001056 |
| sum_avg_cxx98.test | RUN | 0.124475 | 0.313314 | 0.382066 | 0.001142 | 0.001259 | 0.001030 |
| sum_avg_portable.test | RUN | 0.121447 | 0.286187 | 0.370079 | 0.001141 | 0.001118 | 0.001048 |
| mem_fun_cxx98.test | RUN | 0.142182 | 0.453817 | 0.488693 | 0.001222 | 0.001231 | 0.001165 |
| mem_fun_portable.test | RUN | 0.139341 | 0.414631 | 0.458848 | 0.001135 | 0.001073 | 0.001136 |
| std_bind_cxx98.test | RUN | 0.130599 | 0.376059 | 0.420524 | 0.001112 | 0.001314 | 0.001149 |
| std_bind_portable.test | RUN | 0.129458 | 0.347065 | 0.397052 | 0.001065 | 0.001244 | 0.001216 |
| function_ref_cxx98.test | RUN | 0.125120 | 0.315938 | 0.382794 | 0.001178 | 0.001145 | 0.000846 |
| function_ref_portable.test | RUN | 0.120034 | 0.280348 | 0.367779 | 0.001155 | 0.001093 | 0.001017 |
| contains_test.test | RUN | 0.154327 | 0.600859 | 0.600582 | 0.001034 | 0.001269 | 0.001150 |
| contains2_test.test | RUN | 0.139463 | 0.433434 | 0.469704 | 0.001093 | 0.001189 | 0.001136 |
| nothrow_swap.test | RUN | 0.125567 | 0.407457 | 0.458934 | 0.001104 | 0.001032 | 0.001031 |
| rvalues_test.test | RUN | 0.152638 | 0.503769 | 0.530966 | 0.001167 | 0.001132 | 0.001017 |
| function_typeof_test.test | COMPILE | 0.098327 | 0.213499 | 0.274409 | — | — | — |
| result_arg_types_test.test | RUN | 0.137538 | 0.336580 | 0.469733 | 0.001046 | 0.001052 | 0.001157 |
| result_arg_n_types_test.test | RUN | 0.148929 | 0.375670 | 0.543091 | 0.001064 | 0.001067 | 0.001101 |
| test_bad_function_call_shared.test | RUN | 0.116503 | 0.317655 | 0.384696 | 0.001254 | 0.001313 | 0.001189 |
| test_bad_function_call_static.test | RUN | 0.124182 | 0.309528 | 0.386722 | 0.001340 | 0.001142 | 0.001251 |
| mixed_cxxstd_shared.test | RUN | 0.130453 | 0.371863 | 0.430411 | 0.001347 | 0.001330 | 0.001306 |
| mixed_cxxstd_static.test | RUN | 0.129786 | 0.380580 | 0.437450 | 0.001226 | 0.001172 | 0.001106 |
| mixed_cxxstd_shared_0x.test | RUN | 0.130312 | 0.371480 | 0.430837 | 0.001243 | 0.001345 | 0.001182 |
| mixed_cxxstd_static_0x.test | RUN | 0.129938 | 0.367947 | 0.427939 | 0.001032 | 0.001188 | 0.001161 |
| mixed_cxxstd_shared_14.test | RUN | 0.132968 | 0.372176 | 0.434564 | 0.001360 | 0.001205 | 0.001299 |
| mixed_cxxstd_static_14.test | RUN | 0.129464 | 0.369784 | 0.430581 | 0.001103 | 0.001131 | 0.001298 |
| return_function_shared.test | RUN | 0.129990 | 0.377385 | 0.423799 | 0.001348 | 0.001207 | 0.001321 |
| return_function_static.test | RUN | 0.129622 | 0.375754 | 0.423998 | 0.001190 | 0.001073 | 0.001213 |
| return_function_shared_0x.test | RUN | 0.129371 | 0.376893 | 0.427925 | 0.001179 | 0.001195 | 0.001271 |
| return_function_static_0x.test | RUN | 0.133867 | 0.368543 | 0.430003 | 0.001164 | 0.001134 | 0.001260 |
| return_function_shared_14.test | RUN | 0.126456 | 0.383128 | 0.418450 | 0.001227 | 0.001213 | 0.001149 |
| return_function_static_14.test | RUN | 0.129680 | 0.373656 | 0.422208 | 0.001083 | 0.001077 | 0.001136 |
| quick.test | RUN | 0.129676 | 0.378134 | 0.425168 | 0.001073 | 0.001199 | 0.001226 |
| issue_42.test | COMPILE | 0.098986 | 0.240220 | 0.286662 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.164011 | 0.515231 | 0.627272 | 0.001345 | 0.001132 | 0.001066 |
| contains_test_no_rtti.test | RUN | 0.150675 | 0.596092 | 0.604165 | 0.001133 | 0.000833 | 0.000816 |
| contains2_test_no_rtti.test | RUN | 0.141672 | 0.443243 | 0.462796 | 0.001030 | 0.001078 | 0.001026 |
| contains3_test.test | RUN | 0.128170 | 0.338391 | 0.408540 | 0.001019 | 0.001218 | 0.001102 |
| contains3_test_no_rtti.test | RUN | 0.085643 | 0.287710 | 0.286875 | 0.000760 | 0.000829 | 0.000870 |
| issue_53.test | COMPILE | 0.075784 | 0.203441 | 0.200306 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.997× | 0.994×, 1.001× | 1.013× |
| clang | 0.990× | 0.997×, 0.983× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000750s | 0.000754s | 0.000735s | byte equality observed |
| contains2_test.test | 10 | 0.000741s | 0.000744s | 0.000725s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000723s | 0.000720s | 0.000729s | byte equality observed |
| contains3_test.test | 10 | 0.000731s | 0.000735s | 0.000723s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000704s | 0.000721s | 0.000714s | byte equality observed |
| contains_test.test | 10 | 0.000730s | 0.000729s | 0.000740s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000732s | 0.000714s | 0.000738s | byte equality observed |
| fn_eq_bind_test.test | 5 | 0.000714s | 0.000711s | 0.000731s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000736s | 0.000725s | 0.000735s | byte equality observed |
| function_arith_portable.test | 10 | 0.000730s | 0.000726s | 0.000723s | byte equality observed |
| function_n_test.test | 10 | 0.000727s | 0.000710s | 0.000736s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000699s | 0.000696s | 0.000706s | byte equality observed |
| function_ref_portable.test | 10 | 0.000708s | 0.000694s | 0.000702s | byte equality observed |
| function_test.test | 10 | 0.000756s | 0.000751s | 0.000751s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000757s | 0.000748s | 0.000761s | byte equality observed |
| lambda_test.test | 10 | 0.000740s | 0.000708s | 0.000736s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000736s | 0.000725s | 0.000718s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000751s | 0.000717s | 0.000728s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000796s | 0.000767s | 0.000768s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000841s | 0.000764s | 0.000773s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000833s | 0.000763s | 0.000764s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000805s | 0.000810s | 0.000726s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000803s | 0.000813s | 0.000757s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000801s | 0.000795s | 0.000800s | byte equality observed |
| nothrow_swap.test | 10 | 0.000808s | 0.000788s | 0.000814s | byte equality observed |
| quick.test | 10 | 0.000804s | 0.000802s | 0.000774s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000787s | 0.000784s | 0.000760s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000782s | 0.000817s | 0.000763s | byte equality observed |
| return_function_shared.test | 10 | 0.000841s | 0.000838s | 0.000853s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000850s | 0.000854s | 0.000865s | byte equality observed |
| return_function_shared_14.test | 10 | 0.000836s | 0.000884s | 0.000826s | byte equality observed |
| return_function_static.test | 10 | 0.000817s | 0.000795s | 0.000804s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000803s | 0.000789s | 0.000799s | byte equality observed |
| return_function_static_14.test | 10 | 0.000776s | 0.000816s | 0.000824s | byte equality observed |
| rvalues_test.test | 10 | 0.000797s | 0.000816s | 0.000799s | byte equality observed |
| stateless_test.test | 10 | 0.000783s | 0.000784s | 0.000787s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000771s | 0.000800s | 0.000815s | byte equality observed |
| std_bind_portable.test | 10 | 0.000785s | 0.000774s | 0.000789s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000771s | 0.000783s | 0.000791s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000751s | 0.000735s | 0.000769s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.000851s | 0.000850s | 0.000854s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000819s | 0.000808s | 0.000808s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
