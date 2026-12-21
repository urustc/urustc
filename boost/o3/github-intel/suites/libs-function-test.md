# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.240013 | 1.340483 | 1.108242 | 0.001212 | 0.001286 | 0.001114 |
| function_test_no_rtti.test | RUN | 0.234547 | 1.339993 | 1.107663 | 0.001105 | 0.001229 | 0.000972 |
| function_n_test.test | RUN | 0.223426 | 1.082666 | 0.921183 | 0.001282 | 0.001264 | 0.001048 |
| allocator_test.test | RUN | 0.176692 | 0.619273 | 0.604826 | 0.001291 | 0.001138 | 0.001171 |
| stateless_test.test | RUN | 0.129292 | 0.319113 | 0.378595 | 0.001209 | 0.001344 | 0.001043 |
| lambda_test.test | RUN | 0.276476 | 0.788395 | 0.819457 | 0.001170 | 0.001189 | 0.001164 |
| function_test_fail1.test | COMPILE_FAIL | 0.095181 | 0.214227 | 0.260761 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.096416 | 0.221534 | 0.263228 | — | — | — |
| function_30.test | COMPILE | 0.098512 | 0.226244 | 0.268030 | — | — | — |
| function_30_repeat.test | COMPILE | 0.101810 | 0.224534 | 0.273632 | — | — | — |
| function_arith_cxx98.test | RUN | 0.131147 | 0.393497 | 0.420109 | 0.001193 | 0.001184 | 0.001082 |
| function_arith_portable.test | RUN | 0.131105 | 0.365200 | 0.387294 | 0.001081 | 0.001203 | 0.000985 |
| sum_avg_cxx98.test | RUN | 0.128969 | 0.317272 | 0.376359 | 0.001104 | 0.001160 | 0.001054 |
| sum_avg_portable.test | RUN | 0.124088 | 0.288283 | 0.361058 | 0.001151 | 0.001181 | 0.001046 |
| mem_fun_cxx98.test | RUN | 0.146348 | 0.452567 | 0.480771 | 0.001259 | 0.001116 | 0.000937 |
| mem_fun_portable.test | RUN | 0.142164 | 0.414447 | 0.447073 | 0.001150 | 0.001130 | 0.000980 |
| std_bind_cxx98.test | RUN | 0.133526 | 0.376954 | 0.412955 | 0.001126 | 0.001337 | 0.001030 |
| std_bind_portable.test | RUN | 0.135054 | 0.352332 | 0.384714 | 0.001173 | 0.001311 | 0.001023 |
| function_ref_cxx98.test | RUN | 0.124287 | 0.318691 | 0.372223 | 0.001328 | 0.001278 | 0.001032 |
| function_ref_portable.test | RUN | 0.124933 | 0.284829 | 0.357632 | 0.001129 | 0.001222 | 0.000939 |
| contains_test.test | RUN | 0.165095 | 0.608461 | 0.585369 | 0.001217 | 0.001285 | 0.001002 |
| contains2_test.test | RUN | 0.142742 | 0.440245 | 0.454115 | 0.001244 | 0.001228 | 0.001043 |
| nothrow_swap.test | RUN | 0.139030 | 0.420309 | 0.439464 | 0.001259 | 0.001300 | 0.001026 |
| rvalues_test.test | RUN | 0.154452 | 0.507985 | 0.503614 | 0.001199 | 0.001187 | 0.001030 |
| function_typeof_test.test | COMPILE | 0.101902 | 0.220784 | 0.266730 | — | — | — |
| result_arg_types_test.test | RUN | 0.146445 | 0.344015 | 0.459018 | 0.001131 | 0.001106 | 0.001077 |
| result_arg_n_types_test.test | RUN | 0.155282 | 0.378797 | 0.534967 | 0.001177 | 0.001272 | 0.001014 |
| test_bad_function_call_shared.test | RUN | 0.128950 | 0.319331 | 0.373983 | 0.001478 | 0.001215 | 0.001151 |
| test_bad_function_call_static.test | RUN | 0.130699 | 0.321241 | 0.379335 | 0.001231 | 0.001179 | 0.001031 |
| mixed_cxxstd_shared.test | RUN | 0.135722 | 0.379831 | 0.414763 | 0.001284 | 0.001251 | 0.001321 |
| mixed_cxxstd_static.test | RUN | 0.136228 | 0.376053 | 0.425566 | 0.001132 | 0.001274 | 0.001058 |
| mixed_cxxstd_shared_0x.test | RUN | 0.136564 | 0.376295 | 0.425703 | 0.001272 | 0.001392 | 0.001191 |
| mixed_cxxstd_static_0x.test | RUN | 0.136909 | 0.376514 | 0.428640 | 0.001194 | 0.001236 | 0.001164 |
| mixed_cxxstd_shared_14.test | RUN | 0.135194 | 0.376211 | 0.424059 | 0.001129 | 0.001291 | 0.001148 |
| mixed_cxxstd_static_14.test | RUN | 0.133863 | 0.381762 | 0.425119 | 0.001089 | 0.001334 | 0.000985 |
| return_function_shared.test | RUN | 0.133937 | 0.378729 | 0.422255 | 0.001263 | 0.001225 | 0.001178 |
| return_function_static.test | RUN | 0.131977 | 0.380301 | 0.415579 | 0.001166 | 0.001121 | 0.001097 |
| return_function_shared_0x.test | RUN | 0.137987 | 0.383453 | 0.414653 | 0.001264 | 0.001356 | 0.001132 |
| return_function_static_0x.test | RUN | 0.133915 | 0.380153 | 0.407930 | 0.001141 | 0.001232 | 0.001061 |
| return_function_shared_14.test | RUN | 0.134571 | 0.386597 | 0.418930 | 0.001337 | 0.001239 | 0.001102 |
| return_function_static_14.test | RUN | 0.134445 | 0.379501 | 0.421095 | 0.001246 | 0.001183 | 0.001056 |
| quick.test | RUN | 0.134166 | 0.383248 | 0.412494 | 0.001121 | 0.001202 | 0.001139 |
| issue_42.test | COMPILE | 0.103867 | 0.243586 | 0.283796 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.175423 | 0.526785 | 0.598877 | 0.001133 | 0.001311 | 0.001187 |
| contains_test_no_rtti.test | RUN | 0.166163 | 0.603816 | 0.588332 | 0.001156 | 0.001220 | 0.001141 |
| contains2_test_no_rtti.test | RUN | 0.143369 | 0.436630 | 0.456200 | 0.000865 | 0.001216 | 0.001033 |
| contains3_test.test | RUN | 0.132575 | 0.334312 | 0.405996 | 0.001090 | 0.001291 | 0.001126 |
| contains3_test_no_rtti.test | RUN | 0.090992 | 0.284990 | 0.282135 | 0.000818 | 0.000834 | 0.000774 |
| issue_53.test | COMPILE | 0.082146 | 0.190387 | 0.193819 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.009× | 0.991×, 1.028× | 0.969× |
| clang | 0.978× | 0.975×, 0.980× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000736s | 0.000749s | 0.000720s | byte equality observed |
| contains2_test.test | 10 | 0.000733s | 0.000744s | 0.000708s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000733s | 0.000740s | 0.000717s | byte equality observed |
| contains3_test.test | 10 | 0.000729s | 0.000728s | 0.000721s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000716s | 0.000718s | 0.000726s | byte equality observed |
| contains_test.test | 10 | 0.000726s | 0.000729s | 0.000738s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000724s | 0.000717s | 0.000723s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000736s | 0.000717s | 0.000715s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000735s | 0.000749s | 0.000728s | byte equality observed |
| function_arith_portable.test | 10 | 0.000739s | 0.000741s | 0.000736s | byte equality observed |
| function_n_test.test | 10 | 0.000740s | 0.000737s | 0.000716s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000707s | 0.000708s | 0.000701s | byte equality observed |
| function_ref_portable.test | 10 | 0.000709s | 0.000694s | 0.000712s | byte equality observed |
| function_test.test | 10 | 0.000773s | 0.000761s | 0.000749s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000746s | 0.000748s | 0.000753s | byte equality observed |
| lambda_test.test | 10 | 0.000725s | 0.000727s | 0.000736s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000740s | 0.000732s | 0.000716s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000735s | 0.000738s | 0.000727s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000802s | 0.000777s | 0.000775s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000828s | 0.000800s | 0.000777s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000838s | 0.000788s | 0.000772s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000826s | 0.000743s | 0.000729s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000804s | 0.000765s | 0.000749s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000813s | 0.000769s | 0.000777s | byte equality observed |
| nothrow_swap.test | 10 | 0.000803s | 0.000797s | 0.000812s | byte equality observed |
| quick.test | 10 | 0.000830s | 0.000791s | 0.000775s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000786s | 0.000801s | 0.000784s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000769s | 0.000816s | 0.000785s | byte equality observed |
| return_function_shared.test | 10 | 0.000835s | 0.000875s | 0.000818s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000853s | 0.000833s | 0.000831s | byte equality observed |
| return_function_shared_14.test | 10 | 0.000853s | 0.000831s | 0.000835s | byte equality observed |
| return_function_static.test | 10 | 0.000788s | 0.000781s | 0.000778s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000795s | 0.000791s | 0.000816s | byte equality observed |
| return_function_static_14.test | 10 | 0.000800s | 0.000812s | 0.000821s | byte equality observed |
| rvalues_test.test | 10 | 0.000794s | 0.000817s | 0.000805s | byte equality observed |
| stateless_test.test | 10 | 0.000791s | 0.000831s | 0.000794s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000798s | 0.000789s | 0.000757s | byte equality observed |
| std_bind_portable.test | 10 | 0.000764s | 0.000747s | 0.000747s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000758s | 0.000765s | 0.000784s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000759s | 0.000761s | 0.000758s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.000836s | 0.000846s | 0.000842s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000816s | 0.000806s | 0.000802s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
