# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.349674 | 1.952712 | 1.635136 | 0.001125 | 0.001510 | 0.001580 |
| function_test_no_rtti.test | RUN | 0.343789 | 1.924857 | 1.677094 | 0.001588 | 0.001702 | 0.001369 |
| function_n_test.test | RUN | 0.330036 | 1.594258 | 1.379792 | 0.001631 | 0.001522 | 0.001605 |
| allocator_test.test | RUN | 0.260649 | 0.902392 | 0.926896 | 0.001660 | 0.001686 | 0.001682 |
| stateless_test.test | RUN | 0.195766 | 0.490277 | 0.613920 | 0.001640 | 0.001422 | 0.001633 |
| lambda_test.test | RUN | 0.414545 | 1.193594 | 1.287578 | 0.001710 | 0.001506 | 0.001559 |
| function_test_fail1.test | COMPILE_FAIL | 0.148748 | 0.333237 | 0.412883 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.152740 | 0.338217 | 0.417582 | — | — | — |
| function_30.test | COMPILE | 0.154309 | 0.349616 | 0.427765 | — | — | — |
| function_30_repeat.test | COMPILE | 0.154735 | 0.352061 | 0.433361 | — | — | — |
| function_arith_cxx98.test | RUN | 0.201746 | 0.589555 | 0.650927 | 0.001639 | 0.001508 | 0.001596 |
| function_arith_portable.test | RUN | 0.197792 | 0.555115 | 0.619256 | 0.001545 | 0.001634 | 0.001643 |
| sum_avg_cxx98.test | RUN | 0.196730 | 0.479502 | 0.578721 | 0.001402 | 0.001369 | 0.001552 |
| sum_avg_portable.test | RUN | 0.190200 | 0.437561 | 0.562978 | 0.001536 | 0.001623 | 0.001458 |
| mem_fun_cxx98.test | RUN | 0.219552 | 0.681590 | 0.735910 | 0.001552 | 0.001679 | 0.001709 |
| mem_fun_portable.test | RUN | 0.219633 | 0.614896 | 0.702876 | 0.001573 | 0.001440 | 0.001570 |
| std_bind_cxx98.test | RUN | 0.207599 | 0.566109 | 0.630827 | 0.001464 | 0.001569 | 0.001533 |
| std_bind_portable.test | RUN | 0.196663 | 0.522768 | 0.602781 | 0.001639 | 0.001624 | 0.001552 |
| function_ref_cxx98.test | RUN | 0.194071 | 0.473042 | 0.590067 | 0.001413 | 0.001440 | 0.001567 |
| function_ref_portable.test | RUN | 0.186004 | 0.441523 | 0.573024 | 0.001573 | 0.001396 | 0.001056 |
| contains_test.test | RUN | 0.239038 | 0.918064 | 0.895281 | 0.001549 | 0.001523 | 0.001484 |
| contains2_test.test | RUN | 0.213609 | 0.658169 | 0.706633 | 0.001593 | 0.001541 | 0.001314 |
| nothrow_swap.test | RUN | 0.208699 | 0.617022 | 0.685007 | 0.001531 | 0.001652 | 0.001630 |
| rvalues_test.test | RUN | 0.234035 | 0.751130 | 0.792239 | 0.001462 | 0.001520 | 0.001472 |
| function_typeof_test.test | COMPILE | 0.155376 | 0.337948 | 0.425686 | — | — | — |
| result_arg_types_test.test | RUN | 0.219741 | 0.518630 | 0.715207 | 0.001448 | 0.001587 | 0.001462 |
| result_arg_n_types_test.test | RUN | 0.235602 | 0.574761 | 0.827505 | 0.001632 | 0.001624 | 0.001611 |
| test_bad_function_call_shared.test | RUN | 0.188681 | 0.480894 | 0.609871 | 0.001584 | 0.001828 | 0.001822 |
| test_bad_function_call_static.test | RUN | 0.195407 | 0.480272 | 0.593902 | 0.001586 | 0.001669 | 0.001609 |
| mixed_cxxstd_shared.test | RUN | 0.207423 | 0.574485 | 0.679090 | 0.001658 | 0.001593 | 0.001780 |
| mixed_cxxstd_static.test | RUN | 0.209089 | 0.576162 | 0.668102 | 0.001580 | 0.001699 | 0.001601 |
| mixed_cxxstd_shared_0x.test | RUN | 0.205627 | 0.575396 | 0.672005 | 0.001739 | 0.001842 | 0.001701 |
| mixed_cxxstd_static_0x.test | RUN | 0.199866 | 0.568423 | 0.655692 | 0.001536 | 0.001580 | 0.001569 |
| mixed_cxxstd_shared_14.test | RUN | 0.206756 | 0.588108 | 0.667954 | 0.001919 | 0.001805 | 0.001708 |
| mixed_cxxstd_static_14.test | RUN | 0.206722 | 0.571143 | 0.651601 | 0.001397 | 0.001678 | 0.001619 |
| return_function_shared.test | RUN | 0.204340 | 0.569686 | 0.655205 | 0.001627 | 0.001659 | 0.001743 |
| return_function_static.test | RUN | 0.204523 | 0.575277 | 0.630762 | 0.001662 | 0.001656 | 0.001544 |
| return_function_shared_0x.test | RUN | 0.203275 | 0.578022 | 0.647071 | 0.001702 | 0.001837 | 0.001761 |
| return_function_static_0x.test | RUN | 0.202699 | 0.577052 | 0.643012 | 0.001565 | 0.001735 | 0.001602 |
| return_function_shared_14.test | RUN | 0.199522 | 0.583778 | 0.651702 | 0.001654 | 0.001748 | 0.001719 |
| return_function_static_14.test | RUN | 0.204016 | 0.571875 | 0.653321 | 0.001496 | 0.001674 | 0.001574 |
| quick.test | RUN | 0.205796 | 0.576396 | 0.631220 | 0.001690 | 0.001580 | 0.001597 |
| issue_42.test | COMPILE | 0.157475 | 0.374961 | 0.449461 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.262841 | 0.794599 | 0.963892 | 0.001554 | 0.001654 | 0.001480 |
| contains_test_no_rtti.test | RUN | 0.249218 | 0.901916 | 0.892479 | 0.001317 | 0.001553 | 0.001503 |
| contains2_test_no_rtti.test | RUN | 0.218989 | 0.673559 | 0.718656 | 0.001496 | 0.001601 | 0.001642 |
| contains3_test.test | RUN | 0.205147 | 0.517137 | 0.632304 | 0.001544 | 0.001583 | 0.001444 |
| contains3_test_no_rtti.test | RUN | 0.122998 | 0.427186 | 0.404433 | 0.001190 | 0.001301 | 0.001083 |
| issue_53.test | COMPILE | 0.109300 | 0.307161 | 0.310925 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.996× | 1.003×, 0.990× | 1.005× |
| clang | 0.994× | 0.988×, 1.001× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000943s | 0.000930s | 0.000924s | byte equality observed |
| contains2_test.test | 10 | 0.000921s | 0.000941s | 0.000916s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000927s | 0.000999s | 0.000911s | byte equality observed |
| contains3_test.test | 10 | 0.000953s | 0.000969s | 0.000935s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000986s | 0.000979s | 0.000910s | byte equality observed |
| contains_test.test | 10 | 0.000986s | 0.001009s | 0.000917s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000964s | 0.000992s | 0.000918s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000966s | 0.001028s | 0.000939s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.001020s | 0.000979s | 0.001025s | byte equality observed |
| function_arith_portable.test | 10 | 0.001003s | 0.001023s | 0.000986s | byte equality observed |
| function_n_test.test | 10 | 0.000987s | 0.000973s | 0.001008s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000983s | 0.000992s | 0.000971s | byte equality observed |
| function_ref_portable.test | 10 | 0.000954s | 0.000943s | 0.000935s | byte equality observed |
| function_test.test | 10 | 0.001027s | 0.001001s | 0.001012s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.001021s | 0.001046s | 0.001057s | byte equality observed |
| lambda_test.test | 10 | 0.001025s | 0.000957s | 0.001032s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000995s | 0.000985s | 0.000990s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000969s | 0.000958s | 0.000999s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.001040s | 0.001030s | 0.001008s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.001069s | 0.001060s | 0.001065s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.001047s | 0.001062s | 0.001049s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000973s | 0.001017s | 0.000984s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000993s | 0.000957s | 0.000963s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000960s | 0.000963s | 0.000979s | byte equality observed |
| nothrow_swap.test | 10 | 0.000964s | 0.000977s | 0.000996s | byte equality observed |
| quick.test | 10 | 0.001000s | 0.000984s | 0.000945s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000962s | 0.000962s | 0.000983s | byte equality observed |
| result_arg_types_test.test | 10 | 0.001016s | 0.000963s | 0.000957s | byte equality observed |
| return_function_shared.test | 10 | 0.001034s | 0.001038s | 0.001079s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001056s | 0.001078s | 0.001070s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001048s | 0.001020s | 0.001054s | byte equality observed |
| return_function_static.test | 10 | 0.000985s | 0.000985s | 0.000964s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000991s | 0.000985s | 0.001022s | byte equality observed |
| return_function_static_14.test | 10 | 0.000978s | 0.000989s | 0.000963s | byte equality observed |
| rvalues_test.test | 10 | 0.000971s | 0.000967s | 0.000972s | byte equality observed |
| stateless_test.test | 10 | 0.000970s | 0.000998s | 0.001008s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000973s | 0.000925s | 0.000958s | byte equality observed |
| std_bind_portable.test | 10 | 0.000946s | 0.000981s | 0.000938s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000920s | 0.000958s | 0.000922s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000942s | 0.000948s | 0.000976s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001058s | 0.001044s | 0.001046s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.001000s | 0.001087s | 0.000989s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
