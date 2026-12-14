# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.230098 | 1.396916 | 1.125081 | 0.001172 | 0.001247 | 0.001146 |
| function_test_no_rtti.test | RUN | 0.233135 | 1.369290 | 1.127610 | 0.001071 | 0.001355 | 0.001212 |
| function_n_test.test | RUN | 0.218667 | 1.132513 | 0.934153 | 0.001287 | 0.001606 | 0.001353 |
| allocator_test.test | RUN | 0.173750 | 0.625597 | 0.613025 | 0.001386 | 0.001559 | 0.001312 |
| stateless_test.test | RUN | 0.126401 | 0.332551 | 0.386058 | 0.001244 | 0.001271 | 0.001084 |
| lambda_test.test | RUN | 0.280675 | 0.818554 | 0.847065 | 0.001367 | 0.001428 | 0.001160 |
| function_test_fail1.test | COMPILE_FAIL | 0.096090 | 0.221378 | 0.262549 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.098619 | 0.226673 | 0.262197 | — | — | — |
| function_30.test | COMPILE | 0.101501 | 0.229942 | 0.273406 | — | — | — |
| function_30_repeat.test | COMPILE | 0.100888 | 0.234582 | 0.276542 | — | — | — |
| function_arith_cxx98.test | RUN | 0.137777 | 0.401211 | 0.427260 | 0.001326 | 0.000999 | 0.001310 |
| function_arith_portable.test | RUN | 0.131268 | 0.374540 | 0.403414 | 0.001269 | 0.001342 | 0.001201 |
| sum_avg_cxx98.test | RUN | 0.124690 | 0.324990 | 0.386420 | 0.001179 | 0.001122 | 0.001274 |
| sum_avg_portable.test | RUN | 0.121407 | 0.297066 | 0.368684 | 0.001243 | 0.001451 | 0.001176 |
| mem_fun_cxx98.test | RUN | 0.145126 | 0.476463 | 0.485105 | 0.001181 | 0.001230 | 0.001033 |
| mem_fun_portable.test | RUN | 0.144024 | 0.425724 | 0.442221 | 0.001103 | 0.001302 | 0.001261 |
| std_bind_cxx98.test | RUN | 0.134147 | 0.387468 | 0.434507 | 0.001144 | 0.001461 | 0.001265 |
| std_bind_portable.test | RUN | 0.135449 | 0.368549 | 0.395716 | 0.001313 | 0.001542 | 0.001240 |
| function_ref_cxx98.test | RUN | 0.128064 | 0.326534 | 0.371428 | 0.001208 | 0.001461 | 0.001075 |
| function_ref_portable.test | RUN | 0.126895 | 0.298345 | 0.357325 | 0.001231 | 0.001245 | 0.001199 |
| contains_test.test | RUN | 0.161270 | 0.636212 | 0.592498 | 0.001259 | 0.001296 | 0.001148 |
| contains2_test.test | RUN | 0.143869 | 0.459815 | 0.449568 | 0.001213 | 0.001347 | 0.001234 |
| nothrow_swap.test | RUN | 0.138542 | 0.424065 | 0.436879 | 0.001344 | 0.001303 | 0.001177 |
| rvalues_test.test | RUN | 0.153795 | 0.518614 | 0.514670 | 0.001146 | 0.001410 | 0.001282 |
| function_typeof_test.test | COMPILE | 0.102306 | 0.228689 | 0.264473 | — | — | — |
| result_arg_types_test.test | RUN | 0.144219 | 0.359503 | 0.458721 | 0.001234 | 0.001332 | 0.001023 |
| result_arg_n_types_test.test | RUN | 0.157350 | 0.391306 | 0.540899 | 0.001181 | 0.001321 | 0.001169 |
| test_bad_function_call_shared.test | RUN | 0.132310 | 0.328939 | 0.389047 | 0.001261 | 0.001274 | 0.001258 |
| test_bad_function_call_static.test | RUN | 0.127959 | 0.326764 | 0.383406 | 0.001191 | 0.001582 | 0.001141 |
| mixed_cxxstd_shared.test | RUN | 0.136816 | 0.389900 | 0.436826 | 0.001058 | 0.001312 | 0.001246 |
| mixed_cxxstd_static.test | RUN | 0.137254 | 0.393135 | 0.440577 | 0.001213 | 0.001274 | 0.001186 |
| mixed_cxxstd_shared_0x.test | RUN | 0.136650 | 0.397051 | 0.439384 | 0.001362 | 0.001648 | 0.001341 |
| mixed_cxxstd_static_0x.test | RUN | 0.136825 | 0.388911 | 0.429442 | 0.001223 | 0.001304 | 0.001298 |
| mixed_cxxstd_shared_14.test | RUN | 0.138331 | 0.383944 | 0.443894 | 0.001275 | 0.001311 | 0.001271 |
| mixed_cxxstd_static_14.test | RUN | 0.137675 | 0.395328 | 0.433773 | 0.001309 | 0.001365 | 0.001211 |
| return_function_shared.test | RUN | 0.134333 | 0.393162 | 0.422922 | 0.001310 | 0.001351 | 0.001409 |
| return_function_static.test | RUN | 0.136300 | 0.397537 | 0.430007 | 0.001234 | 0.001209 | 0.001135 |
| return_function_shared_0x.test | RUN | 0.137704 | 0.397136 | 0.416919 | 0.001315 | 0.001605 | 0.001451 |
| return_function_static_0x.test | RUN | 0.132298 | 0.390825 | 0.430079 | 0.001156 | 0.001389 | 0.001160 |
| return_function_shared_14.test | RUN | 0.131612 | 0.392268 | 0.417819 | 0.001310 | 0.001483 | 0.001270 |
| return_function_static_14.test | RUN | 0.134378 | 0.395940 | 0.424568 | 0.001234 | 0.001546 | 0.001187 |
| quick.test | RUN | 0.139650 | 0.394055 | 0.424561 | 0.001289 | 0.001138 | 0.001204 |
| issue_42.test | COMPILE | 0.107092 | 0.249145 | 0.284952 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.180006 | 0.542905 | 0.626652 | 0.001281 | 0.001359 | 0.001168 |
| contains_test_no_rtti.test | RUN | 0.161658 | 0.622884 | 0.604250 | 0.001233 | 0.001500 | 0.001213 |
| contains2_test_no_rtti.test | RUN | 0.141929 | 0.452703 | 0.464245 | 0.001192 | 0.001428 | 0.000836 |
| contains3_test.test | RUN | 0.136111 | 0.350967 | 0.407628 | 0.001137 | 0.001149 | 0.001068 |
| contains3_test_no_rtti.test | RUN | 0.129343 | 0.292987 | 0.291607 | 0.000917 | 0.000934 | 0.000911 |
| issue_53.test | COMPILE | 0.109834 | 0.197747 | 0.204408 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.987× | 0.971×, 1.003× | 0.992× |
| clang | 0.981× | 0.986×, 0.977× | 0.993× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000741s | 0.000723s | 0.000732s | byte equality observed |
| contains2_test.test | 10 | 0.000737s | 0.000716s | 0.000715s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000741s | 0.000718s | 0.000710s | byte equality observed |
| contains3_test.test | 10 | 0.000730s | 0.000718s | 0.000720s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000724s | 0.000714s | 0.000720s | byte equality observed |
| contains_test.test | 10 | 0.000736s | 0.000722s | 0.000725s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000741s | 0.000717s | 0.000722s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000732s | 0.000718s | 0.000719s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000756s | 0.000726s | 0.000740s | byte equality observed |
| function_arith_portable.test | 10 | 0.000746s | 0.000721s | 0.000777s | byte equality observed |
| function_n_test.test | 10 | 0.000747s | 0.000729s | 0.000755s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000711s | 0.000709s | 0.000719s | byte equality observed |
| function_ref_portable.test | 10 | 0.000704s | 0.000710s | 0.000713s | byte equality observed |
| function_test.test | 10 | 0.000767s | 0.000779s | 0.000773s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000762s | 0.000775s | 0.000770s | byte equality observed |
| lambda_test.test | 10 | 0.000736s | 0.000737s | 0.000720s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000734s | 0.000724s | 0.000731s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000784s | 0.000723s | 0.000731s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000811s | 0.000780s | 0.000760s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000846s | 0.000853s | 0.000795s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000864s | 0.000851s | 0.000773s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000826s | 0.000776s | 0.000741s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000809s | 0.000783s | 0.000760s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000811s | 0.000767s | 0.000766s | byte equality observed |
| nothrow_swap.test | 10 | 0.000811s | 0.000788s | 0.000805s | byte equality observed |
| quick.test | 10 | 0.000791s | 0.000789s | 0.000831s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000813s | 0.000787s | 0.000807s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000775s | 0.000793s | 0.000823s | byte equality observed |
| return_function_shared.test | 10 | 0.000840s | 0.000853s | 0.000859s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000861s | 0.000858s | 0.000863s | byte equality observed |
| return_function_shared_14.test | 10 | 0.000841s | 0.000836s | 0.000843s | byte equality observed |
| return_function_static.test | 10 | 0.000797s | 0.000808s | 0.000788s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000801s | 0.000804s | 0.000820s | byte equality observed |
| return_function_static_14.test | 10 | 0.000803s | 0.000795s | 0.000821s | byte equality observed |
| rvalues_test.test | 10 | 0.000824s | 0.000790s | 0.000790s | byte equality observed |
| stateless_test.test | 10 | 0.000808s | 0.000779s | 0.000810s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000788s | 0.000775s | 0.000810s | byte equality observed |
| std_bind_portable.test | 10 | 0.000765s | 0.000761s | 0.000752s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000771s | 0.000762s | 0.000770s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000778s | 0.000750s | 0.000749s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.000855s | 0.000831s | 0.000844s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000815s | 0.000814s | 0.000832s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
