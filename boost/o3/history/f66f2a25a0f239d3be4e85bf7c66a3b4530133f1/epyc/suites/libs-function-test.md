# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.271229 | 1.457856 | 1.363642 | 0.001523 | 0.001587 | 0.001766 |
| function_test_no_rtti.test | RUN | 0.267153 | 1.449836 | 1.361433 | 0.001307 | 0.001754 | 0.001454 |
| function_n_test.test | RUN | 0.253271 | 1.196858 | 1.131293 | 0.001601 | 0.001694 | 0.001853 |
| allocator_test.test | RUN | 0.211914 | 0.683274 | 0.775603 | 0.001780 | 0.001736 | 0.001691 |
| stateless_test.test | RUN | 0.162732 | 0.374771 | 0.479070 | 0.001730 | 0.001538 | 0.001693 |
| lambda_test.test | RUN | 0.346370 | 0.900617 | 1.089081 | 0.001848 | 0.001655 | 0.001511 |
| function_test_fail1.test | COMPILE_FAIL | 0.123370 | 0.250530 | 0.346814 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.124877 | 0.252738 | 0.364418 | — | — | — |
| function_30.test | COMPILE | 0.128916 | 0.274892 | 0.365160 | — | — | — |
| function_30_repeat.test | COMPILE | 0.131849 | 0.276170 | 0.363758 | — | — | — |
| function_arith_cxx98.test | RUN | 0.168529 | 0.451626 | 0.547223 | 0.001811 | 0.001680 | 0.001583 |
| function_arith_portable.test | RUN | 0.165882 | 0.425946 | 0.523729 | 0.001734 | 0.001417 | 0.001748 |
| sum_avg_cxx98.test | RUN | 0.159623 | 0.362571 | 0.481579 | 0.001386 | 0.001538 | 0.001645 |
| sum_avg_portable.test | RUN | 0.159990 | 0.338322 | 0.483682 | 0.001718 | 0.001820 | 0.001796 |
| mem_fun_cxx98.test | RUN | 0.177562 | 0.521153 | 0.611562 | 0.001742 | 0.001563 | 0.001718 |
| mem_fun_portable.test | RUN | 0.179074 | 0.476803 | 0.552071 | 0.001325 | 0.001720 | 0.001560 |
| std_bind_cxx98.test | RUN | 0.169125 | 0.443242 | 0.543662 | 0.001494 | 0.001464 | 0.001764 |
| std_bind_portable.test | RUN | 0.168807 | 0.402617 | 0.499584 | 0.001758 | 0.001777 | 0.001626 |
| function_ref_cxx98.test | RUN | 0.160869 | 0.371455 | 0.508152 | 0.001669 | 0.001698 | 0.001488 |
| function_ref_portable.test | RUN | 0.158398 | 0.334187 | 0.495318 | 0.001494 | 0.001594 | 0.001410 |
| contains_test.test | RUN | 0.196141 | 0.687849 | 0.741947 | 0.001505 | 0.001727 | 0.001614 |
| contains2_test.test | RUN | 0.181536 | 0.498103 | 0.597126 | 0.001757 | 0.001688 | 0.001670 |
| nothrow_swap.test | RUN | 0.174952 | 0.463112 | 0.590006 | 0.001730 | 0.001676 | 0.001714 |
| rvalues_test.test | RUN | 0.186964 | 0.578592 | 0.675237 | 0.001750 | 0.001570 | 0.001932 |
| function_typeof_test.test | COMPILE | 0.134283 | 0.271164 | 0.395959 | — | — | — |
| result_arg_types_test.test | RUN | 0.174014 | 0.403593 | 0.641852 | 0.001406 | 0.001610 | 0.001758 |
| result_arg_n_types_test.test | RUN | 0.194715 | 0.444790 | 0.692038 | 0.001567 | 0.001794 | 0.001746 |
| test_bad_function_call_shared.test | RUN | 0.163103 | 0.378764 | 0.489771 | 0.001686 | 0.001962 | 0.001807 |
| test_bad_function_call_static.test | RUN | 0.159306 | 0.363738 | 0.520322 | 0.001522 | 0.001543 | 0.001888 |
| mixed_cxxstd_shared.test | RUN | 0.166635 | 0.440370 | 0.525496 | 0.001626 | 0.001705 | 0.002077 |
| mixed_cxxstd_static.test | RUN | 0.171242 | 0.429224 | 0.580569 | 0.001610 | 0.001601 | 0.001857 |
| mixed_cxxstd_shared_0x.test | RUN | 0.171892 | 0.453224 | 0.525440 | 0.001878 | 0.001922 | 0.002016 |
| mixed_cxxstd_static_0x.test | RUN | 0.171631 | 0.438222 | 0.525355 | 0.001677 | 0.001568 | 0.001835 |
| mixed_cxxstd_shared_14.test | RUN | 0.172500 | 0.448693 | 0.554822 | 0.001733 | 0.001773 | 0.002019 |
| mixed_cxxstd_static_14.test | RUN | 0.174883 | 0.432630 | 0.575819 | 0.001747 | 0.001825 | 0.001792 |
| return_function_shared.test | RUN | 0.164074 | 0.430064 | 0.548255 | 0.001758 | 0.001821 | 0.001769 |
| return_function_static.test | RUN | 0.167607 | 0.437160 | 0.559109 | 0.001392 | 0.001978 | 0.001464 |
| return_function_shared_0x.test | RUN | 0.167716 | 0.445090 | 0.557950 | 0.001746 | 0.001918 | 0.002028 |
| return_function_static_0x.test | RUN | 0.168099 | 0.427895 | 0.517757 | 0.001767 | 0.001812 | 0.001878 |
| return_function_shared_14.test | RUN | 0.168400 | 0.443786 | 0.549556 | 0.001526 | 0.001696 | 0.001970 |
| return_function_static_14.test | RUN | 0.165448 | 0.433939 | 0.530476 | 0.001672 | 0.001776 | 0.001483 |
| quick.test | RUN | 0.166195 | 0.438471 | 0.550688 | 0.001639 | 0.001626 | 0.001790 |
| issue_42.test | COMPILE | 0.130656 | 0.290890 | 0.397414 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.220102 | 0.605126 | 0.822367 | 0.001556 | 0.001739 | 0.001530 |
| contains_test_no_rtti.test | RUN | 0.196396 | 0.684468 | 0.766235 | 0.001571 | 0.001314 | 0.001300 |
| contains2_test_no_rtti.test | RUN | 0.181210 | 0.514003 | 0.620597 | 0.001441 | 0.001633 | 0.001610 |
| contains3_test.test | RUN | 0.172633 | 0.391673 | 0.527840 | 0.001657 | 0.001662 | 0.001658 |
| contains3_test_no_rtti.test | RUN | 0.125181 | 0.339331 | 0.367978 | 0.001263 | 0.001249 | 0.001297 |
| issue_53.test | COMPILE | 0.100688 | 0.232561 | 0.261650 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 1.001×, 1.002× | 0.999× |
| clang | 0.998× | 0.995×, 1.001× | 1.012× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000946s | 0.000937s | 0.000935s | byte equality observed |
| contains2_test.test | 10 | 0.000931s | 0.000935s | 0.000951s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000936s | 0.000945s | 0.000967s | byte equality observed |
| contains3_test.test | 10 | 0.000919s | 0.000951s | 0.000973s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000932s | 0.000944s | 0.000972s | byte equality observed |
| contains_test.test | 10 | 0.000972s | 0.000995s | 0.000968s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000979s | 0.000981s | 0.000973s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000980s | 0.000967s | 0.000941s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.001013s | 0.001003s | 0.000974s | byte equality observed |
| function_arith_portable.test | 10 | 0.000995s | 0.000999s | 0.000969s | byte equality observed |
| function_n_test.test | 10 | 0.000988s | 0.001006s | 0.000959s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000999s | 0.000979s | 0.000945s | byte equality observed |
| function_ref_portable.test | 10 | 0.000949s | 0.000938s | 0.000947s | byte equality observed |
| function_test.test | 10 | 0.001007s | 0.001004s | 0.001008s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.001029s | 0.001005s | 0.001018s | byte equality observed |
| lambda_test.test | 10 | 0.000969s | 0.000971s | 0.000971s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000985s | 0.000980s | 0.000962s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000969s | 0.000995s | 0.000980s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.001072s | 0.001076s | 0.001049s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.001062s | 0.001050s | 0.001076s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.001070s | 0.001059s | 0.001071s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.001001s | 0.000971s | 0.000983s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000971s | 0.000972s | 0.000973s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.001012s | 0.001028s | 0.000978s | byte equality observed |
| nothrow_swap.test | 10 | 0.000989s | 0.000990s | 0.000998s | byte equality observed |
| quick.test | 10 | 0.001008s | 0.000980s | 0.000987s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000964s | 0.001004s | 0.000987s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000971s | 0.000969s | 0.000978s | byte equality observed |
| return_function_shared.test | 10 | 0.001055s | 0.001058s | 0.001078s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001069s | 0.001054s | 0.001084s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001055s | 0.001054s | 0.001064s | byte equality observed |
| return_function_static.test | 10 | 0.000986s | 0.001004s | 0.000991s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000988s | 0.000989s | 0.001001s | byte equality observed |
| return_function_static_14.test | 10 | 0.001003s | 0.000971s | 0.001009s | byte equality observed |
| rvalues_test.test | 10 | 0.001004s | 0.000978s | 0.001001s | byte equality observed |
| stateless_test.test | 10 | 0.000983s | 0.000966s | 0.000975s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000956s | 0.000953s | 0.000980s | byte equality observed |
| std_bind_portable.test | 10 | 0.000974s | 0.000949s | 0.000962s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000958s | 0.000962s | 0.000959s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000970s | 0.000946s | 0.000935s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001091s | 0.001103s | 0.001085s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000993s | 0.001032s | 0.000980s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
