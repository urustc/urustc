# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.380570 | 2.016538 | 2.047691 | 0.001585 | 0.002170 | 0.001738 |
| function_test_no_rtti.test | RUN | 0.376888 | 2.004176 | 2.004251 | 0.001869 | 0.001629 | 0.001906 |
| function_n_test.test | RUN | 0.358769 | 1.654178 | 1.731520 | 0.001891 | 0.001924 | 0.002052 |
| allocator_test.test | RUN | 0.294317 | 0.935360 | 1.192902 | 0.001914 | 0.001900 | 0.002046 |
| stateless_test.test | RUN | 0.233573 | 0.513671 | 0.762385 | 0.002060 | 0.001728 | 0.002038 |
| lambda_test.test | RUN | 0.485162 | 1.281456 | 1.641315 | 0.001912 | 0.002008 | 0.001831 |
| function_test_fail1.test | COMPILE_FAIL | 0.170196 | 0.358581 | 0.544199 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.157764 | 0.363605 | 0.555968 | — | — | — |
| function_30.test | COMPILE | 0.171897 | 0.371854 | 0.573023 | — | — | — |
| function_30_repeat.test | COMPILE | 0.186081 | 0.386202 | 0.591585 | — | — | — |
| function_arith_cxx98.test | RUN | 0.232848 | 0.651018 | 0.863497 | 0.001825 | 0.002154 | 0.001678 |
| function_arith_portable.test | RUN | 0.239197 | 0.578680 | 0.797831 | 0.001773 | 0.001947 | 0.001882 |
| sum_avg_cxx98.test | RUN | 0.222012 | 0.542447 | 0.754915 | 0.001505 | 0.001862 | 0.001838 |
| sum_avg_portable.test | RUN | 0.222809 | 0.477697 | 0.689044 | 0.001904 | 0.002016 | 0.001852 |
| mem_fun_cxx98.test | RUN | 0.253638 | 0.730875 | 0.939049 | 0.001765 | 0.001772 | 0.001733 |
| mem_fun_portable.test | RUN | 0.244826 | 0.675663 | 0.916227 | 0.001744 | 0.001558 | 0.001647 |
| std_bind_cxx98.test | RUN | 0.235823 | 0.610048 | 0.810388 | 0.001517 | 0.001675 | 0.001896 |
| std_bind_portable.test | RUN | 0.230583 | 0.566712 | 0.765748 | 0.001988 | 0.002038 | 0.001970 |
| function_ref_cxx98.test | RUN | 0.222126 | 0.524261 | 0.777302 | 0.001761 | 0.001965 | 0.001753 |
| function_ref_portable.test | RUN | 0.215565 | 0.485311 | 0.759634 | 0.001682 | 0.001876 | 0.001786 |
| contains_test.test | RUN | 0.273706 | 0.977188 | 1.137795 | 0.001632 | 0.001759 | 0.001730 |
| contains2_test.test | RUN | 0.246804 | 0.700716 | 0.929995 | 0.002105 | 0.001929 | 0.001714 |
| nothrow_swap.test | RUN | 0.237735 | 0.659577 | 0.894408 | 0.001833 | 0.001784 | 0.001789 |
| rvalues_test.test | RUN | 0.265124 | 0.790622 | 1.017647 | 0.002032 | 0.001822 | 0.001867 |
| function_typeof_test.test | COMPILE | 0.181427 | 0.377813 | 0.574448 | — | — | — |
| result_arg_types_test.test | RUN | 0.248695 | 0.588398 | 0.952136 | 0.001856 | 0.001745 | 0.001814 |
| result_arg_n_types_test.test | RUN | 0.267659 | 0.620933 | 1.076275 | 0.002048 | 0.001886 | 0.002078 |
| test_bad_function_call_shared.test | RUN | 0.219045 | 0.532440 | 0.821382 | 0.001805 | 0.002050 | 0.002110 |
| test_bad_function_call_static.test | RUN | 0.227805 | 0.513277 | 0.785788 | 0.001948 | 0.001774 | 0.001948 |
| mixed_cxxstd_shared.test | RUN | 0.247518 | 0.630966 | 0.874815 | 0.002032 | 0.001992 | 0.002162 |
| mixed_cxxstd_static.test | RUN | 0.233878 | 0.623713 | 0.884923 | 0.001870 | 0.001846 | 0.001973 |
| mixed_cxxstd_shared_0x.test | RUN | 0.236973 | 0.620611 | 0.865153 | 0.002002 | 0.002335 | 0.002361 |
| mixed_cxxstd_static_0x.test | RUN | 0.233744 | 0.618405 | 0.816270 | 0.002008 | 0.001904 | 0.002003 |
| mixed_cxxstd_shared_14.test | RUN | 0.233888 | 0.613780 | 0.899171 | 0.002008 | 0.002052 | 0.001670 |
| mixed_cxxstd_static_14.test | RUN | 0.234227 | 0.618352 | 0.839768 | 0.001883 | 0.002056 | 0.002065 |
| return_function_shared.test | RUN | 0.227054 | 0.623520 | 0.836195 | 0.002140 | 0.002306 | 0.002212 |
| return_function_static.test | RUN | 0.241206 | 0.635926 | 0.851561 | 0.001946 | 0.002042 | 0.002048 |
| return_function_shared_0x.test | RUN | 0.224362 | 0.619014 | 0.789216 | 0.002188 | 0.002304 | 0.002282 |
| return_function_static_0x.test | RUN | 0.231147 | 0.609920 | 0.871460 | 0.001996 | 0.002160 | 0.001899 |
| return_function_shared_14.test | RUN | 0.221631 | 0.613719 | 0.850094 | 0.002015 | 0.002304 | 0.002132 |
| return_function_static_14.test | RUN | 0.239055 | 0.607488 | 0.811423 | 0.001748 | 0.001920 | 0.002014 |
| quick.test | RUN | 0.244616 | 0.619403 | 0.845776 | 0.001789 | 0.001700 | 0.002017 |
| issue_42.test | COMPILE | 0.178683 | 0.402180 | 0.615766 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.299840 | 0.851973 | 1.269799 | 0.001942 | 0.001927 | 0.002004 |
| contains_test_no_rtti.test | RUN | 0.284604 | 0.964658 | 1.122219 | 0.001812 | 0.001778 | 0.001859 |
| contains2_test_no_rtti.test | RUN | 0.253048 | 0.691060 | 0.890772 | 0.001760 | 0.001902 | 0.001532 |
| contains3_test.test | RUN | 0.233311 | 0.549614 | 0.839357 | 0.001848 | 0.001754 | 0.001881 |
| contains3_test_no_rtti.test | RUN | 0.140469 | 0.434111 | 0.540453 | 0.001368 | 0.001364 | 0.001336 |
| issue_53.test | COMPILE | 0.122411 | 0.307332 | 0.395413 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.999× | 0.993×, 1.005× | 1.005× |
| clang | 1.009× | 1.005×, 1.014× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.001135s | 0.001094s | 0.001139s | byte equality observed |
| contains2_test.test | 10 | 0.001130s | 0.001089s | 0.001154s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.001130s | 0.001089s | 0.001119s | byte equality observed |
| contains3_test.test | 10 | 0.001131s | 0.001095s | 0.001114s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.001126s | 0.001094s | 0.001120s | byte equality observed |
| contains_test.test | 10 | 0.001121s | 0.001101s | 0.001192s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.001127s | 0.001095s | 0.001293s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.001155s | 0.001141s | 0.001231s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.001234s | 0.001238s | 0.001251s | byte equality observed |
| function_arith_portable.test | 10 | 0.001238s | 0.001241s | 0.001273s | byte equality observed |
| function_n_test.test | 10 | 0.001265s | 0.001222s | 0.001254s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.001175s | 0.001168s | 0.001167s | byte equality observed |
| function_ref_portable.test | 10 | 0.001194s | 0.001203s | 0.001159s | byte equality observed |
| function_test.test | 10 | 0.001246s | 0.001267s | 0.001235s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.001252s | 0.001266s | 0.001264s | byte equality observed |
| lambda_test.test | 10 | 0.001221s | 0.001272s | 0.001251s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.001252s | 0.001235s | 0.001241s | byte equality observed |
| mem_fun_portable.test | 10 | 0.001206s | 0.001249s | 0.001251s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.001341s | 0.001312s | 0.001334s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.001334s | 0.001371s | 0.001364s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.001315s | 0.001307s | 0.001314s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.001188s | 0.001266s | 0.001196s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.001202s | 0.001221s | 0.001204s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.001209s | 0.001254s | 0.001176s | byte equality observed |
| nothrow_swap.test | 10 | 0.001204s | 0.001254s | 0.001198s | byte equality observed |
| quick.test | 10 | 0.001231s | 0.001252s | 0.001211s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.001212s | 0.001257s | 0.001220s | byte equality observed |
| result_arg_types_test.test | 10 | 0.001203s | 0.001180s | 0.001294s | byte equality observed |
| return_function_shared.test | 10 | 0.001357s | 0.001311s | 0.001306s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001330s | 0.001322s | 0.001334s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001343s | 0.001338s | 0.001339s | byte equality observed |
| return_function_static.test | 10 | 0.001193s | 0.001200s | 0.001196s | byte equality observed |
| return_function_static_0x.test | 10 | 0.001227s | 0.001235s | 0.001194s | byte equality observed |
| return_function_static_14.test | 10 | 0.001216s | 0.001247s | 0.001273s | byte equality observed |
| rvalues_test.test | 10 | 0.001258s | 0.001216s | 0.001229s | byte equality observed |
| stateless_test.test | 10 | 0.001226s | 0.001220s | 0.001220s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.001210s | 0.001192s | 0.001186s | byte equality observed |
| std_bind_portable.test | 10 | 0.001195s | 0.001180s | 0.001190s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.001186s | 0.001184s | 0.001155s | byte equality observed |
| sum_avg_portable.test | 10 | 0.001186s | 0.001176s | 0.001190s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001344s | 0.001351s | 0.001357s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.001213s | 0.001233s | 0.001261s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
