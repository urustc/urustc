# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.278435 | 1.483123 | 1.353160 | 0.001433 | 0.001841 | 0.001570 |
| function_test_no_rtti.test | RUN | 0.279331 | 1.484001 | 1.356501 | 0.001757 | 0.001718 | 0.001418 |
| function_n_test.test | RUN | 0.267051 | 1.207391 | 1.119055 | 0.001740 | 0.001618 | 0.001793 |
| allocator_test.test | RUN | 0.215841 | 0.701857 | 0.777599 | 0.001839 | 0.001796 | 0.001668 |
| stateless_test.test | RUN | 0.166681 | 0.369355 | 0.496998 | 0.001820 | 0.001617 | 0.001809 |
| lambda_test.test | RUN | 0.363925 | 0.917231 | 1.095916 | 0.001555 | 0.001918 | 0.001829 |
| function_test_fail1.test | COMPILE_FAIL | 0.125908 | 0.253424 | 0.360248 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.129735 | 0.266333 | 0.339914 | — | — | — |
| function_30.test | COMPILE | 0.135394 | 0.265639 | 0.360778 | — | — | — |
| function_30_repeat.test | COMPILE | 0.137359 | 0.276993 | 0.375666 | — | — | — |
| function_arith_cxx98.test | RUN | 0.172139 | 0.454054 | 0.538786 | 0.001760 | 0.001626 | 0.001581 |
| function_arith_portable.test | RUN | 0.174701 | 0.423848 | 0.521538 | 0.001597 | 0.001627 | 0.001834 |
| sum_avg_cxx98.test | RUN | 0.161339 | 0.382791 | 0.474851 | 0.001725 | 0.001734 | 0.001736 |
| sum_avg_portable.test | RUN | 0.163524 | 0.337404 | 0.464934 | 0.001723 | 0.001793 | 0.001691 |
| mem_fun_cxx98.test | RUN | 0.185556 | 0.527744 | 0.594536 | 0.001891 | 0.001313 | 0.001703 |
| mem_fun_portable.test | RUN | 0.181521 | 0.483330 | 0.554875 | 0.001752 | 0.001684 | 0.001559 |
| std_bind_cxx98.test | RUN | 0.172127 | 0.449104 | 0.515821 | 0.001489 | 0.001504 | 0.001743 |
| std_bind_portable.test | RUN | 0.169504 | 0.411374 | 0.513079 | 0.001828 | 0.001789 | 0.001640 |
| function_ref_cxx98.test | RUN | 0.163654 | 0.378906 | 0.490467 | 0.001722 | 0.001770 | 0.001772 |
| function_ref_portable.test | RUN | 0.164563 | 0.352636 | 0.480016 | 0.001729 | 0.001369 | 0.001709 |
| contains_test.test | RUN | 0.201247 | 0.697875 | 0.770355 | 0.001566 | 0.001800 | 0.001746 |
| contains2_test.test | RUN | 0.181151 | 0.516054 | 0.577528 | 0.001726 | 0.001319 | 0.001644 |
| nothrow_swap.test | RUN | 0.172941 | 0.485356 | 0.553009 | 0.001666 | 0.001722 | 0.001754 |
| rvalues_test.test | RUN | 0.199611 | 0.577844 | 0.622572 | 0.001764 | 0.001759 | 0.001772 |
| function_typeof_test.test | COMPILE | 0.136382 | 0.263229 | 0.358402 | — | — | — |
| result_arg_types_test.test | RUN | 0.182931 | 0.414922 | 0.612044 | 0.001534 | 0.001466 | 0.001491 |
| result_arg_n_types_test.test | RUN | 0.197074 | 0.452477 | 0.679850 | 0.001566 | 0.001681 | 0.001706 |
| test_bad_function_call_shared.test | RUN | 0.169153 | 0.391626 | 0.515854 | 0.001603 | 0.001911 | 0.001738 |
| test_bad_function_call_static.test | RUN | 0.162557 | 0.373807 | 0.526077 | 0.001436 | 0.001501 | 0.001749 |
| mixed_cxxstd_shared.test | RUN | 0.171145 | 0.446931 | 0.533147 | 0.001851 | 0.001885 | 0.001695 |
| mixed_cxxstd_static.test | RUN | 0.174088 | 0.413487 | 0.531786 | 0.001768 | 0.001649 | 0.001336 |
| mixed_cxxstd_shared_0x.test | RUN | 0.173263 | 0.445689 | 0.570269 | 0.001790 | 0.001932 | 0.001851 |
| mixed_cxxstd_static_0x.test | RUN | 0.171531 | 0.445056 | 0.570551 | 0.001747 | 0.001791 | 0.001549 |
| mixed_cxxstd_shared_14.test | RUN | 0.171383 | 0.452441 | 0.583462 | 0.001826 | 0.001897 | 0.001585 |
| mixed_cxxstd_static_14.test | RUN | 0.174725 | 0.448336 | 0.544090 | 0.001759 | 0.001713 | 0.001724 |
| return_function_shared.test | RUN | 0.168049 | 0.451307 | 0.563555 | 0.001661 | 0.001923 | 0.001852 |
| return_function_static.test | RUN | 0.173086 | 0.433651 | 0.552152 | 0.001603 | 0.001772 | 0.001470 |
| return_function_shared_0x.test | RUN | 0.172495 | 0.446015 | 0.538728 | 0.001773 | 0.001862 | 0.001762 |
| return_function_static_0x.test | RUN | 0.170364 | 0.447148 | 0.559451 | 0.001761 | 0.001860 | 0.001513 |
| return_function_shared_14.test | RUN | 0.171677 | 0.453352 | 0.561139 | 0.001862 | 0.001764 | 0.001796 |
| return_function_static_14.test | RUN | 0.170605 | 0.443390 | 0.544172 | 0.001648 | 0.001855 | 0.001805 |
| quick.test | RUN | 0.171909 | 0.442206 | 0.562311 | 0.001664 | 0.001864 | 0.001669 |
| issue_42.test | COMPILE | 0.134230 | 0.285914 | 0.343235 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.222533 | 0.624529 | 0.783723 | 0.001580 | 0.001926 | 0.001710 |
| contains_test_no_rtti.test | RUN | 0.203323 | 0.691653 | 0.758367 | 0.001737 | 0.001703 | 0.001308 |
| contains2_test_no_rtti.test | RUN | 0.182391 | 0.518379 | 0.610672 | 0.001532 | 0.001460 | 0.001560 |
| contains3_test.test | RUN | 0.174776 | 0.394146 | 0.523881 | 0.001736 | 0.001384 | 0.001379 |
| contains3_test_no_rtti.test | RUN | 0.117972 | 0.323384 | 0.365702 | 0.001346 | 0.001268 | 0.001183 |
| issue_53.test | COMPILE | 0.105375 | 0.224291 | 0.257832 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.010× | 1.015×, 1.005× | 1.012× |
| clang | 1.004× | 0.994×, 1.014× | 0.989× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000963s | 0.000960s | 0.000952s | byte equality observed |
| contains2_test.test | 10 | 0.000966s | 0.000923s | 0.000996s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000969s | 0.000945s | 0.000984s | byte equality observed |
| contains3_test.test | 10 | 0.000961s | 0.000985s | 0.001016s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000965s | 0.000973s | 0.001018s | byte equality observed |
| contains_test.test | 10 | 0.001001s | 0.000988s | 0.000989s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000974s | 0.000987s | 0.001027s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000982s | 0.000977s | 0.000982s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.001004s | 0.000995s | 0.001005s | byte equality observed |
| function_arith_portable.test | 10 | 0.000992s | 0.000993s | 0.001029s | byte equality observed |
| function_n_test.test | 10 | 0.000995s | 0.000990s | 0.000986s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000978s | 0.000971s | 0.000941s | byte equality observed |
| function_ref_portable.test | 10 | 0.000962s | 0.000963s | 0.000950s | byte equality observed |
| function_test.test | 10 | 0.001014s | 0.001041s | 0.001028s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.001047s | 0.001063s | 0.001006s | byte equality observed |
| lambda_test.test | 10 | 0.000987s | 0.001009s | 0.000986s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000968s | 0.000973s | 0.000996s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000963s | 0.001010s | 0.000972s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.001078s | 0.001052s | 0.001069s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.001082s | 0.001105s | 0.001078s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.001044s | 0.001080s | 0.001096s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000991s | 0.000997s | 0.000985s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000977s | 0.000985s | 0.000991s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000985s | 0.000978s | 0.001000s | byte equality observed |
| nothrow_swap.test | 10 | 0.000978s | 0.000976s | 0.001029s | byte equality observed |
| quick.test | 10 | 0.000985s | 0.000982s | 0.000998s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000966s | 0.001029s | 0.001003s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000976s | 0.000962s | 0.001008s | byte equality observed |
| return_function_shared.test | 10 | 0.001064s | 0.001066s | 0.001069s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001072s | 0.001056s | 0.001076s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001063s | 0.001093s | 0.001059s | byte equality observed |
| return_function_static.test | 10 | 0.000989s | 0.001001s | 0.000961s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000974s | 0.001020s | 0.000975s | byte equality observed |
| return_function_static_14.test | 10 | 0.000996s | 0.000999s | 0.000970s | byte equality observed |
| rvalues_test.test | 10 | 0.000984s | 0.000985s | 0.000976s | byte equality observed |
| stateless_test.test | 10 | 0.000974s | 0.000965s | 0.000992s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000959s | 0.000941s | 0.000967s | byte equality observed |
| std_bind_portable.test | 10 | 0.000972s | 0.000952s | 0.000969s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000958s | 0.000987s | 0.000957s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000969s | 0.000939s | 0.000972s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001080s | 0.001092s | 0.001103s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000995s | 0.001018s | 0.001009s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
