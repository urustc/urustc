# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.238960 | 1.361664 | 1.126288 | 0.001253 | 0.001445 | 0.001057 |
| function_test_no_rtti.test | RUN | 0.239490 | 1.381320 | 1.128261 | 0.001210 | 0.001232 | 0.001219 |
| function_n_test.test | RUN | 0.225131 | 1.110090 | 0.963596 | 0.001228 | 0.001407 | 0.001316 |
| allocator_test.test | RUN | 0.179777 | 0.630703 | 0.630988 | 0.001547 | 0.001194 | 0.001344 |
| stateless_test.test | RUN | 0.134287 | 0.327707 | 0.397867 | 0.001381 | 0.001137 | 0.001119 |
| lambda_test.test | RUN | 0.282870 | 0.814583 | 0.842869 | 0.001248 | 0.001251 | 0.001217 |
| function_test_fail1.test | COMPILE_FAIL | 0.101105 | 0.222998 | 0.266312 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.103210 | 0.220335 | 0.265015 | — | — | — |
| function_30.test | COMPILE | 0.104884 | 0.231240 | 0.263307 | — | — | — |
| function_30_repeat.test | COMPILE | 0.105123 | 0.235610 | 0.289329 | — | — | — |
| function_arith_cxx98.test | RUN | 0.143184 | 0.399963 | 0.428159 | 0.001346 | 0.001282 | 0.001292 |
| function_arith_portable.test | RUN | 0.135024 | 0.376393 | 0.407856 | 0.001098 | 0.001157 | 0.001106 |
| sum_avg_cxx98.test | RUN | 0.130014 | 0.324051 | 0.389296 | 0.001106 | 0.001060 | 0.001199 |
| sum_avg_portable.test | RUN | 0.133062 | 0.295353 | 0.371826 | 0.001391 | 0.001154 | 0.001105 |
| mem_fun_cxx98.test | RUN | 0.151213 | 0.468884 | 0.488870 | 0.001576 | 0.001191 | 0.001090 |
| mem_fun_portable.test | RUN | 0.146782 | 0.422096 | 0.464911 | 0.001382 | 0.001091 | 0.001065 |
| std_bind_cxx98.test | RUN | 0.142465 | 0.383254 | 0.429093 | 0.001299 | 0.001242 | 0.001228 |
| std_bind_portable.test | RUN | 0.141472 | 0.359663 | 0.396125 | 0.001354 | 0.001371 | 0.001270 |
| function_ref_cxx98.test | RUN | 0.132030 | 0.322795 | 0.380196 | 0.001270 | 0.001117 | 0.001082 |
| function_ref_portable.test | RUN | 0.130922 | 0.288699 | 0.373179 | 0.001298 | 0.001201 | 0.001125 |
| contains_test.test | RUN | 0.162916 | 0.623911 | 0.609005 | 0.000885 | 0.001160 | 0.001268 |
| contains2_test.test | RUN | 0.151995 | 0.452632 | 0.459474 | 0.001405 | 0.001194 | 0.001121 |
| nothrow_swap.test | RUN | 0.142680 | 0.420522 | 0.454545 | 0.001238 | 0.001279 | 0.001225 |
| rvalues_test.test | RUN | 0.158456 | 0.514868 | 0.512185 | 0.001385 | 0.001182 | 0.001089 |
| function_typeof_test.test | COMPILE | 0.107613 | 0.226826 | 0.266561 | — | — | — |
| result_arg_types_test.test | RUN | 0.150674 | 0.344494 | 0.468346 | 0.001282 | 0.001368 | 0.001286 |
| result_arg_n_types_test.test | RUN | 0.161592 | 0.383987 | 0.550530 | 0.001247 | 0.001214 | 0.001192 |
| test_bad_function_call_shared.test | RUN | 0.136371 | 0.325210 | 0.392957 | 0.001508 | 0.001466 | 0.001461 |
| test_bad_function_call_static.test | RUN | 0.132555 | 0.324035 | 0.389068 | 0.001190 | 0.001343 | 0.001214 |
| mixed_cxxstd_shared.test | RUN | 0.142142 | 0.377472 | 0.445016 | 0.001410 | 0.001322 | 0.001189 |
| mixed_cxxstd_static.test | RUN | 0.141136 | 0.383679 | 0.446575 | 0.001196 | 0.001268 | 0.001252 |
| mixed_cxxstd_shared_0x.test | RUN | 0.143148 | 0.389621 | 0.426854 | 0.001336 | 0.001214 | 0.001327 |
| mixed_cxxstd_static_0x.test | RUN | 0.141329 | 0.376666 | 0.438051 | 0.001493 | 0.001372 | 0.001186 |
| mixed_cxxstd_shared_14.test | RUN | 0.142872 | 0.384564 | 0.443084 | 0.001450 | 0.001196 | 0.001224 |
| mixed_cxxstd_static_14.test | RUN | 0.142503 | 0.383104 | 0.438906 | 0.001283 | 0.001209 | 0.001219 |
| return_function_shared.test | RUN | 0.140872 | 0.386717 | 0.429414 | 0.001426 | 0.001274 | 0.001241 |
| return_function_static.test | RUN | 0.140497 | 0.392466 | 0.433983 | 0.001259 | 0.001179 | 0.001159 |
| return_function_shared_0x.test | RUN | 0.140345 | 0.387208 | 0.436122 | 0.001108 | 0.001343 | 0.001274 |
| return_function_static_0x.test | RUN | 0.138703 | 0.382827 | 0.431557 | 0.001347 | 0.001321 | 0.001293 |
| return_function_shared_14.test | RUN | 0.139545 | 0.381376 | 0.431246 | 0.001441 | 0.001302 | 0.001419 |
| return_function_static_14.test | RUN | 0.138969 | 0.390389 | 0.426219 | 0.001265 | 0.001240 | 0.001291 |
| quick.test | RUN | 0.136592 | 0.388558 | 0.406550 | 0.001298 | 0.001226 | 0.001329 |
| issue_42.test | COMPILE | 0.107322 | 0.242388 | 0.275679 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.185260 | 0.531701 | 0.624210 | 0.000834 | 0.001362 | 0.001172 |
| contains_test_no_rtti.test | RUN | 0.166506 | 0.608762 | 0.608082 | 0.001326 | 0.001158 | 0.001181 |
| contains2_test_no_rtti.test | RUN | 0.147864 | 0.443785 | 0.467321 | 0.001368 | 0.001268 | 0.001146 |
| contains3_test.test | RUN | 0.136587 | 0.345932 | 0.417549 | 0.000878 | 0.001326 | 0.001094 |
| contains3_test_no_rtti.test | RUN | 0.095572 | 0.294461 | 0.295498 | 0.001028 | 0.000870 | 0.000871 |
| issue_53.test | COMPILE | 0.083931 | 0.190812 | 0.207844 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.999× | 1.001×, 0.996× | 0.995× |
| clang | 0.985× | 0.986×, 0.983× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000753s | 0.000750s | 0.000763s | byte equality observed |
| contains2_test.test | 10 | 0.000743s | 0.000739s | 0.000742s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000745s | 0.000754s | 0.000755s | byte equality observed |
| contains3_test.test | 10 | 0.000737s | 0.000744s | 0.000761s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000733s | 0.000729s | 0.000747s | byte equality observed |
| contains_test.test | 10 | 0.000753s | 0.000761s | 0.000762s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000754s | 0.000749s | 0.000742s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000747s | 0.000737s | 0.000735s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000766s | 0.000763s | 0.000738s | byte equality observed |
| function_arith_portable.test | 10 | 0.000754s | 0.000775s | 0.000749s | byte equality observed |
| function_n_test.test | 10 | 0.000769s | 0.000759s | 0.000750s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000723s | 0.000720s | 0.000706s | byte equality observed |
| function_ref_portable.test | 10 | 0.000741s | 0.000733s | 0.000716s | byte equality observed |
| function_test.test | 10 | 0.000793s | 0.000785s | 0.000757s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000816s | 0.000792s | 0.000769s | byte equality observed |
| lambda_test.test | 10 | 0.000793s | 0.000777s | 0.000740s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000819s | 0.000809s | 0.000739s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000815s | 0.000818s | 0.000747s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000861s | 0.000861s | 0.000791s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000862s | 0.000883s | 0.000821s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000868s | 0.000878s | 0.000884s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000803s | 0.000812s | 0.000821s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000822s | 0.000809s | 0.000825s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000828s | 0.000827s | 0.000854s | byte equality observed |
| nothrow_swap.test | 10 | 0.000826s | 0.000844s | 0.000814s | byte equality observed |
| quick.test | 10 | 0.000812s | 0.000824s | 0.000816s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000838s | 0.000801s | 0.000822s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000829s | 0.000824s | 0.000829s | byte equality observed |
| return_function_shared.test | 10 | 0.000864s | 0.000851s | 0.000870s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000898s | 0.000857s | 0.000878s | byte equality observed |
| return_function_shared_14.test | 10 | 0.000872s | 0.000864s | 0.000880s | byte equality observed |
| return_function_static.test | 10 | 0.000825s | 0.000808s | 0.000859s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000821s | 0.000804s | 0.000829s | byte equality observed |
| return_function_static_14.test | 10 | 0.000826s | 0.000851s | 0.000814s | byte equality observed |
| rvalues_test.test | 10 | 0.000828s | 0.000819s | 0.000814s | byte equality observed |
| stateless_test.test | 10 | 0.000788s | 0.000794s | 0.000827s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000787s | 0.000808s | 0.000776s | byte equality observed |
| std_bind_portable.test | 10 | 0.000773s | 0.000777s | 0.000777s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000787s | 0.000788s | 0.000784s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000788s | 0.000774s | 0.000781s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.000872s | 0.000848s | 0.000883s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000831s | 0.000809s | 0.000832s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
