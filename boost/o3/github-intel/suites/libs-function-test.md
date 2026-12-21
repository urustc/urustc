# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.246283 | 1.353346 | 1.134949 | 0.001118 | 0.001273 | 0.001115 |
| function_test_no_rtti.test | RUN | 0.240645 | 1.316911 | 1.127107 | 0.001174 | 0.001267 | 0.001191 |
| function_n_test.test | RUN | 0.225834 | 1.101481 | 0.947002 | 0.001327 | 0.001334 | 0.001332 |
| allocator_test.test | RUN | 0.180228 | 0.616179 | 0.617115 | 0.001405 | 0.001233 | 0.001166 |
| stateless_test.test | RUN | 0.131996 | 0.317840 | 0.396713 | 0.001328 | 0.001247 | 0.001171 |
| lambda_test.test | RUN | 0.290491 | 0.794728 | 0.846296 | 0.001214 | 0.001340 | 0.001256 |
| function_test_fail1.test | COMPILE_FAIL | 0.097881 | 0.211270 | 0.263242 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.100550 | 0.213416 | 0.265243 | — | — | — |
| function_30.test | COMPILE | 0.103577 | 0.228626 | 0.272148 | — | — | — |
| function_30_repeat.test | COMPILE | 0.104303 | 0.226651 | 0.275913 | — | — | — |
| function_arith_cxx98.test | RUN | 0.138721 | 0.398460 | 0.425177 | 0.001443 | 0.001421 | 0.001134 |
| function_arith_portable.test | RUN | 0.133264 | 0.370303 | 0.400461 | 0.001198 | 0.001097 | 0.001123 |
| sum_avg_cxx98.test | RUN | 0.129129 | 0.322636 | 0.383636 | 0.001154 | 0.001094 | 0.001212 |
| sum_avg_portable.test | RUN | 0.126669 | 0.294643 | 0.368378 | 0.001174 | 0.000939 | 0.001230 |
| mem_fun_cxx98.test | RUN | 0.150042 | 0.462300 | 0.474991 | 0.001373 | 0.001102 | 0.001174 |
| mem_fun_portable.test | RUN | 0.148605 | 0.420049 | 0.451180 | 0.001258 | 0.001166 | 0.001122 |
| std_bind_cxx98.test | RUN | 0.136192 | 0.377099 | 0.422607 | 0.001024 | 0.001336 | 0.001135 |
| std_bind_portable.test | RUN | 0.133259 | 0.356452 | 0.387321 | 0.001330 | 0.001015 | 0.001061 |
| function_ref_cxx98.test | RUN | 0.131270 | 0.317298 | 0.374166 | 0.001134 | 0.001273 | 0.001180 |
| function_ref_portable.test | RUN | 0.125509 | 0.284287 | 0.357782 | 0.001271 | 0.001216 | 0.001109 |
| contains_test.test | RUN | 0.163935 | 0.604661 | 0.602951 | 0.001168 | 0.001202 | 0.001057 |
| contains2_test.test | RUN | 0.149802 | 0.438007 | 0.450887 | 0.001226 | 0.001286 | 0.001155 |
| nothrow_swap.test | RUN | 0.145817 | 0.418900 | 0.448502 | 0.001190 | 0.001444 | 0.001220 |
| rvalues_test.test | RUN | 0.157697 | 0.502095 | 0.507174 | 0.001254 | 0.001194 | 0.001168 |
| function_typeof_test.test | COMPILE | 0.101734 | 0.221767 | 0.263164 | — | — | — |
| result_arg_types_test.test | RUN | 0.146126 | 0.347906 | 0.458136 | 0.001253 | 0.001323 | 0.001049 |
| result_arg_n_types_test.test | RUN | 0.161612 | 0.377619 | 0.538528 | 0.001138 | 0.001259 | 0.001206 |
| test_bad_function_call_shared.test | RUN | 0.131730 | 0.312826 | 0.390862 | 0.001275 | 0.001317 | 0.001231 |
| test_bad_function_call_static.test | RUN | 0.129041 | 0.317110 | 0.391393 | 0.001479 | 0.001165 | 0.001177 |
| mixed_cxxstd_shared.test | RUN | 0.141493 | 0.384003 | 0.420601 | 0.001328 | 0.001381 | 0.001293 |
| mixed_cxxstd_static.test | RUN | 0.140634 | 0.373073 | 0.432296 | 0.001316 | 0.001238 | 0.001140 |
| mixed_cxxstd_shared_0x.test | RUN | 0.144170 | 0.387847 | 0.425435 | 0.001490 | 0.001339 | 0.001266 |
| mixed_cxxstd_static_0x.test | RUN | 0.139003 | 0.382930 | 0.435431 | 0.001443 | 0.001338 | 0.001135 |
| mixed_cxxstd_shared_14.test | RUN | 0.144547 | 0.381876 | 0.426275 | 0.001281 | 0.001317 | 0.001266 |
| mixed_cxxstd_static_14.test | RUN | 0.140279 | 0.383101 | 0.428347 | 0.001318 | 0.001274 | 0.001057 |
| return_function_shared.test | RUN | 0.136761 | 0.381931 | 0.419265 | 0.001274 | 0.001314 | 0.001190 |
| return_function_static.test | RUN | 0.137533 | 0.388647 | 0.420564 | 0.001196 | 0.000961 | 0.001144 |
| return_function_shared_0x.test | RUN | 0.137911 | 0.378195 | 0.420033 | 0.001377 | 0.001328 | 0.001240 |
| return_function_static_0x.test | RUN | 0.132464 | 0.380783 | 0.416019 | 0.001272 | 0.001394 | 0.001163 |
| return_function_shared_14.test | RUN | 0.136662 | 0.385098 | 0.429946 | 0.001342 | 0.001250 | 0.001193 |
| return_function_static_14.test | RUN | 0.137348 | 0.379641 | 0.414084 | 0.001274 | 0.001206 | 0.000965 |
| quick.test | RUN | 0.137484 | 0.387223 | 0.415794 | 0.001208 | 0.001241 | 0.001196 |
| issue_42.test | COMPILE | 0.104581 | 0.243050 | 0.279855 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.179379 | 0.520323 | 0.619781 | 0.001075 | 0.001194 | 0.001117 |
| contains_test_no_rtti.test | RUN | 0.166266 | 0.602647 | 0.597286 | 0.001156 | 0.000892 | 0.000948 |
| contains2_test_no_rtti.test | RUN | 0.145791 | 0.451632 | 0.464239 | 0.001369 | 0.001325 | 0.001048 |
| contains3_test.test | RUN | 0.138219 | 0.339999 | 0.411329 | 0.001112 | 0.001450 | 0.000866 |
| contains3_test_no_rtti.test | RUN | 0.092526 | 0.284735 | 0.265916 | 0.000910 | 0.000891 | 0.000867 |
| issue_53.test | COMPILE | 0.091284 | 0.203980 | 0.201105 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.999× | 1.003×, 0.995× | 0.979× |
| clang | 0.982× | 0.979×, 0.985× | 1.018× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000728s | 0.000733s | 0.000737s | byte equality observed |
| contains2_test.test | 10 | 0.000723s | 0.000716s | 0.000741s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000742s | 0.000738s | 0.000735s | byte equality observed |
| contains3_test.test | 10 | 0.000744s | 0.000736s | 0.000733s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000739s | 0.000726s | 0.000726s | byte equality observed |
| contains_test.test | 10 | 0.000736s | 0.000732s | 0.000731s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000721s | 0.000732s | 0.000742s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000730s | 0.000728s | 0.000737s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000735s | 0.000745s | 0.000748s | byte equality observed |
| function_arith_portable.test | 10 | 0.000730s | 0.000740s | 0.000741s | byte equality observed |
| function_n_test.test | 10 | 0.000742s | 0.000728s | 0.000731s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000711s | 0.000705s | 0.000696s | byte equality observed |
| function_ref_portable.test | 10 | 0.000705s | 0.000696s | 0.000703s | byte equality observed |
| function_test.test | 10 | 0.000773s | 0.000760s | 0.000761s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000761s | 0.000759s | 0.000771s | byte equality observed |
| lambda_test.test | 10 | 0.000734s | 0.000741s | 0.000735s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000764s | 0.000741s | 0.000728s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000790s | 0.000745s | 0.000718s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000878s | 0.000783s | 0.000782s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000844s | 0.000844s | 0.000773s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000857s | 0.000864s | 0.000784s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000809s | 0.000796s | 0.000752s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000817s | 0.000814s | 0.000798s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000810s | 0.000791s | 0.000826s | byte equality observed |
| nothrow_swap.test | 10 | 0.000803s | 0.000830s | 0.000827s | byte equality observed |
| quick.test | 10 | 0.000794s | 0.000818s | 0.000818s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000807s | 0.000829s | 0.000806s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000780s | 0.000792s | 0.000811s | byte equality observed |
| return_function_shared.test | 10 | 0.000846s | 0.000844s | 0.000840s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000849s | 0.000879s | 0.000841s | byte equality observed |
| return_function_shared_14.test | 10 | 0.000848s | 0.000841s | 0.000873s | byte equality observed |
| return_function_static.test | 10 | 0.000801s | 0.000798s | 0.000787s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000821s | 0.000797s | 0.000778s | byte equality observed |
| return_function_static_14.test | 10 | 0.000801s | 0.000817s | 0.000781s | byte equality observed |
| rvalues_test.test | 10 | 0.000800s | 0.000832s | 0.000796s | byte equality observed |
| stateless_test.test | 10 | 0.000788s | 0.000817s | 0.000802s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000786s | 0.000779s | 0.000788s | byte equality observed |
| std_bind_portable.test | 10 | 0.000782s | 0.000764s | 0.000769s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000779s | 0.000768s | 0.000781s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000776s | 0.000759s | 0.000746s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.000869s | 0.000863s | 0.000856s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000821s | 0.000798s | 0.000814s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
