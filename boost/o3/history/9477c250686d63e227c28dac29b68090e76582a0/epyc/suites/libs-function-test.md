# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.288286 | 1.473423 | 1.346868 | 0.001450 | 0.001647 | 0.001496 |
| function_test_no_rtti.test | RUN | 0.283888 | 1.456818 | 1.336689 | 0.001608 | 0.001758 | 0.001615 |
| function_n_test.test | RUN | 0.260795 | 1.215983 | 1.142970 | 0.001576 | 0.001766 | 0.001657 |
| allocator_test.test | RUN | 0.213740 | 0.690508 | 0.784256 | 0.001746 | 0.001747 | 0.001666 |
| stateless_test.test | RUN | 0.166658 | 0.381169 | 0.493778 | 0.001774 | 0.001522 | 0.001674 |
| lambda_test.test | RUN | 0.358034 | 0.896948 | 1.066292 | 0.001734 | 0.001638 | 0.001627 |
| function_test_fail1.test | COMPILE_FAIL | 0.123375 | 0.257579 | 0.346521 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.125360 | 0.268803 | 0.355888 | — | — | — |
| function_30.test | COMPILE | 0.128470 | 0.271701 | 0.364736 | — | — | — |
| function_30_repeat.test | COMPILE | 0.127691 | 0.282109 | 0.375753 | — | — | — |
| function_arith_cxx98.test | RUN | 0.173071 | 0.453045 | 0.530080 | 0.001783 | 0.001468 | 0.001701 |
| function_arith_portable.test | RUN | 0.164897 | 0.425480 | 0.538676 | 0.001517 | 0.001541 | 0.001786 |
| sum_avg_cxx98.test | RUN | 0.162710 | 0.365896 | 0.503356 | 0.001503 | 0.001807 | 0.001656 |
| sum_avg_portable.test | RUN | 0.161331 | 0.342275 | 0.454358 | 0.001639 | 0.001747 | 0.001674 |
| mem_fun_cxx98.test | RUN | 0.184446 | 0.519380 | 0.594492 | 0.001507 | 0.001294 | 0.001626 |
| mem_fun_portable.test | RUN | 0.180432 | 0.485684 | 0.558884 | 0.001562 | 0.001740 | 0.001646 |
| std_bind_cxx98.test | RUN | 0.171802 | 0.438840 | 0.516768 | 0.001282 | 0.001670 | 0.001531 |
| std_bind_portable.test | RUN | 0.168520 | 0.407680 | 0.474296 | 0.001709 | 0.001825 | 0.001567 |
| function_ref_cxx98.test | RUN | 0.161847 | 0.376771 | 0.505629 | 0.001584 | 0.001535 | 0.001388 |
| function_ref_portable.test | RUN | 0.160294 | 0.336125 | 0.480357 | 0.001506 | 0.001636 | 0.001490 |
| contains_test.test | RUN | 0.201243 | 0.688894 | 0.748629 | 0.001479 | 0.001700 | 0.001389 |
| contains2_test.test | RUN | 0.183429 | 0.498880 | 0.603393 | 0.001702 | 0.001778 | 0.001447 |
| nothrow_swap.test | RUN | 0.172209 | 0.477927 | 0.575127 | 0.001793 | 0.001738 | 0.001633 |
| rvalues_test.test | RUN | 0.189666 | 0.567326 | 0.654838 | 0.001630 | 0.001813 | 0.001553 |
| function_typeof_test.test | COMPILE | 0.131819 | 0.261506 | 0.371556 | — | — | — |
| result_arg_types_test.test | RUN | 0.182524 | 0.402863 | 0.609638 | 0.001684 | 0.001669 | 0.001330 |
| result_arg_n_types_test.test | RUN | 0.196574 | 0.442268 | 0.685776 | 0.001552 | 0.001796 | 0.001692 |
| test_bad_function_call_shared.test | RUN | 0.162980 | 0.369360 | 0.519777 | 0.001912 | 0.001489 | 0.001702 |
| test_bad_function_call_static.test | RUN | 0.161621 | 0.362428 | 0.499302 | 0.001418 | 0.001720 | 0.001755 |
| mixed_cxxstd_shared.test | RUN | 0.174302 | 0.438438 | 0.554414 | 0.001664 | 0.001593 | 0.001715 |
| mixed_cxxstd_static.test | RUN | 0.172910 | 0.446094 | 0.568996 | 0.001587 | 0.001594 | 0.001482 |
| mixed_cxxstd_shared_0x.test | RUN | 0.164322 | 0.442177 | 0.532052 | 0.001816 | 0.001926 | 0.001934 |
| mixed_cxxstd_static_0x.test | RUN | 0.163389 | 0.435488 | 0.567373 | 0.001750 | 0.001724 | 0.001644 |
| mixed_cxxstd_shared_14.test | RUN | 0.170264 | 0.443920 | 0.540637 | 0.001822 | 0.001922 | 0.001635 |
| mixed_cxxstd_static_14.test | RUN | 0.171101 | 0.442877 | 0.549167 | 0.001745 | 0.001786 | 0.001690 |
| return_function_shared.test | RUN | 0.171618 | 0.451708 | 0.552007 | 0.001698 | 0.001814 | 0.001838 |
| return_function_static.test | RUN | 0.169890 | 0.449709 | 0.536628 | 0.001613 | 0.001539 | 0.001602 |
| return_function_shared_0x.test | RUN | 0.167117 | 0.441570 | 0.546135 | 0.001728 | 0.001890 | 0.001425 |
| return_function_static_0x.test | RUN | 0.169664 | 0.438725 | 0.552774 | 0.001746 | 0.001695 | 0.001636 |
| return_function_shared_14.test | RUN | 0.170606 | 0.438786 | 0.572575 | 0.001567 | 0.001888 | 0.001449 |
| return_function_static_14.test | RUN | 0.168786 | 0.427487 | 0.532720 | 0.001782 | 0.001817 | 0.001661 |
| quick.test | RUN | 0.170843 | 0.446392 | 0.553086 | 0.001670 | 0.001596 | 0.001378 |
| issue_42.test | COMPILE | 0.129833 | 0.284599 | 0.372018 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.219066 | 0.612571 | 0.786839 | 0.002319 | 0.001660 | 0.001493 |
| contains_test_no_rtti.test | RUN | 0.201024 | 0.690975 | 0.752590 | 0.002611 | 0.001826 | 0.001174 |
| contains2_test_no_rtti.test | RUN | 0.182822 | 0.495352 | 0.606078 | 0.001512 | 0.001742 | 0.001271 |
| contains3_test.test | RUN | 0.170547 | 0.393284 | 0.550110 | 0.001698 | 0.001598 | 0.001716 |
| contains3_test_no_rtti.test | RUN | 0.121055 | 0.320169 | 0.360619 | 0.001384 | 0.001259 | 0.001268 |
| issue_53.test | COMPILE | 0.108646 | 0.246556 | 0.253636 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.995× | 0.997×, 0.993× | 0.993× |
| clang | 0.998× | 1.000×, 0.997× | 0.960× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000946s | 0.000928s | 0.000954s | byte equality observed |
| contains2_test.test | 10 | 0.000950s | 0.000917s | 0.000961s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000950s | 0.000927s | 0.000985s | byte equality observed |
| contains3_test.test | 10 | 0.000964s | 0.000924s | 0.000957s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000951s | 0.000947s | 0.000963s | byte equality observed |
| contains_test.test | 10 | 0.000954s | 0.000980s | 0.000970s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000958s | 0.000980s | 0.000968s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000972s | 0.000995s | 0.000959s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.001004s | 0.001013s | 0.000976s | byte equality observed |
| function_arith_portable.test | 10 | 0.001022s | 0.001012s | 0.000968s | byte equality observed |
| function_n_test.test | 10 | 0.001014s | 0.000980s | 0.000987s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000952s | 0.000964s | 0.000951s | byte equality observed |
| function_ref_portable.test | 10 | 0.000989s | 0.001000s | 0.000957s | byte equality observed |
| function_test.test | 10 | 0.001042s | 0.001027s | 0.001019s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.001030s | 0.001013s | 0.001039s | byte equality observed |
| lambda_test.test | 10 | 0.000977s | 0.000981s | 0.000976s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000979s | 0.000982s | 0.000979s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000973s | 0.000976s | 0.000959s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.001073s | 0.001086s | 0.001084s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.001056s | 0.001049s | 0.001065s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.001061s | 0.001051s | 0.001104s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000989s | 0.000983s | 0.000979s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000973s | 0.000975s | 0.000990s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000969s | 0.000977s | 0.000996s | byte equality observed |
| nothrow_swap.test | 10 | 0.000980s | 0.000973s | 0.000978s | byte equality observed |
| quick.test | 10 | 0.000983s | 0.000997s | 0.000966s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000995s | 0.001023s | 0.001001s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000969s | 0.000962s | 0.001003s | byte equality observed |
| return_function_shared.test | 10 | 0.001096s | 0.001050s | 0.001056s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001072s | 0.001073s | 0.001093s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001081s | 0.001068s | 0.001063s | byte equality observed |
| return_function_static.test | 10 | 0.000978s | 0.000987s | 0.000989s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000980s | 0.000976s | 0.000950s | byte equality observed |
| return_function_static_14.test | 10 | 0.000994s | 0.000994s | 0.000994s | byte equality observed |
| rvalues_test.test | 10 | 0.000982s | 0.001000s | 0.000975s | byte equality observed |
| stateless_test.test | 10 | 0.000980s | 0.000971s | 0.000999s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000974s | 0.000967s | 0.000976s | byte equality observed |
| std_bind_portable.test | 10 | 0.000969s | 0.000992s | 0.000955s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000961s | 0.000982s | 0.000984s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000970s | 0.000952s | 0.000969s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001097s | 0.001082s | 0.001101s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.001026s | 0.000980s | 0.000999s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
