# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.392946 | 2.077054 | 2.023518 | 0.001899 | 0.001909 | 0.001997 |
| function_test_no_rtti.test | RUN | 0.387256 | 2.049887 | 2.087130 | 0.002028 | 0.001878 | 0.001817 |
| function_n_test.test | RUN | 0.367996 | 1.720242 | 1.737879 | 0.002018 | 0.001915 | 0.002068 |
| allocator_test.test | RUN | 0.302740 | 0.980321 | 1.228023 | 0.002259 | 0.002190 | 0.002043 |
| stateless_test.test | RUN | 0.236521 | 0.533667 | 0.764943 | 0.002081 | 0.001838 | 0.002099 |
| lambda_test.test | RUN | 0.491004 | 1.298825 | 1.695113 | 0.002203 | 0.001918 | 0.002042 |
| function_test_fail1.test | COMPILE_FAIL | 0.173209 | 0.372582 | 0.572469 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.187075 | 0.377286 | 0.557869 | — | — | — |
| function_30.test | COMPILE | 0.191426 | 0.391901 | 0.596096 | — | — | — |
| function_30_repeat.test | COMPILE | 0.185908 | 0.404636 | 0.574418 | — | — | — |
| function_arith_cxx98.test | RUN | 0.248291 | 0.646754 | 0.850739 | 0.002227 | 0.002030 | 0.002160 |
| function_arith_portable.test | RUN | 0.240500 | 0.615506 | 0.820373 | 0.002006 | 0.002028 | 0.002169 |
| sum_avg_cxx98.test | RUN | 0.219407 | 0.520257 | 0.765890 | 0.002130 | 0.001962 | 0.002043 |
| sum_avg_portable.test | RUN | 0.222718 | 0.487831 | 0.767473 | 0.002045 | 0.002190 | 0.002036 |
| mem_fun_cxx98.test | RUN | 0.264239 | 0.736549 | 0.959731 | 0.002024 | 0.001756 | 0.001966 |
| mem_fun_portable.test | RUN | 0.256624 | 0.682425 | 0.886821 | 0.002102 | 0.001958 | 0.001792 |
| std_bind_cxx98.test | RUN | 0.237260 | 0.624804 | 0.801877 | 0.001743 | 0.001974 | 0.002032 |
| std_bind_portable.test | RUN | 0.235923 | 0.584068 | 0.823338 | 0.002081 | 0.002111 | 0.002067 |
| function_ref_cxx98.test | RUN | 0.241568 | 0.530691 | 0.792482 | 0.001976 | 0.002114 | 0.002039 |
| function_ref_portable.test | RUN | 0.233770 | 0.494330 | 0.716191 | 0.002157 | 0.001733 | 0.002067 |
| contains_test.test | RUN | 0.285882 | 1.007814 | 1.124450 | 0.002002 | 0.001904 | 0.002065 |
| contains2_test.test | RUN | 0.265089 | 0.718904 | 0.908875 | 0.002096 | 0.001838 | 0.002064 |
| nothrow_swap.test | RUN | 0.249988 | 0.680286 | 0.872932 | 0.001853 | 0.002115 | 0.002032 |
| rvalues_test.test | RUN | 0.269032 | 0.809625 | 1.016390 | 0.002098 | 0.001996 | 0.002058 |
| function_typeof_test.test | COMPILE | 0.185736 | 0.378455 | 0.563237 | — | — | — |
| result_arg_types_test.test | RUN | 0.261891 | 0.594986 | 0.879844 | 0.001958 | 0.002036 | 0.002092 |
| result_arg_n_types_test.test | RUN | 0.280705 | 0.649960 | 1.088175 | 0.002057 | 0.002134 | 0.002118 |
| test_bad_function_call_shared.test | RUN | 0.235409 | 0.527557 | 0.769408 | 0.002167 | 0.002403 | 0.002431 |
| test_bad_function_call_static.test | RUN | 0.233612 | 0.532017 | 0.816128 | 0.001912 | 0.002042 | 0.002138 |
| mixed_cxxstd_shared.test | RUN | 0.249390 | 0.650708 | 0.846263 | 0.002384 | 0.002104 | 0.002358 |
| mixed_cxxstd_static.test | RUN | 0.247010 | 0.616442 | 0.874459 | 0.002056 | 0.001940 | 0.001876 |
| mixed_cxxstd_shared_0x.test | RUN | 0.239435 | 0.647833 | 0.897720 | 0.002422 | 0.002469 | 0.002380 |
| mixed_cxxstd_static_0x.test | RUN | 0.247967 | 0.628236 | 0.879134 | 0.001883 | 0.001968 | 0.002103 |
| mixed_cxxstd_shared_14.test | RUN | 0.250458 | 0.637230 | 0.859354 | 0.002326 | 0.001962 | 0.002350 |
| mixed_cxxstd_static_14.test | RUN | 0.253868 | 0.646553 | 0.878460 | 0.002166 | 0.002216 | 0.002114 |
| return_function_shared.test | RUN | 0.237240 | 0.636083 | 0.827744 | 0.001973 | 0.002404 | 0.002292 |
| return_function_static.test | RUN | 0.246716 | 0.657767 | 0.828822 | 0.002050 | 0.002026 | 0.002150 |
| return_function_shared_0x.test | RUN | 0.251136 | 0.618453 | 0.865218 | 0.002004 | 0.002366 | 0.002384 |
| return_function_static_0x.test | RUN | 0.231262 | 0.618661 | 0.779652 | 0.002148 | 0.002030 | 0.002224 |
| return_function_shared_14.test | RUN | 0.246483 | 0.622229 | 0.857073 | 0.002290 | 0.002365 | 0.002210 |
| return_function_static_14.test | RUN | 0.247285 | 0.628969 | 0.908297 | 0.001824 | 0.002303 | 0.002097 |
| quick.test | RUN | 0.242741 | 0.615688 | 0.822003 | 0.002021 | 0.002048 | 0.002132 |
| issue_42.test | COMPILE | 0.184400 | 0.421557 | 0.565968 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.316689 | 0.870758 | 1.237883 | 0.001934 | 0.001988 | 0.001848 |
| contains_test_no_rtti.test | RUN | 0.293871 | 0.985290 | 1.150138 | 0.001788 | 0.002220 | 0.002316 |
| contains2_test_no_rtti.test | RUN | 0.264678 | 0.736535 | 0.957915 | 0.001876 | 0.002258 | 0.001794 |
| contains3_test.test | RUN | 0.247370 | 0.576882 | 0.869265 | 0.002137 | 0.001731 | 0.001966 |
| contains3_test_no_rtti.test | RUN | 0.156913 | 0.440882 | 0.549069 | 0.001548 | 0.001542 | 0.001472 |
| issue_53.test | COMPILE | 0.132025 | 0.325193 | 0.392497 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 0.995×, 1.010× | 0.993× |
| clang | 1.010× | 1.011×, 1.008× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.001180s | 0.001168s | 0.001190s | byte equality observed |
| contains2_test.test | 10 | 0.001166s | 0.001148s | 0.001147s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.001142s | 0.001156s | 0.001143s | byte equality observed |
| contains3_test.test | 10 | 0.001138s | 0.001152s | 0.001180s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.001144s | 0.001162s | 0.001268s | byte equality observed |
| contains_test.test | 10 | 0.001146s | 0.001223s | 0.001233s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.001161s | 0.001222s | 0.001253s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.001199s | 0.001234s | 0.001230s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.001284s | 0.001245s | 0.001334s | byte equality observed |
| function_arith_portable.test | 10 | 0.001318s | 0.001217s | 0.001291s | byte equality observed |
| function_n_test.test | 10 | 0.001278s | 0.001230s | 0.001255s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.001253s | 0.001245s | 0.001273s | byte equality observed |
| function_ref_portable.test | 10 | 0.001219s | 0.001188s | 0.001205s | byte equality observed |
| function_test.test | 10 | 0.001291s | 0.001301s | 0.001280s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.001305s | 0.001361s | 0.001301s | byte equality observed |
| lambda_test.test | 10 | 0.001238s | 0.001222s | 0.001286s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.001258s | 0.001200s | 0.001246s | byte equality observed |
| mem_fun_portable.test | 10 | 0.001261s | 0.001237s | 0.001289s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.001348s | 0.001356s | 0.001389s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.001380s | 0.001333s | 0.001335s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.001366s | 0.001366s | 0.001342s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.001240s | 0.001289s | 0.001229s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.001226s | 0.001263s | 0.001269s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.001251s | 0.001269s | 0.001292s | byte equality observed |
| nothrow_swap.test | 10 | 0.001282s | 0.001287s | 0.001260s | byte equality observed |
| quick.test | 10 | 0.001244s | 0.001282s | 0.001332s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.001248s | 0.001244s | 0.001265s | byte equality observed |
| result_arg_types_test.test | 10 | 0.001238s | 0.001244s | 0.001247s | byte equality observed |
| return_function_shared.test | 10 | 0.001368s | 0.001393s | 0.001369s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001339s | 0.001346s | 0.001366s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001326s | 0.001354s | 0.001364s | byte equality observed |
| return_function_static.test | 10 | 0.001235s | 0.001300s | 0.001226s | byte equality observed |
| return_function_static_0x.test | 10 | 0.001255s | 0.001239s | 0.001263s | byte equality observed |
| return_function_static_14.test | 10 | 0.001272s | 0.001247s | 0.001266s | byte equality observed |
| rvalues_test.test | 10 | 0.001308s | 0.001247s | 0.001249s | byte equality observed |
| stateless_test.test | 10 | 0.001258s | 0.001272s | 0.001258s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.001201s | 0.001249s | 0.001186s | byte equality observed |
| std_bind_portable.test | 10 | 0.001230s | 0.001263s | 0.001219s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.001211s | 0.001192s | 0.001205s | byte equality observed |
| sum_avg_portable.test | 10 | 0.001196s | 0.001231s | 0.001232s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001368s | 0.001337s | 0.001407s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.001282s | 0.001262s | 0.001249s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
