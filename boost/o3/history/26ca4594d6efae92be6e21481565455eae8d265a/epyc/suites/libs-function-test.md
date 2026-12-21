# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.384633 | 2.064928 | 1.942589 | 0.001798 | 0.002112 | 0.002128 |
| function_test_no_rtti.test | RUN | 0.387308 | 2.074619 | 2.012459 | 0.001580 | 0.002138 | 0.002004 |
| function_n_test.test | RUN | 0.361746 | 1.756313 | 1.678110 | 0.001946 | 0.001897 | 0.001964 |
| allocator_test.test | RUN | 0.298066 | 0.967698 | 1.182443 | 0.001954 | 0.002042 | 0.001879 |
| stateless_test.test | RUN | 0.228252 | 0.544212 | 0.745677 | 0.001976 | 0.002024 | 0.001930 |
| lambda_test.test | RUN | 0.493722 | 1.306707 | 1.664077 | 0.001907 | 0.001827 | 0.001811 |
| function_test_fail1.test | COMPILE_FAIL | 0.167505 | 0.372057 | 0.519343 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.170244 | 0.384515 | 0.551948 | — | — | — |
| function_30.test | COMPILE | 0.179306 | 0.394471 | 0.576153 | — | — | — |
| function_30_repeat.test | COMPILE | 0.183638 | 0.400941 | 0.570114 | — | — | — |
| function_arith_cxx98.test | RUN | 0.225725 | 0.659864 | 0.824604 | 0.002218 | 0.002224 | 0.002056 |
| function_arith_portable.test | RUN | 0.228048 | 0.619211 | 0.816716 | 0.001725 | 0.001961 | 0.001986 |
| sum_avg_cxx98.test | RUN | 0.221204 | 0.550800 | 0.738364 | 0.001856 | 0.002204 | 0.001854 |
| sum_avg_portable.test | RUN | 0.226872 | 0.496776 | 0.734353 | 0.001944 | 0.002206 | 0.001901 |
| mem_fun_cxx98.test | RUN | 0.249112 | 0.757546 | 0.934623 | 0.001657 | 0.001978 | 0.001740 |
| mem_fun_portable.test | RUN | 0.243499 | 0.695483 | 0.846677 | 0.001744 | 0.002120 | 0.001646 |
| std_bind_cxx98.test | RUN | 0.229939 | 0.627320 | 0.849289 | 0.001844 | 0.001868 | 0.001796 |
| std_bind_portable.test | RUN | 0.226761 | 0.593120 | 0.756911 | 0.001936 | 0.002234 | 0.001901 |
| function_ref_cxx98.test | RUN | 0.218781 | 0.546310 | 0.758413 | 0.001745 | 0.002130 | 0.001762 |
| function_ref_portable.test | RUN | 0.226439 | 0.490966 | 0.743186 | 0.001928 | 0.002208 | 0.001769 |
| contains_test.test | RUN | 0.273615 | 1.001867 | 1.118880 | 0.001832 | 0.002004 | 0.001764 |
| contains2_test.test | RUN | 0.255673 | 0.708023 | 0.912596 | 0.002075 | 0.002034 | 0.001801 |
| nothrow_swap.test | RUN | 0.240612 | 0.698372 | 0.886336 | 0.001992 | 0.002173 | 0.001788 |
| rvalues_test.test | RUN | 0.265041 | 0.845274 | 1.004555 | 0.001939 | 0.002116 | 0.001910 |
| function_typeof_test.test | COMPILE | 0.184394 | 0.384096 | 0.571606 | — | — | — |
| result_arg_types_test.test | RUN | 0.244871 | 0.610074 | 0.934696 | 0.001860 | 0.002290 | 0.001848 |
| result_arg_n_types_test.test | RUN | 0.266091 | 0.658142 | 1.037917 | 0.001704 | 0.002261 | 0.001984 |
| test_bad_function_call_shared.test | RUN | 0.219769 | 0.553174 | 0.757933 | 0.002158 | 0.002156 | 0.002290 |
| test_bad_function_call_static.test | RUN | 0.223877 | 0.524550 | 0.728333 | 0.001646 | 0.002082 | 0.001812 |
| mixed_cxxstd_shared.test | RUN | 0.239919 | 0.652116 | 0.881958 | 0.002052 | 0.002233 | 0.001886 |
| mixed_cxxstd_static.test | RUN | 0.242951 | 0.646018 | 0.873477 | 0.001863 | 0.001711 | 0.001896 |
| mixed_cxxstd_shared_0x.test | RUN | 0.244943 | 0.636577 | 0.821643 | 0.002189 | 0.002419 | 0.002166 |
| mixed_cxxstd_static_0x.test | RUN | 0.245210 | 0.651701 | 0.880509 | 0.001958 | 0.002247 | 0.001923 |
| mixed_cxxstd_shared_14.test | RUN | 0.243829 | 0.632371 | 0.826712 | 0.002258 | 0.002237 | 0.002124 |
| mixed_cxxstd_static_14.test | RUN | 0.245263 | 0.645513 | 0.836892 | 0.002018 | 0.002178 | 0.001912 |
| return_function_shared.test | RUN | 0.244186 | 0.629117 | 0.854593 | 0.001942 | 0.002207 | 0.002040 |
| return_function_static.test | RUN | 0.245218 | 0.620882 | 0.804022 | 0.001800 | 0.002054 | 0.001952 |
| return_function_shared_0x.test | RUN | 0.224174 | 0.652166 | 0.798150 | 0.002074 | 0.002346 | 0.002118 |
| return_function_static_0x.test | RUN | 0.233542 | 0.635420 | 0.809263 | 0.002066 | 0.002298 | 0.002262 |
| return_function_shared_14.test | RUN | 0.228902 | 0.617173 | 0.860032 | 0.001966 | 0.002533 | 0.002138 |
| return_function_static_14.test | RUN | 0.237535 | 0.639545 | 0.853590 | 0.001803 | 0.002008 | 0.001938 |
| quick.test | RUN | 0.227399 | 0.656103 | 0.859075 | 0.001847 | 0.001761 | 0.001585 |
| issue_42.test | COMPILE | 0.185233 | 0.426866 | 0.558386 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.312258 | 0.892839 | 1.187665 | 0.001969 | 0.002015 | 0.001651 |
| contains_test_no_rtti.test | RUN | 0.282317 | 1.004607 | 1.148479 | 0.001648 | 0.001565 | 0.001924 |
| contains2_test_no_rtti.test | RUN | 0.255576 | 0.716515 | 0.910686 | 0.001786 | 0.002178 | 0.001924 |
| contains3_test.test | RUN | 0.239897 | 0.572147 | 0.839930 | 0.001938 | 0.001914 | 0.001752 |
| contains3_test_no_rtti.test | RUN | 0.138905 | 0.456370 | 0.533257 | 0.001449 | 0.001531 | 0.001270 |
| issue_53.test | COMPILE | 0.127241 | 0.328038 | 0.401367 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 0.990×, 1.010× | 0.988× |
| clang | 1.003× | 1.006×, 0.999× | 1.016× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.001137s | 0.001136s | 0.001100s | byte equality observed |
| contains2_test.test | 10 | 0.001137s | 0.001122s | 0.001088s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.001130s | 0.001130s | 0.001097s | byte equality observed |
| contains3_test.test | 10 | 0.001131s | 0.001125s | 0.001114s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.001124s | 0.001143s | 0.001173s | byte equality observed |
| contains_test.test | 10 | 0.001129s | 0.001160s | 0.001285s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.001138s | 0.001174s | 0.001210s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.001139s | 0.001191s | 0.001193s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.001142s | 0.001234s | 0.001207s | byte equality observed |
| function_arith_portable.test | 10 | 0.001176s | 0.001270s | 0.001176s | byte equality observed |
| function_n_test.test | 10 | 0.001182s | 0.001212s | 0.001211s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.001161s | 0.001183s | 0.001161s | byte equality observed |
| function_ref_portable.test | 10 | 0.001160s | 0.001174s | 0.001128s | byte equality observed |
| function_test.test | 10 | 0.001277s | 0.001294s | 0.001288s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.001323s | 0.001294s | 0.001283s | byte equality observed |
| lambda_test.test | 10 | 0.001266s | 0.001235s | 0.001203s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.001270s | 0.001208s | 0.001272s | byte equality observed |
| mem_fun_portable.test | 10 | 0.001254s | 0.001295s | 0.001203s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.001324s | 0.001302s | 0.001299s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.001397s | 0.001328s | 0.001294s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.001320s | 0.001324s | 0.001318s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.001286s | 0.001228s | 0.001161s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.001217s | 0.001247s | 0.001217s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.001214s | 0.001226s | 0.001233s | byte equality observed |
| nothrow_swap.test | 10 | 0.001219s | 0.001250s | 0.001251s | byte equality observed |
| quick.test | 10 | 0.001239s | 0.001272s | 0.001272s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.001264s | 0.001238s | 0.001229s | byte equality observed |
| result_arg_types_test.test | 10 | 0.001209s | 0.001228s | 0.001252s | byte equality observed |
| return_function_shared.test | 10 | 0.001359s | 0.001325s | 0.001332s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001337s | 0.001335s | 0.001418s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001328s | 0.001361s | 0.001312s | byte equality observed |
| return_function_static.test | 10 | 0.001205s | 0.001270s | 0.001171s | byte equality observed |
| return_function_static_0x.test | 10 | 0.001193s | 0.001233s | 0.001220s | byte equality observed |
| return_function_static_14.test | 10 | 0.001265s | 0.001256s | 0.001249s | byte equality observed |
| rvalues_test.test | 10 | 0.001246s | 0.001259s | 0.001250s | byte equality observed |
| stateless_test.test | 10 | 0.001221s | 0.001208s | 0.001226s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.001233s | 0.001244s | 0.001220s | byte equality observed |
| std_bind_portable.test | 10 | 0.001211s | 0.001163s | 0.001186s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.001220s | 0.001211s | 0.001181s | byte equality observed |
| sum_avg_portable.test | 10 | 0.001189s | 0.001216s | 0.001190s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001360s | 0.001344s | 0.001342s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.001298s | 0.001247s | 0.001267s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
