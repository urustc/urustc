# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.278161 | 1.568230 | 1.388406 | 0.001457 | 0.001504 | 0.001490 |
| function_test_no_rtti.test | RUN | 0.282459 | 1.531056 | 1.366138 | 0.001560 | 0.001610 | 0.001789 |
| function_n_test.test | RUN | 0.269579 | 1.290540 | 1.174726 | 0.001636 | 0.001924 | 0.001765 |
| allocator_test.test | RUN | 0.216564 | 0.730302 | 0.806128 | 0.001746 | 0.002012 | 0.001868 |
| stateless_test.test | RUN | 0.167576 | 0.409884 | 0.507387 | 0.001810 | 0.001714 | 0.001781 |
| lambda_test.test | RUN | 0.359142 | 0.956073 | 1.086825 | 0.001815 | 0.001786 | 0.001644 |
| function_test_fail1.test | COMPILE_FAIL | 0.126300 | 0.260589 | 0.361711 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.125892 | 0.274191 | 0.352501 | — | — | — |
| function_30.test | COMPILE | 0.132287 | 0.279345 | 0.368019 | — | — | — |
| function_30_repeat.test | COMPILE | 0.132736 | 0.279270 | 0.381114 | — | — | — |
| function_arith_cxx98.test | RUN | 0.168001 | 0.488929 | 0.558289 | 0.001878 | 0.001898 | 0.001668 |
| function_arith_portable.test | RUN | 0.172706 | 0.449632 | 0.526640 | 0.001812 | 0.001562 | 0.001875 |
| sum_avg_cxx98.test | RUN | 0.163955 | 0.396989 | 0.485336 | 0.001464 | 0.001626 | 0.001505 |
| sum_avg_portable.test | RUN | 0.168437 | 0.360019 | 0.473776 | 0.001764 | 0.001917 | 0.001758 |
| mem_fun_cxx98.test | RUN | 0.188507 | 0.558423 | 0.627166 | 0.001784 | 0.001918 | 0.001902 |
| mem_fun_portable.test | RUN | 0.181233 | 0.497466 | 0.608688 | 0.001636 | 0.001367 | 0.001507 |
| std_bind_cxx98.test | RUN | 0.175081 | 0.457252 | 0.512030 | 0.001842 | 0.001524 | 0.001747 |
| std_bind_portable.test | RUN | 0.173221 | 0.413622 | 0.499457 | 0.001768 | 0.001791 | 0.001759 |
| function_ref_cxx98.test | RUN | 0.166225 | 0.361666 | 0.476457 | 0.001822 | 0.001720 | 0.001706 |
| function_ref_portable.test | RUN | 0.164687 | 0.357603 | 0.486144 | 0.001734 | 0.001579 | 0.001593 |
| contains_test.test | RUN | 0.201570 | 0.733093 | 0.750258 | 0.001501 | 0.001736 | 0.001710 |
| contains2_test.test | RUN | 0.183411 | 0.543373 | 0.575915 | 0.001867 | 0.001554 | 0.001684 |
| nothrow_swap.test | RUN | 0.175734 | 0.445669 | 0.559114 | 0.001653 | 0.001944 | 0.001840 |
| rvalues_test.test | RUN | 0.200492 | 0.603400 | 0.641544 | 0.001665 | 0.001916 | 0.001787 |
| function_typeof_test.test | COMPILE | 0.133135 | 0.276659 | 0.341315 | — | — | — |
| result_arg_types_test.test | RUN | 0.176449 | 0.426126 | 0.611756 | 0.001562 | 0.001615 | 0.001587 |
| result_arg_n_types_test.test | RUN | 0.198513 | 0.469147 | 0.688172 | 0.001916 | 0.001686 | 0.001738 |
| test_bad_function_call_shared.test | RUN | 0.170351 | 0.390397 | 0.529157 | 0.001715 | 0.001935 | 0.001986 |
| test_bad_function_call_static.test | RUN | 0.162137 | 0.405956 | 0.506679 | 0.001618 | 0.001655 | 0.001653 |
| mixed_cxxstd_shared.test | RUN | 0.177548 | 0.489751 | 0.574016 | 0.001736 | 0.001739 | 0.001744 |
| mixed_cxxstd_static.test | RUN | 0.185806 | 0.456161 | 0.555468 | 0.001786 | 0.001902 | 0.001481 |
| mixed_cxxstd_shared_0x.test | RUN | 0.182365 | 0.459104 | 0.602792 | 0.001762 | 0.002260 | 0.001948 |
| mixed_cxxstd_static_0x.test | RUN | 0.177916 | 0.461254 | 0.519033 | 0.001660 | 0.001799 | 0.001717 |
| mixed_cxxstd_shared_14.test | RUN | 0.181071 | 0.471850 | 0.580785 | 0.001942 | 0.001777 | 0.001630 |
| mixed_cxxstd_static_14.test | RUN | 0.177198 | 0.457101 | 0.539270 | 0.001598 | 0.001676 | 0.001837 |
| return_function_shared.test | RUN | 0.176144 | 0.466855 | 0.540131 | 0.001814 | 0.002160 | 0.001990 |
| return_function_static.test | RUN | 0.172211 | 0.474547 | 0.568153 | 0.001846 | 0.001653 | 0.001564 |
| return_function_shared_0x.test | RUN | 0.173913 | 0.452544 | 0.560541 | 0.001940 | 0.001852 | 0.001987 |
| return_function_static_0x.test | RUN | 0.177324 | 0.459927 | 0.564209 | 0.001784 | 0.001846 | 0.001804 |
| return_function_shared_14.test | RUN | 0.174563 | 0.453379 | 0.542785 | 0.001896 | 0.001912 | 0.002020 |
| return_function_static_14.test | RUN | 0.171581 | 0.471625 | 0.536934 | 0.001730 | 0.001831 | 0.001799 |
| quick.test | RUN | 0.180056 | 0.451165 | 0.557509 | 0.001840 | 0.001545 | 0.001530 |
| issue_42.test | COMPILE | 0.136835 | 0.309505 | 0.356989 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.234620 | 0.644918 | 0.796128 | 0.001656 | 0.001986 | 0.001738 |
| contains_test_no_rtti.test | RUN | 0.210406 | 0.706140 | 0.770946 | 0.001294 | 0.002047 | 0.001678 |
| contains2_test_no_rtti.test | RUN | 0.188773 | 0.524486 | 0.594425 | 0.001475 | 0.001729 | 0.001435 |
| contains3_test.test | RUN | 0.177173 | 0.429652 | 0.549792 | 0.001634 | 0.001816 | 0.001307 |
| contains3_test_no_rtti.test | RUN | 0.120670 | 0.347922 | 0.366943 | 0.001440 | 0.001517 | 0.001250 |
| issue_53.test | COMPILE | 0.104884 | 0.247129 | 0.261609 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.995× | 0.990×, 1.000× | 0.990× |
| clang | 1.004× | 0.999×, 1.010× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000986s | 0.000976s | 0.000983s | byte equality observed |
| contains2_test.test | 10 | 0.000996s | 0.000997s | 0.000989s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000995s | 0.000984s | 0.000982s | byte equality observed |
| contains3_test.test | 10 | 0.000991s | 0.000974s | 0.000983s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.001015s | 0.001015s | 0.001017s | byte equality observed |
| contains_test.test | 10 | 0.001006s | 0.001020s | 0.000988s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.001014s | 0.000982s | 0.001018s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000992s | 0.001030s | 0.000991s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.001008s | 0.001014s | 0.000998s | byte equality observed |
| function_arith_portable.test | 10 | 0.000999s | 0.001014s | 0.000999s | byte equality observed |
| function_n_test.test | 10 | 0.001009s | 0.001017s | 0.001038s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000971s | 0.000999s | 0.000964s | byte equality observed |
| function_ref_portable.test | 10 | 0.000982s | 0.000962s | 0.000979s | byte equality observed |
| function_test.test | 10 | 0.001044s | 0.001038s | 0.001052s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.001070s | 0.001033s | 0.001040s | byte equality observed |
| lambda_test.test | 10 | 0.001006s | 0.001005s | 0.000995s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.001015s | 0.000987s | 0.000989s | byte equality observed |
| mem_fun_portable.test | 10 | 0.001004s | 0.000994s | 0.001000s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.001066s | 0.001069s | 0.001092s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.001084s | 0.001080s | 0.001055s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.001084s | 0.001115s | 0.001084s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.001017s | 0.001005s | 0.001045s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.001007s | 0.000984s | 0.000993s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.001006s | 0.001018s | 0.000999s | byte equality observed |
| nothrow_swap.test | 10 | 0.001018s | 0.000974s | 0.001032s | byte equality observed |
| quick.test | 10 | 0.000994s | 0.001036s | 0.000982s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000981s | 0.001020s | 0.001035s | byte equality observed |
| result_arg_types_test.test | 10 | 0.001006s | 0.000971s | 0.000987s | byte equality observed |
| return_function_shared.test | 10 | 0.001080s | 0.001090s | 0.001078s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001080s | 0.001067s | 0.001078s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001069s | 0.001097s | 0.001114s | byte equality observed |
| return_function_static.test | 10 | 0.000980s | 0.001007s | 0.000972s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000993s | 0.000990s | 0.001018s | byte equality observed |
| return_function_static_14.test | 10 | 0.000990s | 0.000989s | 0.001024s | byte equality observed |
| rvalues_test.test | 10 | 0.001002s | 0.001036s | 0.001033s | byte equality observed |
| stateless_test.test | 10 | 0.000996s | 0.000983s | 0.000986s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000990s | 0.000977s | 0.000984s | byte equality observed |
| std_bind_portable.test | 10 | 0.000967s | 0.001000s | 0.000989s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000978s | 0.000996s | 0.000988s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000981s | 0.000985s | 0.000965s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001107s | 0.001093s | 0.001097s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.001003s | 0.001060s | 0.001012s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
