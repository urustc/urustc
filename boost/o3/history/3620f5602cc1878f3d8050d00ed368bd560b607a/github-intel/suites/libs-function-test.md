# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.237108 | 1.350147 | 1.101910 | 0.001165 | 0.001362 | 0.001205 |
| function_test_no_rtti.test | RUN | 0.237140 | 1.345082 | 1.119474 | 0.001115 | 0.001330 | 0.000822 |
| function_n_test.test | RUN | 0.221972 | 1.109128 | 0.924442 | 0.001164 | 0.001195 | 0.001146 |
| allocator_test.test | RUN | 0.176733 | 0.618825 | 0.611423 | 0.001456 | 0.001295 | 0.001115 |
| stateless_test.test | RUN | 0.131858 | 0.323029 | 0.387467 | 0.001266 | 0.001136 | 0.001047 |
| lambda_test.test | RUN | 0.282032 | 0.797922 | 0.836983 | 0.001268 | 0.001317 | 0.001111 |
| function_test_fail1.test | COMPILE_FAIL | 0.097983 | 0.217731 | 0.255110 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.100536 | 0.217651 | 0.260561 | — | — | — |
| function_30.test | COMPILE | 0.103382 | 0.224229 | 0.267164 | — | — | — |
| function_30_repeat.test | COMPILE | 0.103710 | 0.232172 | 0.266353 | — | — | — |
| function_arith_cxx98.test | RUN | 0.137788 | 0.388728 | 0.420840 | 0.001392 | 0.001248 | 0.001094 |
| function_arith_portable.test | RUN | 0.132534 | 0.360710 | 0.389033 | 0.001304 | 0.001144 | 0.001102 |
| sum_avg_cxx98.test | RUN | 0.127696 | 0.314395 | 0.374756 | 0.001085 | 0.001111 | 0.000946 |
| sum_avg_portable.test | RUN | 0.129007 | 0.292185 | 0.361565 | 0.001261 | 0.001182 | 0.001022 |
| mem_fun_cxx98.test | RUN | 0.147616 | 0.463146 | 0.466908 | 0.001344 | 0.001160 | 0.001071 |
| mem_fun_portable.test | RUN | 0.143204 | 0.414942 | 0.437877 | 0.001124 | 0.001183 | 0.000976 |
| std_bind_cxx98.test | RUN | 0.136437 | 0.377708 | 0.410039 | 0.001330 | 0.001331 | 0.001011 |
| std_bind_portable.test | RUN | 0.137267 | 0.356706 | 0.376613 | 0.001204 | 0.001343 | 0.001098 |
| function_ref_cxx98.test | RUN | 0.127721 | 0.319483 | 0.372330 | 0.001244 | 0.001138 | 0.001035 |
| function_ref_portable.test | RUN | 0.126164 | 0.291254 | 0.349440 | 0.001106 | 0.001151 | 0.001085 |
| contains_test.test | RUN | 0.162470 | 0.617247 | 0.584358 | 0.001099 | 0.001256 | 0.001127 |
| contains2_test.test | RUN | 0.146834 | 0.447490 | 0.447185 | 0.001226 | 0.001193 | 0.001083 |
| nothrow_swap.test | RUN | 0.139507 | 0.421518 | 0.426978 | 0.001468 | 0.001318 | 0.001016 |
| rvalues_test.test | RUN | 0.156197 | 0.516169 | 0.505000 | 0.001298 | 0.001136 | 0.001049 |
| function_typeof_test.test | COMPILE | 0.102462 | 0.222402 | 0.263443 | — | — | — |
| result_arg_types_test.test | RUN | 0.146155 | 0.350873 | 0.451971 | 0.000920 | 0.001266 | 0.001052 |
| result_arg_n_types_test.test | RUN | 0.159952 | 0.388425 | 0.528327 | 0.001207 | 0.001328 | 0.001093 |
| test_bad_function_call_shared.test | RUN | 0.128710 | 0.322532 | 0.381589 | 0.001286 | 0.001360 | 0.001067 |
| test_bad_function_call_static.test | RUN | 0.129631 | 0.313003 | 0.369723 | 0.001249 | 0.001296 | 0.001037 |
| mixed_cxxstd_shared.test | RUN | 0.141144 | 0.381931 | 0.426432 | 0.001240 | 0.001296 | 0.001254 |
| mixed_cxxstd_static.test | RUN | 0.138926 | 0.385807 | 0.428417 | 0.001212 | 0.001190 | 0.001022 |
| mixed_cxxstd_shared_0x.test | RUN | 0.137700 | 0.385333 | 0.429809 | 0.001248 | 0.001327 | 0.001135 |
| mixed_cxxstd_static_0x.test | RUN | 0.137248 | 0.380069 | 0.429452 | 0.001248 | 0.001312 | 0.001081 |
| mixed_cxxstd_shared_14.test | RUN | 0.135109 | 0.382250 | 0.423505 | 0.001150 | 0.001339 | 0.001135 |
| mixed_cxxstd_static_14.test | RUN | 0.134765 | 0.381807 | 0.426289 | 0.001133 | 0.001253 | 0.001126 |
| return_function_shared.test | RUN | 0.133095 | 0.386538 | 0.419711 | 0.001380 | 0.001364 | 0.001153 |
| return_function_static.test | RUN | 0.132304 | 0.387933 | 0.410260 | 0.001285 | 0.001170 | 0.001056 |
| return_function_shared_0x.test | RUN | 0.137078 | 0.383364 | 0.421023 | 0.001191 | 0.001350 | 0.001240 |
| return_function_static_0x.test | RUN | 0.135461 | 0.385474 | 0.422032 | 0.001454 | 0.001338 | 0.001109 |
| return_function_shared_14.test | RUN | 0.134412 | 0.385724 | 0.417187 | 0.001128 | 0.001377 | 0.001125 |
| return_function_static_14.test | RUN | 0.133788 | 0.380164 | 0.418149 | 0.001301 | 0.001289 | 0.001048 |
| quick.test | RUN | 0.138905 | 0.384764 | 0.409261 | 0.001156 | 0.001367 | 0.001079 |
| issue_42.test | COMPILE | 0.100612 | 0.243514 | 0.288297 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.177203 | 0.530416 | 0.623655 | 0.001121 | 0.001230 | 0.001158 |
| contains_test_no_rtti.test | RUN | 0.159228 | 0.604135 | 0.589710 | 0.001098 | 0.001259 | 0.001029 |
| contains2_test_no_rtti.test | RUN | 0.141634 | 0.450927 | 0.461311 | 0.001082 | 0.001229 | 0.000975 |
| contains3_test.test | RUN | 0.135122 | 0.347671 | 0.401621 | 0.001245 | 0.001232 | 0.000988 |
| contains3_test_no_rtti.test | RUN | 0.093679 | 0.292051 | 0.270882 | 0.000863 | 0.000886 | 0.000798 |
| issue_53.test | COMPILE | 0.088764 | 0.194999 | 0.194752 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.005× | 1.026×, 0.984× | 1.018× |
| clang | 0.993× | 1.001×, 0.984× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000709s | 0.000712s | 0.000704s | byte equality observed |
| contains2_test.test | 10 | 0.000702s | 0.000712s | 0.000705s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000702s | 0.000722s | 0.000703s | byte equality observed |
| contains3_test.test | 10 | 0.000697s | 0.000715s | 0.000696s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000697s | 0.000722s | 0.000693s | byte equality observed |
| contains_test.test | 10 | 0.000705s | 0.000721s | 0.000704s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000702s | 0.000732s | 0.000724s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000697s | 0.000732s | 0.000723s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000714s | 0.000723s | 0.000729s | byte equality observed |
| function_arith_portable.test | 10 | 0.000711s | 0.000719s | 0.000727s | byte equality observed |
| function_n_test.test | 10 | 0.000713s | 0.000725s | 0.000722s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000674s | 0.000691s | 0.000700s | byte equality observed |
| function_ref_portable.test | 10 | 0.000669s | 0.000696s | 0.000694s | byte equality observed |
| function_test.test | 10 | 0.000747s | 0.000742s | 0.000731s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000741s | 0.000744s | 0.000745s | byte equality observed |
| lambda_test.test | 10 | 0.000704s | 0.000706s | 0.000722s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000712s | 0.000705s | 0.000729s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000702s | 0.000705s | 0.000721s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000757s | 0.000751s | 0.000765s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000762s | 0.000784s | 0.000759s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000786s | 0.000820s | 0.000753s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000755s | 0.000788s | 0.000714s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000774s | 0.000761s | 0.000735s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000775s | 0.000821s | 0.000744s | byte equality observed |
| nothrow_swap.test | 10 | 0.000807s | 0.000818s | 0.000782s | byte equality observed |
| quick.test | 10 | 0.000780s | 0.000797s | 0.000786s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000779s | 0.000785s | 0.000789s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000782s | 0.000772s | 0.000785s | byte equality observed |
| return_function_shared.test | 10 | 0.000829s | 0.000837s | 0.000841s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000834s | 0.000836s | 0.000852s | byte equality observed |
| return_function_shared_14.test | 10 | 0.000842s | 0.000851s | 0.000848s | byte equality observed |
| return_function_static.test | 10 | 0.000805s | 0.000821s | 0.000763s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000818s | 0.000795s | 0.000767s | byte equality observed |
| return_function_static_14.test | 10 | 0.000802s | 0.000802s | 0.000766s | byte equality observed |
| rvalues_test.test | 10 | 0.000767s | 0.000821s | 0.000784s | byte equality observed |
| stateless_test.test | 10 | 0.000788s | 0.000783s | 0.000798s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000773s | 0.000801s | 0.000773s | byte equality observed |
| std_bind_portable.test | 10 | 0.000750s | 0.000759s | 0.000752s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000754s | 0.000746s | 0.000732s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000778s | 0.000772s | 0.000759s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.000842s | 0.000836s | 0.000846s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000832s | 0.000827s | 0.000781s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
