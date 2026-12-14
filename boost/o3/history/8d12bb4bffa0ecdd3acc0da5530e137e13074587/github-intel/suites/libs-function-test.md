# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.244180 | 1.380184 | 1.124581 | 0.001165 | 0.001294 | 0.001186 |
| function_test_no_rtti.test | RUN | 0.242392 | 1.367332 | 1.127823 | 0.001277 | 0.001423 | 0.001115 |
| function_n_test.test | RUN | 0.222102 | 1.130153 | 0.942633 | 0.001348 | 0.001334 | 0.001155 |
| allocator_test.test | RUN | 0.180473 | 0.623861 | 0.624431 | 0.001286 | 0.001477 | 0.001292 |
| stateless_test.test | RUN | 0.133941 | 0.330532 | 0.394262 | 0.001387 | 0.001363 | 0.001073 |
| lambda_test.test | RUN | 0.285391 | 0.823195 | 0.851063 | 0.001481 | 0.001339 | 0.001190 |
| function_test_fail1.test | COMPILE_FAIL | 0.101747 | 0.219872 | 0.260843 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.102088 | 0.224226 | 0.262963 | — | — | — |
| function_30.test | COMPILE | 0.105240 | 0.237133 | 0.272967 | — | — | — |
| function_30_repeat.test | COMPILE | 0.103406 | 0.232868 | 0.279929 | — | — | — |
| function_arith_cxx98.test | RUN | 0.138812 | 0.405649 | 0.423148 | 0.001546 | 0.001281 | 0.001120 |
| function_arith_portable.test | RUN | 0.137969 | 0.378947 | 0.402952 | 0.001264 | 0.001242 | 0.001021 |
| sum_avg_cxx98.test | RUN | 0.132315 | 0.325916 | 0.385156 | 0.001015 | 0.001246 | 0.001128 |
| sum_avg_portable.test | RUN | 0.136306 | 0.301683 | 0.366372 | 0.001297 | 0.001420 | 0.001276 |
| mem_fun_cxx98.test | RUN | 0.152058 | 0.470829 | 0.482484 | 0.001562 | 0.001270 | 0.001161 |
| mem_fun_portable.test | RUN | 0.150773 | 0.436700 | 0.454616 | 0.001308 | 0.001337 | 0.001176 |
| std_bind_cxx98.test | RUN | 0.140413 | 0.391537 | 0.419571 | 0.001264 | 0.001513 | 0.001145 |
| std_bind_portable.test | RUN | 0.133150 | 0.363671 | 0.391456 | 0.001362 | 0.001258 | 0.001169 |
| function_ref_cxx98.test | RUN | 0.133699 | 0.329175 | 0.379047 | 0.001243 | 0.001344 | 0.001079 |
| function_ref_portable.test | RUN | 0.130143 | 0.300746 | 0.358250 | 0.001294 | 0.000946 | 0.001013 |
| contains_test.test | RUN | 0.163305 | 0.638920 | 0.592977 | 0.001237 | 0.001216 | 0.001144 |
| contains2_test.test | RUN | 0.147356 | 0.459583 | 0.463926 | 0.001315 | 0.001237 | 0.001142 |
| nothrow_swap.test | RUN | 0.145126 | 0.433764 | 0.435765 | 0.001363 | 0.001320 | 0.001118 |
| rvalues_test.test | RUN | 0.159173 | 0.523571 | 0.510152 | 0.001310 | 0.001487 | 0.001093 |
| function_typeof_test.test | COMPILE | 0.105066 | 0.231474 | 0.265501 | — | — | — |
| result_arg_types_test.test | RUN | 0.148555 | 0.358901 | 0.444171 | 0.001356 | 0.001558 | 0.001010 |
| result_arg_n_types_test.test | RUN | 0.162989 | 0.386697 | 0.547025 | 0.001293 | 0.001564 | 0.001055 |
| test_bad_function_call_shared.test | RUN | 0.135431 | 0.325168 | 0.389122 | 0.001320 | 0.001485 | 0.001183 |
| test_bad_function_call_static.test | RUN | 0.132260 | 0.326744 | 0.378853 | 0.001384 | 0.001385 | 0.001090 |
| mixed_cxxstd_shared.test | RUN | 0.142968 | 0.393197 | 0.431742 | 0.001549 | 0.001452 | 0.001209 |
| mixed_cxxstd_static.test | RUN | 0.142591 | 0.390800 | 0.427623 | 0.001218 | 0.001180 | 0.001000 |
| mixed_cxxstd_shared_0x.test | RUN | 0.141310 | 0.398765 | 0.428274 | 0.001532 | 0.001594 | 0.001154 |
| mixed_cxxstd_static_0x.test | RUN | 0.142376 | 0.394094 | 0.431168 | 0.001228 | 0.001359 | 0.001099 |
| mixed_cxxstd_shared_14.test | RUN | 0.141225 | 0.391483 | 0.419505 | 0.001363 | 0.001328 | 0.001134 |
| mixed_cxxstd_static_14.test | RUN | 0.142865 | 0.395650 | 0.427319 | 0.001260 | 0.001436 | 0.001060 |
| return_function_shared.test | RUN | 0.140142 | 0.394654 | 0.423369 | 0.001398 | 0.001390 | 0.001172 |
| return_function_static.test | RUN | 0.140301 | 0.395842 | 0.419184 | 0.001438 | 0.001366 | 0.001052 |
| return_function_shared_0x.test | RUN | 0.137825 | 0.398123 | 0.422234 | 0.001439 | 0.001501 | 0.001199 |
| return_function_static_0x.test | RUN | 0.134960 | 0.389832 | 0.420021 | 0.001447 | 0.001514 | 0.001102 |
| return_function_shared_14.test | RUN | 0.137777 | 0.400441 | 0.417923 | 0.001174 | 0.001495 | 0.001308 |
| return_function_static_14.test | RUN | 0.136716 | 0.396097 | 0.414658 | 0.001174 | 0.001464 | 0.001079 |
| quick.test | RUN | 0.142037 | 0.395555 | 0.415539 | 0.001350 | 0.001350 | 0.001157 |
| issue_42.test | COMPILE | 0.108055 | 0.250513 | 0.278881 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.185171 | 0.537686 | 0.611754 | 0.001214 | 0.001394 | 0.001160 |
| contains_test_no_rtti.test | RUN | 0.166483 | 0.626974 | 0.595252 | 0.001334 | 0.001498 | 0.001064 |
| contains2_test_no_rtti.test | RUN | 0.147783 | 0.459973 | 0.464652 | 0.001124 | 0.001450 | 0.000965 |
| contains3_test.test | RUN | 0.137271 | 0.352161 | 0.403742 | 0.000944 | 0.001391 | 0.001143 |
| contains3_test_no_rtti.test | RUN | 0.103740 | 0.313316 | 0.296304 | 0.000981 | 0.000931 | 0.000846 |
| issue_53.test | COMPILE | 0.091139 | 0.189308 | 0.197216 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 1.003×, 0.996× | 0.989× |
| clang | 0.969× | 0.964×, 0.974× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000749s | 0.000748s | 0.000729s | byte equality observed |
| contains2_test.test | 10 | 0.000729s | 0.000742s | 0.000720s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000734s | 0.000725s | 0.000728s | byte equality observed |
| contains3_test.test | 10 | 0.000723s | 0.000734s | 0.000721s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000727s | 0.000736s | 0.000718s | byte equality observed |
| contains_test.test | 10 | 0.000745s | 0.000736s | 0.000718s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000732s | 0.000746s | 0.000713s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000727s | 0.000739s | 0.000719s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000741s | 0.000747s | 0.000721s | byte equality observed |
| function_arith_portable.test | 10 | 0.000736s | 0.000739s | 0.000719s | byte equality observed |
| function_n_test.test | 10 | 0.000744s | 0.000748s | 0.000715s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000713s | 0.000722s | 0.000687s | byte equality observed |
| function_ref_portable.test | 10 | 0.000720s | 0.000710s | 0.000692s | byte equality observed |
| function_test.test | 10 | 0.000784s | 0.000772s | 0.000753s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000756s | 0.000759s | 0.000754s | byte equality observed |
| lambda_test.test | 10 | 0.000761s | 0.000737s | 0.000698s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000795s | 0.000738s | 0.000721s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000804s | 0.000759s | 0.000731s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000837s | 0.000819s | 0.000773s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000844s | 0.000852s | 0.000771s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000849s | 0.000880s | 0.000785s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000794s | 0.000815s | 0.000757s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000807s | 0.000843s | 0.000754s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000789s | 0.000808s | 0.000769s | byte equality observed |
| nothrow_swap.test | 10 | 0.000798s | 0.000812s | 0.000785s | byte equality observed |
| quick.test | 10 | 0.000820s | 0.000807s | 0.000740s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000803s | 0.000797s | 0.000790s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000780s | 0.000806s | 0.000799s | byte equality observed |
| return_function_shared.test | 10 | 0.000862s | 0.000841s | 0.000844s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000841s | 0.000830s | 0.000854s | byte equality observed |
| return_function_shared_14.test | 10 | 0.000848s | 0.000830s | 0.000840s | byte equality observed |
| return_function_static.test | 10 | 0.000806s | 0.000816s | 0.000795s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000804s | 0.000840s | 0.000775s | byte equality observed |
| return_function_static_14.test | 10 | 0.000834s | 0.000809s | 0.000787s | byte equality observed |
| rvalues_test.test | 10 | 0.000807s | 0.000820s | 0.000801s | byte equality observed |
| stateless_test.test | 10 | 0.000802s | 0.000814s | 0.000778s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000785s | 0.000797s | 0.000765s | byte equality observed |
| std_bind_portable.test | 10 | 0.000768s | 0.000766s | 0.000763s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000764s | 0.000789s | 0.000747s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000768s | 0.000792s | 0.000774s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.000853s | 0.000848s | 0.000850s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000829s | 0.000813s | 0.000818s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
