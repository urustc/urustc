# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.389520 | 2.014319 | 1.998618 | 0.001725 | 0.002170 | 0.002016 |
| function_test_no_rtti.test | RUN | 0.381882 | 2.002944 | 2.018276 | 0.001869 | 0.002010 | 0.002110 |
| function_n_test.test | RUN | 0.355238 | 1.670419 | 1.708917 | 0.001852 | 0.002043 | 0.002033 |
| allocator_test.test | RUN | 0.292381 | 0.954290 | 1.203477 | 0.001947 | 0.002058 | 0.002060 |
| stateless_test.test | RUN | 0.223842 | 0.519118 | 0.749106 | 0.001980 | 0.001994 | 0.001935 |
| lambda_test.test | RUN | 0.481470 | 1.281351 | 1.669705 | 0.002055 | 0.001760 | 0.001952 |
| function_test_fail1.test | COMPILE_FAIL | 0.174310 | 0.359049 | 0.514088 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.174059 | 0.364599 | 0.584712 | — | — | — |
| function_30.test | COMPILE | 0.180358 | 0.393381 | 0.568424 | — | — | — |
| function_30_repeat.test | COMPILE | 0.186711 | 0.386871 | 0.562711 | — | — | — |
| function_arith_cxx98.test | RUN | 0.235727 | 0.633706 | 0.841704 | 0.001960 | 0.001944 | 0.002055 |
| function_arith_portable.test | RUN | 0.226511 | 0.594997 | 0.820193 | 0.002011 | 0.001807 | 0.002084 |
| sum_avg_cxx98.test | RUN | 0.228426 | 0.540023 | 0.756325 | 0.001752 | 0.002040 | 0.002116 |
| sum_avg_portable.test | RUN | 0.219556 | 0.479455 | 0.758471 | 0.002022 | 0.002050 | 0.002034 |
| mem_fun_cxx98.test | RUN | 0.246131 | 0.732893 | 0.935960 | 0.001959 | 0.001940 | 0.001973 |
| mem_fun_portable.test | RUN | 0.246279 | 0.662079 | 0.887780 | 0.002028 | 0.001870 | 0.002038 |
| std_bind_cxx98.test | RUN | 0.234002 | 0.619052 | 0.835870 | 0.001778 | 0.001676 | 0.002026 |
| std_bind_portable.test | RUN | 0.230180 | 0.569516 | 0.754471 | 0.002112 | 0.002104 | 0.001942 |
| function_ref_cxx98.test | RUN | 0.217641 | 0.519923 | 0.726816 | 0.001812 | 0.001581 | 0.001910 |
| function_ref_portable.test | RUN | 0.220037 | 0.476480 | 0.727730 | 0.001798 | 0.001940 | 0.002078 |
| contains_test.test | RUN | 0.270501 | 0.980266 | 1.120266 | 0.001894 | 0.001809 | 0.001978 |
| contains2_test.test | RUN | 0.250116 | 0.701795 | 0.902259 | 0.002079 | 0.002100 | 0.001969 |
| nothrow_swap.test | RUN | 0.245005 | 0.654419 | 0.865950 | 0.001893 | 0.002075 | 0.002114 |
| rvalues_test.test | RUN | 0.265617 | 0.788640 | 0.979808 | 0.002006 | 0.001899 | 0.001940 |
| function_typeof_test.test | COMPILE | 0.177016 | 0.371367 | 0.527211 | — | — | — |
| result_arg_types_test.test | RUN | 0.250795 | 0.562844 | 0.898891 | 0.001854 | 0.001980 | 0.002112 |
| result_arg_n_types_test.test | RUN | 0.277999 | 0.628242 | 1.080940 | 0.001770 | 0.002142 | 0.002472 |
| test_bad_function_call_shared.test | RUN | 0.222919 | 0.526724 | 0.775999 | 0.002226 | 0.002024 | 0.001996 |
| test_bad_function_call_static.test | RUN | 0.223093 | 0.520666 | 0.769996 | 0.001820 | 0.001890 | 0.001731 |
| mixed_cxxstd_shared.test | RUN | 0.231387 | 0.625020 | 0.884852 | 0.002229 | 0.002050 | 0.002184 |
| mixed_cxxstd_static.test | RUN | 0.234449 | 0.622266 | 0.908013 | 0.002007 | 0.001860 | 0.002159 |
| mixed_cxxstd_shared_0x.test | RUN | 0.238393 | 0.622960 | 0.818017 | 0.002152 | 0.002426 | 0.002372 |
| mixed_cxxstd_static_0x.test | RUN | 0.229742 | 0.622906 | 0.777333 | 0.002040 | 0.002178 | 0.002074 |
| mixed_cxxstd_shared_14.test | RUN | 0.237669 | 0.612569 | 0.893989 | 0.002006 | 0.002108 | 0.002378 |
| mixed_cxxstd_static_14.test | RUN | 0.242131 | 0.620335 | 0.837048 | 0.002028 | 0.002170 | 0.002118 |
| return_function_shared.test | RUN | 0.230965 | 0.609198 | 0.884796 | 0.001954 | 0.002294 | 0.002246 |
| return_function_static.test | RUN | 0.234392 | 0.616325 | 0.844552 | 0.001937 | 0.001978 | 0.002107 |
| return_function_shared_0x.test | RUN | 0.238411 | 0.621701 | 0.849412 | 0.002006 | 0.002347 | 0.002310 |
| return_function_static_0x.test | RUN | 0.231655 | 0.602364 | 0.809695 | 0.002073 | 0.002030 | 0.002048 |
| return_function_shared_14.test | RUN | 0.234945 | 0.613868 | 0.842503 | 0.002062 | 0.002266 | 0.002241 |
| return_function_static_14.test | RUN | 0.232384 | 0.622485 | 0.843570 | 0.001779 | 0.002076 | 0.002132 |
| quick.test | RUN | 0.248793 | 0.609662 | 0.846923 | 0.001969 | 0.001842 | 0.001952 |
| issue_42.test | COMPILE | 0.188220 | 0.411162 | 0.575161 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.308964 | 0.856458 | 1.214470 | 0.001793 | 0.001888 | 0.001813 |
| contains_test_no_rtti.test | RUN | 0.274404 | 0.969891 | 1.158403 | 0.001686 | 0.002220 | 0.001802 |
| contains2_test_no_rtti.test | RUN | 0.250425 | 0.691448 | 0.948935 | 0.001706 | 0.001919 | 0.001625 |
| contains3_test.test | RUN | 0.233426 | 0.555473 | 0.857306 | 0.001448 | 0.002058 | 0.001665 |
| contains3_test_no_rtti.test | RUN | 0.157130 | 0.459792 | 0.534457 | 0.001394 | 0.001496 | 0.001582 |
| issue_53.test | COMPILE | 0.142871 | 0.310475 | 0.395004 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.996× | 1.004×, 0.988× | 1.007× |
| clang | 0.991× | 0.988×, 0.995× | 0.993× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.001130s | 0.001120s | 0.001098s | byte equality observed |
| contains2_test.test | 10 | 0.001111s | 0.001123s | 0.001104s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.001118s | 0.001116s | 0.001087s | byte equality observed |
| contains3_test.test | 10 | 0.001110s | 0.001116s | 0.001097s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.001133s | 0.001122s | 0.001109s | byte equality observed |
| contains_test.test | 10 | 0.001149s | 0.001133s | 0.001231s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.001197s | 0.001157s | 0.001209s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.001195s | 0.001201s | 0.001243s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.001239s | 0.001296s | 0.001283s | byte equality observed |
| function_arith_portable.test | 10 | 0.001252s | 0.001250s | 0.001264s | byte equality observed |
| function_n_test.test | 10 | 0.001289s | 0.001243s | 0.001213s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.001195s | 0.001181s | 0.001190s | byte equality observed |
| function_ref_portable.test | 10 | 0.001188s | 0.001198s | 0.001204s | byte equality observed |
| function_test.test | 10 | 0.001256s | 0.001270s | 0.001224s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.001264s | 0.001263s | 0.001260s | byte equality observed |
| lambda_test.test | 10 | 0.001184s | 0.001237s | 0.001275s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.001197s | 0.001238s | 0.001219s | byte equality observed |
| mem_fun_portable.test | 10 | 0.001249s | 0.001232s | 0.001177s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.001342s | 0.001296s | 0.001333s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.001351s | 0.001338s | 0.001312s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.001331s | 0.001349s | 0.001338s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.001218s | 0.001232s | 0.001212s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.001257s | 0.001231s | 0.001185s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.001258s | 0.001255s | 0.001172s | byte equality observed |
| nothrow_swap.test | 10 | 0.001189s | 0.001261s | 0.001196s | byte equality observed |
| quick.test | 10 | 0.001225s | 0.001238s | 0.001245s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.001249s | 0.001228s | 0.001267s | byte equality observed |
| result_arg_types_test.test | 10 | 0.001219s | 0.001212s | 0.001187s | byte equality observed |
| return_function_shared.test | 10 | 0.001329s | 0.001325s | 0.001297s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001315s | 0.001397s | 0.001311s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001326s | 0.001329s | 0.001338s | byte equality observed |
| return_function_static.test | 10 | 0.001236s | 0.001208s | 0.001174s | byte equality observed |
| return_function_static_0x.test | 10 | 0.001203s | 0.001271s | 0.001236s | byte equality observed |
| return_function_static_14.test | 10 | 0.001234s | 0.001235s | 0.001228s | byte equality observed |
| rvalues_test.test | 10 | 0.001241s | 0.001214s | 0.001243s | byte equality observed |
| stateless_test.test | 10 | 0.001199s | 0.001230s | 0.001192s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.001191s | 0.001157s | 0.001231s | byte equality observed |
| std_bind_portable.test | 10 | 0.001178s | 0.001200s | 0.001143s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.001196s | 0.001176s | 0.001184s | byte equality observed |
| sum_avg_portable.test | 10 | 0.001212s | 0.001171s | 0.001187s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001360s | 0.001327s | 0.001319s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.001285s | 0.001370s | 0.001222s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
