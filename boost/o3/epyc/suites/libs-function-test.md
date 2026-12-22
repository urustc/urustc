# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.387281 | 1.954998 | 1.993372 | 0.001794 | 0.002146 | 0.001998 |
| function_test_no_rtti.test | RUN | 0.385337 | 2.020232 | 1.992199 | 0.001469 | 0.002028 | 0.001778 |
| function_n_test.test | RUN | 0.365586 | 1.625577 | 1.675725 | 0.001978 | 0.001902 | 0.002072 |
| allocator_test.test | RUN | 0.296108 | 0.957764 | 1.171216 | 0.001876 | 0.002059 | 0.002085 |
| stateless_test.test | RUN | 0.228985 | 0.524007 | 0.740925 | 0.001969 | 0.001813 | 0.002073 |
| lambda_test.test | RUN | 0.484233 | 1.250525 | 1.691794 | 0.002063 | 0.001962 | 0.002011 |
| function_test_fail1.test | COMPILE_FAIL | 0.175958 | 0.352292 | 0.563058 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.174413 | 0.364960 | 0.515781 | — | — | — |
| function_30.test | COMPILE | 0.179578 | 0.388373 | 0.550680 | — | — | — |
| function_30_repeat.test | COMPILE | 0.184039 | 0.375880 | 0.579327 | — | — | — |
| function_arith_cxx98.test | RUN | 0.236936 | 0.637526 | 0.837458 | 0.002088 | 0.002024 | 0.001987 |
| function_arith_portable.test | RUN | 0.228748 | 0.583693 | 0.783791 | 0.001768 | 0.001798 | 0.002111 |
| sum_avg_cxx98.test | RUN | 0.218018 | 0.531019 | 0.738650 | 0.001826 | 0.001835 | 0.002026 |
| sum_avg_portable.test | RUN | 0.212547 | 0.472412 | 0.762202 | 0.001994 | 0.001948 | 0.001978 |
| mem_fun_cxx98.test | RUN | 0.255091 | 0.723389 | 0.879759 | 0.002054 | 0.001922 | 0.002008 |
| mem_fun_portable.test | RUN | 0.247192 | 0.663514 | 0.861694 | 0.001947 | 0.001877 | 0.002100 |
| std_bind_cxx98.test | RUN | 0.231675 | 0.619764 | 0.809126 | 0.002006 | 0.001826 | 0.001950 |
| std_bind_portable.test | RUN | 0.222232 | 0.562008 | 0.723529 | 0.001948 | 0.002180 | 0.002060 |
| function_ref_cxx98.test | RUN | 0.225888 | 0.520335 | 0.781709 | 0.001847 | 0.001772 | 0.001859 |
| function_ref_portable.test | RUN | 0.224811 | 0.483126 | 0.741515 | 0.001937 | 0.001369 | 0.001810 |
| contains_test.test | RUN | 0.274419 | 0.969381 | 1.102434 | 0.001787 | 0.001924 | 0.001823 |
| contains2_test.test | RUN | 0.241750 | 0.707939 | 0.891370 | 0.002044 | 0.001912 | 0.001659 |
| nothrow_swap.test | RUN | 0.238899 | 0.650179 | 0.860630 | 0.001872 | 0.001833 | 0.002068 |
| rvalues_test.test | RUN | 0.261732 | 0.791810 | 0.983788 | 0.001972 | 0.001903 | 0.002099 |
| function_typeof_test.test | COMPILE | 0.180005 | 0.364114 | 0.563778 | — | — | — |
| result_arg_types_test.test | RUN | 0.256528 | 0.570915 | 0.933073 | 0.002015 | 0.001724 | 0.002046 |
| result_arg_n_types_test.test | RUN | 0.263435 | 0.617306 | 1.024172 | 0.002118 | 0.001474 | 0.002083 |
| test_bad_function_call_shared.test | RUN | 0.219409 | 0.534022 | 0.764474 | 0.002298 | 0.002029 | 0.002028 |
| test_bad_function_call_static.test | RUN | 0.229531 | 0.513238 | 0.756149 | 0.001848 | 0.001710 | 0.002054 |
| mixed_cxxstd_shared.test | RUN | 0.242602 | 0.627737 | 0.846300 | 0.002150 | 0.002021 | 0.002234 |
| mixed_cxxstd_static.test | RUN | 0.242445 | 0.607603 | 0.835433 | 0.001950 | 0.002002 | 0.001965 |
| mixed_cxxstd_shared_0x.test | RUN | 0.240538 | 0.605791 | 0.853426 | 0.001991 | 0.002332 | 0.002178 |
| mixed_cxxstd_static_0x.test | RUN | 0.247249 | 0.600549 | 0.858774 | 0.001882 | 0.002120 | 0.001980 |
| mixed_cxxstd_shared_14.test | RUN | 0.243013 | 0.621478 | 0.806697 | 0.002098 | 0.002078 | 0.002299 |
| mixed_cxxstd_static_14.test | RUN | 0.248352 | 0.610924 | 0.833788 | 0.002097 | 0.002132 | 0.002104 |
| return_function_shared.test | RUN | 0.237686 | 0.609205 | 0.862569 | 0.001968 | 0.002018 | 0.002272 |
| return_function_static.test | RUN | 0.240549 | 0.607407 | 0.799060 | 0.001940 | 0.002016 | 0.001988 |
| return_function_shared_0x.test | RUN | 0.238955 | 0.613424 | 0.824036 | 0.002046 | 0.002324 | 0.001763 |
| return_function_static_0x.test | RUN | 0.238771 | 0.609362 | 0.859860 | 0.002082 | 0.002122 | 0.002159 |
| return_function_shared_14.test | RUN | 0.223204 | 0.626817 | 0.841963 | 0.002238 | 0.001866 | 0.002364 |
| return_function_static_14.test | RUN | 0.242202 | 0.604457 | 0.862812 | 0.001771 | 0.002030 | 0.002145 |
| quick.test | RUN | 0.249371 | 0.608638 | 0.814366 | 0.002056 | 0.001932 | 0.002136 |
| issue_42.test | COMPILE | 0.191457 | 0.390737 | 0.536831 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.306360 | 0.853492 | 1.226849 | 0.001850 | 0.001862 | 0.001872 |
| contains_test_no_rtti.test | RUN | 0.280949 | 0.962579 | 1.140811 | 0.001683 | 0.002146 | 0.001710 |
| contains2_test_no_rtti.test | RUN | 0.255859 | 0.695211 | 0.934734 | 0.001792 | 0.002203 | 0.001442 |
| contains3_test.test | RUN | 0.233423 | 0.538913 | 0.844069 | 0.001455 | 0.001839 | 0.001613 |
| contains3_test_no_rtti.test | RUN | 0.152263 | 0.443739 | 0.522147 | 0.001580 | 0.001539 | 0.001370 |
| issue_53.test | COMPILE | 0.138875 | 0.334792 | 0.410253 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.014× | 1.021×, 1.007× | 0.985× |
| clang | 1.009× | 1.007×, 1.011× | 1.030× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.001131s | 0.001148s | 0.001142s | byte equality observed |
| contains2_test.test | 10 | 0.001134s | 0.001137s | 0.001118s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.001136s | 0.001144s | 0.001163s | byte equality observed |
| contains3_test.test | 10 | 0.001122s | 0.001122s | 0.001229s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.001132s | 0.001121s | 0.001198s | byte equality observed |
| contains_test.test | 10 | 0.001122s | 0.001157s | 0.001190s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.001127s | 0.001242s | 0.001226s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.001135s | 0.001257s | 0.001227s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.001177s | 0.001248s | 0.001283s | byte equality observed |
| function_arith_portable.test | 10 | 0.001196s | 0.001264s | 0.001224s | byte equality observed |
| function_n_test.test | 10 | 0.001251s | 0.001271s | 0.001201s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.001189s | 0.001275s | 0.001211s | byte equality observed |
| function_ref_portable.test | 10 | 0.001198s | 0.001173s | 0.001186s | byte equality observed |
| function_test.test | 10 | 0.001252s | 0.001303s | 0.001264s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.001278s | 0.001323s | 0.001296s | byte equality observed |
| lambda_test.test | 10 | 0.001290s | 0.001274s | 0.001297s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.001257s | 0.001238s | 0.001222s | byte equality observed |
| mem_fun_portable.test | 10 | 0.001267s | 0.001199s | 0.001195s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.001315s | 0.001325s | 0.001320s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.001396s | 0.001343s | 0.001334s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.001328s | 0.001348s | 0.001292s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.001288s | 0.001277s | 0.001212s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.001237s | 0.001223s | 0.001245s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.001208s | 0.001311s | 0.001242s | byte equality observed |
| nothrow_swap.test | 10 | 0.001243s | 0.001262s | 0.001219s | byte equality observed |
| quick.test | 10 | 0.001235s | 0.001210s | 0.001212s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.001263s | 0.001237s | 0.001208s | byte equality observed |
| result_arg_types_test.test | 10 | 0.001187s | 0.001199s | 0.001236s | byte equality observed |
| return_function_shared.test | 10 | 0.001306s | 0.001296s | 0.001328s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001292s | 0.001414s | 0.001329s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001299s | 0.001312s | 0.001305s | byte equality observed |
| return_function_static.test | 10 | 0.001252s | 0.001279s | 0.001216s | byte equality observed |
| return_function_static_0x.test | 10 | 0.001229s | 0.001229s | 0.001292s | byte equality observed |
| return_function_static_14.test | 10 | 0.001238s | 0.001271s | 0.001227s | byte equality observed |
| rvalues_test.test | 10 | 0.001218s | 0.001216s | 0.001235s | byte equality observed |
| stateless_test.test | 10 | 0.001227s | 0.001257s | 0.001225s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.001200s | 0.001170s | 0.001218s | byte equality observed |
| std_bind_portable.test | 10 | 0.001173s | 0.001210s | 0.001202s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.001196s | 0.001160s | 0.001199s | byte equality observed |
| sum_avg_portable.test | 10 | 0.001182s | 0.001194s | 0.001168s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001340s | 0.001356s | 0.001358s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.001230s | 0.001265s | 0.001247s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
