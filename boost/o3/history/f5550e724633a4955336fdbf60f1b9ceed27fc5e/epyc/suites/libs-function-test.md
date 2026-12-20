# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.293197 | 1.478406 | 1.400039 | 0.001574 | 0.001675 | 0.001466 |
| function_test_no_rtti.test | RUN | 0.289455 | 1.485311 | 1.402305 | 0.001702 | 0.001808 | 0.001270 |
| function_n_test.test | RUN | 0.269667 | 1.217595 | 1.164258 | 0.001655 | 0.001556 | 0.001920 |
| allocator_test.test | RUN | 0.217254 | 0.706728 | 0.807559 | 0.001705 | 0.001723 | 0.001736 |
| stateless_test.test | RUN | 0.176450 | 0.389752 | 0.488472 | 0.001833 | 0.001534 | 0.001874 |
| lambda_test.test | RUN | 0.370285 | 0.915676 | 1.081111 | 0.001695 | 0.001582 | 0.001707 |
| function_test_fail1.test | COMPILE_FAIL | 0.131129 | 0.252114 | 0.370707 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.130343 | 0.260801 | 0.373369 | — | — | — |
| function_30.test | COMPILE | 0.134039 | 0.279372 | 0.391415 | — | — | — |
| function_30_repeat.test | COMPILE | 0.134878 | 0.276372 | 0.384513 | — | — | — |
| function_arith_cxx98.test | RUN | 0.174739 | 0.450885 | 0.559791 | 0.001798 | 0.001564 | 0.001633 |
| function_arith_portable.test | RUN | 0.170448 | 0.425855 | 0.503592 | 0.001503 | 0.001480 | 0.001588 |
| sum_avg_cxx98.test | RUN | 0.164300 | 0.385160 | 0.508550 | 0.001505 | 0.001538 | 0.001674 |
| sum_avg_portable.test | RUN | 0.166292 | 0.341974 | 0.486397 | 0.001762 | 0.001916 | 0.001786 |
| mem_fun_cxx98.test | RUN | 0.185585 | 0.533707 | 0.634804 | 0.001741 | 0.001403 | 0.001597 |
| mem_fun_portable.test | RUN | 0.181673 | 0.483139 | 0.615191 | 0.001583 | 0.001743 | 0.001694 |
| std_bind_cxx98.test | RUN | 0.173166 | 0.456845 | 0.542259 | 0.001776 | 0.001455 | 0.001551 |
| std_bind_portable.test | RUN | 0.173806 | 0.409419 | 0.516796 | 0.001709 | 0.001687 | 0.001710 |
| function_ref_cxx98.test | RUN | 0.168232 | 0.368284 | 0.512501 | 0.001732 | 0.001578 | 0.001598 |
| function_ref_portable.test | RUN | 0.165796 | 0.344669 | 0.500976 | 0.001722 | 0.001671 | 0.001374 |
| contains_test.test | RUN | 0.207152 | 0.695557 | 0.769488 | 0.001584 | 0.001766 | 0.001688 |
| contains2_test.test | RUN | 0.183355 | 0.501622 | 0.620465 | 0.001836 | 0.001769 | 0.001383 |
| nothrow_swap.test | RUN | 0.179579 | 0.484057 | 0.593516 | 0.001723 | 0.001796 | 0.001672 |
| rvalues_test.test | RUN | 0.207478 | 0.576573 | 0.675387 | 0.001778 | 0.001812 | 0.001702 |
| function_typeof_test.test | COMPILE | 0.136868 | 0.276433 | 0.386842 | — | — | — |
| result_arg_types_test.test | RUN | 0.187131 | 0.399202 | 0.615401 | 0.001778 | 0.001546 | 0.001689 |
| result_arg_n_types_test.test | RUN | 0.208148 | 0.445637 | 0.698512 | 0.001678 | 0.001750 | 0.001812 |
| test_bad_function_call_shared.test | RUN | 0.170733 | 0.364785 | 0.483691 | 0.001975 | 0.001868 | 0.001876 |
| test_bad_function_call_static.test | RUN | 0.164006 | 0.376829 | 0.525520 | 0.001498 | 0.001674 | 0.001783 |
| mixed_cxxstd_shared.test | RUN | 0.182360 | 0.418465 | 0.534139 | 0.001717 | 0.001733 | 0.001742 |
| mixed_cxxstd_static.test | RUN | 0.175338 | 0.463246 | 0.570889 | 0.001841 | 0.001504 | 0.001385 |
| mixed_cxxstd_shared_0x.test | RUN | 0.177900 | 0.476000 | 0.569489 | 0.001842 | 0.001900 | 0.001910 |
| mixed_cxxstd_static_0x.test | RUN | 0.170080 | 0.437312 | 0.575537 | 0.001579 | 0.001570 | 0.001484 |
| mixed_cxxstd_shared_14.test | RUN | 0.182585 | 0.448234 | 0.579977 | 0.001902 | 0.001838 | 0.001848 |
| mixed_cxxstd_static_14.test | RUN | 0.178580 | 0.442639 | 0.588535 | 0.001642 | 0.001682 | 0.001784 |
| return_function_shared.test | RUN | 0.174245 | 0.437898 | 0.562148 | 0.001763 | 0.001934 | 0.002060 |
| return_function_static.test | RUN | 0.181379 | 0.442703 | 0.569292 | 0.001824 | 0.001699 | 0.001700 |
| return_function_shared_0x.test | RUN | 0.178911 | 0.452528 | 0.567529 | 0.001897 | 0.001980 | 0.002196 |
| return_function_static_0x.test | RUN | 0.170436 | 0.437051 | 0.530914 | 0.001566 | 0.001740 | 0.001888 |
| return_function_shared_14.test | RUN | 0.173352 | 0.454894 | 0.592852 | 0.001763 | 0.001754 | 0.001645 |
| return_function_static_14.test | RUN | 0.173742 | 0.432619 | 0.571539 | 0.001601 | 0.002010 | 0.001822 |
| quick.test | RUN | 0.171258 | 0.463175 | 0.571509 | 0.001811 | 0.001576 | 0.001794 |
| issue_42.test | COMPILE | 0.134934 | 0.303998 | 0.371310 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.226233 | 0.638808 | 0.814564 | 0.001576 | 0.001780 | 0.001528 |
| contains_test_no_rtti.test | RUN | 0.201952 | 0.697904 | 0.773552 | 0.001559 | 0.001837 | 0.001696 |
| contains2_test_no_rtti.test | RUN | 0.184331 | 0.502328 | 0.619958 | 0.001223 | 0.001551 | 0.001818 |
| contains3_test.test | RUN | 0.172920 | 0.401977 | 0.563757 | 0.001744 | 0.001499 | 0.001650 |
| contains3_test_no_rtti.test | RUN | 0.131458 | 0.306513 | 0.374382 | 0.001320 | 0.001357 | 0.001305 |
| issue_53.test | COMPILE | 0.105782 | 0.228395 | 0.265660 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.998× | 0.999×, 0.997× | 0.999× |
| clang | 1.013× | 1.016×, 1.009× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000960s | 0.000965s | 0.000963s | byte equality observed |
| contains2_test.test | 10 | 0.000948s | 0.000976s | 0.000974s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000950s | 0.000964s | 0.000987s | byte equality observed |
| contains3_test.test | 10 | 0.000955s | 0.000969s | 0.000985s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000944s | 0.001037s | 0.000999s | byte equality observed |
| contains_test.test | 10 | 0.000966s | 0.001011s | 0.001002s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000997s | 0.000992s | 0.000989s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000959s | 0.001009s | 0.000975s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000982s | 0.001031s | 0.000990s | byte equality observed |
| function_arith_portable.test | 10 | 0.001015s | 0.001027s | 0.001030s | byte equality observed |
| function_n_test.test | 10 | 0.000999s | 0.001008s | 0.000992s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000988s | 0.000992s | 0.000989s | byte equality observed |
| function_ref_portable.test | 10 | 0.000983s | 0.000970s | 0.000957s | byte equality observed |
| function_test.test | 10 | 0.001044s | 0.001028s | 0.001046s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.001047s | 0.001080s | 0.001016s | byte equality observed |
| lambda_test.test | 10 | 0.000989s | 0.001002s | 0.001023s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000996s | 0.001010s | 0.000989s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000989s | 0.000983s | 0.001004s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.001075s | 0.001086s | 0.001079s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.001073s | 0.001070s | 0.001113s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.001069s | 0.001068s | 0.001103s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000999s | 0.000982s | 0.000991s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000997s | 0.000974s | 0.000968s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.001008s | 0.001007s | 0.000990s | byte equality observed |
| nothrow_swap.test | 10 | 0.000992s | 0.000987s | 0.000993s | byte equality observed |
| quick.test | 10 | 0.000986s | 0.001035s | 0.001010s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000966s | 0.000989s | 0.000966s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000999s | 0.000975s | 0.000964s | byte equality observed |
| return_function_shared.test | 10 | 0.001085s | 0.001082s | 0.001074s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001074s | 0.001084s | 0.001121s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001085s | 0.001074s | 0.001088s | byte equality observed |
| return_function_static.test | 10 | 0.001020s | 0.000989s | 0.000972s | byte equality observed |
| return_function_static_0x.test | 10 | 0.001007s | 0.001005s | 0.000980s | byte equality observed |
| return_function_static_14.test | 10 | 0.001007s | 0.000979s | 0.000989s | byte equality observed |
| rvalues_test.test | 10 | 0.000996s | 0.000988s | 0.000995s | byte equality observed |
| stateless_test.test | 10 | 0.000996s | 0.001014s | 0.000971s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.001002s | 0.000963s | 0.000964s | byte equality observed |
| std_bind_portable.test | 10 | 0.000973s | 0.000974s | 0.000953s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000969s | 0.000987s | 0.000984s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000947s | 0.000954s | 0.000978s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001109s | 0.001083s | 0.001104s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000995s | 0.001018s | 0.001064s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
