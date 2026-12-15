# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.374280 | 1.991170 | 2.023265 | 0.001940 | 0.002096 | 0.001934 |
| function_test_no_rtti.test | RUN | 0.365638 | 2.007731 | 1.990926 | 0.001554 | 0.001756 | 0.001992 |
| function_n_test.test | RUN | 0.345257 | 1.643744 | 1.692810 | 0.001908 | 0.001920 | 0.002168 |
| allocator_test.test | RUN | 0.284987 | 0.950960 | 1.186555 | 0.001898 | 0.002090 | 0.002040 |
| stateless_test.test | RUN | 0.226495 | 0.520611 | 0.749293 | 0.002002 | 0.001829 | 0.002203 |
| lambda_test.test | RUN | 0.470044 | 1.260278 | 1.688898 | 0.001988 | 0.002205 | 0.001888 |
| function_test_fail1.test | COMPILE_FAIL | 0.169545 | 0.360874 | 0.528875 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.173342 | 0.362427 | 0.563990 | — | — | — |
| function_30.test | COMPILE | 0.168303 | 0.374553 | 0.574578 | — | — | — |
| function_30_repeat.test | COMPILE | 0.167921 | 0.397024 | 0.574191 | — | — | — |
| function_arith_cxx98.test | RUN | 0.223333 | 0.578779 | 0.840846 | 0.002052 | 0.001870 | 0.002234 |
| function_arith_portable.test | RUN | 0.217801 | 0.540072 | 0.822117 | 0.001776 | 0.001962 | 0.002386 |
| sum_avg_cxx98.test | RUN | 0.210376 | 0.512416 | 0.784929 | 0.001920 | 0.002046 | 0.002114 |
| sum_avg_portable.test | RUN | 0.206564 | 0.478231 | 0.705965 | 0.002014 | 0.001984 | 0.002153 |
| mem_fun_cxx98.test | RUN | 0.239769 | 0.710740 | 0.917942 | 0.002042 | 0.001690 | 0.002112 |
| mem_fun_portable.test | RUN | 0.240144 | 0.680392 | 0.870698 | 0.001366 | 0.002064 | 0.002095 |
| std_bind_cxx98.test | RUN | 0.226836 | 0.627525 | 0.822094 | 0.001824 | 0.001726 | 0.001963 |
| std_bind_portable.test | RUN | 0.228993 | 0.565359 | 0.775844 | 0.002062 | 0.001954 | 0.002037 |
| function_ref_cxx98.test | RUN | 0.210926 | 0.533140 | 0.759486 | 0.001820 | 0.001647 | 0.002089 |
| function_ref_portable.test | RUN | 0.218443 | 0.461625 | 0.726376 | 0.001822 | 0.001837 | 0.002044 |
| contains_test.test | RUN | 0.268314 | 0.989901 | 1.111743 | 0.001852 | 0.002024 | 0.001859 |
| contains2_test.test | RUN | 0.238907 | 0.696974 | 0.866168 | 0.002004 | 0.001990 | 0.002118 |
| nothrow_swap.test | RUN | 0.235510 | 0.658003 | 0.847150 | 0.001917 | 0.001856 | 0.002106 |
| rvalues_test.test | RUN | 0.265028 | 0.790775 | 0.995175 | 0.002034 | 0.001811 | 0.002054 |
| function_typeof_test.test | COMPILE | 0.184075 | 0.361383 | 0.582439 | — | — | — |
| result_arg_types_test.test | RUN | 0.249291 | 0.577325 | 0.897035 | 0.001654 | 0.001944 | 0.001922 |
| result_arg_n_types_test.test | RUN | 0.264303 | 0.619932 | 1.035730 | 0.002031 | 0.002233 | 0.002146 |
| test_bad_function_call_shared.test | RUN | 0.217114 | 0.536513 | 0.736273 | 0.001954 | 0.002226 | 0.002295 |
| test_bad_function_call_static.test | RUN | 0.219054 | 0.509600 | 0.783256 | 0.001939 | 0.001921 | 0.002306 |
| mixed_cxxstd_shared.test | RUN | 0.232233 | 0.615117 | 0.874753 | 0.001923 | 0.002132 | 0.002380 |
| mixed_cxxstd_static.test | RUN | 0.232098 | 0.618298 | 0.892703 | 0.002072 | 0.001790 | 0.001780 |
| mixed_cxxstd_shared_0x.test | RUN | 0.228624 | 0.614900 | 0.858019 | 0.001971 | 0.002274 | 0.002365 |
| mixed_cxxstd_static_0x.test | RUN | 0.226878 | 0.617375 | 0.806765 | 0.001997 | 0.001871 | 0.002062 |
| mixed_cxxstd_shared_14.test | RUN | 0.238282 | 0.598808 | 0.858734 | 0.002099 | 0.001914 | 0.002354 |
| mixed_cxxstd_static_14.test | RUN | 0.238257 | 0.610013 | 0.871206 | 0.001747 | 0.001898 | 0.002105 |
| return_function_shared.test | RUN | 0.231854 | 0.599940 | 0.832366 | 0.001954 | 0.002244 | 0.002063 |
| return_function_static.test | RUN | 0.230619 | 0.605756 | 0.856781 | 0.002048 | 0.001762 | 0.002050 |
| return_function_shared_0x.test | RUN | 0.232913 | 0.619907 | 0.782667 | 0.002193 | 0.002316 | 0.002320 |
| return_function_static_0x.test | RUN | 0.232059 | 0.592691 | 0.851447 | 0.001981 | 0.002042 | 0.002160 |
| return_function_shared_14.test | RUN | 0.230135 | 0.612648 | 0.802766 | 0.002258 | 0.002309 | 0.002406 |
| return_function_static_14.test | RUN | 0.234680 | 0.595411 | 0.856740 | 0.001853 | 0.001902 | 0.002102 |
| quick.test | RUN | 0.229191 | 0.620380 | 0.784238 | 0.002018 | 0.001958 | 0.001834 |
| issue_42.test | COMPILE | 0.178076 | 0.396612 | 0.532967 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.300224 | 0.841398 | 1.219697 | 0.001777 | 0.002166 | 0.001714 |
| contains_test_no_rtti.test | RUN | 0.272115 | 0.968897 | 1.146247 | 0.001795 | 0.001972 | 0.002156 |
| contains2_test_no_rtti.test | RUN | 0.247702 | 0.717876 | 0.946374 | 0.001685 | 0.001917 | 0.001913 |
| contains3_test.test | RUN | 0.232294 | 0.554355 | 0.837625 | 0.001862 | 0.001975 | 0.001643 |
| contains3_test_no_rtti.test | RUN | 0.143480 | 0.439299 | 0.525393 | 0.001367 | 0.001379 | 0.001478 |
| issue_53.test | COMPILE | 0.122887 | 0.306196 | 0.400837 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.973× | 0.980×, 0.966× | 0.984× |
| clang | 0.985× | 0.989×, 0.981× | 1.021× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.001147s | 0.001144s | 0.001124s | byte equality observed |
| contains2_test.test | 10 | 0.001146s | 0.001127s | 0.001108s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.001139s | 0.001116s | 0.001118s | byte equality observed |
| contains3_test.test | 10 | 0.001141s | 0.001120s | 0.001117s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.001137s | 0.001139s | 0.001165s | byte equality observed |
| contains_test.test | 10 | 0.001210s | 0.001132s | 0.001216s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.001309s | 0.001162s | 0.001224s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.001256s | 0.001173s | 0.001220s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.001292s | 0.001233s | 0.001277s | byte equality observed |
| function_arith_portable.test | 10 | 0.001287s | 0.001230s | 0.001258s | byte equality observed |
| function_n_test.test | 10 | 0.001239s | 0.001279s | 0.001221s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.001232s | 0.001228s | 0.001170s | byte equality observed |
| function_ref_portable.test | 10 | 0.001212s | 0.001150s | 0.001198s | byte equality observed |
| function_test.test | 10 | 0.001284s | 0.001288s | 0.001261s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.001289s | 0.001329s | 0.001315s | byte equality observed |
| lambda_test.test | 10 | 0.001235s | 0.001193s | 0.001222s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.001233s | 0.001238s | 0.001235s | byte equality observed |
| mem_fun_portable.test | 10 | 0.001247s | 0.001179s | 0.001270s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.001324s | 0.001358s | 0.001331s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.001333s | 0.001271s | 0.001340s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.001337s | 0.001290s | 0.001300s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.001244s | 0.001169s | 0.001260s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.001224s | 0.001154s | 0.001265s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.001254s | 0.001198s | 0.001234s | byte equality observed |
| nothrow_swap.test | 10 | 0.001246s | 0.001213s | 0.001243s | byte equality observed |
| quick.test | 10 | 0.001237s | 0.001230s | 0.001198s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.001266s | 0.001278s | 0.001245s | byte equality observed |
| result_arg_types_test.test | 10 | 0.001217s | 0.001222s | 0.001202s | byte equality observed |
| return_function_shared.test | 10 | 0.001317s | 0.001272s | 0.001287s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001350s | 0.001273s | 0.001323s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001343s | 0.001357s | 0.001327s | byte equality observed |
| return_function_static.test | 10 | 0.001249s | 0.001223s | 0.001164s | byte equality observed |
| return_function_static_0x.test | 10 | 0.001246s | 0.001233s | 0.001198s | byte equality observed |
| return_function_static_14.test | 10 | 0.001256s | 0.001246s | 0.001190s | byte equality observed |
| rvalues_test.test | 10 | 0.001277s | 0.001212s | 0.001237s | byte equality observed |
| stateless_test.test | 10 | 0.001256s | 0.001170s | 0.001213s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.001231s | 0.001177s | 0.001254s | byte equality observed |
| std_bind_portable.test | 10 | 0.001230s | 0.001188s | 0.001196s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.001226s | 0.001191s | 0.001176s | byte equality observed |
| sum_avg_portable.test | 10 | 0.001238s | 0.001144s | 0.001196s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001353s | 0.001348s | 0.001325s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.001229s | 0.001227s | 0.001197s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
