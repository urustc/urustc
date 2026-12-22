# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.278595 | 1.473342 | 1.346386 | 0.001334 | 0.001660 | 0.001544 |
| function_test_no_rtti.test | RUN | 0.275363 | 1.459569 | 1.332910 | 0.001533 | 0.001852 | 0.001339 |
| function_n_test.test | RUN | 0.264557 | 1.210780 | 1.144572 | 0.001580 | 0.001733 | 0.001662 |
| allocator_test.test | RUN | 0.214792 | 0.693716 | 0.776535 | 0.001828 | 0.001761 | 0.001726 |
| stateless_test.test | RUN | 0.162669 | 0.375381 | 0.488345 | 0.001697 | 0.001774 | 0.001715 |
| lambda_test.test | RUN | 0.350076 | 0.916182 | 1.089340 | 0.001785 | 0.001469 | 0.001524 |
| function_test_fail1.test | COMPILE_FAIL | 0.121354 | 0.257250 | 0.351571 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.126153 | 0.269318 | 0.356428 | — | — | — |
| function_30.test | COMPILE | 0.130403 | 0.268949 | 0.373724 | — | — | — |
| function_30_repeat.test | COMPILE | 0.127485 | 0.271630 | 0.364415 | — | — | — |
| function_arith_cxx98.test | RUN | 0.167626 | 0.455417 | 0.550230 | 0.001640 | 0.001548 | 0.001271 |
| function_arith_portable.test | RUN | 0.167950 | 0.430640 | 0.528585 | 0.001554 | 0.001562 | 0.001679 |
| sum_avg_cxx98.test | RUN | 0.159159 | 0.387553 | 0.506391 | 0.001573 | 0.001705 | 0.001722 |
| sum_avg_portable.test | RUN | 0.158251 | 0.346685 | 0.459522 | 0.001549 | 0.001747 | 0.001600 |
| mem_fun_cxx98.test | RUN | 0.176567 | 0.530731 | 0.614167 | 0.001711 | 0.001549 | 0.001562 |
| mem_fun_portable.test | RUN | 0.180085 | 0.485341 | 0.591377 | 0.001654 | 0.001516 | 0.001693 |
| std_bind_cxx98.test | RUN | 0.170121 | 0.451256 | 0.525938 | 0.001473 | 0.001371 | 0.001724 |
| std_bind_portable.test | RUN | 0.167619 | 0.414912 | 0.537035 | 0.001696 | 0.001806 | 0.001654 |
| function_ref_cxx98.test | RUN | 0.158356 | 0.381313 | 0.494188 | 0.001486 | 0.001284 | 0.001720 |
| function_ref_portable.test | RUN | 0.154195 | 0.343998 | 0.437970 | 0.001687 | 0.001711 | 0.001524 |
| contains_test.test | RUN | 0.200997 | 0.715751 | 0.732548 | 0.001734 | 0.001611 | 0.001714 |
| contains2_test.test | RUN | 0.180315 | 0.512832 | 0.579994 | 0.001822 | 0.001704 | 0.001538 |
| nothrow_swap.test | RUN | 0.175997 | 0.478696 | 0.563662 | 0.001674 | 0.001533 | 0.001569 |
| rvalues_test.test | RUN | 0.194296 | 0.576371 | 0.623451 | 0.001576 | 0.001476 | 0.001634 |
| function_typeof_test.test | COMPILE | 0.126626 | 0.264684 | 0.347563 | — | — | — |
| result_arg_types_test.test | RUN | 0.175915 | 0.412715 | 0.567358 | 0.001588 | 0.001630 | 0.001529 |
| result_arg_n_types_test.test | RUN | 0.193131 | 0.450690 | 0.688768 | 0.001697 | 0.001674 | 0.001737 |
| test_bad_function_call_shared.test | RUN | 0.160467 | 0.376371 | 0.517907 | 0.001756 | 0.001864 | 0.001890 |
| test_bad_function_call_static.test | RUN | 0.164902 | 0.373753 | 0.484730 | 0.001099 | 0.001629 | 0.001740 |
| mixed_cxxstd_shared.test | RUN | 0.173893 | 0.437259 | 0.562308 | 0.001684 | 0.001710 | 0.001721 |
| mixed_cxxstd_static.test | RUN | 0.171024 | 0.443043 | 0.564855 | 0.001744 | 0.001544 | 0.001454 |
| mixed_cxxstd_shared_0x.test | RUN | 0.171980 | 0.443122 | 0.528983 | 0.001716 | 0.001956 | 0.001823 |
| mixed_cxxstd_static_0x.test | RUN | 0.168336 | 0.436733 | 0.572399 | 0.001618 | 0.001711 | 0.001537 |
| mixed_cxxstd_shared_14.test | RUN | 0.173950 | 0.430593 | 0.534830 | 0.001690 | 0.001646 | 0.001678 |
| mixed_cxxstd_static_14.test | RUN | 0.167859 | 0.443865 | 0.543968 | 0.001498 | 0.001668 | 0.001659 |
| return_function_shared.test | RUN | 0.170546 | 0.436557 | 0.551370 | 0.001677 | 0.001918 | 0.001600 |
| return_function_static.test | RUN | 0.168300 | 0.439799 | 0.554004 | 0.001708 | 0.001558 | 0.001686 |
| return_function_shared_0x.test | RUN | 0.169366 | 0.448722 | 0.535449 | 0.001582 | 0.002086 | 0.001865 |
| return_function_static_0x.test | RUN | 0.171525 | 0.433039 | 0.543130 | 0.001712 | 0.001645 | 0.001720 |
| return_function_shared_14.test | RUN | 0.174897 | 0.441336 | 0.518271 | 0.001817 | 0.001870 | 0.001484 |
| return_function_static_14.test | RUN | 0.170272 | 0.436493 | 0.525311 | 0.001669 | 0.001690 | 0.001640 |
| quick.test | RUN | 0.169507 | 0.450783 | 0.535008 | 0.001601 | 0.001466 | 0.001612 |
| issue_42.test | COMPILE | 0.135441 | 0.289163 | 0.351425 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.224602 | 0.613432 | 0.772031 | 0.001606 | 0.001578 | 0.001249 |
| contains_test_no_rtti.test | RUN | 0.198748 | 0.688331 | 0.753242 | 0.001483 | 0.001710 | 0.001475 |
| contains2_test_no_rtti.test | RUN | 0.179713 | 0.495487 | 0.590875 | 0.001494 | 0.001821 | 0.001552 |
| contains3_test.test | RUN | 0.173384 | 0.395754 | 0.538046 | 0.001691 | 0.001600 | 0.001370 |
| contains3_test_no_rtti.test | RUN | 0.122731 | 0.326005 | 0.350640 | 0.001332 | 0.001256 | 0.001178 |
| issue_53.test | COMPILE | 0.107112 | 0.222470 | 0.252667 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.013× | 1.009×, 1.018× | 0.999× |
| clang | 0.996× | 1.001×, 0.990× | 0.992× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000942s | 0.000966s | 0.000942s | byte equality observed |
| contains2_test.test | 10 | 0.000950s | 0.000977s | 0.000938s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000940s | 0.000951s | 0.000959s | byte equality observed |
| contains3_test.test | 10 | 0.000931s | 0.000967s | 0.000970s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000938s | 0.000960s | 0.000976s | byte equality observed |
| contains_test.test | 10 | 0.000943s | 0.000998s | 0.001005s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000949s | 0.001024s | 0.000988s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000957s | 0.001003s | 0.001014s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000981s | 0.001046s | 0.001005s | byte equality observed |
| function_arith_portable.test | 10 | 0.000984s | 0.001026s | 0.001009s | byte equality observed |
| function_n_test.test | 10 | 0.000995s | 0.000995s | 0.000988s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000947s | 0.000968s | 0.000959s | byte equality observed |
| function_ref_portable.test | 10 | 0.000960s | 0.000972s | 0.000963s | byte equality observed |
| function_test.test | 10 | 0.001022s | 0.001017s | 0.001018s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.001026s | 0.000997s | 0.001075s | byte equality observed |
| lambda_test.test | 10 | 0.000992s | 0.000975s | 0.000986s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000991s | 0.001010s | 0.001009s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000998s | 0.000978s | 0.000949s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.001062s | 0.001085s | 0.001077s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.001053s | 0.001050s | 0.001054s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.001058s | 0.001053s | 0.001082s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000988s | 0.000976s | 0.000966s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000989s | 0.000978s | 0.001002s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000987s | 0.000977s | 0.000951s | byte equality observed |
| nothrow_swap.test | 10 | 0.000992s | 0.000975s | 0.000956s | byte equality observed |
| quick.test | 10 | 0.001013s | 0.001002s | 0.000977s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000984s | 0.000972s | 0.000974s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000958s | 0.000958s | 0.001003s | byte equality observed |
| return_function_shared.test | 10 | 0.001080s | 0.001054s | 0.001066s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001055s | 0.001094s | 0.001071s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001061s | 0.001071s | 0.001043s | byte equality observed |
| return_function_static.test | 10 | 0.000981s | 0.001017s | 0.000987s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000993s | 0.000974s | 0.000979s | byte equality observed |
| return_function_static_14.test | 10 | 0.000986s | 0.000971s | 0.000982s | byte equality observed |
| rvalues_test.test | 10 | 0.001000s | 0.000981s | 0.001005s | byte equality observed |
| stateless_test.test | 10 | 0.000981s | 0.000979s | 0.000977s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000963s | 0.000972s | 0.000982s | byte equality observed |
| std_bind_portable.test | 10 | 0.000962s | 0.000966s | 0.000942s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000960s | 0.000942s | 0.000941s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000958s | 0.000969s | 0.000976s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001096s | 0.001112s | 0.001075s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000997s | 0.000989s | 0.000981s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
