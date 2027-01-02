# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.251884 | 1.346486 | 1.148124 | 0.001211 | 0.001177 | 0.001180 |
| function_test_no_rtti.test | RUN | 0.244525 | 1.336050 | 1.153562 | 0.001291 | 0.001250 | 0.001210 |
| function_n_test.test | RUN | 0.225421 | 1.091272 | 0.944962 | 0.001316 | 0.001368 | 0.001191 |
| allocator_test.test | RUN | 0.174524 | 0.619056 | 0.620319 | 0.001314 | 0.001256 | 0.001139 |
| stateless_test.test | RUN | 0.130343 | 0.324746 | 0.389110 | 0.001198 | 0.001301 | 0.001189 |
| lambda_test.test | RUN | 0.278700 | 0.796096 | 0.855929 | 0.001266 | 0.001239 | 0.001307 |
| function_test_fail1.test | COMPILE_FAIL | 0.099902 | 0.218570 | 0.260272 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.100585 | 0.221049 | 0.265466 | — | — | — |
| function_30.test | COMPILE | 0.099731 | 0.226776 | 0.275926 | — | — | — |
| function_30_repeat.test | COMPILE | 0.102991 | 0.233711 | 0.274440 | — | — | — |
| function_arith_cxx98.test | RUN | 0.135167 | 0.396067 | 0.431137 | 0.001212 | 0.001175 | 0.001298 |
| function_arith_portable.test | RUN | 0.132149 | 0.368366 | 0.392663 | 0.001199 | 0.001414 | 0.001163 |
| sum_avg_cxx98.test | RUN | 0.125698 | 0.317176 | 0.377250 | 0.001278 | 0.001167 | 0.001267 |
| sum_avg_portable.test | RUN | 0.128440 | 0.294992 | 0.373626 | 0.001169 | 0.001292 | 0.001217 |
| mem_fun_cxx98.test | RUN | 0.147246 | 0.460188 | 0.476694 | 0.001169 | 0.001171 | 0.001284 |
| mem_fun_portable.test | RUN | 0.144120 | 0.420031 | 0.444007 | 0.001139 | 0.001176 | 0.001175 |
| std_bind_cxx98.test | RUN | 0.135226 | 0.384275 | 0.423302 | 0.001157 | 0.001294 | 0.001212 |
| std_bind_portable.test | RUN | 0.138626 | 0.355733 | 0.394213 | 0.001295 | 0.001327 | 0.001112 |
| function_ref_cxx98.test | RUN | 0.131083 | 0.319154 | 0.378304 | 0.001125 | 0.001122 | 0.001035 |
| function_ref_portable.test | RUN | 0.127238 | 0.288961 | 0.352805 | 0.001170 | 0.001284 | 0.001126 |
| contains_test.test | RUN | 0.168200 | 0.619313 | 0.595257 | 0.001137 | 0.001237 | 0.001353 |
| contains2_test.test | RUN | 0.148985 | 0.445781 | 0.462456 | 0.001273 | 0.001216 | 0.001127 |
| nothrow_swap.test | RUN | 0.142708 | 0.418065 | 0.445389 | 0.001303 | 0.001250 | 0.001186 |
| rvalues_test.test | RUN | 0.159387 | 0.510108 | 0.515154 | 0.001467 | 0.001144 | 0.001184 |
| function_typeof_test.test | COMPILE | 0.102958 | 0.224991 | 0.275075 | — | — | — |
| result_arg_types_test.test | RUN | 0.152478 | 0.352181 | 0.464336 | 0.001130 | 0.001288 | 0.001321 |
| result_arg_n_types_test.test | RUN | 0.160052 | 0.387257 | 0.544320 | 0.001218 | 0.001275 | 0.001222 |
| test_bad_function_call_shared.test | RUN | 0.129737 | 0.321928 | 0.384208 | 0.001248 | 0.001366 | 0.001307 |
| test_bad_function_call_static.test | RUN | 0.129180 | 0.321247 | 0.390512 | 0.000916 | 0.001280 | 0.001360 |
| mixed_cxxstd_shared.test | RUN | 0.141728 | 0.382199 | 0.432027 | 0.001284 | 0.001326 | 0.001379 |
| mixed_cxxstd_static.test | RUN | 0.137928 | 0.382418 | 0.441664 | 0.001276 | 0.001150 | 0.001209 |
| mixed_cxxstd_shared_0x.test | RUN | 0.136760 | 0.385427 | 0.426850 | 0.001420 | 0.001447 | 0.001260 |
| mixed_cxxstd_static_0x.test | RUN | 0.140831 | 0.381557 | 0.438028 | 0.001286 | 0.001380 | 0.001182 |
| mixed_cxxstd_shared_14.test | RUN | 0.135490 | 0.384469 | 0.429384 | 0.001240 | 0.001327 | 0.001328 |
| mixed_cxxstd_static_14.test | RUN | 0.138974 | 0.382599 | 0.433635 | 0.001265 | 0.001319 | 0.001130 |
| return_function_shared.test | RUN | 0.135629 | 0.387470 | 0.420829 | 0.001135 | 0.001330 | 0.001292 |
| return_function_static.test | RUN | 0.135703 | 0.386055 | 0.422119 | 0.001176 | 0.001280 | 0.001074 |
| return_function_shared_0x.test | RUN | 0.135379 | 0.389712 | 0.419692 | 0.001368 | 0.001342 | 0.001388 |
| return_function_static_0x.test | RUN | 0.135604 | 0.384738 | 0.418588 | 0.001285 | 0.001302 | 0.001115 |
| return_function_shared_14.test | RUN | 0.134510 | 0.385530 | 0.423558 | 0.001266 | 0.001409 | 0.001228 |
| return_function_static_14.test | RUN | 0.135802 | 0.384893 | 0.424617 | 0.001246 | 0.001308 | 0.001225 |
| quick.test | RUN | 0.137703 | 0.385898 | 0.404487 | 0.001194 | 0.001302 | 0.001294 |
| issue_42.test | COMPILE | 0.105620 | 0.242750 | 0.285946 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.181054 | 0.523535 | 0.617293 | 0.001353 | 0.001085 | 0.001091 |
| contains_test_no_rtti.test | RUN | 0.166288 | 0.605721 | 0.602162 | 0.001094 | 0.001095 | 0.001108 |
| contains2_test_no_rtti.test | RUN | 0.147530 | 0.450241 | 0.466650 | 0.001109 | 0.001323 | 0.001105 |
| contains3_test.test | RUN | 0.135032 | 0.341673 | 0.410024 | 0.001109 | 0.001212 | 0.001060 |
| contains3_test_no_rtti.test | RUN | 0.091071 | 0.297088 | 0.260934 | 0.000917 | 0.000870 | 0.000826 |
| issue_53.test | COMPILE | 0.079219 | 0.200995 | 0.199273 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.997× | 1.007×, 0.987× | 1.004× |
| clang | 0.979× | 0.989×, 0.970× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000742s | 0.000734s | 0.000737s | byte equality observed |
| contains2_test.test | 10 | 0.000736s | 0.000734s | 0.000731s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000724s | 0.000736s | 0.000728s | byte equality observed |
| contains3_test.test | 10 | 0.000722s | 0.000727s | 0.000729s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000737s | 0.000735s | 0.000725s | byte equality observed |
| contains_test.test | 10 | 0.000735s | 0.000738s | 0.000730s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000736s | 0.000738s | 0.000730s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000714s | 0.000734s | 0.000727s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000728s | 0.000744s | 0.000735s | byte equality observed |
| function_arith_portable.test | 10 | 0.000720s | 0.000725s | 0.000729s | byte equality observed |
| function_n_test.test | 10 | 0.000748s | 0.000738s | 0.000722s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000702s | 0.000706s | 0.000695s | byte equality observed |
| function_ref_portable.test | 10 | 0.000705s | 0.000711s | 0.000696s | byte equality observed |
| function_test.test | 10 | 0.000770s | 0.000763s | 0.000761s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000769s | 0.000772s | 0.000760s | byte equality observed |
| lambda_test.test | 10 | 0.000744s | 0.000755s | 0.000716s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000766s | 0.000800s | 0.000716s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000799s | 0.000795s | 0.000727s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000840s | 0.000834s | 0.000771s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000850s | 0.000831s | 0.000768s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000829s | 0.000845s | 0.000781s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000823s | 0.000792s | 0.000758s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000788s | 0.000788s | 0.000784s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000796s | 0.000776s | 0.000769s | byte equality observed |
| nothrow_swap.test | 10 | 0.000783s | 0.000833s | 0.000791s | byte equality observed |
| quick.test | 10 | 0.000792s | 0.000787s | 0.000765s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000796s | 0.000786s | 0.000791s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000790s | 0.000801s | 0.000817s | byte equality observed |
| return_function_shared.test | 10 | 0.000823s | 0.000844s | 0.000837s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000872s | 0.000829s | 0.000841s | byte equality observed |
| return_function_shared_14.test | 10 | 0.000849s | 0.000857s | 0.000846s | byte equality observed |
| return_function_static.test | 10 | 0.000773s | 0.000765s | 0.000819s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000786s | 0.000784s | 0.000818s | byte equality observed |
| return_function_static_14.test | 10 | 0.000794s | 0.000792s | 0.000791s | byte equality observed |
| rvalues_test.test | 10 | 0.000790s | 0.000793s | 0.000780s | byte equality observed |
| stateless_test.test | 10 | 0.000778s | 0.000786s | 0.000808s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000777s | 0.000742s | 0.000771s | byte equality observed |
| std_bind_portable.test | 10 | 0.000787s | 0.000766s | 0.000775s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000789s | 0.000745s | 0.000774s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000780s | 0.000775s | 0.000748s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.000855s | 0.000831s | 0.000834s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000838s | 0.000787s | 0.000800s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
