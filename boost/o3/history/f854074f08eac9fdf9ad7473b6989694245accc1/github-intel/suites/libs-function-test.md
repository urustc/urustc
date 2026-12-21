# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.243642 | 1.373757 | 1.135283 | 0.001295 | 0.001220 | 0.001017 |
| function_test_no_rtti.test | RUN | 0.240011 | 1.373968 | 1.116188 | 0.001333 | 0.001332 | 0.001144 |
| function_n_test.test | RUN | 0.221644 | 1.111156 | 0.940790 | 0.001222 | 0.001281 | 0.001180 |
| allocator_test.test | RUN | 0.174445 | 0.623936 | 0.614154 | 0.001334 | 0.001256 | 0.001110 |
| stateless_test.test | RUN | 0.123128 | 0.326813 | 0.396145 | 0.001223 | 0.001274 | 0.001038 |
| lambda_test.test | RUN | 0.280461 | 0.816696 | 0.841213 | 0.001309 | 0.001358 | 0.001156 |
| function_test_fail1.test | COMPILE_FAIL | 0.093013 | 0.214999 | 0.263970 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.096742 | 0.221371 | 0.265311 | — | — | — |
| function_30.test | COMPILE | 0.096422 | 0.233657 | 0.270530 | — | — | — |
| function_30_repeat.test | COMPILE | 0.098323 | 0.231198 | 0.278150 | — | — | — |
| function_arith_cxx98.test | RUN | 0.131495 | 0.401260 | 0.427306 | 0.001394 | 0.001153 | 0.001163 |
| function_arith_portable.test | RUN | 0.134672 | 0.372560 | 0.393670 | 0.001165 | 0.001143 | 0.001102 |
| sum_avg_cxx98.test | RUN | 0.121519 | 0.324381 | 0.387185 | 0.001285 | 0.001379 | 0.001009 |
| sum_avg_portable.test | RUN | 0.125253 | 0.298271 | 0.366898 | 0.001142 | 0.001272 | 0.001035 |
| mem_fun_cxx98.test | RUN | 0.145892 | 0.469097 | 0.488173 | 0.001232 | 0.001180 | 0.000934 |
| mem_fun_portable.test | RUN | 0.146089 | 0.415659 | 0.442625 | 0.001185 | 0.001234 | 0.000985 |
| std_bind_cxx98.test | RUN | 0.138822 | 0.382086 | 0.416319 | 0.001236 | 0.001169 | 0.001101 |
| std_bind_portable.test | RUN | 0.134716 | 0.366952 | 0.380463 | 0.001180 | 0.001319 | 0.000955 |
| function_ref_cxx98.test | RUN | 0.127828 | 0.324282 | 0.373064 | 0.001166 | 0.001139 | 0.001045 |
| function_ref_portable.test | RUN | 0.127174 | 0.290851 | 0.361109 | 0.001095 | 0.001248 | 0.001066 |
| contains_test.test | RUN | 0.167616 | 0.624862 | 0.596836 | 0.001104 | 0.001200 | 0.001073 |
| contains2_test.test | RUN | 0.143467 | 0.449328 | 0.450046 | 0.001184 | 0.001140 | 0.001124 |
| nothrow_swap.test | RUN | 0.138125 | 0.428100 | 0.441423 | 0.000865 | 0.001284 | 0.001093 |
| rvalues_test.test | RUN | 0.156156 | 0.515878 | 0.513167 | 0.001262 | 0.001231 | 0.001076 |
| function_typeof_test.test | COMPILE | 0.101012 | 0.224826 | 0.260973 | — | — | — |
| result_arg_types_test.test | RUN | 0.127107 | 0.356529 | 0.459992 | 0.001066 | 0.001205 | 0.001142 |
| result_arg_n_types_test.test | RUN | 0.160322 | 0.396358 | 0.534090 | 0.001176 | 0.001465 | 0.001039 |
| test_bad_function_call_shared.test | RUN | 0.128723 | 0.319149 | 0.383135 | 0.001220 | 0.001371 | 0.001162 |
| test_bad_function_call_static.test | RUN | 0.122423 | 0.325041 | 0.385147 | 0.001125 | 0.001286 | 0.001051 |
| mixed_cxxstd_shared.test | RUN | 0.133206 | 0.385727 | 0.433370 | 0.001322 | 0.001401 | 0.001119 |
| mixed_cxxstd_static.test | RUN | 0.137903 | 0.384642 | 0.427086 | 0.001088 | 0.001247 | 0.001100 |
| mixed_cxxstd_shared_0x.test | RUN | 0.135402 | 0.388141 | 0.434041 | 0.001241 | 0.001589 | 0.001174 |
| mixed_cxxstd_static_0x.test | RUN | 0.135958 | 0.386598 | 0.437912 | 0.001142 | 0.001509 | 0.001115 |
| mixed_cxxstd_shared_14.test | RUN | 0.135731 | 0.389345 | 0.438008 | 0.001196 | 0.001233 | 0.001292 |
| mixed_cxxstd_static_14.test | RUN | 0.140007 | 0.391836 | 0.438023 | 0.001194 | 0.001412 | 0.001099 |
| return_function_shared.test | RUN | 0.133694 | 0.388084 | 0.428164 | 0.001485 | 0.001480 | 0.001166 |
| return_function_static.test | RUN | 0.134585 | 0.390815 | 0.417614 | 0.001132 | 0.001437 | 0.001119 |
| return_function_shared_0x.test | RUN | 0.131763 | 0.391757 | 0.422384 | 0.001226 | 0.001422 | 0.001220 |
| return_function_static_0x.test | RUN | 0.133161 | 0.386510 | 0.417264 | 0.001212 | 0.001399 | 0.001134 |
| return_function_shared_14.test | RUN | 0.131530 | 0.392562 | 0.425974 | 0.001174 | 0.001522 | 0.001293 |
| return_function_static_14.test | RUN | 0.135022 | 0.387466 | 0.426858 | 0.001216 | 0.001352 | 0.001053 |
| quick.test | RUN | 0.136364 | 0.395524 | 0.419610 | 0.001164 | 0.001177 | 0.001052 |
| issue_42.test | COMPILE | 0.104442 | 0.250314 | 0.285962 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.175535 | 0.540141 | 0.625518 | 0.001073 | 0.001297 | 0.001205 |
| contains_test_no_rtti.test | RUN | 0.165074 | 0.621055 | 0.610866 | 0.001090 | 0.000954 | 0.001069 |
| contains2_test_no_rtti.test | RUN | 0.146132 | 0.441055 | 0.460537 | 0.000937 | 0.001438 | 0.000853 |
| contains3_test.test | RUN | 0.134062 | 0.343738 | 0.410674 | 0.000790 | 0.001210 | 0.001096 |
| contains3_test_no_rtti.test | RUN | 0.103207 | 0.307526 | 0.290017 | 0.000815 | 0.000925 | 0.000833 |
| issue_53.test | COMPILE | 0.087812 | 0.216894 | 0.201970 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.998× | 0.997×, 1.000× | 1.021× |
| clang | 0.987× | 1.006×, 0.968× | 1.008× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000726s | 0.000749s | 0.000733s | byte equality observed |
| contains2_test.test | 10 | 0.000717s | 0.000742s | 0.000722s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000724s | 0.000726s | 0.000725s | byte equality observed |
| contains3_test.test | 10 | 0.000734s | 0.000739s | 0.000719s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000726s | 0.000730s | 0.000707s | byte equality observed |
| contains_test.test | 10 | 0.000736s | 0.000738s | 0.000733s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000740s | 0.000737s | 0.000724s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000726s | 0.000729s | 0.000734s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000747s | 0.000751s | 0.000736s | byte equality observed |
| function_arith_portable.test | 10 | 0.000742s | 0.000737s | 0.000738s | byte equality observed |
| function_n_test.test | 10 | 0.000743s | 0.000740s | 0.000720s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000705s | 0.000710s | 0.000710s | byte equality observed |
| function_ref_portable.test | 10 | 0.000718s | 0.000709s | 0.000713s | byte equality observed |
| function_test.test | 10 | 0.000765s | 0.000782s | 0.000773s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000776s | 0.000768s | 0.000744s | byte equality observed |
| lambda_test.test | 10 | 0.000739s | 0.000771s | 0.000713s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000741s | 0.000769s | 0.000718s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000780s | 0.000763s | 0.000734s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000833s | 0.000862s | 0.000777s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000851s | 0.000830s | 0.000781s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000839s | 0.000835s | 0.000819s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000812s | 0.000801s | 0.000824s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000829s | 0.000797s | 0.000788s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000807s | 0.000812s | 0.000801s | byte equality observed |
| nothrow_swap.test | 10 | 0.000792s | 0.000823s | 0.000769s | byte equality observed |
| quick.test | 10 | 0.000801s | 0.000796s | 0.000762s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000790s | 0.000784s | 0.000793s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000774s | 0.000811s | 0.000822s | byte equality observed |
| return_function_shared.test | 10 | 0.000844s | 0.000837s | 0.000873s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000849s | 0.000836s | 0.000842s | byte equality observed |
| return_function_shared_14.test | 10 | 0.000846s | 0.000861s | 0.000834s | byte equality observed |
| return_function_static.test | 10 | 0.000820s | 0.000810s | 0.000788s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000803s | 0.000813s | 0.000796s | byte equality observed |
| return_function_static_14.test | 10 | 0.000790s | 0.000788s | 0.000793s | byte equality observed |
| rvalues_test.test | 10 | 0.000820s | 0.000782s | 0.000813s | byte equality observed |
| stateless_test.test | 10 | 0.000815s | 0.000811s | 0.000802s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000782s | 0.000811s | 0.000778s | byte equality observed |
| std_bind_portable.test | 10 | 0.000771s | 0.000801s | 0.000767s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000771s | 0.000778s | 0.000771s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000786s | 0.000792s | 0.000773s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.000863s | 0.000849s | 0.000866s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000832s | 0.000824s | 0.000816s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
