# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.334825 | 1.863514 | 1.539196 | 0.001438 | 0.001798 | 0.001641 |
| function_test_no_rtti.test | RUN | 0.329557 | 1.853614 | 1.572755 | 0.001632 | 0.001534 | 0.001513 |
| function_n_test.test | RUN | 0.313585 | 1.513308 | 1.293379 | 0.001556 | 0.001801 | 0.001710 |
| allocator_test.test | RUN | 0.248970 | 0.849123 | 0.859830 | 0.001815 | 0.001684 | 0.001783 |
| stateless_test.test | RUN | 0.185336 | 0.456654 | 0.542002 | 0.001748 | 0.001542 | 0.001642 |
| lambda_test.test | RUN | 0.400168 | 1.130065 | 1.159231 | 0.001719 | 0.001477 | 0.001777 |
| function_test_fail1.test | COMPILE_FAIL | 0.144648 | 0.307468 | 0.362863 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.144852 | 0.309417 | 0.371415 | — | — | — |
| function_30.test | COMPILE | 0.145212 | 0.317975 | 0.379380 | — | — | — |
| function_30_repeat.test | COMPILE | 0.146305 | 0.326619 | 0.381164 | — | — | — |
| function_arith_cxx98.test | RUN | 0.191714 | 0.557393 | 0.593657 | 0.001771 | 0.001482 | 0.001761 |
| function_arith_portable.test | RUN | 0.191563 | 0.519585 | 0.547294 | 0.001545 | 0.001595 | 0.001399 |
| sum_avg_cxx98.test | RUN | 0.181012 | 0.451127 | 0.536613 | 0.001641 | 0.001402 | 0.001650 |
| sum_avg_portable.test | RUN | 0.181356 | 0.414677 | 0.509349 | 0.001646 | 0.001792 | 0.001626 |
| mem_fun_cxx98.test | RUN | 0.208279 | 0.647836 | 0.668904 | 0.001744 | 0.001477 | 0.001470 |
| mem_fun_portable.test | RUN | 0.200868 | 0.594362 | 0.629253 | 0.001494 | 0.001555 | 0.001596 |
| std_bind_cxx98.test | RUN | 0.194693 | 0.539870 | 0.560783 | 0.001584 | 0.001734 | 0.001686 |
| std_bind_portable.test | RUN | 0.193035 | 0.501381 | 0.537144 | 0.001688 | 0.001685 | 0.001608 |
| function_ref_cxx98.test | RUN | 0.184505 | 0.451114 | 0.524731 | 0.001761 | 0.001741 | 0.001368 |
| function_ref_portable.test | RUN | 0.177442 | 0.413167 | 0.483447 | 0.001635 | 0.001576 | 0.001636 |
| contains_test.test | RUN | 0.236023 | 0.860938 | 0.818812 | 0.001594 | 0.001715 | 0.001664 |
| contains2_test.test | RUN | 0.208765 | 0.619685 | 0.625862 | 0.001703 | 0.001742 | 0.001572 |
| nothrow_swap.test | RUN | 0.197735 | 0.593329 | 0.602732 | 0.001683 | 0.001766 | 0.001681 |
| rvalues_test.test | RUN | 0.222359 | 0.708145 | 0.713171 | 0.001734 | 0.001737 | 0.001687 |
| function_typeof_test.test | COMPILE | 0.145155 | 0.312541 | 0.372220 | — | — | — |
| result_arg_types_test.test | RUN | 0.206302 | 0.483709 | 0.645562 | 0.001640 | 0.002059 | 0.001565 |
| result_arg_n_types_test.test | RUN | 0.221964 | 0.528532 | 0.750856 | 0.001620 | 0.001625 | 0.001686 |
| test_bad_function_call_shared.test | RUN | 0.183964 | 0.453079 | 0.529042 | 0.001670 | 0.001798 | 0.001611 |
| test_bad_function_call_static.test | RUN | 0.183007 | 0.449988 | 0.545819 | 0.001482 | 0.001358 | 0.001702 |
| mixed_cxxstd_shared.test | RUN | 0.195939 | 0.535494 | 0.572218 | 0.001634 | 0.001867 | 0.001696 |
| mixed_cxxstd_static.test | RUN | 0.196632 | 0.536916 | 0.596050 | 0.001813 | 0.001471 | 0.001480 |
| mixed_cxxstd_shared_0x.test | RUN | 0.196984 | 0.548317 | 0.603526 | 0.001801 | 0.001927 | 0.001819 |
| mixed_cxxstd_static_0x.test | RUN | 0.196973 | 0.536027 | 0.606680 | 0.001613 | 0.001737 | 0.001634 |
| mixed_cxxstd_shared_14.test | RUN | 0.196996 | 0.533692 | 0.604183 | 0.001916 | 0.001867 | 0.001745 |
| mixed_cxxstd_static_14.test | RUN | 0.196845 | 0.541551 | 0.595411 | 0.001618 | 0.001818 | 0.001658 |
| return_function_shared.test | RUN | 0.192982 | 0.537820 | 0.587236 | 0.001858 | 0.001911 | 0.001746 |
| return_function_static.test | RUN | 0.193123 | 0.542184 | 0.609636 | 0.001602 | 0.001720 | 0.001697 |
| return_function_shared_0x.test | RUN | 0.191159 | 0.533945 | 0.599762 | 0.001738 | 0.002079 | 0.001812 |
| return_function_static_0x.test | RUN | 0.195548 | 0.534399 | 0.597061 | 0.001779 | 0.001719 | 0.001631 |
| return_function_shared_14.test | RUN | 0.194857 | 0.535853 | 0.595910 | 0.001788 | 0.001819 | 0.001657 |
| return_function_static_14.test | RUN | 0.195755 | 0.540269 | 0.563123 | 0.001494 | 0.001620 | 0.001614 |
| quick.test | RUN | 0.190713 | 0.534318 | 0.581761 | 0.001674 | 0.001740 | 0.001493 |
| issue_42.test | COMPILE | 0.150066 | 0.346986 | 0.398168 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.251841 | 0.740855 | 0.864012 | 0.001507 | 0.001714 | 0.001766 |
| contains_test_no_rtti.test | RUN | 0.230318 | 0.849726 | 0.829142 | 0.001500 | 0.001670 | 0.001522 |
| contains2_test_no_rtti.test | RUN | 0.208307 | 0.615359 | 0.645738 | 0.001400 | 0.001608 | 0.001392 |
| contains3_test.test | RUN | 0.198001 | 0.474123 | 0.566883 | 0.001562 | 0.001620 | 0.001760 |
| contains3_test_no_rtti.test | RUN | 0.132023 | 0.391807 | 0.368728 | 0.001211 | 0.001264 | 0.001158 |
| issue_53.test | COMPILE | 0.110075 | 0.272884 | 0.274541 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.994× | 0.982×, 1.007× | 0.984× |
| clang | 0.997× | 0.991×, 1.004× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.001002s | 0.001048s | 0.001003s | byte equality observed |
| contains2_test.test | 10 | 0.000997s | 0.001054s | 0.000992s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.001055s | 0.001119s | 0.000975s | byte equality observed |
| contains3_test.test | 10 | 0.001016s | 0.001068s | 0.000996s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.001055s | 0.001070s | 0.001072s | byte equality observed |
| contains_test.test | 10 | 0.001056s | 0.001074s | 0.001028s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.001093s | 0.001061s | 0.001077s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.001045s | 0.001045s | 0.001072s | byte equality observed |
| function_arith_cxx98.test | 8 | 0.001057s | 0.001096s | 0.001060s | byte equality observed |
| function_arith_portable.test | 10 | 0.001089s | 0.001080s | 0.001058s | byte equality observed |
| function_n_test.test | 10 | 0.001106s | 0.001067s | 0.001042s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.001028s | 0.001055s | 0.001024s | byte equality observed |
| function_ref_portable.test | 10 | 0.001024s | 0.001036s | 0.001005s | byte equality observed |
| function_test.test | 10 | 0.001103s | 0.001086s | 0.001127s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.001134s | 0.001084s | 0.001173s | byte equality observed |
| lambda_test.test | 10 | 0.001082s | 0.001034s | 0.001063s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.001081s | 0.001040s | 0.001064s | byte equality observed |
| mem_fun_portable.test | 10 | 0.001077s | 0.001028s | 0.001064s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.001145s | 0.001124s | 0.001184s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.001158s | 0.001136s | 0.001176s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.001093s | 0.001142s | 0.001197s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.001069s | 0.001056s | 0.001057s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.001074s | 0.001043s | 0.001053s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.001079s | 0.001077s | 0.001054s | byte equality observed |
| nothrow_swap.test | 10 | 0.001081s | 0.001053s | 0.001039s | byte equality observed |
| quick.test | 10 | 0.001069s | 0.001075s | 0.001039s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.001045s | 0.001090s | 0.001039s | byte equality observed |
| result_arg_types_test.test | 10 | 0.001027s | 0.001059s | 0.001076s | byte equality observed |
| return_function_shared.test | 10 | 0.001150s | 0.001095s | 0.001126s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001159s | 0.001154s | 0.001139s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001136s | 0.001139s | 0.001174s | byte equality observed |
| return_function_static.test | 10 | 0.001081s | 0.001055s | 0.001053s | byte equality observed |
| return_function_static_0x.test | 10 | 0.001074s | 0.001061s | 0.001051s | byte equality observed |
| return_function_static_14.test | 10 | 0.001062s | 0.001056s | 0.001072s | byte equality observed |
| rvalues_test.test | 10 | 0.001075s | 0.001037s | 0.001061s | byte equality observed |
| stateless_test.test | 10 | 0.001036s | 0.001025s | 0.001054s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.001080s | 0.001036s | 0.001036s | byte equality observed |
| std_bind_portable.test | 10 | 0.001038s | 0.000983s | 0.001011s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.001002s | 0.001021s | 0.001003s | byte equality observed |
| sum_avg_portable.test | 10 | 0.001003s | 0.001033s | 0.001026s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001132s | 0.001128s | 0.001149s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.001066s | 0.001082s | 0.001054s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
